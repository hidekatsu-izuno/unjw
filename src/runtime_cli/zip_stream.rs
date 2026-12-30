//! zlib stream ownership and the result protocol used by OpenJDK ZIP classes.

use std::{cell::RefCell, collections::BTreeMap, ffi::CStr, ptr};

use wasmtime::{Caller, Result, WeakGcRef, component::WasmList, ensure, error::Context};
use zlib_rs::{
    DeflateConfig, DeflateFlush, InflateConfig, InflateFlush, ReturnCode, Strategy,
    c_api::z_stream,
    deflate::{self, DeflateStream},
    inflate::{self, InflateStream},
};

use super::{
    http_host::HostState,
    native_memory::{self, Memory},
};

pub(super) const CORE_MODULE: &str = "unjw:runtime/zip-stream";
pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/zip-stream@0.1.0";
const BUFFER: &str = "unjw-zip-stream-buffer";
const OUTPUT_START: usize = 32;

#[derive(Default)]
pub(super) struct Streams(RefCell<StreamTable>);

#[derive(Default)]
struct StreamTable {
    next: i64,
    entries: BTreeMap<i64, Stream>,
    owner_epoch: u64,
}

struct Stream {
    inflate: bool,
    nowrap: bool,
    state: Box<z_stream>,
    owner: Option<WeakGcRef>,
}

// SAFETY: The Box preserves the address of the initialized z_stream across
// moves. Its default Rust allocator is thread-independent. Access is exclusive,
// and BorrowedBuffers detaches all caller storage before the stream can move.
unsafe impl Send for Stream {}

enum Codec<'a> {
    Inflate(&'a mut InflateStream<'a>),
    Deflate(&'a mut DeflateStream<'a>),
}

// The raw pointers in z_stream must not outlive either slice. Model
// the exclusive output borrow without storing another mutable reference
// alongside the pointer used by the codec.
struct BorrowedBuffers<'a> {
    stream: &'a mut Stream,
    _slices: std::marker::PhantomData<(&'a [u8], &'a mut [u8])>,
}

impl<'a> BorrowedBuffers<'a> {
    fn attach(stream: &'a mut Stream, input: &'a [u8], output: &'a mut [u8]) -> Option<Self> {
        // The Java result protocol reserves 31 bits per count.
        let available_in = i32::try_from(input.len()).ok()?;
        let available_out = i32::try_from(output.len()).ok()?;
        let state = &mut stream.state;
        state.next_in = input.as_ptr();
        state.avail_in = available_in as u32;
        state.next_out = output.as_mut_ptr();
        state.avail_out = available_out as u32;
        Some(Self {
            stream,
            _slices: std::marker::PhantomData,
        })
    }
}

impl Drop for BorrowedBuffers<'_> {
    fn drop(&mut self) {
        let state = &mut self.stream.state;
        state.next_in = ptr::null();
        state.next_out = ptr::null_mut();
        state.avail_in = 0;
        state.avail_out = 0;
    }
}

impl Stream {
    fn new(
        inflate: bool,
        level: i32,
        strategy: i32,
        nowrap: bool,
    ) -> std::result::Result<Self, i32> {
        let mut state = Box::<z_stream>::default();
        let window_bits = if nowrap { -15 } else { 15 };
        let status = if inflate {
            inflate::init(&mut state, InflateConfig { window_bits })
        } else {
            let strategy =
                Strategy::try_from(strategy).map_err(|_| ReturnCode::StreamError as i32)?;
            deflate::init(
                &mut state,
                DeflateConfig {
                    level,
                    window_bits,
                    strategy,
                    ..DeflateConfig::default()
                },
            )
        };
        if status == ReturnCode::Ok {
            Ok(Self {
                inflate,
                nowrap,
                state,
                owner: None,
            })
        } else {
            Err(status as i32)
        }
    }

    fn codec(&mut self) -> Option<Codec<'_>> {
        // SAFETY: Only a successful matching init constructs Stream. The mode
        // never changes, the borrow is exclusive and only Drop calls end.
        unsafe {
            if self.inflate {
                InflateStream::from_stream_mut(&mut *self.state).map(Codec::Inflate)
            } else {
                DeflateStream::from_stream_mut(&mut *self.state).map(Codec::Deflate)
            }
        }
    }

    fn reset(&mut self) -> i32 {
        let status = match self.codec() {
            Some(Codec::Inflate(stream)) => inflate::reset(stream),
            Some(Codec::Deflate(stream)) => deflate::reset(stream),
            None => ReturnCode::StreamError,
        };
        status as i32
    }

    fn dictionary(&mut self, bytes: &[u8]) -> i32 {
        if bytes.len() > i32::MAX as usize {
            return ReturnCode::StreamError as i32;
        }
        let status = match self.codec() {
            Some(Codec::Inflate(stream)) => inflate::set_dictionary(stream, bytes),
            Some(Codec::Deflate(stream)) => deflate::set_dictionary(stream, bytes),
            None => ReturnCode::StreamError,
        };
        status as i32
    }

    fn message(&self) -> Option<Vec<u16>> {
        if self.state.msg.is_null() {
            return None;
        }
        // SAFETY: zlib-rs uses static, nul-terminated diagnostic messages.
        let message = unsafe { CStr::from_ptr(self.state.msg) };
        Some(message.to_string_lossy().encode_utf16().collect())
    }

    fn step(&mut self, input: &[u8], mut output: Vec<u8>, flush: i32, params: i32) -> Step {
        let set_params = !self.inflate && params & 1 != 0;
        let output_len = output.len();
        let Some(buffers) = BorrowedBuffers::attach(self, input, &mut output) else {
            return Step::invalid();
        };
        let code = match buffers.stream.codec() {
            // SAFETY: The input slice and exclusively owned output have disjoint
            // storage, remain live and cover both checked lengths until detach.
            Some(Codec::Inflate(stream)) => unsafe {
                inflate::inflate(stream, InflateFlush::NoFlush)
            },
            Some(Codec::Deflate(stream)) if set_params => Strategy::try_from((params >> 1) & 3)
                .map_or(ReturnCode::StreamError, |strategy| {
                    deflate::params(stream, params >> 3, strategy)
                }),
            Some(Codec::Deflate(stream)) => DeflateFlush::try_from(flush)
                .map_or(ReturnCode::StreamError, |flush| {
                    deflate::deflate(stream, flush)
                }),
            None => ReturnCode::StreamError,
        };
        let Some(mut read) = input
            .len()
            .checked_sub(buffers.stream.state.avail_in as usize)
        else {
            return Step::invalid();
        };
        let Some(mut written) = output_len.checked_sub(buffers.stream.state.avail_out as usize)
        else {
            return Step::invalid();
        };
        drop(buffers);
        if self.inflate && code == ReturnCode::BufError {
            read = 0;
            written = 0;
        }
        output.truncate(written);
        let finished = code == ReturnCode::StreamEnd;
        let special = (self.inflate && code == ReturnCode::NeedDict)
            || (set_params && code == ReturnCode::BufError);
        let packed = read as i64
            | (written as i64) << 31
            | i64::from(finished) << 62
            | i64::from(special) << 63;
        let status = match code {
            ReturnCode::Ok
            | ReturnCode::StreamEnd
            | ReturnCode::BufError
            | ReturnCode::NeedDict => ReturnCode::Ok,
            code => code,
        };
        Step {
            packed,
            status: status as i32,
            output,
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        match self.codec() {
            Some(Codec::Inflate(stream)) => {
                inflate::end(stream);
            }
            Some(Codec::Deflate(stream)) => {
                let _ = deflate::end(stream);
            }
            None => {}
        }
    }
}

struct Step {
    packed: i64,
    status: i32,
    output: Vec<u8>,
}

impl Step {
    fn invalid() -> Self {
        Self {
            packed: 0,
            status: ReturnCode::StreamError as i32,
            output: Vec::new(),
        }
    }
}

/// An owned raw DEFLATE decoder for a single random-access ZIP entry.
pub(super) struct ZipInflater(Stream);

impl ZipInflater {
    pub(super) fn new() -> std::result::Result<Self, i32> {
        Stream::new(true, 0, 0, true).map(Self)
    }

    pub(super) fn inflate(&mut self, input: &[u8], output: Vec<u8>) -> (usize, bool, i32, Vec<u8>) {
        entry_result(self.0.step(input, output, 0, 0))
    }
}

fn entry_result(step: Step) -> (usize, bool, i32, Vec<u8>) {
    let status = if step.packed < 0 {
        ReturnCode::NeedDict as i32
    } else {
        step.status
    };
    (
        (step.packed & 0x7fff_ffff) as usize,
        step.packed & (1 << 62) != 0,
        status,
        step.output,
    )
}

impl Streams {
    pub(super) fn open(&self, inflate: i32, level: i32, strategy: i32, nowrap: i32) -> i64 {
        let mut table = self.0.borrow_mut();
        let Some(id) = table.next.checked_add(1) else {
            return i64::from(ReturnCode::MemError as i32);
        };
        let stream = match Stream::new(inflate != 0, level, strategy, nowrap != 0) {
            Ok(stream) => stream,
            Err(status) => return i64::from(status),
        };
        table.next = id;
        table.entries.insert(id, stream);
        id
    }

    fn with_stream<T>(
        &self,
        id: i64,
        inflate: bool,
        operation: impl FnOnce(&mut Stream) -> T,
    ) -> Result<T> {
        let mut table = self.0.borrow_mut();
        let stream = table
            .entries
            .get_mut(&id)
            .context("invalid Java ZIP stream")?;
        ensure!(stream.inflate == inflate, "incorrect Java ZIP stream mode");
        Ok(operation(stream))
    }

    pub(super) fn close(&self, id: i64, inflate: bool) -> Result<()> {
        self.with_stream(id, inflate, |_| ())?;
        self.0.borrow_mut().entries.remove(&id);
        Ok(())
    }

    pub(super) fn open_owned(
        &self,
        inflate: i32,
        level: i32,
        nowrap: i32,
        owner: WeakGcRef,
        epoch: u64,
    ) -> Result<i64> {
        {
            let mut table = self.0.borrow_mut();
            if table.owner_epoch != epoch {
                table.entries.retain(|_, stream| {
                    stream
                        .owner
                        .as_ref()
                        .is_none_or(|owner| !owner.is_cleared())
                });
                table.owner_epoch = epoch;
            }
        }
        let id = self.open(inflate, level, 0, nowrap);
        if id > 0 {
            self.with_stream(id, inflate != 0, |stream| stream.owner = Some(owner))?;
        }
        Ok(id)
    }

    pub(super) fn reset(&self, id: i64, inflate: bool) -> Result<i32> {
        self.with_stream(id, inflate, Stream::reset)
    }

    pub(super) fn adler(&self, id: i64, inflate: bool) -> Result<i32> {
        self.with_stream(id, inflate, |stream| {
            if stream.inflate && stream.nowrap {
                0
            } else {
                stream.state.adler as i32
            }
        })
    }

    pub(super) fn dictionary(&self, id: i64, inflate: bool, bytes: &[u8]) -> Result<i32> {
        self.with_stream(id, inflate, |stream| stream.dictionary(bytes))
    }

    pub(super) fn message(&self, id: i64, inflate: bool) -> Result<Option<Vec<u16>>> {
        self.with_stream(id, inflate, |stream| stream.message())
    }

    pub(super) fn codec_step(
        &self,
        id: i64,
        inflate: bool,
        input: &[u8],
        output: Vec<u8>,
        flush: i32,
        params: i32,
    ) -> Result<(i64, i32, Vec<u8>)> {
        let step = self.with_stream(id, inflate, |stream| {
            stream.step(input, output, flush, params)
        })?;
        Ok((step.packed, step.status, step.output))
    }

    pub(super) fn inflate_entry(
        &self,
        id: i64,
        input: &[u8],
        capacity: usize,
    ) -> Result<(i32, bool, i32, Vec<u8>)> {
        let Some(output) = native_memory::zeroed(capacity) else {
            return Ok((0, false, ReturnCode::MemError as i32, Vec::new()));
        };
        let step = self.with_stream(id, true, |stream| stream.step(input, output, 0, 0))?;
        let (read, finished, status, output) = entry_result(step);
        Ok((read as i32, finished, status, output))
    }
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
        streams.with_stream(request.id, request.mode & 1 != 0, |stream| {
            stream.step(input, output, request.flush, request.params)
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
    source.read(memory, |input| {
        streams.with_stream(id, mode & 1 != 0, |stream| stream.dictionary(input))
    })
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
            state(caller.data())
                .0
                .with_stream(id, inflate != 0, |stream| stream.state.adler as i32)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "reset",
        move |caller: Caller<'_, T>, id, inflate: i32| {
            state(caller.data())
                .0
                .with_stream(id, inflate != 0, Stream::reset)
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
        Ok((store
            .data()
            .zip_streams
            .with_stream(id, inflate != 0, |stream| stream.state.adler as i32)?,))
    })?;
    interface.func_wrap("reset", |store, (id, inflate): (i64, i32)| {
        Ok((store
            .data()
            .zip_streams
            .with_stream(id, inflate != 0, Stream::reset)?,))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_flush_detaches_buffers_and_allows_reuse() {
        let mut encoder = Stream::new(false, 6, 0, false).unwrap();
        let failed = encoder.step(b"input", vec![0; 32], i32::MAX, 0);
        assert_eq!(failed.status, ReturnCode::StreamError as i32);
        assert_eq!(failed.packed, 0);
        assert!(failed.output.is_empty());
        assert!(encoder.state.next_in.is_null() && encoder.state.next_out.is_null());
        assert_eq!((encoder.state.avail_in, encoder.state.avail_out), (0, 0));
        let done = encoder.step(b"input", vec![0; 32], DeflateFlush::Finish as i32, 0);
        assert_eq!(done.packed >> 62, 1);
    }

    #[test]
    fn corrupt_input_detaches_buffers_before_reset_on_another_thread() {
        let mut decoder = Stream::new(true, 0, 0, false).unwrap();
        let failed = decoder.step(&[0x78, 0], vec![0; 32], 0, 0);
        assert_eq!(failed.status, ReturnCode::DataError as i32);
        assert!(decoder.state.next_in.is_null() && decoder.state.next_out.is_null());
        assert_eq!((decoder.state.avail_in, decoder.state.avail_out), (0, 0));
        let diagnostic = decoder.message().unwrap();
        let mut decoder = std::thread::spawn(move || {
            assert_eq!(decoder.reset(), ReturnCode::Ok as i32);
            assert!(decoder.message().is_none());
            decoder
        })
        .join()
        .unwrap();
        assert_eq!(
            String::from_utf16(&diagnostic).unwrap(),
            "incorrect header check"
        );
        let mut encoder = Stream::new(false, 6, 0, false).unwrap();
        let data = encoder.step(b"after reset", vec![0; 64], DeflateFlush::Finish as i32, 0);
        let done = decoder.step(&data.output, vec![0; 32], 0, 0);
        assert_eq!(done.packed >> 62, 1);
        assert_eq!(done.output, b"after reset");
    }

    #[test]
    fn dictionary_checksum_and_resume() {
        let dictionary = b"common XML words";
        let input = b"common XML words inside the compressed body";
        let mut encoder = Stream::new(false, 6, 0, false).unwrap();
        assert_eq!(encoder.dictionary(dictionary), ReturnCode::Ok as i32);
        let adler = zlib_rs::adler32::adler32(1, dictionary);
        assert_eq!(encoder.state.adler as u32, adler);
        let compressed = encoder.step(input, vec![0; 128], DeflateFlush::Finish as i32, 0);
        assert_eq!(compressed.packed >> 62, 1);

        let mut decoder = Stream::new(true, 0, 0, false).unwrap();
        let step = decoder.step(&compressed.output, vec![0; 128], 0, 0);
        assert_eq!(step.status, ReturnCode::Ok as i32);
        assert_eq!(step.packed >> 63, -1);
        assert_eq!(decoder.state.adler as u32, adler);
        assert_eq!(decoder.dictionary(b"wrong"), ReturnCode::DataError as i32);
        assert_eq!(decoder.dictionary(dictionary), ReturnCode::Ok as i32);
        let consumed = (step.packed & 0x7fff_ffff) as usize;
        let step = decoder.step(&compressed.output[consumed..], vec![0; 128], 0, 0);
        assert_eq!(step.packed >> 62, 1);
        assert_eq!(step.output, input);
    }

    #[test]
    fn raw_stream_parameter_change_and_reset() {
        let input = b"some text to compress without a zlib header";
        let mut encoder = Stream::new(false, 6, 0, true).unwrap();
        let changed = encoder.step(&[], vec![0; 128], 0, (4 << 3) | (1 << 1) | 1);
        assert_eq!(changed.status, ReturnCode::Ok as i32);
        assert_eq!(changed.packed, 0);

        let mut decoder = Stream::new(true, 0, 0, true).unwrap();
        for _ in 0..2 {
            let compressed = encoder.step(input, vec![0; 128], DeflateFlush::Finish as i32, 0);
            assert_eq!(compressed.packed >> 62, 1);
            let step = decoder.step(&compressed.output, vec![0; 128], 0, 0);
            assert_eq!(step.packed >> 62, 1);
            assert_eq!(step.output, input);
            assert_eq!(encoder.reset(), ReturnCode::Ok as i32);
            assert_eq!(decoder.reset(), ReturnCode::Ok as i32);
        }
    }
}
