//! Private execution contexts for verified request-local code. Only the
//! deployment owner creates contexts and controls admission and shutdown.
use super::*;
use crate::runtime_cli::compute;
use std::time::Instant;

// The first socket may be reused as soon as its handler has unwound.
// Identify the whole job by a slot, never by a socket that can be reused.
#[derive(Clone, Copy)]
pub(in crate::runtime_cli) struct PendingBatch {
    pub(in crate::runtime_cli) slot: usize,
    current: i64,
    next: Option<i64>,
}

impl PendingBatch {
    pub(in crate::runtime_cli) fn new(slot: usize, current: i64, next: Option<i64>) -> Self {
        Self {
            slot,
            current,
            next,
        }
    }

    pub(in crate::runtime_cli) fn contains(&self, socket: i64) -> bool {
        self.current == socket || self.next == Some(socket)
    }
}

enum Progress {
    FirstFinished,
    Finished(Box<Deployment>),
}

#[derive(Default)]
pub(super) struct Workers {
    pub(super) create: Option<Box<dyn Fn(bool) -> Result<Deployment> + Send>>,
    idle: Vec<Box<Deployment>>,
    pub(super) pending: Vec<PendingBatch>,
    completed: compute::Completions<usize, Progress>,
    traffic: Option<(i32, compute::Throughput)>,
}

impl Workers {
    pub(super) fn enabled(&self) -> bool {
        self.create.is_some()
    }

    // A route switch ends the current experiment. Do not retain client
    // paths or compare latency across unrelated handlers.
    pub(super) fn offer(&mut self, index: Option<i32>, pair: bool) -> bool {
        let Some(index) = index else {
            self.traffic = None;
            return false;
        };
        let now = Instant::now();
        let available = || compute::available_lanes().map(|n| n.min(abi::MAX_SERVLET_JOBS + 1));
        if !matches!(&self.traffic, Some((previous, _)) if *previous == index) {
            self.traffic = Some((
                index,
                compute::Throughput::new(now, available().unwrap_or(1)),
            ));
        }
        let (_, traffic) = self.traffic.as_mut().unwrap();
        let lanes = traffic.lanes(now, pair, available);
        pair && self.pending.len() + 1 < lanes
            && (!self.idle.is_empty() || compute::can_submit(self.pending.len()))
    }

    pub(super) fn submit<T: Send + 'static>(
        &mut self,
        socket: i64,
        input: T,
        additional: impl FnOnce(&[PendingBatch]) -> Option<(i64, T)>,
        follow: impl Fn(usize) -> Option<T> + Send + 'static,
        run: fn(&mut Deployment, T) -> Option<Work>,
    ) -> Option<T> {
        if self.pending.len() >= abi::MAX_SERVLET_JOBS {
            return Some(input);
        }
        if self.idle.is_empty() {
            let Some(create) = self.create.as_ref() else {
                return Some(input);
            };
            match create(false) {
                Ok(worker) => self.idle.push(Box::new(worker)),
                Err(error) => {
                    self.create = None;
                    if *compute::TRACE {
                        eprintln!("unjw isolated worker unavailable: {error:#}");
                    }
                    return Some(input);
                }
            }
        }
        let mut input = Some(input);
        let handle = tokio::runtime::Handle::current();
        let traffic = &mut self.traffic.as_mut().unwrap().1;
        let mut second = None;
        let slot = (0..abi::MAX_SERVLET_JOBS)
            .find(|slot| !self.pending.iter().any(|batch| batch.slot == *slot))
            .expect("free worker slot");
        let complete = self.completed.sender(slot);
        let job = compute::submit(
            || -> Result<_> {
                // Take another request only after the helper is reserved.
                // A refused submission must leave the inbox untouched.
                let extra = if traffic.can_group() {
                    additional(&self.pending).map(|(id, request)| {
                        second = Some(id);
                        (request, self.completed.sender(slot))
                    })
                } else {
                    None
                };
                Ok(Some((
                    self.idle.pop().unwrap(),
                    input.take().unwrap(),
                    extra,
                )))
            },
            move |(mut worker, input, extra)| {
                let _entered = handle.enter();
                // The compiler excludes asynchronous and upgrade paths.
                let mut execute = |request| {
                    assert!(
                        run(&mut worker, request).is_none(),
                        "unexpected continuation in an isolated handler"
                    );
                };
                execute(input);
                if let Some((request, notify)) = extra {
                    notify(Some(Progress::FirstFinished));
                    execute(request);
                }
                // Never wait for more work. A claim is only available while
                // the owner is itself running a compatible request.
                while let Some(request) = follow(slot) {
                    execute(request);
                }
                Some(Progress::Finished(worker))
            },
            complete,
        )
        .expect("infallible input transfer");
        if job {
            self.pending.push(PendingBatch::new(slot, socket, second));
            traffic.submitted();
            if second.is_some() {
                traffic.grouped();
            }
            if *compute::TRACE {
                eprintln!(
                    "unjw isolated pending={} requests={}",
                    self.pending.len(),
                    1 + usize::from(second.is_some())
                );
            }
        }
        input
    }

    // Only wait at an ordering boundary. A slow response on one
    // connection must not prevent unrelated connections from making progress.
    fn reap(&mut self, next: Option<i64>) {
        while !self.pending.is_empty() {
            let rx = self.completed.receiver();
            let must_wait =
                next.is_none_or(|id| self.pending.iter().any(|batch| batch.contains(id)));
            let (slot, result) = if let Ok(event) = rx.try_recv() {
                event
            } else if must_wait {
                let started = compute::TRACE.then(Instant::now);
                let event = rx.recv().expect("owner retains sender");
                if let Some(start) = started {
                    eprintln!(
                        "unjw isolated order_wait_us={}",
                        start.elapsed().as_micros()
                    );
                }
                event
            } else {
                break;
            };
            let i = self
                .pending
                .iter()
                .position(|batch| batch.slot == slot)
                .unwrap();
            let batch = &mut self.pending[i];
            match result {
                Some(Progress::FirstFinished) => {
                    // A helper may already have finished both requests
                    // and claimed a new one before we read this message.
                    if let Some(second) = batch.next.take() {
                        batch.current = second;
                    }
                    continue;
                }
                Some(Progress::Finished(worker)) => self.idle.push(worker),
                None => self.create = None,
            }
            self.pending.swap_remove(i);
        }
    }

    pub(super) fn stop(&mut self) {
        self.reap(None);
        for mut worker in self.idle.drain(..) {
            if let Err(error) = worker.stop() {
                eprintln!("error stopping isolated Servlet worker: {error:#}");
            }
        }
    }
}

impl Deployment {
    pub(in crate::runtime_cli) fn follow_budget(&self) -> Option<(&[PendingBatch], usize)> {
        let workers = &self.isolated;
        if workers.pending.is_empty() || !workers.enabled() {
            return None;
        }
        let (_, traffic) = workers.traffic.as_ref()?;
        let budget = traffic.group_budget();
        (budget > 0 && workers.pending.len() < traffic.active_width())
            .then_some((&workers.pending, budget))
    }

    pub(in crate::runtime_cli) fn record_claim(&mut self, latest: PendingBatch, count: usize) {
        let workers = &mut self.isolated;
        let batch = workers.pending.iter_mut().find(|batch| batch.slot == latest.slot).unwrap();
        *batch = latest;
        let traffic = &mut workers.traffic.as_mut().unwrap().1;
        for _ in 0..count {
            traffic.grouped();
            if *compute::TRACE {
                eprintln!("unjw isolated continued slot={}", batch.slot);
            }
        }
    }

    pub(in crate::runtime_cli) fn before_command(&mut self, socket: Option<i64>) {
        if !self.isolated.pending.is_empty() {
            self.isolated.reap(socket);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_first_completion_cannot_replace_a_new_claim() {
        let mut workers = Workers::default();
        workers.pending.push(PendingBatch::new(0, 56, None));
        workers.completed.sender(0)(Some(Progress::FirstFinished));
        workers.reap(Some(12));
        assert!(workers.pending[0].contains(56));
        assert!(!workers.pending[0].contains(12));
        workers.completed.sender(0)(None);
        workers.reap(None);
    }

    #[test]
    fn first_socket_can_run_again_while_second_is_busy() {
        let mut workers = Workers::default();
        workers.pending.push(PendingBatch::new(0, 12, Some(34)));
        let notify = workers.completed.sender(0);
        let finish = workers.completed.sender(0);
        notify(Some(Progress::FirstFinished));
        workers.reap(Some(12));
        assert_eq!(workers.pending.len(), 1);
        assert!(!workers.pending[0].contains(12));
        assert!(workers.pending[0].contains(34));

        // Reusing the first socket must not confuse completion of its old
        // batch with the new job, including when completion order reverses.
        workers.pending.push(PendingBatch::new(1, 12, None));
        workers.completed.sender(1)(None);
        workers.reap(Some(12));
        assert_eq!(workers.pending.len(), 1);
        assert!(workers.pending[0].contains(34));
        finish(None);
        workers.reap(None);
        assert!(workers.pending.is_empty());
    }
}
