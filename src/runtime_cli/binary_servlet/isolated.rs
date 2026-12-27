//! Private execution contexts for verified request-local code. Only the
//! deployment owner creates contexts and controls admission and shutdown.
use super::*;
use crate::runtime_cli::compute;
use std::{sync::mpsc::Receiver, time::Instant};

#[derive(Default)]
pub(super) struct Workers {
    pub(super) create: Option<Box<dyn Fn() -> Result<Deployment> + Send>>,
    idle: Vec<Box<Deployment>>,
    pub(super) pending: Vec<(i64, Receiver<Box<Deployment>>)>,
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
        if !matches!(&self.traffic, Some((previous, _)) if *previous == index) {
            self.traffic = Some((index, compute::Throughput::new(now)));
        }
        let (_, traffic) = self.traffic.as_mut().unwrap();
        traffic.parallel(now, pair) && pair && compute::can_submit(self.pending.len())
    }

    pub(super) fn submit<T: Send + 'static>(
        &mut self,
        socket: i64,
        input: T,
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
        let job = compute::submit(
            || -> Result<_> { Ok(Some((self.idle.pop().unwrap(), input.take().unwrap()))) },
            move |(mut worker, input)| {
                let _entered = handle.enter();
                let work = run(&mut worker, input);
                // The compiler excludes asynchronous and upgrade paths.
                assert!(
                    work.is_none(),
                    "unexpected continuation in an isolated handler"
                );
                worker
            },
        )
        .expect("infallible input transfer");
        if let Some(job) = job {
            self.pending.push((socket, job));
            self.traffic.as_mut().unwrap().1.submitted();
            if *compute::TRACE {
                eprintln!("unjw isolated pending={}", self.pending.len());
            }
        }
        input
    }

    // Only wait at an ordering boundary. A slow response on one
    // connection must not prevent unrelated connections from making progress.
    fn reap(&mut self, next: Option<i64>) {
        for i in (0..self.pending.len()).rev() {
            let (id, job) = &self.pending[i];
            let result = if next.is_none() || next == Some(*id) {
                job.recv().ok()
            } else {
                match job.try_recv() {
                    Ok(result) => Some(result),
                    Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                    Err(_) => None,
                }
            };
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
