//! A private Store may move between drivers, never between concurrent calls.
//! Only the owner builds and shuts down Stores. Drivers never wait on it.
use super::*;
use crate::runtime_cli::compute;
use std::sync::{Condvar, Mutex as SyncMutex};
use tokio_util::sync::ReusableBoxFuture;

thread_local! {
    // Only completed futures return to this slot. A suspended or transferred
    // future retains its allocation and the exclusive loan until it finishes.
    static COMPLETED: std::cell::Cell<Option<ReusableBoxFuture<'static, ()>>> =
        const { std::cell::Cell::new(None) };
}

// The owner can lend its own lane in addition to the helper lanes.
const MAX_LOCAL: usize = unjw::wasm::archive_runtime::MAX_SERVLET_JOBS + 1;

#[derive(Default)]
struct State {
    idle: Vec<Box<binary_servlet::Deployment>>,
    active: Vec<i64>,
    lanes: compute::LaneGroup,
    neighbor: Option<QueuedRequest>,
    owner: bool,
    failed: bool,
}

#[derive(Default)]
pub(super) struct Pool {
    pub(super) targets: connection_drivers::Targets,
    state: SyncMutex<State>,
    finished: Condvar,
    barriers: std::sync::atomic::AtomicUsize,
    demand: AtomicBool,
    offered: AtomicBool,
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
    // Offer only the next command while the owner is itself executing an
    // independent request. No new lane or runtime task is reserved in advance.
    pub(super) fn offer_neighbor(
        &self,
        owner: &QueuedRequest,
        waiting: &mut VecDeque<WorkerCommand>,
    ) -> bool {
        let Some(WorkerCommand::Handle(next)) = waiting.front() else {
            return false;
        };
        if !retry_target(owner, next) {
            return false;
        }
        let Ok(mut state) = self.state.try_lock() else {
            return false;
        };
        if state.failed || self.barriers.load(Ordering::Acquire) != 0 {
            return false;
        }
        let Some(WorkerCommand::Handle(job)) = waiting.pop_front() else {
            unreachable!()
        };
        debug_assert!(state.owner && state.neighbor.is_none());
        state.neighbor = Some(job);
        self.offered.store(true, Ordering::Release);
        true
    }

    pub(super) fn reclaim(&self, waiting: &mut VecDeque<WorkerCommand>) {
        self.offered.store(false, Ordering::Release);
        if let Some(job) = self.state.lock().unwrap().neighbor.take() {
            waiting.push_front(WorkerCommand::Handle(job));
        }
    }

    // Reserve capacity and remove the offered request in one transaction.
    // If no lane is available the owner can still reclaim it immediately.
    fn claim(self: &Arc<Self>) -> Option<(Loan, QueuedRequest)> {
        let budget = compute::LaneBudget::sample()?;
        let mut state = self.state.try_lock().ok()?;
        let next = state.neighbor.as_ref()?;
        let id = next.candidate?.socket;
        if Arc::strong_count(&next.input.transport) != 2 || !state.owner {
            return None;
        }
        let loan = self.reserve(&mut state, budget, id, false)?;
        let job = state.neighbor.take().unwrap();
        self.offered.store(false, Ordering::Release);
        Some((loan, job))
    }

    pub(super) fn run_if_idle(self: &Arc<Self>) -> bool {
        if self.offered.load(Ordering::Acquire)
            && let Some((loan, job)) = self.claim()
        {
            if *compute::TRACE {
                eprintln!("unjw isolated retry=1");
            }
            #[allow(unused_mut)]
            let mut input = job.admit().0;
            #[cfg(target_os = "linux")]
            binary_servlet::timing::claimed(&mut input.request);
            // Leave the runtime hook before entering guest code. A panic
            // must be confined to this task, just like a connection task.
            tokio::spawn(loan.run(*input));
            return true;
        }
        false
    }

    pub(super) fn barrier(self: &Arc<Self>) -> Barrier {
        self.barriers.fetch_add(1, Ordering::AcqRel);
        Barrier(self.clone())
    }

    pub(super) fn borrow(
        self: &Arc<Self>,
        socket: i64,
        driver: &tokio::runtime::Handle,
        refresh: &mut Option<Box<compute::Refresh>>,
    ) -> Option<Loan> {
        let budget = compute::LaneBudget::sample_with_prefetch(refresh)?;
        let mut state = self.state.try_lock().ok()?;
        let lend = !state.owner && driver.metrics().num_alive_tasks() == 1;
        self.reserve(&mut state, budget, socket, lend)
    }

    fn reserve(
        self: &Arc<Self>,
        state: &mut State,
        budget: compute::LaneBudget,
        socket: i64,
        lend: bool,
    ) -> Option<Loan> {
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
        if !budget.acquire(&mut state.lanes, lend) {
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
        let capacity = compute::available_lanes();
        {
            let state = self.state.lock().unwrap();
            // A previously busy slot may have returned before the owner
            // finished its request. Count all existing Stores toward the cap.
            let allocated = state.active.len() + state.idle.len();
            if state.failed
                || allocated >= MAX_LOCAL
                || capacity.is_none_or(|n| n <= allocated || n < 2)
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

    pub(super) fn refresh(&self, ticket: compute::Refresh) {
        let _owner = {
            let mut state = self.state.lock().unwrap();
            if state.lanes.caller_lent() {
                return;
            }
            state.owner = true;
            Owner(self)
        };
        ticket.run();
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

fn retry_target(owner: &QueuedRequest, next: &QueuedRequest) -> bool {
    owner.retry_local && next.retry_local
        && matches!((owner.candidate, next.candidate), (Some(a), Some(b))
            if a.unbound && b.unbound && a.socket != b.socket)
        && owner.input.prepared.route_index().is_some()
        && owner.input.prepared.route_index() == next.input.prepared.route_index()
        && Arc::strong_count(&next.input.transport) == 2
}

impl Loan {
    pub(super) fn start(
        self,
        input: binary_servlet::Incoming<RequestBodyKind>,
        driver: &tokio::runtime::Handle,
    ) {
        // The incoming loan already owns its socket, Store and CPU permit.
        // Keep I/O here and let a parked driver run the whole handler when
        // this driver has sustained work from other threads.
        let pending = connection_drivers::delayed(driver);
        let pool = pending.then(|| self.pool.clone());
        // A streaming write may need Hyper to drain the body. Continue the
        // same pinned future with a task waker if it cannot finish inline.
        let future = self.run(input);
        let mut task = match COMPLETED.take() {
            Some(mut slot) => {
                slot.set(future);
                slot
            }
            None => ReusableBoxFuture::new(future),
        };
        if let Some(pool) = pool {
            task = match pool.targets.transfer(task) {
                Ok(()) => return,
                Err(task) => task,
            };
        }
        if task.poll(&mut TaskContext::from_waker(std::task::Waker::noop())).is_pending() {
            tokio::spawn(task);
        } else {
            COMPLETED.set(Some(task));
        }
    }

    async fn run(mut self, input: binary_servlet::Incoming<RequestBodyKind>) {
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
    async fn retry_requires_adjacent_isolated_requests_and_preserves_permits() {
        let admission = Arc::new(Semaphore::new(2));
        let job = |socket, route| {
            let WorkerCommand::Handle(mut job) = super::super::tests::queued(&admission) else {
                unreachable!()
            };
            job.retry_local = true;
            job.candidate = Some(Candidate { socket, unbound: true });
            job.input.prepared = binary_servlet::Prepared::Dispatch {
                prefix_len: 0,
                normalized: None,
                index: Some(route),
            };
            job
        };
        let first = job(1, 7);
        {
            let second = job(1, 7);
            let _connection = second.input.transport.clone();
            assert!(!retry_target(&first, &second));
        }
        {
            let second = job(2, 8);
            let _connection = second.input.transport.clone();
            assert!(!retry_target(&first, &second));
        }
        let mut second = job(2, 7);
        let connection = second.input.transport.clone();
        assert!(retry_target(&first, &second));
        let previous = connection.clone();
        assert!(!retry_target(&first, &second));
        drop(previous);
        second.candidate.as_mut().unwrap().unbound = false;
        assert!(!retry_target(&first, &second));
        second.candidate.as_mut().unwrap().unbound = true;
        second.retry_local = false;
        assert!(!retry_target(&first, &second));
        second.retry_local = true;
        let pool = Arc::new(Pool::default());
        let _owner = pool.enter(Some(1));
        let mut waiting = VecDeque::from([
            WorkerCommand::ExpireSessions,
            WorkerCommand::Handle(second),
        ]);

        assert!(!pool.offer_neighbor(&first, &mut waiting));
        assert!(matches!(waiting.pop_front(), Some(WorkerCommand::ExpireSessions)));
        assert!(pool.offer_neighbor(&first, &mut waiting));
        let barrier = pool.barrier();
        assert!(pool.claim().is_none());
        drop(barrier);
        pool.reclaim(&mut waiting);
        assert_eq!(waiting.len(), 1);
        assert_eq!(admission.available_permits(), 0);
        assert!(pool.offer_neighbor(&first, &mut waiting));
        pool.state.lock().unwrap().active.push(2);
        pool.run_if_idle();
        assert!(!pool.demand.load(Ordering::Acquire));
        pool.state.lock().unwrap().active.clear();
        pool.run_if_idle();
        assert!(pool.demand.load(Ordering::Acquire));
        pool.reclaim(&mut waiting);
        assert_eq!(waiting.len(), 1);
        assert!(!pool.offered.load(Ordering::Acquire));
        assert!(pool.claim().is_none());
        drop(waiting.pop_front());
        assert_eq!(admission.available_permits(), 1);
    }

    #[tokio::test]
    async fn barrier_blocks_loans_until_last_ordered_command_returns() {
        let pool = Arc::new(Pool::default());
        let first = pool.barrier();
        let second = pool.barrier();
        drop(first);
        assert!(pool.borrow(1, &tokio::runtime::Handle::current(), &mut None).is_none());
        assert!(!pool.demand.load(Ordering::Acquire));
        drop(second);
        assert!(pool.borrow(1, &tokio::runtime::Handle::current(), &mut None).is_none());
        assert!(pool.demand.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn same_socket_cannot_create_parallel_demand() {
        let pool = Arc::new(Pool::default());
        pool.state.lock().unwrap().active.push(3);
        assert!(pool.borrow(3, &tokio::runtime::Handle::current(), &mut None).is_none());
        assert!(!pool.demand.load(Ordering::Acquire));
        pool.state.lock().unwrap().active.clear();
        let _owner = pool.enter(Some(4));
        assert!(pool.borrow(4, &tokio::runtime::Handle::current(), &mut None).is_none());
        assert!(pool.demand.load(Ordering::Acquire));
    }
}
