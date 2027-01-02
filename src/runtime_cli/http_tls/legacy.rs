//! A URLConnection separates establishment, HTTP request and blocking reads.

pub(in crate::runtime_cli) use super::response_head::ReadGate;
use super::{
    response_head::{Capture, ReadTimeout, RecordIo},
    *,
};

#[derive(Clone, Copy, Default)]
pub(in crate::runtime_cli) struct Timeouts {
    connect: Option<Duration>,
    read: Option<Duration>,
}

impl Timeouts {
    pub(in crate::runtime_cli) fn new(connect: i32, read: i32) -> Self {
        Self {
            connect: (connect > 0).then(|| Duration::from_millis(connect as u64)),
            read: (read > 0).then(|| Duration::from_millis(read as u64)),
        }
    }
}

pub(in crate::runtime_cli) struct Connection {
    // Hyper's upgraded tunnel is Send but not Sync. The exchange owns the
    // transport exclusively and consumes it before any asynchronous send.
    transport: std::sync::Mutex<Transport>,
    read_timeout: Option<Duration>,
    peer: Option<std::net::IpAddr>,
}

trait TunnelIo: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> TunnelIo for T {}

enum Transport {
    Plain(TcpStream, bool),
    #[cfg(any(windows, target_os = "macos"))]
    Native(DirectStream, Session),
    Tls(SslStream<RecordIo<Box<dyn TunnelIo>>>, Session),
}

pub(in crate::runtime_cli) enum Attempt {
    Connected(Connection),
    SocksPassword(Option<std::net::IpAddr>),
    Challenge(HeaderMap, Option<std::net::IpAddr>),
}

impl Connection {
    pub(in crate::runtime_cli) async fn connect(
        uri: &Uri,
        timeouts: Timeouts,
        proxy: Option<&Endpoint>,
        authorization: Option<header::HeaderValue>,
        tls_config: Option<&ClientTls>,
    ) -> Result<Attempt, Error> {
        crate::runtime_cli::network::check_http_target(uri)?;
        let authority = uri.authority().ok_or(Error::HttpRequestUriInvalid)?;
        let tls = uri.scheme_str() == Some("https");
        let host = tls::host_name(authority.host());
        let port = authority.port_u16().unwrap_or(if tls { 443 } else { 80 });
        // Network.framework establishes TCP and TLS in one operation.
        // Keep split deadlines on the transport with independent timers.
        #[cfg(any(windows, target_os = "macos"))]
        if tls && proxy.is_none() && timeouts.read.is_none() && timeouts.connect.is_none() {
            let defaults = ClientTls::default();
            if let Some((stream, session, peer)) = native_tls::direct(
                host,
                port,
                tls_config.unwrap_or(&defaults),
                false,
                None,
                None,
                true,
            )
            .await?
            {
                return Ok(Attempt::Connected(Self {
                    transport: std::sync::Mutex::new(Transport::Native(stream, session)),
                    read_timeout: timeouts.read,
                    peer,
                }));
            }
        }
        let socks = proxy.is_some_and(|endpoint| endpoint.socks.is_some());
        let http_proxy = proxy.is_some() && !socks;
        let socket = if let Some(endpoint) = proxy
            && let Some(route) = &endpoint.socks
        {
            use crate::runtime_cli::archive::http::proxy::socks::Outcome;
            match route
                .connect(endpoint, host, port, timeouts.connect)
                .await?
            {
                Outcome::Ready(stream) => stream,
                Outcome::Password(peer) => return Ok(Attempt::SocksPassword(peer)),
            }
        } else {
            let connect = async {
                match proxy {
                    Some(endpoint) => endpoint.connect(None).await,
                    None => local_address::connect(host, port, None).await,
                }
            };
            if let Some(delay) = timeouts.connect {
                time::timeout(delay, connect)
                    .await
                    .map_err(|_| Error::ConnectionTimeout)??
            } else {
                connect.await?
            }
        };
        let peer = socket.peer_addr().ok().map(|address| address.ip());
        let transport = if tls {
            let socket: Box<dyn TunnelIo> = if http_proxy {
                let mut headers = HeaderMap::new();
                if let Some(value) = authorization {
                    headers.insert(header::PROXY_AUTHORIZATION, value);
                }
                let tunnel = connect_tunnel(socket, authority.host(), port, headers, true);
                let tunnel = match timeouts.read {
                    Some(delay) => time::timeout(delay, tunnel)
                        .await
                        .map_err(|_| Error::HttpResponseTimeout)??,
                    None => tunnel.await?,
                };
                match tunnel {
                    Tunnel::Established(stream) => Box::new(stream),
                    Tunnel::Rejected(response)
                        if response.status() == StatusCode::PROXY_AUTHENTICATION_REQUIRED =>
                    {
                        return Ok(Attempt::Challenge(response.into_parts().0.headers, peer));
                    }
                    Tunnel::Rejected(_) => return Err(Error::HttpProtocolError),
                }
            } else {
                Box::new(socket)
            };
            let timeout = ReadTimeout::new(timeouts.read);
            let defaults = ClientTls::default();
            let config = tls_config.unwrap_or(&defaults);
            let socket = RecordIo::new(socket, None, timeout.clone());
            let handshake_error = |error| {
                if timeout.as_ref().is_some_and(ReadTimeout::expired) {
                    Error::Tls(io::Error::from(io::ErrorKind::TimedOut))
                } else {
                    error
                }
            };
            #[cfg(any(windows, target_os = "macos"))]
            if (cfg!(windows) || proxy.is_some())
                && let Some(rules) = native_tls::eligible(host, config, None)?
            {
                let (mut channel, session) = native_tls::upgrade(socket, host, port, false, &rules)
                    .await
                    .map_err(handshake_error)?;
                channel.transport_mut().finish_timeout();
                return Ok(Attempt::Connected(Self {
                    transport: std::sync::Mutex::new(Transport::Native(Box::new(channel), session)),
                    read_timeout: timeouts.read,
                    peer,
                }));
            }
            let (mut socket, session) = secure_stream(socket, host, port, config, false, None)
                .await
                .map_err(handshake_error)?;
            socket.get_mut().finish_timeout();
            Transport::Tls(socket, session)
        } else {
            Transport::Plain(socket, http_proxy)
        };
        Ok(Attempt::Connected(Self {
            transport: std::sync::Mutex::new(transport),
            read_timeout: timeouts.read,
            peer,
        }))
    }

    pub(in crate::runtime_cli) fn peer(&self) -> Option<std::net::IpAddr> {
        self.peer
    }

    pub(in crate::runtime_cli) fn read_timeout(&self) -> Option<Duration> {
        self.read_timeout
    }

    pub(in crate::runtime_cli) async fn send(
        self,
        mut request: Request<WasiBody>,
        gate: Option<ReadGate>,
    ) -> Result<(Response<WasiBody>, Driver, Option<Session>), Error> {
        let transport = self.transport.into_inner().expect("URL transport");
        prepare_http1(&mut request, matches!(transport, Transport::Plain(_, true)))?;
        match transport {
            Transport::Plain(socket, _) => {
                let (response, driver) = send(socket, request, self.read_timeout, gate).await?;
                Ok((response, driver, None))
            }
            #[cfg(any(windows, target_os = "macos"))]
            Transport::Native(socket, session) => {
                let (response, driver) = send(socket, request, self.read_timeout, gate).await?;
                Ok((response, driver, Some(session)))
            }
            Transport::Tls(socket, session) => {
                let (response, driver) = send(socket, request, self.read_timeout, gate).await?;
                Ok((response, driver, Some(session)))
            }
        }
    }
}

async fn send<S: AsyncRead + AsyncWrite + Send + Unpin + 'static>(
    socket: S,
    request: Request<WasiBody>,
    read_timeout: Option<Duration>,
    gate: Option<ReadGate>,
) -> Result<(Response<WasiBody>, Driver), Error> {
    let capture = Capture::new();
    let timeout = ReadTimeout::new(read_timeout).map(|timeout| timeout.with_gate(gate));
    let io = TokioIo::new(RecordIo::new(
        socket,
        Some(capture.clone()),
        timeout.clone(),
    ));
    let (mut sender, connection) = http1::handshake(io).await.map_err(http_error)?;
    let mut driver = drive(connection);
    let head = async {
        let mut request = pin!(sender.send_request(request));
        tokio::select! {
            head = &mut request => Ok((head.map_err(http_error)?, Some(driver))),
            result = &mut driver => {
                result?;
                Ok((request.await.map_err(http_error)?, None))
            }
        }
    };
    let (mut response, driver) = head
        .await
        .map_err(|error| read_error(error, timeout.as_ref()))?;
    capture.attach(&mut response);
    let response =
        ConnectionLabel::new().attach(response.map(|body| body.map_err(http_error).boxed_unsync()));
    Ok((
        response,
        driver.unwrap_or_else(|| Box::pin(async { Ok(()) })),
    ))
}

fn read_error(error: Error, timeout: Option<&ReadTimeout>) -> Error {
    if timeout.is_some_and(ReadTimeout::expired) {
        Error::ConnectionReadTimeout
    } else {
        error
    }
}
