//! A WASI HTTP host that preserves one Java deployment across requests.

#[cfg(feature = "compiler")]
mod binary_component;
mod connection_drivers;
mod continuation;
mod local;
pub(super) mod standalone;

use std::{
    collections::VecDeque,
    ops::ControlFlow::{Break, Continue},
    path::PathBuf,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context as TaskContext, Poll},
    time::Duration,
};

use super::{
    binary_servlet,
    http_host::HostState,
    servlet_connection::{self, CloseConnection, SocketConnection},
    servlet_realm::Realm,
    servlet_routing,
    servlet_tls::{Connection as TlsConnection, Protocol, Tls},
    servlet_transport::HttpsRedirect,
};
use anyhow::{Context, Result};
use http_body_util::{BodyExt, Empty};
use hyper::{
    Request, Response, StatusCode,
    body::{Body, Bytes, Frame, SizeHint},
    server::conn::{http1, http2},
    service::service_fn,
};
use hyper_util::{
    rt::{TokioExecutor, TokioIo},
    server::conn::auto::Builder,
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{Mutex, OwnedSemaphorePermit, Semaphore, mpsc, oneshot, watch},
    task::JoinSet,
    time::{self, MissedTickBehavior},
};
use wasmtime::{
    Store,
    component::{Instance, Linker, TypedFunc},
};
use wasmtime_wasi::{
    FsPerms, WasiCtx, WasiView,
    clocks::WasiClocksView,
    p2::bindings::{
        clocks::{monotonic_clock, wall_clock},
        random::random::Host as RandomHost,
    },
};
use wasmtime_wasi_http::{
    Error as HttpError, ErrorResponse, WasiBody, WasiHttpView,
    p2::bindings::{Proxy, http::types::Scheme},
};

pub(super) fn serve(
    bytes: &[u8],
    libraries: super::split::Libraries,
    addr: &str,
    context_path: &str,
    max_accept_languages: Option<i32>,
    directories: &[(PathBuf, String)],
    environment: &[(String, String)],
    realm: Realm,
    https_redirect: Option<HttpsRedirect>,
    tls: Option<Tls>,
    otlp: Option<super::otlp::Endpoint>,
    cache: Option<&super::aot_cache::Cache>,
) -> Result<()> {
    let mut realm = realm;
    realm.client_tls = tls.as_ref().is_some_and(|listener| listener.1);
    let routes = binary_servlet::routes(bytes);
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    if routes.is_some() {
        // The listener and Java callbacks stay here. Each connection runs
        // with the I/O driver that owns its socket.
        builder.worker_threads(1);
    }
    builder
        .enable_all()
        .build()?
        .block_on(async {
            let listener = super::network::bind_http(addr)
                .await
                .context("binding HTTP listener")?;
            let (spans, exporter) = otlp.map(super::otlp::Endpoint::start).unzip();
            let (deployment, mut binary_runner) = if let Some(routes) = routes {
                let instance = tokio::task::block_in_place(|| {
                    binary_servlet::Deployment::instantiate(
                        bytes,
                        libraries,
                        routes,
                        context_path,
                        max_accept_languages,
                        environment,
                        directories,
                        realm,
                        https_redirect,
                        spans.clone(),
                        cache,
                    )
                })?;
                let runner = BinaryRunner::spawn(instance, tls.is_none());
                let worker = runner.worker();
                (Serving::Binary(worker), Some(runner))
            } else {
                #[cfg(not(feature = "compiler"))]
                anyhow::bail!("missing native Servlet routes");
                #[cfg(feature = "compiler")]
                if let Some(core) = unjw::wasm::binary_servlet_component_core(bytes) {
                    let instance = binary_component::Deployment::instantiate(
                        bytes,
                        core,
                        context_path,
                        max_accept_languages,
                        directories,
                        environment,
                        realm,
                        https_redirect,
                        spans.clone(),
                        cache,
                    )
                    .await?;
                    (Serving::BinaryComponent(Arc::new(Mutex::new(instance))), None)
                } else {
                    let instance = Deployment::instantiate_with_realm(
                        bytes,
                        directories,
                        environment,
                        realm,
                        cache,
                    )
                    .await?;
                    (Serving::Component(Arc::new(Mutex::new(instance))), None)
                }
            };
            let (shutdown, _) = watch::channel(false);
            let mut connections = JoinSet::new();
            let mut drivers = binary_runner.as_ref().map(|runner| {
                connection_drivers::Drivers::new(super::compute::cpu_limit(), runner.worker.local.clone())
            });
            let mut maintenance = time::interval(Duration::from_secs(1));
            maintenance.set_missed_tick_behavior(MissedTickBehavior::Skip);
            let signal = shutdown_signal();
            tokio::pin!(signal);
            let scheme = if tls.is_some() { "https" } else { "http" };
            eprintln!("Serving HTTP on {scheme}://{}/", listener.local_addr()?);
            let result = loop {
                tokio::select! {
                    biased;
                    result = &mut signal => break result.context("waiting for shutdown signal"),
                    Some(result) = connections.join_next(), if !connections.is_empty() => {
                        if let Err(error) = result {
                            eprintln!("HTTP client task failed: {error}");
                        }
                    }
                    _ = maintenance.tick() => {
                        if let Err(error) = deployment.expire_sessions().await {
                            eprintln!("error expiring HTTP sessions: {error:#}");
                        }
                    }
                    accepted = listener.accept() => {
                        let (stream, peer) = match accepted {
                            Ok(connection) => connection,
                            Err(error) => break Err(error).context("accepting HTTP connection"),
                        };
                        if !super::network::accept(peer, listener.local_addr()?.port()) {
                            continue;
                        }
                        let _ = stream.set_nodelay(true);
                        let local = stream.local_addr().ok();
                        let deployment = deployment.clone();
                        let tls = tls.clone();
                        let spans = spans.clone();
                        let mut stopping = shutdown.subscribe();
                        let serve = move |stream| async move {
                            if let Some(tls) = tls {
                                let accepted = tokio::select! {
                                    _ = stopping.changed() => return,
                                    accepted = time::timeout(Duration::from_secs(10), tls.accept(stream)) => accepted,
                                };
                                match accepted {
                                    Ok(Ok((stream, tls))) => {
                                        let sockets = SocketConnection::new(peer, local, true);
                                        serve_client(stream, Some(tls), sockets, deployment, stopping, spans).await;
                                    }
                                    Ok(Err(error)) => eprintln!("TLS handshake failed for {peer}: {error}"),
                                    Err(_) => eprintln!("TLS handshake timed out for {peer}"),
                                }
                            } else {
                                let sockets = SocketConnection::new(peer, local, false);
                                serve_client(stream, None, sockets, deployment, stopping, spans).await;
                            }
                        };
                        if let Some(drivers) = &mut drivers {
                            if let Err(error) = drivers.spawn(&mut connections, stream, serve) {
                                eprintln!("error registering HTTP connection {peer}: {error}");
                            }
                        } else {
                            connections.spawn(serve(stream));
                        }
                    }
                }
            };
            drop(listener);
            let _ = shutdown.send(true);
            while let Some(connection) = connections.join_next().await {
                if let Err(error) = connection {
                    eprintln!("HTTP client task failed: {error}");
                }
            }
            let stopped = match deployment {
                #[cfg(feature = "compiler")]
                Serving::Component(instance) => instance.lock().await.stop().await,
                #[cfg(feature = "compiler")]
                Serving::BinaryComponent(instance) => instance.lock().await.stop().await,
                Serving::Standalone(_) => unreachable!(),
                Serving::Binary(worker) => {
                    drop(worker);
                    match binary_runner.take() {
                        Some(runner) => runner.stop().await,
                        None => Ok(()),
                    }
                }
            };
            #[cfg(target_os = "linux")]
            binary_servlet::timing::report();
            drop(spans);
            if let Some(exporter) = exporter {
                super::otlp::flush(exporter).await;
            }
            result.and(stopped)
        })
}

type HttpReply = std::io::Result<Response<WasiBody>>;

enum ResponseWait {
    Queued(oneshot::Receiver<HttpReply>),
    Deferred(Pin<Box<dyn std::future::Future<Output = HttpReply> + Send>>),
}

async fn serve_client<S>(
    stream: S,
    tls: Option<TlsConnection>,
    sockets: SocketConnection,
    deployment: Serving,
    mut stopping: watch::Receiver<bool>,
    spans: Option<super::otlp::Sender>,
) where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (upgrade, mut upgraded) = mpsc::unbounded_channel();
    let (close, mut close_requested) = CloseConnection::channel();
    let result = {
        let jsse = sockets.is_secure() && matches!(&deployment, Serving::Standalone(_));
        let deployment = deployment.clone();
        let transport = Arc::new(binary_servlet::Transport {
            sockets: Some(sockets),
            close: Some(close.clone()),
            tls: tls.as_ref().and_then(|tls| tls.attributes.clone()),
            object: Default::default(),
        });
        let dispatch = move |request: Request<hyper::body::Incoming>| {
            // Static responses do not need to retain the transport.
            let prepared = match &deployment {
                Serving::Binary(worker) => {
                    if close.requested() {
                        return Break(Err(std::io::ErrorKind::ConnectionAborted.into()));
                    }
                    let start = super::compute::TRACE.then(std::time::Instant::now);
                    Some((worker.ingress.prepare(&request)?, start))
                }
                _ => None,
            };
            let response = matches!(
                request.version(),
                hyper::Version::HTTP_10 | hyper::Version::HTTP_11
            ).then(|| close.clone());
            if let Some(close) = &response {
                close.begin_response();
            }
            let transport = Arc::clone(&transport);
            let upgrade = upgrade.clone();
            // Publish synchronously when admission is available. Only a
            // queued reply crosses the await point on this path.
            if let (Serving::Binary(worker), Some((_, start))) = (&deployment, &prepared) {
                let ready = start.map(|start| (start, std::time::Instant::now()));
                if let Ok(permit) = worker.admission.clone().try_acquire_owned() {
                    let (route, _) = prepared.unwrap();
                    let reply = publish_binary(
                        worker,
                        request.map(RequestBodyKind::Hyper),
                        Some(upgrade),
                        transport,
                        route,
                        ready,
                        permit,
                    );
                    return Continue((response, ResponseWait::Queued(reply)));
                }
            }
            let deferred = deployment.clone().handle(request, upgrade, prepared, transport);
            Continue((response, ResponseWait::Deferred(Box::pin(deferred))))
        };
        let service = service_fn(move |request: Request<hyper::body::Incoming>| {
            let span = spans.as_ref().map(|tx| {
                (tx.clone(), super::otlp::Start::now(), super::otlp::method(request.method()))
            });
            let action = dispatch(request);
            async move {
                let result = match action {
                    Break(response) => response,
                    Continue((response, pending)) => {
                        let result = match pending {
                            ResponseWait::Queued(reply) => receive_binary(reply).await,
                            ResponseWait::Deferred(future) => future.await,
                        };
                        if let Some(close) = response {
                            close.headers_ready();
                        }
                        result
                    }
                };
                if let Some((tx, start, method)) = span {
                    tx.request(start, method, result.as_ref().ok().map(|r| r.status().as_u16()));
                }
                result
            }
        });
        macro_rules! drive {
            ($connection:expr) => {{
                let connection = $connection;
                tokio::pin!(connection);
                tokio::select! {
                    result = &mut connection => result,
                    _ = async {
                        tokio::select! {
                            _ = stopping.changed() => {}
                            _ = close_requested.changed() => {}
                        }
                    } => {
                        connection.as_mut().graceful_shutdown();
                        connection.await
                    }
                }
            }};
        }
        let io = TokioIo::new(stream);
        match tls.map(|tls| tls.protocol) {
            Some(Protocol::Http1) => {
                let builder = http1::Builder::new();
                drive!(builder.serve_connection(io, service).with_upgrades()).map_err(Into::into)
            }
            Some(Protocol::Http2) => {
                let builder = http2::Builder::new(TokioExecutor::new());
                drive!(builder.serve_connection(io, service)).map_err(Into::into)
            }
            None => {
                let mut builder = Builder::new(TokioExecutor::new());
                // Keep JSSE frame buffers stable across TLS write retries.
                // Other HTTP/1 connections coalesce headers and data.
                builder.http1().writev(jsse);
                drive!(builder.serve_connection_with_upgrades(io, service))
            }
        }
    };
    if let Err(error) = result {
        eprintln!("error serving HTTP client {}: {error}", sockets.remote());
    }
    if let Some(upgrade) = upgraded.recv().await {
        match deployment {
            Serving::Binary(worker) => upgrade.run(worker, stopping).await,
            _ => {}
        }
    }
}

pub(super) enum RequestBodyKind {
    Hyper(hyper::body::Incoming),
    Boxed(WasiBody),
}

impl RequestBodyKind {
    pub(super) fn boxed<B>(body: B) -> Self
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<HttpError>,
    {
        Self::Boxed(body.map_err(Into::into).boxed_unsync())
    }
}

impl Body for RequestBodyKind {
    type Data = Bytes;
    type Error = HttpError;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<std::result::Result<Frame<Self::Data>, Self::Error>>> {
        match self.get_mut() {
            Self::Hyper(body) => Pin::new(body)
                .poll_frame(cx)
                .map(|opt| opt.map(|res| res.map_err(Into::into))),
            Self::Boxed(body) => Pin::new(body).poll_frame(cx),
        }
    }

    fn is_end_stream(&self) -> bool {
        match self {
            Self::Hyper(body) => body.is_end_stream(),
            Self::Boxed(body) => body.is_end_stream(),
        }
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Self::Hyper(body) => body.size_hint(),
            Self::Boxed(body) => body.size_hint(),
        }
    }
}

// Bound only queued inbound work. Resumptions, expiration and shutdown
// must still reach the owner when the request queue is saturated.
pub(super) const MAX_QUEUED_REQUESTS: usize = 256;

struct RequestTiming {
    start: std::time::Instant,
    prepared: std::time::Instant,
    admitted: std::time::Instant,
}

// Requests are immutable while queued. Evaluate these properties once,
// before handing the request to the deployment owner or looking ahead.
#[derive(Clone, Copy)]
struct Candidate {
    socket: i64,
    unbound: bool,
}

impl Candidate {
    fn inspect(request: &Request<RequestBodyKind>, sockets: Option<SocketConnection>) -> Option<Self> {
        use hyper::header::{AUTHORIZATION, COOKIE, UPGRADE};
        let headers = request.headers();
        let path = request.uri().path();
        if request.method() != hyper::Method::GET || !request.body().is_end_stream()
            || headers.contains_key(UPGRADE) || path.contains(';')
        {
            return None;
        }
        Some(Self {
            socket: sockets?.id(),
            unbound: !headers.contains_key(COOKIE)
                && !headers.contains_key(AUTHORIZATION) && !path.contains('%'),
        })
    }
}

// Move the request through both queues and any helper handoff in one box.
// Keep the admission permit with the request until dispatch starts.
struct QueuedRequest {
    // Only set after all local execution checks except lane acquisition.
    retry_local: bool,
    barrier: Option<local::Barrier>,
    candidate: Option<Candidate>,
    permit: OwnedSemaphorePermit,
    timing: Option<RequestTiming>,
    input: Box<binary_servlet::Incoming<RequestBodyKind>>,
    upgrade: Option<mpsc::UnboundedSender<binary_servlet::Handshake>>,
}

impl QueuedRequest {
    fn admit(self) -> (
        Box<binary_servlet::Incoming<RequestBodyKind>>,
        Option<mpsc::UnboundedSender<binary_servlet::Handshake>>,
    ) {
        drop(self.barrier);
        drop(self.permit);
        if let Some(t) = self.timing {
            eprintln!(
                "unjw servlet queue_us={} prepare_us={} admission_us={}",
                t.admitted.elapsed().as_micros(),
                (t.prepared - t.start).as_micros(),
                (t.admitted - t.prepared).as_micros()
            );
        }
        (self.input, self.upgrade)
    }
}

enum WorkerCommand {
    Refresh(Box<super::compute::Refresh>),
    Handle(QueuedRequest),
    Run(Box<dyn FnOnce(&mut binary_servlet::Deployment) + Send>),
    ExpireSessions,
    Stop(oneshot::Sender<Result<()>>),
}

// Keep the single channel's shutdown and expiry ordering. An already
// running exchange can resume ahead of queued requests, but after one
// such promotion the oldest waiting request gets the next turn.
struct WorkerInbox {
    rx: Option<std::sync::mpsc::Receiver<WorkerCommand>>,
    waiting: VecDeque<WorkerCommand>,
    promoted: bool,
}

impl WorkerInbox {
    fn new(rx: std::sync::mpsc::Receiver<WorkerCommand>) -> Self {
        Self {
            rx: Some(rx),
            waiting: VecDeque::new(),
            promoted: false,
        }
    }

    fn pair_socket(
        &self,
        first: &Request<RequestBodyKind>,
        candidate: Option<Candidate>,
        deployment: &binary_servlet::Deployment,
        active: &[i64],
    ) -> Option<i64> {
        let a = candidate?;
        let WorkerCommand::Handle(second) = self.waiting.front()? else {
            return None;
        };
        let b = second.candidate?;
        if a.socket == b.socket || active.contains(&b.socket)
            || (deployment.interleavable() && !(a.unbound && b.unbound))
        {
            return None;
        }
        deployment.can_pair(first.headers(), second.input.request.headers()).then_some(a.socket)
    }

    // Only consume a second adjacent, independently routable GET if
    // there is already work left for the owner. Never wait to fill a batch
    // or skip a command, a busy socket, or a maintenance barrier.
    fn additional(
        &mut self,
        first: i64,
        route: i32,
        pending: &[binary_servlet::PendingBatch],
    ) -> Option<(i64, Box<binary_servlet::Incoming<RequestBodyKind>>)> {
        let eligible = |command: &WorkerCommand| {
            let WorkerCommand::Handle(job) = command else {
                return None;
            };
            let candidate = job.candidate?;
            let id = candidate.socket;
            (candidate.unbound && id != first
                && job.input.prepared.route_index() == Some(route)
                && !pending.iter().any(|batch| batch.contains(id)))
                .then_some(id)
        };
        let second = eligible(self.waiting.front()?)?;
        if eligible(self.waiting.get(1)?)? == second {
            return None;
        }
        let WorkerCommand::Handle(job) = self.waiting.pop_front()? else {
            unreachable!()
        };
        Some((second, job.admit().0))
    }

    fn recv(&mut self) -> Option<WorkerCommand> {
        if self.waiting.is_empty() {
            // Only the owner may block on the channel. Park it directly
            // without entering a Tokio executor. Replies still wake async I/O.
            let next = self.rx.as_ref().unwrap().recv().ok()?;
            if !matches!(next, WorkerCommand::Handle(_)) {
                return Some(next);
            }
            self.waiting.push_back(next);
        }
        // Every deferred Handle keeps its permit, bounding lookahead to
        // MAX_QUEUED_REQUESTS plus at most one ordering barrier.
        if !self.promoted && matches!(self.waiting.back(), Some(WorkerCommand::Handle(_))) {
            while let Ok(command) = self.rx.as_ref().unwrap().try_recv() {
                match command {
                    WorkerCommand::Run(_) => {
                        self.promoted = true;
                        return Some(command);
                    }
                    WorkerCommand::Handle(_) => self.waiting.push_back(command),
                    WorkerCommand::Refresh(_) | WorkerCommand::ExpireSessions | WorkerCommand::Stop(_) => {
                        self.waiting.push_back(command);
                        break;
                    }
                }
            }
        }
        self.promoted = false;
        self.waiting.pop_front()
    }
}

#[derive(Clone)]
pub(in crate::runtime_cli) struct BinaryWorker {
    local: Option<Arc<local::Pool>>,
    tx: std::sync::mpsc::Sender<WorkerCommand>,
    admission: Arc<Semaphore>,
    ingress: Arc<binary_servlet::Ingress>,
    expire_pending: Arc<AtomicBool>,
}

impl BinaryWorker {
    pub(in crate::runtime_cli) async fn call<R: Send + 'static>(
        &self,
        task: impl FnOnce(&mut binary_servlet::Deployment) -> R + Send + 'static,
    ) -> Option<R> {
        let (done_tx, done_rx) = oneshot::channel();
        let barrier = self.local.as_ref().map(local::Pool::barrier);
        self.tx
            .send(WorkerCommand::Run(Box::new(move |deployment| {
                let _barrier = barrier;
                let _ = done_tx.send(task(deployment));
            })))
            .ok()?;
        done_rx.await.ok()
    }

    pub(super) fn expire_sessions(&self) {
        if self
            .expire_pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
            && self.tx.send(WorkerCommand::ExpireSessions).is_err()
        {
            self.expire_pending.store(false, Ordering::Release);
        }
    }
}

// One line per worker, independent of request tracing. Tokio blocking
// workers otherwise share the same name in /proc even across runtimes.
fn report_thread(role: &str) {
    #[cfg(target_os = "linux")]
    if std::env::var_os("UNJW_TRACE_SERVLET_THREADS").is_some() {
        eprintln!("unjw servlet role={role} tid={}", rustix::thread::gettid().as_raw_nonzero());
    }
    #[cfg(not(target_os = "linux"))]
    let _ = role;
}

pub(super) struct BinaryRunner {
    worker: BinaryWorker,
    join: tokio::task::JoinHandle<()>,
}

impl BinaryRunner {
    pub(super) fn spawn(mut deployment: binary_servlet::Deployment, allow_local: bool) -> Self {
        let ingress = Arc::new(deployment.ingress());
        let (tx, rx) = std::sync::mpsc::channel();
        let expire_pending = Arc::new(AtomicBool::new(false));
        let local = (allow_local && deployment.local_workers()).then(|| Arc::new(local::Pool::default()));
        let worker = BinaryWorker {
            local: local.clone(),
            admission: Arc::new(Semaphore::new(MAX_QUEUED_REQUESTS)),
            tx: tx.clone(),
            ingress,
            expire_pending: Arc::clone(&expire_pending),
        };
        let worker_tx = tx;
        let worker_expire = expire_pending;
        let join = tokio::task::spawn_blocking(move || {
            report_thread("owner");
            let mut inbox = WorkerInbox::new(rx);
            let continuation = continuation::Continuation::default();
            let deliver =
                |work, upgrade: Option<mpsc::UnboundedSender<binary_servlet::Handshake>>| match work
                {
                    Some(binary_servlet::Work::Upgrade(handshake)) => {
                        if let Some(upgrade) = upgrade {
                            let _ = upgrade.send(*handshake);
                        }
                    }
                    Some(binary_servlet::Work::Async(pending)) => {
                        let tx = worker_tx.clone();
                        tokio::spawn(async move {
                            let mut pending = Some(*pending);
                            while let Some(mut exchange) = pending {
                                let event = exchange.wait().await;
                                let (done_tx, done_rx) = oneshot::channel();
                                let job = WorkerCommand::Run(Box::new(move |deployment| {
                                    let _ = done_tx.send(deployment.resume(exchange, event));
                                }));
                                if tx.send(job).is_err() {
                                    break;
                                }
                                pending = done_rx.await.ok().flatten();
                            }
                        });
                    }
                    None => {}
                };
            let mut batch = Vec::new();
            while let Some(command) = if !batch.is_empty() {
                inbox.waiting.pop_front()
            } else {
                inbox.recv()
            } {
                // Sampling needs the owner CPU lane but never accesses
                // deployment state, so no request or session barrier is needed.
                if let WorkerCommand::Refresh(ticket) = command {
                    if let Some(pool) = &local {
                        pool.refresh(*ticket);
                    }
                    continue;
                }
                let independent = match &command {
                    WorkerCommand::Handle(job) => job.candidate.filter(|c| c.unbound).map(|c| c.socket),
                    _ => None,
                };
                let _owner = local.as_ref().map(|pool| {
                    let guard = independent.is_none().then(|| pool.barrier());
                    (pool.enter(independent), guard)
                });
                deployment.before_command(independent);
                match command {
                    WorkerCommand::Handle(job) => {
                        let offered = local.as_ref().filter(|pool| {
                            !inbox.waiting.is_empty()
                                && batch.is_empty()
                                && !worker_expire.load(Ordering::Acquire)
                                && pool.offer_neighbor(&job, &mut inbox.waiting)
                        });
                        let candidate = job.candidate;
                        let (input, upgrade) = job.admit();
                        // Admit only adjacent, already queued requests on distinct
                        // sockets. A callback or maintenance command ends the batch.
                        let socket = if (batch.is_empty() || deployment.interleavable())
                            && batch.len() < unjw::wasm::archive_runtime::MAX_SERVLET_JOBS
                        {
                            inbox.pair_socket(&input.request, candidate, &deployment, &batch)
                        } else {
                            None
                        };
                        let route = input.prepared.route_index();
                        let input = if local.is_some() {
                            Some(input)
                        } else {
                            deployment.try_handoff(
                                input, socket,
                                |pending| inbox.additional(socket?, route?, pending),
                                || {
                                    let shared = continuation.clone();
                                    move |slot| shared.claim(slot)
                                },
                            )
                        };
                        if let Some(input) = input {
                            let work = continuation.execute(
                                &mut deployment, &mut inbox, input, candidate, socket.is_some(),
                            );
                            if let Some(pool) = offered {
                                pool.reclaim(&mut inbox.waiting);
                            }
                            deliver(work, upgrade);
                            if let Some(pool) = &local {
                                pool.replenish(&deployment);
                            }
                        }
                        if let Some(id) = socket && deployment.has_parked_compute() {
                            batch.push(id);
                        } else {
                            while deployment.has_parked_compute() {
                                deliver(deployment.resume_compute(), None);
                            }
                            batch.clear();
                        }
                    }
                    WorkerCommand::Refresh(_) => unreachable!(),
                    WorkerCommand::Run(task) => task(&mut deployment),
                    WorkerCommand::ExpireSessions => {
                        worker_expire.store(false, Ordering::Release);
                        if let Err(error) = deployment.expire_sessions() {
                            eprintln!("error expiring HTTP sessions: {error:#}");
                        }
                    }
                    WorkerCommand::Stop(done) => {
                        if let Some(pool) = &local {
                            pool.stop();
                        }
                        let _ = done.send(deployment.stop());
                        break;
                    }
                }
            }
        });
        Self { worker, join }
    }

    pub(super) fn worker(&self) -> BinaryWorker {
        self.worker.clone()
    }

    pub(super) async fn stop(self) -> Result<()> {
        let (done_tx, done_rx) = oneshot::channel();
        let _ = self.worker.tx.send(WorkerCommand::Stop(done_tx));
        let result = done_rx.await.unwrap_or(Ok(()));
        let _ = self.join.await;
        result
    }
}

#[derive(Clone)]
enum Serving {
    Standalone(standalone::Endpoint),
    #[cfg(feature = "compiler")]
    Component(Arc<Mutex<Deployment>>),
    Binary(BinaryWorker),
    #[cfg(feature = "compiler")]
    BinaryComponent(Arc<Mutex<binary_component::Deployment>>),
}

impl Serving {
    async fn expire_sessions(&self) -> anyhow::Result<()> {
        match self {
            #[cfg(feature = "compiler")]
            Self::Component(instance) => {
                if let Ok(mut instance) = instance.try_lock() {
                    instance.expire_sessions().await?;
                }
            }
            #[cfg(feature = "compiler")]
            Self::BinaryComponent(instance) => {
                if let Ok(mut instance) = instance.try_lock() {
                    instance.expire_sessions().await?;
                }
            }
            Self::Standalone(_) => {}
            Self::Binary(worker) => {
                worker.expire_sessions();
            }
        }
        Ok(())
    }

    async fn handle(
        self,
        request: Request<hyper::body::Incoming>,
        upgrade: mpsc::UnboundedSender<binary_servlet::Handshake>,
        prepared: Option<(binary_servlet::Prepared, Option<std::time::Instant>)>,
        transport: Arc<binary_servlet::Transport>,
    ) -> std::io::Result<Response<WasiBody>> {
        #[cfg(feature = "compiler")]
        let request = if matches!(self, Self::Binary(_)) {
            request
        } else {
            let mut request = request;
            let extensions = request.extensions_mut();
            if let Some(sockets) = transport.sockets {
                extensions.insert(sockets);
            }
            if let Some(close) = &transport.close {
                extensions.insert(close.clone());
            }
            if let Some(attributes) = &transport.tls {
                extensions.insert(attributes.clone());
            }
            if matches!(self, Self::BinaryComponent(_)) {
                extensions.insert(transport.object.clone());
            }
            request
        };
        match self {
            #[cfg(feature = "compiler")]
            Self::Component(instance) => Ok(Box::pin(handle(instance, request)).await),
            #[cfg(feature = "compiler")]
            Self::BinaryComponent(instance) => Ok(Box::pin(binary_component::Deployment::handle(
                instance.lock_owned().await,
                request,
            ))
            .await),
            Self::Standalone(endpoint) => endpoint.handle(request).await,
            Self::Binary(worker) => {
                let (route, start) = prepared.expect("binary ingress prepared the request");
                enqueue_binary(
                    worker,
                    request.map(RequestBodyKind::Hyper),
                    Some(upgrade),
                    transport,
                    route,
                    start,
                )
                .await
            }
        }
    }
}

#[cfg(feature = "compiler")]
async fn serve_binary(
    worker: BinaryWorker,
    request: Request<RequestBodyKind>,
    upgrade: Option<mpsc::UnboundedSender<binary_servlet::Handshake>>,
) -> std::io::Result<Response<WasiBody>> {
    let start = super::compute::TRACE.then(std::time::Instant::now);
    let prepared = match worker.ingress.prepare(&request) {
        std::ops::ControlFlow::Continue(prepared) => prepared,
        std::ops::ControlFlow::Break(response) => return response,
    };
    let transport = Arc::new(binary_servlet::Transport::component(&request));
    enqueue_binary(worker, request, upgrade, transport, prepared, start).await
}

async fn enqueue_binary(
    worker: BinaryWorker,
    request: Request<RequestBodyKind>,
    upgrade: Option<mpsc::UnboundedSender<binary_servlet::Handshake>>,
    transport: Arc<binary_servlet::Transport>,
    prepared: binary_servlet::Prepared,
    start: Option<std::time::Instant>,
) -> std::io::Result<Response<WasiBody>> {
    let ready = start.map(|start| (start, std::time::Instant::now()));
    let Ok(permit) = worker.admission.clone().acquire_owned().await else {
        return Ok(empty_response(StatusCode::SERVICE_UNAVAILABLE));
    };
    receive_binary(publish_binary(
        &worker, request, upgrade, transport, prepared, ready, permit,
    )).await
}

fn publish_binary(
    worker: &BinaryWorker,
    request: Request<RequestBodyKind>,
    upgrade: Option<mpsc::UnboundedSender<binary_servlet::Handshake>>,
    transport: Arc<binary_servlet::Transport>,
    prepared: binary_servlet::Prepared,
    ready: Option<(std::time::Instant, std::time::Instant)>,
    permit: OwnedSemaphorePermit,
) -> oneshot::Receiver<HttpReply> {
    let (send, receive) = oneshot::channel();
    #[cfg(target_os = "linux")]
    let request = {
        let mut request = request;
        binary_servlet::timing::mark(&mut request, transport.sockets);
        request
    };
    // On shutdown a failed send drops the reply sender. Both paths then
    // return the same error as a worker that exited before responding.
    let candidate = Candidate::inspect(&request, transport.sockets);
    let mut retry_local = false;
    if let Some(pool) = &worker.local
        && let Some(c) = candidate.filter(|c| c.unbound)
        && prepared.route_index().is_some()
        && request.version() == hyper::Version::HTTP_11
        && transport.tls.is_none()
        // The connection and this request must be the sole holders. A
        // previous owner request may still be unwinding a committed body.
        && Arc::strong_count(&transport) == 2
        && !worker.expire_pending.load(Ordering::Acquire)
        && let Ok(driver) = tokio::runtime::Handle::try_current()
        && driver.runtime_flavor() == tokio::runtime::RuntimeFlavor::CurrentThread
    {
        let mut refresh = None;
        let loan = pool.borrow(c.socket, &driver, &mut refresh);
        if let Some(ticket) = refresh {
            let _ = worker.tx.send(WorkerCommand::Refresh(ticket));
        }
        if let Some(loan) = loan {
            drop(permit);
            let input = binary_servlet::Incoming { request, transport, prepared, reply: send };
            loan.start(input, &driver);
            return receive;
        }
        retry_local = true;
    }
    let barrier = worker.local.as_ref().and_then(|pool| {
        (!candidate.is_some_and(|c| c.unbound)).then(|| pool.barrier())
    });
    let _ = worker.tx.send(WorkerCommand::Handle(QueuedRequest {
        retry_local,
        barrier,
        candidate,
        permit,
        timing: ready.map(|(start, prepared)| RequestTiming {
            start, prepared, admitted: std::time::Instant::now(),
        }),
        input: Box::new(binary_servlet::Incoming { request, transport, prepared, reply: send }),
        upgrade,
    }));
    receive
}

async fn receive_binary(receive: oneshot::Receiver<HttpReply>) -> HttpReply {
    #[allow(unused_mut)]
    let mut response = receive.await
        .unwrap_or_else(|_| Ok(empty_response(StatusCode::INTERNAL_SERVER_ERROR)))?;
    #[cfg(target_os = "linux")]
    binary_servlet::timing::received(&mut response);
    Ok(response)
}

async fn shutdown_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            interrupt = tokio::signal::ctrl_c() => interrupt,
            _ = terminate.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}

#[cfg(feature = "compiler")]
struct Deployment {
    store: Store<HostState>,
    proxy: Proxy,
    close: Option<TypedFunc<(), ()>>,
    expire: Option<TypedFunc<(), ()>>,
    _temporary: ServletDirectory,
}

#[cfg(feature = "compiler")]
fn link_session_services(linker: &mut Linker<HostState>) -> Result<()> {
    let mut root = linker.root();
    root.func_wrap("unjw-servlet-wall-millis", |mut store, ()| {
        let now = wall_clock::Host::now(&mut WasiClocksView::clocks(store.data_mut()))?;
        let millis = now
            .seconds
            .wrapping_mul(1_000)
            .wrapping_add(u64::from(now.nanoseconds / 1_000_000));
        Ok((millis as i64,))
    })?;
    root.func_wrap("unjw-servlet-monotonic-nanos", |mut store, ()| {
        let now = monotonic_clock::Host::now(&mut WasiClocksView::clocks(store.data_mut()))?;
        Ok((now as i64,))
    })?;
    root.func_wrap("unjw-servlet-random", |mut store, ()| {
        let random = RandomHost::get_random_u64(store.data_mut().ctx().ctx.random())?;
        Ok((random as i64,))
    })?;
    Ok(())
}

pub(super) struct ServletDirectory(PathBuf);

impl ServletDirectory {
    pub(super) fn mount(wasi: &mut wasmtime_wasi::WasiCtxBuilder) -> Result<Self> {
        let temporary = Self::create().context("creating the Servlet temporary directory")?;
        wasi.preopened_dir(
            &temporary.0,
            unjw::wasm::archive_runtime::SERVLET_TEMP_MOUNT,
            FsPerms::ReadWrite,
        )
        .map_err(|error| error.context("preopening the Servlet temporary directory"))?;
        Ok(temporary)
    }

    fn create() -> std::io::Result<Self> {
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        for attempt in 0.. {
            let path = std::env::temp_dir()
                .join(format!("unjw-upload-{}-{attempt}", std::process::id()));
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        unreachable!()
    }
}

impl Drop for ServletDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(feature = "compiler")]
impl Deployment {
    async fn instantiate_with_realm(
        bytes: &[u8],
        directories: &[(PathBuf, String)],
        environment: &[(String, String)],
        realm: Realm,
        cache: Option<&super::aot_cache::Cache>,
    ) -> Result<Self> {
        let mut wasi = WasiCtx::builder();
        super::network::configure_wasi(&mut wasi);
        wasi.inherit_stdio().envs(environment);
        Self::instantiate_with_wasi(bytes, directories, realm, wasi, cache).await
    }

    async fn instantiate_with_wasi(
        bytes: &[u8],
        directories: &[(PathBuf, String)],
        realm: Realm,
        mut wasi: wasmtime_wasi::WasiCtxBuilder,
        cache: Option<&super::aot_cache::Cache>,
    ) -> Result<Self> {
        let bytes =
            unjw::wasm::link_servlet_runtime(bytes).context("linking the Servlet runtime")?;
        let engine = super::engine(unjw::wasm::uses_thread_scheduler(&bytes))?;
        let component = super::aot_cache::component(&engine, &bytes, cache)?;
        let mut linker = Linker::new(&engine);
        HostState::link(&mut linker)?;
        link_session_services(&mut linker)?;
        servlet_connection::link(&mut linker)?;
        servlet_routing::link(&mut linker)?;
        let temporary = ServletDirectory::mount(&mut wasi)?;
        super::preopen_directories(&mut wasi, directories)?;
        let mut host = HostState::new(wasi.build());
        host.realm = realm;
        let mut store = Store::new(&engine, host);
        let instance = linker.instantiate_async(&mut store, &component).await?;
        let proxy = Proxy::new(&mut store, &instance)?;
        let start = lifecycle_hook(&instance, &mut store, "unjw-servlet-start")?;
        let close = lifecycle_hook(&instance, &mut store, "unjw-servlet-stop")?;
        let expire = lifecycle_hook(&instance, &mut store, "unjw-servlet-expire")?;
        if let Some(start) = start {
            start
                .call_async(&mut store, ())
                .await
                .map_err(|error| error.context("starting Servlet deployment"))?;
        }
        Ok(Self {
            store,
            proxy,
            close,
            expire,
            _temporary: temporary,
        })
    }

    async fn expire_sessions(&mut self) -> Result<()> {
        if let Some(expire) = self.expire {
            expire.call_async(&mut self.store, ()).await?;
        }
        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        if let Some(close) = self.close.take() {
            close
                .call_async(&mut self.store, ())
                .await
                .map_err(|error| error.context("stopping Servlet deployment"))?;
        }
        Ok(())
    }
}

#[cfg(feature = "compiler")]
fn lifecycle_hook(
    instance: &Instance,
    store: &mut Store<HostState>,
    name: &str,
) -> Result<Option<TypedFunc<(), ()>>> {
    Ok(instance
        .get_func(&mut *store, name)
        .map(|hook| hook.typed(&mut *store))
        .transpose()
        .map_err(|error| error.context(format!("loading Servlet lifecycle export {name}")))?)
}

#[cfg(feature = "compiler")]
async fn handle<B>(deployment: Arc<Mutex<Deployment>>, request: Request<B>) -> Response<WasiBody>
where
    B: Body<Data = Bytes> + Send + 'static,
    B::Error: Into<HttpError>,
{
    let (send, receive) = oneshot::channel();
    tokio::spawn(async move {
        // Keep the store until the guest returns, including when the client can
        // already read headers or is still reading the response body.
        let mut deployment = deployment.lock().await;
        let Deployment { store, proxy, .. } = &mut *deployment;
        store.data_mut().servlet_connection.begin(
            request.version(),
            request.extensions().get::<SocketConnection>().copied(),
            request.uri().path_and_query().cloned(),
        );
        let result: Result<()> = async {
            let mut http = store.data_mut().http();
            let request = match http.new_incoming_request(Scheme::Http, request) {
                Ok(request) => request,
                Err(error) => {
                    let status = error
                        .downcast_ref::<ErrorResponse>()
                        .map_or(StatusCode::INTERNAL_SERVER_ERROR, ErrorResponse::status);
                    let _ = send.send(Ok(empty_response(status)));
                    return Err(error.into());
                }
            };
            let response = http.new_response_outparam(send)?;
            proxy
                .wasi_http_incoming_handler()
                .call_handle(&mut *store, request, response)
                .await?;
            Ok(())
        }
        .await;
        store.data_mut().servlet_connection.end();
        if let Err(error) = result {
            eprintln!("error calling Servlet deployment: {error:#}");
        }
    });

    match receive.await {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => {
            eprintln!("Servlet returned a WASI HTTP error: {error:?}");
            empty_response(StatusCode::INTERNAL_SERVER_ERROR)
        }
        Err(_) => empty_response(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub(super) fn empty_response(status: StatusCode) -> Response<WasiBody> {
    let mut response = Response::new(Empty::new().map_err(|never| match never {}).boxed_unsync());
    *response.status_mut() = status;
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn queued(admission: &Arc<Semaphore>) -> WorkerCommand {
        WorkerCommand::Handle(QueuedRequest {
            retry_local: false,
            barrier: None,
            candidate: None,
            permit: admission.clone().try_acquire_owned().unwrap(),
            timing: None,
            input: Box::new(binary_servlet::Incoming {
                transport: Default::default(),
                request: Request::new(RequestBodyKind::Boxed(
                    empty_response(StatusCode::OK).into_body(),
                )),
                prepared: binary_servlet::Prepared::Redirect,
                reply: oneshot::channel().0,
            }),
            upgrade: None,
        })
    }

    #[test]
    fn grouped_requests_require_independent_neighbors_and_owner_work() {
        let admission = Arc::new(Semaphore::new(3));
        let (_, rx) = std::sync::mpsc::channel();
        let mut inbox = WorkerInbox::new(rx);
        let request = |socket, index, unbound| {
            let WorkerCommand::Handle(mut job) = queued(&admission) else { unreachable!() };
            job.candidate = Some(Candidate { socket, unbound });
            job.input.prepared = binary_servlet::Prepared::Dispatch {
                prefix_len: 0,
                normalized: None,
                index: Some(index),
            };
            WorkerCommand::Handle(job)
        };
        inbox.waiting.push_back(request(2, 7, true));
        assert!(inbox.additional(1, 7, &[]).is_none());
        for barrier in [
            WorkerCommand::ExpireSessions,
            request(3, 7, false),
            request(3, 8, true),
        ] {
            inbox.waiting.push_back(barrier);
            assert!(inbox.additional(1, 7, &[]).is_none());
            inbox.waiting.pop_back();
        }
        inbox.waiting.push_back(request(3, 7, true));
        for busy in [1, 2, 3] {
            assert!(inbox.additional(busy, 7, &[binary_servlet::PendingBatch::new(0, 4, Some(2))]).is_none());
        }
        assert!(inbox.additional(2, 7, &[]).is_none());
        assert!(inbox.additional(3, 7, &[]).is_none());
        assert!(inbox.additional(1, 7, &[binary_servlet::PendingBatch::new(0, 3, None)]).is_none());
        assert_eq!(admission.available_permits(), 1);
        assert_eq!(inbox.additional(1, 7, &[]).unwrap().0, 2);
        assert_eq!(admission.available_permits(), 2);
        assert_eq!(inbox.waiting.len(), 1);
    }

    #[test]
    fn resumptions_share_turns_under_saturation() {
        let admission = Arc::new(Semaphore::new(MAX_QUEUED_REQUESTS));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut inbox = WorkerInbox::new(rx);
        for _ in 0..MAX_QUEUED_REQUESTS {
            tx.send(queued(&admission)).unwrap();
        }
        for _ in 0..2 {
            tx.send(WorkerCommand::Run(Box::new(|_| {}))).unwrap();
        }
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Run(_))));
        assert_eq!(admission.available_permits(), 0);
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Handle(_))));
        assert_eq!(admission.available_permits(), 1);
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Run(_))));
        drop(inbox);
        assert_eq!(admission.available_permits(), MAX_QUEUED_REQUESTS);
    }

    #[test]
    fn maintenance_and_shutdown_are_ordering_barriers() {
        let admission = Arc::new(Semaphore::new(2));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut inbox = WorkerInbox::new(rx);
        tx.send(queued(&admission)).unwrap();
        tx.send(WorkerCommand::ExpireSessions).unwrap();
        tx.send(queued(&admission)).unwrap();
        tx.send(WorkerCommand::Stop(oneshot::channel().0)).unwrap();
        tx.send(WorkerCommand::Run(Box::new(|_| {}))).unwrap();
        drop(tx);
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Handle(_))));
        assert!(matches!(inbox.recv(), Some(WorkerCommand::ExpireSessions)));
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Handle(_))));
        assert!(matches!(inbox.recv(), Some(WorkerCommand::Stop(_))));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn dedicated_blocking_thread_supports_in_tokio_and_spawn() {
        let value = tokio::task::spawn_blocking(|| {
            let spawned = tokio::spawn(async { 21usize });
            wasmtime_wasi::runtime::in_tokio(async move { spawned.await.unwrap() * 2 })
        })
        .await
        .unwrap();
        assert_eq!(value, 42);
    }
}
