//! Hand accepted guest sockets to the Servlet connection driver after JSSE
//! has performed its handshake. No listener or new Wasm instance is created here.
mod routes;
use super::*;
use crate::runtime_cli::{archive::host_ref, servlet_host::standalone::Exchange};
struct HttpStream(Arc<Streams>);
impl AsyncRead for HttpStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &mut tio::ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let mut reader = self
            .0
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
        let mut writer = self
            .0
            .writer
            .try_lock()
            .map_err(|_| io::ErrorKind::WouldBlock)?;
        Pin::new(&mut *writer).poll_write(cx, buf)
    }
    fn poll_flush(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        let mut writer = self
            .0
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
    let socket = connected(&caller, &handle)?;
    let (peer, local) = {
        let guard = socket.endpoints.lock_unpoisoned();
        let endpoint = guard.as_ref().context("unconnected REST socket")?;
        (endpoint.peer, endpoint.local)
    };
    let result = in_tokio(async {
        time::timeout(Duration::from_secs(10), async {
            let stream = HttpStream(socket.open().await.ok()?);
            Exchange::begin(stream, peer, local, socket.secure(), limit).await
        })
        .await
        .ok()
        .flatten()
    });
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
