//! Streaming responses share the Servlet connection driver. Each sink has
//! independent frame and byte budgets, even when a broadcaster fans out.
use super::*;

const MAX_FRAMES: usize = 64;
pub(in crate::runtime_cli) const MAX_BYTES: usize = 2 * 1024 * 1024;

// Enqueuing another event must not extend the deadline of a stalled send.
#[derive(Default)]
struct Progress {
    pending: usize,
    deadline: Option<tokio::time::Instant>,
}

const SEND_TIMEOUT: Duration = Duration::from_secs(10);

async fn stalled(mut progress: watch::Receiver<Progress>) {
    loop {
        let deadline = progress.borrow_and_update().deadline;
        let changed = match deadline {
            Some(at) => match tokio::time::timeout_at(at, progress.changed()).await {
                Ok(result) => result,
                Err(_) => return,
            },
            None => progress.changed().await,
        };
        if changed.is_err() {
            // Both the stream and sender have gone away. Let Hyper finish flushing.
            std::future::pending::<()>().await;
        }
    }
}

struct Packet {
    bytes: Bytes,
    ack: oneshot::Sender<()>,
    permit: OwnedSemaphorePermit,
}

struct EventBody {
    progress: watch::Sender<Progress>,
    rx: mpsc::Receiver<Packet>,
    sent: Option<(oneshot::Sender<()>, OwnedSemaphorePermit)>,
}

impl Drop for EventBody {
    fn drop(&mut self) {
        // Publish closure before dropping acknowledgements wakes Java waiters.
        self.rx.close();
    }
}

impl Body for EventBody {
    type Data = Bytes;
    type Error = HttpError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, HttpError>>> {
        // Acknowledge only after Hyper has consumed the previous frame.
        if let Some((ack, permit)) = self.sent.take() {
            drop(permit);
            self.progress.send_modify(|state| {
                state.pending -= 1;
                state.deadline =
                    (state.pending > 0).then(|| tokio::time::Instant::now() + SEND_TIMEOUT);
            });
            let _ = ack.send(());
        }
        match self.rx.poll_recv(cx) {
            Poll::Ready(Some(packet)) => {
                self.sent = Some((packet.ack, packet.permit));
                Poll::Ready(Some(Ok(Frame::data(packet.bytes))))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

pub(in crate::runtime_cli) struct Sink {
    progress: watch::Sender<Progress>,
    tx: Option<mpsc::Sender<Packet>>,
    budget: Arc<Semaphore>,
    cancel: Option<oneshot::Sender<()>>,
}

impl Sink {
    pub(in crate::runtime_cli) fn closed(&self) -> bool {
        self.tx.as_ref().is_none_or(mpsc::Sender::is_closed)
    }
    pub(in crate::runtime_cli) fn close(&mut self) {
        // Dropping the producer drains already accepted frames in order.
        self.tx.take();
    }
    pub(in crate::runtime_cli) fn send(&mut self, bytes: Bytes) -> Option<oneshot::Receiver<()>> {
        let tx = self.tx.as_ref()?;
        let (ack, rx) = oneshot::channel();
        if let Ok(len) = u32::try_from(bytes.len())
            && let Ok(permit) = self.budget.clone().try_acquire_many_owned(len)
            && let Ok(slot) = tx.try_reserve()
        {
            self.progress.send_if_modified(|state| {
                state.pending += 1;
                if state.pending == 1 {
                    state.deadline = Some(tokio::time::Instant::now() + SEND_TIMEOUT);
                    true
                } else {
                    false
                }
            });
            slot.send(Packet { bytes, ack, permit });
            return Some(rx);
        }
        self.abort();
        None
    }
    pub(in crate::runtime_cli) fn abort(&mut self) {
        self.close();
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
    }
}

fn channel() -> (Sink, EventBody, impl Future<Output = ()> + Send) {
    let (tx, rx) = mpsc::channel(MAX_FRAMES);
    let (progress, monitor) = watch::channel(Progress::default());
    let (cancel, cancelled) = oneshot::channel();
    let body = EventBody {
        rx,
        sent: None,
        progress: progress.clone(),
    };
    let sink = Sink {
        progress,
        tx: Some(tx),
        budget: Arc::new(Semaphore::new(MAX_BYTES)),
        cancel: Some(cancel),
    };
    let stop = async move {
        tokio::select! {
            Ok(()) = cancelled => {},
            _ = stalled(monitor) => {},
        }
    };
    (sink, body, stop)
}

// A Servlet connection can multiplex unrelated HTTP/2 streams. Cancel only
// this response body and release outstanding receipts even if Hyper is
// blocked on flow control and cannot poll the body again.
struct ServletEvents {
    body: Arc<std::sync::Mutex<Option<EventBody>>>,
    _lifetime: oneshot::Sender<()>,
}

impl Body for ServletEvents {
    type Data = Bytes;
    type Error = HttpError;
    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, HttpError>>> {
        let mut guard = self.body.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_mut() {
            Some(body) => Pin::new(body).poll_frame(cx),
            None => Poll::Ready(Some(Err(HttpError::ConnectionTerminated))),
        }
    }
}

pub(in crate::runtime_cli) fn servlet() -> (Sink, WasiBody) {
    let (sink, body, stop) = channel();
    let body = Arc::new(std::sync::Mutex::new(Some(body)));
    let weak = Arc::downgrade(&body);
    let (lifetime, done) = oneshot::channel();
    tokio::spawn(async move {
        tokio::select! {
            _ = done => {},
            _ = stop => {
                if let Some(body) = weak.upgrade() {
                    body.lock().unwrap_or_else(|e| e.into_inner()).take();
                }
            }
        }
    });
    (
        sink,
        ServletEvents {
            body,
            _lifetime: lifetime,
        }
        .boxed_unsync(),
    )
}

impl Exchange {
    pub(in crate::runtime_cli) fn start_events(
        mut self,
        finish: impl Future<Output = ()> + Send + 'static,
    ) -> Sink {
        let (sink, body, stop) = channel();
        self.response_headers.insert(
            hyper::header::CONTENT_TYPE,
            hyper::header::HeaderValue::from_static("text/event-stream"),
        );
        self.response_headers.insert(
            hyper::header::CACHE_CONTROL,
            hyper::header::HeaderValue::from_static("no-cache"),
        );
        let _ = self.reply.send((
            200,
            self.response_headers,
            ReplyBody::Events(body.boxed_unsync()),
        ));
        tokio::spawn(async move {
            let _guard = self._shutdown;
            let serve = async move {
                tokio::select! {
                    _ = stop => {},
                    _ = self.driver => {},
                }
            };
            if let Some(mut stopped) = self.listener_closed {
                tokio::select! {
                    _=stopped.wait_for(|closed|*closed)=>{},
                    _ = serve => {},
                }
            } else {
                serve.await;
            }
            finish.await;
        });
        sink
    }
}
