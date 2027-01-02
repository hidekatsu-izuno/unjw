//! Core and component adapters for shared ZIP streams.
use super::{
    http_host::HostState,
    native_memory::{self, Memory},
};
pub(super) use unjw_zip::{Streams, ZipInflater};
use wasmtime::{Caller, Result, component::WasmList, ensure, error::Context};
use zlib_rs::ReturnCode;

pub(super) const CORE_MODULE: &str = "unjw:runtime/zip-stream";
pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/zip-stream@0.1.0";
const BUFFER: &str = "unjw-zip-stream-buffer";
const OUTPUT_START: usize = 32;

struct Step {
    packed: i64,
    status: i32,
    output: Vec<u8>,
}

struct Source<'a> {
    direct: bool,
    bytes: &'a [u8],
    address: i64,
    length: i32,
}

impl Source<'_> {
    fn read<T>(&self, memory: &Memory, read: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        if self.direct {
            memory.with_bytes(self.address, i64::from(self.length), read)
        } else {
            ensure!(
                usize::try_from(self.length)? == self.bytes.len(),
                "invalid Java ZIP input length"
            );
            read(self.bytes)
        }
    }
}

struct Request<'a> {
    mode: i32,
    id: i64,
    input: &'a [u8],
    address: i64,
    length: i32,
    target: i64,
    capacity: i32,
    flush: i32,
    params: i32,
}

fn step(streams: &Streams, memory: &Memory, request: Request<'_>) -> Result<Step> {
    let direct_output = request.mode & 4 != 0;
    if direct_output {
        memory.check_write(request.target, i64::from(request.capacity))?;
    }
    let capacity = usize::try_from(request.capacity)?;
    let output = if capacity == 0 {
        Some(Vec::new())
    } else {
        native_memory::zeroed(capacity)
    };
    let Some(output) = output else {
        return Ok(Step {
            packed: 0,
            status: ReturnCode::MemError as i32,
            output: Vec::new(),
        });
    };
    let source = Source {
        direct: request.mode & 2 != 0,
        bytes: request.input,
        address: request.address,
        length: request.length,
    };
    let mut result = source.read(memory, |input| {
        let (packed, status, output) = streams.codec_step(
            request.id,
            request.mode & 1 != 0,
            input,
            output,
            request.flush,
            request.params,
        )?;
        Ok(Step {
            packed,
            status,
            output,
        })
    })?;
    if direct_output {
        memory.write_bytes(request.target, &result.output)?;
        result.output.clear();
    }
    Ok(result)
}

fn dictionary(
    streams: &Streams,
    memory: &Memory,
    mode: i32,
    id: i64,
    input: &[u8],
    address: i64,
    length: i32,
) -> Result<i32> {
    let source = Source {
        direct: mode & 2 != 0,
        bytes: input,
        address,
        length,
    };
    source.read(memory, |input| streams.dictionary(id, mode & 1 != 0, input))
}

fn bytes(buffer: &[u8], offset: i32, length: i32) -> Result<&[u8]> {
    buffer
        .get(usize::try_from(offset)?..)
        .and_then(|tail| tail.get(..usize::try_from(length).ok()?))
        .context("Java ZIP stream buffer range out of bounds")
}

pub(super) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    state: fn(&T) -> (&Streams, &Memory),
) -> Result<()> {
    linker.func_wrap(
        CORE_MODULE,
        "open",
        move |caller: Caller<'_, T>, inflate, level, strategy, nowrap| {
            state(caller.data())
                .0
                .open(inflate, level, strategy, nowrap)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "adler",
        move |caller: Caller<'_, T>, id, inflate: i32| {
            state(caller.data()).0.raw_adler(id, inflate != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "reset",
        move |caller: Caller<'_, T>, id, inflate: i32| {
            state(caller.data()).0.reset(id, inflate != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "close",
        move |caller: Caller<'_, T>, id, inflate: i32| {
            state(caller.data()).0.close(id, inflate != 0)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "dictionary",
        move |mut caller: Caller<'_, T>, mode, id, ptr, size, address, length| {
            let buffer = caller
                .get_export(BUFFER)
                .and_then(|item| item.into_memory())
                .context("missing Java ZIP stream buffer")?;
            let (streams, memory) = state(caller.data());
            dictionary(
                streams,
                memory,
                mode,
                id,
                bytes(buffer.data(&caller), ptr, size)?,
                address,
                length,
            )
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "step",
        move |mut caller: Caller<'_, T>,
              mode,
              id,
              ptr,
              size,
              address,
              length,
              target,
              capacity,
              flush,
              params,
              result: i32| {
            let buffer = caller
                .get_export(BUFFER)
                .and_then(|item| item.into_memory())
                .context("missing Java ZIP stream buffer")?;
            let (bytes_and_result, data) = buffer.data_and_store_mut(&mut caller);
            let (streams, memory) = state(data);
            // Reserve the complete output range before the stream advances.
            let header = usize::try_from(result)?;
            ensure!(
                header == 0 && bytes_and_result.len() >= OUTPUT_START,
                "invalid ZIP stream result location"
            );
            if mode & 4 == 0 {
                bytes(bytes_and_result, OUTPUT_START as i32, capacity)?;
            }
            let request = Request {
                mode,
                id,
                input: bytes(bytes_and_result, ptr, size)?,
                address,
                length,
                target,
                capacity,
                flush,
                params,
            };
            let step = step(streams, memory, request)?;
            bytes_and_result[0..8].copy_from_slice(&step.packed.to_le_bytes());
            bytes_and_result[8..12].copy_from_slice(&step.status.to_le_bytes());
            bytes_and_result[12..16].copy_from_slice(&(OUTPUT_START as i32).to_le_bytes());
            bytes_and_result[16..20].copy_from_slice(&(step.output.len() as i32).to_le_bytes());
            bytes_and_result[OUTPUT_START..][..step.output.len()].copy_from_slice(&step.output);
            Ok(())
        },
    )?;
    Ok(())
}

pub(super) fn link(linker: &mut wasmtime::component::Linker<HostState>) -> Result<()> {
    let mut interface = linker.instance(COMPONENT_INTERFACE)?;
    interface.func_wrap("open", |store, (inflate, level, strategy, nowrap)| {
        Ok((store
            .data()
            .zip_streams
            .open(inflate, level, strategy, nowrap),))
    })?;
    interface.func_wrap("adler", |store, (id, inflate): (i64, i32)| {
        Ok((store.data().zip_streams.raw_adler(id, inflate != 0)?,))
    })?;
    interface.func_wrap("reset", |store, (id, inflate): (i64, i32)| {
        Ok((store.data().zip_streams.reset(id, inflate != 0)?,))
    })?;
    interface.func_wrap("close", |store, (id, inflate): (i64, i32)| {
        store.data().zip_streams.close(id, inflate != 0)
    })?;
    interface.func_wrap(
        "dictionary",
        |store, (mode, id, input, address, length): (_, _, WasmList<u8>, _, _)| {
            let state = store.data();
            Ok((dictionary(
                &state.zip_streams,
                &state.native_memory,
                mode,
                id,
                input.as_le_slice(&store),
                address,
                length,
            )?,))
        },
    )?;
    interface.func_wrap(
        "step",
        |store,
         (mode, id, input, address, length, target, capacity, flush, params): (
            _,
            _,
            WasmList<u8>,
            _,
            _,
            _,
            _,
            _,
            _,
        )| {
            let state = store.data();
            let request = Request {
                mode,
                id,
                input: input.as_le_slice(&store),
                address,
                length,
                target,
                capacity,
                flush,
                params,
            };
            let result = step(&state.zip_streams, &state.native_memory, request)?;
            Ok(((result.packed, result.status, result.output),))
        },
    )?;
    Ok(())
}
