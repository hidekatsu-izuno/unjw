//! Reuse the guest listener for bounded HTTP reception. TLS sockets enter
//! the Servlet driver only after JSSE has completed the guest handshake.
mod events;
mod routes;
use super::*;
use crate::runtime_cli::servlet_host::MAX_QUEUED_REQUESTS;
use crate::runtime_cli::{archive::host_ref, servlet_host::standalone::Exchange};
struct HttpStream {
    streams: Arc<Streams>,
    detached_tls: bool,
    writing: bool,
    reader: Option<std::task::Waker>,
}
impl AsyncRead for HttpStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &mut tio::ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.writing {
            self.get_mut().reader = Some(cx.waker().clone());
            return Poll::Pending;
        }
        let mut reader = self
            .streams
            .reader
            .try_lock()
            .map_err(|_| io::ErrorKind::WouldBlock)?;
        Pin::new(&mut *reader).poll_read(cx, buf)
    }
}
impl AsyncWrite for HttpStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let mut writer = this
            .streams
            .writer
            .try_lock()
            .map_err(|_| io::ErrorKind::WouldBlock)?;
        let result = Pin::new(&mut *writer).poll_write(cx, buf);
        // JSSE uses a single SSL object for both halves. After WANT_WRITE
        // OpenSSL requires the write to be retried before any other I/O.
        if this.streams.session.is_some() {
            this.writing = result.is_pending();
            if !this.writing
                && let Some(reader) = this.reader.take()
            {
                reader.wake();
            }
        }
        result
    }
    fn poll_flush(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        let mut writer = self
            .streams
            .writer
            .try_lock()
            .map_err(|_| io::ErrorKind::WouldBlock)?;
        Pin::new(&mut *writer).poll_flush(cx)
    }
    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        if !self.detached_tls {
            return self.poll_flush(cx);
        }
        // After handoff the guest no longer closes this connection.
        let mut writer = self
            .streams
            .writer
            .try_lock()
            .map_err(|_| io::ErrorKind::WouldBlock)?;
        Pin::new(&mut *writer).poll_shutdown(cx)
    }
}
type Pending = SyncMutex<Option<Exchange>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    routes::link(linker)?;
    events::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestTlsPoll.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<i32> {
            let Endpoint::Listener(listener) = endpoint(&caller, &handle)? else {
                wasmtime::bail!("expected standalone TLS listener");
            };
            if !secure_listener(listener) {
                wasmtime::bail!("expected standalone TLS listener");
            }
            Ok(in_tokio(poll_tls(listener)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestTlsSubmit.name(),
        |caller: Caller<'_, T>, handle: Handle, connection: Handle, limit: i32| -> Result<i32> {
            let (Endpoint::Listener(listener), Endpoint::Socket(socket)) =
                (endpoint(&caller, &handle)?, endpoint(&caller, &connection)?)
            else {
                wasmtime::bail!("expected accepted standalone TLS socket");
            };
            Ok(i32::from(in_tokio(submit_tls(
                listener,
                socket,
                limit.max(0) as usize,
            ))))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestReceive.name(),
        |caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            receive(
                caller,
                handle,
                template,
                crate::runtime_cli::binary_servlet::parameters::MAX_POST_BYTES as usize,
                None,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestRequest.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         template: GuestArray,
         limit: i32,
         registry: Option<Handle>| {
            receive(
                caller,
                handle,
                template,
                limit.max(0) as usize,
                Some(registry),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestHeader.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         name: GuestArray,
         value: GuestArray|
         -> Result<i32> {
            let Ok(key) =
                hyper::header::HeaderName::from_bytes(string(&mut caller, &name)?.as_bytes())
            else {
                return Ok(0);
            };
            let Ok(value) =
                hyper::header::HeaderValue::from_bytes(string(&mut caller, &value)?.as_bytes())
            else {
                return Ok(0);
            };
            if !matches!(
                key.as_str(),
                "content-length"
                    | "connection"
                    | "transfer-encoding"
                    | "upgrade"
                    | "keep-alive"
                    | "trailer"
                    | "proxy-connection"
                    | "te"
            ) {
                let mut guard = host_ref::<Pending, _>(&caller, &handle, "invalid REST exchange")?
                    .lock_unpoisoned();
                let e = guard.as_mut().context("closed REST exchange")?;
                if crate::runtime_cli::http_fields::append(&mut e.response_headers, key, value)
                    .is_err()
                {
                    return Ok(0);
                }
            }
            Ok(1)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestReply.name(),
        |mut caller: Caller<'_, T>, handle: Handle, status: i32, bytes: GuestArray| -> Result<()> {
            let pending = host_ref::<Pending, _>(&caller, &handle, "invalid REST exchange")?
                .lock_unpoisoned()
                .take();
            if let Some(exchange) = pending {
                let data = GuestBytes::new(&caller, &bytes, 0, bytes.len(&caller)? as i32)?;
                let mut body = vec![0; data.len()];
                data.copy_to(&mut caller, 0, &mut body)?;
                in_tokio(async {
                    let _ = time::timeout(
                        Duration::from_secs(10),
                        exchange.finish(status as u16, body),
                    )
                    .await;
                });
            }
            Ok(())
        },
    )?;
    Ok(())
}

fn receive<T: 'static>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    template: GuestArray,
    limit: usize,
    registry: Option<Option<Handle>>,
) -> Result<(Option<Handle>, Option<GuestArray>)> {
    let result = match endpoint(&caller, &handle)? {
        Endpoint::Socket(socket) => in_tokio(read_request(socket, limit)),
        Endpoint::Listener(listener) => {
            if registry.is_none() {
                wasmtime::bail!("invalid standalone HTTP listener");
            }
            if secure_listener(listener) {
                // Never parse bytes from a TLS listener as plaintext.
                let Some(queue) = listener.rest.get() else {
                    wasmtime::bail!("no completed standalone HTTPS request");
                };
                in_tokio(async { queue.lock().await.ready.take() })
            } else {
                in_tokio(next_request(listener, limit))
            }
        }
    };
    let Some(mut exchange) = result else {
        return Ok((None, None));
    };
    let chars = match registry {
        Some(routes) => routes::resolve(&mut caller, routes, &mut exchange, &template)?,
        None => Some(char_array(
            &mut caller,
            &template,
            format!("{} {}", exchange.method, exchange.uri.path()).encode_utf16(),
        )?),
    };
    Ok((
        Some(ExternRef::new(&mut caller, Pending::new(Some(exchange)))?),
        chars,
    ))
}

// Only the guest dispatches a resource method. Each host task drives a
// single HTTP connection until its complete request is ready for dispatch.
// Completed but undispatched requests still count against the same limit.
pub(super) type Receivers = Mutex<Queue>;

#[derive(Default)]
pub(super) struct Queue {
    readers: tokio::task::JoinSet<Option<Exchange>>,
    pending: Option<Arc<Socket>>,
    accepted: std::sync::Weak<Socket>,
    ready: Option<Exchange>,
}

impl Queue {
    pub(super) async fn shutdown(&mut self) {
        self.pending.take();
        self.ready.take();
        self.readers.shutdown().await;
    }
}

fn secure_listener(listener: &Listener) -> bool {
    listener
        .common
        .configuration
        .lock_unpoisoned()
        .tls
        .is_some()
}

// Keep JSSE's ordinary accept path, including the guest's key manager,
// trust manager and handshake callbacks. Only the built-in REST loop stages
// connections. A normal ServerSocket has no queue.
pub(super) async fn accept(listener: &Listener) -> SocketResult<Arc<Socket>> {
    if let Some(queue) = listener.rest.get() {
        let mut queue = queue.lock().await;
        if let Some(socket) = queue.pending.take() {
            queue.accepted = Arc::downgrade(&socket);
            return Ok(socket);
        }
    }
    listener.accept().await.map(Arc::new)
}

// 1 asks the guest to accept and handshake, 0 dispatches a complete
// request, -1 reports listener termination. No polling timer is needed.
async fn poll_tls(listener: &Listener) -> i32 {
    let mut queue = listener.rest.get_or_init(Default::default).lock().await;
    if queue.ready.is_some() {
        return 0;
    }
    if queue.pending.is_some() {
        return 1;
    }
    match queue.next(listener).await {
        Some(Next::Request(exchange)) => {
            queue.ready = Some(exchange);
            0
        }
        Some(Next::Connection(socket)) => {
            queue.pending = Some(Arc::new(socket));
            1
        }
        None => -1,
    }
}

async fn submit_tls(listener: &Listener, socket: &Arc<Socket>, limit: usize) -> bool {
    let Some(queue) = listener.rest.get() else {
        return false;
    };
    let mut queue = queue.lock().await;
    if !queue.accepted.ptr_eq(&Arc::downgrade(socket))
        || queue.readers.len() >= MAX_QUEUED_REQUESTS
        || *listener.common.closed.borrow()
        || *socket.common.closed.borrow()
    {
        return false;
    }
    let (peer, local) = {
        let endpoints = socket.endpoints.lock_unpoisoned();
        let Some(endpoint) = endpoints.as_ref() else {
            return false;
        };
        (endpoint.peer, endpoint.local)
    };
    let mut phase = socket.phase.lock().await;
    if !matches!(&*phase, Phase::Open(streams) if streams.session.is_some()) {
        return false;
    }
    // Transfer ownership to the HTTP driver. Wire owns the transport
    // until the response, timeout or cancellation drops the stream.
    let Phase::Open(streams) = std::mem::replace(&mut *phase, Phase::Failed(op::CLOSED)) else {
        unreachable!()
    };
    socket.release_transport();
    socket.common.closed.send_replace(true);
    queue.accepted = std::sync::Weak::new();
    queue.readers.spawn(async move {
        let stream = HttpStream {
            streams,
            detached_tls: true,
            writing: false,
            reader: None,
        };
        time::timeout(
            Duration::from_secs(10),
            Exchange::begin(stream, peer, local, true, limit),
        )
        .await
        .ok()
        .flatten()
    });
    true
}

enum Next {
    Connection(Socket),
    Request(Exchange),
}

impl Queue {
    // Both protocols reserve the same capacity for pending and completed
    // readers. Prefer a completed request under sustained incoming traffic.
    async fn next(&mut self, listener: &Listener) -> Option<Next> {
        let mut closed = listener.common.closed.subscribe();
        let readers = &mut self.readers;
        loop {
            tokio::select! {
                biased;
                _ = closed.wait_for(|v| *v) => return None,
                done = readers.join_next(), if !readers.is_empty() => {
                    if let Some(Ok(Some(mut exchange))) = done {
                        exchange.listener_closed = Some(listener.common.closed.subscribe());
                        return Some(Next::Request(exchange));
                    }
                }
                accepted = listener.accept(), if readers.len() < MAX_QUEUED_REQUESTS => {
                    return accepted.ok().map(Next::Connection);
                }
            }
        }
    }
}

async fn next_request(listener: &Listener, limit: usize) -> Option<Exchange> {
    let mut queue = listener.rest.get_or_init(Default::default).lock().await;
    loop {
        match queue.next(listener).await? {
            Next::Request(exchange) => return Some(exchange),
            Next::Connection(socket) => {
                queue
                    .readers
                    .spawn(async move { read_request(&socket, limit).await });
            }
        }
    }
}

async fn read_request(socket: &Socket, limit: usize) -> Option<Exchange> {
    let (peer, local) = {
        let guard = socket.endpoints.lock_unpoisoned();
        let endpoint = guard.as_ref()?;
        (endpoint.peer, endpoint.local)
    };
    time::timeout(Duration::from_secs(10), async {
        let stream = HttpStream {
            streams: socket.open().await.ok()?,
            detached_tls: false,
            writing: false,
            reader: None,
        };
        Exchange::begin(stream, peer, local, socket.secure(), limit).await
    })
    .await
    .ok()
    .flatten()
}
