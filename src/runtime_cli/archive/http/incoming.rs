//! A response body whose connection stays open while Java reads its stream.

use crate::runtime_cli::MutexExt;
use std::{
    future::poll_fn,
    sync::{Arc, Mutex},
    task::{Context as TaskContext, Poll},
    time::Duration,
};

use hyper::body::Bytes;
use unjw::wasm::archive_runtime::{self as abi, Import};
use tokio::{
    sync::watch,
    time::{self, Instant},
};
use wasmtime::{AsContextMut, Caller, ExternRef, Linker, Result, Rooted, bail, error::Context};
use wasmtime_wasi::runtime::{self, AbortOnDropJoinHandle};
use wasmtime_wasi_http::{Error, WasiBody};

use crate::runtime_cli::http_io::{BodyFrames, GuestBytes};

use super::{
    super::{
        Runtime,
        stages::{self, IoEvents},
    },
    GuestArray,
    asynchronous::BodyRegistration,
    body_eof, bytes_array,
};

type Access<T> = fn(&mut T) -> &mut Runtime;

pub(super) struct IncomingTransport {
    body: BodyFrames,
    framing: body_eof::Framing,
    _connection: Option<AbortOnDropJoinHandle<std::result::Result<(), Error>>>,
    read_timeout: Option<Duration>,
}

impl IncomingTransport {
    pub(super) fn new(
        body: WasiBody,
        connection: Option<AbortOnDropJoinHandle<std::result::Result<(), Error>>>,
    ) -> Self {
        Self {
            body: BodyFrames::new(body),
            framing: body_eof::Framing::default(),
            _connection: connection,
            read_timeout: None,
        }
    }

    pub(super) fn with_read_timeout(mut self, timeout: Option<Duration>) -> Self {
        self.read_timeout = timeout;
        self
    }

    pub(super) fn with_framing(mut self, framing: body_eof::Framing) -> Self {
        self.framing = framing;
        self
    }

    fn failure(&self, error: Error) -> BodyReadError {
        self.framing
            .failure(&error)
            .map_or(BodyReadError::Transport(error), BodyReadError::Java)
    }

    fn terminal(&self) -> Result<(), BodyReadError> {
        if self.body.at_end()
            && let Some(failure) = self.framing.terminal()
        {
            return Err(BodyReadError::Java(failure));
        }
        Ok(())
    }

    fn poll_fill(&mut self, cx: &mut TaskContext<'_>) -> Poll<Result<(), BodyReadError>> {
        match self.body.poll_fill(cx) {
            Poll::Ready(Ok(())) => Poll::Ready(self.terminal()),
            Poll::Ready(Err(error)) => Poll::Ready(Err(self.failure(error))),
            Poll::Pending => Poll::Pending,
        }
    }

    fn take(&mut self, limit: usize) -> Bytes {
        let bytes = self.body.take(limit);
        self.framing.record(bytes.len());
        bytes
    }

    pub(super) fn framing(&self) -> body_eof::Framing {
        self.framing.clone()
    }

    pub(super) fn at_end(&self) -> bool {
        self.body.at_end() && self.framing.terminal().is_none()
    }

    pub(super) async fn next_data(&mut self) -> Result<Option<Bytes>, BodyReadError> {
        let bytes = self
            .body
            .read(usize::MAX)
            .await
            .map_err(|error| self.failure(error))?;
        if bytes.is_empty() {
            self.terminal()?;
        }
        self.framing.record(bytes.len());
        Ok((!bytes.is_empty()).then_some(bytes))
    }
}

pub(super) struct IncomingBody {
    state: Mutex<State>,
    cancelled: watch::Sender<bool>,
    read_timeout: Option<Duration>,
}

enum State {
    Open {
        transport: IncomingTransport,
        _registration: BodyRegistration,
    },
    End,
    Failed(body_eof::Failure),
    Closed,
}

pub(super) enum BodyReadError {
    Transport(Error),
    Java(body_eof::Failure),
}

enum ReadError {
    Io,
    Timeout,
    Capacity,
    Guest(wasmtime::Error),
}

impl IncomingBody {
    fn new(state: State, read_timeout: Option<Duration>) -> Self {
        Self {
            state: Mutex::new(state),
            cancelled: watch::channel(false).0,
            read_timeout,
        }
    }

    pub(super) fn empty() -> Self {
        Self::new(State::End, None)
    }

    pub(super) fn open(transport: IncomingTransport, registration: BodyRegistration) -> Self {
        let read_timeout = transport.read_timeout;
        Self::new(
            State::Open {
                transport,
                _registration: registration,
            },
            read_timeout,
        )
    }

    pub(super) fn close(&self) {
        self.cancelled.send_replace(true);
        *self.state.lock_unpoisoned() = State::Closed;
    }

    // Legacy SSE streams have no Flow subscriber to wake the guest. Yield
    // periodically on an unbounded read, without consuming the frame or EOF.
    fn wait_slice(&self) -> bool {
        if self.read_timeout.is_some() {
            // Preserve the configured transport deadline in read_chunks.
            return true;
        }
        let mut state = self.state.lock_unpoisoned();
        runtime::in_tokio(async {
            time::timeout(
                Duration::from_millis(25),
                state.fill(true, &mut self.cancelled.subscribe()),
            )
            .await
            .is_ok()
        })
    }

    fn available(&self) -> usize {
        let Ok(mut state) = self.state.try_lock() else {
            return 0;
        };
        runtime::in_tokio(state.fill(false, &mut self.cancelled.subscribe()));
        match &*state {
            State::Open { transport, .. } => transport.body.available(),
            _ => 0,
        }
    }

    fn chunk(
        &self,
        events: &IoEvents,
        limit: usize,
        deadline: Option<Instant>,
    ) -> Option<std::result::Result<Bytes, ReadError>> {
        let mut state = self.state.lock_unpoisoned();
        let mut cancelled = self.cancelled.subscribe();
        events.wait(async {
            let read = state.fill(true, &mut cancelled);
            if let Some(deadline) = deadline {
                time::timeout_at(deadline, read)
                    .await
                    .map_err(|_| ReadError::Timeout)?;
            } else {
                read.await;
            }
            match &mut *state {
                State::Open { transport, .. } => {
                    let chunk = transport.take(limit);
                    let end = transport.at_end();
                    if end {
                        *state = State::End;
                    }
                    Ok(chunk)
                }
                State::End => Ok(Bytes::new()),
                State::Failed(_) | State::Closed => Err(ReadError::Io),
            }
        })
    }
}

impl State {
    // Blocking callers wait for bytes, EOF, or cancellation. available() only
    // polls frames that are ready, making the currently readable bytes visible.
    async fn fill(&mut self, block: bool, cancelled: &mut watch::Receiver<bool>) {
        let Self::Open { transport, .. } = self else {
            return;
        };
        let result = if *cancelled.borrow() {
            Err(BodyReadError::Transport(Error::ConnectionTerminated))
        } else if block {
            tokio::select! {
                biased;
                _ = cancelled.wait_for(|closed| *closed) => Err(BodyReadError::Transport(Error::ConnectionTerminated)),
                result = poll_fn(|cx| transport.poll_fill(cx)) => result,
            }
        } else {
            let poll = poll_fn(|cx| Poll::Ready(transport.poll_fill(cx))).await;
            let Poll::Ready(result) = poll else { return };
            result
        };
        if let Err(error) = result {
            *self = match error {
                BodyReadError::Java(failure) => Self::Failed(failure),
                BodyReadError::Transport(_) => Self::Closed,
            };
        } else if transport.at_end() {
            *self = Self::End;
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>, runtime: Access<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ReadHttpBody.name(),
        move |caller: Caller<'_, T>, stream, destination, offset, len, fill| {
            read(caller, stream, destination, offset, len, fill, runtime)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ReadHttpBodyArray.name(),
        move |caller: Caller<'_, T>, stream, template, len| {
            read_array(caller, stream, template, len, runtime)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SkipHttpBody.name(),
        move |mut caller: Caller<'_, T>,
              stream: Option<Rooted<ExternRef>>,
              len: i64|
              -> Result<i64> {
            let body = body(&caller, stream)?;
            let len = usize::try_from(len.max(0)).unwrap_or(usize::MAX);
            match read_chunks(&mut caller, runtime, &body, len, true, |_, _, _| Ok(())) {
                Ok(skipped) => Ok(skipped as i64),
                Err(error) => Ok(i64::from(status(error)?)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpBodyFailure.name(),
        |mut caller: Caller<'_, T>, stream: Option<Rooted<ExternRef>>| {
            let failure = if let Some(handle) = &stream
                && let Some(publisher) = super::super::host_ref_opt::<
                    Arc<super::response::Publisher>,
                    _,
                >(&caller, handle)?
            {
                publisher.cancellation_failure()
            } else {
                let body = body(&caller, stream)?;
                match *body.state.lock_unpoisoned() {
                    State::Failed(failure) => Some(failure),
                    _ => None,
                }
            };
            if let Some(failure) = failure
                && let Some(factory) = body_eof::Failure::factory(&mut caller)?
            {
                return failure.java(&factory, &mut caller);
            }
            Ok(None)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpBodyControl.name(),
        |caller: Caller<'_, T>, stream: Option<Rooted<ExternRef>>, op: i32| -> Result<i32> {
            let body = body(&caller, stream)?;
            match op {
                abi::HTTP_BODY_AVAILABLE => Ok(body.available().min(i32::MAX as usize) as i32),
                abi::HTTP_BODY_WAIT_SLICE => Ok(i32::from(body.wait_slice())),
                abi::HTTP_BODY_CLOSE => {
                    body.close();
                    Ok(0)
                }
                _ => bail!("invalid HTTP body operation"),
            }
        },
    )?;
    Ok(())
}

fn read<T: 'static>(
    mut caller: Caller<'_, T>,
    stream: Option<Rooted<ExternRef>>,
    destination: Option<GuestArray>,
    offset: i32,
    len: i32,
    fill: i32,
    runtime: Access<T>,
) -> Result<i32> {
    let body = body(&caller, stream)?;
    if let Some(destination) = destination {
        let destination = GuestBytes::new(&caller, &destination, offset, len)?;
        match read_chunks(
            &mut caller,
            runtime,
            &body,
            destination.len(),
            fill != 0,
            |caller, index, bytes| {
                destination
                    .copy_from(caller, index, &bytes)
                    .map_err(ReadError::Guest)
            },
        ) {
            Ok(0) if len != 0 && fill == 0 => Ok(-1),
            Ok(count) => Ok(count as i32),
            Err(error) => status(error),
        }
    } else {
        let mut result = -1;
        match read_chunks(&mut caller, runtime, &body, 1, false, |_, _, bytes| {
            result = i32::from(bytes[0]);
            Ok(())
        }) {
            Ok(_) => Ok(result),
            Err(error) => status(error),
        }
    }
}

fn read_array<T: 'static>(
    mut caller: Caller<'_, T>,
    stream: Option<Rooted<ExternRef>>,
    template: GuestArray,
    len: i32,
    runtime: Access<T>,
) -> Result<(i32, Option<GuestArray>)> {
    let body = body(&caller, stream)?;
    let mut result = Vec::new();
    let limit = usize::try_from(len).unwrap_or(i32::MAX as usize + 1);
    match read_chunks(&mut caller, runtime, &body, limit, true, |_, _, bytes| {
        if result.len() + bytes.len() > i32::MAX as usize
            || result.try_reserve(bytes.len()).is_err()
        {
            return Err(ReadError::Capacity);
        }
        result.extend_from_slice(&bytes);
        Ok(())
    }) {
        Ok(_) => Ok((0, Some(bytes_array(&mut caller, &template, &result)?))),
        Err(error) => Ok((status(error)?, None)),
    }
}

fn read_chunks<T: 'static>(
    caller: &mut Caller<'_, T>,
    runtime: Access<T>,
    body: &IncomingBody,
    limit: usize,
    fill: bool,
    mut consume: impl FnMut(&mut Caller<'_, T>, usize, Bytes) -> std::result::Result<(), ReadError>,
) -> std::result::Result<usize, ReadError> {
    let mut count = 0;
    let mut deadline = body.read_timeout.map(|delay| Instant::now() + delay);
    while count < limit {
        let events = IoEvents::new(runtime(caller.data_mut()));
        let Some(chunk) = body.chunk(&events, limit - count, deadline) else {
            // The stream lock is released before a Java callback can read or close it.
            stages::poll_ready(caller, runtime).map_err(ReadError::Guest)?;
            continue;
        };
        // The last body frame and a preceding promise may become ready together.
        // Invoke callbacks only after chunk() has released the stream lock.
        if runtime(caller.data_mut()).stages.pushes.pending() {
            super::asynchronous::push::pump(&mut caller.as_context_mut(), runtime)
                .map_err(ReadError::Guest)?;
        }
        let chunk = chunk?;
        if chunk.is_empty() {
            break;
        }
        let length = chunk.len();
        consume(caller, count, chunk)?;
        count += length;
        if !fill {
            break;
        }
        deadline = body.read_timeout.map(|delay| Instant::now() + delay);
    }
    Ok(count)
}

fn body<T>(caller: &Caller<'_, T>, stream: Option<Rooted<ExternRef>>) -> Result<Arc<IncomingBody>> {
    let stream = stream.context("missing HTTP body reference")?;
    crate::runtime_cli::archive::host_ref_opt::<Arc<IncomingBody>, _>(caller, &stream)?
        .cloned()
        .context("invalid HTTP body reference")
}

fn status(error: ReadError) -> Result<i32> {
    match error {
        ReadError::Io => Ok(abi::HTTP_BODY_IO_ERROR),
        ReadError::Timeout => Ok(abi::HTTP_BODY_TIMEOUT),
        ReadError::Capacity => Ok(abi::HTTP_BODY_CAPACITY),
        ReadError::Guest(error) => Err(error),
    }
}
