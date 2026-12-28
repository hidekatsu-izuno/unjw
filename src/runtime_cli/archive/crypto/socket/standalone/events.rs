//! Only Java objects live in the guest. The sink and pending acknowledgements
//! belong to this deployment and never enter a global registry.
use super::*;
use crate::runtime_cli::servlet_host::standalone::events::{MAX_BYTES, Sink};
use std::fmt::Write;
use tokio::sync::oneshot;

type PendingSend = SyncMutex<Option<oneshot::Receiver<()>>>;
type Live = SyncMutex<Sink>;

// Limit the encoded representation too. A long sequence of newlines can
// otherwise expand to many times the size of the guest string.
#[derive(Default)]
struct FrameText(String);

impl Write for FrameText {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if text.len() > MAX_BYTES - self.0.len() {
            return Err(std::fmt::Error);
        }
        self.0.push_str(text);
        Ok(())
    }
}

fn encode(values: &[Option<String>], delay: i64) -> Option<hyper::body::Bytes> {
    let [id, event, comment, data] = values else {
        return None;
    };
    let mut body = FrameText::default();
    for (key, value) in [("id", id), ("event", event)] {
        if let Some(text) = value {
            writeln!(body, "{key}: {text}").ok()?;
        }
    }
    if delay >= 0 {
        writeln!(body, "retry: {delay}").ok()?;
    }
    for (key, value) in [("", comment), ("data", data)] {
        if let Some(text) = value {
            let mut rest = text.as_str();
            while let Some(at) = rest.find(['\n', '\r']) {
                writeln!(body, "{key}: {}", &rest[..at]).ok()?;
                let skip = if rest[at..].starts_with("\r\n") { 2 } else { 1 };
                rest = &rest[at + skip..];
            }
            writeln!(body, "{key}: {rest}").ok()?;
        }
    }
    body.write_char('\n').ok()?;
    Some(body.0.into())
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestEventOpen.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         listener: Option<Handle>,
         socket: Option<Handle>|
         -> Result<Handle> {
            let socket = match socket {
                Some(handle) => {
                    let Endpoint::Socket(socket) = endpoint(&caller, &handle)? else {
                        wasmtime::bail!("invalid REST stream socket")
                    };
                    Some(Arc::clone(socket))
                }
                None => None,
            };
            let mut exchange = host_ref::<Pending, _>(&caller, &handle, "invalid REST exchange")?
                .lock_unpoisoned()
                .take()
                .context("closed REST exchange")?;
            if exchange.listener_closed.is_none()
                && let Some(handle) = listener
            {
                exchange.listener_closed =
                    Some(endpoint(&caller, &handle)?.common().closed.subscribe());
            }
            let sink = in_tokio(async move {
                exchange.start_events(async move {
                    if let Some(socket) = socket {
                        let _ = socket.close().await;
                    }
                })
            });
            ExternRef::new(&mut caller, Live::new(sink))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestEventWrite.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         items: GuestArray,
         delay: i64|
         -> Result<Option<Handle>> {
            let fields = crate::runtime_cli::archive::crypto::strings(&mut caller, &items)?;
            // Invalid metadata fails just this send. Only an encoded size
            // overflow should abort the connection.
            if fields.len() != 4
                || fields[..2]
                    .iter()
                    .flatten()
                    .any(|s| s.contains(['\r', '\n', '\0']))
            {
                return Ok(None);
            }
            let bytes = encode(&fields, delay);
            let mut sink =
                host_ref::<Live, _>(&caller, &handle, "invalid SSE sink")?.lock_unpoisoned();
            let Some(bytes) = bytes else {
                sink.abort();
                return Ok(None);
            };
            let ack = sink.send(bytes);
            drop(sink);
            ack.map(|rx| ExternRef::new(&mut caller, PendingSend::new(Some(rx))))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestEventControl.name(),
        |caller: Caller<'_, T>, handle: Handle, mode: i32| -> Result<i32> {
            if mode == 2 {
                let pending = host_ref::<PendingSend, _>(&caller, &handle, "invalid SSE send")?
                    .lock_unpoisoned()
                    .take();
                return Ok(i32::from(pending.is_some_and(|rx| in_tokio(rx).is_ok())));
            }
            let mut sink =
                host_ref::<Live, _>(&caller, &handle, "invalid SSE sink")?.lock_unpoisoned();
            if mode == 1 {
                sink.close();
            }
            Ok(i32::from(sink.closed()))
        },
    )?;
    Ok(())
}
