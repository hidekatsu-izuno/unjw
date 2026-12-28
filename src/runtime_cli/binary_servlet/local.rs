//! Private Stores run on an HTTP connection's event loop. Only the verified
//! synchronous GET subset can enter here. A full response channel must yield
//! to Hyper, even for a single very large PrintWriter.write.
use super::*;

pub(super) fn link_writers(linker: &mut Linker<Host>) -> Result<()> {
    linker.allow_shadowing(true);
    archive::link_local_classes(linker, runtime)?;
    linker.func_wrap_async_inline(abi::MODULE, Import::ServletWrite.name(), write_string)?;
    linker.func_wrap_async_inline(abi::MODULE, Import::ServletWriteChars.name(), write_chars)?;
    linker.allow_shadowing(false);
    Ok(())
}

async fn write_string(
    mut caller: Caller<'_, Host>,
    (token, text, mode): (i64, Option<GuestArray>, i32),
) -> wasmtime::Result<i32> {
    if mode == -3 {
        return Ok(active(&mut caller, token).map_or(0, Exchange::select_writer));
    }
    if mode < 0 {
        return write_text(&mut caller, token, &[], mode).map(i32::from);
    }
    let len = match &text {
        Some(array) => array.len(&caller)?,
        None => 0,
    };
    write(caller, token, text, 0, len, mode).await
}

async fn write_chars(
    caller: Caller<'_, Host>,
    (token, text, offset, length): (i64, GuestArray, i32, i32),
) -> wasmtime::Result<i32> {
    let offset = u32::try_from(offset)?;
    let length = u32::try_from(length)?;
    let total = text.len(&caller)?;
    wasmtime::ensure!(
        offset.checked_add(length).is_some_and(|end| end <= total),
        "invalid Servlet character slice"
    );
    write(caller, token, Some(text), offset, length, 0).await
}

async fn write(
    mut caller: Caller<'_, Host>,
    token: i64,
    text: Option<GuestArray>,
    mut offset: u32,
    mut length: u32,
    mode: i32,
) -> wasmtime::Result<i32> {
    // Each chunk below can publish at most one frame. The exchange has
    // exactly one producer, so a free slot stays free until we write.
    if let Some(text) = text {
        while length > 0 {
            let n = length.min(COPY_SIZE as u32);
            if !response_output::writer_ready(&mut caller, token).await
                || !write_guest_chars(&mut caller, token, &text, offset, n, 0)?
            {
                return Ok(0);
            }
            offset += n;
            length -= n;
        }
    }
    if mode == 1 {
        if !response_output::writer_ready(&mut caller, token).await {
            return Ok(0);
        }
        return write_text(&mut caller, token, &[], 1).map(i32::from);
    }
    Ok(1)
}

impl Deployment {
    pub(in crate::runtime_cli) fn local_workers(&self) -> bool {
        self.direct.is_some() && self.isolated.enabled()
    }

    pub(in crate::runtime_cli) fn stop_local(&mut self) -> Result<()> {
        let _java = self.store.data().archive.enter_java();
        self.store.data_mut().routing.mapper_ready = false;
        tokio::runtime::Handle::current().block_on(self.stop.call_async(&mut self.store, ()))?;
        Ok(())
    }

    pub(in crate::runtime_cli) fn new_local(&self) -> Result<Box<Self>> {
        self.isolated.create.as_ref().unwrap()(true).map(Box::new)
    }

    pub(in crate::runtime_cli) async fn execute_local<B>(&mut self, input: Box<Incoming<B>>)
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        let Incoming {
            mut request,
            transport,
            prepared,
            reply,
        } = *input;
        if transport
            .close
            .as_ref()
            .is_some_and(CloseConnection::requested)
        {
            let _ = reply.send(Err(std::io::ErrorKind::ConnectionAborted.into()));
            return;
        }
        #[cfg(target_os = "linux")]
        let sample = timing::begin(&mut request);
        let mut reply = Some(reply);
        let (selected, token) =
            match self.prepare_dispatch(request, prepared, &transport, &mut reply) {
                Ok(Some(call)) => call,
                Ok(None) => return,
                Err(status) => {
                    if let Some(reply) = reply {
                        let _ = reply.send(Ok(empty_response(status)));
                    }
                    return;
                }
            };
        let _java = self.store.data().archive.enter_java();
        #[cfg(target_os = "linux")]
        let enter = sample
            .as_ref()
            .map(|_| (std::time::Instant::now(), thread_cpu()));
        let result = if let Some(direct) = &self.direct
            && selected >= 0
        {
            let verb = verb_tag(self.store.data().exchange.as_ref().unwrap().method.as_str());
            direct
                .call_async(&mut self.store, (selected, token, verb))
                .await
        } else {
            self.handle
                .call_async(&mut self.store, (selected, token))
                .await
        };
        #[cfg(target_os = "linux")]
        let exit = sample
            .as_ref()
            .map(|_| (std::time::Instant::now(), thread_cpu()));
        assert!(self.finish_dispatch(token, result).is_none());
        #[cfg(target_os = "linux")]
        if let (Some(sample), Some((a, b)), Some((c, d))) = (sample, enter, exit) {
            sample.finish(a, c, b, d, true, self.store.data());
        }
        if let Some(counters) = &mut self.host_calls {
            counters.report(&mut self.store);
        }
    }
}

#[cfg(all(test, feature = "compiler"))]
#[tokio::test]
async fn inline_host_call_can_cancel_resume_and_trap() -> Result<()> {
    use std::task::{Context, Waker};

    async fn invoke(
        mut caller: Caller<'_, u32>,
        (n,): (i32,),
    ) -> wasmtime::Result<i32> {
        *caller.data_mut() += 1;
        if n == 0 {
            std::future::pending::<()>().await;
        }
        if n > 0 {
            tokio::task::yield_now().await;
        }
        wasmtime::ensure!(n >= 0, "expected host error");
        Ok(n + *caller.data() as i32)
    }

    let engine = wasmtime::Engine::default();
    let mut linker = Linker::new(&engine);
    linker.func_wrap_async_inline("host", "invoke", invoke)?;
    let wasm = wat::parse_str(
        r#"(module
          (import "host" "invoke" (func $invoke (param i32) (result i32)))
          (func (export "run") (param i32) (result i32)
            local.get 0 call $invoke))"#,
    )?;
    let module = wasmtime::Module::new(&engine, wasm)?;
    let mut store = wasmtime::Store::new(&engine, 0u32);
    let instance = linker.instantiate_async(&mut store, &module).await?;
    let run = instance.get_typed_func::<i32, i32>(&mut store, "run")?;
    {
        let mut call = std::pin::pin!(run.call_async(&mut store, 0));
        assert!(call.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_pending());
    }
    assert_eq!(*store.data(), 1);
    assert_eq!(run.call_async(&mut store, 10).await?, 12);
    let error = run.call_async(&mut store, -1).await.unwrap_err();
    assert!(format!("{error:#}").contains("expected host error"));
    assert_eq!(run.call_async(&mut store, 10).await?, 14);
    Ok(())
}
