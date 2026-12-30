//! Completion-stage execution on the owning Wasmtime store.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod deadlines;

use crate::runtime_cli::archive::object::{Payload as _, PayloadType as _};

use std::{
    collections::HashMap,
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use unjw::wasm::archive_runtime::{self as abi, Import, future::*, http_layout};
use tokio::sync::Notify;
use wasmtime::{
    AsContextMut, Caller, EqRef, Extern, ExternRef, Linker, OwnedRooted, Result, RootScope, Rooted,
    StoreContextMut, StructRef, ThrownException, TypedFunc, Val, error::Context,
};
use wasmtime_wasi::runtime;

use super::{
    Runtime,
    http::{asynchronous, cookies, handshake, response, upload, websocket},
};

use crate::runtime_cli::archive::Object;
type Ref = Option<Rooted<EqRef>>;
type Access<T> = fn(&mut T) -> &mut Runtime;

#[derive(Default)]
pub(super) struct Stages {
    deadlines: deadlines::Deadlines,
    pub(super) ready: Arc<Notify>,
    pub(super) pushes: Arc<asynchronous::push::Queue>,
    pub(super) websockets: websocket::frames::Subscriptions,
    watched: HashMap<usize, Watch>,
    completed: Vec<Watch>,
    work: Vec<OwnedRooted<StructRef>>,
}

pub(in crate::runtime_cli) struct IoEvents {
    deadline: Option<Instant>,
    ready: Arc<Notify>,
    flags: Vec<Arc<AtomicBool>>,
    uploads: Option<Arc<upload::Queue>>,
    handshakes: Option<Arc<handshake::Queue>>,
    cookies: Option<Arc<cookies::Queue>>,
    pushes: Arc<asynchronous::push::Queue>,
    responses: Vec<Arc<response::Publisher>>,
    websockets: Vec<Arc<websocket::frames::Socket>>,
}

struct Watch {
    source: OwnedRooted<StructRef>,
    completed: Arc<AtomicBool>,
}

#[derive(Clone)]
struct Exports {
    timer: Option<TypedFunc<(i32, Ref, Ref), ()>>,
    poll: Option<TypedFunc<(Ref, i64), ()>>,
    executor: Option<TypedFunc<Ref, Ref>>,
    watch: Option<TypedFunc<(Ref, i32), i32>>,
    action: Option<TypedFunc<(i32, Ref, Ref, Ref), Ref>>,
    wrap: Option<TypedFunc<Ref, Ref>>,
    cancel: Option<TypedFunc<Ref, ()>>,
}

impl IoEvents {
    pub(in crate::runtime_cli) fn new(runtime: &Runtime) -> Self {
        Self {
            deadline: runtime.stages.deadlines.first(),
            ready: Arc::clone(&runtime.stages.ready),
            flags: runtime
                .stages
                .watched
                .values()
                .map(|watch| Arc::clone(&watch.completed))
                .collect(),
            uploads: runtime.uploads.queue(),
            handshakes: runtime.handshakes.queue(),
            cookies: runtime.cookies.queue(),
            pushes: runtime.stages.pushes.clone(),
            responses: runtime.responses.watched(),
            websockets: runtime.stages.websockets.watched(),
        }
    }

    pub(in crate::runtime_cli) async fn ready(&self) {
        loop {
            let signal = self.ready.notified();
            tokio::pin!(signal);
            signal.as_mut().enable();
            if self.flags.iter().any(|flag| flag.load(Ordering::Acquire))
                || self.uploads.as_ref().is_some_and(|queue| queue.pending())
                || self
                    .handshakes
                    .as_ref()
                    .is_some_and(|queue| queue.pending())
                || self.responses.iter().any(|publisher| publisher.ready())
                || self.websockets.iter().any(|socket| socket.ready())
                || self.pushes.pending()
                || self.cookies.as_ref().is_some_and(|queue| queue.pending())
            {
                return;
            }
            if let Some(deadline) = self.deadline {
                if tokio::time::timeout_at(deadline.into(), signal)
                    .await
                    .is_err()
                {
                    return;
                }
            } else {
                signal.await;
            }
        }
    }

    pub(in crate::runtime_cli) fn wait<F: Future>(&self, io: F) -> Option<F::Output> {
        runtime::in_tokio(async {
            tokio::select! {
                biased;
                data = io => Some(data),
                _ = self.ready() => None,
            }
        })
    }
}

impl Exports {
    fn new<T>(caller: &mut Caller<'_, T>) -> Result<Self> {
        macro_rules! function {
            ($name:expr) => {
                caller
                    .get_export($name)
                    .and_then(Extern::into_func)
                    .map(|function| function.typed(&*caller))
                    .transpose()?
            };
        }
        Ok(Self {
            timer: function!(abi::FUTURE_TIMER),
            poll: function!(abi::FUTURE_POLL),
            executor: function!(abi::FUTURE_HTTP_EXECUTOR),
            watch: function!(abi::FUTURE_WATCH),
            action: function!(abi::FUTURE_ACTION),
            wrap: function!(abi::FUTURE_WRAP),
            cancel: function!(abi::FUTURE_CANCEL),
        })
    }
}

pub(in crate::runtime_cli) fn poll_ready<T: 'static>(
    caller: &mut Caller<'_, T>,
    runtime: Access<T>,
) -> Result<bool> {
    let exports = Exports::new(caller)?;
    Machine {
        store: caller.as_context_mut(),
        exports: &exports,
        runtime,
    }
    .events(0)
}

pub(super) fn pump_until<T: 'static>(
    caller: &mut Caller<'_, T>,
    runtime: Access<T>,
    wait: i64,
    completion: &Notify,
    finished: impl Fn() -> bool,
) -> Result<bool> {
    let start = Instant::now();
    let limit = (wait >= 0).then(|| Duration::from_nanos(wait as u64));
    loop {
        poll_ready(caller, runtime)?;
        if finished() {
            // A completed worker can have queued the final close during the pump.
            poll_ready(caller, runtime)?;
            return Ok(true);
        }
        let events = IoEvents::new(runtime(caller.data_mut()));
        let ready = async {
            let complete = completion.notified();
            tokio::pin!(complete);
            complete.as_mut().enable();
            if !finished() {
                tokio::select! { _ = events.ready() => {}, _ = complete => {} }
            }
        };
        let woke = match limit {
            Some(limit) => {
                let Some(remaining) = limit.checked_sub(start.elapsed()) else {
                    return Ok(false);
                };
                runtime::in_tokio(async { tokio::time::timeout(remaining, ready).await }).is_ok()
            }
            None => {
                runtime::in_tokio(ready);
                true
            }
        };
        if !woke {
            return Ok(false);
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>, runtime: Access<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::FutureHttpExecutor.name(),
        move |mut caller: Caller<'_, T>, target: Object| {
            let exports = Exports::new(&mut caller)?;
            if exports.executor.is_none() {
                return Ok(None);
            }
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            match machine.producer(target)? {
                Some(source) => machine.http_executor(source),
                None => Ok(None),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureSchedule.name(),
        move |mut caller: Caller<'_, T>, target: Object, value: Ref, nanos: i64, kind: i32| {
            let exports = Exports::new(&mut caller)?;
            Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            }
            .schedule(target, value, nanos, kind)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureDrive.name(),
        move |mut caller: Caller<'_, T>, target: Object, wait: i64| {
            let exports = Exports::new(&mut caller)?;
            Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            }
            .drive(target, wait)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureAttach.name(),
        move |mut caller: Caller<'_, T>, node: Object| {
            let exports = Exports::new(&mut caller)?;
            // The producer may complete in a different linked image. Keep the
            // registering image's dispatch functions alive with the listener.
            // Earlier archives have only the original five listener fields.
            if node.ty(&caller)?.payload_field(LISTENER_EXPORTS as usize).is_some() {
                let owner = ExternRef::new(&mut caller, exports.clone())?;
                node.set_payload_field(
                    &mut caller,
                    LISTENER_EXPORTS as usize,
                    Val::ExternRef(Some(owner.into())),
                )?;
            }
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            let source = machine
                .object(node, SOURCE)?
                .context("missing stage source")?;
            let kind = node
                .payload_field(&mut machine.store, KIND as usize)?
                .i32()
                .context("invalid stage action")?;
            // A barrier never owns cancellation of any of its inputs.
            let inherit_cancel = match kind {
                ANY_OF => return machine.attach(node, source, false),
                ALL_LEFT | ALL_RIGHT => false,
                kind if is_pair(kind) => {
                    let pair = machine
                        .object(node, ACTION)?
                        .context("missing stage pair")?;
                    let left = machine
                        .object(pair, PAIR_LEFT)?
                        .context("missing left stage")?;
                    let is_left = Rooted::ref_eq(&machine.store, &source, &left)?;
                    // Register both inputs before polling I/O. A response arriving
                    // during registration must not beat an already completed input.
                    if is_left {
                        let right = machine
                            .object(pair, PAIR_RIGHT)?
                            .context("missing right stage")?;
                        if !Rooted::ref_eq(&machine.store, &left, &right)? {
                            return machine.attach(node, source, true);
                        }
                    }
                    is_left
                }
                _ => true,
            };
            machine.attach(node, source, inherit_cancel)?;
            machine.events(0)?;
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureResume.name(),
        move |mut caller: Caller<'_, T>, task: Object| {
            let exports = Exports::new(&mut caller)?;
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            let Some(node) = machine.object(task, ASYNC_NODE)? else {
                return Ok(());
            };
            let callback = machine
                .reference(task, ASYNC_CALLBACK)?
                .context("missing async callback")?;
            // A user executor may invoke run() repeatedly or reentrantly.
            for field in [ASYNC_NODE, ASYNC_CALLBACK, ASYNC_EXECUTOR] {
                machine.put(task, field, None)?;
            }
            machine.step(node, Some(callback))?;
            machine.drain()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureNotify.name(),
        move |mut caller: Caller<'_, T>, source: Object| {
            let exports = Exports::new(&mut caller)?;
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            machine.publish(source)?;
            machine.drain()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureWatch.name(),
        move |mut caller: Caller<'_, T>,
              source: Object,
              task: Option<Rooted<ExternRef>>,
              add: i32|
              -> Result<()> {
            if let Some(task) = task {
                let data = task.data(&caller)?;
                let completed = if let Some(opening) =
                    data.and_then(|value| value.downcast_ref::<websocket::Task>())
                {
                    opening.completed()
                } else if let Some(write) =
                    data.and_then(|value| value.downcast_ref::<Arc<websocket::frames::SendTask>>())
                {
                    write.completed()
                } else {
                    asynchronous::completion(&caller, &task)?
                };
                let key = Arc::as_ptr(&completed) as usize;
                if add != 0 {
                    let source = source.to_owned_rooted(&mut caller)?;
                    runtime(caller.data_mut())
                        .stages
                        .watched
                        .entry(key)
                        .or_insert(Watch { source, completed });
                } else {
                    runtime(caller.data_mut()).stages.watched.remove(&key);
                }
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureEvents.name(),
        move |mut caller: Caller<'_, T>, wait: i64| {
            let exports = Exports::new(&mut caller)?;
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            Ok(i32::from(machine.events(wait)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FutureCancelSource.name(),
        move |mut caller: Caller<'_, T>, target: Object| {
            let exports = Exports::new(&mut caller)?;
            let mut machine = Machine {
                store: caller.as_context_mut(),
                exports: &exports,
                runtime,
            };
            if let Some(source) = machine.object(target, CANCEL_ORIGIN)? {
                exports
                    .cancel
                    .as_ref()
                    .context("missing future cancellation callback")?
                    .call(&mut machine.store, Some(source.to_eqref()))?;
            }
            Ok(())
        },
    )?;
    Ok(())
}

struct Machine<'a, 'b, T: 'static> {
    store: StoreContextMut<'a, T>,
    exports: &'b Exports,
    runtime: Access<T>,
}

impl<T: 'static> Machine<'_, '_, T> {
    fn stages(&mut self) -> &mut Stages {
        &mut (self.runtime)(self.store.data_mut()).stages
    }

    fn state(&mut self, future: Object) -> Result<i32> {
        future
            .payload_field(&mut self.store, STATE as usize)?
            .i32()
            .context("invalid future state")
    }

    fn reference(&mut self, object: Object, field: u32) -> Result<Ref> {
        let field = object.payload_field(&mut self.store, field as usize)?;
        field
            .anyref()
            .context("invalid future reference")?
            .map(|reference| {
                reference
                    .rooted_eqref(&mut self.store)
                    .and_then(|r| r.context("invalid future reference"))
            })
            .transpose()
    }

    fn object(&mut self, object: Object, field: u32) -> Result<Option<Object>> {
        self.reference(object, field)?
            .map(|reference| {
                reference
                    .to_anyref()
                    .rooted_struct(&mut self.store)?
                    .context("invalid future link")
            })
            .transpose()
    }

    fn put(&mut self, object: Object, field: u32, value: Ref) -> Result<()> {
        object.set_payload_field(
            &mut self.store,
            field as usize,
            Val::AnyRef(value.map(|reference| reference.to_anyref()).map(Into::into)),
        )
    }

    fn link(&mut self, object: Object, field: u32, value: Option<Object>) -> Result<()> {
        self.put(object, field, value.map(|reference| reference.to_eqref()))
    }

    fn poll(&mut self, future: Object, wait: i64) -> Result<()> {
        self.exports
            .poll
            .as_ref()
            .context("missing future poll callback")?
            .call(&mut self.store, (Some(future.to_eqref()), wait))
    }

    fn http_executor(&mut self, future: Object) -> Result<Option<Rooted<EqRef>>> {
        match &self.exports.executor {
            Some(executor) => executor.call(&mut self.store, Some(future.to_eqref())),
            None => Ok(None),
        }
    }

    fn watch(&mut self, future: Object, add: bool) -> Result<bool> {
        let Some(watch) = &self.exports.watch else {
            return Ok(false);
        };
        Ok(watch.call(&mut self.store, (Some(future.to_eqref()), i32::from(add)))? != 0)
    }

    fn producer(&mut self, target: Object) -> Result<Option<Object>> {
        // A thenCompose callback can return the very stage being completed.
        let mut slow = target;
        let mut fast = Some(target);
        while let Some(parent) = self.object(slow, PRODUCER)? {
            slow = parent;
            if let Some(check) = fast {
                fast = match self.object(check, PRODUCER)? {
                    Some(parent) => self.object(parent, PRODUCER)?,
                    None => None,
                };
                if let Some(check) = fast
                    && Rooted::ref_eq(&self.store, &slow, &check)?
                {
                    return Ok(None);
                }
            }
        }
        Ok(Some(slow))
    }

    fn drive(&mut self, target: Object, wait: i64) -> Result<()> {
        if self.state(target)? != PENDING {
            return Ok(());
        }
        if wait == 0 {
            self.poll(target, 0)?;
            if self.exports.executor.is_some()
                && self.object(target, PRODUCER)?.is_some()
                && let Some(root) = self.producer(target)?
                && self.http_executor(root)?.is_some()
            {
                self.poll(root, 0)?;
            }
            self.events(0)?;
            return Ok(());
        }
        let start = Instant::now();
        let mut temporary_watch = None;
        while self.state(target)? == PENDING {
            self.drain()?;
            if self.state(target)? != PENDING {
                break;
            }
            if let Some(root) = self.producer(target)? {
                self.poll(root, 0)?;
                if self.state(target)? != PENDING {
                    break;
                }
                if self.state(root)? == PENDING
                    && self.watch(root, true)?
                    && self.object(root, LISTENERS)?.is_none()
                {
                    temporary_watch = Some(root);
                }
            }
            let remaining = if wait > 0 {
                wait.saturating_sub(i64::try_from(start.elapsed().as_nanos()).unwrap_or(i64::MAX))
                    .max(0)
            } else {
                wait
            };
            let progressed = self.events(remaining)?;
            if remaining == 0 || !progressed {
                break;
            }
        }
        if let Some(root) = temporary_watch
            && self.state(root)? == PENDING
            && self.object(root, LISTENERS)?.is_none()
        {
            self.watch(root, false)?;
        }
        Ok(())
    }

    fn events(&mut self, wait: i64) -> Result<bool> {
        self.drain()?;
        let mut delivered = self.fire_due(wait)?;
        delivered |= upload::pump(&mut self.store, self.runtime)?;
        delivered |= handshake::pump(&mut self.store, self.runtime)?;
        delivered |= cookies::pump(&mut self.store, self.runtime)?;
        delivered |= asynchronous::push::pump(&mut self.store, self.runtime)?;
        delivered |= response::pump(&mut self.store, self.runtime)?;
        delivered |= websocket::frames::pump(&mut self.store, self.runtime)?;
        if !delivered
            && wait != 0
            && self.stages().completed.is_empty()
            && !self.stages().watched.values().any(Watch::ready)
        {
            let events = IoEvents::new((self.runtime)(self.store.data_mut()));
            runtime::in_tokio(async {
                if wait < 0 {
                    events.ready().await;
                } else {
                    let _ = tokio::time::timeout(Duration::from_nanos(wait as u64), events.ready())
                        .await;
                }
            });
            delivered = self.fire_due(wait)?;
            delivered |= upload::pump(&mut self.store, self.runtime)?;
            delivered |= handshake::pump(&mut self.store, self.runtime)?;
            delivered |= cookies::pump(&mut self.store, self.runtime)?;
            delivered |= asynchronous::push::pump(&mut self.store, self.runtime)?;
            delivered |= response::pump(&mut self.store, self.runtime)?;
            delivered |= websocket::frames::pump(&mut self.store, self.runtime)?;
        }
        loop {
            let stages = self.stages();
            if stages.completed.is_empty() {
                stages.completed.extend(
                    stages
                        .watched
                        .extract_if(|_, watch| watch.ready())
                        .map(|(_, watch)| watch),
                );
            }
            let Some(ready) = stages.completed.pop() else {
                return Ok(delivered);
            };
            delivered = true;
            let mut scope = RootScope::new(&mut self.store);
            let source = ready.source.to_rooted(&mut scope);
            let mut execution = Machine {
                store: scope.as_context_mut(),
                exports: self.exports,
                runtime: self.runtime,
            };
            // The worker has exited its network future. Joining here only collects its result.
            execution.poll(source, -1)?;
        }
    }

    fn attach(&mut self, node: Object, source: Object, inherit_cancel: bool) -> Result<()> {
        let target = self
            .object(node, TARGET)?
            .context("missing dependent stage")?;
        if self.state(target)? != PENDING {
            return Ok(());
        }
        self.link(node, SOURCE, Some(source))?;
        if self.state(source)? != PENDING {
            return self.enqueue(node);
        }
        self.link(target, PRODUCER, Some(source))?;
        let previous = self.object(source, LISTENERS)?;
        self.link(node, NEXT, previous)?;
        self.link(source, LISTENERS, Some(node))?;
        let http = self.watch(source, true)?;
        if inherit_cancel {
            let origin = if http {
                Some(source)
            } else {
                self.object(source, CANCEL_ORIGIN)?
            };
            self.link(target, CANCEL_ORIGIN, origin)?;
        }
        Ok(())
    }

    fn enqueue(&mut self, node: Object) -> Result<()> {
        let node = node.to_owned_rooted(&mut self.store)?;
        self.stages().work.push(node);
        Ok(())
    }

    fn publish(&mut self, source: Object) -> Result<()> {
        self.cancel_deadlines(source)?;
        let parent = self.object(source, PRODUCER)?;
        self.link(source, PRODUCER, None)?;
        self.link(source, CANCEL_ORIGIN, None)?;
        if let Some(parent) = parent
            && self.state(parent)? == PENDING
        {
            // Manual completion or cancellation can leave both inputs pending.
            if let Some(node) = self.unlink(parent, source)? {
                let kind = node
                    .payload_field(&mut self.store, KIND as usize)?
                    .i32()
                    .context("invalid stage action")?;
                if kind == ANY_OF {
                    self.detach_any(node, source)?;
                } else if is_pair(kind) {
                    let pair = self.object(node, ACTION)?.context("missing stage pair")?;
                    for field in [PAIR_LEFT, PAIR_RIGHT] {
                        if let Some(other) = self.object(pair, field)?
                            && !Rooted::ref_eq(&self.store, &parent, &other)?
                            && self.state(other)? == PENDING
                        {
                            self.unlink(other, source)?;
                        }
                    }
                }
            }
        }
        let first = self.object(source, LISTENERS)?;
        self.link(source, LISTENERS, None)?;
        let start = self.stages().work.len();
        let mut node = first;
        while let Some(current) = node {
            node = self.object(current, NEXT)?;
            self.link(current, NEXT, None)?;
            self.enqueue(current)?;
        }
        self.stages().work[start..].reverse();
        Ok(())
    }

    // Remove only this aggregate's listeners. Other dependents and the
    // underlying exchanges must remain runnable, including repeated inputs.
    fn detach_any(&mut self, node: Object, target: Object) -> Result<()> {
        let inputs = self
            .reference(node, ACTION)?
            .context("missing anyOf inputs")?
            .to_anyref()
            .rooted_array(&mut self.store)?
            .context("invalid anyOf array")?;
        for index in 0..inputs.len(&self.store)? {
            let input = inputs
                .get(&mut self.store, index)?
                .anyref()
                .flatten()
                .context("missing anyOf input")?
                .rooted_struct(&mut self.store)?
                .context("invalid anyOf input")?;
            if self.state(input)? == PENDING {
                self.unlink(input, target)?;
            }
        }
        Ok(())
    }

    fn unlink(&mut self, parent: Object, target: Object) -> Result<Option<Object>> {
        let mut previous = (parent, LISTENERS);
        while let Some(node) = self.object(previous.0, previous.1)? {
            if let Some(child) = self.object(node, TARGET)?
                && Rooted::ref_eq(&self.store, &child, &target)?
            {
                let next = self.object(node, NEXT)?;
                self.link(previous.0, previous.1, next)?;
                if previous.1 == LISTENERS && next.is_none() {
                    self.watch(parent, false)?;
                }
                return Ok(Some(node));
            }
            previous = (node, NEXT);
        }
        Ok(None)
    }

    fn drain(&mut self) -> Result<()> {
        while let Some(node) = self.stages().work.pop() {
            let mut scope = RootScope::new(&mut self.store);
            let node = node.to_rooted(&mut scope);
            let mut execution = Machine {
                store: scope.as_context_mut(),
                exports: self.exports,
                runtime: self.runtime,
            };
            execution.step(node, None)?;
        }
        Ok(())
    }

    fn step(&mut self, node: Object, resumed: Ref) -> Result<()> {
        if node.ty(&self.store)?.payload_field(LISTENER_EXPORTS as usize).is_some() {
            let field = node.payload_field(&mut self.store, LISTENER_EXPORTS as usize)?;
            let owner = field.externref().flatten().context("missing stage owner")?;
            let owner = owner.to_rooted(&mut self.store)?;
            let exports = owner.data(&self.store)?
                .and_then(|value| value.downcast_ref::<Exports>())
                .context("invalid stage owner")?
                .clone();
            return Machine {
                store: self.store.as_context_mut(),
                exports: &exports,
                runtime: self.runtime,
            }.step_in_owner(node, resumed);
        }
        self.step_in_owner(node, resumed)
    }

    fn step_in_owner(&mut self, node: Object, resumed: Ref) -> Result<()> {
        let target = self
            .object(node, TARGET)?
            .context("missing dependent stage")?;
        if self.state(target)? != PENDING {
            return Ok(());
        }
        let source = self.object(node, SOURCE)?.context("missing stage source")?;
        let kind = node
            .payload_field(&mut self.store, KIND as usize)?
            .i32()
            .context("invalid stage action")?;
        let schedule = kind & ASYNC != 0 && resumed.is_none();
        let relay_failure = schedule && kind & ASYNC_RELAY_FAILURE != 0;
        let kind = kind & !STAGE_FLAGS;
        let succeeded = self.state(source)? == SUCCESS;
        let outcome = self.reference(source, OUTCOME)?;
        let value = if succeeded { outcome } else { None };
        let failure = if succeeded { None } else { outcome };
        if kind == ANY_OF {
            self.link(target, PRODUCER, None)?;
            self.detach_any(node, target)?;
            return self.finish(target, value, failure);
        }
        if is_pair(kind) {
            let pair = self.object(node, ACTION)?.context("missing stage pair")?;
            return self.complete_pair(node, pair, target, kind, schedule, relay_failure, resumed);
        }
        if matches!(kind, ALL_LEFT | ALL_RIGHT) {
            let sibling = self
                .object(node, ACTION)?
                .context("missing barrier sibling")?;
            let state = self.state(sibling)?;
            if state == PENDING {
                return Ok(());
            }
            // Preserve argument order when both inputs completed exceptionally.
            let other = if state == SUCCESS {
                None
            } else {
                self.reference(sibling, OUTCOME)?
            };
            let error = if kind == ALL_LEFT {
                failure.or(other)
            } else {
                other.or(failure)
            };
            return self.finish(target, None, error);
        }
        if kind == HTTP_HANDLER && succeeded {
            return self.start_handled(
                node,
                target,
                value.context("missing HTTP exchange response")?,
                schedule,
            );
        }
        if kind == HTTP_BODY {
            let publisher = self.reference(target, http_layout::HANDLED_PUBLISHER)?;
            self.put(target, http_layout::HANDLED_PUBLISHER, None)?;
            if failure.is_some() {
                self.finish(target, None, failure)?;
                return self.abort_response(publisher);
            }
        }
        let run = match kind {
            RELAY => false,
            HANDLE | OBSERVE => true,
            // OpenJDK schedules exceptionallyAsync even to relay a success.
            // exceptionallyComposeAsync passes successful inputs through immediately.
            RECOVER => !succeeded || schedule,
            RECOVER_COMPOSE => !succeeded,
            _ => succeeded,
        };
        if !run && !relay_failure {
            return self.finish(target, value, failure);
        }
        let action = match resumed {
            Some(callback) => Some(callback),
            None => self.reference(node, ACTION)?,
        };
        if schedule {
            return self.submit(node, target, action);
        }
        match self.invoke(kind, action, value, failure)? {
            Ok(result) if matches!(kind, COMPOSE | RECOVER_COMPOSE) => {
                let returned = result
                    .context("missing composed stage")?
                    .to_anyref()
                    .rooted_struct(&mut self.store)?
                    .context("invalid composed stage")?;
                node.set_payload_field(&mut self.store, KIND as usize, Val::I32(RELAY))?;
                self.put(node, ACTION, None)?;
                self.attach(node, returned, false)
            }
            Ok(_) if kind == OBSERVE => self.finish(target, value, failure),
            Ok(result) => self.finish(target, result, None),
            Err(error) => {
                if kind == OBSERVE
                    && let Some(original) = failure
                {
                    if !Rooted::ref_eq(&self.store, &original, &error)? {
                        let _ = self.invoke(SUPPRESS, Some(original), None, Some(error))?;
                    }
                    self.finish(target, None, Some(original))
                } else {
                    self.finish(target, None, Some(error))
                }
            }
        }
    }

    fn submit(&mut self, node: Object, target: Object, task: Ref) -> Result<()> {
        match self.invoke(SUBMIT, task, Some(node.to_eqref()), None)? {
            Ok(_) => Ok(()),
            Err(error) => self.finish(target, None, Some(error)),
        }
    }

    fn complete_pair(
        &mut self,
        node: Object,
        pair: Object,
        target: Object,
        kind: i32,
        schedule: bool,
        relay_failure: bool,
        resumed: Ref,
    ) -> Result<()> {
        let left = self
            .object(pair, PAIR_LEFT)?
            .context("missing left stage")?;
        let right = self
            .object(pair, PAIR_RIGHT)?
            .context("missing right stage")?;
        let first = self.state(left)?;
        let second = self.state(right)?;
        let either = matches!(kind, APPLY_EITHER | ACCEPT_EITHER | RUN_EITHER);
        if !either && (first == PENDING || second == PENDING) {
            // Keep waits and cancellation attached to the remaining producer.
            return self.link(
                target,
                PRODUCER,
                Some(if first == PENDING { left } else { right }),
            );
        }
        let Some(callback) = resumed.or(self.reference(pair, PAIR_CALLBACK)?) else {
            return Ok(());
        };
        // Claim the callback before Java code can re-enter the completion queue.
        self.put(pair, PAIR_CALLBACK, None)?;
        if either {
            // When both are ready at registration, OpenJDK selects the receiver.
            let (winner, loser) = if first != PENDING {
                (left, right)
            } else {
                (right, left)
            };
            if self.state(loser)? == PENDING {
                self.unlink(loser, target)?;
            }
            self.link(target, PRODUCER, None)?;
            let outcome = self.reference(winner, OUTCOME)?;
            if self.state(winner)? != SUCCESS && !relay_failure {
                return self.finish(target, None, outcome);
            }
            if schedule {
                if !relay_failure {
                    // An already resolved race on Java 11+ captures the winner.
                    self.link(pair, PAIR_LEFT, Some(winner))?;
                    self.link(pair, PAIR_RIGHT, Some(winner))?;
                }
                return self.submit(node, target, Some(callback));
            }
            let operation = match kind {
                APPLY_EITHER => APPLY,
                ACCEPT_EITHER => ACCEPT,
                RUN_EITHER => RUN,
                _ => unreachable!(),
            };
            return match self.invoke(operation, Some(callback), outcome, None)? {
                Ok(result) => self.finish(target, result, None),
                Err(error) => self.finish(target, None, Some(error)),
            };
        }
        let a = self.reference(left, OUTCOME)?;
        let b = self.reference(right, OUTCOME)?;
        if !relay_failure && (first != SUCCESS || second != SUCCESS) {
            return self.finish(target, None, if first != SUCCESS { a } else { b });
        }
        if schedule {
            return self.submit(node, target, Some(callback));
        }
        // The existing guest entry points invoke BiFunction, BiConsumer and Runnable.
        let operation = match kind {
            COMBINE => HANDLE,
            ACCEPT_BOTH => OBSERVE,
            RUN_BOTH => RUN,
            _ => unreachable!(),
        };
        match self.invoke(operation, Some(callback), a, b)? {
            Ok(result) => self.finish(target, result, None),
            Err(error) => self.finish(target, None, Some(error)),
        }
    }

    fn start_handled(
        &mut self,
        node: Object,
        target: Object,
        response: Rooted<EqRef>,
        schedule: bool,
    ) -> Result<()> {
        let raw = response
            .to_anyref()
            .rooted_struct(&mut self.store)?
            .context("invalid HTTP exchange response")?;
        let Some(publisher) = self.reference(raw, http_layout::RESPONSE_BODY)? else {
            // A failed HTTPS CONNECT returns a synthetic 407 without a body.
            wasmtime::ensure!(
                raw.payload_field(&mut self.store, 0)?.unwrap_i32() == 407,
                "missing response publisher"
            );
            return self.finish(target, Some(response), None);
        };
        self.put(target, http_layout::HANDLED_PUBLISHER, Some(publisher))?;
        let task = if schedule {
            self.object(node, ACTION)?
        } else {
            None
        };
        let handler = match task {
            Some(task) => self.reference(task, ASYNC_CALLBACK)?,
            None => self.reference(node, ACTION)?,
        };
        let subscriber = match self.invoke(HTTP_HANDLER, handler, Some(response), None)? {
            Ok(subscriber) => subscriber,
            Err(error) => return self.fail_handled(target, publisher, error),
        };
        if self.state(target)? != PENDING {
            return self.abort_response(Some(publisher));
        }
        match self.invoke(
            HTTP_SUBSCRIBE,
            Some(publisher),
            subscriber,
            Some(target.to_eqref()),
        )? {
            Ok(None) => {}
            Ok(Some(error)) | Err(error) => return self.fail_handled(target, publisher, error),
        }
        if self.state(target)? != PENDING {
            return Ok(());
        }
        let body = match self.invoke(HTTP_BODY_STAGE, subscriber, None, None)? {
            Ok(stage) => stage.context("missing HTTP body stage")?,
            Err(error) => return self.fail_handled(target, publisher, error),
        };
        let body = body
            .to_anyref()
            .rooted_struct(&mut self.store)?
            .context("invalid HTTP body stage")?;
        // Immediate bodies already run on the headers callback. A later
        // body completion must re-enter the supplied application executor.
        let kind = if let Some(task) = task
            && self.state(body)? == PENDING
        {
            self.put(task, ASYNC_CALLBACK, Some(response))?;
            HTTP_BODY | ASYNC
        } else {
            self.put(node, ACTION, Some(response))?;
            HTTP_BODY
        };
        node.set_payload_field(&mut self.store, KIND as usize, Val::I32(kind))?;
        self.attach(node, body, false)
    }

    fn fail_handled(
        &mut self,
        target: Object,
        publisher: Rooted<EqRef>,
        error: Rooted<EqRef>,
    ) -> Result<()> {
        self.put(target, http_layout::HANDLED_PUBLISHER, None)?;
        self.finish(target, None, Some(error))?;
        self.abort_response(Some(publisher))
    }

    fn abort_response(&mut self, publisher: Ref) -> Result<()> {
        if publisher.is_some() {
            let _ = self.invoke(HTTP_ABORT, publisher, None, None)?;
        }
        Ok(())
    }

    fn invoke(
        &mut self,
        kind: i32,
        action: Ref,
        value: Ref,
        failure: Ref,
    ) -> Result<std::result::Result<Ref, Rooted<EqRef>>> {
        let dispatch = self
            .exports
            .action
            .as_ref()
            .context("missing stage action callback")?;
        match dispatch.call(&mut self.store, (kind, action, value, failure)) {
            Ok(value) => Ok(Ok(value)),
            Err(error) if error.is::<ThrownException>() => {
                let thrown = self
                    .store
                    .take_pending_exception()
                    .context("missing Java stage exception")?;
                let value = thrown.field(&mut self.store, 0)?;
                let value = value.anyref().flatten().context("missing Java throwable")?;
                Ok(Err(value
                    .rooted_eqref(&mut self.store)?
                    .context("invalid Java throwable")?))
            }
            Err(error) => Err(error),
        }
    }

    fn finish(&mut self, target: Object, value: Ref, failure: Ref) -> Result<()> {
        // A callback can complete or cancel its own dependent before returning.
        if self.state(target)? != PENDING {
            return Ok(());
        }
        let (state, outcome) = if failure.is_some() {
            let wrap = self
                .exports
                .wrap
                .as_ref()
                .context("missing completion exception callback")?;
            (FAILURE, wrap.call(&mut self.store, failure)?)
        } else {
            (SUCCESS, value)
        };
        self.put(target, OUTCOME, outcome)?;
        target.set_payload_field(&mut self.store, STATE as usize, Val::I32(state))?;
        self.publish(target)
    }
}

impl Watch {
    fn ready(&self) -> bool {
        self.completed.load(Ordering::Acquire)
    }
}
