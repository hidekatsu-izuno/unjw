//! Transport ownership and Java listener delivery for an upgraded WebSocket.

use std::{
    collections::HashMap,
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use hyper::upgrade::Upgraded;
use hyper_util::rt::TokioIo;
use tokio::{
    io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufWriter},
    sync::{Notify, mpsc, oneshot},
};
use unjw::wasm::archive_runtime::{self as abi, Import, websocket as status};
use wasmtime::{
    ArrayRef, Caller, Extern, ExternRef, Linker, OwnedRooted, Result, RootScope, Rooted,
    StoreContextMut, StructRef, TypedFunc, error::Context,
};
use wasmtime_wasi::runtime::{self, AbortOnDropJoinHandle};

use crate::runtime_cli::{MutexExt, archive::Runtime, http_io::bytes_array};

use super::super::{payload, units};
use super::{
    GuestArray, Handle, Outcome, char_array, object,
    wire::{self, Incoming},
};

type Access<T> = fn(&mut T) -> &mut Runtime;
use crate::runtime_cli::archive::GuestRef as Reference;
type EventCallback = TypedFunc<(i32, Reference, Reference, i32), ()>;
type Failure = (i32, String);
type WriteResult = std::result::Result<(), Failure>;

pub(in crate::runtime_cli::archive) struct Socket {
    state: Arc<State>,
    tasks: Mutex<Option<(AbortOnDropJoinHandle<()>, AbortOnDropJoinHandle<()>)>>,
}

struct State {
    status: Mutex<Status>,
    read: Notify,
    ready: Arc<Notify>,
    writer: mpsc::UnboundedSender<Command>,
}

#[derive(Default)]
struct Status {
    idle: Option<Box<Idle>>,
    active: bool,
    demand: u64,
    event: Option<Event>,
    delivering: bool,
    input_closed: bool,
    output_closed: bool,
    aborted: bool,
    sent_data: bool,
    sent_control: bool,
    fragment: Option<u8>,
    automatic_pong: Option<Vec<u8>>,
}

// Only an explicitly configured Jakarta session allocates a timer. Keep the
// task weak so a timer cannot extend the lifetime of the guest or socket.
struct Idle {
    last: tokio::time::Instant,
    identity: Arc<()>,
    _timer: AbortOnDropJoinHandle<()>,
}

impl Status {
    fn activity(&mut self) {
        if let Some(idle) = &mut self.idle {
            idle.last = tokio::time::Instant::now();
        }
    }
}

impl Socket {
    fn set_idle(self: &Arc<Self>, millis: i64) {
        use std::time::Duration;
        let mut status = self.state.status.lock_unpoisoned();
        if status.input_closed || status.output_closed {
            return;
        }
        if millis <= 0 {
            status.idle = None;
            return;
        }
        let limit = Duration::from_millis(millis as u64);
        let identity = Arc::new(());
        let socket = Arc::downgrade(self);
        let token = identity.clone();
        let timer = runtime::spawn(async move {
            let mut wait = limit;
            loop {
                // Stay within Instant's range even for Long.MAX_VALUE.
                tokio::time::sleep(wait.min(Duration::from_secs(86400))).await;
                let Some(socket) = socket.upgrade() else {
                    return;
                };
                let (sent, done) = oneshot::channel();
                {
                    let mut status = socket.state.status.lock_unpoisoned();
                    let Some(idle) = &status.idle else {
                        return;
                    };
                    if status.input_closed
                        || status.output_closed
                        || !Arc::ptr_eq(&token, &idle.identity)
                    {
                        return;
                    }
                    wait = limit.saturating_sub(idle.last.elapsed());
                    if !wait.is_zero() {
                        continue;
                    }
                    if status.event.is_some() || status.delivering {
                        wait = limit.min(Duration::from_secs(1));
                        continue;
                    }
                    status.input_closed = true;
                    status.output_closed = true;
                    let _ = socket.state.writer.send(Command::ProtocolClose(1001, sent));
                }
                let _ = tokio::time::timeout(Duration::from_secs(1), done).await;
                socket.tasks.lock_unpoisoned().take();
                let mut status = socket.state.status.lock_unpoisoned();
                if !status.aborted {
                    // Jakarta WebSocket 2.2 §2.1.5 uses 1006 for the local
                    // callback only. The peer receives 1001 above.
                    status.event = Some(Event::Message(Incoming::Close(
                        wire::ABNORMAL,
                        "Idle timeout".into(),
                    )));
                    socket.state.ready.notify_waiters();
                }
                return;
            }
        });
        status.idle = Some(Box::new(Idle {
            last: tokio::time::Instant::now(),
            identity,
            _timer: timer,
        }));
    }
}

enum Event {
    Message(Incoming),
    Failure(i32, String),
}

enum Command {
    Frame(Outbound),
    Batch(i32, WriteCompletion),
    AutomaticPong,
    ProtocolClose(u16, oneshot::Sender<()>),
    Finish,
}

struct Outbound {
    opcode: u8,
    last: bool,
    payload: Vec<u8>,
    data: bool,
    task: WriteCompletion,
    // Cancelling or finishing this frame also cancels its deadline.
    _deadline: Option<AbortOnDropJoinHandle<()>>,
}

pub(in crate::runtime_cli::archive) struct SendTask {
    result: Mutex<Option<WriteResult>>,
    ready: Arc<Notify>,
    complete: Arc<AtomicBool>,
}

impl SendTask {
    fn new(ready: &Arc<Notify>) -> Self {
        Self {
            result: Mutex::new(None),
            ready: Arc::clone(ready),
            complete: Arc::new(AtomicBool::new(false)),
        }
    }

    fn set(&self, result: WriteResult) {
        self.try_set(result);
    }

    fn try_set(&self, result: WriteResult) -> bool {
        let mut slot = self.result.lock_unpoisoned();
        // The guest can already have taken the result when a cancelled
        // WriteCompletion drops. The completion bit is permanent.
        if self.complete.load(Ordering::Acquire) {
            return false;
        }
        *slot = Some(result);
        self.complete.store(true, Ordering::Release);
        drop(slot);
        self.ready.notify_waiters();
        true
    }

    pub(in crate::runtime_cli::archive) fn completed(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.complete)
    }
}

// Dropping queued writes or flushes on abort must wake every waiter.
struct WriteCompletion(Option<Arc<SendTask>>);

impl WriteCompletion {
    fn finish(&mut self, result: WriteResult) {
        if let Some(task) = self.0.take() {
            task.set(result);
        }
    }
}

impl Drop for WriteCompletion {
    fn drop(&mut self) {
        if self.0.is_some() {
            self.finish(Err(output_closed()));
        }
    }
}

impl Socket {
    pub(super) fn new(stream: Upgraded, ready: Arc<Notify>, reply_on_error: bool) -> Arc<Self> {
        let (reader, writer) = tokio::io::split(TokioIo::new(stream));
        let (requests, writes) = mpsc::unbounded_channel();
        let state = Arc::new(State {
            status: Mutex::default(),
            read: Notify::new(),
            ready,
            writer: requests,
        });
        let input = runtime::spawn(read_frames(reader, Arc::clone(&state), reply_on_error));
        let output = runtime::spawn(write_frames(writer, writes, Arc::clone(&state)));
        Arc::new(Self {
            state,
            tasks: Mutex::new(Some((input, output))),
        })
    }

    pub(super) fn abort(&self) {
        {
            let mut status = self.state.status.lock_unpoisoned();
            status.idle = None;
            status.aborted = true;
            status.input_closed = true;
            status.output_closed = true;
            status.event = None;
        }
        self.tasks.lock_unpoisoned().take();
        self.state.ready.notify_waiters();
    }

    fn activate(&self) -> bool {
        let mut status = self.state.status.lock_unpoisoned();
        if status.aborted {
            return false;
        }
        status.active = true;
        self.state.read.notify_one();
        true
    }

    fn request(&self, amount: i64) {
        let mut status = self.state.status.lock_unpoisoned();
        status.demand = status
            .demand
            .saturating_add(amount as u64)
            .min(i64::MAX as u64);
        self.state.read.notify_one();
    }

    fn write_deadline(
        self: &Arc<Self>,
        millis: i64,
        task: &Arc<SendTask>,
    ) -> Option<AbortOnDropJoinHandle<()>> {
        if millis <= 0 {
            return None;
        }
        let limit = std::time::Duration::from_millis(millis as u64);
        let start = tokio::time::Instant::now();
        let socket = Arc::downgrade(self);
        let task = Arc::downgrade(task);
        Some(runtime::spawn(async move {
            // Include time behind pending control frames and batch flushes.
            // Avoid overflowing Instant for very large caller-supplied limits.
            loop {
                let remaining = limit.saturating_sub(start.elapsed());
                if remaining.is_zero() {
                    break;
                }
                tokio::time::sleep(remaining.min(std::time::Duration::from_secs(86400))).await;
            }
            let (Some(socket), Some(task)) = (socket.upgrade(), task.upgrade()) else {
                return;
            };
            const MESSAGE: &str = "WebSocket send timed out";
            {
                let mut state = socket.state.status.lock_unpoisoned();
                if state.aborted || !task.try_set(Err((status::TIMEOUT, MESSAGE.into()))) {
                    return;
                }
                // A prefix may already be on the wire, so another frame
                // cannot safely follow the timed-out write.
                state.output_closed = true;
            }
            socket
                .state
                .publish(Event::Failure(status::FRAME_IO, MESSAGE.into()));
            socket.tasks.lock_unpoisoned().take();
        }))
    }

    fn send(
        self: &Arc<Self>,
        kind: u8,
        data: Vec<u8>,
        last: bool,
        parameter: i32,
        timeout: i64,
        task: Arc<SendTask>,
    ) {
        let mut status = self.state.status.lock_unpoisoned();
        let data_frame = matches!(kind, wire::TEXT | wire::BINARY);
        let control = matches!(kind, wire::PING | wire::PONG);
        if status.output_closed {
            task.set(Err(output_closed()));
            return;
        }
        if data_frame && status.sent_data || control && status.sent_control {
            task.set(Err((status::SEND_STATE, "Send pending".into())));
            return;
        }
        if control {
            let length = usize::try_from(parameter)
                .unwrap_or(usize::MAX)
                .max(data.len());
            if length > 125 {
                task.set(Err((status::ARGUMENT, format!("Long message: {length}"))));
                return;
            }
            status.sent_control = true;
        }
        let opcode = if data_frame {
            let opcode = match status.fragment {
                None => kind,
                Some(previous) if previous == kind => wire::CONTINUATION,
                Some(_) => {
                    task.set(Err((
                        status::SEND_STATE,
                        "Unexpected WebSocket message type".into(),
                    )));
                    return;
                }
            };
            status.fragment = (!last).then_some(kind);
            status.sent_data = true;
            opcode
        } else {
            if kind == wire::CLOSE {
                status.output_closed = true;
            }
            kind
        };
        let _ = self.state.writer.send(Command::Frame(Outbound {
            opcode,
            last,
            payload: data,
            data: data_frame,
            _deadline: self.write_deadline(timeout, &task),
            task: WriteCompletion(Some(task)),
        }));
    }

    fn reply(&self, code: u16) {
        let mut status = self.state.status.lock_unpoisoned();
        if status.aborted {
            return;
        }
        // 1005 and 1006 describe local observations, never wire statuses.
        // The listener sees the original value, the peer gets normal closure.
        let code = match code {
            wire::NO_STATUS | wire::ABNORMAL => 1000,
            other => other,
        };
        if !status.output_closed {
            let _ = self.state.writer.send(Command::Frame(Outbound {
                opcode: wire::CLOSE,
                last: true,
                payload: wire::close_payload(code, b""),
                data: false,
                task: WriteCompletion(None),
                _deadline: None,
            }));
        }
        status.output_closed = true;
        let _ = self.state.writer.send(Command::Finish);
    }

    pub(in crate::runtime_cli::archive) fn ready(&self) -> bool {
        let status = self.state.status.lock_unpoisoned();
        status.event.is_some() && !status.delivering
    }

    fn take(&self) -> Option<Event> {
        let mut status = self.state.status.lock_unpoisoned();
        if status.delivering {
            return None;
        }
        let event = status.event.take()?;
        status.delivering = true;
        Some(event)
    }

    fn delivered(&self) {
        self.state.status.lock_unpoisoned().delivering = false;
        self.state.read.notify_one();
    }
}

impl State {
    async fn read_allowed(&self) -> bool {
        loop {
            let alert = self.read.notified();
            tokio::pin!(alert);
            alert.as_mut().enable();
            {
                let status = self.status.lock_unpoisoned();
                if status.input_closed {
                    return false;
                }
                if status.active
                    && status.demand > 0
                    && status.event.is_none()
                    && !status.delivering
                {
                    return true;
                }
            }
            alert.await;
        }
    }

    fn publish(&self, event: Event) {
        let mut status = self.status.lock_unpoisoned();
        if status.input_closed {
            return;
        }
        if matches!(
            event,
            Event::Failure(_, _) | Event::Message(Incoming::Close(..))
        ) {
            status.input_closed = true;
        }
        if matches!(event, Event::Failure(_, _)) {
            status.output_closed = true;
        } else {
            status.demand = status.demand.saturating_sub(1);
        }
        if status.input_closed {
            status.idle = None;
        } else {
            status.activity();
        }
        status.event = Some(event);
        self.ready.notify_waiters();
    }

    // onError aborts the transport. Flush the close frame first, but do
    // not block the Java callback indefinitely behind pending application data.
    async fn protocol_close(&self, code: u16) {
        let (sent, done) = oneshot::channel();
        {
            let mut status = self.status.lock_unpoisoned();
            if status.output_closed {
                return;
            }
            status.output_closed = true;
            let _ = self.writer.send(Command::ProtocolClose(code, sent));
        }
        let _ = tokio::time::timeout(std::time::Duration::from_secs(1), done).await;
    }

    fn automatic_pong(&self, payload: &[u8]) {
        let mut status = self.status.lock_unpoisoned();
        if status.output_closed {
            return;
        }
        if status.automatic_pong.replace(payload.to_vec()).is_none() {
            let _ = self.writer.send(Command::AutomaticPong);
        }
    }
}

async fn read_frames(mut stream: impl AsyncRead + Unpin, state: Arc<State>, reply_on_error: bool) {
    let mut decoder = wire::Decoder::default();
    while state.read_allowed().await {
        let event = match decoder.next(&mut stream).await {
            Ok(Some(Incoming::Ping(bytes))) => {
                state.automatic_pong(&bytes);
                Event::Message(Incoming::Ping(bytes))
            }
            Ok(Some(message)) => Event::Message(message),
            Ok(None) => Event::Message(Incoming::Close(wire::ABNORMAL, String::new())),
            Err(error) => {
                let code = if error.kind() == io::ErrorKind::InvalidData {
                    if reply_on_error {
                        state.protocol_close(decoder.failure_status()).await;
                    }
                    status::FRAME_PROTOCOL
                } else {
                    status::FRAME_IO
                };
                Event::Failure(code, error.to_string())
            }
        };
        let terminal = matches!(
            event,
            Event::Failure(..) | Event::Message(Incoming::Close(..))
        );
        state.publish(event);
        if terminal {
            break;
        }
    }
}

async fn write_frames(
    stream: impl AsyncWrite + Unpin,
    mut requests: mpsc::UnboundedReceiver<Command>,
    state: Arc<State>,
) {
    // No allocation on the default HTTP and Jakarta paths. Serialize mode
    // changes with frames so disabling a batch is a write barrier.
    let mut stream = BufWriter::with_capacity(0, stream);
    let mut batching = false;
    while let Some(command) = requests.recv().await {
        let mut frame = match command {
            Command::Frame(frame) => frame,
            Command::Batch(mode, mut completion) => {
                if mode != status::BATCH_ENABLE
                    && batching
                    && let Err(error) = stream.flush().await
                {
                    completion.finish(Err((status::IO, error.to_string())));
                    state.publish(Event::Failure(status::FRAME_IO, error.to_string()));
                    break;
                }
                if mode == status::BATCH_ENABLE && !batching {
                    stream = BufWriter::with_capacity(8192, stream.into_inner());
                    batching = true;
                } else if mode == status::BATCH_DISABLE && batching {
                    stream = BufWriter::with_capacity(0, stream.into_inner());
                    batching = false;
                }
                completion.finish(Ok(()));
                continue;
            }
            Command::AutomaticPong => {
                let mut status = state.status.lock_unpoisoned();
                let Some(payload) = status.automatic_pong.take() else {
                    continue;
                };
                Outbound {
                    opcode: wire::PONG,
                    last: true,
                    payload,
                    data: false,
                    task: WriteCompletion(None),
                    _deadline: None,
                }
            }
            Command::ProtocolClose(code, sent) => {
                let mut payload = code.to_be_bytes();
                let _ = wire::write(&mut stream, wire::CLOSE, true, &mut payload).await;
                let _ = sent.send(());
                break;
            }
            Command::Finish => {
                let _ = stream.shutdown().await;
                break;
            }
        };
        // Control frames flush preceding data in order, including close.
        let result = if !batching {
            wire::write(
                stream.get_mut(),
                frame.opcode,
                frame.last,
                &mut frame.payload,
            )
            .await
        } else if frame.data {
            wire::write_pending(
                &mut stream,
                frame.opcode,
                frame.last,
                &mut frame.payload,
                true,
            )
            .await
        } else {
            wire::write(&mut stream, frame.opcode, frame.last, &mut frame.payload).await
        }
        .map_err(|error| (status::IO, error.to_string()));
        let error = result.as_ref().err().map(|(_, detail)| detail.clone());
        {
            let mut status = state.status.lock_unpoisoned();
            if result.is_ok() {
                status.activity();
            }
            if frame.data {
                status.sent_data = false;
            } else if frame.task.0.is_some() && matches!(frame.opcode, wire::PING | wire::PONG) {
                status.sent_control = false;
            }
            // Publish completion before the next data frame can be admitted.
            frame.task.finish(result);
        }
        if let Some(error) = error {
            state.publish(Event::Failure(status::FRAME_IO, error));
            break;
        }
    }
}

fn output_closed() -> Failure {
    (status::IO, "Output closed".into())
}

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Subscriptions {
    sockets: HashMap<usize, Subscription>,
    callback: Option<EventCallback>,
    detached: Vec<AbortOnDropJoinHandle<Outcome>>,
}

struct Subscription {
    socket: Arc<Socket>,
    guest: OwnedRooted<StructRef>,
    chars: OwnedRooted<ArrayRef>,
    bytes: OwnedRooted<ArrayRef>,
}

impl Subscriptions {
    pub(in crate::runtime_cli::archive) fn watched(&self) -> Vec<Arc<Socket>> {
        self.sockets
            .values()
            .map(|entry| Arc::clone(&entry.socket))
            .collect()
    }

    pub(super) fn detach(&mut self, opening: AbortOnDropJoinHandle<Outcome>) {
        self.detached.push(opening);
    }

    pub(super) fn remove(&mut self, socket: &Arc<Socket>) {
        self.sockets.remove(&(Arc::as_ptr(socket) as usize));
    }
}

pub(super) fn link_pending<T: 'static>(linker: &mut Linker<T>, runtime: Access<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ActivateWebSocketFrames.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              guest: Rooted<StructRef>,
              chars: GuestArray,
              bytes: GuestArray|
              -> Result<()> {
            let socket = object::<Arc<Socket>, _>(&caller, &handle)?.clone();
            if !socket.activate() {
                return Ok(());
            }
            let key = Arc::as_ptr(&socket) as usize;
            let callback = caller
                .get_export(abi::WEB_SOCKET_EVENT)
                .and_then(Extern::into_func)
                .context("missing WebSocket frame callback")?
                .typed(&caller)?;
            let subscription = Subscription {
                socket,
                guest: guest.to_owned_rooted(&mut caller)?,
                chars: chars.to_owned_rooted(&mut caller)?,
                bytes: bytes.to_owned_rooted(&mut caller)?,
            };
            let subscriptions = &mut runtime(caller.data_mut()).stages.websockets;
            subscriptions.callback = Some(callback);
            subscriptions.sockets.insert(key, subscription);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PollWebSocketWrite.name(),
        |mut caller: Caller<'_, T>, handle: Handle, chars: GuestArray| {
            let task = object::<Arc<SendTask>, _>(&caller, &handle)?;
            let result = task.result.lock_unpoisoned().take();
            match result {
                None => Ok((status::PENDING, None)),
                Some(Ok(())) => Ok((status::OPEN, None)),
                Some(Err((code, message))) => {
                    char_array(&mut caller, &chars, message.encode_utf16())
                        .map(|text| (code, Some(text)))
                }
            }
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SetWebSocketIdle.name(),
        |caller: Caller<'_, T>, handle: Handle, millis: i64| -> Result<()> {
            object::<Arc<Socket>, _>(&caller, &handle)?.set_idle(millis);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RequestWebSocketFrames.name(),
        |caller: Caller<'_, T>, handle: Handle, amount: i64| -> Result<()> {
            if amount > 0 {
                object::<Arc<Socket>, _>(&caller, &handle)?.request(amount);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::WebSocketFrameState.name(),
        |caller: Caller<'_, T>, handle: Handle, output: i32| -> Result<i32> {
            let socket = object::<Arc<Socket>, _>(&caller, &handle)?;
            let state = socket.state.status.lock_unpoisoned();
            Ok(i32::from(if output == 0 {
                state.input_closed
            } else {
                state.output_closed
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::StartWebSocketWrite.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         data: GuestArray,
         kind: i32,
         param: i32,
         timeout: i64| {
            let socket = object::<Arc<Socket>, _>(&caller, &handle)?.clone();
            let task = Arc::new(SendTask::new(&socket.state.ready));
            if kind == status::JAKARTA_BATCH {
                let locked = socket.state.status.lock_unpoisoned();
                if locked.output_closed {
                    task.set(Err(output_closed()));
                } else if matches!(
                    param,
                    status::BATCH_ENABLE | status::BATCH_DISABLE | status::BATCH_FLUSH
                ) {
                    let _ = socket
                        .state
                        .writer
                        .send(Command::Batch(param, WriteCompletion(Some(task.clone()))));
                } else {
                    task.set(Err((status::ARGUMENT, "Unknown batch operation".into())));
                }
            } else {
                match outgoing(&mut caller, &data, kind, param) {
                    Ok((opcode, last, data)) => {
                        socket.send(opcode, data, last, param, timeout, Arc::clone(&task))
                    }
                    Err(error) => task.set(Err(error)),
                }
            }
            ExternRef::new(&mut caller, task)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ReplyWebSocketClose.name(),
        |caller: Caller<'_, T>, handle: Handle, code: i32| {
            object::<Arc<Socket>, _>(&caller, &handle)?.reply(code as u16);
            Ok(())
        },
    )?;
    Ok(())
}

fn outgoing<T>(
    caller: &mut Caller<'_, T>,
    data: &GuestArray,
    kind: i32,
    param: i32,
) -> std::result::Result<(u8, bool, Vec<u8>), Failure> {
    let argument = |message: &str| (status::ARGUMENT, message.into());
    match kind {
        status::FRAME_BINARY | status::FRAME_PING | status::FRAME_PONG => {
            let length = data.len(&*caller).map_err(|_| argument("message"))? as i32;
            let data = payload(caller, data, 0, length).map_err(|_| argument("message"))?;
            let (opcode, last) = match kind {
                status::FRAME_PING => (wire::PING, true),
                status::FRAME_PONG => (wire::PONG, true),
                _ => (wire::BINARY, param != 0),
            };
            Ok((opcode, last, data.to_vec()))
        }
        status::FRAME_TEXT | status::FRAME_CLOSE | status::JAKARTA_CLOSE => {
            let is_close = kind != status::FRAME_TEXT;
            let label = if is_close { "reason" } else { "message" };
            let units = units(caller, data).map_err(|_| argument(label))?;
            let text = String::from_utf16(&units).map_err(|_| argument(label))?;
            if !is_close {
                return Ok((wire::TEXT, param != 0, text.into_bytes()));
            }
            let code = u16::try_from(param)
                .ok()
                .filter(|&code| match kind {
                    status::JAKARTA_CLOSE => wire::legal_jakarta_close(code),
                    _ => wire::legal_client_close(code),
                })
                .ok_or_else(|| argument("statusCode"))?;
            if text.len() > 123 {
                return Err(argument("reason"));
            }
            Ok((
                wire::CLOSE,
                true,
                wire::close_payload(code, text.as_bytes()),
            ))
        }
        _ => Err(argument("WebSocket opcode")),
    }
}

pub(in crate::runtime_cli::archive) fn pump<T: 'static>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
) -> Result<bool> {
    let subscriptions = &mut runtime(store.data_mut()).stages.websockets;
    subscriptions
        .detached
        .retain(|opening| !opening.is_finished());
    let Some(callback) = subscriptions.callback.clone() else {
        return Ok(false);
    };
    let ready: Vec<_> = subscriptions
        .sockets
        .iter()
        .filter(|(_, subscription)| subscription.socket.ready())
        .map(|(&id, _)| id)
        .collect();
    let mut delivered = false;
    for id in ready {
        let subscriptions = &mut runtime(store.data_mut()).stages.websockets;
        let Some(entry) = subscriptions.sockets.get(&id) else {
            continue;
        };
        let Some(event) = entry.socket.take() else {
            continue;
        };
        let socket = Arc::clone(&entry.socket);
        let guest = entry.guest.clone();
        let chars = entry.chars.clone();
        let bytes = entry.bytes.clone();
        if matches!(
            event,
            Event::Failure(..) | Event::Message(Incoming::Close(..))
        ) {
            subscriptions.remove(&socket);
        }
        let mut roots = RootScope::new(&mut *store);
        let guest = guest.to_rooted(&mut roots).to_eqref();
        let chars = chars.to_rooted(&mut roots);
        let bytes = bytes.to_rooted(&mut roots);
        let (kind, data, info) = match event {
            Event::Message(Incoming::Text(text, last)) => (
                status::FRAME_TEXT,
                char_array(&mut roots, &chars, text.encode_utf16())?,
                i32::from(last),
            ),
            Event::Message(Incoming::Binary(data, last)) => (
                status::FRAME_BINARY,
                bytes_array(&mut roots, &bytes, &data)?,
                i32::from(last),
            ),
            Event::Message(Incoming::Ping(data)) => (
                status::FRAME_PING,
                bytes_array(&mut roots, &bytes, &data)?,
                0,
            ),
            Event::Message(Incoming::Pong(data)) => (
                status::FRAME_PONG,
                bytes_array(&mut roots, &bytes, &data)?,
                0,
            ),
            Event::Message(Incoming::Close(code, text)) => (
                status::FRAME_CLOSE,
                char_array(&mut roots, &chars, text.encode_utf16())?,
                i32::from(code),
            ),
            Event::Failure(kind, text) => (
                kind,
                char_array(&mut roots, &chars, text.encode_utf16())?,
                0,
            ),
        };
        let result = callback.call(&mut roots, (kind, Some(guest), Some(data.to_eqref()), info));
        socket.delivered();
        delivered = true;
        result?;
    }
    Ok(delivered)
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    use std::{
        pin::Pin,
        task::{Context, Poll},
    };

    #[derive(Default)]
    struct Sink {
        writes: Vec<usize>,
        fail: bool,
    }
    impl AsyncWrite for Sink {
        fn poll_write(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            if self.fail {
                return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
            }
            self.writes.push(buf.len());
            Poll::Ready(Ok(buf.len()))
        }
        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    async fn run(fail: bool) -> (Sink, Vec<Arc<SendTask>>) {
        let (writer, requests) = mpsc::unbounded_channel();
        let state = Arc::new(State {
            writer,
            status: Mutex::default(),
            read: Notify::new(),
            ready: Arc::new(Notify::new()),
        });
        let mut tasks = vec![];
        for operation in [
            Some(status::BATCH_ENABLE),
            None,
            None,
            Some(status::BATCH_FLUSH),
            None,
            Some(status::BATCH_DISABLE),
            None,
        ] {
            let task = Arc::new(SendTask::new(&state.ready));
            tasks.push(task.clone());
            let completion = WriteCompletion(Some(task));
            let command = match operation {
                Some(mode) => Command::Batch(mode, completion),
                None => Command::Frame(Outbound {
                    opcode: wire::TEXT,
                    last: true,
                    payload: vec![b'x'],
                    data: true,
                    task: completion,
                    _deadline: None,
                }),
            };
            assert!(state.writer.send(command).is_ok());
        }
        assert!(state.writer.send(Command::Finish).is_ok());
        let mut sink = Sink {
            fail,
            ..Sink::default()
        };
        write_frames(&mut sink, requests, state).await;
        (sink, tasks)
    }

    #[tokio::test]
    async fn explicit_flush_and_disable_preserve_frame_boundaries() {
        let (sink, tasks) = run(false).await;
        // Each masked frame contains a six-byte header and a single byte.
        assert_eq!(sink.writes, [14, 7, 6, 1]);
        for task in tasks {
            assert!(matches!(*task.result.lock_unpoisoned(), Some(Ok(()))));
        }
    }

    #[tokio::test]
    async fn failed_flush_completes_queued_operations() {
        let (_, tasks) = run(true).await;
        for (index, task) in tasks.iter().enumerate() {
            let result = task.result.lock_unpoisoned();
            assert_eq!(result.as_ref().unwrap().is_ok(), index < 3);
        }
    }
}
