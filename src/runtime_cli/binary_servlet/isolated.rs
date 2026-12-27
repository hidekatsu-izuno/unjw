//! Private execution contexts for verified request-local code. Only the
//! deployment owner creates contexts and controls admission and shutdown.
use super::*;
use crate::runtime_cli::compute;
use std::time::Instant;

#[derive(Default)]
pub(super) struct Workers {
    pub(super) create: Option<Box<dyn Fn() -> Result<Deployment> + Send>>,
    idle: Vec<Box<Deployment>>,
    pub(super) pending: Vec<(i64, Option<i64>)>,
    completed: compute::Completions<i64, Box<Deployment>>,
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
            self.traffic = Some((index, compute::Throughput::new(now, available().unwrap_or(1))));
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
        additional: impl FnOnce(&[(i64, Option<i64>)]) -> Option<(i64, T)>,
        run: fn(&mut Deployment, T) -> Option<Work>,
    ) -> Option<T> {
        if self.pending.len() >= abi::MAX_SERVLET_JOBS {
            return Some(input);
        }
        if self.idle.is_empty() {
            let Some(create) = self.create.as_ref() else {
                return Some(input);
            };
            match create() {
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
        let job = compute::submit(
            || -> Result<_> {
                // Take another request only after the helper is reserved.
                // A refused submission must leave the inbox untouched.
                let extra = if traffic.can_group() {
                    additional(&self.pending).map(|(id, request)| {
                        second = Some(id);
                        request
                    })
                } else {
                    None
                };
                Ok(Some((self.idle.pop().unwrap(), input.take().unwrap(), extra)))
            },
            move |(mut worker, input, extra)| {
                let _entered = handle.enter();
                for request in [Some(input), extra].into_iter().flatten() {
                    let work = run(&mut worker, request);
                    // The compiler excludes asynchronous and upgrade paths.
                    assert!(work.is_none(), "unexpected continuation in an isolated handler");
                }
                Some(worker)
            },
            self.completed.sender(socket),
        )
        .expect("infallible input transfer");
        if job {
            self.pending.push((socket, second));
            traffic.submitted();
            if second.is_some() {
                traffic.grouped();
            }
            if *compute::TRACE {
                eprintln!("unjw isolated pending={} requests={}", self.pending.len(), 1 + usize::from(second.is_some()));
            }
        }
        input
    }

    // Only wait at an ordering boundary. A slow response on one
    // connection must not prevent unrelated connections from making progress.
    fn reap(&mut self, next: Option<i64>) {
        while !self.pending.is_empty() {
            let rx = self.completed.receiver();
            let (socket, result) = if next.is_none_or(|id| self.pending.iter().any(|&(a, b)| a == id || b == Some(id))) {
                rx.recv().expect("owner retains sender")
            } else if let Ok(done) = rx.try_recv() {
                done
            } else {
                break;
            };
            let i = self.pending.iter().position(|&(id, _)| id == socket).unwrap();
            self.pending.swap_remove(i);
            if let Some(worker) = result {
                self.idle.push(worker);
            } else {
                self.create = None;
            }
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
    pub(in crate::runtime_cli) fn before_command(&mut self, socket: Option<i64>) {
        if !self.isolated.pending.is_empty() {
            self.isolated.reap(socket);
        }
    }
}
