//! SwingWorker separates executor work from event dispatch. The embedding
//! runtime supplies the executor and drains queued callbacks on its EDT.
use std::{
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateValue {
    Pending,
    Started,
    Done,
}
#[derive(Debug, PartialEq, Eq)]
pub enum WorkerEvent<V> {
    State(StateValue, StateValue),
    Process(Vec<V>),
    Progress(i32, i32),
    Done,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerError {
    Cancelled,
    Timeout,
    Failed,
}
struct Shared<T, V> {
    state: StateValue,
    progress: i32,
    cancelled: bool,
    interrupt: bool,
    result: Option<Result<Arc<T>, WorkerError>>,
    queue: Vec<WorkerEvent<V>>,
    notify: Option<Arc<dyn Fn() + Send + Sync>>,
}
pub struct SwingWorker<T, V> {
    inner: Arc<(Mutex<Shared<T, V>>, Condvar)>,
}
impl<T, V> Clone for SwingWorker<T, V> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}
impl<T, V> Default for SwingWorker<T, V> {
    fn default() -> Self {
        Self {
            inner: Arc::new((
                Mutex::new(Shared {
                    state: StateValue::Pending,
                    progress: 0,
                    cancelled: false,
                    interrupt: false,
                    result: None,
                    queue: vec![],
                    notify: None,
                }),
                Condvar::new(),
            )),
        }
    }
}
impl<T, V> SwingWorker<T, V> {
    fn lock(&self) -> std::sync::MutexGuard<'_, Shared<T, V>> {
        self.inner.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn request_dispatch(s: std::sync::MutexGuard<'_, Shared<T, V>>, first: bool) {
        if first && let Some(notify) = s.notify.clone() {
            drop(s);
            notify();
        }
    }
    pub fn state(&self) -> StateValue {
        let s = self.lock();
        if s.result.is_some() {
            StateValue::Done
        } else {
            s.state
        }
    }
    pub fn is_done(&self) -> bool {
        self.lock().result.is_some()
    }
    pub fn is_cancelled(&self) -> bool {
        self.lock().cancelled
    }
    pub fn interrupt_requested(&self) -> bool {
        self.lock().interrupt
    }
    pub fn progress(&self) -> i32 {
        self.lock().progress
    }
    pub fn set_progress(&self, value: i32) -> bool {
        if !(0..=100).contains(&value) {
            return false;
        }
        let mut s = self.lock();
        if value == s.progress {
            return true;
        }
        let old = std::mem::replace(&mut s.progress, value);
        for item in &mut s.queue {
            if let WorkerEvent::Progress(_, current) = item {
                *current = value;
                return true;
            }
        }
        let first = s.queue.is_empty();
        s.queue.push(WorkerEvent::Progress(old, value));
        Self::request_dispatch(s, first);
        true
    }
    pub fn publish(&self, mut chunks: Vec<V>) {
        let mut s = self.lock();
        for item in &mut s.queue {
            if let WorkerEvent::Process(buffer) = item {
                buffer.append(&mut chunks);
                return;
            }
        }
        let first = s.queue.is_empty();
        s.queue.push(WorkerEvent::Process(chunks));
        Self::request_dispatch(s, first);
    }
    pub fn dispatch(&self, mut listener: impl FnMut(WorkerEvent<V>)) {
        let events = std::mem::take(&mut self.lock().queue);
        for event in events {
            if matches!(&event,WorkerEvent::Progress(a,b) if a==b) {
                continue;
            }
            listener(event)
        }
    }
    pub fn cancel(&self, interrupt: bool) -> bool {
        let mut s = self.lock();
        if s.result.is_some() {
            return false;
        }
        s.cancelled = true;
        s.interrupt = interrupt && s.state == StateValue::Started;
        s.result = Some(Err(WorkerError::Cancelled));
        self.inner.1.notify_all();
        true
    }
    pub fn run(&self, task: impl FnOnce(&Self) -> Result<T, WorkerError>) -> bool {
        use StateValue::*;
        {
            let mut s = self.lock();
            if s.state != Pending || s.cancelled {
                return false;
            }
            s.state = Started;
            let first = s.queue.is_empty();
            s.queue.push(WorkerEvent::State(Pending, Started));
            Self::request_dispatch(s, first);
        }
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(self)))
            .unwrap_or(Err(WorkerError::Failed));
        let mut s = self.lock();
        if !s.cancelled {
            s.result = Some(value.map(Arc::new))
        }
        let first = s.queue.is_empty();
        s.queue.push(WorkerEvent::Done);
        s.state = Done;
        s.queue.push(WorkerEvent::State(Started, Done));
        self.inner.1.notify_all();
        Self::request_dispatch(s, first);
        true
    }
    pub fn get(&self, timeout: Option<Duration>) -> Result<Arc<T>, WorkerError> {
        let s = self.lock();
        let pending = |v: &mut Shared<T, V>| v.result.is_none();
        let s = if let Some(limit) = timeout {
            self.inner
                .1
                .wait_timeout_while(s, limit, pending)
                .unwrap_or_else(|e| e.into_inner())
                .0
        } else {
            self.inner
                .1
                .wait_while(s, pending)
                .unwrap_or_else(|e| e.into_inner())
        };
        s.result.clone().unwrap_or(Err(WorkerError::Timeout))
    }
}
impl<T: Send + Sync + 'static, V: Send + 'static> SwingWorker<T, V> {
    pub fn execute(
        &self,
        submit: impl FnOnce(Box<dyn FnOnce() + Send>),
        task: impl FnOnce(&Self) -> Result<T, WorkerError> + Send + 'static,
    ) {
        let worker = self.clone();
        submit(Box::new(move || {
            worker.run(task);
        }))
    }
}

impl<T: Send + Sync + 'static, V: Send + 'static> SwingWorker<T, V> {
    /// Deliver callbacks in batches on the host dispatch thread. Avoid
    /// scheduling extra wakeups until the current batch has been taken.
    pub fn dispatch_on(
        &self,
        poster: crate::dispatch::EventPoster,
        listener: impl Fn(&crate::internal::SwingContext, WorkerEvent<V>) + Send + Sync + 'static,
    ) {
        let weak = Arc::downgrade(&self.inner);
        let listener = Arc::new(listener);
        let mut s = self.lock();
        s.notify = Some(Arc::new(move || {
            if let Some(inner) = weak.upgrade() {
                let listener = listener.clone();
                let _ = poster
                    .invoke_later(move |ctx| Self { inner }.dispatch(|event| listener(ctx, event)));
            }
        }));
        let pending = !s.queue.is_empty();
        Self::request_dispatch(s, pending);
    }
}
