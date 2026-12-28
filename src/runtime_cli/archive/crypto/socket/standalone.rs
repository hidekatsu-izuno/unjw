//! Reuse the guest listener for bounded HTTP reception. TLS sockets enter
//! the Servlet driver only after JSSE has completed the guest handshake.
mod events;
mod routes;
use super::*;
use crate::runtime_cli::{archive::host_ref, servlet_host::standalone::Exchange};
struct HttpStream {
    streams: Arc<Streams>,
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
        self.poll_flush(cx)
    }
}
type Pending = SyncMutex<Option<Exchange>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    routes::link(linker)?;
    events::link(linker)?;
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
                e.response_headers.append(key, value);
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
            // TLS setup needs guest JSSE callbacks. Never accept an encrypted
            // socket through the plain HTTP path, even for a hand-built Wasm.
            if registry.is_none()
                || listener
                    .common
                    .configuration
                    .lock_unpoisoned()
                    .tls
                    .is_some()
            {
                wasmtime::bail!("invalid standalone HTTP listener");
            }
            in_tokio(next_request(listener, limit))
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
pub(super) type Receivers = Mutex<tokio::task::JoinSet<Option<Exchange>>>;

async fn next_request(listener: &Listener, limit: usize) -> Option<Exchange> {
    use crate::runtime_cli::servlet_host::MAX_QUEUED_REQUESTS;
    let mut readers = listener.rest.get_or_init(Default::default).lock().await;
    let mut closed = listener.common.closed.subscribe();
    loop {
        tokio::select! {
            biased;
            _ = closed.wait_for(|v| *v) => return None,
            done = readers.join_next(), if !readers.is_empty() => {
                if let Some(Ok(Some(mut exchange))) = done {
                    exchange.listener_closed = Some(listener.common.closed.subscribe());
                    return Some(exchange);
                }
            }
            accepted = listener.accept(), if readers.len() < MAX_QUEUED_REQUESTS => {
                let socket = accepted.ok()?;
                readers.spawn(async move { read_request(&socket, limit).await });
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
            writing: false,
            reader: None,
        };
        Exchange::begin(stream, peer, local, socket.secure(), limit).await
    })
    .await
    .ok()
    .flatten()
}
