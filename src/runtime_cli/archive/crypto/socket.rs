//! Connected Java streams over host TCP and OpenSSL.

mod options;
mod proxy;
mod standalone;
mod typed;
mod wire;

use std::{
    future::Future,
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr},
    pin::Pin,
    sync::{
        Arc, Mutex as SyncMutex, OnceLock,
        atomic::{AtomicBool, AtomicI32, Ordering},
    },
    task::{Context as TaskContext, Poll, Wake, Waker},
    time::Duration,
};

use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca, socket as op};
use openssl::ssl::{Error, ErrorCode};
use tokio::{
    io::{self as tio, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{Mutex, Notify, OwnedRwLockReadGuard, OwnedRwLockWriteGuard, watch},
    time,
};
use tokio_openssl::SslStream;
use wasmtime::{Caller, ExternRef, Linker, OwnedRooted, Result, Rooted, StructRef, error::Context};
use wasmtime_wasi::runtime::in_tokio;

use super::{
    GuestArray, Handle, engine,
    settings::{Settings, Update},
    ssl_settings, string,
};
use crate::runtime_cli::{
    MutexExt,
    archive::{http::char_array, structured::take_bytes},
    http_io::{GuestBytes, bytes_array},
    tls::{self, verification},
};
use wire::{Transport, Wire};

type SocketResult<T> = std::result::Result<T, i32>;
const BLOCK: usize = 16 * 1024;
type Channel = Box<dyn Duplex + Send + Unpin>;
trait Duplex: AsyncRead + AsyncWrite {}
impl<T: AsyncRead + AsyncWrite> Duplex for T {}

struct Common {
    configuration: SyncMutex<Configuration>,
    tcp_options: SyncMutex<options::Options>,
    timeout: Arc<AtomicI32>,
    closed: watch::Sender<bool>,
}

#[derive(Clone)]
struct Configuration {
    tls: Option<Settings>,
    client: bool,
}

impl Common {
    fn new(configuration: Configuration) -> Self {
        Self {
            configuration: SyncMutex::new(configuration),
            tcp_options: SyncMutex::default(),
            timeout: Arc::new(AtomicI32::new(0)),
            closed: watch::channel(false).0,
        }
    }

    fn is_closed(&self) -> bool {
        *self.closed.borrow()
    }

    async fn waiting<T>(
        &self,
        timeout: i32,
        operation: impl Future<Output = SocketResult<T>>,
    ) -> SocketResult<T> {
        let mut closed = self.closed.subscribe();
        tokio::select! {
            biased;
            _ = closed.wait_for(|closed| *closed) => Err(op::CLOSED),
            result = timed(timeout, operation) => result,
        }
    }

    fn timeout(&self) -> i32 {
        self.timeout.load(Ordering::Relaxed)
    }
}

async fn timed<T>(
    timeout: i32,
    operation: impl Future<Output = SocketResult<T>>,
) -> SocketResult<T> {
    if timeout == 0 {
        operation.await
    } else {
        time::timeout(Duration::from_millis(timeout as u64), operation)
            .await
            .map_err(|_| op::TIMEOUT)?
    }
}

pub(in crate::runtime_cli::archive) struct Socket {
    common: Common,
    phase: Mutex<Phase>,
    endpoints: SyncMutex<Option<Endpoints>>,
    // Keep the assigned local port visible even after dropping an unconnected socket.
    bound: OnceLock<SocketAddr>,
    proxy: OnceLock<proxy::Proxy>,
    layer: SyncMutex<Option<Layer>>,
    session: SyncMutex<Option<Arc<tls::Session>>>,
    handshake_session: SyncMutex<Option<Arc<tls::Session>>>,
    empty_session: OnceLock<Arc<tls::Session>>,
    tls_pending: OnceLock<Arc<AtomicI32>>,
    input: watch::Sender<InputState>,
    output_shutdown: AtomicBool,
    close_sent: AtomicBool,
    handshake_started: AtomicBool,
    peer_check: SyncMutex<PeerCheck>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputState {
    Open,
    PeerClosed,
    Shutdown,
}

enum PeerCheck {
    Off,
    Required,
    Pending(openssl::pkey::PKey<openssl::pkey::Public>),
}

struct Layer {
    original: Arc<Socket>,
    auto_close: bool,
    dirty: bool,
    _exclusive: OwnedRwLockWriteGuard<()>,
}

impl Layer {
    fn abort(&self) {
        self.original.common.closed.send_replace(true);
        if let Some(tcp) = self.original.release_transport() {
            tcp.shutdown();
        }
        if let Ok(mut phase) = self.original.phase.try_lock() {
            *phase = Phase::Failed(op::CLOSED);
        }
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        if self.auto_close || self.dirty {
            self.abort();
        }
    }
}

struct Endpoints {
    host: String,
    peer_name: Option<String>,
    peer_object: Option<Arc<OwnedRooted<StructRef>>>,
    peer: SocketAddr,
    local: SocketAddr,
    tcp: Option<Arc<Transport>>,
}

enum Phase {
    Fresh,
    Bound(tokio::net::TcpSocket),
    Connected(Vec<u8>),
    Handshake(SslStream<Wire>),
    Verifying(VerificationStep),
    Open(Arc<Streams>),
    Failed(i32),
}

struct VerificationStep {
    worker: verification::Worker<(SslStream<Wire>, Poll<Result<(), Error>>)>,
    ready: Arc<HandshakeReady>,
}

#[derive(Default)]
struct HandshakeReady(Notify);

impl Wake for HandshakeReady {
    fn wake(self: Arc<Self>) {
        self.0.notify_one();
    }
}

struct Streams {
    reader: Mutex<tio::ReadHalf<Channel>>,
    writer: Mutex<tio::WriteHalf<Channel>>,
    session: Option<Arc<tls::Session>>,
}

impl Streams {
    fn new(channel: Channel, session: Option<Arc<tls::Session>>) -> Arc<Self> {
        let (reader, writer) = tio::split(channel);
        Arc::new(Self {
            reader: Mutex::new(reader),
            writer: Mutex::new(writer),
            session,
        })
    }
}

impl Socket {
    fn new(configuration: Configuration) -> Self {
        Self {
            common: Common::new(configuration),
            phase: Mutex::new(Phase::Fresh),
            bound: OnceLock::new(),
            proxy: OnceLock::new(),
            endpoints: SyncMutex::new(None),
            layer: SyncMutex::new(None),
            session: SyncMutex::new(None),
            handshake_session: SyncMutex::new(None),
            empty_session: OnceLock::new(),
            tls_pending: OnceLock::new(),
            input: watch::channel(InputState::Open).0,
            output_shutdown: AtomicBool::new(false),
            close_sent: AtomicBool::new(false),
            handshake_started: AtomicBool::new(false),
            peer_check: SyncMutex::new(PeerCheck::Off),
        }
    }

    fn install(
        &self,
        phase: &mut Phase,
        stream: TcpStream,
        host: String,
        peer_object: Option<OwnedRooted<StructRef>>,
    ) -> SocketResult<()> {
        let peer = stream.peer_addr().map_err(io_status)?;
        self.install_peer(phase, stream, host, peer_object, peer, Vec::new())
    }

    fn install_peer(
        &self,
        phase: &mut Phase,
        stream: TcpStream,
        host: String,
        peer_object: Option<OwnedRooted<StructRef>>,
        peer: SocketAddr,
        consumed: Vec<u8>,
    ) -> SocketResult<()> {
        let local = stream.local_addr().map_err(io_status)?;
        let tcp = Some(Arc::new(Transport::new(stream)));
        let numeric = host
            .trim_matches(['[', ']'])
            .split('%')
            .next()
            .unwrap_or(&host);
        let peer_name =
            (!numeric.contains(':') && numeric.parse::<IpAddr>().is_err()).then(|| host.clone());
        *self.endpoints.lock_unpoisoned() = Some(Endpoints {
            host,
            peer_name,
            peer_object: peer_object.map(Arc::new),
            peer,
            local,
            tcp,
        });
        *phase = Phase::Connected(consumed);
        Ok(())
    }

    fn layered(
        original: Arc<Self>,
        configuration: Configuration,
        host: Option<String>,
        consumed: Vec<u8>,
        auto_close: bool,
    ) -> SocketResult<Self> {
        if original
            .common
            .configuration
            .lock_unpoisoned()
            .tls
            .is_some()
        {
            return Err(op::ARGUMENT);
        }
        let endpoints = original.endpoints.lock_unpoisoned();
        let endpoint = endpoints.as_ref().ok_or(op::UNCONNECTED)?;
        let tcp = endpoint.tcp.as_ref().ok_or(op::CLOSED)?;
        let exclusive = tcp.open_layer().ok_or(op::LAYER_BUSY)?;
        if original.common.is_closed() {
            return Err(op::CLOSED);
        }
        if *original.input.borrow() != InputState::Open || original.output_closed() {
            return Err(op::SHUTDOWN);
        }
        let new_endpoint = Endpoints {
            host: host
                .filter(|host| !host.is_empty())
                .unwrap_or_else(|| endpoint.host.clone()),
            peer_name: endpoint.peer_name.clone(),
            peer_object: endpoint.peer_object.clone(),
            peer: endpoint.peer,
            local: endpoint.local,
            tcp: Some(Arc::clone(tcp)),
        };
        drop(endpoints);
        let mut socket = Self::new(configuration);
        socket.common.timeout = Arc::clone(&original.common.timeout);
        *socket.phase.get_mut() = Phase::Connected(consumed);
        *socket.endpoints.get_mut_unpoisoned() = Some(new_endpoint);
        *socket.layer.get_mut_unpoisoned() = Some(Layer {
            original,
            auto_close,
            dirty: false,
            _exclusive: exclusive,
        });
        Ok(socket)
    }

    fn transport(&self) -> SocketResult<Arc<Transport>> {
        let endpoints = self.endpoints.lock_unpoisoned();
        endpoints
            .as_ref()
            .ok_or(op::UNCONNECTED)?
            .tcp
            .clone()
            .ok_or(op::CLOSED)
    }

    fn secure(&self) -> bool {
        self.common
            .configuration
            .lock_unpoisoned()
            .tls
            .is_some()
    }

    fn plain_io(&self) -> SocketResult<Option<OwnedRwLockReadGuard<()>>> {
        if self.secure() {
            return Ok(None);
        }
        self.transport()?
            .open_plain()
            .map(Some)
            .ok_or(op::LAYER_BUSY)
    }

    async fn connect(&self, host: &str, port: u16, timeout: i32) -> SocketResult<()> {
        if !crate::runtime_cli::network::allowed() {
            return Err(op::CONNECT);
        }
        self.common
            .waiting(timeout, async {
                let mut phase = self.phase.lock().await;
                if !matches!(*phase, Phase::Fresh | Phase::Bound(_)) {
                    return Err(op::CONNECT);
                }
                if let Some(proxy) = self.proxy.get() {
                    return proxy.connect(self, &mut phase, host, port, None).await;
                }
                let addresses = crate::runtime_cli::network::endpoints((tls::host_name(host), port))
                    .await
                    .map_err(|_| op::BAD_HOST)?;
                self.connect_candidates(&mut phase, addresses, None, host, None)
                    .await
            })
            .await
    }

    async fn connect_candidates(
        &self,
        phase: &mut Phase,
        addresses: impl Iterator<Item = SocketAddr>,
        local: Option<SocketAddr>,
        host: &str,
        peer_object: Option<OwnedRooted<StructRef>>,
    ) -> SocketResult<()> {
        let stream = self.dial(phase, addresses, local).await?;
        self.install(phase, stream, host.to_owned(), peer_object)
    }

    async fn dial(
        &self,
        phase: &mut Phase,
        addresses: impl Iterator<Item = SocketAddr>,
        local: Option<SocketAddr>,
    ) -> SocketResult<TcpStream> {
        let mut failure = op::BAD_HOST;
        for address in addresses {
            if !crate::runtime_cli::network::permits(address) {
                failure = op::CONNECT;
                continue;
            }
            let socket = if let Some(bound) = self.bound.get() {
                if bound.is_ipv4() != address.is_ipv4() {
                    failure = op::CONNECT;
                    continue;
                }
                // Move the actual descriptor into connect(), retaining both the
                // port reservation and any options applied after bind().
                let Phase::Bound(socket) = std::mem::replace(phase, Phase::Failed(op::CONNECT))
                else {
                    return Err(op::CONNECT);
                };
                socket
            } else {
                let socket = self
                    .common
                    .tcp_options
                    .lock_unpoisoned()
                    .open(address, false)
                    .map_err(io_status)?;
                if let Some(local) = local {
                    if !crate::runtime_cli::network::permits(local) {
                        return Err(op::BIND);
                    }
                    socket.bind(local).map_err(|_| op::BIND)?;
                }
                socket
            };
            match socket.connect(address).await {
                Ok(stream) => return Ok(stream),
                Err(error) => {
                    failure = if error.kind() == io::ErrorKind::TimedOut {
                        op::TIMEOUT
                    } else {
                        op::CONNECT
                    };
                }
            }
        }
        Err(failure)
    }

    async fn open(&self) -> SocketResult<Arc<Streams>> {
        let mut phase = self.phase.lock().await;
        if matches!(*phase, Phase::Connected(_)) {
            let configuration = self
                .common
                .configuration
                .lock_unpoisoned()
                .clone();
            if configuration.tls.is_some()
                && (*self.input.borrow() != InputState::Open || self.output_closed())
            {
                return Err(op::SHUTDOWN);
            }
            let tcp = self.transport()?;
            let Phase::Connected(consumed) =
                std::mem::replace(&mut *phase, Phase::Failed(op::HANDSHAKE))
            else {
                unreachable!("connected TCP socket");
            };
            let wire = Wire::new(tcp, consumed);
            if let Some(tls) = &configuration.tls {
                self.handshake_started.store(true, Ordering::Relaxed);
                #[cfg(any(windows, target_os = "macos"))]
                if configuration.client
                    && tls.default_client
                    // A Java socket explicitly restricted to TLS 1.2 can also use
                    // Secure Transport without lowering its protocol ceiling.
                    && (cfg!(windows) || tls.caller_records || tls.protocols == jca::TLS_1_2)
                    && matches!(*self.peer_check.lock_unpoisoned(), PeerCheck::Off)
                {
                    let endpoint = self
                        .endpoints
                        .lock_unpoisoned()
                        .as_ref()
                        .map(|e| (e.host.clone(), i32::from(e.peer.port())));
                    if let Some((host, port)) = endpoint {
                        match tls.native_client(&host) {
                            Err(_) => {
                                self.abort_layer();
                                return Err(op::HANDSHAKE);
                            }
                            Ok(None) => {}
                            Ok(Some((engine, rules, suites))) => {
                                if let Some(layer) = self.layer.lock_unpoisoned().as_mut() {
                                    layer.dirty = true;
                                }
                                let result = async {
                                    let mut channel = unjw_net::records::handshake(wire, engine).await?;
                                    let session = tls::Session::from_native_records(
                                        channel.engine(),
                                        host,
                                        port,
                                        &rules,
                                    )?;
                                    if !suites.contains(&session.cipher) {
                                        return Err(std::io::ErrorKind::PermissionDenied.into());
                                    }
                                    channel.track_pending(Arc::clone(
                                        self.tls_pending.get_or_init(Default::default),
                                    ));
                                    Ok::<_, std::io::Error>((channel, session))
                                }
                                .await;
                                let Ok((channel, session)) = result else {
                                    self.invalidate_handshake();
                                    self.abort_layer();
                                    return Err(op::HANDSHAKE);
                                };
                                *self.session.lock_unpoisoned() = Some(Arc::clone(&session));
                                let streams = Streams::new(Box::new(channel), Some(session));
                                *phase = Phase::Open(Arc::clone(&streams));
                                return Ok(streams);
                            }
                        }
                    }
                }
                let handshake = {
                    let endpoints = self.endpoints.lock_unpoisoned();
                    tls.ssl(
                        endpoints.as_ref().map(|endpoint| endpoint.host.as_str()),
                        endpoints
                            .as_ref()
                            .map_or(-1, |endpoint| i32::from(endpoint.peer.port())),
                        configuration.client,
                        matches!(
                            *self.peer_check.lock_unpoisoned(),
                            PeerCheck::Required
                        ),
                    )
                    .map_err(|_| op::HANDSHAKE)
                };
                match handshake.and_then(|ssl| SslStream::new(ssl, wire).map_err(|_| op::HANDSHAKE))
                {
                    Ok(stream) => *phase = Phase::Handshake(stream),
                    Err(status) => {
                        self.abort_layer();
                        return Err(status);
                    }
                };
                if let Some(layer) = self.layer.lock_unpoisoned().as_mut() {
                    layer.dirty = true;
                }
            } else {
                *phase = Phase::Open(Streams::new(Box::new(wire), None));
            }
        }
        if matches!(
            *self.peer_check.lock_unpoisoned(),
            PeerCheck::Pending(_)
        ) {
            // Reentrant I/O must not skip or repeat the outstanding Java decision.
            return Err(op::HANDSHAKE);
        }
        if let Some(result) = self.drive_handshake(&mut phase).await? {
            if let Err(error) = result {
                if error.code() == ErrorCode::WANT_CLIENT_HELLO_CB
                    && let Phase::Handshake(stream) = &*phase
                    && let Some(key) = tls::shares::pending(stream.ssl())
                {
                    *self.peer_check.lock_unpoisoned() = PeerCheck::Pending(key);
                    return Err(op::PEER_KEY_TASK);
                }
                if error.code() == ErrorCode::WANT_CLIENT_HELLO_CB
                    || tls::identity::paused(error.code())
                    || tls::verification::paused(error.code())
                {
                    return Err(op::HANDSHAKE_TASK);
                }
                *phase = Phase::Failed(op::HANDSHAKE);
                self.invalidate_handshake();
                self.abort_layer();
                return Err(op::HANDSHAKE);
            }
            if let Phase::Handshake(stream) = &*phase {
                let mut check = self.peer_check.lock_unpoisoned();
                if matches!(*check, PeerCheck::Required) {
                    if let Some(key) = tls::peer_key(stream.ssl()) {
                        if !tls::shares::checked(stream.ssl(), &key) {
                            *check = PeerCheck::Pending(key);
                            return Err(op::PEER_KEY_TASK);
                        }
                    } else if tls::requires_peer_key(stream.ssl()) {
                        *phase = Phase::Failed(op::HANDSHAKE);
                        self.invalidate_handshake();
                        self.abort_layer();
                        return Err(op::HANDSHAKE);
                    }
                    *check = PeerCheck::Off;
                }
            }
            let (host, port) = self
                .endpoints
                .lock_unpoisoned()
                .as_ref()
                .map_or((None, -1), |endpoint| {
                    (Some(endpoint.host.clone()), i32::from(endpoint.peer.port()))
                });
            let handshake = self
                .handshake_session
                .lock_unpoisoned()
                .take();
            let Phase::Handshake(stream) =
                std::mem::replace(&mut *phase, Phase::Failed(op::HANDSHAKE))
            else {
                unreachable!("negotiated TLS socket");
            };
            let session =
                match tls::Session::complete(stream.ssl(), host, port, handshake.as_deref()) {
                    Ok(session) => session,
                    Err(_) => {
                        if let Some(handshake) = handshake {
                            handshake.invalidate();
                        }
                        self.abort_layer();
                        return Err(op::HANDSHAKE);
                    }
                };
            *self.session.lock_unpoisoned() = Some(Arc::clone(&session));
            let pending = Arc::clone(self.tls_pending.get_or_init(Default::default));
            let channel = wire::TlsChannel { stream, pending };
            *phase = Phase::Open(Streams::new(Box::new(channel), Some(session)));
        }
        match &*phase {
            Phase::Open(streams) => Ok(Arc::clone(streams)),
            Phase::Failed(status) => Err(*status),
            _ => Err(op::UNCONNECTED),
        }
    }

    async fn drive_handshake(&self, phase: &mut Phase) -> SocketResult<Option<Result<(), Error>>> {
        loop {
            if let Phase::Handshake(stream) = phase {
                let Some(gate) = verification::server_gate(stream.ssl()) else {
                    return Ok(Some(Pin::new(stream).do_handshake().await));
                };
                let Phase::Handshake(mut stream) =
                    std::mem::replace(phase, Phase::Failed(op::HANDSHAKE))
                else {
                    unreachable!("TLS handshake stream");
                };
                let previous = self
                    .handshake_session
                    .lock_unpoisoned()
                    .clone();
                let ready = Arc::new(HandshakeReady::default());
                let waker = Waker::from(Arc::clone(&ready));
                // The worker can pause for Java. TCP readiness stays on the async driver.
                let worker = verification::Worker::start(gate, previous, move || {
                    let mut context = TaskContext::from_waker(&waker);
                    let result = Pin::new(&mut stream).poll_do_handshake(&mut context);
                    (stream, result)
                });
                *phase = Phase::Verifying(VerificationStep { worker, ready });
            }
            let Phase::Verifying(step) = phase else {
                return Ok(None);
            };
            let Some((stream, result)) = step.worker.advance().await else {
                return Err(op::HANDSHAKE_TASK);
            };
            let ready = Arc::clone(&step.ready);
            *phase = Phase::Handshake(stream);
            match result {
                Poll::Ready(result) => return Ok(Some(result)),
                Poll::Pending => ready.0.notified().await,
            }
        }
    }

    fn session(&self) -> Option<Arc<tls::Session>> {
        self.session.lock_unpoisoned().clone()
    }

    fn observe_session(
        &self,
        create: bool,
    ) -> io::Result<Option<(i32, Arc<tls::Session>)>> {
        if let Some(session) = self.session() {
            return Ok((!create).then_some((jca::SESSION_ESTABLISHED, session)));
        }
        if self.common.is_closed() {
            return Ok(None);
        }
        let Ok(phase) = self.phase.try_lock() else {
            // A blocking TLS operation may be in progress on this socket.
            return Ok(self
                .handshake_session
                .lock_unpoisoned()
                .clone()
                .map(|session| (jca::SESSION_PENDING, session)));
        };
        let mut handshake = self
            .handshake_session
            .lock_unpoisoned();
        if !create
            && handshake.is_none()
            && matches!(*phase, Phase::Handshake(_) | Phase::Verifying(_))
        {
            return Ok(None);
        }
        match &*phase {
            Phase::Handshake(stream) => {
                let endpoints = self.endpoints.lock_unpoisoned();
                let (host, port) = endpoints.as_ref().map_or((None, -1), |endpoint| {
                    (
                        Some(endpoint.host.as_str()),
                        i32::from(endpoint.peer.port()),
                    )
                });
                *handshake = tls::Session::observe(stream.ssl(), host, port, handshake.as_ref())?;
            }
            Phase::Verifying(step) => {
                if let Some(session) = step.worker.session() {
                    *handshake = Some(Arc::clone(session));
                }
            }
            _ => {
                return Ok(if create {
                    None
                } else {
                    self.session()
                        .map(|session| (jca::SESSION_ESTABLISHED, session))
                });
            }
        }
        Ok(handshake
            .clone()
            .map(|session| (jca::SESSION_PENDING, session)))
    }

    fn invalidate_handshake(&self) {
        if let Some(session) = self
            .handshake_session
            .lock_unpoisoned()
            .take()
        {
            session.invalidate();
        }
    }

    fn available(&self) -> SocketResult<i32> {
        if self.common.is_closed() {
            return if self.secure() { Ok(0) } else { Err(op::CLOSED) };
        }
        if *self.input.borrow() != InputState::Open {
            return Ok(0);
        }
        if self.secure() {
            // Do not initiate a handshake or expose encrypted transport bytes.
            return Ok(self
                .tls_pending
                .get()
                .map_or(0, |n| n.load(Ordering::Relaxed)));
        }
        let _guard = self.plain_io()?;
        self.transport()?.available().map_err(|_| op::IO)
    }

    fn stream_status(&self, direction: i32) -> i32 {
        if self.common.is_closed() {
            return op::CLOSED;
        }
        if self.endpoints.lock_unpoisoned().is_none() {
            return op::UNCONNECTED;
        }
        if (direction < 0 && *self.input.borrow() != InputState::Open)
            || (direction > 0 && self.output_closed())
        {
            return op::SHUTDOWN;
        }
        0
    }

    fn borrows_transport(&self) -> bool {
        self.layer
            .lock_unpoisoned()
            .as_ref()
            .is_some_and(|layer| !layer.auto_close)
    }

    fn is_input_shutdown(&self) -> bool {
        let input = *self.input.borrow();
        input == InputState::Shutdown
            || (input == InputState::PeerClosed && self.borrows_transport())
    }

    fn is_output_shutdown(&self) -> bool {
        self.output_shutdown.load(Ordering::Relaxed)
            || (self.close_sent.load(Ordering::Relaxed) && self.borrows_transport())
    }

    fn output_closed(&self) -> bool {
        self.output_shutdown.load(Ordering::Relaxed) || self.close_sent.load(Ordering::Relaxed)
    }

    fn shutdown_input(&self) -> SocketResult<()> {
        let secure = self.secure();
        if secure && self.is_input_shutdown() {
            return Ok(());
        }
        let status = self.stream_status(0);
        if status != 0 {
            return Err(status);
        }
        let _plain = self.plain_io()?;
        let tcp = self.transport()?;
        let borrowed = self.borrows_transport();
        let mut result = Ok(());
        self.input.send_if_modified(|input| {
            if *input == InputState::Shutdown || (borrowed && *input == InputState::PeerClosed) {
                if !secure {
                    result = Err(op::SHUTDOWN);
                }
                return false;
            }
            if !borrowed && let Err(error) = tcp.shutdown_direction(Shutdown::Read) {
                result = Err(io_status(error));
                return false;
            }
            if secure
                && *input == InputState::Open
                && self.handshake_started.load(Ordering::Relaxed)
            {
                result = Err(op::TLS);
            }
            *input = InputState::Shutdown;
            true
        });
        result
    }

    async fn shutdown_output(&self) -> SocketResult<()> {
        let secure = self.secure();
        if secure && self.is_output_shutdown() {
            return Ok(());
        }
        self.common
            .waiting(self.common.timeout(), async {
                let status = self.stream_status(0);
                if status != 0 {
                    return Err(status);
                }
                let _plain = self.plain_io()?;
                let phase = self.phase.lock().await;
                if self.is_output_shutdown() {
                    return if secure { Ok(()) } else { Err(op::SHUTDOWN) };
                }
                let mut writer = match &*phase {
                    Phase::Open(streams) => Some(streams.writer.lock().await),
                    Phase::Failed(status) => return Err(*status),
                    _ => None,
                };
                if secure && let Some(writer) = writer.as_mut() {
                    self.send_close(writer).await?;
                }
                self.finish_output()
            })
            .await
    }

    fn finish_output(&self) -> SocketResult<()> {
        if !self.borrows_transport() {
            self.transport()?
                .shutdown_direction(Shutdown::Write)
                .map_err(io_status)?;
        }
        self.output_shutdown.store(true, Ordering::Relaxed);
        Ok(())
    }

    async fn send_close(&self, writer: &mut tio::WriteHalf<Channel>) -> SocketResult<()> {
        if !self.close_sent.load(Ordering::Relaxed) {
            writer
                .shutdown()
                .await
                .map_err(|error| stream_status(error, true))?;
            self.close_sent.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    pub(in crate::runtime_cli::archive) async fn read(
        &self,
        buffer: &mut [u8],
    ) -> SocketResult<usize> {
        self.common
            .waiting(self.common.timeout(), async {
                let _plain = self.plain_io()?;
                let mut input = self.input.subscribe();
                let (result, streams) = tokio::select! {
                    biased;
                    _ = input.wait_for(|state| *state != InputState::Open) => return Ok(0),
                    result = async {
                        let streams = self.open().await?;
                        let result = streams.reader.lock().await.read(buffer).await
                            .map_err(|error| stream_status(error, streams.session.is_some()));
                        Ok::<_, i32>((result, streams))
                    } => result?,
                };
                if matches!(result, Err(op::TLS | op::IO)) {
                    self.abort_layer();
                }
                // Older OpenSSL versions can report a bare TCP EOF as an empty TLS read.
                if matches!(result, Ok(0))
                    && let Some(session) = &streams.session
                    && self.transport().is_ok_and(|tcp| !tcp.read_eof())
                {
                    self.input.send_if_modified(|input| {
                        if *input != InputState::Open {
                            return false;
                        }
                        *input = InputState::PeerClosed;
                        true
                    });
                    if session.protocol == "TLSv1.2" {
                        let mut writer = streams.writer.lock().await;
                        if !self.is_output_shutdown() {
                            self.send_close(&mut writer).await?;
                            self.finish_output()?;
                        }
                    }
                }
                result
            })
            .await
    }

    async fn send_urgent(&self, byte: u8) -> SocketResult<()> {
        if self.secure() {
            return Err(op::TLS);
        }
        let status = self.stream_status(1);
        if status != 0 {
            return Err(status);
        }
        let tcp = self.transport()?;
        let _plain = tcp.open_plain().ok_or(op::LAYER_BUSY)?;
        // Serialize the urgent byte with ordinary writes without feeding it
        // through the stream encoder or permitting a concurrent TLS upgrade.
        self.common
            .waiting(0, async {
                let streams = self.open().await?;
                let _writer = streams.writer.lock().await;
                if self.output_closed() {
                    return Err(op::SHUTDOWN);
                }
                tcp.send_urgent(byte).await.map_err(|err| match err.kind() {
                    io::ErrorKind::BrokenPipe => op::SHUTDOWN,
                    _ => io_status(err),
                })
            })
            .await
    }

    pub(in crate::runtime_cli::archive) async fn write(&self, bytes: &[u8]) -> SocketResult<()> {
        let _plain = self.plain_io()?;
        let streams = self
            .common
            .waiting(self.common.timeout(), self.open())
            .await?;
        self.common
            .waiting(0, async {
                let mut writer = streams.writer.lock().await;
                if self.output_closed() {
                    return Err(op::SHUTDOWN);
                }
                let result = writer
                    .write_all(bytes)
                    .await
                    .map_err(|error| stream_status(error, streams.session.is_some()));
                if matches!(result, Err(op::TLS | op::IO)) {
                    self.abort_layer();
                }
                result
            })
            .await
    }

    fn release_transport(&self) -> Option<Arc<Transport>> {
        self.endpoints
            .lock_unpoisoned()
            .as_mut()
            .and_then(|endpoint| endpoint.tcp.take())
    }

    fn abort_layer(&self) {
        let layer = self.layer.lock_unpoisoned();
        if let Some(layer) = layer.as_ref() {
            layer.abort();
        }
    }

    pub(in crate::runtime_cli::archive) async fn close(&self) -> SocketResult<()> {
        self.common.closed.send_replace(true);
        // A concurrent close must wait until the TLS layer releases the TCP stream.
        let mut phase = self.phase.lock().await;
        let connection = std::mem::replace(&mut *phase, Phase::Failed(op::CLOSED));
        let layer = self.layer.lock_unpoisoned().take();
        let graceful = layer.as_ref().is_some_and(|layer| !layer.auto_close);
        let result = match connection {
            Phase::Open(streams) => {
                timed(self.common.timeout(), async {
                    if streams.session.is_some() {
                        let mut writer = streams.writer.lock().await;
                        self.send_close(&mut writer).await?;
                    }
                    if graceful {
                        let mut reader = streams.reader.lock().await;
                        let mut discarded = [0; BLOCK];
                        while reader
                            .read(&mut discarded)
                            .await
                            .map_err(|error| stream_status(error, true))?
                            != 0
                        {}
                        drop(reader);
                        // Confirm the peer's close_notify before releasing the underlying TCP stream.
                        streams
                            .writer
                            .lock()
                            .await
                            .shutdown()
                            .await
                            .map_err(|error| stream_status(error, true))?;
                    }
                    Ok(())
                })
                .await
            }
            Phase::Handshake(_) => {
                self.invalidate_handshake();
                Err(op::TLS)
            }
            Phase::Verifying(step) => {
                step.worker.stop().await;
                self.invalidate_handshake();
                Err(op::TLS)
            }
            Phase::Failed(status) if status == op::HANDSHAKE => Err(op::TLS),
            _ => Ok(()),
        };
        if self.secure() && self.endpoints.lock_unpoisoned().is_some() {
            self.input.send_replace(InputState::Shutdown);
            self.output_shutdown.store(true, Ordering::Relaxed);
        }
        let transport = self.release_transport();
        if let Some(mut layer) = layer {
            if graceful {
                if result.is_ok() {
                    layer.dirty = false;
                }
                return result;
            }
        } else if let Some(tcp) = transport {
            tcp.shutdown();
        }
        Ok(())
    }
}

struct Listener {
    common: Common,
    listener: Mutex<Option<Arc<TcpListener>>>,
    rest: OnceLock<Box<standalone::Receivers>>,
    local: SyncMutex<Option<SocketAddr>>,
}

impl Listener {
    async fn bind(&self, host: Option<&str>, port: u16, backlog: i32) -> SocketResult<()> {
        if !crate::runtime_cli::network::allowed() {
            return Err(op::BIND);
        }
        self.common
            .waiting(0, async {
                let mut listener = self.listener.lock().await;
                if listener.is_some() {
                    return Err(op::BIND);
                }
                let addresses = if let Some(host) = host {
                    crate::runtime_cli::network::bind_addresses(tls::host_name(host), port)
                        .await
                        .map_err(|_| op::BAD_HOST)?
                } else {
                    vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port)]
                };
                let mut failure = op::BIND;
                for address in addresses {
                    if address.port() != 0 && !crate::runtime_cli::network::listen(address.port()) {
                        continue;
                    }
                    let bound = self
                        .common
                        .tcp_options
                        .lock_unpoisoned()
                        .open(address, true)
                        .and_then(|socket| {
                            socket.bind(address)?;
                            // Port zero is resolved by bind. Check it before the
                            // socket can queue even a single incoming connection.
                            if address.port() == 0
                                && !crate::runtime_cli::network::listen(socket.local_addr()?.port())
                            {
                                return Err(io::ErrorKind::PermissionDenied.into());
                            }
                            socket.listen(if backlog > 0 { backlog as u32 } else { 50 })
                        });
                    match bound {
                        Ok(bound) => {
                            let address = bound.local_addr().map_err(io_status)?;
                            *self.local.lock_unpoisoned() = Some(address);
                            *listener = Some(Arc::new(bound));
                            return Ok(());
                        }
                        Err(error) => {
                            failure = if error.kind() == io::ErrorKind::PermissionDenied {
                                op::IO
                            } else {
                                op::BIND
                            }
                        }
                    };
                }
                Err(failure)
            })
            .await
    }

    async fn accept(&self) -> SocketResult<Socket> {
        self.common
            .waiting(self.common.timeout(), async {
                let listener = self.listener.lock().await.clone().ok_or(op::UNCONNECTED)?;
                let (tcp, peer) = loop {
                    let (tcp, peer) = listener.accept().await.map_err(io_status)?;
                    if crate::runtime_cli::network::accept(peer, tcp.local_addr().map_err(io_status)?.port()) {
                        break (tcp, peer);
                    }
                };
                let configuration = self
                    .common
                    .configuration
                    .lock_unpoisoned()
                    .clone();
                let socket = Socket::new(configuration);
                socket.install(
                    &mut *socket.phase.lock().await,
                    tcp,
                    peer.ip().to_string(),
                    None,
                )?;
                Ok(socket)
            })
            .await
    }
}

fn io_status(error: io::Error) -> i32 {
    if error.kind() == io::ErrorKind::TimedOut {
        op::TIMEOUT
    } else {
        op::IO
    }
}

fn stream_status(error: io::Error, secure: bool) -> i32 {
    if secure
        && error
            .get_ref()
            .is_some_and(|inner| inner.is::<openssl::ssl::Error>())
    {
        op::TLS
    } else {
        io_status(error)
    }
}

enum Endpoint {
    Socket(Arc<Socket>),
    Listener(Listener),
}

impl Endpoint {
    fn common(&self) -> &Common {
        match self {
            Self::Socket(socket) => &socket.common,
            Self::Listener(listener) => &listener.common,
        }
    }

    fn socket(&self) -> Result<&Socket> {
        match self {
            Self::Socket(socket) => Ok(socket),
            _ => wasmtime::bail!("listener has no byte stream"),
        }
    }

    fn control(&self, operation: i32, value: i32) -> Result<i32> {
        let common = self.common();
        if op::is_tcp_option(operation) {
            let (key, set) = op::tcp_option(operation);
            if key == op::OOB_INLINE && self.socket()?.secure() {
                return Ok(op::TLS);
            }
            if set && matches!(key, op::RECEIVE_BUFFER | op::SEND_BUFFER) && value <= 0 {
                return Ok(op::ARGUMENT);
            }
            return Ok(in_tokio(self.tcp_option(operation, value)));
        }
        Ok(match operation {
            op::CLOSE => {
                match self {
                    Self::Socket(socket) => {
                        return Ok(in_tokio(socket.close()).err().unwrap_or_default());
                    }
                    Self::Listener(listener) => {
                        common.closed.send_replace(true);
                        in_tokio(async {
                            listener.listener.lock().await.take();
                            if let Some(readers) = listener.rest.get() {
                                readers.lock().await.shutdown().await;
                            }
                        });
                    }
                }
                0
            }
            op::CHECK_PEER_KEY => {
                let socket = self.socket()?;
                if !socket.handshake_started.load(Ordering::Relaxed) {
                    *socket.peer_check.lock_unpoisoned() = PeerCheck::Required;
                }
                0
            }
            op::ACCEPT_PEER_KEY | op::DECLINE_SHARE | op::REJECT_PEER_KEY => {
                let socket = self.socket()?;
                let mut phase = in_tokio(socket.phase.lock());
                let mut check = socket.peer_check.lock_unpoisoned();
                if !matches!(*check, PeerCheck::Pending(_)) {
                    return Ok(op::HANDSHAKE);
                }
                if operation != op::REJECT_PEER_KEY
                    && let Phase::Handshake(stream) = &*phase
                    && tls::shares::decide(stream.ssl(), operation == op::ACCEPT_PEER_KEY)
                {
                    *check = PeerCheck::Required;
                    return Ok(0);
                }
                *check = PeerCheck::Off;
                if operation != op::ACCEPT_PEER_KEY {
                    *phase = Phase::Failed(op::HANDSHAKE);
                    socket.invalidate_handshake();
                    socket.abort_layer();
                    op::HANDSHAKE
                } else {
                    0
                }
            }
            op::IS_CLOSED => i32::from(common.is_closed()),
            op::IS_CONNECTED => i32::from(
                self.socket()?
                    .endpoints
                    .lock_unpoisoned()
                    .is_some(),
            ),
            op::IS_BOUND => match self {
                Self::Socket(socket) => i32::from(
                    socket.bound.get().is_some()
                        || socket.endpoints.lock_unpoisoned().is_some(),
                ),
                Self::Listener(listener) => {
                    i32::from(listener.local.lock_unpoisoned().is_some())
                }
            },
            op::LOCAL_PORT => match self {
                Self::Socket(socket) => socket
                    .endpoints
                    .lock_unpoisoned()
                    .as_ref()
                    .map_or_else(
                        || socket.bound.get().map_or(-1, |a| i32::from(a.port())),
                        |address| i32::from(address.local.port()),
                    ),
                Self::Listener(listener) => listener
                    .local
                    .lock_unpoisoned()
                    .map_or(-1, |address| i32::from(address.port())),
            },
            op::PEER_PORT => self
                .socket()?
                .endpoints
                .lock_unpoisoned()
                .as_ref()
                .map_or(0, |address| i32::from(address.peer.port())),
            op::GET_TIMEOUT | op::SET_TIMEOUT if common.is_closed() => op::CLOSED,
            op::GET_TIMEOUT => common.timeout(),
            op::SET_TIMEOUT if value >= 0 => {
                common.timeout.store(value, Ordering::Relaxed);
                0
            }
            op::SEND_URGENT => in_tokio(self.socket()?.send_urgent(value as u8))
                .err()
                .unwrap_or_default(),
            op::STREAM => self.socket()?.stream_status(value),
            op::AVAILABLE => self.socket()?.available().unwrap_or_else(|status| status),
            op::IS_INPUT_SHUTDOWN => i32::from(self.socket()?.is_input_shutdown()),
            op::IS_OUTPUT_SHUTDOWN => i32::from(self.socket()?.is_output_shutdown()),
            op::SHUTDOWN_INPUT => self.socket()?.shutdown_input().err().unwrap_or_default(),
            op::SHUTDOWN_OUTPUT => in_tokio(self.socket()?.shutdown_output())
                .err()
                .unwrap_or_default(),
            op::HANDSHAKE_START => {
                let socket = self.socket()?;
                in_tokio(common.waiting(common.timeout(), socket.open()))
                    .map_or_else(|status| status, |_| 0)
            }
            op::GET_CLIENT_MODE => {
                i32::from(common.configuration.lock_unpoisoned().client)
            }
            op::SET_CLIENT_MODE => {
                if let Self::Socket(socket) = self {
                    let phase = in_tokio(socket.phase.lock());
                    if !matches!(*phase, Phase::Fresh | Phase::Bound(_) | Phase::Connected(_)) {
                        return Ok(op::ARGUMENT);
                    }
                    common.configuration.lock_unpoisoned().client = value != 0;
                } else {
                    common.configuration.lock_unpoisoned().client = value != 0;
                }
                0
            }
            op::CONSTRAINT_PROTOCOLS
                if self.socket()?.handshake_started.load(Ordering::Relaxed) =>
            {
                -1
            }
            op::CONSTRAINT_PROTOCOLS
            | op::GET_PROTOCOLS
            | op::GET_CLIENT_AUTH
            | op::GET_CIPHER_ORDER
            | op::SET_CLIENT_AUTH
            | op::SET_SESSION_CREATION
            | op::SET_ALPN_SELECTOR => {
                let mut configuration = common.configuration.lock_unpoisoned();
                let settings = configuration.tls.as_mut().context("SSL socket settings")?;
                match operation {
                    op::CONSTRAINT_PROTOCOLS | op::GET_PROTOCOLS => settings.protocols,
                    op::GET_CLIENT_AUTH => settings.client_auth,
                    op::GET_CIPHER_ORDER => i32::from(settings.prefer_local_cipher_order),
                    op::SET_SESSION_CREATION => {
                        settings.enable_session_creation = value != 0;
                        0
                    }
                    op::SET_ALPN_SELECTOR => {
                        settings.alpn_selector = value != 0;
                        0
                    }
                    _ => {
                        settings.client_auth = value;
                        0
                    }
                }
            }
            _ => op::ARGUMENT,
        })
    }

    async fn tcp_option(&self, operation: i32, value: i32) -> i32 {
        let apply = |endpoint, listener| {
            if self.common().is_closed() {
                return op::CLOSED;
            }
            self.common()
                .tcp_options
                .lock_unpoisoned()
                .control(endpoint, listener, operation, value)
                .unwrap_or_else(|error| {
                    if error.kind() == io::ErrorKind::InvalidInput {
                        op::ARGUMENT
                    } else {
                        op::IO
                    }
                })
        };
        match self {
            Self::Socket(socket) => {
                let phase = socket.phase.lock().await;
                if let Phase::Bound(bound) = &*phase {
                    return apply(Some(socket2::SockRef::from(bound)), false);
                }
                let live = socket.transport().ok();
                apply(live.as_deref().map(Transport::socket_ref), false)
            }
            Self::Listener(listener) => {
                let live = listener.listener.lock().await;
                apply(live.as_deref().map(socket2::SockRef::from), true)
            }
        }
    }
}

fn endpoint<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Endpoint> {
    crate::runtime_cli::archive::host_ref::<Endpoint, _>(caller, &handle, "invalid Java socket")
}

pub(in crate::runtime_cli::archive) fn tls_client<T>(
    caller: &Caller<'_, T>,
    handle: &Handle,
) -> Result<Arc<Socket>> {
    let Endpoint::Socket(socket) = endpoint(caller, handle)? else {
        wasmtime::bail!("expected connected TLS socket");
    };
    let configuration = socket.common.configuration.lock_unpoisoned();
    if !configuration.client || configuration.tls.is_none() {
        wasmtime::bail!("expected TLS client configuration");
    }
    Ok(Arc::clone(socket))
}

pub(in crate::runtime_cli::archive) fn retain_socket<T>(
    caller: &Caller<'_, T>,
    handle: &Handle,
) -> Result<Option<Arc<Socket>>> {
    Ok(match endpoint(caller, handle)? {
        Endpoint::Socket(socket) => Some(Arc::clone(socket)),
        Endpoint::Listener(_) => None,
    })
}

pub(in crate::runtime_cli::archive) fn connected<'a, T>(
    caller: &'a Caller<'_, T>,
    handle: &Handle,
) -> Result<&'a Socket> {
    endpoint(caller, handle)?.socket()
}

impl Socket {
    // A single-operation transport owns this connection until peer EOF.
    pub(in crate::runtime_cli::archive) async fn request_response(
        &self,
        header: &[u8],
        payload: &[u8],
        limit: usize,
    ) -> SocketResult<Vec<u8>> {
        self.write(header).await?;
        self.write(payload).await?;
        let mut data = Vec::new();
        let mut buffer = [0; BLOCK];
        while data.len() < limit {
            let length = buffer.len().min(limit - data.len());
            let count = self.read(&mut buffer[..length]).await?;
            if count == 0 {
                break;
            }
            data.extend_from_slice(&buffer[..count]);
        }
        Ok(data)
    }
}

pub(in crate::runtime_cli::archive) fn link_rest<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    standalone::link(linker)
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut crate::runtime_cli::archive::Runtime,
) -> Result<()> {
    typed::link(linker)?;
    proxy::link(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketOpen.name(),
        |mut caller: Caller<'_, T>, tls: Option<Handle>, server: i32| {
            let settings = if let Some(tls) = tls {
                let Some(settings) = ssl_settings(&caller, &tls)? else {
                    return Ok((op::TLS_CONTEXT, None));
                };
                Some(settings)
            } else {
                None
            };
            let configuration = Configuration {
                tls: settings,
                client: server == 0,
            };
            let endpoint = if server == 0 {
                Endpoint::Socket(Arc::new(Socket::new(configuration)))
            } else {
                Endpoint::Listener(Listener {
                    common: Common::new(configuration),
                    listener: Mutex::new(None),
                    rest: OnceLock::new(),
                    local: SyncMutex::new(None),
                })
            };
            Ok((0, Some(ExternRef::new(&mut caller, endpoint)?)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketLayer.name(),
        |mut caller: Caller<'_, T>,
         tls: Handle,
         original: Handle,
         host: Option<GuestArray>,
         consumed: Option<Handle>,
         client: i32,
         auto_close: i32| {
            let Some(settings) = ssl_settings(&caller, &tls)? else {
                return Ok((op::TLS_CONTEXT, None));
            };
            let host = host
                .as_ref()
                .map(|units| string(&mut caller, units))
                .transpose()?;
            let bytes = consumed
                .as_ref()
                .map(|buffer| take_bytes(&caller, buffer))
                .transpose()?
                .unwrap_or_default();
            let Endpoint::Socket(original) = endpoint(&caller, &original)? else {
                return Ok((op::ARGUMENT, None));
            };
            let mut settings = settings;
            settings.caller_records = true;
            let configuration = Configuration {
                tls: Some(settings),
                client: client != 0,
            };
            match Socket::layered(
                Arc::clone(original),
                configuration,
                host,
                bytes,
                auto_close != 0,
            ) {
                Ok(socket) => Ok((
                    0,
                    Some(ExternRef::new(
                        &mut caller,
                        Endpoint::Socket(Arc::new(socket)),
                    )?),
                )),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketConnect.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         host: Option<GuestArray>,
         port: i32,
         limit: i32| {
            let Ok(port) = u16::try_from(port) else {
                return Ok(op::ARGUMENT);
            };
            let host = host
                .as_ref()
                .map(|value| string(&mut caller, value))
                .transpose()?;
            if host.as_ref().is_some_and(|host| host.contains('\0')) {
                return Ok(op::BAD_HOST);
            }
            let status = match endpoint(&caller, &handle)? {
                Endpoint::Socket(socket) if limit >= 0 => {
                    let host = host
                        .as_deref()
                        .filter(|host| !host.is_empty())
                        .unwrap_or("localhost");
                    in_tokio(socket.connect(host, port, limit))
                }
                Endpoint::Socket(_) => Err(op::ARGUMENT),
                Endpoint::Listener(listener) => {
                    in_tokio(listener.bind(host.as_deref(), port, limit))
                }
            };
            Ok(status.err().unwrap_or_default())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketAccept.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let Endpoint::Listener(listener) = endpoint(&caller, &handle)? else {
                wasmtime::bail!("socket is not a listener");
            };
            match in_tokio(standalone::accept(listener)) {
                Ok(socket) => Ok((
                    0,
                    Some(ExternRef::new(&mut caller, Endpoint::Socket(socket))?),
                )),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketPeerKey.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let key = {
                let socket = endpoint(&caller, &handle)?.socket()?;
                let check = socket.peer_check.lock_unpoisoned();
                let PeerCheck::Pending(key) = &*check else {
                    wasmtime::bail!("missing TLS socket peer key");
                };
                key.clone()
            };
            ExternRef::new(&mut caller, key)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketControl.name(),
        |caller: Caller<'_, T>, handle: Handle, operation: i32, value: i32| {
            endpoint(&caller, &handle)?.control(operation, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketGenericOption.name(),
        |caller: Caller<'_, T>, handle: Option<Handle>, option: i32, set: i32, value: i32| {
            if option == -1 {
                return Ok(options::supported());
            }
            let (Some(handle), Some(key)) = (handle, options::classic_key(option)) else {
                return Ok(op::ARGUMENT);
            };
            let endpoint = endpoint(&caller, &handle)?;
            Ok(in_tokio(
                endpoint.tcp_option(op::option_control(key, set != 0), value),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketAddressInfo.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              peer: i32,
              bytes: GuestArray,
              chars: GuestArray| {
            let properties = &runtime(caller.data_mut()).properties;
            let ipv4 = properties
                .get("java.net.preferIPv4Stack")
                .is_some_and(|value| value.eq_ignore_ascii_case("true"));
            let ipv6 = properties
                .get("java.net.preferIPv6Addresses")
                .is_some_and(|value| value.eq_ignore_ascii_case("true"));
            let wildcard = if ipv6 && !ipv4 {
                IpAddr::V6(Ipv6Addr::UNSPECIFIED)
            } else {
                IpAddr::V4(Ipv4Addr::UNSPECIFIED)
            };
            let (address, port, host) = match endpoint(&caller, &handle)? {
                Endpoint::Listener(listener) => {
                    let Some(address) = *listener.local.lock_unpoisoned() else {
                        return Ok((None, -1, 0, None));
                    };
                    (address, i32::from(address.port()), None)
                }
                Endpoint::Socket(socket) => {
                    let endpoints = socket.endpoints.lock_unpoisoned();
                    if peer != 0 {
                        let Some(endpoint) = endpoints.as_ref() else {
                            return Ok((None, -1, 0, None));
                        };
                        let unresolved = socket.proxy.get().is_some_and(|p| p.socks)
                            && endpoint.peer_object.is_none();
                        if unresolved && peer == 2 {
                            return Ok((None, -1, 0, None));
                        }
                        let name = if unresolved {
                            Some("0.0.0.0".to_owned())
                        } else {
                            endpoint.peer_name.clone()
                        };
                        (endpoint.peer, i32::from(endpoint.peer.port()), name)
                    } else {
                        let local = endpoints
                            .as_ref()
                            .map(|e| e.local)
                            .or_else(|| socket.bound.get().copied());
                        let port = local.map_or(-1, |a| i32::from(a.port()));
                        let address = local
                            .filter(|a| !socket.common.is_closed() && !a.ip().is_unspecified())
                            .unwrap_or(SocketAddr::new(wildcard, 0));
                        (address, port, None)
                    }
                }
            };
            let (octets, scope) = match address {
                SocketAddr::V4(address) => (address.ip().octets().to_vec(), 0),
                SocketAddr::V6(address) => match address.ip().to_ipv4_mapped() {
                    Some(mapped) => (mapped.octets().to_vec(), 0),
                    None => (address.ip().octets().to_vec(), address.scope_id() as i32),
                },
            };
            let bytes = bytes_array(&mut caller, &bytes, &octets)?;
            let name = host
                .map(|host| char_array(&mut caller, &chars, host.encode_utf16()))
                .transpose()?;
            Ok((Some(bytes), port, scope, name))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketRead.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: Option<GuestArray>,
         offset: i32,
         length: i32| {
            let mut block = [0; BLOCK];
            let range = array
                .as_ref()
                .map(|array| GuestBytes::new(&caller, array, offset, length))
                .transpose()?;
            let length = range.as_ref().map_or(1, GuestBytes::len);
            if length == 0 {
                return Ok(0);
            }
            let socket = endpoint(&caller, &handle)?.socket()?;
            // A short UDP read discards the rest of the datagram. Keep the
            // stack buffer for TCP and allocate only for a large packet.
            let mut packet;
            let bytes = if length > BLOCK && socket.transport().is_ok_and(|s| s.is_datagram()) {
                packet = vec![0; length.min(u16::MAX as usize)];
                packet.as_mut_slice()
            } else {
                &mut block[..length.min(BLOCK)]
            };
            match in_tokio(socket.read(bytes)) {
                Ok(0) => Ok(-1),
                Ok(count) => {
                    if let Some(range) = range {
                        range.copy_from(&mut caller, 0, &bytes[..count])?;
                        Ok(count as i32)
                    } else {
                        Ok(i32::from(bytes[0]))
                    }
                }
                Err(status) => Ok(status),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketWrite.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: Option<GuestArray>,
         offset: i32,
         length: i32| {
            let input = if let Some(array) = array {
                let range = GuestBytes::new(&caller, &array, offset, length)?;
                let mut input = Vec::new();
                input.try_reserve_exact(range.len())?;
                input.resize(range.len(), 0);
                range.copy_to(&mut caller, 0, &mut input)?;
                input
            } else {
                vec![offset as u8]
            };
            if input.is_empty() {
                return Ok(0);
            }
            let socket = endpoint(&caller, &handle)?.socket()?;
            Ok(in_tokio(socket.write(&input)).err().unwrap_or_default())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketOptions.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         protocols: i32,
         params: i32,
         name: Option<GuestArray>,
         ciphers: Option<GuestArray>,
         alpn: Option<GuestArray>| {
            let Some(update) = Update::decode(&mut caller, params, name, ciphers, alpn)? else {
                return Ok(jca::TLS_STATE_ERROR);
            };
            let mut configuration = endpoint(&caller, &handle)?
                .common()
                .configuration
                .lock_unpoisoned();
            let settings = configuration.tls.as_mut().context("SSL socket settings")?;
            Ok(if params == jca::OPTIONS_CONSTRAINED {
                update.constrain(settings, protocols)
            } else {
                update.apply(settings, protocols)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketTlsParameters.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         protocols: i32,
         parameters: Rooted<StructRef>| {
            let Some(update) = Update::from_parameters(&mut caller, &parameters)? else {
                return Ok(jca::TLS_STATE_ERROR);
            };
            let mut configuration = endpoint(&caller, &handle)?
                .common()
                .configuration
                .lock_unpoisoned();
            Ok(update.apply(
                configuration.tls.as_mut().context("SSL socket settings")?,
                protocols,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketDefaultTlsName.name(),
        |mut caller: Caller<'_, T>, handle: Handle, host: Rooted<StructRef>| {
            let peer = if let Endpoint::Socket(socket) = endpoint(&caller, &handle)? {
                socket
                    .endpoints
                    .lock_unpoisoned()
                    .as_ref()
                    .map(|endpoint| endpoint.host.clone())
            } else {
                None
            };
            super::session::sni::default_name(&mut caller, peer.as_deref(), &host)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketSniTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         raw: Rooted<StructRef>,
         host: Rooted<StructRef>| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let task = match &*in_tokio(socket.phase.lock()) {
                Phase::Handshake(stream) => tls::matcher::claim(stream.ssl()),
                _ => None,
            };
            super::session::sni::guest_task(&mut caller, task, array, raw, host)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketAlpnTask.name(),
        |mut caller: Caller<'_, T>, handle: Handle, array: GuestArray, text: Rooted<StructRef>| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let task = match &*in_tokio(socket.phase.lock()) {
                Phase::Handshake(stream) => tls::alpn::claim(stream.ssl()),
                _ => None,
            };
            super::alpn::guest_task(&mut caller, task, array, text)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketKeyTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         types: GuestArray,
         text: Rooted<StructRef>,
         issuers: GuestArray,
         principal: Rooted<StructRef>| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let task = match &*in_tokio(socket.phase.lock()) {
                Phase::Handshake(stream) => tls::identity::claim(stream.ssl()),
                _ => None,
            };
            super::key_selection::guest_task(&mut caller, task, types, text, issuers, principal)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketTrustTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         certificate: Rooted<StructRef>,
         text: Rooted<StructRef>| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let task = match &*in_tokio(socket.phase.lock()) {
                Phase::Handshake(stream) => tls::verification::claim(stream.ssl()),
                Phase::Verifying(step) => step.worker.claim(),
                _ => None,
            };
            super::verification::guest_task(&mut caller, task, array, certificate, text)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketCiphers.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         supported: i32,
         array: GuestArray,
         empty: Rooted<StructRef>| {
            let suites = {
                let configuration = endpoint(&caller, &handle)?
                    .common()
                    .configuration
                    .lock_unpoisoned();
                configuration
                    .tls
                    .as_ref()
                    .context("SSL socket settings")?
                    .suites(supported != 0)?
            };
            engine::java_names(&mut caller, &array, &empty, suites.names())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketSessionCertificates.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let session = socket.session().unwrap_or_else(|| {
                Arc::clone(socket.empty_session.get_or_init(tls::Session::empty))
            });
            ExternRef::new(&mut caller, session).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketAlpn.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            socket
                .session()
                .map(|session| {
                    char_array(
                        &mut caller,
                        &template,
                        session.application.iter().copied().map(u16::from),
                    )
                })
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketHandshakeAlpn.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let protocol = match &*in_tokio(socket.phase.lock()) {
                Phase::Handshake(stream) => {
                    stream.ssl().selected_alpn_protocol().map(<[u8]>::to_vec)
                }
                Phase::Verifying(step) => step.worker.alpn().map(<[u8]>::to_vec),
                _ => None,
            };
            protocol
                .map(|protocol| {
                    char_array(&mut caller, &template, protocol.into_iter().map(u16::from))
                })
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SocketHandshakeSession.name(),
        |mut caller: Caller<'_, T>, handle: Handle, create: i32| {
            let socket = endpoint(&caller, &handle)?.socket()?;
            let view = socket.observe_session(create != 0)?;
            super::session::observation(&mut caller, view)
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tls_resumes_only_valid_sessions_under_the_same_policy() {
        let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await {
            Ok(listener) => listener,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("loopback listener: {error}"),
        };
        let (_, credential) = tls::test_contexts();
        let roots = [credential.certificate().unwrap().to_owned()];
        let identities = [tls::Identity {
            key: credential.private_key().unwrap().to_owned(),
            certificates: roots.to_vec(),
        }];
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let client_cache = tls::SessionContexts::default();
            let client = Settings::new(
                tls::context_with_sessions(protocol, Some(&roots), &[], Some(&client_cache))
                    .unwrap(),
                protocol,
            );
            let server = Settings::new(
                tls::context_with_managers(protocol, Some(&roots), &identities).unwrap(),
                protocol,
            );
            let (original_client, original_server) =
                exchange(&listener, client.clone(), server.clone())
                    .await
                    .unwrap();
            let original_material = exported(&original_client);
            let (resumed_client, resumed_server) =
                exchange(&listener, client.clone(), server.clone())
                    .await
                    .unwrap();
            assert!(
                Arc::ptr_eq(
                    original_client.binding_origin(),
                    resumed_client.binding_origin()
                ),
                "client protocol {protocol}"
            );
            assert!(
                Arc::ptr_eq(
                    original_server.binding_origin(),
                    resumed_server.binding_origin()
                ),
                "server protocol {protocol}"
            );
            assert_eq!(original_client.id(), resumed_client.id());
            assert!(!Arc::ptr_eq(&original_client, &resumed_client));
            assert!(Arc::ptr_eq(
                &resumed_client,
                &client_cache
                    .get(false)
                    .lookup(original_client.id())
                    .unwrap()
            ));
            let resumed_material = exported(&resumed_client);
            assert!(*original_material != *resumed_material);
            assert!(*original_material == *exported(&original_client));
            assert!(*resumed_material == *exported(&resumed_server));
            assert_eq!(resumed_client.chain(true), &roots);
            assert!(resumed_client.last_access_ms() >= resumed_client.created_ms);

            let mut require_client_certificate = server.clone();
            require_client_certificate.client_auth = jca::CLIENT_AUTH_NEED;
            assert!(matches!(
                exchange(&listener, client.clone(), require_client_certificate).await,
                Err(op::HANDSHAKE | op::TLS)
            ));

            original_server.invalidate();
            let (new_client, new_server) = exchange(&listener, client.clone(), server.clone())
                .await
                .unwrap();
            assert!(!Arc::ptr_eq(
                original_client.binding_origin(),
                new_client.binding_origin()
            ));
            assert!(!Arc::ptr_eq(
                original_server.binding_origin(),
                new_server.binding_origin()
            ));
            new_client.invalidate();
            let (next_client, _) = exchange(&listener, client.clone(), server.clone())
                .await
                .unwrap();
            assert!(!Arc::ptr_eq(
                new_client.binding_origin(),
                next_client.binding_origin()
            ));

            let reinitialized = Settings::new(
                tls::context_with_sessions(protocol, Some(&roots), &[], Some(&client_cache))
                    .unwrap(),
                protocol,
            );
            let (isolated_client, _) = exchange(&listener, reinitialized, server.clone())
                .await
                .unwrap();
            assert!(!Arc::ptr_eq(
                next_client.binding_origin(),
                isolated_client.binding_origin()
            ));

            let wrong_host = "unverified.unjw";
            exchange_host(&listener, client.clone(), server.clone(), wrong_host)
                .await
                .unwrap();
            let mut verified = client;
            assert_eq!(verified.update(-1, Some("HTTPS")), jca::ENGINE_OK);
            assert!(matches!(
                exchange_host(&listener, verified, server, wrong_host).await,
                Err(op::HANDSHAKE | op::TLS)
            ));
        }
    }

    fn exported(session: &tls::Session) -> zeroize::Zeroizing<Vec<u8>> {
        let mut material = zeroize::Zeroizing::new(Vec::new());
        session
            .export(b"EXPERIMENTAL-unjw-tls-resume", None, 32)
            .unwrap()
            .generate::<openssl::error::ErrorStack>(|bytes| {
                material.extend_from_slice(bytes);
                Ok(())
            })
            .unwrap();
        material
    }

    async fn exchange(
        listener: &TcpListener,
        client: Settings,
        server: Settings,
    ) -> SocketResult<(Arc<tls::Session>, Arc<tls::Session>)> {
        exchange_host(listener, client, server, "test.unjw").await
    }

    async fn exchange_host(
        listener: &TcpListener,
        client: Settings,
        server: Settings,
        host: &str,
    ) -> SocketResult<(Arc<tls::Session>, Arc<tls::Session>)> {
        let (client_tcp, server_tcp) = tokio::join!(
            TcpStream::connect(listener.local_addr().unwrap()),
            listener.accept()
        );
        let client = Socket::new(Configuration {
            tls: Some(client),
            client: true,
        });
        let server = Socket::new(Configuration {
            tls: Some(server),
            client: false,
        });
        client.common.timeout.store(3000, Ordering::Relaxed);
        server.common.timeout.store(3000, Ordering::Relaxed);
        client.install(
            &mut *client.phase.lock().await,
            client_tcp.unwrap(),
            host.into(),
            None,
        )?;
        server.install(
            &mut *server.phase.lock().await,
            server_tcp.unwrap().0,
            "test.unjw".into(),
            None,
        )?;
        let (opened_client, opened_server) = tokio::join!(
            client.common.waiting(3000, client.open()),
            server.common.waiting(3000, server.open())
        );
        opened_server?;
        opened_client?;

        server.write(b"a").await?;
        let mut byte = [0];
        assert_eq!(client.read(&mut byte).await?, 1);
        assert_eq!(byte, *b"a");
        server.shutdown_output().await?;
        assert_eq!(client.read(&mut byte).await?, 0);
        client.shutdown_output().await?;
        assert_eq!(server.read(&mut byte).await?, 0);
        client.close().await?;
        server.close().await?;
        Ok((client.session().unwrap(), server.session().unwrap()))
    }

    #[tokio::test]
    async fn tls_half_close_preserves_the_borrowed_tcp_stream() {
        let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await {
            Ok(listener) => listener,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("loopback listener: {error}"),
        };
        let address = listener.local_addr().unwrap();
        let (client_context, server_context) = tls::test_contexts();
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let (client, server) = tokio::join!(TcpStream::connect(address), listener.accept());
            let raw_client = raw_socket(client.unwrap(), true).await;
            let raw_server = raw_socket(server.unwrap().0, false).await;
            let client = Socket::layered(
                Arc::clone(&raw_client),
                Configuration {
                    tls: Some(Settings::new(client_context.clone(), protocol)),
                    client: true,
                },
                None,
                Vec::new(),
                false,
            )
            .unwrap();
            let server = Socket::layered(
                Arc::clone(&raw_server),
                Configuration {
                    tls: Some(Settings::new(server_context.clone(), protocol)),
                    client: false,
                },
                None,
                Vec::new(),
                false,
            )
            .unwrap();
            let (client_handshake, server_handshake) = tokio::join!(
                client.common.waiting(3000, client.open()),
                server.common.waiting(3000, server.open())
            );
            assert!(client_handshake.is_ok() && server_handshake.is_ok());

            client.write(b"a").await.unwrap();
            client.shutdown_output().await.unwrap();
            assert_eq!(client.write(b"x").await, Err(op::SHUTDOWN));
            let mut byte = [0];
            assert_eq!(server.read(&mut byte).await, Ok(1));
            assert_eq!(&byte, b"a");
            assert_eq!(server.read(&mut byte).await, Ok(0));
            assert!(server.is_input_shutdown());
            if protocol == jca::TLS_1_2 {
                assert!(server.is_output_shutdown());
            } else {
                assert!(!server.is_output_shutdown());
                server.write(b"b").await.unwrap();
                server.shutdown_output().await.unwrap();
                assert_eq!(client.read(&mut byte).await, Ok(1));
                assert_eq!(&byte, b"b");
            }
            assert_eq!(client.read(&mut byte).await, Ok(0));
            let (client_close, client_second_close, server_close) =
                tokio::join!(client.close(), client.close(), server.close());
            client_close.unwrap();
            client_second_close.unwrap();
            server_close.unwrap();
            assert_eq!(client.session().unwrap().chain(true).len(), 1);
            assert_eq!(server.session().unwrap().chain(false).len(), 1);

            raw_client.write(b"c").await.unwrap();
            assert_eq!(raw_server.read(&mut byte).await, Ok(1));
            assert_eq!(&byte, b"c");
        }
    }

    async fn raw_socket(tcp: TcpStream, client: bool) -> Arc<Socket> {
        let socket = Socket::new(Configuration { tls: None, client });
        socket.common.timeout.store(3000, Ordering::Relaxed);
        socket
            .install(
                &mut *socket.phase.lock().await,
                tcp,
                "test.unjw".into(),
                None,
            )
            .unwrap();
        Arc::new(socket)
    }
}
