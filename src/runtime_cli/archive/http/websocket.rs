//! Dedicated HTTP/1.1 WebSocket opening handshake and upgraded-stream ownership.

use crate::runtime_cli::MutexExt;
pub(in crate::runtime_cli::archive) mod frames;
pub(in crate::runtime_cli) mod wire;

use std::{
    collections::HashSet,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use http_body_util::{BodyExt, Empty};
use hyper::{
    HeaderMap, Request, StatusCode, Uri,
    body::Bytes,
    client::conn::http1,
    header::{self, HeaderName, HeaderValue},
    upgrade::Upgraded,
};
use hyper_util::rt::TokioIo;
use unjw::wasm::archive_runtime::{self as abi, Import, http_proxy, websocket as status};
use unjw_crypto::base64;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    sync::Notify,
    time,
};
use tokio_openssl::SslStream;
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef};
use wasmtime_wasi::runtime::{self, AbortOnDropJoinHandle};
use wasmtime_wasi_http::Error;

use super::{
    GuestArray, RequestData, asynchronous, authentication, char_array, cookies, decode, handshake,
    header_arrays, local_address,
    proxy::{AuthenticationRules, Endpoint},
    request_headers, string,
};
use crate::runtime_cli::{
    archive::{
        Runtime,
        crypto::{session, strings},
    },
    http_tls::{self, ClientTls, Session, Tunnel},
};

const VERSION: &str = "13";
const ACCEPT: &str = "sec-websocket-accept";
const EXTENSIONS: &str = "sec-websocket-extensions";
const KEY: &str = "sec-websocket-key";
const PROTOCOL: &str = "sec-websocket-protocol";
const VERSION_HEADER: &str = "sec-websocket-version";

use crate::runtime_cli::archive::Handle;
type Poll = (
    i32,
    i32,
    Option<Handle>,
    Option<GuestArray>,
    Option<GuestArray>,
    Option<GuestArray>,
);

enum Outcome {
    Open {
        stream: Upgraded,
        headers: HeaderMap,
        protocol: String,
        reply_on_error: bool,
    },
    Rejected {
        status: u16,
        address: String,
        headers: HeaderMap,
        body: Option<Vec<u16>>,
        session: Option<Session>,
    },
    Failure(i32, String),
}

struct Options {
    release: i32,
    host: String,
    tunnel_host: String,
    authority: String,
    address: String,
    target: String,
    port: u16,
    secure: bool,
    headers: HeaderMap,
    protocols: Vec<String>,
}

pub(in crate::runtime_cli::archive) struct Task {
    job: Mutex<Option<OpeningJob>>,
    completed: Arc<AtomicBool>,
    started: Arc<AtomicBool>,
}

struct OpeningJob {
    join: AbortOnDropJoinHandle<Outcome>,
    tls_callbacks: Option<Arc<handshake::Source>>,
    proxy: Option<Arc<cookies::Source>>,
}

enum Transport {
    Plain(TcpStream),
    Tls(SslStream<TcpStream>, Session),
    Proxy(TokioIo<Upgraded>),
    ProxyTls(SslStream<TokioIo<Upgraded>>, Session),
    Rejected(u16, HeaderMap),
}

struct Opening {
    options: Options,
    timeout: i64,
    connect_timeout: i64,
    local: Option<local_address::SocketOptions>,
    tls: Option<ClientTls>,
    tls_callbacks: Option<Arc<handshake::Source>>,
    proxy: Option<Arc<cookies::Source>>,
    select_proxy: bool,
    default_proxy: Option<DefaultProxy>,
    proxy_authentication: Option<Arc<asynchronous::ClientTasks>>,
}

struct DefaultProxy {
    endpoint: Endpoint,
    rules: AuthenticationRules,
}

struct Signal {
    completed: Arc<AtomicBool>,
    ready: Arc<Notify>,
}

impl Drop for Signal {
    fn drop(&mut self) {
        self.completed.store(true, Ordering::Release);
        self.ready.notify_one();
    }
}

impl Task {
    pub(in crate::runtime_cli::archive) fn completed(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.completed)
    }

    fn take(&self) -> Option<OpeningJob> {
        self.job.lock_unpoisoned().take()
    }
}

pub(in crate::runtime_cli::archive) fn link_pending<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    frames::link_pending(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::PollWebSocketWithClient.name(),
        move |mut caller: Caller<'_, T>,
              task: Handle,
              chars: GuestArray,
              fields: GuestArray,
              text: Rooted<StructRef>,
              session: Rooted<StructRef>| {
            let ((status, code, socket, message, headers, body), ssl) = poll(
                &mut caller,
                &task,
                &chars,
                &fields,
                (&text, &session),
                runtime,
            )?;
            Ok((status, code, socket, message, headers, body, ssl))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::StopWebSocketOpening.name(),
        move |mut caller: Caller<'_, T>, handle: Handle, interrupt: i32| {
            let task = object::<Task, _>(&caller, &handle)?;
            let Some(job) = task.take() else {
                return Ok(0);
            };
            if interrupt == 0 {
                runtime(caller.data_mut())
                    .stages
                    .websockets
                    .detach(job.join);
                Ok(0)
            } else {
                Ok(i32::from(task.started.load(Ordering::Acquire)))
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AbortWebSocket.name(),
        move |mut caller: Caller<'_, T>, handle: Handle| {
            let socket = object::<Arc<frames::Socket>, _>(&caller, &handle)?.clone();
            socket.abort();
            runtime(caller.data_mut()).stages.websockets.remove(&socket);
            Ok(())
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    frames::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::StartWebSocketWithCookies.name(),
        move |mut caller: Caller<'_, T>,
              address: GuestArray,
              headers: GuestArray,
              protocols: GuestArray,
              timeout: i64,
              connect_timeout: i64,
              direct: i32,
              release: i32,
              client: Rooted<StructRef>,
              fields: GuestArray| {
            start(
                &mut caller,
                OpeningInput {
                    address,
                    fields,
                    headers,
                    protocols,
                    timeout,
                    direct,
                    release,
                },
                client,
                connect_timeout,
                runtime,
            )
        },
    )?;
    Ok(())
}

struct OpeningInput {
    fields: GuestArray,
    address: GuestArray,
    headers: GuestArray,
    protocols: GuestArray,
    timeout: i64,
    direct: i32,
    release: i32,
}

fn start<T: 'static>(
    caller: &mut Caller<'_, T>,
    input: OpeningInput,
    client: Rooted<StructRef>,
    connect_timeout: i64,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<Handle> {
    let address = string(caller, &input.address)?;
    let headers = strings(caller, &input.headers)?;
    let protocols = strings(caller, &input.protocols)?;
    let options = Options::parse(
        &address,
        &headers,
        &protocols,
        input.timeout,
        input.release,
        request_headers::restrictions(runtime(caller.data_mut())),
        || input.release < 25 || runtime(caller.data_mut()).exception_details().non_socket,
    )
    .and_then(|options| options.route(&input, runtime(caller.data_mut())));
    let opening = match options {
        Ok((options, default_proxy)) => {
            let mut opening = Opening {
                options,
                timeout: input.timeout,
                connect_timeout,
                local: None,
                tls: None,
                tls_callbacks: None,
                proxy: None,
                select_proxy: input.direct == 0,
                default_proxy,
                proxy_authentication: None,
            };
            opening.local =
                local_address::SocketOptions::read(caller, &client, runtime, input.release)?;
            opening.proxy =
                cookies::register(caller, client, &input.address, &input.fields, runtime)?;
            if input.direct == 0
                && !opening
                    .proxy
                    .as_deref()
                    .is_some_and(cookies::Source::selects_proxy)
            {
                return finish_start(
                    caller,
                    Err((
                        status::UNSUPPORTED,
                        "WebSocket proxy selector unavailable".into(),
                    )),
                    runtime,
                );
            }
            if opening
                .proxy
                .as_deref()
                .is_some_and(cookies::Source::proxy_authenticates)
            {
                opening.proxy_authentication = Some(asynchronous::get_or_create(caller, &client)?);
            }
            if opening.options.secure {
                opening.tls = Some(super::tls_settings(caller, &client)?);
                opening.tls_callbacks =
                    handshake::register(caller, client, &input.address, runtime)?;
            }
            Ok(opening)
        }
        Err(error) => Err(error),
    };
    finish_start(caller, opening, runtime)
}

fn finish_start<T>(
    caller: &mut Caller<'_, T>,
    opening: std::result::Result<Opening, (i32, String)>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<Handle> {
    let tls_callbacks = opening
        .as_ref()
        .ok()
        .and_then(|opening| opening.tls_callbacks.clone());
    let proxy = opening
        .as_ref()
        .ok()
        .and_then(|opening| opening.proxy.clone());
    let completed = Arc::new(AtomicBool::new(false));
    let signal = Signal {
        completed: Arc::clone(&completed),
        ready: Arc::clone(&runtime(caller.data_mut()).stages.ready),
    };
    let started = Arc::new(AtomicBool::new(false));
    let running = Arc::clone(&started);
    let join = runtime::spawn(async move {
        let _signal = signal;
        match opening {
            Ok(opening) => {
                running.store(true, Ordering::Release);
                open(opening).await
            }
            Err((code, message)) => Outcome::Failure(code, message),
        }
    });
    let job = OpeningJob {
        join,
        tls_callbacks,
        proxy,
    };
    ExternRef::new(
        caller,
        Task {
            job: Mutex::new(Some(job)),
            completed,
            started,
        },
    )
}

fn object<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    crate::runtime_cli::archive::host_ref::<V, _>(caller, &handle, "invalid WebSocket state")
}

type PollSecurity<'a> = (&'a Rooted<StructRef>, &'a Rooted<StructRef>);

fn poll<T>(
    caller: &mut Caller<'_, T>,
    handle: &Handle,
    chars: &GuestArray,
    fields: &GuestArray,
    (text, template): PollSecurity<'_>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<(Poll, Option<Rooted<StructRef>>)> {
    let task = object::<Task, _>(caller, handle)?;
    if !task.completed.load(Ordering::Acquire) {
        return Ok(((status::PENDING, 0, None, None, None, None), None));
    }
    let job = task.take();
    let (outcome, callbacks, proxy) = match job {
        Some(job) => (runtime::in_tokio(job.join), job.tls_callbacks, job.proxy),
        None => (
            Outcome::Failure(status::IO, "WebSocket opening was cancelled".into()),
            None,
            None,
        ),
    };
    let mut ssl = None;
    let result = match outcome {
        Outcome::Open {
            stream,
            protocol,
            reply_on_error,
            headers,
        } => {
            // A nonempty array witness requests the successful handshake too.
            // Normal HttpClient sockets never copy those headers into Wasm.
            let response = if fields.len(&*caller)? != 0 {
                Some(header_arrays(caller, fields, chars, &headers)?)
            } else {
                None
            };
            let ready = Arc::clone(&runtime(caller.data_mut()).stages.ready);
            (
                status::OPEN,
                0,
                Some(ExternRef::new(
                    &mut *caller,
                    frames::Socket::new(stream, ready, reply_on_error),
                )?),
                Some(char_array(caller, chars, protocol.encode_utf16())?),
                response,
                None,
            )
        }
        Outcome::Failure(code, message) => {
            if code == status::TLS
                && let Some(callbacks) = callbacks
            {
                ssl = handshake::failure(caller, runtime, &callbacks);
            }
            if code == status::PROXY_CALLBACK
                && let Some(proxy) = proxy
            {
                ssl = cookies::failure(caller, runtime, &proxy);
            }
            (
                code,
                0,
                None,
                Some(char_array(caller, chars, message.encode_utf16())?),
                None,
                None,
            )
        }
        Outcome::Rejected {
            status: http_status,
            address,
            headers,
            body,
            session,
        } => {
            if let Some(session) = session {
                ssl = Some(session::guest(
                    caller,
                    session,
                    template,
                    text,
                    chars,
                    Some(runtime),
                    false,
                )?);
            }
            (
                status::REJECTED,
                i32::from(http_status),
                None,
                Some(char_array(caller, chars, address.encode_utf16())?),
                Some(header_arrays(caller, fields, chars, &headers)?),
                body.map(|body| char_array(caller, chars, body))
                    .transpose()?,
            )
        }
    };
    Ok((result, ssl))
}

impl Options {
    fn parse(
        address: &str,
        headers: &[Option<String>],
        protocols: &[Option<String>],
        timeout: i64,
        release: i32,
        restrictions: u8,
        include_address: impl FnOnce() -> bool,
    ) -> std::result::Result<Self, (i32, String)> {
        let invalid = |message| (status::ARGUMENT, message);
        let (address, target) =
            super::super::uri::websocket_target(address, include_address).map_err(invalid)?;
        let uri: Uri = target
            .parse()
            .map_err(|_| invalid(format!("invalid URI: {address}")))?;
        let authority = uri
            .authority()
            .ok_or_else(|| invalid(format!("unsupported URI {address}")))?;
        let secure = uri.scheme_str() == Some("https");
        if timeout < 0 {
            return Err(invalid("Invalid duration".into()));
        }
        let mut fields = HeaderMap::new();
        for pair in headers.chunks_exact(2) {
            let raw = pair[0].as_deref().unwrap_or("");
            let name = HeaderName::from_bytes(raw.as_bytes())
                .map_err(|_| invalid(format!("invalid header name: \"{raw}\"")))?;
            if matches!(
                name.as_str(),
                ACCEPT | EXTENSIONS | KEY | PROTOCOL | VERSION_HEADER
            ) {
                return Err(invalid(format!("Illegal header: {raw}")));
            }
            if request_headers::restricted(&name, restrictions) {
                return Err(invalid(format!("restricted header name: \"{raw}\"")));
            }
            let value = pair[1].as_deref().unwrap_or("");
            let value = crate::runtime_cli::http_fields::websocket_value(value)
                .ok_or_else(|| invalid(format!("invalid header value: \"{value}\"")))?;
            crate::runtime_cli::http_fields::append(&mut fields, name, value)
                .map_err(|()| invalid("Too many WebSocket request headers".into()))?;
        }
        let mut seen = HashSet::new();
        let mut offered = Vec::new();
        for entry in protocols {
            let name = entry.as_deref().unwrap_or("");
            if HeaderName::from_bytes(name.as_bytes()).is_err() {
                return Err(invalid(format!("Bad subprotocol syntax: {name}")));
            }
            if !seen.insert(name) {
                return Err(invalid(format!("Duplicating subprotocol: {name}")));
            }
            offered.push(name.to_owned());
        }
        Ok(Self {
            release,
            host: crate::runtime_cli::tls::host_name(authority.host()).to_owned(),
            tunnel_host: authority.host().to_owned(),
            authority: authority.as_str().to_owned(),
            address,
            target: uri
                .path_and_query()
                .map_or("/", |path| path.as_str())
                .to_owned(),
            port: authority
                .port_u16()
                .unwrap_or(if secure { 443 } else { 80 }),
            secure,
            headers: fields,
            protocols: offered,
        })
    }

    fn route(
        self,
        input: &OpeningInput,
        runtime: &Runtime,
    ) -> std::result::Result<(Self, Option<DefaultProxy>), (i32, String)> {
        let selected = if input.direct == 1 {
            let scheme = if self.secure { "https" } else { "http" };
            super::proxy::select(runtime, scheme, &self.tunnel_host, input.release)
                .map_err(|error| (status::ARGUMENT, error))?
        } else {
            None
        };
        let proxy = selected.and_then(|(kind, host, port)| {
            (kind == http_proxy::HTTP).then(|| DefaultProxy {
                endpoint: Endpoint::new(host, port),
                rules: AuthenticationRules::new(&runtime.properties),
            })
        });
        Ok((self, proxy))
    }
}

async fn open(opening: Opening) -> Outcome {
    let Opening {
        mut options,
        timeout,
        connect_timeout,
        local,
        tls,
        tls_callbacks,
        proxy,
        select_proxy,
        default_proxy,
        proxy_authentication,
    } = opening;
    if !crate::runtime_cli::network::permits_host(&options.host, options.port) {
        return Outcome::Failure(status::IO, "WebSocket destination denied".into());
    }
    let (endpoint, rules) = match (default_proxy, &proxy) {
        (Some(DefaultProxy { endpoint, rules }), _) => (Some(endpoint), Some(rules)),
        (None, Some(proxy)) if select_proxy => match proxy.proxy(&options.address).await {
            Ok(endpoint) => (endpoint, None),
            Err(error) => return Outcome::Failure(status::PROXY_CALLBACK, error.to_string()),
        },
        (None, _) => (None, None),
    };
    let rules = rules
        .as_ref()
        .or_else(|| proxy.as_ref().map(|source| source.proxy_rules()));
    let expected = match prepare_handshake(&mut options) {
        Ok(expected) => expected,
        Err(error) => return Outcome::Failure(status::IO, error.to_string()),
    };
    if let Some(source) = &proxy {
        match source
            .dispatch(&options.address, &options.headers, None, None)
            .await
        {
            Ok(fields) => source.apply(&mut options.headers, &fields),
            Err(_) => {
                return Outcome::Failure(status::PROXY_CALLBACK, "CookieHandler.get failed".into());
            }
        }
    }
    let Ok(proxy_headers) = crate::runtime_cli::http_fields::take_proxy(
        &mut options.headers,
        |name, value| {
            endpoint.as_ref().zip(rules).is_some_and(|(_, rules)| {
                *name != header::PROXY_AUTHORIZATION || rules.allows(true, value.as_bytes())
            })
        },
    ) else {
        return Outcome::Failure(status::IO, "Too many proxy headers".into());
    };
    let start = time::Instant::now();
    let deadline = |nanos| (nanos > 0).then(|| start + Duration::from_nanos(nanos as u64));
    let request_deadline = deadline(timeout);
    let connect_deadline = deadline(connect_timeout)
        .into_iter()
        .chain(request_deadline)
        .min();
    let connect = async {
        if let Some(endpoint) = &endpoint {
            let tunnel = connect_tunnel(
                endpoint,
                &options,
                proxy_headers,
                local,
                proxy_authentication.as_deref().zip(proxy.as_deref()),
            )
            .await?;
            return match tunnel {
                Tunnel::Established(stream) => match tls {
                    Some(tls) => http_tls::connect_websocket(
                        stream,
                        &options.host,
                        options.port,
                        &tls,
                        tls_callbacks.as_deref(),
                    )
                    .await
                    .map(|(stream, session)| Transport::ProxyTls(stream, session)),
                    None => Ok(Transport::Proxy(stream)),
                },
                Tunnel::Rejected(response) => Ok(Transport::Rejected(
                    response.status().as_u16(),
                    response.into_parts().0.headers,
                )),
            };
        }
        let stream = local_address::connect(&options.host, options.port, local).await?;
        match tls {
            Some(tls) => http_tls::connect_websocket(
                stream,
                &options.host,
                options.port,
                &tls,
                tls_callbacks.as_deref(),
            )
            .await
            .map(|(stream, session)| Transport::Tls(stream, session)),
            None => Ok(Transport::Plain(stream)),
        }
    };
    let transport = if let Some(deadline) = connect_deadline {
        match time::timeout_at(deadline, connect).await {
            Ok(result) => result,
            Err(_) => {
                return Outcome::Failure(status::CONNECT_TIMEOUT, "HTTP connect timed out".into());
            }
        }
    } else {
        connect.await
    };
    let transport = match transport {
        Ok(transport) => transport,
        Err(error @ Error::Tls(_)) => return Outcome::Failure(status::TLS, error.to_string()),
        Err(error @ Error::HttpProtocolError) if proxy_authentication.is_some() => {
            return Outcome::Failure(status::PROXY_CALLBACK, error.to_string());
        }
        Err(error) => return Outcome::Failure(status::IO, error.to_string()),
    };
    let upgrade = async {
        match transport {
            Transport::Plain(stream) => {
                exchange(stream, options, None, &expected, proxy.as_deref()).await
            }
            Transport::Tls(stream, session) => {
                exchange(stream, options, Some(session), &expected, proxy.as_deref()).await
            }
            Transport::Proxy(stream) => {
                exchange(stream, options, None, &expected, proxy.as_deref()).await
            }
            Transport::ProxyTls(stream, session) => {
                exchange(stream, options, Some(session), &expected, proxy.as_deref()).await
            }
            Transport::Rejected(407, headers) => Ok(Outcome::Rejected {
                status: 407,
                address: options.address,
                headers,
                body: None,
                session: None,
            }),
            Transport::Rejected(code, _) => Ok(Outcome::Failure(
                status::IO,
                format!("Tunnel failed, got: {code}"),
            )),
        }
    };
    let result = if let Some(deadline) = request_deadline {
        match time::timeout_at(deadline, upgrade).await {
            Ok(result) => result,
            Err(_) => return Outcome::Failure(status::TIMEOUT, "request timed out".into()),
        }
    } else {
        upgrade.await
    };
    match result {
        Ok(outcome) => outcome,
        Err(error) => Outcome::Failure(status::IO, error.to_string()),
    }
}

async fn connect_tunnel(
    endpoint: &Endpoint,
    options: &Options,
    headers: HeaderMap,
    local: Option<local_address::SocketOptions>,
    credentials: Option<(&asynchronous::ClientTasks, &cookies::Source)>,
) -> std::result::Result<Tunnel, Error> {
    let connect = |headers| {
        http_tls::connect_websocket_tunnel(
            endpoint,
            &options.tunnel_host,
            options.port,
            headers,
            local,
        )
    };
    let Some((client, source)) = credentials else {
        return connect(headers).await;
    };
    let request = RequestData::new(options.address.clone(), "GET", headers, None)
        .ok_or(Error::HttpRequestUriInvalid)?;
    let mut authentication =
        authentication::Exchange::for_tunnel(&client.proxy_authentication, source, endpoint);
    loop {
        let mut headers = request.headers.clone();
        authentication.apply(&request, &mut headers);
        let tunnel = connect(headers).await?;
        match tunnel {
            Tunnel::Established(_) => {
                authentication.accept();
                return Ok(tunnel);
            }
            Tunnel::Rejected(response)
                if response.status() == StatusCode::PROXY_AUTHENTICATION_REQUIRED =>
            {
                let (parts, body) = response.into_parts();
                if authentication
                    .response(&request, parts.status.as_u16(), &parts.headers)
                    .await?
                {
                    continue;
                }
                return Ok(Tunnel::Rejected(hyper::Response::from_parts(parts, body)));
            }
            Tunnel::Rejected(_) => return Ok(tunnel),
        }
    }
}

// CookieHandler.get sees the user headers and WebSocket headers, but not
// the transport-generated Host, Connection or Upgrade fields.
fn prepare_handshake(options: &mut Options) -> Result<String> {
    let mut bytes = [0; 16];
    crate::runtime_cli::entropy::rand_bytes(&mut bytes)?;
    let nonce = base64::encode_block(&bytes);
    let expected = crate::runtime_cli::http_upgrade::accept(&nonce)?;
    options.headers.try_insert(KEY, nonce.parse()?)?;
    options
        .headers
        .try_insert(VERSION_HEADER, HeaderValue::from_static(VERSION))?;
    if !options.protocols.is_empty() {
        options
            .headers
            .try_insert(PROTOCOL, options.protocols.join(", ").parse()?)?;
    }
    Ok(expected)
}

async fn exchange<S>(
    stream: S,
    mut options: Options,
    session: Option<Session>,
    expected: &str,
    source: Option<&cookies::Source>,
) -> Result<Outcome>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    let worker = runtime::spawn(connection.with_upgrades());
    options
        .headers
        .try_entry(header::HOST)?
        .or_insert(options.authority.parse()?);
    options
        .headers
        .try_insert(header::CONNECTION, HeaderValue::from_static("Upgrade"))?;
    options
        .headers
        .try_insert(header::UPGRADE, HeaderValue::from_static("websocket"))?;
    let mut request = Request::builder()
        .uri(&options.target)
        .body(Empty::<Bytes>::new())?;
    *request.headers_mut() = options.headers;
    let mut response = sender.send_request(request).await?;
    let encoding = if options.release == 11 {
        super::HeaderText::SignedByte
    } else {
        super::HeaderText::Latin1
    };
    if let Some(source) = source
        && source
            .dispatch(&options.address, response.headers(), Some(encoding), None)
            .await
            .is_err()
    {
        return Ok(Outcome::Failure(
            status::PROXY_CALLBACK,
            "CookieHandler.put failed".into(),
        ));
    }
    if response.status() == StatusCode::SWITCHING_PROTOCOLS {
        if let Some(protocol) = accepted(response.headers(), expected, &options.protocols) {
            let upgraded = hyper::upgrade::on(&mut response).await?;
            worker.await?;
            // TLS can flush a protocol close before aborting the upgraded
            // transport. Plain connections close directly on decoder failure.
            return Ok(Outcome::Open {
                stream: upgraded,
                protocol,
                reply_on_error: options.secure,
                headers: response.into_parts().0.headers,
            });
        }
    }
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await?.to_bytes();
    Ok(Outcome::Rejected {
        status: parts.status.as_u16(),
        address: options.address,
        body: Some(decode(&parts.headers, &bytes, options.release)?),
        headers: parts.headers,
        session,
    })
}

fn accepted(headers: &HeaderMap, expected: &str, protocols: &[String]) -> Option<String> {
    fn single<'a>(headers: &'a HeaderMap, name: &str) -> Option<Option<&'a str>> {
        let mut values = headers.get_all(name).iter();
        let first = values.next().map(HeaderValue::to_str).transpose().ok()?;
        if values.next().is_some() {
            return None;
        }
        Some(first)
    }

    if !single(headers, "upgrade")??.eq_ignore_ascii_case("websocket")
        || !single(headers, "connection")??.eq_ignore_ascii_case("upgrade")
        || single(headers, VERSION_HEADER)?.is_some_and(|version| version != VERSION)
        || headers.contains_key(EXTENSIONS)
        || single(headers, ACCEPT)??.trim() != expected
    {
        return None;
    }
    match single(headers, PROTOCOL)? {
        Some(protocol) if protocols.iter().any(|offered| offered == protocol) => {
            Some(protocol.into())
        }
        Some(_) => None,
        None => Some(String::new()),
    }
}
