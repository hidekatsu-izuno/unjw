//! A direct inbox for each worker running independent jobs. Rayon normally
//! searches for work and yields repeatedly after each task. A stream of
//! small jobs can spend much of its CPU time in that search.
use super::Executor;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

type Job = Box<dyn FnOnce(&AtomicBool) + Send>;

pub(super) struct Mailbox {
    idle: Arc<AtomicBool>,
    sender: mpsc::Sender<Job>,
}

impl Executor {
    // Admission and mailbox selection are serialized by EXECUTOR. A worker
    // advertises availability before releasing its reservation so there is
    // always either an idle mailbox or a free pool thread.
    pub(super) fn deliver(&mut self, job: impl FnOnce(&AtomicBool) + Send + 'static) {
        let job: Job = Box::new(job);
        for mailbox in &self.mailboxes {
            if mailbox.idle.load(Ordering::Acquire) {
                mailbox.idle.store(false, Ordering::Relaxed);
                mailbox.sender.send(job).expect("reserved compute worker");
                return;
            }
        }
        let pool = self.pool.as_ref().unwrap();
        debug_assert!(self.mailboxes.len() < pool.current_num_threads());
        let idle = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel::<Job>();
        self.mailboxes.push(Mailbox {
            idle: idle.clone(),
            sender,
        });
        pool.spawn(move || {
            job(&idle);
            // Dropping the senders returns all borrowed workers to Rayon.
            // No pool lock is held while receiving or executing work.
            while let Ok(job) = receiver.recv() {
                job(&idle);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn reuse_then_release_for_scoped_work() {
        let mut executor = Executor {
            capacity: 3,
            ..Default::default()
        };
        assert!(executor.reserve_detached(2, 3));
        let (tx, rx) = mpsc::channel();
        let submit = |executor: &mut Executor| {
            let tx = tx.clone();
            executor.deliver(move |idle| {
                idle.store(true, Ordering::Release);
                tx.send(std::thread::current().id()).unwrap();
            });
            rx.recv_timeout(Duration::from_secs(5)).unwrap()
        };
        let first = submit(&mut executor);
        assert_eq!(submit(&mut executor), first);
        assert_eq!(executor.mailboxes.len(), 1);
        let ids = executor
            .run(3, 3, |pool, _| {
                pool.broadcast(|_| std::thread::current().id())
            })
            .unwrap();
        assert!(executor.mailboxes.is_empty());
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&first));
    }
}
