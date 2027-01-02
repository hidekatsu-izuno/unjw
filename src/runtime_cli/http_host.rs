//! WASI HTTP host state and the per-request Java proxy routing extension.

use std::{future::Future, sync::Arc, time::Duration};

use http_body_util::{BodyExt, Empty};
use hyper::{
    Method, Request, Response, StatusCode, Uri,
    body::Bytes,
    client::conn::http1,
    header::{self, HeaderValue},
    http::uri::{Authority, Scheme},
    upgrade::Upgraded,
};
use hyper_util::rt::TokioIo;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    time,
};
use wasmtime::component::{Linker, ResourceTable};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};
use wasmtime_wasi_http::{
    DEFAULT_FORBIDDEN_HEADERS, Error, ForbiddenHeaderFilter, RequestOptions, WasiBody, WasiHttpCtx,
    WasiHttpCtxView, WasiHttpHooks, WasiHttpView,
};

use super::{
    archive::http::cleartext, http_tls, network, servlet_connection::RequestConnection,
    servlet_realm::Realm, servlet_routing,
};

pub(super) const ROUTING: &str = "unjw:http-routing/proxy";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

type Mounts = Arc<[(String, wasmtime_wasi::filesystem::Dir)]>;

pub(super) struct HostState {
    mounts: Option<Mounts>,
    wasi: WasiCtx,
    http: WasiHttpCtx,
    pub(super) table: ResourceTable,
    routing: Routing,
    pub(super) realm: Realm,
    pub(super) servlet_connection: RequestConnection,
    pub(super) servlet_routing: servlet_routing::Routing,
    pub(super) network: network::Network,
    pub(super) datagrams: super::datagrams::Datagrams,
    pub(super) timezone: super::timezone::Output,
    pub(super) native_memory: super::native_memory::Memory,
    pub(super) file_locks: super::file_locks::Locks,
    pub(super) direct_files: super::file_channel::direct::Files,
    pub(super) container_metrics: Option<super::container_metrics::Snapshot>,
    pub(super) zip_streams: super::zip_stream::Streams,
    pub(super) terminal_echo: super::terminal_echo::Echo,
    pub(super) signals: super::signals::Signals,
}

impl unjw_servlet::Host for HostState {
    fn connection(&self) -> &RequestConnection {
        &self.servlet_connection
    }

    fn routes(&mut self) -> (&mut servlet_routing::Routing, &RequestConnection) {
        (&mut self.servlet_routing, &self.servlet_connection)
    }

    fn realm(&self) -> &Realm {
        &self.realm
    }

    fn realm_mut(&mut self) -> &mut Realm {
        &mut self.realm
    }
}

impl HostState {
    pub(super) fn new(wasi: WasiCtx) -> Self {
        Self {
            wasi,
            mounts: None,
            http: WasiHttpCtx::new(),
            table: ResourceTable::new(),
            routing: Routing::default(),
            realm: Realm::default(),
            servlet_connection: RequestConnection::default(),
            servlet_routing: servlet_routing::Routing::default(),
            network: network::Network::default(),
            datagrams: super::datagrams::Datagrams::default(),
            timezone: super::timezone::Output::default(),
            native_memory: super::native_memory::Memory::default(),
            file_locks: super::file_locks::Locks::default(),
            direct_files: super::file_channel::direct::Files::default(),
            container_metrics: None,
            zip_streams: super::zip_stream::Streams::default(),
            terminal_echo: super::terminal_echo::Echo::default(),
            signals: super::signals::Signals::default(),
        }
    }

    // Preopens are fixed for this WasiCtx. Keep owned directories, never
    // ResourceTable indices, and leave each operation's access checks intact.
    pub(super) fn mounts(&mut self) -> wasmtime::Result<&Mounts> {
        if self.mounts.is_none() {
            self.mounts = Some(super::unix_filesystem::mounts(self)?.into());
        }
        Ok(self.mounts.as_ref().expect("initialized above"))
    }

    pub(super) fn link(linker: &mut Linker<Self>) -> anyhow::Result<()> {
        wasmtime_wasi::p2::add_to_linker_async(linker)?;
        wasmtime_wasi_http::p2::add_only_http_to_linker_async(linker)?;
        Realm::link(linker)?;
        super::unix_filesystem::link(linker)?;
        super::heap::link(linker)?;
        network::link(linker)?;
        super::timezone::link(linker)?;
        super::native_memory::link(linker)?;
        super::file_channel::link_component(linker)?;
        super::file_channel::direct::link(linker)?;
        super::file_channel::copy::link(linker)?;
        super::file_locks::link(linker)?;
        super::container_metrics::link(linker)?;
        super::checksum::link(linker)?;
        super::zip_stream::link(linker)?;
        super::terminal_echo::link(linker)?;
        super::signals::link(linker)?;
        linker.instance(ROUTING)?.func_wrap(
            "select",
            |mut store, (authority, authorization): (String, String)| {
                let selected = store.data_mut().routing.select(&authority, &authorization);
                Ok((if selected { 0_i32 } else { -1_i32 },))
            },
        )?;
        Ok(())
    }
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl WasiHttpView for HostState {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        WasiHttpCtxView {
            ctx: &mut self.http,
            table: &mut self.table,
            hooks: &mut self.routing,
        }
    }
}

#[derive(Default)]
pub(super) struct Routing {
    next: Option<ProxyRoute>,
    tls: http_tls::ClientTls,
    secure_pool: Arc<http_tls::Pool>,
    clear_pool: Arc<cleartext::Pool>,
}

struct ProxyRoute {
    authority: Authority,
    authorization: Option<HeaderValue>,
}

impl Routing {
    fn select(&mut self, authority: &str, authorization: &str) -> bool {
        self.next = None;
        if authority.is_empty() {
            return authorization.is_empty();
        }
        let Ok(authority) = authority.parse::<Authority>() else {
            return false;
        };
        if authority.host().is_empty()
            || authority.as_str().contains('@')
            || authority.port_u16().is_none_or(|port| port == 0)
        {
            return false;
        }
        let authorization = if authorization.is_empty() {
            None
        } else {
            let Ok(mut value) = HeaderValue::from_str(authorization) else {
                return false;
            };
            value.set_sensitive(true);
            Some(value)
        };
        self.next = Some(ProxyRoute {
            authority,
            authorization,
        });
        true
    }
}

type Io = Box<dyn Future<Output = Result<(), Error>> + Send>;
type Outgoing = Box<dyn Future<Output = Result<(Response<WasiBody>, Io), Error>> + Send>;

impl WasiHttpHooks for Routing {
    fn forbidden_header_filter(&mut self) -> ForbiddenHeaderFilter {
        Arc::new(|name| {
            name != header::PROXY_AUTHENTICATE && DEFAULT_FORBIDDEN_HEADERS.contains(name)
        })
    }

    fn send_request(
        &mut self,
        mut request: Request<WasiBody>,
        options: Option<RequestOptions>,
        _finished: Io,
    ) -> Outgoing {
        if !crate::runtime_cli::network::allowed() {
            return Box::new(async { Err(Error::HttpRequestDenied) });
        }
        request.headers_mut().remove(header::PROXY_AUTHENTICATE);
        request.headers_mut().remove(header::PROXY_AUTHORIZATION);
        let route = self.next.take();
        let tls = self.tls.clone();
        let secure_pool = self.secure_pool.clone();
        let clear_pool = self.clear_pool.clone();
        Box::new(async move {
            // WASI HTTP supplies transport defaults. Java archive clients
            // share the transport but use their own request deadline.
            let mut options = options.unwrap_or_default();
            options.connect_timeout.get_or_insert(DEFAULT_TIMEOUT);
            options.first_byte_timeout.get_or_insert(DEFAULT_TIMEOUT);
            options.between_bytes_timeout.get_or_insert(DEFAULT_TIMEOUT);
            let authority = request
                .uri()
                .authority()
                .ok_or(Error::HttpRequestUriInvalid)?;
            if authority.host().is_empty() || authority.as_str().contains('@') {
                return Err(Error::HttpRequestUriInvalid);
            }
            network::check_http_target(request.uri())?;
            // WASI HTTP 0.2 has no version selector. Leave explicit upgrades
            // and CONNECT alone, and never offer h2c to a forward proxy.
            let prefer_h2 = request.method() != Method::CONNECT
                && !request.headers().contains_key(header::UPGRADE)
                && !request.headers().contains_key(header::CONNECTION)
                && !request.headers().contains_key("http2-settings");
            if let Some(route) = route {
                return send_via_proxy(request, options, route, &tls, prefer_h2).await;
            }
            let (response, driver) = if request.uri().scheme() == Some(&Scheme::HTTPS) {
                let (response, driver, _) =
                    http_tls::send(request, options, &tls, prefer_h2, Some(&secure_pool), None)
                        .await?;
                (response, driver)
            } else if prefer_h2 {
                cleartext::send(request, options, Some(&clear_pool), true).await?
            } else {
                let (response, driver) = http_tls::send_cleartext(request, options).await?;
                (response, Some(driver))
            };
            Ok((response, component_io(driver)))
        })
    }
}

fn component_io(driver: Option<http_tls::Driver>) -> Io {
    Box::new(async move {
        if let Some(driver) = driver {
            driver.await?;
        }
        Ok(())
    })
}

async fn connect_proxy(authority: &Authority) -> std::io::Result<TcpStream> {
    let port = authority.port_u16().ok_or(std::io::ErrorKind::InvalidInput)?;
    let addresses = network::endpoints((super::tls::host_name(authority.host()), port)).await?;
    TcpStream::connect(addresses.as_slice()).await
}

async fn send_via_proxy(
    mut request: Request<WasiBody>,
    options: RequestOptions,
    route: ProxyRoute,
    tls: &http_tls::ClientTls,
    prefer_h2: bool,
) -> Result<(Response<WasiBody>, Io), Error> {
    let destination = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?;
    let connect_timeout = options.connect_timeout.unwrap_or(DEFAULT_TIMEOUT);
    if request.uri().scheme() != Some(&Scheme::HTTPS) {
        request.headers_mut().remove(header::PROXY_AUTHORIZATION);
        if let Some(authorization) = route.authorization {
            request
                .headers_mut()
                .insert(header::PROXY_AUTHORIZATION, authorization);
        }
        let (sender, io) = time::timeout(connect_timeout, async {
            let stream = connect_proxy(&route.authority)
                .await
                .map_err(Error::Connect)?;
            open(stream).await
        })
        .await
        .map_err(|_| Error::ConnectionTimeout)??;
        return send(sender, io, request, options).await;
    }

    let host = destination.host();
    let port = destination.port_u16().unwrap_or(443);
    let target = format!("{host}:{port}");
    let target = target
        .parse::<Authority>()
        .map_err(|_| Error::HttpRequestUriInvalid)?;
    let deadline = time::Instant::now() + connect_timeout;
    let stream = match time::timeout_at(deadline, tunnel(route, target))
        .await
        .map_err(|_| Error::ConnectionTimeout)??
    {
        Tunnel::Established(stream) => stream,
        Tunnel::Refused(response, io) => return Ok((response, io)),
    };
    let (mut response, driver, _) = http_tls::send_tunneled(
        request,
        options,
        TokioIo::new(stream),
        Some(deadline),
        tls,
        prefer_h2,
        None,
    )
    .await?;
    let io = component_io(driver);
    // The response came from the TLS origin, so it cannot challenge the proxy.
    response.headers_mut().remove(header::PROXY_AUTHENTICATE);
    Ok((response, io))
}

enum Tunnel {
    Established(Upgraded),
    Refused(Response<WasiBody>, Io),
}

async fn tunnel(route: ProxyRoute, target: Authority) -> Result<Tunnel, Error> {
    let stream = connect_proxy(&route.authority)
        .await
        .map_err(Error::Connect)?;
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    let worker = wasmtime_wasi::runtime::spawn(connection.with_upgrades());
    let mut request = Request::builder()
        .method(Method::CONNECT)
        .header(header::HOST, target.as_str())
        .uri(
            Uri::from_parts({
                let mut parts = hyper::http::uri::Parts::default();
                parts.authority = Some(target);
                parts
            })
            .map_err(|_| Error::HttpRequestUriInvalid)?,
        );
    if let Some(authorization) = route.authorization {
        request = request.header(header::PROXY_AUTHORIZATION, authorization);
    }
    let request = request
        .body(Empty::<Bytes>::new())
        .map_err(|_| Error::HttpRequestUriInvalid)?;
    let mut response = sender.send_request(request).await?;
    if !response.status().is_success() {
        if response.status() != StatusCode::PROXY_AUTHENTICATION_REQUIRED {
            return Err(Error::HttpUpgradeFailed);
        }
        return Ok(Tunnel::Refused(
            response.map(|body| body.map_err(Error::from).boxed_unsync()),
            Box::new(async move { worker.await.map_err(Error::from) }),
        ));
    }
    let stream = hyper::upgrade::on(&mut response).await?;
    worker.await?;
    Ok(Tunnel::Established(stream))
}

async fn open(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
) -> Result<(http1::SendRequest<WasiBody>, Io), Error> {
    let (sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    let worker = wasmtime_wasi::runtime::spawn(connection);
    Ok((
        sender,
        Box::new(async move { worker.await.map_err(Error::from) }),
    ))
}

async fn send(
    mut sender: http1::SendRequest<WasiBody>,
    io: Io,
    request: Request<WasiBody>,
    options: RequestOptions,
) -> Result<(Response<WasiBody>, Io), Error> {
    let response = time::timeout(
        options.first_byte_timeout.unwrap_or(DEFAULT_TIMEOUT),
        sender.send_request(request),
    )
    .await
    .map_err(|_| Error::ConnectionReadTimeout)??;
    Ok((
        response.map(|body| body.map_err(Error::from).boxed_unsync()),
        io,
    ))
}

#[cfg(test)]
mod tests;
