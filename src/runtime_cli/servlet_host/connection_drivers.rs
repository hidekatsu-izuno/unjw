//! Keep each binary HTTP connection on the event loop that polls its socket.
//! Servlet callbacks and shared Java objects remain on the deployment owner.

use std::io;
use tokio::{net::TcpStream, runtime::Handle, sync::oneshot, task::JoinSet};

pub(super) struct Drivers {
    limit: usize,
    workers: Vec<(Handle, oneshot::Sender<()>)>,
}

impl Drivers {
    pub(super) fn new(cpu_limit: usize) -> Self {
        let cpus = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            limit: cpu_limit.min(cpus).min(super::MAX_QUEUED_REQUESTS),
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
            || least.as_ref().is_some_and(|h| h.metrics().num_alive_tasks() == 0)
        {
            return least;
        }

        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return least;
        };
        // The listener drains its JoinSet before dropping these senders.
        // Idle drivers sleep in the OS, without polling a work queue.
        let (stop, stopped) = oneshot::channel();
        let handle = runtime.handle().clone();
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
