//! Nonblocking HTTP transfers that keep WasmGC values on the calling store.

use crate::runtime_cli::MutexExt;
pub(in crate::runtime_cli::archive) mod push;
use crate::runtime_cli::archive::object::Payload as _;

use std::{
    collections::HashMap,
    future::pending,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use unjw::wasm::archive_runtime::{self as abi, Import, http_layout};
use tokio::{
    sync::Notify,
    task::{AbortHandle, JoinHandle},
};
use wasmtime::{
    AsContextMut, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val, bail, error::Context,
};
use wasmtime_wasi::runtime;
use wasmtime_wasi_http::Error;

use crate::runtime_cli::http_tls::{Pool, expect};

use super::super::{Runtime, stages};
use super::{
    GuestArray, RequestData, RequestLayout, TransferError, TransferOptions, TransferResult,
    client_release, client_version, cookies, decode_policy, finish_transfer, handshake,
    incoming::{IncomingBody, IncomingTransport},
    interim,
    local_address::SocketOptions,
    redirect, request_headers,
    response::Publisher,
    tls_settings, transfer, upload,
};

pub(super) enum Completion {
    Transfer(TransferResult),
    Closed,
    Aborted,
}

#[derive(Default)]
pub(super) struct ClientTasks {
    jobs: Mutex<Jobs>,
    idle: Notify,
    pub(super) https: Pool,
    pub(super) cleartext: super::cleartext::Pool,
    pub(super) authentication: super::authentication::Cache,
    pub(super) proxy_authentication: super::authentication::Cache,
}

#[derive(Default)]
struct Jobs {
    next: u64,
    active: HashMap<u64, Work>,
    cancelled: bool,
    shutdown: bool,
}

#[derive(Clone)]
enum Work {
    Task(AbortHandle, Option<Weak<Delivery>>),
    Body(Weak<IncomingBody>),
    Publisher(Weak<Publisher>),
}

pub(super) struct BodyRegistration {
    client: Arc<ClientTasks>,
    id: u64,
}

struct Active {
    client: Weak<ClientTasks>,
    id: u64,
}

struct Ready {
    completed: Arc<AtomicBool>,
    wake_stages: Arc<Notify>,
}

struct Delivery(Mutex<Option<Arc<Active>>>);

impl Delivery {
    fn release(&self) {
        self.0.lock_unpoisoned().take();
    }
}

pub(super) struct HttpTask {
    pushes: Option<Arc<push::Dispatch>>,
    job: Mutex<Option<Job>>,
    interrupted: AtomicBool,
    exchange: Option<expect::Exchange>,
    mode: i32,
    client: Arc<ClientTasks>,
    completed: Arc<AtomicBool>,
    activation: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    delivery: Option<Arc<Delivery>>,
    upload: Option<Arc<upload::Source>>,
    tls_callbacks: Option<Arc<handshake::Source>>,
    cookies: Option<Arc<cookies::Source>>,
}

enum Job {
    Transfer(JoinHandle<TransferResult>),
    Closed,
}

impl ClientTasks {
    fn schedule(
        self: &Arc<Self>,
        mode: i32,
        wake_stages: Arc<Notify>,
        executor: bool,
        work: impl Future<Output = TransferResult> + Send + 'static,
    ) -> Result<HttpTask> {
        let mut jobs = self.jobs.lock_unpoisoned();
        let completed = Arc::new(AtomicBool::new(jobs.shutdown));
        let (job, delivery) = if jobs.shutdown {
            (Job::Closed, None)
        } else {
            let id = jobs.reserve().context("too many HTTP client tasks")?;
            let active = Arc::new(Active {
                client: Arc::downgrade(self),
                id,
            });
            let delivery =
                executor.then(|| Arc::new(Delivery(Mutex::new(Some(Arc::clone(&active))))));
            let ready = Ready {
                completed: Arc::clone(&completed),
                wake_stages,
            };
            // Install the record before the worker can remove it, even if the
            // worker is aborted before it first polls the transfer.
            let job = runtime::with_ambient_tokio_runtime(|| {
                tokio::spawn(async move {
                    let _ready = ready;
                    let _active = active;
                    work.await
                })
            });
            jobs.active.insert(
                id,
                Work::Task(job.abort_handle(), delivery.as_ref().map(Arc::downgrade)),
            );
            (Job::Transfer(job), delivery)
        };
        Ok(HttpTask {
            pushes: None,
            job: Mutex::new(Some(job)),
            interrupted: AtomicBool::new(false),
            exchange: None,
            mode,
            client: Arc::clone(self),
            completed,
            activation: Mutex::new(None),
            delivery,
            upload: None,
            tls_callbacks: None,
            cookies: None,
        })
    }

    pub(super) fn stream(
        self: &Arc<Self>,
        transport: IncomingTransport,
    ) -> std::result::Result<Arc<IncomingBody>, Error> {
        let mut jobs = self.jobs.lock_unpoisoned();
        if jobs.cancelled {
            return Err(Error::HttpProtocolError);
        }
        if transport.at_end() {
            return Ok(Arc::new(IncomingBody::empty()));
        }
        let id = jobs.reserve().ok_or(Error::HttpProtocolError)?;
        let registration = BodyRegistration {
            client: Arc::clone(self),
            id,
        };
        let body = Arc::new(IncomingBody::open(transport, registration));
        jobs.active.insert(id, Work::Body(Arc::downgrade(&body)));
        Ok(body)
    }

    pub(super) fn publisher(
        self: &Arc<Self>,
        transport: IncomingTransport,
    ) -> std::result::Result<Arc<Publisher>, Error> {
        let mut jobs = self.jobs.lock_unpoisoned();
        if jobs.cancelled {
            return Err(Error::HttpProtocolError);
        }
        if transport.at_end() {
            return Ok(Arc::new(Publisher::empty()));
        }
        let id = jobs.reserve().ok_or(Error::HttpProtocolError)?;
        let registration = BodyRegistration {
            client: Arc::clone(self),
            id,
        };
        let body = Arc::new(Publisher::open(transport, registration));
        jobs.active
            .insert(id, Work::Publisher(Arc::downgrade(&body)));
        Ok(body)
    }

    fn cancel(&self) {
        let active: Vec<_> = {
            let mut jobs = self.jobs.lock_unpoisoned();
            if jobs.cancelled {
                return;
            }
            jobs.shutdown = true;
            jobs.cancelled = true;
            if jobs.active.is_empty() {
                self.idle.notify_waiters();
            }
            jobs.active.values().cloned().collect()
        };
        for work in active {
            match work {
                Work::Task(job, delivery) => {
                    job.abort();
                    if let Some(delivery) = delivery.and_then(|delivery| delivery.upgrade()) {
                        delivery.release();
                    }
                }
                Work::Body(body) => {
                    if let Some(body) = body.upgrade() {
                        body.close();
                    }
                }
                Work::Publisher(body) => {
                    if let Some(body) = body.upgrade() {
                        body.abort();
                    }
                }
            }
        }
        self.clear_connections();
    }

    fn shutdown(&self) {
        let mut jobs = self.jobs.lock_unpoisoned();
        jobs.shutdown = true;
        if jobs.active.is_empty() {
            self.clear_connections();
            self.idle.notify_waiters();
        }
    }

    fn finished(&self, id: u64) {
        let mut jobs = self.jobs.lock_unpoisoned();
        jobs.active.remove(&id);
        if jobs.active.is_empty() {
            if jobs.shutdown {
                self.clear_connections();
            }
            self.idle.notify_waiters();
        }
    }

    fn terminated(&self) -> bool {
        let jobs = self.jobs.lock_unpoisoned();
        jobs.shutdown && jobs.active.is_empty()
    }

    fn cancelled(&self) -> bool {
        self.jobs.lock_unpoisoned().cancelled
    }

    fn clear_connections(&self) {
        self.https.clear();
        self.cleartext.clear();
    }

    #[cfg(test)]
    fn idle(&self) -> bool {
        self.jobs
            .lock_unpoisoned()
            .active
            .is_empty()
    }

    #[cfg(test)]
    async fn await_idle(&self) {
        loop {
            let notified = self.idle.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.idle() {
                return;
            }
            notified.await;
        }
    }
}

impl Jobs {
    fn reserve(&mut self) -> Option<u64> {
        let id = self.next;
        self.next = id.checked_add(1)?;
        Some(id)
    }
}

impl Drop for BodyRegistration {
    fn drop(&mut self) {
        self.client.finished(self.id);
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        if let Some(client) = self.client.upgrade() {
            client.finished(self.id);
        }
    }
}

impl Drop for Ready {
    fn drop(&mut self) {
        self.completed.store(true, Ordering::Release);
        self.wake_stages.notify_waiters();
    }
}

impl Drop for ClientTasks {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl HttpTask {
    pub(super) fn drive_transfer<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        runtime: fn(&mut T) -> &mut Runtime,
    ) -> Result<Completion> {
        let signal = Arc::clone(&runtime(caller.data_mut()).stages.ready);
        stages::pump_until(caller, runtime, -1, &signal, || {
            self.completed.load(Ordering::Acquire)
        })?;
        self.poll(-1)?.context("missing HTTP upload result")
    }

    pub(super) fn tls_failure<T>(
        &self,
        caller: &mut Caller<'_, T>,
        runtime: fn(&mut T) -> &mut Runtime,
    ) -> Option<Rooted<StructRef>> {
        handshake::failure(caller, runtime, self.tls_callbacks.as_deref()?)
    }

    pub(super) fn request_callback_failure<T>(
        &self,
        caller: &mut Caller<'_, T>,
        runtime: fn(&mut T) -> &mut Runtime,
    ) -> Option<Rooted<StructRef>> {
        cookies::failure(caller, runtime, self.cookies.as_deref()?)
    }

    fn poll(&self, wait: i64) -> Result<Option<Completion>> {
        let mut state = self.job.lock_unpoisoned();
        let Job::Transfer(job) = state
            .as_mut()
            .context("HTTP task result already consumed")?
        else {
            state.take();
            return Ok(Some(Completion::Closed));
        };
        if wait == 0 && !job.is_finished() {
            return Ok(None);
        }
        let result = if let Some(pushes) = &self.pushes {
            runtime::in_tokio(async {
                tokio::select! {
                    result = wait_for(job,wait) => result,
                    _ = pushes.ready.notified() => None,
                }
            })
        } else {
            runtime::in_tokio(wait_for(job, wait))
        };
        Ok(result.map(|result| {
            state.take();
            match result {
                Err(error) if error.is_cancelled() && self.client.cancelled() => {
                    Completion::Aborted
                }
                Ok(result) => Completion::Transfer(result),
                Err(_) => Completion::Transfer(Err(Error::HttpProtocolError.into())),
            }
        }))
    }

    // A dependent stage may interrupt the exchange while its source
    // remains pending. Deliver the result through the source's executor.
    fn interrupt(&self) {
        self.interrupted.store(true, Ordering::Release);
        if self
            .activation
            .lock_unpoisoned()
            .is_none()
        {
            self.abort_transfer();
        }
    }

    fn abort_transfer(&self) {
        if let Some(Job::Transfer(job)) = self.job.lock_unpoisoned().as_ref() {
            job.abort();
        }
    }

    fn release(&self, interrupt: bool) {
        // cancel(false) detaches the result. A queued executor still owns
        // admission and can run the request after the future is cancelled.
        if interrupt {
            self.activation
                .lock_unpoisoned()
                .take();
        }
        if let Some(Job::Transfer(job)) = self.job.lock_unpoisoned().take()
            && interrupt
        {
            job.abort();
        }
        if let Some(delivery) = &self.delivery {
            delivery.release();
        }
    }

    fn activate(&self) {
        if let Some(admit) = self
            .activation
            .lock_unpoisoned()
            .take()
        {
            if self.interrupted.load(Ordering::Acquire) {
                self.abort_transfer();
            } else {
                let _ = admit.send(());
            }
        }
    }
}

impl Drop for HttpTask {
    fn drop(&mut self) {
        self.release(true);
    }
}

pub(in crate::runtime_cli::archive) fn link_pending<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PollHttp.name(),
        move |caller: Caller<'_, T>, task, original, response, bytes, wait| {
            poll(caller, task, original, response, bytes, wait, runtime)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpReceiving.name(),
        |caller: Caller<'_, T>, task: Option<Rooted<ExternRef>>| -> Result<i32> {
            let Some(task) = task else { return Ok(0) };
            let task = host_data::<HttpTask, T>(&caller, &task)?;
            Ok(i32::from(
                task.exchange
                    .as_ref()
                    .is_some_and(expect::Exchange::started)
                    && !task.completed.load(Ordering::Acquire),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::InterruptHttp.name(),
        |caller: Caller<'_, T>, task: Option<Rooted<ExternRef>>| -> Result<()> {
            if let Some(task) = task {
                host_data::<HttpTask, T>(&caller, &task)?.interrupt();
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ReleaseHttp.name(),
        |caller: Caller<'_, T>, task: Option<Rooted<ExternRef>>, interrupt: i32| -> Result<()> {
            if let Some(task) = task {
                host_data::<HttpTask, T>(&caller, &task)?.release(interrupt != 0);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpTaskAborted.name(),
        |caller: Caller<'_, T>, task: Option<Rooted<ExternRef>>| -> Result<i32> {
            let Some(task) = task else {
                return Ok(0);
            };
            Ok(i32::from(
                host_data::<HttpTask, T>(&caller, &task)?.client.cancelled(),
            ))
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PrepareHttp.name(),
        move |caller: Caller<'_, T>,
              client: Rooted<StructRef>,
              original: Rooted<StructRef>,
              mode: i32,
              request_timeout: i64,
              connect_timeout: i64,
              policy: i32,
              scheduling: i32| {
            start(
                caller,
                client,
                original,
                mode,
                request_timeout,
                connect_timeout,
                policy,
                scheduling,
                None,
                runtime,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PrepareHttpPush.name(),
        move |caller: Caller<'_, T>,
              client,
              original,
              mode,
              request_timeout,
              connect_timeout,
              policy,
              scheduling,
              handler: Option<Rooted<wasmtime::EqRef>>,
              template: Rooted<StructRef>| {
            let pushes = handler.map(|handler| (handler, template));
            start(
                caller,
                client,
                original,
                mode,
                request_timeout,
                connect_timeout,
                policy,
                scheduling,
                pushes,
                runtime,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AcceptHttpPush.name(),
        move |caller: Caller<'_, T>, token, mode| push::accept(caller, token, mode, runtime),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ActivateHttp.name(),
        |caller: Caller<'_, T>, task: Rooted<ExternRef>| -> Result<()> {
            host_data::<HttpTask, T>(&caller, &task)?.activate();
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpClientTasks.name(),
        move |caller: Caller<'_, T>, client, operation, wait| {
            client_tasks(caller, client, operation, wait, runtime)
        },
    )?;
    Ok(())
}

fn start<T>(
    mut caller: Caller<'_, T>,
    client: Rooted<StructRef>,
    original: Rooted<StructRef>,
    mode: i32,
    request_timeout: i64,
    connect_timeout: i64,
    policy: i32,
    scheduling: i32,
    pushes: Option<(Rooted<wasmtime::EqRef>, Rooted<StructRef>)>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<Rooted<ExternRef>> {
    super::check_mode(mode)?;
    let (policy, features) = decode_policy(policy)?;
    let layout = RequestLayout::read(&mut caller, original)?;
    let request = layout.decode(&mut caller, runtime)?;
    let tasks = get_or_create(&mut caller, &client)?;
    let wake_stages = Arc::clone(&runtime(caller.data_mut()).stages.ready);
    let release = client_release(&mut caller, &client)?;
    tasks
        .cleartext
        .http1
        .configure(runtime(caller.data_mut()), release);
    let pushes = pushes
        .map(|(handler, template)| {
            push::Dispatch::new(
                &mut caller,
                handler,
                template,
                original,
                tasks.clone(),
                runtime,
            )
        })
        .transpose()?;
    let options = TransferOptions {
        push: pushes.as_ref().map(|dispatch| dispatch.handler(release)),
        mode,
        release,
        legacy: None,
        request_timeout,
        connect_timeout,
        redirect: policy,
        retry_limit: (features & abi::HTTP_ENFORCE_RETRY_LIMIT != 0)
            .then(|| redirect::retry_limit(runtime(caller.data_mut()), release)),
        retry_connect: super::connect_policy(features, Some(runtime(caller.data_mut()))),
        retry_unprocessed: release >= 25 && features & abi::HTTP_RETRY_UNPROCESSED != 0,
        report_early_upgrade: features & abi::HTTP_REPORT_EARLY_UPGRADE != 0,
        replay: super::Replay::policy(features, Some(runtime(caller.data_mut()))),
        observe_chunk_control: features & abi::HTTP_OBSERVE_CHUNK_CONTROL != 0,
        header_limit: super::header_limit(runtime(caller.data_mut()), release),
        receive_settings: Some(super::h2_receive_settings(
            runtime(caller.data_mut()),
            release,
            pushes.is_some(),
        )),
        interim_limit: (features & abi::HTTP_ENFORCE_INTERIM_LIMIT != 0)
            .then(|| interim::limit(runtime(caller.data_mut()), release))
            .unwrap_or_default(),
        version: client_version(&mut caller, &client)?,
        tls: tls_settings(&mut caller, &client)?,
        socket_options: SocketOptions::read(&mut caller, &client, runtime, release)?,
        user_agent: Some(request_headers::user_agent(
            runtime(caller.data_mut()),
            release,
        )),
        tls_callbacks: handshake::register(&mut caller, client, &layout.address_chars, runtime)?,
        cookies: cookies::register(
            &mut caller,
            client,
            &layout.address_chars,
            &layout.fields,
            runtime,
        )?,
    };
    let mut job = spawn_inner(tasks, wake_stages, request, options, scheduling)?;
    job.pushes = pushes;
    ExternRef::new(&mut caller, job)
}

pub(super) fn spawn(
    tasks: Arc<ClientTasks>,
    wake_stages: Arc<Notify>,
    request: Option<RequestData>,
    options: TransferOptions,
) -> Result<HttpTask> {
    spawn_inner(tasks, wake_stages, request, options, 0)
}

fn spawn_inner(
    tasks: Arc<ClientTasks>,
    wake_stages: Arc<Notify>,
    request: Option<RequestData>,
    options: TransferOptions,
    scheduling: i32,
) -> Result<HttpTask> {
    let upload = request.as_ref().and_then(RequestData::upload);
    let tls_callbacks = options.tls_callbacks.clone();
    let cookies = options.cookies.clone();
    let owner = Arc::clone(&tasks);
    let (activate, admitted) = (scheduling == abi::HTTP_EXECUTOR_DEFERRED)
        .then(tokio::sync::oneshot::channel)
        .unzip();
    let exchange = expect::Exchange::default();
    let progress = exchange.clone();
    let mut job = tasks.schedule(options.mode, wake_stages, scheduling != 0, async move {
        if let Some(admitted) = admitted {
            admitted.await.map_err(|_| Error::HttpProtocolError)?;
        }
        let request = request.ok_or(Error::HttpRequestUriInvalid)?;
        transfer(request, options, Some(&owner), Some(&progress)).await
    })?;
    job.exchange = Some(exchange);
    job.upload = upload;
    job.tls_callbacks = tls_callbacks;
    job.cookies = cookies;
    job.activation = Mutex::new(activate);
    Ok(job)
}

pub(in crate::runtime_cli::archive) fn completion<T>(
    caller: &Caller<'_, T>,
    reference: &Rooted<ExternRef>,
) -> Result<Arc<AtomicBool>> {
    Ok(Arc::clone(
        &host_data::<HttpTask, T>(caller, reference)?.completed,
    ))
}

fn poll<T>(
    mut caller: Caller<'_, T>,
    task: Option<Rooted<ExternRef>>,
    original: Option<Rooted<StructRef>>,
    response: Option<Rooted<StructRef>>,
    bytes: Option<GuestArray>,
    wait: i64,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<(i32, Option<Rooted<StructRef>>)> {
    let Some(task) = task else {
        // An incomplete, manually constructed Java Future has no producer.
        if wait != 0 {
            runtime::in_tokio(wait_for(pending::<()>(), wait));
        }
        return Ok((abi::HTTP_PENDING, None));
    };
    let job = host_data::<HttpTask, T>(&caller, &task)?;
    let mode = job.mode;
    let pushes = job.pushes.clone();
    if pushes
        .as_ref()
        .is_some_and(|p| p.delivering.load(Ordering::Acquire))
    {
        return Ok((abi::HTTP_PENDING, None));
    }
    let result = job.poll(wait)?;
    if result.is_some() && job.interrupted.load(Ordering::Acquire) {
        return Ok((abi::HTTP_REQUEST_CANCELLED, None));
    }
    if pushes.is_some() {
        push::pump(&mut caller.as_context_mut(), runtime)?;
    }
    let Some(result) = result else {
        return Ok((abi::HTTP_PENDING, None));
    };
    let result = match result {
        Completion::Transfer(result) => result,
        Completion::Closed => return Ok((abi::HTTP_CLIENT_CLOSED, None)),
        Completion::Aborted => return Ok((abi::HTTP_CLIENT_ABORTED, None)),
    };
    if result.is_err() {
        let job = host_data::<HttpTask, T>(&caller, &task)?;
        let callbacks = job.tls_callbacks.clone();
        let upload = job.upload.clone();
        let cookies = job.cookies.clone();
        if matches!(result, Err(TransferError::Transport(Error::Tls(_))))
            && let Some(callbacks) = callbacks
            && let Some(failure) = handshake::failure(&mut caller, runtime, &callbacks)
        {
            return Ok((abi::HTTP_TLS_CALLBACK_FAILURE, Some(failure)));
        }
        if let Some(upload) = upload
            && let Some(failure) = upload::failure(&mut caller, runtime, &upload)
        {
            return Ok((abi::HTTP_UPLOAD_FAILURE, Some(failure)));
        }
        if let Some(cookies) = cookies
            && let Some(failure) = cookies::failure(&mut caller, runtime, &cookies)
        {
            return Ok((abi::HTTP_COOKIE_CALLBACK_FAILURE, Some(failure)));
        }
    }
    let layout = RequestLayout::read(
        &mut caller,
        original.context("missing HTTP request layout")?,
    )?;
    finish_transfer(
        &mut caller,
        layout,
        response.context("missing HTTP response layout")?,
        bytes.context("missing HTTP byte array layout")?,
        mode,
        result,
        Some(runtime),
    )
}

fn client_tasks<T: 'static>(
    mut caller: Caller<'_, T>,
    client: Rooted<StructRef>,
    operation: i32,
    wait: i64,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<i32> {
    let tasks = get_or_create(&mut caller, &client)?;
    match operation {
        abi::HTTP_TASKS_SHUTDOWN => {
            tasks.shutdown();
            Ok(1)
        }
        abi::HTTP_TASKS_WAIT | abi::HTTP_TASKS_AWAIT_TERMINATION if wait == 0 => {
            Ok(i32::from(tasks.terminated()))
        }
        abi::HTTP_TASKS_WAIT | abi::HTTP_TASKS_AWAIT_TERMINATION => Ok(i32::from(
            stages::pump_until(&mut caller, runtime, wait, &tasks.idle, || {
                tasks.terminated()
            })?,
        )),
        abi::HTTP_TASKS_CANCEL => {
            tasks.cancel();
            stages::poll_ready(&mut caller, runtime)?;
            Ok(1)
        }
        _ => bail!("invalid HTTP client task operation"),
    }
}

pub(super) fn get_or_create<T>(
    caller: &mut Caller<'_, T>,
    client: &Rooted<StructRef>,
) -> Result<Arc<ClientTasks>> {
    if let Some(tasks) = tasks(caller, client)? {
        return Ok(tasks);
    }
    let tasks = Arc::new(ClientTasks::default());
    let reference = ExternRef::new(&mut *caller, Arc::clone(&tasks))?;
    client.set_payload_field(
        caller,
        http_layout::CLIENT_TASKS as usize,
        Val::ExternRef(Some(reference.into())),
    )?;
    Ok(tasks)
}

fn tasks<T>(
    caller: &mut Caller<'_, T>,
    client: &Rooted<StructRef>,
) -> Result<Option<Arc<ClientTasks>>> {
    let value = client.payload_field(&mut *caller, http_layout::CLIENT_TASKS as usize)?;
    value
        .externref()
        .context("invalid HTTP client tasks field")?
        .map(|reference| {
            let reference = reference.to_rooted(&mut *caller)?;
            Ok(host_data::<Arc<ClientTasks>, T>(caller, &reference)?.clone())
        })
        .transpose()
}

fn host_data<'a, D: 'static, T>(
    caller: &'a Caller<'_, T>,
    reference: &Rooted<ExternRef>,
) -> Result<&'a D> {
    crate::runtime_cli::archive::host_ref::<D, _>(caller, &reference, "invalid HTTP task reference")
}

async fn wait_for<F: Future>(future: F, nanos: i64) -> Option<F::Output> {
    if nanos <= 0 {
        Some(future.await)
    } else {
        tokio::time::timeout(Duration::from_nanos(nanos as u64), future)
            .await
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::{BodyExt, Full};
    use hyper::body::Bytes;

    #[test]
    fn shutdown_now_releases_an_unread_response_body() {
        let transport = || {
            IncomingTransport::new(
                Full::new(Bytes::from_static(b"unread"))
                    .map_err(|never| match never {})
                    .boxed_unsync(),
                Some(runtime::spawn(pending())),
            )
        };
        let tasks = Arc::new(ClientTasks::default());
        let body = tasks.stream(transport()).unwrap();
        assert!(!tasks.idle());
        tasks.cancel();
        assert!(tasks.idle());
        body.close();
        assert!(tasks.stream(transport()).is_err());
    }

    #[test]
    fn timeout_preserves_the_result_and_cancellation_releases_the_client() {
        const WAIT: i64 = 2_000_000_000;
        let tasks = Arc::new(ClientTasks::default());
        let (send, receive) = tokio::sync::oneshot::channel();
        let response = tasks
            .schedule(
                abi::HTTP_DISCARD,
                Arc::new(Notify::new()),
                false,
                async move {
                    receive.await.expect("complete test response");
                    Err(Error::HttpProtocolError.into())
                },
            )
            .unwrap();
        assert!(response.poll(1_000_000).unwrap().is_none());
        assert!(!response.completed.load(Ordering::Acquire));
        assert!(!tasks.idle());
        send.send(()).unwrap();
        assert!(matches!(
            response.poll(WAIT).unwrap(),
            Some(Completion::Transfer(Err(TransferError::Transport(
                Error::HttpProtocolError
            ))))
        ));
        assert!(tasks.idle());
        assert!(response.completed.load(Ordering::Acquire));

        let cancelled = tasks
            .schedule(abi::HTTP_DISCARD, Arc::new(Notify::new()), false, pending())
            .unwrap();
        assert!(!tasks.idle());
        cancelled.release(true);
        assert!(runtime::in_tokio(wait_for(tasks.await_idle(), WAIT)).is_some());
    }

    #[test]
    fn shutdown_rejects_late_host_admission_while_accepted_work_drains() {
        const WAIT: i64 = 2_000_000_000;
        let tasks = Arc::new(ClientTasks::default());
        let (send, receive) = tokio::sync::oneshot::channel();
        let active = tasks
            .schedule(
                abi::HTTP_DISCARD,
                Arc::new(Notify::new()),
                false,
                async move {
                    receive.await.expect("release admitted work");
                    Err(Error::HttpProtocolError.into())
                },
            )
            .unwrap();
        tasks.shutdown();
        tasks.shutdown();
        assert!(!tasks.terminated());

        let rejected = tasks
            .schedule(abi::HTTP_DISCARD, Arc::new(Notify::new()), false, async {
                panic!("work submitted after shutdown must never run");
            })
            .unwrap();
        assert!(rejected.completed.load(Ordering::Acquire));
        assert!(matches!(
            rejected.poll(0).unwrap(),
            Some(Completion::Closed)
        ));

        send.send(()).unwrap();
        assert!(matches!(
            active.poll(WAIT).unwrap(),
            Some(Completion::Transfer(Err(TransferError::Transport(
                Error::HttpProtocolError
            ))))
        ));
        assert!(tasks.terminated());
    }
}
