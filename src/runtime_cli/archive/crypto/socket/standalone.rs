//! Hand accepted guest sockets to the Servlet connection driver after JSSE
//! has performed its handshake. No listener or new Wasm instance is created here.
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
    linker.func_wrap(
        abi::MODULE,
        Import::RestReceive.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| -> Result<_> {
            let socket = connected(&caller, &handle)?;
            let (peer, local) = {
                let guard = socket.endpoints.lock_unpoisoned();
                let endpoint = guard.as_ref().context("unconnected REST socket")?;
                (endpoint.peer, endpoint.local)
            };
            let result = in_tokio(async {
                time::timeout(Duration::from_secs(10), async {
                    let stream = HttpStream(socket.open().await.ok()?);
                    Exchange::begin(stream, peer, local, socket.secure()).await
                })
                .await
                .ok()
                .flatten()
            });
            let Some((key, exchange)) = result else {
                return Ok((None, None));
            };
            let chars = char_array(&mut caller, &template, key.encode_utf16())?;
            Ok((
                Some(ExternRef::new(&mut caller, Pending::new(Some(exchange)))?),
                Some(chars),
            ))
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
