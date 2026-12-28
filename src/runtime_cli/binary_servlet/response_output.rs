//! Blocking response output and buffer state shared by the writer and stream.

use std::{
    collections::VecDeque,
    future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
};

use http_body_util::BodyExt;
use hyper::{
    StatusCode,
    body::{Body, Bytes, Frame},
    header::{self, HeaderMap, HeaderValue},
};
use unjw::wasm::archive_runtime::{self as abi, Import};
use tokio::sync::{mpsc, oneshot};
use wasmtime::{
    AsContextMut, Caller, EqRef, Linker, OwnedRooted, RootScope, Rooted, StructRef, Val,
};
use wasmtime_wasi_http::{Error, WasiBody};

use crate::runtime_cli::{
    archive::{
        object::Payload,
        stages::{self, IoEvents},
    },
    http_io::GuestBytes,
    servlet_host::empty_response,
};

use super::{Exchange, GuestArray, Host, ResponseSender, active};

pub(super) const DEFAULT_BUFFER_SIZE: usize = 8192;
pub(super) const COPY_SIZE: usize = 8192;
const QUEUE_CAPACITY: usize = 2;

pub(super) enum Delivery {
    Pending(ResponseSender),
    Streaming(StreamSender),
    Closed,
    Disconnected,
}

impl Delivery {
    pub(super) fn raw_socket() -> (Self, mpsc::Receiver<Bytes>) {
        let (frames, receiver) = mpsc::channel(QUEUE_CAPACITY);
        let delivery = Self::Streaming(StreamSender {
            frames,
            finished: Arc::new(AtomicBool::new(false)),
            pending: VecDeque::new(),
            trailers: None,
        });
        (delivery, receiver)
    }

    pub(super) async fn wait_output(&mut self, nonblocking: bool, notify: bool) -> OutputEvent {
        match self {
            Self::Pending(reply) if notify && !reply.is_closed() => OutputEvent::Writable,
            Self::Pending(reply) => {
                reply.closed().await;
                OutputEvent::Disconnected
            }
            Self::Streaming(stream) if !stream.pending.is_empty() => {
                if stream.drain().await {
                    OutputEvent::Drained
                } else {
                    OutputEvent::Disconnected
                }
            }
            Self::Streaming(stream) if notify => {
                if stream.frames.reserve().await.is_ok() {
                    OutputEvent::Writable
                } else {
                    OutputEvent::Disconnected
                }
            }
            Self::Streaming(stream) => {
                stream.frames.closed().await;
                OutputEvent::Disconnected
            }
            Self::Closed if nonblocking => future::pending().await,
            Self::Closed | Self::Disconnected => OutputEvent::Disconnected,
        }
    }

    pub(super) fn abort(&mut self) {
        // Committed bodies already observe termination when their sender is dropped.
        if let Self::Pending(reply) = std::mem::replace(self, Self::Disconnected) {
            let _ = reply.send(Err(std::io::ErrorKind::ConnectionAborted.into()));
        }
    }

    fn writable(&self) -> bool {
        match self {
            Self::Pending(reply) => !reply.is_closed(),
            Self::Streaming(stream) => {
                stream.pending.is_empty()
                    && !stream.frames.is_closed()
                    && stream.frames.capacity() > 0
            }
            Self::Closed | Self::Disconnected => false,
        }
    }

    fn draining(&self) -> bool {
        matches!(self, Self::Streaming(stream) if !stream.pending.is_empty())
    }
}

pub(super) enum OutputEvent {
    Writable,
    Drained,
    Disconnected,
}

pub(super) struct StreamSender {
    frames: mpsc::Sender<Bytes>,
    finished: Arc<AtomicBool>,
    pending: VecDeque<Bytes>,
    trailers: Option<oneshot::Sender<HeaderMap>>,
}

impl StreamSender {
    fn take_frame(pending: &mut VecDeque<Bytes>) -> Bytes {
        let data = pending.front_mut().expect("queued Servlet response");
        let frame = data.split_to(data.len().min(COPY_SIZE));
        if data.is_empty() {
            pending.pop_front();
        }
        frame
    }

    fn flush_available(&mut self) -> bool {
        while !self.pending.is_empty() {
            match self.frames.try_reserve() {
                Ok(permit) => {
                    permit.send(Self::take_frame(&mut self.pending));
                }
                Err(mpsc::error::TrySendError::Full(_)) => return true,
                Err(mpsc::error::TrySendError::Closed(_)) => return false,
            }
        }
        !self.frames.is_closed()
    }

    async fn drain(&mut self) -> bool {
        while !self.pending.is_empty() {
            let Ok(permit) = self.frames.reserve().await else {
                return false;
            };
            permit.send(Self::take_frame(&mut self.pending));
        }
        true
    }
}

pub(super) struct WriteRegistration {
    pub(super) listener: OwnedRooted<EqRef>,
    armed: bool,
    ready: bool,
    failed: bool,
    position: Option<BufferPosition>,
}

impl WriteRegistration {
    pub(super) fn new(listener: OwnedRooted<EqRef>) -> Self {
        Self {
            listener,
            armed: true,
            ready: false,
            failed: false,
            position: None,
        }
    }
}

pub(super) struct BufferPosition {
    buffer: OwnedRooted<StructRef>,
    limit: i32,
}

impl BufferPosition {
    pub(super) fn set(self, mut store: impl AsContextMut<Data = Host>) -> wasmtime::Result<()> {
        let mut scope = RootScope::new(&mut store);
        let buffer = self.buffer.to_rooted(&mut scope);
        set_position(buffer, self.limit, &mut scope)
    }
}

struct StreamBody {
    frames: mpsc::Receiver<Bytes>,
    finished: Arc<AtomicBool>,
    end: StreamEnd,
    trailers: Option<oneshot::Receiver<HeaderMap>>,
}

enum StreamEnd {
    Open,
    Aborting,
    Ended,
}

pub(super) fn incomplete_body(data: Bytes) -> WasiBody {
    let (send, frames) = mpsc::channel(1);
    if !data.is_empty() {
        send.try_send(data)
            .expect("new Servlet response body channel");
    }
    drop(send);
    StreamBody {
        frames,
        finished: Arc::new(AtomicBool::new(false)),
        end: StreamEnd::Open,
        trailers: None,
    }
    .boxed_unsync()
}

impl Body for StreamBody {
    type Data = Bytes;
    type Error = Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
        match self.frames.poll_recv(context) {
            Poll::Ready(Some(bytes)) => Poll::Ready(Some(Ok(Frame::data(bytes)))),
            Poll::Ready(None) => match self.end {
                StreamEnd::Open if !self.finished.load(Ordering::Acquire) => {
                    // Give the connection a poll to write frames it already took.
                    self.end = StreamEnd::Aborting;
                    context.waker().wake_by_ref();
                    Poll::Pending
                }
                StreamEnd::Aborting => {
                    self.end = StreamEnd::Ended;
                    Poll::Ready(Some(Err(Error::ConnectionTerminated)))
                }
                _ => Poll::Ready(self.trailers.take().and_then(|mut trailers| {
                    trailers
                        .try_recv()
                        .ok()
                        .map(|trailers| Ok(Frame::trailers(trailers)))
                })),
            },
            Poll::Pending => Poll::Pending,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Mode {
    Unselected,
    Writer,
    Stream,
}

impl Exchange {
    pub(super) fn output_ready(&mut self) -> bool {
        let ready = self.output_writable();
        let Some(state) = self.write_listener.as_mut() else {
            return true;
        };
        let ready = ready && !state.failed;
        state.ready = ready;
        state.armed |= !ready;
        ready
    }

    fn output_writable(&self) -> bool {
        !self.closed && self.delivery.writable()
    }

    pub(super) fn notify_write(&self) -> bool {
        !self.closed
            && self
                .write_listener
                .as_ref()
                .is_some_and(|state| state.armed && !state.failed)
    }

    pub(super) fn take_write_callback(&mut self) -> Option<OwnedRooted<EqRef>> {
        if !self.notify_write() || !self.output_writable() {
            return None;
        }
        let state = self
            .write_listener
            .as_mut()
            .expect("registered WriteListener");
        state.armed = false;
        state.ready = true;
        Some(state.listener.clone())
    }

    pub(super) fn fail_write(&mut self) -> Option<OwnedRooted<EqRef>> {
        let state = self.write_listener.as_mut()?;
        if state.failed {
            return None;
        }
        state.failed = true;
        state.ready = false;
        Some(state.listener.clone())
    }

    pub(super) fn write_status(&self) -> i32 {
        if matches!(self.delivery, Delivery::Disconnected) {
            0
        } else if self
            .write_listener
            .as_ref()
            .is_some_and(|state| !self.closed && (!state.ready || !self.delivery.writable()))
        {
            abi::SERVLET_OUTPUT_NOT_READY
        } else if self.closed {
            0
        } else {
            1
        }
    }

    pub(super) fn output_draining(&self) -> bool {
        self.delivery.draining()
    }

    pub(super) fn take_buffer_position(&mut self) -> Option<BufferPosition> {
        if self.output_draining() || matches!(self.delivery, Delivery::Disconnected) {
            return None;
        }
        self.write_listener.as_mut()?.position.take()
    }

    pub(super) fn finish_closed_output(&mut self) -> bool {
        if self.closed
            && !self.including()
            && !self.output_draining()
            && !self.response_trailers.collecting
        {
            self.finish_response(true)
        } else {
            !matches!(self.delivery, Delivery::Disconnected)
        }
    }

    fn flush_nonblocking(&mut self) -> bool {
        if let Delivery::Streaming(stream) = &mut self.delivery {
            if !self.body.is_empty() {
                let bytes = Bytes::from(std::mem::take(&mut self.body));
                self.body_sent += bytes.len();
                stream.pending.push_back(bytes);
            }
            if !stream.flush_available() {
                self.delivery = Delivery::Disconnected;
                return false;
            }
        }
        self.finish_closed_output()
    }

    fn output(&mut self, action: i32, value: i64) -> i32 {
        match action {
            abi::SERVLET_OUTPUT_WRITER => return self.select_writer(),
            abi::SERVLET_OUTPUT_STREAM => {
                if self.output == Mode::Writer {
                    return 0;
                }
                self.output = Mode::Stream;
            }
            abi::SERVLET_OUTPUT_LENGTH => {
                if !self.is_committed() && !self.including() {
                    if value < 0 {
                        self.headers.remove(header::CONTENT_LENGTH);
                    } else {
                        self.headers
                            .insert(header::CONTENT_LENGTH, HeaderValue::from(value));
                    }
                }
            }
            abi::SERVLET_OUTPUT_RESET_BUFFER | abi::SERVLET_OUTPUT_RESET => {
                if self.including() {
                    return 2;
                }
                if self.is_committed() {
                    return 0;
                }
                self.body.clear();
                if action == abi::SERVLET_OUTPUT_RESET {
                    self.status = StatusCode::OK;
                    self.headers.clear();
                    self.encoding.reset();
                    self.locale = Default::default();
                    self.output = Mode::Unselected;
                    self.response_trailers = Default::default();
                } else {
                    self.encoding.discard_buffer();
                }
            }
            abi::SERVLET_OUTPUT_GET_BUFFER_SIZE => return self.buffer_size as i32,
            abi::SERVLET_OUTPUT_SET_BUFFER_SIZE => {
                if self.including() {
                    return 2;
                }
                if self.is_committed()
                    || !self.body.is_empty()
                    || self.encoding.has_buffered_character()
                {
                    return 0;
                }
                if let Ok(size) = u32::try_from(value) {
                    self.buffer_size = self.buffer_size.max(size as usize);
                }
            }
            _ => return 0,
        }
        1
    }

    pub(super) fn content_length(&self) -> Option<usize> {
        if self.chunked_trailers() {
            return None;
        }
        self.headers
            .get(header::CONTENT_LENGTH)?
            .to_str()
            .ok()?
            .parse()
            .ok()
    }

    fn commit_if_full(&mut self) -> bool {
        if self.body.len() > self.buffer_size {
            return self.commit_buffer();
        }
        true
    }

    pub(super) fn commit_buffer(&mut self) -> bool {
        if self.defers_upgrade_response() {
            return true;
        }
        if !self.is_committed() {
            self.committed = true;
            if self.method == hyper::Method::HEAD {
                // A flush freezes headers before the final size is known.
                // Only a fully buffered HEAD can infer Content-Length.
                self.body.clear();
                if let Delivery::Pending(reply) =
                    std::mem::replace(&mut self.delivery, Delivery::Closed)
                {
                    let body = empty_response(self.status).into_body();
                    if reply.send(Ok(self.response_with_body(body, false))).is_err() {
                        self.delivery = Delivery::Disconnected;
                        return false;
                    }
                }
            } else if !self.sends_body()
                || (self.content_length() == Some(0) && !self.has_response_trailers())
            {
                self.closed = true;
                return self.finish_response(true);
            } else if let Delivery::Pending(reply) =
                std::mem::replace(&mut self.delivery, Delivery::Closed)
            {
                let (send, receive) = mpsc::channel(QUEUE_CAPACITY);
                let (send_trailers, receive_trailers) = oneshot::channel();
                let finished = Arc::new(AtomicBool::new(false));
                let stream = StreamBody {
                    frames: receive,
                    finished: Arc::clone(&finished),
                    end: StreamEnd::Open,
                    trailers: Some(receive_trailers),
                };
                let response = self.response_with_body(stream.boxed_unsync(), false);
                self.delivery = if reply.send(Ok(response)).is_ok() {
                    Delivery::Streaming(StreamSender {
                        frames: send,
                        finished,
                        pending: VecDeque::new(),
                        trailers: Some(send_trailers),
                    })
                } else {
                    Delivery::Disconnected
                };
            }
        }
        !matches!(self.delivery, Delivery::Disconnected)
    }

    pub(super) fn write_chars(&mut self, text: &[u16]) -> bool {
        // The first encoded Vec becomes the body. For subsequent ASCII
        // writes the byte length is known before applying Content-Length,
        // so narrow only the accepted prefix into the existing allocation.
        if !self.body.is_empty() && !text.is_empty() && self.encoding.ascii_identity(text) {
            return self.write_body(text.len(), |exchange, count| {
                let start = exchange.body.len();
                exchange.body.resize(start + count, 0);
                let n = encoding_rs::mem::copy_basic_latin_to_ascii(
                    &text[..count],
                    &mut exchange.body[start..],
                );
                debug_assert_eq!(n, count);
            });
        }
        let bytes = self.encoding.encode(text);
        bytes.is_empty() || self.write_owned_bytes(bytes)
    }

    pub(super) fn write_bytes(&mut self, bytes: &[u8]) -> bool {
        self.write_body(bytes.len(), |exchange, count| {
            exchange.body.extend_from_slice(&bytes[..count])
        })
    }

    pub(super) fn write_owned_bytes(&mut self, mut bytes: Vec<u8>) -> bool {
        self.write_body(bytes.len(), |exchange, count| {
            let body = &mut exchange.body;
            if body.is_empty() {
                bytes.truncate(count);
                *body = bytes;
            } else {
                body.extend_from_slice(&bytes[..count]);
            }
        })
    }

    // A ready blocking response can hand a shared archive slice to HTTP.
    // On backpressure keep the bytes in the normal buffer so callbacks
    // serviced by flush_pending observe the correct output order.
    pub(super) fn write_static_bytes(&mut self, bytes: Bytes) -> bool {
        self.write_body(bytes.len(), |exchange, count| {
            if count == 0 {
                return;
            }
            if exchange.body.is_empty()
                && exchange.write_listener.is_none()
                && !exchange.response_trailers.collecting
                && let Delivery::Streaming(stream) = &exchange.delivery
                && stream.pending.is_empty()
                && let Ok(permit) = stream.frames.try_reserve()
            {
                permit.send(bytes.slice(..count));
                exchange.body_sent += count;
            } else {
                exchange.body.extend_from_slice(&bytes[..count]);
            }
        })
    }

    fn write_body(&mut self, size: usize, append: impl FnOnce(&mut Self, usize)) -> bool {
        if self.pending_error.is_some() {
            return true;
        }
        if self.closed || matches!(self.delivery, Delivery::Disconnected) {
            return false;
        }
        if !self.sends_body() && (self.committed || self.method != hyper::Method::HEAD) {
            return true;
        }
        let length = self.content_length();
        let written = self.body_sent + self.body.len();
        let count = length.map_or(size, |limit| size.min(limit.saturating_sub(written)));
        append(self, count);
        if length == Some(written + count) && !self.has_response_trailers() {
            if self.write_listener.is_some() && !self.commit_if_full() {
                return false;
            }
            self.committed = true;
            self.closed = true;
            return true;
        }
        self.commit_if_full()
    }

    pub(super) fn finish_response(&mut self, succeeded: bool) -> bool {
        self.finish_response_with(Completion::Normal(succeeded), false)
    }

    pub(super) fn finish_http2_application_error(&mut self) {
        self.finish_response_with(Completion::Http2ApplicationError, false);
    }

    // Only the final owner can transfer headers. A writer close or a
    // streaming commit can still be followed by getHeader calls.
    pub(super) fn finish_terminal_response(&mut self) {
        self.finish_response_with(Completion::Normal(true), true);
    }

    fn finish_response_with(&mut self, completion: Completion, terminal: bool) -> bool {
        match std::mem::replace(&mut self.delivery, Delivery::Closed) {
            Delivery::Pending(reply) => {
                self.finish_error();
                let response = if !matches!(completion, Completion::Normal(false)) || self.committed
                {
                    self.buffered_response(terminal)
                } else {
                    let mut response = empty_response(StatusCode::INTERNAL_SERVER_ERROR);
                    self.headers.copy_session_cookies(response.headers_mut());
                    response
                };
                #[cfg(target_os = "linux")]
                let sent = super::timing::send_buffered(self.reply_sample, reply, response);
                #[cfg(not(target_os = "linux"))]
                let sent = reply.send(Ok(response)).is_ok();
                if !sent {
                    self.delivery = Delivery::Disconnected;
                    return false;
                }
                true
            }
            Delivery::Streaming(stream) => {
                let length = self.content_length();
                let finished = self.body.is_empty()
                    && stream.pending.is_empty()
                    && match completion {
                        Completion::Normal(succeeded) => {
                            succeeded && length.is_none_or(|len| len == self.body_sent)
                        }
                        // Preserve the already transmitted header. The peer
                        // can detect a short content length at END_STREAM.
                        Completion::Http2ApplicationError => true,
                    };
                let trailers = std::mem::take(&mut self.response_trailers.fields);
                if finished
                    && matches!(completion, Completion::Normal(true))
                    && !trailers.is_empty()
                    && let Some(sender) = stream.trailers
                {
                    let _ = sender.send(trailers);
                }
                stream.finished.store(finished, Ordering::Release);
                (finished && length.is_some()) || !stream.frames.is_closed()
            }
            Delivery::Closed => true,
            Delivery::Disconnected => {
                self.delivery = Delivery::Disconnected;
                false
            }
        }
    }
}

enum Completion {
    Normal(bool),
    Http2ApplicationError,
}

pub(super) async fn writer_ready(caller: &mut Caller<'_, Host>, token: i64) -> bool {
    let Some(exchange) = active(caller, token) else { return false };
    if let Delivery::Streaming(stream) = &exchange.delivery
        && stream.frames.capacity() == 0
    {
        let sender = stream.frames.clone();
        return sender.reserve_owned().await.is_ok();
    }
    true
}

pub(super) fn flush_pending(caller: &mut Caller<'_, Host>, token: i64) -> wasmtime::Result<bool> {
    let Some(exchange) = active(caller, token) else {
        return Ok(false);
    };
    if exchange.response_trailers.collecting {
        return Ok(true);
    }
    if exchange.closed && !exchange.including() {
        super::response_trailers::collect(&mut *caller, token)?;
    }
    loop {
        let Some(exchange) = active(caller, token) else {
            return Ok(false);
        };
        if exchange.defers_upgrade_response() {
            return Ok(true);
        }
        if exchange.write_listener.is_some() {
            return Ok(exchange.flush_nonblocking());
        }
        let Delivery::Streaming(stream) = &exchange.delivery else {
            if exchange.closed && !exchange.including() {
                return Ok(exchange.finish_response(true));
            }
            return Ok(!matches!(exchange.delivery, Delivery::Disconnected));
        };
        if exchange.body.is_empty() {
            return Ok(if exchange.closed {
                exchange.finish_response(true)
            } else {
                !stream.frames.is_closed()
            });
        }
        let permit = match stream.frames.clone().try_reserve_owned() {
            Ok(permit) => permit,
            Err(mpsc::error::TrySendError::Closed(_)) => {
                exchange.delivery = Delivery::Disconnected;
                return Ok(false);
            }
            Err(mpsc::error::TrySendError::Full(sender)) => {
                let events = IoEvents::new(&caller.data().archive);
                match events.wait(sender.reserve_owned()) {
                    Some(Ok(permit)) => permit,
                    Some(Err(_)) => {
                        active(caller, token).expect("active response").delivery =
                            Delivery::Disconnected;
                        return Ok(false);
                    }
                    None => {
                        // Keep the bytes in the exchange while callbacks can write to it.
                        stages::poll_ready(caller, |host| &mut host.archive)?;
                        continue;
                    }
                }
            }
        };
        let exchange = active(caller, token).expect("active response");
        let bytes = Bytes::from(std::mem::take(&mut exchange.body));
        exchange.body_sent += bytes.len();
        permit.send(bytes);
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ServletResponseOutput.name(),
        |mut caller: Caller<'_, Host>, token: i64, action: i32, value: i64| {
            active(&mut caller, token).map_or(0, |exchange| exchange.output(action, value))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRestEventOpen.name(),
        |mut caller: Caller<'_, Host>, token: i64| -> wasmtime::Result<Option<Rooted<wasmtime::ExternRef>>> {
            let Some(exchange) = active(&mut caller, token) else { return Ok(None) };
            if exchange.is_committed() || exchange.closed || !exchange.body.is_empty()
                || !exchange.sends_body() || !matches!(exchange.delivery, Delivery::Pending(_))
                || exchange.has_response_trailers() {
                return Ok(None);
            }
            let Delivery::Pending(reply) = std::mem::replace(&mut exchange.delivery, Delivery::Closed) else {
                unreachable!()
            };
            let (sink, body) = wasmtime_wasi::runtime::in_tokio(async {
                crate::runtime_cli::servlet_host::standalone::events::servlet()
            });
            exchange.headers.remove(header::CONTENT_LENGTH);
            exchange.headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
            exchange.headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            exchange.committed = true;
            exchange.closed = true;
            if reply.send(Ok(exchange.response_with_body(body, false))).is_err() {
                exchange.delivery = Delivery::Disconnected;
                return Ok(None);
            }
            wasmtime::ExternRef::new(&mut caller, std::sync::Mutex::new(sink)).map(Some)
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::ServletWriteBytes.name(), write_bytes)?;
    linker.func_wrap(abi::MODULE, Import::ServletWriteBuffer.name(), write_buffer)?;
    Ok(())
}

fn write_bytes(
    mut caller: Caller<'_, Host>,
    token: i64,
    array: Option<GuestArray>,
    offset: i32,
    length: i32,
) -> wasmtime::Result<i32> {
    write_range(&mut caller, token, array.as_ref(), offset, length)
}

fn write_buffer(
    mut caller: Caller<'_, Host>,
    token: i64,
    array: GuestArray,
    offset: i32,
    length: i32,
    buffer: Rooted<StructRef>,
    limit: i32,
) -> wasmtime::Result<i32> {
    if length == 0
        && active(&mut caller, token).is_some_and(|exchange| exchange.write_listener.is_none())
    {
        return Ok(1);
    }
    let status = write_range(&mut caller, token, Some(&array), offset, length)?;
    if status == 1 {
        if active(&mut caller, token).is_some_and(|exchange| exchange.output_draining()) {
            let buffer = buffer.to_owned_rooted(&mut caller)?;
            active(&mut caller, token)
                .and_then(|exchange| exchange.write_listener.as_mut())
                .expect("non-blocking output")
                .position = Some(BufferPosition { buffer, limit });
        } else {
            set_position(buffer, limit, &mut caller)?;
        }
    }
    Ok(status)
}

fn set_position(
    buffer: Rooted<StructRef>,
    limit: i32,
    store: impl AsContextMut<Data = Host>,
) -> wasmtime::Result<()> {
    buffer.set_payload_field(store, abi::BUFFER_POSITION_FIELD as usize, Val::I32(limit))
}

fn write_range(
    caller: &mut Caller<'_, Host>,
    token: i64,
    array: Option<&GuestArray>,
    offset: i32,
    length: i32,
) -> wasmtime::Result<i32> {
    if let Some(exchange) = active(caller, token)
        && exchange.write_listener.is_some()
    {
        let status = exchange.write_status();
        if status != 1 {
            return Ok(status);
        }
        if let Some(array) = array {
            let array = GuestBytes::new(&*caller, array, offset, length)?;
            let mut bytes = vec![0; array.len()];
            array.copy_to(&mut *caller, 0, &mut bytes)?;
            let exchange = active(caller, token).expect("active response");
            return Ok(i32::from(
                exchange.write_owned_bytes(bytes) && exchange.flush_nonblocking(),
            ));
        }
    }
    if let Some(array) = array {
        let array = GuestBytes::new(&*caller, array, offset, length)?;
        let mut bytes = [0; COPY_SIZE];
        let mut start = 0;
        loop {
            let count = (array.len() - start).min(bytes.len());
            let chunk = &mut bytes[..count];
            array.copy_to(&mut *caller, start, chunk)?;
            let Some(exchange) = active(caller, token) else {
                return Ok(0);
            };
            if !exchange.write_bytes(chunk) || !flush_pending(caller, token)? {
                return Ok(0);
            }
            start += count;
            if start == array.len() || active(caller, token).is_none_or(|exchange| exchange.closed)
            {
                return Ok(1);
            }
        }
    } else {
        let accepted =
            active(caller, token).is_some_and(|exchange| exchange.write_bytes(&[offset as u8]));
        Ok(i32::from(accepted && flush_pending(caller, token)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_cli::binary_servlet::{
        DefaultEncodings, dispatch::RequestPath, sessions::Sessions,
    };
    use http_body_util::Empty;
    use hyper::Request;
    use unjw::wasm::archive_runtime::SessionSettings;

    #[tokio::test]
    async fn output_waits_for_capacity_and_preserves_pending_frames() {
        let (frames, mut receiver) = mpsc::channel(1);
        frames.try_send(Bytes::from_static(b"first")).unwrap();
        let mut delivery = Delivery::Streaming(StreamSender {
            frames,
            finished: Arc::new(AtomicBool::new(false)),
            pending: VecDeque::from([Bytes::from(vec![7; COPY_SIZE + 1])]),
            trailers: None,
        });
        assert!(delivery.draining());
        let drain = delivery.wait_output(true, true);
        tokio::pin!(drain);
        let mut context = Context::from_waker(std::task::Waker::noop());
        assert!(drain.as_mut().poll(&mut context).is_pending());
        assert_eq!(receiver.recv().await.unwrap(), Bytes::from_static(b"first"));
        assert!(drain.as_mut().poll(&mut context).is_pending());
        assert_eq!(
            receiver.recv().await.unwrap(),
            Bytes::from(vec![7; COPY_SIZE])
        );
        assert!(matches!(drain.await, OutputEvent::Drained));
        assert_eq!(receiver.recv().await.unwrap(), Bytes::from_static(&[7]));
    }

    #[tokio::test]
    async fn static_frames_share_storage_and_preserve_order_under_pressure() {
        let mut sessions = Sessions::new(&SessionSettings::default(), "").unwrap();
        let request = Request::new(Empty::<Bytes>::new());
        let session = sessions.begin(request.headers(), "/");
        let (delivery, mut receiver) = Delivery::raw_socket();
        let mut exchange = Exchange::new(
            1,
            0,
            request,
            &Default::default(),
            RequestPath::new("", "/", None, "/", "/", "example"),
            Vec::new(),
            session,
            delivery,
            DefaultEncodings {
                request: None,
                response: None,
            },
        );
        exchange
            .headers
            .insert(header::CONTENT_LENGTH, HeaderValue::from(11usize));
        exchange.committed = true;
        let first = Bytes::from_static(b"one");
        assert!(exchange.write_static_bytes(first.clone()));
        assert!(exchange.write_static_bytes(Bytes::from_static(b"two")));
        assert!(exchange.write_static_bytes(Bytes::from_static(b"three").slice(..2)));
        assert_eq!(exchange.body_sent, 6);
        assert_eq!(exchange.body, b"th");
        let frame = receiver.try_recv().unwrap();
        assert_eq!(frame.as_ptr(), first.as_ptr());
        assert_eq!(frame, first);
        // Newly available capacity cannot let a later write overtake "th".
        assert!(exchange.write_static_bytes(Bytes::from_static(b"ree excess")));
        assert!(exchange.closed);
        assert_eq!(exchange.body, b"three");
        assert_eq!(receiver.try_recv().unwrap(), Bytes::from_static(b"two"));
        assert!(exchange.flush_nonblocking());
        assert_eq!(receiver.try_recv().unwrap(), Bytes::from_static(b"three"));
        assert_eq!(exchange.body_sent, 11);
    }

    #[tokio::test]
    async fn committed_response_publishes_headers_and_preserves_termination() {
        for succeeded in [true, false] {
            let mut sessions = Sessions::new(&SessionSettings::default(), "").unwrap();
            let request = Request::new(Empty::<Bytes>::new());
            let session = sessions.begin(request.headers(), "/");
            let path = RequestPath::new("", "/", None, "/", "/", "example");
            let (head, mut response) = oneshot::channel();
            let mut exchange = Exchange::new(
                1,
                0,
                request,
                &Default::default(),
                path,
                Vec::new(),
                session,
                Delivery::Pending(head),
                DefaultEncodings {
                    request: None,
                    response: None,
                },
            );

            assert!(exchange.header("x-stage", Some("early"), 0));
            assert!(response.try_recv().is_err());
            assert!(exchange.commit_buffer());
            let mut response = response.try_recv().unwrap().unwrap();
            assert!(exchange.header("x-stage", Some("late"), 0));
            assert_eq!(response.headers()["x-stage"], "early");

            let Delivery::Streaming(stream) = &exchange.delivery else {
                panic!("response should have a live body");
            };
            for chunk in [b"one", b"two"] {
                stream.frames.try_send(Bytes::from_static(chunk)).unwrap();
            }
            assert!(stream.frames.try_reserve().is_err());
            assert!(exchange.finish_response(succeeded));
            for expected in [b"one", b"two"] {
                let frame = response.body_mut().frame().await.unwrap().unwrap();
                assert_eq!(&frame.into_data().unwrap()[..], expected);
            }
            let end = response.body_mut().frame().await;
            if succeeded {
                assert!(end.is_none());
            } else {
                assert!(matches!(end, Some(Err(Error::ConnectionTerminated))));
            }
            assert!(response.body_mut().frame().await.is_none());
        }
    }
}
