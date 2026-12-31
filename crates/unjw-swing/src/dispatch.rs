//! AWT event dispatch boundary. The host owns the dispatch thread and wakes
//! its public event queue after posting. Component references stay on that thread.
use crate::{internal::SwingContext, utilities::SwingUtilities};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, ThreadId},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvocationError {
    DispatchThread,
    Closed,
    TaskPanicked,
}

type LocalTask = Box<dyn FnOnce(&SwingContext)>;
enum Invocation {
    Local(u64),
    Remote(Box<dyn FnOnce(&SwingContext) + Send>),
}
#[derive(Clone)]
pub struct EventPoster {
    owner: ThreadId,
    sender: Sender<Invocation>,
    wake: Arc<dyn Fn() + Send + Sync>,
}
impl EventPoster {
    pub fn is_event_dispatch_thread(&self) -> bool {
        self.owner == thread::current().id()
    }
    fn post(&self, task: Invocation) -> Result<(), InvocationError> {
        self.sender
            .send(task)
            .map_err(|_| InvocationError::Closed)?;
        (self.wake)();
        Ok(())
    }
    pub fn invoke_later(
        &self,
        task: impl FnOnce(&SwingContext) + Send + 'static,
    ) -> Result<(), InvocationError> {
        self.post(Invocation::Remote(Box::new(task)))
    }
    pub fn invoke_and_wait<R: Send + 'static>(
        &self,
        task: impl FnOnce(&SwingContext) -> R + Send + 'static,
    ) -> Result<R, InvocationError> {
        if self.is_event_dispatch_thread() {
            return Err(InvocationError::DispatchThread);
        }
        let (send, recv) = mpsc::sync_channel(1);
        self.invoke_later(move |ctx| {
            let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(ctx)))
                .map_err(|_| InvocationError::TaskPanicked);
            let _ = send.send(value);
        })?;
        recv.recv().map_err(|_| InvocationError::Closed)?
    }
}

pub struct EventQueue {
    origin: Instant,
    timers: RefCell<crate::timer::TimerQueue>,
    modal: RefCell<Vec<(usize, usize)>>,
    receiver: Receiver<Invocation>,
    poster: EventPoster,
    next: Cell<u64>,
    local: RefCell<HashMap<u64, LocalTask>>,
    pub context: SwingContext,
}
impl Default for EventQueue {
    fn default() -> Self {
        Self::new(|| {})
    }
}
impl EventQueue {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            origin: Instant::now(),
            timers: Default::default(),
            modal: Default::default(),
            receiver,
            poster: EventPoster {
                owner: thread::current().id(),
                sender,
                wake: Arc::new(wake),
            },
            next: Cell::new(0),
            local: Default::default(),
            context: Default::default(),
        }
    }
    /// Check the source of a key, pointer or wheel event before routing it.
    /// A nested modal frame supersedes the previous one on its desktop.
    pub fn accepts_input(&self, tree: &SwingUtilities, source: usize) -> bool {
        for &(desktop, frame) in self.modal.borrow().iter().rev() {
            if tree.is_descending_from(source, desktop) {
                return tree.is_descending_from(source, frame);
            }
        }
        true
    }
    pub(crate) fn modal_loop(&self, desktop: usize, frame: usize, showing: impl Fn() -> bool) {
        struct Scope<'a>(&'a EventQueue);
        impl Drop for Scope<'_> {
            fn drop(&mut self) {
                self.0.modal.borrow_mut().pop();
            }
        }
        self.modal.borrow_mut().push((desktop, frame));
        let _scope = Scope(self);
        while showing() {
            self.dispatch_next(Duration::MAX);
        }
    }
    pub fn poster(&self) -> EventPoster {
        self.poster.clone()
    }
    pub fn invoke_later(&self, task: impl FnOnce(&SwingContext) + 'static) {
        let key = self.next.get();
        self.next.set(key.wrapping_add(1));
        self.local.borrow_mut().insert(key, Box::new(task));
        // This queue still owns the receiver, so posting cannot disconnect.
        self.poster
            .post(Invocation::Local(key))
            .expect("live Swing queue")
    }
    fn dispatch(&self, invocation: Invocation) {
        match invocation {
            Invocation::Remote(task) => task(&self.context),
            Invocation::Local(key) => {
                let task = self.local.borrow_mut().remove(&key);
                if let Some(task) = task {
                    task(&self.context)
                }
            }
        }
    }
    fn elapsed_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }
    pub fn start_timer(&self, timer: &Rc<crate::timer::Timer>) {
        timer.start(&mut self.timers.borrow_mut(), self.elapsed_ms());
        (self.poster.wake)()
    }
    pub fn stop_timer(&self, timer: &crate::timer::Timer) {
        timer.stop(&mut self.timers.borrow_mut())
    }
    pub fn restart_timer(&self, timer: &Rc<crate::timer::Timer>) {
        self.stop_timer(timer);
        self.start_timer(timer)
    }
    pub fn timer_wait(&self) -> Option<Duration> {
        self.timers
            .borrow()
            .next_wakeup()
            .map(|t| Duration::from_millis(t.saturating_sub(self.elapsed_ms())))
    }
    fn post_due_timers(&self) {
        let now = self.elapsed_ms();
        let mut timers = self.timers.borrow_mut();
        if timers.next_wakeup().is_some_and(|t| t <= now) {
            timers.expire(now);
            let when = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            timers.post_pending(self, when)
        }
    }
    pub fn dispatch_next(&self, timeout: Duration) -> bool {
        let start = Instant::now();
        loop {
            self.post_due_timers();
            let remaining = timeout.saturating_sub(start.elapsed());
            let wait = self.timer_wait().unwrap_or(remaining).min(remaining);
            if let Ok(task) = self.receiver.recv_timeout(wait) {
                self.dispatch(task);
                return true;
            }
            if start.elapsed() >= timeout {
                self.post_due_timers();
                if let Ok(task) = self.receiver.try_recv() {
                    self.dispatch(task);
                    return true;
                }
                return false;
            }
        }
    }
    pub fn dispatch_pending(&self, limit: usize) -> usize {
        self.post_due_timers();
        let mut count = 0;
        for task in self.receiver.try_iter().take(limit) {
            self.dispatch(task);
            count += 1
        }
        count
    }
}
impl SwingUtilities {
    pub fn is_event_dispatch_thread(poster: &EventPoster) -> bool {
        poster.is_event_dispatch_thread()
    }
    pub fn invoke_later(queue: &EventQueue, task: impl FnOnce(&SwingContext) + 'static) {
        queue.invoke_later(task)
    }
    pub fn invoke_and_wait<R: Send + 'static>(
        poster: &EventPoster,
        task: impl FnOnce(&SwingContext) -> R + Send + 'static,
    ) -> Result<R, InvocationError> {
        poster.invoke_and_wait(task)
    }
}

impl EventQueue {
    /// Submit work to the embedding runtime. Only the work and its result
    /// cross threads, so the completion handler may hold Swing references.
    pub fn submit<R: Send + 'static>(
        &self,
        submit: impl FnOnce(Box<dyn FnOnce() + Send>),
        work: impl FnOnce() -> R + Send + 'static,
        finished: impl FnOnce(Result<R, InvocationError>) + 'static,
    ) {
        let key = self.next.get();
        self.next.set(key.wrapping_add(1));
        let (send, recv) = mpsc::sync_channel(1);
        self.local.borrow_mut().insert(
            key,
            Box::new(move |_| finished(recv.try_recv().unwrap_or(Err(InvocationError::Closed)))),
        );
        let poster = self.poster();
        // A rejected task must also release its local completion handler.
        struct Completion(EventPoster, u64);
        impl Drop for Completion {
            fn drop(&mut self) {
                let _ = self.0.post(Invocation::Local(self.1));
            }
        }
        let completion = Completion(poster, key);
        submit(Box::new(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
                .map_err(|_| InvocationError::TaskPanicked);
            let _ = send.send(result);
            drop(completion);
        }));
    }
}
