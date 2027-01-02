//! Asynchronous HTTP transport for the WASI host and binary archives.

pub(in crate::runtime_cli) mod chunk_control;
pub(in crate::runtime_cli) mod expect;
pub(in crate::runtime_cli) mod h2_settings;
pub(in crate::runtime_cli) mod header_size;
pub(in crate::runtime_cli) mod idle;
pub(in crate::runtime_cli) mod legacy;
mod native_h2;
#[cfg(any(windows, target_os = "macos"))]
mod native_tls;
mod pool;
mod response_head;

pub(super) use pool::Pool;
pub(in crate::runtime_cli) use response_head::ResponseHead;

use std::{
    future::Future,
    io,
    pin::{Pin, pin},
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU64, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};

use http_body_util::BodyExt;
use hyper::{
    HeaderMap, Request, Response, StatusCode, Uri, Version,
    body::{Body, Bytes, Frame, Incoming, SizeHint},
    client::conn::http1,
    header,
    http::uri::Authority,
};
use hyper_util::rt::TokioIo;
use openssl::ssl::{Ssl, SslContext};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    time::{self, Sleep},
};
use tokio_openssl::SslStream;
use unjw::wasm::archive_runtime::crypto as jca;
use wasmtime_wasi_http::{Error, RequestOptions, WasiBody};

use super::{
    archive::http::{
        continue_upload::Permit,
        h2_exchange,
        handshake::{HttpEngine, Source as HandshakeCallbacks},
        keep_alive,
        local_address::{self, SocketOptions},
        proxy::Endpoint,
        request_headers::{self, ArchiveRequest},
    },
    tls,
};

// None means no transport timer. The caller may still cancel the entire
// exchange, for example when HttpRequest.timeout expires.
pub(super) fn deadline_after(duration: Option<Duration>) -> Option<time::Instant> {
    duration.and_then(|delay| time::Instant::now().checked_add(delay))
}

pub(super) async fn until<F: Future>(
    deadline: Option<time::Instant>,
    future: F,
) -> Result<F::Output, time::error::Elapsed> {
    match deadline {
        Some(at) => time::timeout_at(at, future).await,
        None => Ok(future.await),
    }
}

const ALPN_HTTP_1_1: &[u8] = b"\x08http/1.1";
const ALPN_HTTP_2_PREFERRED: &[u8] = b"\x02h2\x08http/1.1";
static PLATFORM: LazyLock<Result<SslContext, Arc<io::Error>>> =
    LazyLock::new(|| tls::context(jca::TLS_1_2 | jca::TLS_1_3).map_err(Arc::new));

pub(super) type Driver = Pin<Box<dyn Future<Output = Result<(), Error>> + Send>>;

#[derive(Clone, Copy)]
pub(super) struct ConnectionLabel(u64);

impl ConnectionLabel {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    pub(super) fn token(self) -> i64 {
        self.0 as i64
    }

    pub(super) fn attach<B>(self, mut response: Response<B>) -> Response<B> {
        response.extensions_mut().insert(self);
        response
    }
}

#[derive(Clone, Default)]
pub(super) enum ClientContext {
    #[default]
    Platform,
    Java(Option<(tls::JavaContext, i32)>),
}

#[derive(Clone, Default)]
pub(super) struct ClientTls {
    pub policy: Option<Arc<tls::policy::Rules>>,
    pub platform_trust: bool,
    pub default_client: bool,
    pub anchors: Option<Arc<[Vec<u8>]>>,
    pub packet_size: usize,
    pub context: ClientContext,
    pub protocols: Option<i32>,
    pub ciphers: Option<tls::CipherSuites>,
    pub server_names: Option<Arc<[tls::ServerName]>>,
}

pub(super) type Session = Arc<tls::Session>;

impl ClientTls {
    pub(super) fn matches(&self, other: &Self) -> bool {
        self.platform_trust == other.platform_trust
            && self.default_client == other.default_client
            && match (&self.anchors, &other.anchors) {
                (None,None) => true,
                (Some(a),Some(b)) => Arc::ptr_eq(a,b),
                _ => false,
            }
            && self.policy == other.policy
            && self.packet_size == other.packet_size
            && self.protocols == other.protocols
            && self.ciphers == other.ciphers
            && self.server_names == other.server_names
            && match (&self.context, &other.context) {
                (ClientContext::Platform, ClientContext::Platform) => true,
                (ClientContext::Java(Some((left, _))), ClientContext::Java(Some((right, _)))) => {
                    left.same(right)
                }
                _ => false,
            }
    }

    #[cfg(test)]
    pub(super) async fn connect<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: S,
        host: &str,
        port: u16,
        prefer_http2: bool,
    ) -> Result<SslStream<S>, Error> {
        self.connect_with_callbacks(stream, host, port, prefer_http2, None)
            .await
            .map(|(stream, _)| stream)
    }

    async fn connect_with_callbacks<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: S,
        host: &str,
        port: u16,
        prefer_http2: bool,
        callbacks: Option<&HandshakeCallbacks>,
    ) -> Result<(SslStream<S>, Option<Session>), Error> {
        if host.is_empty() || host.contains('\0') {
            return Err(Error::HttpRequestUriInvalid);
        }
        let (context, enabled) = match &self.context {
            ClientContext::Platform => (
                PLATFORM
                    .as_ref()
                    .map_err(|error| tls_error(error.clone()))?,
                jca::TLS_1_2 | jca::TLS_1_3,
            ),
            ClientContext::Java(Some((context, enabled))) => (context.backend().map_err(tls_error)?, *enabled),
            ClientContext::Java(None) => {
                return Err(tls_error(io::Error::other("uninitialized SSLContext")));
            }
        };
        let mut ssl = Ssl::new(context).map_err(tls_error)?;
        let jsse = matches!(&self.context, ClientContext::Java(_));
        if jsse {
            tls::prepare_metadata(&mut ssl, true).map_err(tls_error)?;
        }
        let mut protocols = self.protocols.unwrap_or(enabled) & enabled;
        let mut engine = None;
        let mut ciphers = self.ciphers.as_ref();
        let permitted;
        let mut algorithms = tls::HandshakeAlgorithms::default();
        // Only new HTTPS connections reach this point. Evaluate Java policy
        // on its owning store before sending ClientHello or offering a ticket.
        if let Some(callbacks) = callbacks.filter(|source| source.constrained) {
            let view = Arc::new(HttpEngine::new(
                context.clone(),
                protocols,
                self.ciphers.clone(),
                host,
                i32::from(port),
            ));
            callbacks
                .dispatch(Arc::clone(&view), host, i32::from(port))
                .await
                .map_err(tls_error)?;
            let (mask, suites, selected) = view
                .constraints()
                .ok_or_else(|| tls_error(io::Error::other("TLS algorithm constraints failed")))?;
            protocols &= mask;
            algorithms = selected;
            permitted = suites;
            ciphers = Some(&permitted);
            engine = Some(view);
        }
        let restricted = match &self.policy {
            Some(policy) => {
                if let Some(filtered) = policy.algorithms(&algorithms) {
                    algorithms = filtered;
                }
                policy
                    .restrict(context, &mut protocols, ciphers)
                    .map_err(tls_error)?
            }
            None => None,
        };
        let ciphers = restricted.as_ref().or(ciphers);
        if let Some(ciphers) = ciphers {
            protocols &= ciphers.protocols();
        }
        if protocols == 0 {
            return Err(tls_error(io::Error::other(
                "no compatible TLS protocol and cipher suite enabled",
            )));
        }
        tls::protocols(&mut ssl, protocols).map_err(tls_error)?;
        tls::configure_packet_size(&mut ssl, self.packet_size).map_err(tls_error)?;
        if let Some(ciphers) = ciphers {
            ciphers.apply(&mut ssl, protocols).map_err(tls_error)?;
        }
        algorithms.apply(&mut ssl).map_err(tls_error)?;
        let alpn = if prefer_http2 {
            ALPN_HTTP_2_PREFERRED
        } else {
            ALPN_HTTP_1_1
        };
        ssl.set_alpn_protos(alpn).map_err(tls_error)?;
        let sni = if jsse {
            tls::SniMode::HttpClient
        } else {
            tls::SniMode::Platform
        };
        tls::client_name(
            &mut ssl,
            Some(host),
            true,
            sni,
            self.server_names.as_deref(),
        )
        .map_err(tls_error)?;
        if callbacks.is_some() {
            tls::verification::prepare(&mut ssl, Some(host), true).map_err(tls_error)?;
            tls::identity::prepare(&mut ssl).map_err(tls_error)?;
        }
        if let Some(policy) = &self.policy {
            policy
                .certificates
                .install(&mut ssl, true, self.platform_trust)
                .map_err(tls_error)?;
        }
        tls::prepare_client(
            &mut ssl,
            host,
            i32::from(port),
            true,
            protocols,
            ciphers,
            &algorithms,
            alpn,
        );
        let mut stream = SslStream::new(ssl, stream).map_err(tls_error)?;
        loop {
            match Pin::new(&mut stream).connect().await {
                Ok(()) => break,
                Err(error) => {
                    let Some(callbacks) = callbacks.filter(|_| {
                        tls::verification::paused(error.code())
                            || tls::identity::paused(error.code())
                    }) else {
                        return Err(tls_error(error));
                    };
                    let engine = engine.get_or_insert_with(|| {
                        Arc::new(HttpEngine::new(
                            context.clone(),
                            protocols,
                            self.ciphers.clone(),
                            host,
                            i32::from(port),
                        ))
                    });
                    if !engine
                        .pause(stream.ssl(), error.code())
                        .map_err(tls_error)?
                    {
                        return Err(tls_error(error));
                    }
                    callbacks
                        .dispatch(Arc::clone(engine), host, i32::from(port))
                        .await
                        .map_err(tls_error)?;
                }
            }
        }
        // Dispatch on the owning Wasmtime store before publishing a session,
        // adding the connection to a pool or transmitting the HTTP request.
        if let (Some(view), Some(source)) = (engine.as_ref(), callbacks)
            && view.queue_peer_key(stream.ssl()).map_err(tls_error)?
        {
            source
                .dispatch(Arc::clone(view), host, i32::from(port))
                .await
                .map_err(tls_error)?;
        }
        let session = engine
            .map(|engine| engine.complete(stream.ssl()))
            .transpose()
            .map_err(tls_error)?;
        Ok((stream, session))
    }
}

pub(super) async fn send_cleartext(
    mut request: Request<WasiBody>,
    options: RequestOptions,
) -> Result<(Response<WasiBody>, Driver), Error> {
    let authority = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?;
    if authority.as_str().contains('@') {
        return Err(Error::HttpRequestUriInvalid);
    }
    let host = tls::host_name(authority.host());
    let port = authority.port_u16().unwrap_or(80);
    let local = SocketOptions::for_request(&request);
    let expect = expect::Settings::for_request(&request);
    let (mut sender, connection) = until(deadline_after(options.connect_timeout), async {
        let stream = local_address::connect(host, port, local).await?;
        http1::handshake(TokioIo::new(expect::Io::new(stream, expect.clone())))
            .await
            .map_err(Error::from)
    })
    .await
    .map_err(|_| Error::ConnectionTimeout)??;
    prepare_http1(&mut request, false)?;
    let (mut response, driver) =
        send_request(sender.send_request(request), drive(connection), options).await?;
    expect.restore(&mut response);
    Ok((response, driver))
}

pub(super) async fn send(
    request: Request<WasiBody>,
    options: RequestOptions,
    config: &ClientTls,
    prefer_http2: bool,
    pool: Option<&Pool>,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<(Response<WasiBody>, Option<Driver>, Session), Error> {
    let authority = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?
        .clone();
    let deadline = deadline_after(options.connect_timeout);
    let local = SocketOptions::for_request(&request);
    let expect = expect::Settings::for_request(&request);
    let push = h2_exchange::wants_push(&request);
    if prefer_http2 && request.extensions().get::<Permit>().is_some() {
        // Hyper's HTTP/2 API does not expose interim responses. Keep the
        // negotiated protocol and use the native h2 exchange for this request.
        return send_with_continue(request, options, &authority, config, callbacks, deadline).await;
    }
    if prefer_http2 && let Some(pool) = pool {
        let slot = pool.slot(&authority, push);
        for retry in [true, false] {
            let connection = until(deadline, async {
                let mut cached = Some(slot.lock().await);
                if let Some(connection) = cached
                    .as_deref()
                    .and_then(Option::as_ref)
                    .and_then(|entry| entry.acquire(|connection| connection.matches(config)))
                {
                    return Ok::<_, Error>(Dispatch::Shared(connection));
                }
                if callbacks.is_some() {
                    // A Java callback can send another request through this client.
                    cached.take();
                }
                let (sender, driver, session) = connect(
                    &authority,
                    config,
                    true,
                    callbacks,
                    local,
                    expect.clone(),
                    push,
                )
                .await?;
                let mut cached = match cached {
                    Some(cached) => cached,
                    None => slot.lock().await,
                };
                match sender {
                    Sender::Http2(sender) => {
                        if let Some(connection) = cached.as_ref().and_then(|entry| {
                            entry.acquire(|connection| connection.matches(config))
                        }) {
                            return Ok(Dispatch::Shared(connection));
                        }
                        let (entry, connection) = idle::Entry::new(
                            pool::Connection::new(sender, driver, session, config.clone()),
                            expect.receive_settings().and_then(|s| s.idle_timeout),
                        );
                        *cached = Some(entry);
                        Ok(Dispatch::Shared(connection))
                    }
                    sender @ Sender::Http1(..) => {
                        *cached = None;
                        Ok(Dispatch::Exclusive(sender, driver, session))
                    }
                }
            })
            .await
            .map_err(|_| Error::ConnectionTimeout)??;
            match connection {
                Dispatch::Shared(connection) => {
                    let head = deadline_after(options.first_byte_timeout);
                    let ready = until(head, connection.sender.clone().ready())
                        .await
                        .map_err(|_| Error::ConnectionReadTimeout)?;
                    match ready {
                        Ok(sender) => {
                            let session = connection.session.clone();
                            let (response, upload) = native_h2::response(
                                request,
                                sender,
                                head,
                                options,
                                connection.label,
                                &session,
                                connection,
                            )
                            .await?;
                            return Ok((response, upload, session));
                        }
                        Err(_) if retry => {
                            // Readiness failed before asking h2 to open a stream.
                            // The original request still owns its untouched body.
                            let mut cached = until(deadline, slot.lock())
                                .await
                                .map_err(|_| Error::ConnectionTimeout)?;
                            if cached
                                .as_ref()
                                .is_some_and(|cached| cached.owns(&connection))
                            {
                                *cached = None;
                            }
                        }
                        Err(error) => return Err(h2_exchange::h2_error(error)),
                    }
                }
                Dispatch::Exclusive(sender, driver, session) => {
                    return send_on(sender, driver, session, request, options).await;
                }
            }
        }
        return Err(Error::HttpProtocolError);
    }

    let (sender, driver, session) = until(
        deadline,
        connect(
            &authority,
            config,
            prefer_http2,
            callbacks,
            local,
            expect,
            push,
        ),
    )
    .await
    .map_err(|_| Error::ConnectionTimeout)??;
    send_on(sender, driver, session, request, options).await
}

pub(super) async fn send_proxy(
    mut request: Request<WasiBody>,
    proxy: &Endpoint,
    options: RequestOptions,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<(Response<WasiBody>, Option<Driver>, Option<Session>), Error> {
    let deadline = deadline_after(options.connect_timeout);
    let local = SocketOptions::for_request(&request);
    let expect = expect::Settings::for_request(&request);
    let stream = until(deadline, proxy.connect(local))
        .await
        .map_err(|_| Error::ConnectionTimeout)??;
    if request.uri().scheme_str() != Some("https") {
        if let Some(route) = request.extensions().get::<keep_alive::Route>() {
            let (tx, rx) = std::sync::mpsc::channel();
            let stream = expect::Io::reusable(stream, expect, rx);
            let (sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
            let socket = keep_alive::Connection::new(route, sender, drive(connection), tx, None);
            return Ok((socket.exchange(request, options).await?, None, None));
        }
        let (mut sender, connection) =
            http1::handshake(TokioIo::new(expect::Io::new(stream, expect.clone()))).await?;
        prepare_http1(&mut request, true)?;
        let (mut response, driver) =
            send_request(sender.send_request(request), drive(connection), options).await?;
        expect.restore(&mut response);
        return Ok((response, Some(driver), None));
    }

    let headers = super::http_fields::take_proxy(request.headers_mut(), |_, _| true)
        .map_err(|()| Error::HttpProtocolError)?;
    let origin = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?;
    let port = origin.port_u16().unwrap_or(443);
    // PlainTunnelingConnection finishes the proxy TCP connection before
    // issuing CONNECT. The outer Java request deadline covers CONNECT and TLS.
    let tunnel = connect_tunnel(stream, origin.host(), port, headers, false).await?;
    let stream = match tunnel {
        Tunnel::Established(stream) => stream,
        Tunnel::Rejected(response)
            if response.status() == StatusCode::PROXY_AUTHENTICATION_REQUIRED =>
        {
            return Ok((response, None, None));
        }
        Tunnel::Rejected(_) => return Err(Error::HttpProtocolError),
    };
    let (response, driver, session) = send_tunneled(
        request,
        options,
        stream,
        None,
        config,
        prefer_http2,
        callbacks,
    )
    .await?;
    Ok((response, driver, Some(session)))
}

pub(super) async fn send_tunneled(
    request: Request<WasiBody>,
    options: RequestOptions,
    stream: TokioIo<hyper::upgrade::Upgraded>,
    deadline: Option<time::Instant>,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<(Response<WasiBody>, Option<Driver>, Session), Error> {
    let expect = expect::Settings::for_request(&request);
    let origin = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?;
    let port = origin.port_u16().unwrap_or(443);
    let host = tls::host_name(origin.host());
    let (stream, session) = until(
        deadline,
        secure_tunnel(stream, host, port, config, prefer_http2, callbacks),
    )
    .await
    .map_err(|_| Error::ConnectionTimeout)??;
    let http2 = session.application == b"h2";
    if http2 && request.extensions().get::<Permit>().is_some() {
        send_h2_continue(request, options, stream, session, deadline).await
    } else {
        let (sender, driver) = until(
            deadline,
            protocol(stream, http2, expect, h2_exchange::wants_push(&request)),
        )
        .await
        .map_err(|_| Error::ConnectionTimeout)??;
        send_on(sender, driver, session, request, options).await
    }
}

#[derive(Clone)]
pub(super) struct TunnelChallenge;

pub(super) enum Tunnel {
    Established(TokioIo<hyper::upgrade::Upgraded>),
    Rejected(Response<WasiBody>),
}

pub(super) async fn connect_websocket_tunnel(
    proxy: &Endpoint,
    host: &str,
    port: u16,
    headers: HeaderMap,
    local: Option<SocketOptions>,
) -> Result<Tunnel, Error> {
    let stream = proxy.connect(local).await?;
    connect_tunnel(stream, host, port, headers, true).await
}

pub(super) async fn connect_tunnel(
    stream: TcpStream,
    host: &str,
    port: u16,
    mut headers: HeaderMap,
    exact_success: bool,
) -> Result<Tunnel, Error> {
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    let worker = wasmtime_wasi::runtime::spawn(connection.with_upgrades());
    let authority = format!("{host}:{port}");
    let target = Uri::builder()
        .authority(authority.as_str())
        .build()
        .map_err(|_| Error::HttpRequestUriInvalid)?;
    headers.insert(
        header::HOST,
        header::HeaderValue::from_str(&authority).map_err(|_| Error::HttpRequestUriInvalid)?,
    );
    let empty = || {
        http_body_util::Empty::<Bytes>::new()
            .map_err(|never| -> Error { match never {} })
            .boxed_unsync()
    };
    let mut request = Request::builder()
        .method(hyper::Method::CONNECT)
        .uri(target)
        .body(empty())
        .map_err(|_| Error::HttpRequestUriInvalid)?;
    *request.headers_mut() = headers;
    let mut response = sender.send_request(request).await?;
    if !response.status().is_success() || exact_success && response.status() != StatusCode::OK {
        // A rejected CONNECT carries a proxy response, without a TLS
        // session. Keep the HTTP/1 driver alive while its body is read.
        let (mut parts, body) = response.into_parts();
        parts.extensions.insert(TunnelChallenge);
        parts.extensions.insert(ConnectionLabel::new());
        let body = TimedBody::new(body.map_err(Error::from), None, worker).boxed_unsync();
        return Ok(Tunnel::Rejected(Response::from_parts(parts, body)));
    }
    let stream = hyper::upgrade::on(&mut response).await?;
    worker.await?;
    Ok(Tunnel::Established(TokioIo::new(stream)))
}

async fn connect(
    authority: &Authority,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
    local: Option<SocketOptions>,
    expect: expect::Settings,
    push: bool,
) -> Result<(Sender, Driver, Session), Error> {
    let (stream, session) =
        connect_stream(authority, config, prefer_http2, callbacks, local).await?;
    let http2 = session.application == b"h2";
    let (sender, driver) = protocol(stream, http2, expect, push).await?;
    Ok((sender, driver, session))
}

async fn protocol<S>(
    stream: S,
    http2: bool,
    expect: expect::Settings,
    push: bool,
) -> Result<(Sender, Driver), Error>
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    if http2 {
        let (sender, driver) = native_h2::handshake(
            stream,
            push,
            expect.header_limit(),
            expect.receive_settings(),
        )
        .await?;
        Ok((Sender::Http2(sender), driver))
    } else {
        let (tx, rx) = std::sync::mpsc::channel();
        let stream = expect::Io::reusable(stream, expect.clone(), rx);
        let (sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
        Ok((Sender::Http1(sender, expect, tx), drive(connection)))
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) trait HttpTransport: AsyncRead + AsyncWrite + Send + Unpin {}
#[cfg(any(windows, target_os = "macos"))]
impl<T: AsyncRead + AsyncWrite + Send + Unpin> HttpTransport for T {}
#[cfg(any(windows, target_os = "macos"))]
pub(super) type DirectStream = Box<dyn HttpTransport>;

#[cfg(not(any(windows, target_os = "macos")))]
pub(super) type DirectStream = SslStream<TcpStream>;
async fn connect_stream(
    authority: &Authority,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
    local: Option<SocketOptions>,
) -> Result<(DirectStream, Session), Error> {
    let host = tls::host_name(authority.host());
    let port = authority.port_u16().unwrap_or(443);
    connect_direct(host, port, config, prefer_http2, callbacks, local).await
}

pub(super) async fn connect_direct(
    host: &str,
    port: u16,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
    local: Option<SocketOptions>,
) -> Result<(DirectStream, Session), Error> {
    #[cfg(any(windows, target_os = "macos"))]
    if let Some((stream, session, _)) =
        native_tls::direct(host, port, config, prefer_http2, callbacks, local, false).await?
    {
        return Ok((stream, session));
    }
    let tcp = local_address::connect(host, port, local).await?;
    let (stream, session) = secure_stream(tcp, host, port, config, prefer_http2, callbacks).await?;
    #[cfg(any(windows, target_os = "macos"))]
    let stream = Box::new(stream) as DirectStream;
    Ok((stream, session))
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) type ProxyStream = DirectStream;
#[cfg(not(any(windows, target_os = "macos")))]
pub(super) type ProxyStream = SslStream<TokioIo<hyper::upgrade::Upgraded>>;

pub(super) async fn secure_tunnel(
    stream: TokioIo<hyper::upgrade::Upgraded>,
    host: &str,
    port: u16,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<(ProxyStream, Session), Error> {
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(rules) = native_tls::eligible(host, config, callbacks)? {
        let (channel, session) =
            native_tls::upgrade(stream, host, port, prefer_http2, &rules).await?;
        return Ok((Box::new(channel), session));
    }
    let (stream, session) =
        secure_stream(stream, host, port, config, prefer_http2, callbacks).await?;
    #[cfg(any(windows, target_os = "macos"))]
    let stream = Box::new(stream) as ProxyStream;
    Ok((stream, session))
}

async fn secure_stream<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    host: &str,
    port: u16,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<(SslStream<S>, Session), Error> {
    let (stream, session) = config
        .connect_with_callbacks(stream, host, port, prefer_http2, callbacks)
        .await?;
    let session = match session {
        Some(session) => session,
        None => tls::Session::capture(stream.ssl(), Some(host.to_owned()), i32::from(port))
            .map_err(tls_error)?,
    };
    Ok((stream, session))
}

async fn send_with_continue(
    request: Request<WasiBody>,
    options: RequestOptions,
    authority: &Authority,
    config: &ClientTls,
    callbacks: Option<&HandshakeCallbacks>,
    deadline: Option<time::Instant>,
) -> Result<(Response<WasiBody>, Option<Driver>, Session), Error> {
    let local = SocketOptions::for_request(&request);
    let (stream, session) = until(
        deadline,
        connect_stream(authority, config, true, callbacks, local),
    )
    .await
    .map_err(|_| Error::ConnectionTimeout)??;
    let http2 = session.application == b"h2";
    if !http2 {
        let expect = expect::Settings::for_request(&request);
        let (sender, driver) = until(deadline, protocol(stream, false, expect, false))
            .await
            .map_err(|_| Error::ConnectionTimeout)??;
        return send_on(sender, driver, session, request, options).await;
    }

    send_h2_continue(request, options, stream, session, deadline).await
}

async fn send_h2_continue<S>(
    request: Request<WasiBody>,
    options: RequestOptions,
    stream: S,
    session: Session,
    deadline: Option<time::Instant>,
) -> Result<(Response<WasiBody>, Option<Driver>, Session), Error>
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let expect = expect::Settings::for_request(&request);
    let (sender, driver) = until(
        deadline,
        native_h2::handshake(
            stream,
            h2_exchange::wants_push(&request),
            expect.header_limit(),
            expect.receive_settings(),
        ),
    )
    .await
    .map_err(|_| Error::ConnectionTimeout)??;
    let worker = Arc::new(wasmtime_wasi::runtime::spawn(driver));
    let head = deadline_after(options.first_byte_timeout);
    let sender = until(head, sender.ready())
        .await
        .map_err(|_| Error::ConnectionReadTimeout)?
        .map_err(h2_exchange::h2_error)?;
    let label = ConnectionLabel::new();
    let (response, upload) = h2_exchange::send(
        request,
        sender,
        head,
        options,
        worker.clone(),
        label,
        Some(&session),
    )
    .await?;
    Ok((
        label.attach(h2_exchange::wrap(response, options, worker)),
        upload,
        session,
    ))
}

async fn send_on(
    sender: Sender,
    driver: Driver,
    session: Session,
    mut request: Request<WasiBody>,
    options: RequestOptions,
) -> Result<(Response<WasiBody>, Option<Driver>, Session), Error> {
    let (response, driver) = match sender {
        Sender::Http1(mut sender, expect, tx) => {
            if let Some(route) = request.extensions().get::<keep_alive::Route>() {
                let socket =
                    keep_alive::Connection::new(route, sender, driver, tx, Some(session.clone()));
                return Ok((socket.exchange(request, options).await?, None, session));
            }
            prepare_http1(&mut request, false)?;
            let (mut response, driver) =
                send_request(sender.send_request(request), driver, options).await?;
            expect.restore(&mut response);
            (response, Some(driver))
        }
        Sender::Http2(sender) => {
            let worker = wasmtime_wasi::runtime::spawn(driver);
            let head = deadline_after(options.first_byte_timeout);
            let sender = until(head, sender.ready())
                .await
                .map_err(|_| Error::ConnectionReadTimeout)?
                .map_err(h2_exchange::h2_error)?;
            native_h2::response(
                request,
                sender,
                head,
                options,
                ConnectionLabel::new(),
                &session,
                Arc::new(worker),
            )
            .await?
        }
    };
    Ok((response, driver, session))
}

pub(super) fn prepare_http1(request: &mut Request<WasiBody>, absolute: bool) -> Result<(), Error> {
    expect::Attempt::connected(request);
    *request.version_mut() = Version::HTTP_11;
    if request.extensions().get::<ArchiveRequest>().is_some() {
        request_headers::prepare_http1(request)?;
    } else if !request.headers().contains_key(header::HOST) {
        let authority = request
            .uri()
            .authority()
            .ok_or(Error::HttpRequestUriInvalid)?;
        let host = header::HeaderValue::from_str(authority.as_str())
            .map_err(|_| Error::HttpRequestUriInvalid)?;
        request.headers_mut().insert(header::HOST, host);
    }
    if !absolute {
        *request.uri_mut() = Uri::builder()
            .path_and_query(
                request
                    .uri()
                    .path_and_query()
                    .map_or("/", |path| path.as_str()),
            )
            .build()
            .map_err(|_| Error::HttpRequestUriInvalid)?;
    }
    Ok(())
}

enum Dispatch {
    Shared(Arc<idle::Lease<pool::Connection>>),
    Exclusive(Sender, Driver, Session),
}

enum Sender {
    Http1(
        http1::SendRequest<WasiBody>,
        expect::Settings,
        std::sync::mpsc::Sender<expect::Settings>,
    ),
    Http2(h2::client::SendRequest<Bytes>),
}

fn drive(connection: impl Future<Output = hyper::Result<()>> + Send + 'static) -> Driver {
    Box::pin(async move { connection.await.map_err(http_error) })
}

async fn send_request(
    request: impl Future<Output = hyper::Result<Response<Incoming>>>,
    mut connection: Driver,
    options: RequestOptions,
) -> Result<(Response<WasiBody>, Driver), Error> {
    let mut head = pin!(until(deadline_after(options.first_byte_timeout), request));
    // Drive HTTP I/O until the head arrives. Dropping either future cancels its I/O.
    let (head, connection) = tokio::select! {
        head = &mut head => (head, Some(connection)),
        result = &mut connection => {
            drop(connection);
            let head = head.await;
            if !matches!(head, Ok(Ok(_))) {
                result?;
            }
            // A peer can finish a valid response while an unfinished request
            // body makes the HTTP/1 driver report an incomplete message.
            // The response body still reports its own decoding errors.
            (head, None)
        }
    };
    let head = head.map_err(|_| Error::ConnectionReadTimeout)??;
    let response = response_body(head, options);
    let driver = connection.unwrap_or_else(|| Box::pin(async { Ok(()) }));
    Ok((response, driver))
}

pub(super) fn response_body(
    response: Response<Incoming>,
    options: RequestOptions,
) -> Response<WasiBody> {
    timed_response(
        ConnectionLabel::new()
            .attach(response)
            .map(|body| body.map_err(http_error)),
        options,
        (),
    )
}

pub(super) fn timed_response<B, C>(
    response: Response<B>,
    options: RequestOptions,
    connection: C,
) -> Response<WasiBody>
where
    B: Body<Data = Bytes, Error = Error> + Send + Unpin + 'static,
    C: Send + Unpin + 'static,
{
    let delay = options.between_bytes_timeout;
    response.map(|body| TimedBody::new(body, delay, connection).boxed_unsync())
}

struct TimedBody<B, C> {
    body: B,
    timer: Option<(Pin<Box<Sleep>>, Duration)>,
    expired: bool,
    _connection: C,
}

impl<B, C> TimedBody<B, C> {
    fn new(body: B, delay: Option<Duration>, connection: C) -> Self {
        Self {
            body,
            timer: delay.map(|delay| (Box::pin(time::sleep(delay)), delay)),
            expired: false,
            _connection: connection,
        }
    }
}

impl<B, C> Body for TimedBody<B, C>
where
    B: Body<Data = Bytes, Error = Error> + Unpin,
    C: Unpin,
{
    type Data = Bytes;
    type Error = Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
        if self.expired {
            return Poll::Ready(None);
        }
        match Pin::new(&mut self.body).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => {
                if let Some((sleep, delay)) = &mut self.timer {
                    sleep.as_mut().reset(time::Instant::now() + *delay);
                }
                Poll::Ready(Some(Ok(frame)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending
                if self
                    .timer
                    .as_mut()
                    .is_some_and(|(sleep, _)| sleep.as_mut().poll(cx).is_ready()) =>
            {
                self.expired = true;
                Poll::Ready(Some(Err(Error::ConnectionReadTimeout)))
            }
            Poll::Pending => Poll::Pending,
        }
    }

    fn is_end_stream(&self) -> bool {
        self.expired || self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        if self.expired {
            SizeHint::with_exact(0)
        } else {
            self.body.size_hint()
        }
    }
}

fn tls_error(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    Error::Tls(io::Error::other(error))
}

fn http_error(error: hyper::Error) -> Error {
    if error.is_timeout() {
        Error::HttpResponseTimeout
    } else {
        Error::from(error)
    }
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use http_body_util::{Empty, Full};
    use hyper::{header, server::conn::http1 as server_http, service::service_fn};
    use hyper_util::rt::TokioExecutor;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn archive_response_has_no_implicit_header_or_body_deadline() {
        let (client, mut server) = tokio::io::duplex(2048);
        let peer = tokio::spawn(async move {
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(server.read_u8().await.unwrap());
            }
            time::sleep(Duration::from_secs(601)).await;
            server
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\na")
                .await
                .unwrap();
            time::sleep(Duration::from_secs(601)).await;
            server.write_all(b"b").await.unwrap();
        });
        let start = time::Instant::now();
        let (mut sender, connection) = http1::handshake(TokioIo::new(client)).await.unwrap();
        let request = Request::get("/").body(Empty::<Bytes>::new()).unwrap();
        let (response, driver) = send_request(
            sender.send_request(request),
            drive(connection),
            RequestOptions::default(),
        )
        .await
        .unwrap();
        let (body, result) = tokio::join!(response.into_body().collect(), driver);
        result.unwrap();
        peer.await.unwrap();
        assert_eq!(body.unwrap().to_bytes(), "ab");
        assert!(start.elapsed() >= Duration::from_secs(1202));
    }

    #[tokio::test(start_paused = true)]
    async fn archive_deadlines_preserve_explicit_limits_and_cancellation() {
        let delay = Duration::from_secs(601);
        let long = deadline_after(Some(Duration::from_secs(900)));
        until(long, time::sleep(delay)).await.unwrap();
        // The remaining budget of an absolute deadline is shared across phases.
        assert!(until(long, time::sleep(delay)).await.is_err());
        let pending = until(deadline_after(None), std::future::pending::<()>());
        assert!(time::timeout(delay, pending).await.is_err());
    }

    #[tokio::test]
    async fn preserves_a_final_response_when_the_peer_declines_the_request_body() {
        struct WaitingBody;

        impl hyper::body::Body for WaitingBody {
            type Data = Bytes;
            type Error = Error;

            fn poll_frame(
                self: Pin<&mut Self>,
                _: &mut std::task::Context<'_>,
            ) -> std::task::Poll<Option<Result<hyper::body::Frame<Bytes>, Error>>> {
                std::task::Poll::Pending
            }
        }

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut peer, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(peer.read_u8().await.unwrap());
            }
            let request = std::str::from_utf8(&request).unwrap();
            assert!(request.contains("expect: 100-continue\r\n"));
            peer.write_all(b"HTTP/1.1 417 Expectation Failed\r\nContent-Length: 8\r\nConnection: close\r\n\r\nrejected")
                .await.unwrap();
            peer.shutdown().await.unwrap();
        });

        let request = Request::post(format!("http://{address}/reject"))
            .header(header::EXPECT, "100-continue")
            .body(WaitingBody.boxed_unsync())
            .unwrap();
        let (response, driver) = send_cleartext(request, RequestOptions::default())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::EXPECTATION_FAILED);
        let (body, _) = tokio::join!(response.into_body().collect(), driver);
        assert_eq!(body.unwrap().to_bytes(), "rejected");
        server.await.unwrap();
    }

    #[tokio::test]
    async fn cleartext_uses_origin_form_and_retains_the_body_timeout() {
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let authority = socket.local_addr().unwrap();
        let server = wasmtime_wasi::runtime::spawn(async move {
            let (stream, _) = socket.accept().await.unwrap();
            let service = service_fn(move |request: Request<Incoming>| async move {
                assert_eq!(request.uri(), "/stream?part=1");
                assert_eq!(request.headers()[header::HOST], authority.to_string());
                Ok::<_, Infallible>(Response::new(OneFrameThenPending(false)))
            });
            server_http::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .await
                .unwrap();
        });
        let request = Request::get(format!("http://{authority}/stream?part=1"))
            .body(
                Empty::<Bytes>::new()
                    .map_err(|never| match never {})
                    .boxed_unsync(),
            )
            .unwrap();
        let options = RequestOptions {
            between_bytes_timeout: Some(Duration::from_millis(30)),
            ..RequestOptions::default()
        };
        let (response, connection) = send_cleartext(request, options).await.unwrap();
        let driver = wasmtime_wasi::runtime::spawn(connection);
        let mut body = response.into_body();
        assert!(body.frame().await.unwrap().unwrap().is_data());
        assert!(matches!(
            body.frame().await.unwrap(),
            Err(Error::ConnectionReadTimeout)
        ));
        drop((body, driver, server));
    }

    #[tokio::test]
    async fn delivers_the_first_https_frame_before_timing_out_the_body() {
        let (client, server) = tls::test_contexts();
        let (client_io, server_io) = tokio::io::duplex(16 * 1024);
        let server_task = tokio::spawn(async move {
            let ssl = Ssl::new(&server).unwrap();
            let mut stream = SslStream::new(ssl, server_io).unwrap();
            Pin::new(&mut stream).accept().await.unwrap();
            let service = service_fn(|request: Request<Incoming>| async move {
                assert_eq!(request.uri().path(), "/stream");
                Ok::<_, Infallible>(Response::new(OneFrameThenPending(false)))
            });
            server_http::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .await
        });
        let config = ClientTls {
            policy: None,
            default_client: false,
            anchors: None,
            platform_trust: false,
            packet_size: 0,
            context: ClientContext::Java(Some((client.into(), jca::TLS_1_2 | jca::TLS_1_3))),
            protocols: Some(jca::TLS_1_3),
            ciphers: None,
            server_names: None,
        };
        let stream = config
            .connect(client_io, "test.unjw", 443, false)
            .await
            .unwrap();
        assert_eq!(tls::session_names(stream.ssl()).0, "TLSv1.3");
        let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await.unwrap();
        let request = Request::builder()
            .uri("/stream")
            .header(header::HOST, "test.unjw")
            .body(
                Empty::<Bytes>::new()
                    .map_err(|never| match never {})
                    .boxed_unsync(),
            )
            .unwrap();
        let (mut response, driver) = send_request(
            sender.send_request(request),
            drive(connection),
            RequestOptions {
                first_byte_timeout: Some(Duration::from_secs(2)),
                between_bytes_timeout: Some(Duration::from_millis(100)),
                ..RequestOptions::default()
            },
        )
        .await
        .unwrap();
        let driver = tokio::spawn(driver);
        let body = response.body_mut();
        let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
        assert_eq!(&first[..], b"first frame");
        assert!(matches!(
            body.frame().await,
            Some(Err(Error::ConnectionReadTimeout))
        ));
        assert!(body.frame().await.is_none());
        driver.abort();
        server_task.abort();
    }

    #[tokio::test]
    async fn http2_push_keeps_tls_session_and_connection_label() {
        time::timeout(Duration::from_secs(5), async {
            let (client, server) = tls::test_contexts_with(|context| {
                context.set_alpn_select_callback(|_, offered| {
                    openssl::ssl::select_next_proto(b"\x02h2", offered)
                        .ok_or(openssl::ssl::AlpnError::NOACK)
                });
            });
            let (client_io, server_io) = tokio::io::duplex(16 * 1024);
            let peer = tokio::spawn(async move {
                let mut stream = SslStream::new(Ssl::new(&server).unwrap(), server_io).unwrap();
                Pin::new(&mut stream).accept().await.unwrap();
                let mut connection = h2::server::handshake(stream).await.unwrap();
                let (_, mut parent) = connection.accept().await.unwrap().unwrap();
                let request = Request::builder()
                    .uri("https://test.unjw/style")
                    .body(())
                    .unwrap();
                let mut child = parent.push_request(request).unwrap();
                parent.send_response(Response::new(()), true).unwrap();
                child.send_response(Response::new(()), true).unwrap();
                while connection.accept().await.is_some() {}
            });
            let config = ClientTls {
                policy: None,
                default_client: false,
                anchors: None,
                platform_trust: false,
                packet_size: 0,
                context: ClientContext::Java(Some((client.into(), jca::TLS_1_2 | jca::TLS_1_3))),
                protocols: None,
                ciphers: None,
                server_names: None,
            };
            let stream = config
                .connect(client_io, "test.unjw", 443, true)
                .await
                .unwrap();
            assert_eq!(stream.ssl().selected_alpn_protocol(), Some(&b"h2"[..]));
            let session =
                tls::Session::capture(stream.ssl(), Some("test.unjw".into()), 443).unwrap();
            let (sender, driver) = native_h2::handshake(stream, true, None, None)
                .await
                .unwrap();
            let shared = Arc::new(pool::Connection::new(
                sender,
                driver,
                session.clone(),
                config,
            ));
            let mut request = Request::builder()
                .uri("https://test.unjw/main")
                .body(
                    Empty::<Bytes>::new()
                        .map_err(|never| match never {})
                        .boxed_unsync(),
                )
                .unwrap();
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let handler: h2_exchange::PushHandler = Arc::new(move |_, response| {
                tx.send(response).unwrap();
            });
            request.extensions_mut().insert(handler);
            let label = shared.label;
            let (parent, _) = native_h2::response(
                request,
                shared.sender.clone().ready().await.unwrap(),
                Some(time::Instant::now() + Duration::from_secs(3)),
                RequestOptions::default(),
                label,
                &session,
                shared,
            )
            .await
            .unwrap();
            drop(parent);
            let child = rx.recv().await.unwrap().await.unwrap();
            assert_eq!(
                child.extensions().get::<ConnectionLabel>().unwrap().token(),
                label.token()
            );
            assert!(Arc::ptr_eq(
                child.extensions().get::<Session>().unwrap(),
                &session
            ));
            peer.abort();
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn closing_one_http2_body_does_not_close_the_shared_connection() {
        let (client, server) = tls::test_contexts_with(|context| {
            context.set_alpn_select_callback(|_, offered| {
                openssl::ssl::select_next_proto(b"\x02h2", offered)
                    .ok_or(openssl::ssl::AlpnError::NOACK)
            });
        });
        let (client_io, server_io) = tokio::io::duplex(16 * 1024);
        let server_task = tokio::spawn(async move {
            let mut stream = SslStream::new(Ssl::new(&server).unwrap(), server_io).unwrap();
            Pin::new(&mut stream).accept().await.unwrap();
            let service = service_fn(|request: Request<Incoming>| async move {
                let body = if request.uri().path() == "/held" {
                    OneFrameThenPending(false).boxed_unsync()
                } else {
                    Full::new(Bytes::from_static(b"second stream")).boxed_unsync()
                };
                Ok::<_, Infallible>(Response::new(body))
            });
            hyper::server::conn::http2::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(stream), service)
                .await
        });
        let config = ClientTls {
            policy: None,
            default_client: false,
            anchors: None,
            platform_trust: false,
            packet_size: 0,
            context: ClientContext::Java(Some((client.into(), jca::TLS_1_2 | jca::TLS_1_3))),
            protocols: None,
            ciphers: None,
            server_names: None,
        };
        let stream = config
            .connect(client_io, "test.unjw", 443, true)
            .await
            .unwrap();
        assert_eq!(stream.ssl().selected_alpn_protocol(), Some(&b"h2"[..]));
        let session = tls::Session::capture(stream.ssl(), Some("test.unjw".into()), 443).unwrap();
        let (sender, driver) = native_h2::handshake(stream, false, None, None)
            .await
            .unwrap();
        let shared = Arc::new(pool::Connection::new(sender, driver, session, config));
        let request = |path| {
            Request::builder()
                .uri(format!("https://test.unjw{path}"))
                .version(Version::HTTP_2)
                .body(
                    Empty::<Bytes>::new()
                        .map_err(|never| match never {})
                        .boxed_unsync(),
                )
                .unwrap()
        };
        let send = |path| {
            let request = request(path);
            let shared = Arc::clone(&shared);
            async move {
                let sender = shared.sender.clone().ready().await.unwrap();
                let deadline = Some(time::Instant::now() + Duration::from_secs(2));
                let (response, upload) = native_h2::response(
                    request,
                    sender,
                    deadline,
                    RequestOptions::default(),
                    shared.label,
                    &shared.session,
                    shared.clone(),
                )
                .await
                .unwrap();
                assert!(upload.is_none());
                response
            }
        };
        let mut held = Some(send("/held").await);
        let first = held
            .as_mut()
            .unwrap()
            .body_mut()
            .frame()
            .await
            .unwrap()
            .unwrap()
            .into_data()
            .unwrap();
        assert_eq!(&first[..], b"first frame");
        for close_held in [false, true] {
            if close_held {
                drop(held.take());
            }
            let other = send("/fast").await;
            assert_eq!(other.version(), Version::HTTP_2);
            let body = other.into_body().collect().await.unwrap().to_bytes();
            assert_eq!(&body[..], b"second stream");
        }
        server_task.abort();
    }

    struct OneFrameThenPending(bool);

    impl Body for OneFrameThenPending {
        type Data = Bytes;
        type Error = Infallible;

        fn poll_frame(
            mut self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
            if self.0 {
                Poll::Pending
            } else {
                self.0 = true;
                Poll::Ready(Some(Ok(Frame::data(Bytes::from_static(b"first frame")))))
            }
        }
    }
}
