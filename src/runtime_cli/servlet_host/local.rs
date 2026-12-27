//! A private Store may move between drivers, never between concurrent calls.
//! Only the owner builds and shuts down Stores. Drivers never wait on it.
use super::*;
use crate::runtime_cli::compute;
use std::sync::{Condvar, Mutex as SyncMutex};
// The owner can lend its own lane in addition to the helper lanes.
const MAX_LOCAL: usize = unjw::wasm::archive_runtime::MAX_SERVLET_JOBS + 1;

#[derive(Default)]
struct State {
    idle: Vec<Box<binary_servlet::Deployment>>,
    active: Vec<i64>,
    lanes: compute::LaneGroup,
    owner: bool,
    failed: bool,
}

#[derive(Default)]
pub(super) struct Pool {
    state: SyncMutex<State>,
    finished: Condvar,
    barriers: std::sync::atomic::AtomicUsize,
    demand: AtomicBool,
}

pub(super) struct Barrier(Arc<Pool>);

impl Drop for Barrier {
    fn drop(&mut self) {
        self.0.barriers.fetch_sub(1, Ordering::Release);
    }
}

pub(super) struct Loan {
    pool: Arc<Pool>,
    worker: Option<Box<binary_servlet::Deployment>>,
    socket: i64,
}

// Reserve the owner lane before waiting, so a new local request cannot
// take it ahead of a queued command.
pub(super) struct Owner<'a>(&'a Pool);

impl Drop for Owner<'_> {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().owner = false;
    }
}

impl Pool {
    pub(super) fn barrier(self: &Arc<Self>) -> Barrier {
        self.barriers.fetch_add(1, Ordering::AcqRel);
        Barrier(self.clone())
    }

    pub(super) fn borrow(
        self: &Arc<Self>,
        socket: i64,
        driver: &tokio::runtime::Handle,
    ) -> Option<Loan> {
        let mut state = self.state.try_lock().ok()?;
        if state.failed
            || self.barriers.load(Ordering::Acquire) != 0
            || state.active.contains(&socket)
        {
            return None;
        }
        if state.idle.is_empty() {
            if state.active.len() < MAX_LOCAL {
                self.demand.store(true, Ordering::Release);
            }
            return None;
        }
        // Keep the owner available to drain queued work when this driver
        // also services other connections. Lending its last lane here can
        // delay every other socket on this event loop.
        let lend = !state.owner && driver.metrics().num_alive_tasks() == 1;
        if !state.lanes.try_acquire(lend) {
            return None;
        }
        state.active.push(socket);
        if *compute::TRACE {
            eprintln!(
                "unjw isolated pending={} local=1 lent={}",
                state.active.len(),
                state.lanes.caller_lent()
            );
        }
        Some(Loan {
            pool: self.clone(),
            worker: state.idle.pop(),
            socket,
        })
    }

    pub(super) fn replenish(&self, owner: &binary_servlet::Deployment) {
        if !self.demand.swap(false, Ordering::AcqRel) {
            return;
        }
        {
            let state = self.state.lock().unwrap();
            // A previously busy slot may have returned before the owner
            // finished its request. Count all existing Stores toward the cap.
            let allocated = state.active.len() + state.idle.len();
            if state.failed
                || allocated >= MAX_LOCAL
                || compute::available_lanes().is_none_or(|n| n <= allocated || n < 2)
            {
                return;
            }
        }
        match owner.new_local() {
            Ok(worker) => self.state.lock().unwrap().idle.push(worker),
            Err(e) => {
                self.state.lock().unwrap().failed = true;
                eprintln!("could not start local Servlet worker: {e:#}");
            }
        }
    }

    pub(super) fn enter(&self, socket: Option<i64>) -> Owner<'_> {
        let mut state = self.state.lock().unwrap();
        state.owner = true;
        while state.lanes.caller_lent()
            || socket.map_or(!state.active.is_empty(), |id| state.active.contains(&id))
        {
            state = self.finished.wait(state).unwrap();
        }
        Owner(self)
    }

    pub(super) fn stop(&self) {
        let idle = std::mem::take(&mut self.state.lock().unwrap().idle);
        for mut worker in idle {
            if let Err(e) = worker.stop_local() {
                eprintln!("error stopping local Servlet worker: {e:#}");
            }
        }
    }
}

impl Loan {
    pub(super) async fn run(mut self, input: Box<binary_servlet::Incoming<RequestBodyKind>>) {
        let mut worker = self.worker.take().unwrap();
        worker.execute_local(input).await;
        self.worker = Some(worker);
    }
}

impl Drop for Loan {
    fn drop(&mut self) {
        let mut state = self.pool.state.lock().unwrap();
        state.lanes.release();
        state.active.retain(|&id| id != self.socket);
        if let Some(worker) = self.worker.take() {
            state.idle.push(worker);
        } else {
            state.failed = true;
        }
        self.pool.finished.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn barrier_blocks_loans_until_last_ordered_command_returns() {
        let pool = Arc::new(Pool::default());
        let first = pool.barrier();
        let second = pool.barrier();
        drop(first);
        assert!(pool.borrow(1, &tokio::runtime::Handle::current()).is_none());
        assert!(!pool.demand.load(Ordering::Acquire));
        drop(second);
        assert!(pool.borrow(1, &tokio::runtime::Handle::current()).is_none());
        assert!(pool.demand.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn same_socket_cannot_create_parallel_demand() {
        let pool = Arc::new(Pool::default());
        pool.state.lock().unwrap().active.push(3);
        assert!(pool.borrow(3, &tokio::runtime::Handle::current()).is_none());
        assert!(!pool.demand.load(Ordering::Acquire));
        pool.state.lock().unwrap().active.clear();
        let _owner = pool.enter(Some(4));
        assert!(pool.borrow(4, &tokio::runtime::Handle::current()).is_none());
        assert!(pool.demand.load(Ordering::Acquire));
    }
}
