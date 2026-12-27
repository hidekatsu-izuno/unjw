//! Parks asynchronous exchanges outside the Wasmtime store between callbacks.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    collections::VecDeque,
    future,
    task::{Context, Poll, Waker},
    time::Duration,
};

use hyper::StatusCode;
use unjw::wasm::archive_runtime as abi;
use tokio::time::{self, Instant};
use wasmtime::{AsContextMut, Caller, EqRef, Linker, OwnedRooted, RootScope, Rooted, TypedFunc};

use super::dispatch::RequestPath;
use super::response_output::{Delivery, OutputEvent, WriteRegistration};
use super::{Deployment, Exchange, GuestArray, Host, RequestBody, active, sessions, string};
use crate::runtime_cli::servlet_path::{self, InvalidTarget};

const DEFAULT_TIMEOUT_MS: i64 = 30_000;
type GuestRef = Option<Rooted<EqRef>>;
type GuestRoot = OwnedRooted<EqRef>;
type Notify = TypedFunc<(GuestRef, GuestRef, GuestRef, GuestRef, GuestRef, i32, i32), ()>;

pub(super) struct Exports {
    run: TypedFunc<GuestRef, ()>,
    dispatch: TypedFunc<(i32, i64, GuestRef), ()>,
    finish: TypedFunc<GuestRef, ()>,
    notify: Option<Notify>,
    error: Option<TypedFunc<(GuestRef, GuestRef), ()>>,
    error_cause: Option<TypedFunc<GuestRef, GuestRef>>,
}

impl Exports {
    pub(super) fn from_instance(
        store: &mut wasmtime::Store<Host>,
        instance: &wasmtime::Instance,
    ) -> anyhow::Result<Option<Self>> {
        let Some(run) = instance.get_func(&mut *store, abi::SERVLET_ASYNC_RUN) else {
            return Ok(None);
        };
        Ok(Some(Self {
            run: run.typed(&*store)?,
            dispatch: instance.get_typed_func(&mut *store, abi::SERVLET_ASYNC_DISPATCH)?,
            finish: instance.get_typed_func(&mut *store, abi::SERVLET_ASYNC_FINISH)?,
            notify: instance
                .get_func(&mut *store, abi::SERVLET_ASYNC_NOTIFY)
                .map(|function| function.typed(&*store))
                .transpose()?,
            error: instance
                .get_func(&mut *store, abi::SERVLET_ASYNC_ERROR)
                .map(|function| function.typed(&*store))
                .transpose()?,
            error_cause: instance
                .get_func(&mut *store, abi::SERVLET_ASYNC_ERROR_CAUSE)
                .map(|function| function.typed(&*store))
                .transpose()?,
        }))
    }
}

type StreamCallback = TypedFunc<(GuestRef, i32, GuestRef), ()>;

pub(super) struct StreamCallbacks {
    read: Option<StreamCallback>,
    write: Option<StreamCallback>,
}

impl StreamCallbacks {
    pub(super) fn from_instance(
        store: &mut wasmtime::Store<Host>,
        instance: &wasmtime::Instance,
    ) -> anyhow::Result<Self> {
        let mut callback = |name| {
            instance
                .get_func(&mut *store, name)
                .map(|function| function.typed(&*store))
                .transpose()
        };
        Ok(Self {
            read: callback(abi::SERVLET_ASYNC_READ)?,
            write: callback(abi::SERVLET_ASYNC_WRITE)?,
        })
    }
}

enum Completion {
    Complete,
    Dispatch(String),
}

#[derive(Clone, Copy)]
enum AsyncFailure {
    Timeout,
    Callback,
    Read,
    Write,
}

enum InitialFailure {
    Dispatch(GuestRoot),
    Attribute(GuestRoot),
}

pub(super) struct Cycle {
    id: i64,
    context: Option<OwnedRooted<EqRef>>,
    tasks: VecDeque<OwnedRooted<EqRef>>,
    completion: Option<Completion>,
    dispatch_accepted: bool,
    timeout_ms: i64,
    deadline: Option<Instant>,
    pub(super) request_path: RequestPath,
    pub(super) request_servlet: i32,
    pub(super) parameters: std::sync::Arc<super::parameters::ParameterView>,
    listeners: Vec<Listener>,
    failure: Option<InitialFailure>,
    error_notified: bool,
}

impl Cycle {
    fn new(
        id: i64,
        request_path: RequestPath,
        request_servlet: i32,
        parameters: std::sync::Arc<super::parameters::ParameterView>,
    ) -> Self {
        Self {
            id,
            context: None,
            tasks: VecDeque::new(),
            completion: None,
            dispatch_accepted: false,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            deadline: None,
            request_path,
            request_servlet,
            parameters,
            listeners: Vec::new(),
            failure: None,
            error_notified: false,
        }
    }

    fn dispatch(&mut self, path: String) {
        // Keep the ownership state after the queued dispatch has run.
        self.dispatch_accepted = true;
        self.completion = Some(Completion::Dispatch(path));
    }
}

#[derive(Clone)]
struct Listener {
    listener: GuestRoot,
    supplied: Option<[Option<GuestRoot>; 2]>,
}

fn notify(
    mut store: impl AsContextMut<Data = Host>,
    callback: &Notify,
    listeners: &[Listener],
    context: &GuestRoot,
    event: i32,
    failure: Option<&GuestRoot>,
) {
    for entry in listeners {
        let mut scope = RootScope::new(&mut store);
        let listener = entry.listener.to_rooted(&mut scope);
        let context = context.to_rooted(&mut scope);
        let throwable = failure.map(|failure| failure.to_rooted(&mut scope));
        let [request, response] = entry.supplied.as_ref().map_or([None, None], |pair| {
            std::array::from_fn(|index| {
                pair[index]
                    .as_ref()
                    .map(|value| value.to_rooted(&mut scope))
            })
        });
        let result = callback.call(
            &mut scope,
            (
                Some(listener),
                Some(context),
                request,
                response,
                throwable,
                i32::from(entry.supplied.is_some()),
                event,
            ),
        );
        if let Err(error) = result {
            sessions::discard_exception(&mut scope, &error);
            eprintln!("error in Servlet AsyncListener callback: {error:#}");
        }
    }
}

pub(in crate::runtime_cli) struct Pending(Exchange);

pub(in crate::runtime_cli) enum Wake {
    Ready,
    Read,
    Output,
    Timeout,
    Disconnected,
}

impl Pending {
    pub(in crate::runtime_cli) async fn wait(&mut self) -> Wake {
        let Some(cycle) = self.0.async_cycle.as_ref() else {
            return Wake::Ready;
        };
        let active = cycle.completion.is_none();
        if cycle.failure.is_some()
            || !active && !self.0.output_draining()
            || active && !cycle.tasks.is_empty()
        {
            return Wake::Ready;
        }
        let notify_write = active && self.0.notify_write();
        let nonblocking = self.0.write_listener.is_some();
        let deadline = cycle.deadline.filter(|_| active);
        let start = crate::runtime_cli::compute::TRACE.then(std::time::Instant::now);
        let wake = tokio::select! {
            event = self.0.delivery.wait_output(nonblocking, notify_write) => match event {
                OutputEvent::Writable | OutputEvent::Drained => Wake::Output,
                OutputEvent::Disconnected => Wake::Disconnected,
            },
            _ = wait_deadline(deadline) => Wake::Timeout,
            _ = self.0.request_body.wait_for_read(), if active => Wake::Read,
        };
        if let Some(start) = start {
            let event = match wake {
                Wake::Read => "read",
                Wake::Output => "output",
                Wake::Timeout => "timeout",
                Wake::Disconnected => "disconnect",
                Wake::Ready => "ready",
            };
            eprintln!("unjw servlet token={} event={event} io_wait_us={}",
                self.0.token, start.elapsed().as_micros());
        }
        wake
    }
}

async fn wait_deadline(deadline: Option<Instant>) {
    if let Some(deadline) = deadline {
        time::sleep_until(deadline).await;
    } else {
        future::pending::<()>().await;
    }
}

impl Deployment {
    pub(super) fn park(&mut self, mut exchange: Exchange) -> Pending {
        exchange.can_start_async = false;
        Pending(exchange)
    }

    pub(in crate::runtime_cli) fn resume(
        &mut self,
        pending: Pending,
        event: Wake,
    ) -> Option<Pending> {
        let _java = self.store.data().archive.enter_java();
        let Pending(exchange) = pending;
        debug_assert!(self.store.data().exchange.is_none());
        self.store.data_mut().exchange = Some(exchange);
        let result = self.resume_async(event);
        match result {
            Ok(pending) => pending,
            Err(error) => {
                eprintln!("error in asynchronous Servlet callback: {error:#}");
                let failure = if error.is::<wasmtime::ThrownException>() {
                    match take_throwable(&mut self.store) {
                        Ok(failure) => Some(failure),
                        Err(error) => {
                            eprintln!("error reading Servlet exception: {error:#}");
                            None
                        }
                    }
                } else {
                    None
                };
                if let Some(exchange) = self.store.data().exchange.as_ref() {
                    let kind = if matches!(exchange.delivery, Delivery::Disconnected) {
                        AsyncFailure::Write
                    } else {
                        AsyncFailure::Callback
                    };
                    return self.fail_cycle(kind, failure);
                }
                None
            }
        }
    }

    fn resume_async(&mut self, event: Wake) -> wasmtime::Result<Option<Pending>> {
        match event {
            Wake::Ready => {}
            Wake::Read => {
                if let Some(failure) = self.async_read()? {
                    let body = &mut self.active_exchange().request_body;
                    body.frames.discard();
                    body.closed = true;
                    return Ok(self.fail_cycle(AsyncFailure::Read, Some(failure)));
                }
                return Ok(Some(self.park_active()?));
            }
            Wake::Output => return self.async_write(),
            Wake::Timeout => return Ok(self.fail_cycle(AsyncFailure::Timeout, None)),
            Wake::Disconnected => {
                self.active_exchange().delivery = Delivery::Disconnected;
                self.write_failed(None);
                self.finish_async(false);
                return Ok(None);
            }
        }
        let cycle = self
            .active_exchange()
            .async_cycle
            .as_mut()
            .ok_or_else(|| wasmtime::format_err!("missing active async request"))?;
        match cycle.failure.take() {
            Some(InitialFailure::Attribute(failure)) => {
                return Ok(self.async_attribute_failure(&failure));
            }
            Some(InitialFailure::Dispatch(failure)) => {
                self.active_exchange().send_error(500, None);
                self.store_async_exception(&failure);
                self.async_error_page(Some(&failure));
                // The initial dispatch's error page has already run. Take one
                // snapshot before any onError listener can change the attribute.
                let reported = self.async_initial_error_cause();
                self.notify_cycle(
                    abi::ASYNC_ON_ERROR,
                    Some(reported.as_ref().unwrap_or(&failure)),
                );
                if self.has_async_completion() {
                    return Ok(Some(self.park_active()?));
                }
                self.finish_async(false);
                return Ok(None);
            }
            None => {}
        }
        self.update_output_position()?;
        let cycle = self
            .active_exchange()
            .async_cycle
            .as_mut()
            .ok_or_else(|| wasmtime::format_err!("missing active async request"))?;
        match cycle.completion.take() {
            Some(Completion::Complete) => {
                self.active_exchange().end_async_io();
                self.finish_async(true);
                Ok(None)
            }
            Some(Completion::Dispatch(path)) => {
                self.active_exchange().end_async_io();
                self.async_dispatch(path)
            }
            None => {
                let task = cycle
                    .tasks
                    .pop_front()
                    .ok_or_else(|| wasmtime::format_err!("missing scheduled Servlet task"))?;
                let run = &self
                    .asynchronous
                    .as_ref()
                    .ok_or_else(|| wasmtime::format_err!("missing linked async support"))?
                    .run;
                let mut scope = RootScope::new(&mut self.store);
                let task = task.to_rooted(&mut scope);
                run.call(&mut scope, Some(task))?;
                drop(scope);
                Ok(Some(self.park_active()?))
            }
        }
    }

    fn park_active(&mut self) -> wasmtime::Result<Pending> {
        let exchange = self
            .store
            .data_mut()
            .exchange
            .take()
            .ok_or_else(|| wasmtime::format_err!("missing active async request"))?;
        Ok(self.park(exchange))
    }

    pub(super) fn update_output_position(&mut self) -> wasmtime::Result<()> {
        if let Some(position) = self.active_exchange().take_buffer_position() {
            position.set(&mut self.store)?;
        }
        Ok(())
    }

    fn async_write(&mut self) -> wasmtime::Result<Option<Pending>> {
        self.update_output_position()?;
        if !self.active_exchange().finish_closed_output() {
            self.write_failed(None);
            self.finish_async(false);
            return Ok(None);
        }
        if !self.has_async_completion()
            && let Some(listener) = self.active_exchange().take_write_callback()
            && let Err(error) = self.call_write_listener(&listener, 0, None)
        {
            let failure = if error.is::<wasmtime::ThrownException>() {
                Some(take_throwable(&mut self.store)?)
            } else {
                eprintln!("error in Servlet WriteListener callback: {error:#}");
                None
            };
            return Ok(self.fail_cycle(AsyncFailure::Write, failure));
        }
        Ok(Some(self.park_active()?))
    }

    pub(super) fn call_write_listener(
        &mut self,
        listener: &GuestRoot,
        event: i32,
        failure: Option<&GuestRoot>,
    ) -> wasmtime::Result<()> {
        let write = self
            .stream_callbacks
            .write
            .as_ref()
            .ok_or_else(|| wasmtime::format_err!("missing linked non-blocking Servlet output"))?;
        let mut scope = RootScope::new(&mut self.store);
        let listener = listener.to_rooted(&mut scope);
        let failure = failure.map(|throwable| throwable.to_rooted(&mut scope));
        write.call(&mut scope, (Some(listener), event, failure))
    }

    pub(super) fn write_failed(&mut self, failure: Option<&GuestRoot>) {
        if let Some(listener) = self.active_exchange().fail_write()
            && let Err(error) = self.call_write_listener(&listener, 1, failure)
        {
            sessions::discard_exception(&mut self.store, &error);
            eprintln!("error in Servlet WriteListener.onError: {error:#}");
        }
    }

    pub(super) fn async_read(&mut self) -> wasmtime::Result<Option<GuestRoot>> {
        let body = &mut self.active_exchange().request_body;
        let state = body
            .listener
            .as_mut()
            .ok_or_else(|| wasmtime::format_err!("read event missing listener"))?;
        let event = if state.failed {
            abi::ASYNC_READ_ERROR
        } else if body.frames.at_end() {
            abi::ASYNC_READ_END
        } else {
            abi::ASYNC_READ_DATA
        };
        state.armed = false;
        state.finished = event != abi::ASYNC_READ_DATA;
        body.end_notified |= event == abi::ASYNC_READ_END;
        let listener = state.listener.clone();
        let Err(error) = self.call_read_listener(&listener, event, None) else {
            return Ok(None);
        };
        if event == abi::ASYNC_READ_ERROR || !error.is::<wasmtime::ThrownException>() {
            return Err(error);
        }
        let failure = take_throwable(&mut self.store)?;
        let state = self
            .active_exchange()
            .request_body
            .listener
            .as_mut()
            .ok_or_else(|| wasmtime::format_err!("read event missing listener"))?;
        state.armed = true;
        state.finished = true;
        state.failed = true;
        if let Err(error) =
            self.call_read_listener(&listener, abi::ASYNC_READ_ERROR, Some(&failure))
        {
            sessions::discard_exception(&mut self.store, &error);
            eprintln!("error in Servlet ReadListener.onError: {error:#}");
        }
        Ok(Some(failure))
    }

    fn call_read_listener(
        &mut self,
        listener: &GuestRoot,
        event: i32,
        failure: Option<&GuestRoot>,
    ) -> wasmtime::Result<()> {
        let read = self
            .stream_callbacks
            .read
            .as_ref()
            .ok_or_else(|| wasmtime::format_err!("missing linked Servlet read callback"))?;
        let mut scope = RootScope::new(&mut self.store);
        let listener = listener.to_rooted(&mut scope);
        let failure = failure.map(|throwable| throwable.to_rooted(&mut scope));
        read.call(&mut scope, (Some(listener), event, failure))
    }

    fn async_dispatch(&mut self, path: String) -> wasmtime::Result<Option<Pending>> {
        let routing = &self.store.data().routing;
        let Some((slot, target, filters)) = routing.destination(&path, false, abi::DISPATCH_ASYNC)
        else {
            self.active_exchange()
                .send_error(404, Some(super::error::missing_resource(&path)));
            self.finish_async(true);
            return Ok(None);
        };
        let allowed = routing.async_supported(slot, &filters);
        let exchange = self.active_exchange();
        if exchange.async_original.is_none() {
            exchange.async_original = Some(exchange.view.clone());
        }
        let token = exchange.token;
        exchange.async_dispatch_cycle = exchange.async_cycle.take();
        let context = exchange
            .async_dispatch_cycle
            .as_ref()
            .and_then(|cycle| cycle.context.clone());
        exchange.begin_dispatch(abi::DISPATCH_ASYNC, slot, target, filters);
        // Inherited query text should be visible without adding another query parameter layer.
        if exchange.view.query.is_none() {
            exchange.view.query = exchange
                .async_dispatch_cycle
                .as_ref()
                .and_then(|cycle| cycle.request_path.query.clone());
        }
        exchange.async_allowed = allowed;
        exchange.can_start_async = true;
        let dispatch = &self
            .asynchronous
            .as_ref()
            .ok_or_else(|| wasmtime::format_err!("missing linked async support"))?
            .dispatch;
        let result = {
            let mut scope = RootScope::new(&mut self.store);
            let context = context
                .as_ref()
                .map(|context| context.to_rooted(&mut scope));
            dispatch.call(&mut scope, (slot, token, context))
        };
        let exchange = self.active_exchange();
        let failed_view = result.is_err().then(|| exchange.view.clone());
        exchange.end_dispatch(result.is_ok());
        exchange.can_start_async = false;
        let previous = exchange.async_dispatch_cycle.take();
        if exchange.async_cycle.is_some() {
            exchange.arm_async_timeout();
            result?;
            return Ok(Some(self.park_active()?));
        }
        exchange.async_cycle = previous;
        if let Some(view) = failed_view {
            exchange.view = view;
        }
        result?;
        if self.active_exchange().output_draining() {
            self.active_exchange()
                .async_cycle
                .as_mut()
                .ok_or_else(|| wasmtime::format_err!("missing redispatched async request"))?
                .completion = Some(Completion::Complete);
            return Ok(Some(self.park_active()?));
        }
        self.finish_async(true);
        Ok(None)
    }

    fn fail_cycle(&mut self, kind: AsyncFailure, failure: Option<GuestRoot>) -> Option<Pending> {
        let event = match kind {
            AsyncFailure::Timeout => abi::ASYNC_ON_TIMEOUT,
            AsyncFailure::Callback | AsyncFailure::Read | AsyncFailure::Write => {
                abi::ASYNC_ON_ERROR
            }
        };
        let exchange = self.active_exchange();
        if event == abi::ASYNC_ON_ERROR && !exchange.is_committed() {
            exchange.status = StatusCode::INTERNAL_SERVER_ERROR;
        }
        if matches!(kind, AsyncFailure::Write) {
            self.write_failed(failure.as_ref());
        }
        let exchange = self.active_exchange();
        if let Some(cycle) = exchange.async_cycle.as_mut() {
            cycle.deadline = None;
            let notify = event != abi::ASYNC_ON_ERROR || !cycle.error_notified;
            cycle.error_notified |= event == abi::ASYNC_ON_ERROR;
            if notify {
                if let Some(failure) = failure.as_ref() {
                    self.store_async_exception(failure);
                }
                self.notify_cycle(event, failure.as_ref());
            }
        }
        if !self.has_async_completion() {
            self.active_exchange().send_error(500, None);
            self.async_error_page(failure.as_ref());
        }
        let dispatching = self
            .active_exchange()
            .async_cycle
            .as_ref()
            .is_some_and(|cycle| matches!(cycle.completion, Some(Completion::Dispatch(_))));
        if matches!(kind, AsyncFailure::Read) && !dispatching {
            self.active_exchange().delivery.abort();
        } else if self.has_async_completion() {
            return self.park_active().ok();
        }
        self.finish_async(false);
        None
    }

    fn has_async_completion(&mut self) -> bool {
        self.active_exchange()
            .async_cycle
            .as_ref()
            .is_some_and(|cycle| cycle.completion.is_some())
    }

    fn async_attribute_failure(&mut self, failure: &GuestRoot) -> Option<Pending> {
        if let Some(cycle) = self.active_exchange().async_cycle.as_mut() {
            cycle.error_notified = true;
            cycle.deadline = None;
        }
        self.store_async_exception(failure);
        self.notify_cycle(abi::ASYNC_ON_ERROR, Some(failure));
        if self.has_async_completion() {
            return self.park_active().ok();
        }
        // AsyncListener may recover first. The default report retains buffered output.
        let exchange = self.active_exchange();
        if !exchange.is_committed() {
            exchange.status = StatusCode::INTERNAL_SERVER_ERROR;
            exchange.report_uncaught_exception();
        }
        self.async_error_page(Some(failure));
        self.finish_async(false);
        None
    }

    fn store_async_exception(&mut self, failure: &GuestRoot) {
        let Some(context) = self
            .active_exchange()
            .async_cycle
            .as_ref()
            .and_then(|cycle| cycle.context.clone())
        else {
            return;
        };
        if let Some(callback) = self
            .asynchronous
            .as_ref()
            .and_then(|exports| exports.notify.as_ref())
        {
            // Publish before callbacks so the application can replace or remove the attribute.
            let mut scope = RootScope::new(&mut self.store);
            let context = context.to_rooted(&mut scope);
            let throwable = failure.to_rooted(&mut scope);
            if let Err(error) = callback.call(
                &mut scope,
                (
                    None,
                    Some(context),
                    None,
                    None,
                    Some(throwable),
                    0,
                    abi::ASYNC_STORE_ERROR,
                ),
            ) {
                sessions::discard_exception(&mut scope, &error);
                eprintln!("error setting asynchronous Servlet exception attribute: {error:#}");
            }
        }
    }

    fn notify_cycle(&mut self, event: i32, failure: Option<&GuestRoot>) {
        let Some(cycle) = self.active_exchange().async_cycle.as_ref() else {
            return;
        };
        let Some(context) = cycle
            .context
            .clone()
            .filter(|_| !cycle.listeners.is_empty())
        else {
            return;
        };
        let listeners = cycle.listeners.clone();
        if let Some(callback) = self
            .asynchronous
            .as_ref()
            .and_then(|exports| exports.notify.as_ref())
        {
            notify(
                &mut self.store,
                callback,
                &listeners,
                &context,
                event,
                failure,
            );
        }
    }

    fn async_error_page(&mut self, failure: Option<&GuestRoot>) {
        let Some(context) = self
            .active_exchange()
            .async_cycle
            .as_ref()
            .and_then(|cycle| cycle.context.clone())
        else {
            return;
        };
        if let Some(error) = self
            .asynchronous
            .as_ref()
            .and_then(|exports| exports.error.as_ref())
        {
            let mut scope = RootScope::new(&mut self.store);
            let context = context.to_rooted(&mut scope);
            let failure = failure.map(|failure| failure.to_rooted(&mut scope));
            if let Err(error) = error.call(&mut scope, (Some(context), failure)) {
                sessions::discard_exception(&mut scope, &error);
                eprintln!("error in asynchronous Servlet error page: {error:#}");
            }
        }
    }

    fn async_initial_error_cause(&mut self) -> Option<GuestRoot> {
        let context = self
            .active_exchange()
            .async_cycle
            .as_ref()?
            .context
            .clone()?;
        let read = self.asynchronous.as_ref()?.error_cause.as_ref()?;
        let mut scope = RootScope::new(&mut self.store);
        let context = context.to_rooted(&mut scope);
        let cause = read.call(&mut scope, Some(context)).and_then(|cause| {
            cause
                .map(|cause| cause.to_owned_rooted(&mut scope))
                .transpose()
        });
        match cause {
            Ok(cause) => cause,
            Err(error) => {
                sessions::discard_exception(&mut scope, &error);
                eprintln!("error reading asynchronous Servlet exception attribute: {error:#}");
                None
            }
        }
    }

    fn finish_async(&mut self, report_error: bool) {
        if let Err(error) = self.update_output_position() {
            eprintln!("error updating Servlet response ByteBuffer: {error:#}");
        }
        if let Some(cycle) = self.active_exchange().async_cycle.as_mut() {
            cycle.completion = Some(Completion::Complete);
        }
        if report_error {
            self.async_error_page(None);
        }
        self.notify_cycle(abi::ASYNC_ON_COMPLETE, None);
        let context = self
            .active_exchange()
            .async_cycle
            .take()
            .and_then(|cycle| cycle.context);
        if let Some(context) = context
            && let Some(asynchronous) = self.asynchronous.as_ref()
        {
            let finish = &asynchronous.finish;
            let mut scope = RootScope::new(&mut self.store);
            let context = context.to_rooted(&mut scope);
            if let Err(error) = finish.call(&mut scope, Some(context)) {
                sessions::discard_exception(&mut scope, &error);
                eprintln!("error finishing asynchronous Servlet request: {error:#}");
            }
        }
        let token = self.active_exchange().token;
        let trailers = super::response_trailers::collect(&mut self.store, token);
        if let Err(error) = &trailers {
            sessions::discard_exception(&mut self.store, error);
            eprintln!("error collecting asynchronous Servlet trailers: {error:#}");
        }
        self.release_request_beans();
        if let Some(mut exchange) = self.store.data_mut().exchange.take() {
            self.store.data_mut().sessions.finish(&exchange.session);
            exchange.finish_response(trailers.is_ok());
        }
    }
}

pub(super) fn take_throwable(
    mut store: impl AsContextMut<Data = Host>,
) -> wasmtime::Result<GuestRoot> {
    let mut scope = RootScope::new(&mut store);
    let thrown = scope
        .as_context_mut()
        .take_pending_exception()
        .ok_or_else(|| wasmtime::Error::msg("missing Servlet exception"))?;
    let field = thrown.field(&mut scope, 0)?;
    let failure = field
        .anyref()
        .flatten()
        .map(|failure| failure.rooted_eqref(&mut scope))
        .transpose()?
        .flatten()
        .ok_or_else(|| wasmtime::Error::msg("missing Servlet throwable"))?;
    failure.to_owned_rooted(&mut scope)
}

pub(super) struct ReadRegistration {
    listener: OwnedRooted<EqRef>,
    armed: bool,
    finished: bool,
    failed: bool,
}

impl RequestBody {
    pub(super) async fn wait_for_read(&mut self) {
        if let Some(state) = &mut self.listener
            && !state.finished
            && (!self.closed || state.failed)
        {
            if !state.failed
                && !self.frames.at_end()
                && self.frames.available() == 0
                && future::poll_fn(|cx| self.frames.poll_fill(cx))
                    .await
                    .is_err()
            {
                self.closed = true;
                state.failed = true;
            }
            if state.failed || self.frames.at_end() || state.armed {
                return;
            }
        }
        // Data already buffered after an earlier callback is only announced
        // again if the application observed isReady() returning false.
        future::pending::<()>().await;
    }

    pub(super) fn stream_finished(&self) -> bool {
        if self.closed {
            return self
                .listener
                .as_ref()
                .is_none_or(|listener| !listener.failed || listener.finished);
        }
        self.frames.at_end()
            && self
                .listener
                .as_ref()
                .is_none_or(|listener| listener.finished)
    }

    pub(super) fn is_ready(&mut self) -> bool {
        let Some(state) = &mut self.listener else {
            return true; // blocking mode
        };
        if self.closed || state.finished {
            return false;
        }
        match self
            .frames
            .poll_fill(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(Ok(())) if self.frames.available() != 0 => {
                state.armed = false;
                true
            }
            Poll::Ready(Err(_)) => {
                self.closed = true;
                state.failed = true;
                false
            }
            _ => {
                state.armed = true;
                false
            }
        }
    }

    pub(super) fn nonblocking_readiness(&self) -> Option<Result<(), i32>> {
        let state = self.listener.as_ref()?;
        Some(if self.closed {
            Err(abi::SERVLET_BODY_ERROR)
        } else if state.armed || self.frames.available() == 0 && !self.frames.at_end() {
            Err(abi::SERVLET_BODY_NOT_READY)
        } else {
            Ok(())
        })
    }
}

impl Exchange {
    fn end_async_io(&mut self) {
        // Buffered writes and their ByteBuffer position updates have completed.
        self.request_body.listener = None;
        self.write_listener = None;
    }

    fn allows_stream_listeners(&self) -> bool {
        self.upgrade.active()
            || self
                .async_cycle
                .as_ref()
                .is_some_and(|cycle| cycle.completion.is_none())
    }

    pub(super) fn arm_async_timeout(&mut self) {
        let Some(cycle) = self.async_cycle.as_mut() else {
            return;
        };
        cycle.deadline = u64::try_from(cycle.timeout_ms)
            .ok()
            .filter(|&timeout| timeout != 0)
            .and_then(|timeout| Instant::now().checked_add(Duration::from_millis(timeout)));
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(abi::MODULE, abi::Import::ServletAsync.name(), action)?;
    linker.func_wrap(abi::MODULE, abi::Import::ServletAsyncListen.name(), listen)?;
    linker.func_wrap(
        abi::MODULE,
        abi::Import::ServletAsyncDispatch.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         id: i64,
         path: Option<GuestArray>|
         -> wasmtime::Result<i32> {
            let path = path.map(|path| string(&mut caller, &path)).transpose()?;
            let Some(cycle) = active(&mut caller, token)
                .and_then(|exchange| exchange.async_cycle.as_mut())
                .filter(|cycle| cycle.id == id && cycle.completion.is_none())
            else {
                return Ok(0);
            };
            let path = path.unwrap_or_else(|| cycle.request_path.relative_uri().to_owned());
            cycle.dispatch(path);
            Ok(1)
        },
    )?;
    Ok(())
}

fn listen(
    mut caller: Caller<'_, Host>,
    token: i64,
    id: i64,
    listener: GuestRef,
    request: GuestRef,
    response: GuestRef,
    supplied: i32,
) -> wasmtime::Result<i32> {
    let Some(listener) = listener else {
        return Ok(0);
    };
    if !active(&mut caller, token).is_some_and(|exchange| {
        exchange.can_start_async
            && exchange
                .async_cycle
                .as_ref()
                .is_some_and(|cycle| cycle.id == id)
    }) {
        return Ok(0);
    }
    let listener = listener.to_owned_rooted(&mut caller)?;
    let supplied = if supplied != 0 {
        Some([
            request
                .map(|request| request.to_owned_rooted(&mut caller))
                .transpose()?,
            response
                .map(|response| response.to_owned_rooted(&mut caller))
                .transpose()?,
        ])
    } else {
        None
    };
    if let Some(cycle) = active(&mut caller, token).and_then(|e| e.async_cycle.as_mut()) {
        cycle.listeners.push(Listener { listener, supplied });
        return Ok(1);
    }
    Ok(0)
}

fn action(
    mut caller: Caller<'_, Host>,
    token: i64,
    id: i64,
    operation: i32,
    value: i64,
    argument: GuestRef,
) -> wasmtime::Result<i64> {
    if operation == abi::ASYNC_DISPATCH_TARGET {
        return dispatch_target(&mut caller, token, id, argument);
    }
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(0);
    };
    match operation {
        abi::ASYNC_SUPPORTED => return Ok(i64::from(exchange.async_allowed)),
        abi::ASYNC_STARTED => {
            return Ok(i64::from(exchange.async_cycle.as_ref().is_some_and(
                |cycle| exchange.can_start_async || cycle.completion.is_none(),
            )));
        }
        abi::ASYNC_HAS_CONTEXT => return Ok(i64::from(exchange.async_cycle.is_some())),
        abi::ASYNC_ABORT => {
            exchange.async_cycle = None;
            return Ok(1);
        }
        abi::ASYNC_FAILURE => {
            let Some(cycle) = exchange.async_cycle.as_mut() else {
                return Ok(0);
            };
            let attribute = value == 1;
            if attribute && matches!(cycle.completion, Some(Completion::Complete)) {
                return Ok(0);
            }
            let Some(failure) = argument else {
                return Ok(0);
            };
            let failure = failure.to_owned_rooted(&mut caller)?;
            let failure = if attribute {
                InitialFailure::Attribute(failure)
            } else {
                InitialFailure::Dispatch(failure)
            };
            if let Some(cycle) = active(&mut caller, token).and_then(|e| e.async_cycle.as_mut()) {
                cycle.failure = Some(failure);
                return Ok(1);
            }
            return Ok(0);
        }
        abi::ASYNC_START => {
            if !exchange.async_allowed
                || !exchange.can_start_async
                || exchange.async_cycle.is_some()
                || exchange.upgrade.selected()
                || exchange.closed
            {
                return Ok(0);
            }
            let Some(id) = exchange.async_generation.checked_add(1) else {
                return Ok(0);
            };
            exchange.async_generation = id;
            let (request_path, request_servlet, parameters) =
                if value == abi::ASYNC_START_ORIGINAL_REQUEST {
                    let path = exchange
                        .async_original
                        .as_ref()
                        .or_else(|| exchange.original_path());
                    (
                        path.unwrap_or(&exchange.view).clone(),
                        exchange.original_servlet,
                        exchange.parameters_state.view().clone(),
                    )
                } else {
                    // The old start selector also used the request at the point of the call.
                    (
                        exchange.view.clone(),
                        exchange.role_servlet(),
                        exchange.parameter_view().clone(),
                    )
                };
            exchange.async_cycle = Some(Box::new(Cycle::new(id, request_path, request_servlet, parameters)));
            return Ok(id);
        }
        abi::ASYNC_READ_LISTENER => {
            if exchange.request_body.listener.is_some() || !exchange.allows_stream_listeners() {
                return Ok(0);
            }
            let Some(listener) = argument else {
                return Ok(0);
            };
            let listener = listener.to_owned_rooted(&mut caller)?;
            let Some(exchange) = active(&mut caller, token) else {
                return Ok(0);
            };
            let body = &mut exchange.request_body;
            body.listener = Some(ReadRegistration {
                listener,
                armed: true,
                finished: body.end_notified,
                failed: false,
            });
            return Ok(1);
        }
        abi::ASYNC_WRITE_READY => return Ok(i64::from(exchange.output_ready())),
        abi::ASYNC_WRITE_LISTENER => {
            if exchange.write_listener.is_some()
                || exchange.closed
                || !exchange.allows_stream_listeners()
            {
                return Ok(0);
            }
            let Some(listener) = argument else {
                return Ok(0);
            };
            let listener = listener.to_owned_rooted(&mut caller)?;
            let Some(exchange) = active(&mut caller, token) else {
                return Ok(0);
            };
            exchange.write_listener = Some(WriteRegistration::new(listener));
            return Ok(1);
        }
        _ => {}
    }
    let Some(cycle) = exchange.async_cycle.as_mut().filter(|cycle| cycle.id == id) else {
        return Ok(0);
    };
    match operation {
        abi::ASYNC_VALID => Ok(i64::from(
            value != abi::ASYNC_VALIDATE_REQUEST_RESPONSE || !cycle.dispatch_accepted,
        )),
        abi::ASYNC_DISPATCH_READY => Ok(i64::from(cycle.completion.is_none())),
        abi::ASYNC_GET_TIMEOUT => Ok(cycle.timeout_ms),
        _ if cycle.completion.is_some() => Ok(0),
        abi::ASYNC_SET_TIMEOUT if exchange.can_start_async => {
            cycle.timeout_ms = value;
            Ok(1)
        }
        abi::ASYNC_COMPLETE => {
            cycle.completion = Some(Completion::Complete);
            Ok(1)
        }
        abi::ASYNC_ATTACH => {
            let Some(context) = argument else {
                return Ok(0);
            };
            let context = context.to_owned_rooted(&mut caller)?;
            let Some(exchange) = active(&mut caller, token) else {
                return Ok(0);
            };
            let Some(cycle) = exchange.async_cycle.as_mut() else {
                return Ok(0);
            };
            cycle.context = Some(context.clone());
            let listeners = exchange
                .async_dispatch_cycle
                .as_mut()
                .map(|cycle| std::mem::take(&mut cycle.listeners))
                .unwrap_or_default();
            if !listeners.is_empty()
                && let Some(function) = caller
                    .get_export(abi::SERVLET_ASYNC_NOTIFY)
                    .and_then(wasmtime::Extern::into_func)
            {
                let callback = function.typed(&caller)?;
                notify(
                    &mut caller,
                    &callback,
                    &listeners,
                    &context,
                    abi::ASYNC_ON_START,
                    None,
                );
            }
            Ok(1)
        }
        abi::ASYNC_QUEUE => {
            let Some(argument) = argument else {
                return Ok(0);
            };
            let rooted = argument.to_owned_rooted(&mut caller)?;
            let Some(cycle) = active(&mut caller, token).and_then(|e| e.async_cycle.as_mut()) else {
                return Ok(0);
            };
            cycle.tasks.push_back(rooted);
            Ok(1)
        }
        _ => Ok(0),
    }
}

fn dispatch_target(
    caller: &mut Caller<'_, Host>,
    token: i64,
    id: i64,
    argument: GuestRef,
) -> wasmtime::Result<i64> {
    let path = argument
        .map(|argument| {
            let path = argument.to_anyref().unwrap_rooted_array(&mut *caller)?;
            string(caller, &path)
        })
        .transpose()?;
    let Some(cycle) = active(caller, token)
        .and_then(|exchange| exchange.async_cycle.as_mut())
        .filter(|cycle| cycle.id == id && cycle.completion.is_none())
    else {
        return Ok(0);
    };
    if path.as_ref().is_some_and(|path| !path.starts_with('/')) {
        return Ok(abi::ASYNC_DISPATCH_INVALID_PATH);
    }
    let path = path.unwrap_or_else(|| cycle.request_path.relative_uri().to_owned());
    let mapped = match servlet_path::canonical_checked(&path) {
        Ok(mapped) => mapped,
        Err(InvalidTarget::MalformedEscape) => return Ok(abi::ASYNC_DISPATCH_INVALID_PATH),
        Err(InvalidTarget::Unavailable) => return Ok(abi::ASYNC_DISPATCH_NO_TARGET),
    };
    if caller.data().routing.select(&mapped, abi::DISPATCH_ASYNC).is_none() {
        return Ok(abi::ASYNC_DISPATCH_NO_TARGET);
    }
    let Some(cycle) = active(caller, token).and_then(|e| e.async_cycle.as_mut()) else {
        return Ok(0);
    };
    cycle.dispatch(path);
    Ok(1)
}
