//! Keep each binary HTTP connection on the event loop that polls its socket.
//! Servlet callbacks and shared Java objects remain on the deployment owner.

use super::local::Pool;
use std::{
    cell::Cell,
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{net::TcpStream, runtime::Handle, sync::oneshot, task::JoinSet};

// A driver runs on a dedicated thread. Observe a continuous backlog,
// ignoring brief notifications and time spent parked between requests.
thread_local! {
    static BACKLOG: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(super) fn delayed(driver: &Handle) -> bool {
    if driver.metrics().global_queue_depth() == 0 {
        BACKLOG.set(None);
        return false;
    }
    let now = Instant::now();
    if let Some(since) = BACKLOG.get() {
        // Limit handoffs to one per quarter millisecond of sustained work.
        if now.duration_since(since) < Duration::from_micros(250) {
            return false;
        }
        BACKLOG.set(None);
        return true;
    }
    BACKLOG.set(Some(now));
    false
}

const ACTIVE: u8 = 0;
const PARKED: u8 = 1;
const RESERVED: u8 = 2;

// Only the listener adds drivers. An unpark racing a transfer cannot make
// the target available again until the submitted task actually starts.
#[derive(Default)]
pub(super) struct Targets(Mutex<Vec<(Handle, Arc<AtomicU8>)>>);

impl Targets {
    pub(super) fn transfer<F>(&self, task: F) -> Result<(), F>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let Ok(drivers) = self.0.try_lock() else {
            return Err(task);
        };
        let Some((handle, state)) = drivers
            .iter()
            .find(|(_, state)| {
                state
                    .compare_exchange(PARKED, RESERVED, Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
            })
            .cloned()
        else {
            return Err(task);
        };
        drop(drivers);
        handle.spawn(async move {
            state.store(ACTIVE, Ordering::Release);
            task.await;
        });
        Ok(())
    }
}

pub(super) struct Drivers {
    limit: usize,
    local: Option<Arc<Pool>>,
    workers: Vec<(Handle, oneshot::Sender<()>)>,
}

impl Drivers {
    pub(super) fn new(cpu_limit: usize, local: Option<Arc<Pool>>) -> Self {
        let cpus = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            limit: cpu_limit.min(cpus).min(super::MAX_QUEUED_REQUESTS),
            local,
            workers: Vec::new(),
        }
    }

    fn select(&mut self) -> Option<Handle> {
        let least = self
            .workers
            .iter()
            .map(|(handle, _)| handle)
            .min_by_key(|handle| handle.metrics().num_alive_tasks())
            .cloned();
        if self.workers.len() >= self.limit
            || least
                .as_ref()
                .is_some_and(|h| h.metrics().num_alive_tasks() == 0)
        {
            return least;
        }

        let mut builder = tokio::runtime::Builder::new_current_thread();
        let state = Arc::new(AtomicU8::new(ACTIVE));
        if let Some(pool) = &self.local {
            let pool = Arc::downgrade(pool);
            let parking = state.clone();
            let waking = state.clone();
            // Let ready sockets run first. Never reserve a lane while
            // waiting for this event loop to become idle.
            // A task may run an entire Java handler. Check socket readiness
            // between tasks even when other connections are already runnable.
            builder.event_interval(1);
            builder.on_thread_park(move || {
                BACKLOG.set(None);
                if parking.load(Ordering::Acquire) == ACTIVE
                    && let Some(pool) = pool.upgrade()
                    && !pool.run_if_idle()
                {
                    parking.store(PARKED, Ordering::Release);
                }
            });
            builder.on_thread_unpark(move || {
                let _ =
                    waking.compare_exchange(PARKED, ACTIVE, Ordering::AcqRel, Ordering::Relaxed);
            });
        }
        let Ok(runtime) = builder.enable_all().build() else {
            return least;
        };
        // The listener drains its JoinSet before dropping these senders.
        // Idle drivers sleep in the OS, without polling a work queue.
        let (stop, stopped) = oneshot::channel();
        let handle = runtime.handle().clone();
        if let Some(pool) = &self.local {
            pool.targets.0.lock().unwrap().push((handle.clone(), state));
        }
        tokio::task::spawn_blocking(move || {
            super::report_thread("io");
            let _ = runtime.block_on(stopped);
        });
        self.workers.push((handle.clone(), stop));
        Some(handle)
    }

    pub(super) fn spawn<F>(
        &mut self,
        connections: &mut JoinSet<()>,
        stream: TcpStream,
        serve: impl FnOnce(TcpStream) -> F,
    ) -> io::Result<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        if let Some(driver) = self.select() {
            // Re-register before spawning. Moving a Tokio stream by itself
            // would leave readiness notifications on the listener runtime.
            let socket = stream.into_std()?;
            let stream = {
                let _entered = driver.enter();
                TcpStream::from_std(socket)?
            };
            connections.spawn_on(serve(stream), &driver);
        } else {
            connections.spawn(serve(stream));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_or_drained_queue_does_not_trigger_a_transfer() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let driver = runtime.handle();
        BACKLOG.set(Some(Instant::now() - Duration::from_millis(1)));
        assert!(!delayed(driver));
        assert!(BACKLOG.get().is_none());
        let handle = runtime.spawn(async {});
        assert!(!delayed(driver));
        assert!(BACKLOG.get().is_some());
        BACKLOG.set(Some(Instant::now() - Duration::from_millis(1)));
        assert!(delayed(driver));
        assert!(!delayed(driver));
        runtime.block_on(handle).unwrap();
        assert!(!delayed(driver));
    }

    #[tokio::test]
    async fn only_one_transfer_per_park_until_the_task_starts() {
        let targets = Targets::default();
        let state = Arc::new(AtomicU8::new(ACTIVE));
        targets
            .0
            .lock()
            .unwrap()
            .push((Handle::current(), state.clone()));
        let (tx, rx) = oneshot::channel();
        let task = async move { tx.send(1).unwrap() };
        let task = targets.transfer(task).err().unwrap();
        state.store(PARKED, Ordering::Release);
        assert!(targets.transfer(task).is_ok());
        assert_eq!(state.load(Ordering::Acquire), RESERVED);
        assert!(targets.transfer(async {}).is_err());
        assert_eq!(rx.await.unwrap(), 1);
        assert_eq!(state.load(Ordering::Acquire), ACTIVE);
    }
}
