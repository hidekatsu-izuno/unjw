//! While the owner runs an independent request, lend the front of its
//! inbox to already admitted helpers. This never starts a new worker.
use super::*;
use unjw::wasm::archive_runtime::MAX_SERVLET_JOBS as SLOTS;

type Input = Box<binary_servlet::Incoming<RequestBodyKind>>;
type Slot = Option<(binary_servlet::PendingBatch, usize)>;

struct Window {
    rx: std::sync::mpsc::Receiver<WorkerCommand>,
    waiting: VecDeque<WorkerCommand>,
    owner: i64,
    route: i32,
    slots: [Slot; SLOTS],
    remaining: usize,
}

impl Window {
    fn new(
        rx: std::sync::mpsc::Receiver<WorkerCommand>,
        waiting: VecDeque<WorkerCommand>,
        owner: i64,
        route: i32,
        pending: &[binary_servlet::PendingBatch],
        remaining: usize,
    ) -> Self {
        let mut slots = [None; SLOTS];
        for batch in pending {
            slots[batch.slot] = Some((*batch, 0));
        }
        Self {
            rx,
            waiting,
            owner,
            route,
            slots,
            remaining,
        }
    }

    fn take(&mut self, slot: usize) -> Option<QueuedRequest> {
        // A helper calls this only after unwinding its previous request.
        // Other slots and the owner's socket remain reserved.
        if self.remaining == 0 || self.slots[slot].is_none() {
            return None;
        }
        // The owner lends its sole receiver along with the buffered prefix.
        // Inspect at most one new command. A barrier stays at the front
        // until the owner takes back both the queue and the receiver.
        if self.waiting.is_empty() {
            self.waiting.push_back(self.rx.try_recv().ok()?);
        }
        let WorkerCommand::Handle(job) = self.waiting.front()? else {
            return None;
        };
        let Candidate {
            socket,
            unbound: true,
        } = job.candidate?
        else {
            return None;
        };
        if socket == self.owner
            || job.input.prepared.route_index() != Some(self.route)
            || self
                .slots
                .iter()
                .flatten()
                .any(|(batch, _)| batch.slot != slot && batch.contains(socket))
        {
            return None;
        }
        let (batch, count) = self.slots[slot].as_mut().unwrap();
        *batch = binary_servlet::PendingBatch::new(slot, socket, None);
        *count += 1;
        self.remaining -= 1;
        let Some(WorkerCommand::Handle(job)) = self.waiting.pop_front() else {
            unreachable!()
        };
        Some(job)
    }
}

#[derive(Clone, Default)]
pub(super) struct Continuation(Arc<std::sync::Mutex<Option<Window>>>);

impl Continuation {
    pub(super) fn claim(&self, slot: usize) -> Option<Input> {
        let job = self.0.try_lock().ok()?.as_mut()?.take(slot)?;
        Some(job.admit().0)
    }

    pub(super) fn execute(
        &self,
        deployment: &mut binary_servlet::Deployment,
        inbox: &mut WorkerInbox,
        input: Input,
        candidate: Option<Candidate>,
        pair: bool,
    ) -> Option<binary_servlet::Work> {
        if let Some(owner) = candidate.filter(|c| c.unbound)
            && let Some(route) = input.prepared.route_index()
            && let Some((pending, budget)) = deployment.follow_budget()
        {
            let waiting = std::mem::take(&mut inbox.waiting);
            let rx = inbox.rx.take().unwrap();
            *self.0.lock().unwrap() =
                Some(Window::new(rx, waiting, owner.socket, route, pending, budget));
            let result = deployment.execute(input, pair);
            // Do not advance the owner queue until every slot is accounted
            // for, including helpers still processing their latest request.
            let window = self.0.lock().unwrap().take().unwrap();
            inbox.rx = Some(window.rx);
            inbox.waiting = window.waiting;
            for (batch, count) in window.slots.into_iter().flatten() {
                if count != 0 {
                    deployment.record_claim(batch, count);
                }
            }
            result
        } else {
            deployment.execute(input, pair)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_claim_free_neighbors_within_the_window() {
        let admission = Arc::new(Semaphore::new(8));
        let request = |socket, route, unbound| {
            let WorkerCommand::Handle(mut job) = super::super::tests::queued(&admission) else {
                unreachable!()
            };
            job.candidate = Some(Candidate { socket, unbound });
            job.input.prepared = binary_servlet::Prepared::Dispatch {
                prefix_len: 0,
                normalized: None,
                index: Some(route),
            };
            WorkerCommand::Handle(job)
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let mut window = Window::new(
            rx,
            VecDeque::new(),
            1,
            7,
            &[
                binary_servlet::PendingBatch::new(0, 2, Some(3)),
                binary_servlet::PendingBatch::new(1, 4, None),
            ],
            2,
        );
        for blocked in [
            request(1, 7, true),
            request(4, 7, true),
            request(5, 8, true),
            request(5, 7, false),
            WorkerCommand::ExpireSessions,
            WorkerCommand::Run(Box::new(|_| {})),
            WorkerCommand::Stop(oneshot::channel().0),
        ] {
            window.waiting.push_back(blocked);
            assert!(window.take(0).is_none());
            assert_eq!(window.waiting.len(), 1);
            window.waiting.pop_front();
        }
        assert!(window.take(0).is_none());
        tx.send(WorkerCommand::ExpireSessions).unwrap();
        for socket in [2, 2, 6] {
            tx.send(request(socket, 7, true)).unwrap();
        }
        assert!(window.take(0).is_none());
        assert!(window.take(1).is_none());
        assert!(matches!(window.waiting.pop_front(), Some(WorkerCommand::ExpireSessions)));
        assert!(window.waiting.is_empty());
        let first = window.take(0).unwrap();
        assert!(window.take(1).is_none());
        assert_eq!(window.remaining, 1);
        assert_eq!(admission.available_permits(), 5);
        drop(first);
        assert!(window.take(0).is_some());
        assert_eq!(window.remaining, 0);
        assert!(window.take(1).is_none());
        assert_eq!(window.slots[0].unwrap().1, 2);
        drop(window);
        assert_eq!(admission.available_permits(), 8);
    }
}
