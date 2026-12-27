//! Bounded, opt-in Linux timing for synchronous HTTP requests. Keep log I/O
//! off the request path: a write after responding can change keep-alive reuse.
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

struct Row {
    times: [u64; 7],
    local: bool,
    driver: i32,
    claimed: Option<Duration>,
    start: Instant,
}

static SAMPLES: LazyLock<Option<Mutex<Vec<Row>>>> = LazyLock::new(|| {
    std::env::var_os("UNJW_TRACE_SERVLET_PHASES").map(|_| Mutex::new(Vec::with_capacity(65536)))
});

#[derive(Clone, Copy)]
struct Queued(Instant, i32, Option<Instant>);

pub(crate) fn mark<B>(request: &mut hyper::Request<B>) {
    if SAMPLES.is_some() {
        // Retain the accepting driver even when execution moves to the owner.
        let driver = rustix::thread::gettid().as_raw_nonzero().get();
        request.extensions_mut().insert(Queued(Instant::now(), driver, None));
    }
}

pub(crate) fn claimed<B>(request: &mut hyper::Request<B>) {
    if SAMPLES.is_some()
        && let Some(queued) = request.extensions_mut().get_mut::<Queued>()
    {
        queued.2 = Some(Instant::now());
    }
}

pub(super) struct Sample {
    queue: Duration,
    driver: i32,
    claimed: Option<Duration>,
    start: Instant,
    cpu: Duration,
}

pub(super) fn begin<B>(request: &mut hyper::Request<B>) -> Option<Sample> {
    if SAMPLES.is_none() {
        return None;
    }
    let queued = request.extensions_mut().remove::<Queued>()?;
    let start = Instant::now();
    Some(Sample {
        queue: start - queued.0,
        driver: queued.1,
        claimed: queued.2.map(|claim| start - claim),
        start,
        cpu: super::thread_cpu(),
    })
}

impl Sample {
    pub(super) fn finish(
        self,
        enter: Instant,
        exit: Instant,
        cpu_enter: Duration,
        cpu_exit: Duration,
        local: bool,
    ) {
        let cpu_done = super::thread_cpu();
        let values = [
            self.queue,
            enter - self.start,
            exit - enter,
            exit.elapsed(),
            cpu_enter - self.cpu,
            cpu_exit - cpu_enter,
            cpu_done - cpu_exit,
        ];
        let mut samples = SAMPLES.as_ref().unwrap().lock().unwrap();
        if samples.len() < samples.capacity() {
            samples.push(Row {
                times: values.map(|d| d.as_nanos() as u64),
                local,
                driver: self.driver,
                claimed: self.claimed,
                start: self.start,
            });
        }
    }
}

pub(crate) fn report() {
    if let Some(samples) = SAMPLES.as_ref() {
        let mut log = std::io::stderr().lock();
        use std::io::Write;
        if let Some(rows) = LazyLock::get(&REPLIES) {
            for row in rows {
                if let (Some((wall, cpu)), Some(received)) = (row.sent.get(), row.received.get()) {
                    let _ = writeln!(
                        log,
                        "unjw reply {} {} {}",
                        wall.as_nanos(),
                        cpu.as_nanos(),
                        received.as_nanos()
                    );
                }
            }
        }
        let mut rows = samples.lock().unwrap();
        let Some(origin) = rows.iter().map(|r| r.start).min() else {
            return;
        };
        for Row { times: [q, a, b, c, d, e, f], local, driver, claimed, start } in rows.drain(..) {
            let _ = writeln!(
                log,
                "unjw phases {q} {a} {b} {c} {d} {e} {f} {} {driver} {} {}",
                u8::from(local),
                (start - origin).as_nanos(),
                claimed.map_or(-1, |d| d.as_nanos() as i128)
            );
        }
    }
}

// I/O can resume before send returns. Give both threads an independent
// slot so neither waits for the other to record a timestamp.
#[derive(Default)]
struct Reply {
    sent: std::sync::OnceLock<(Duration, Duration)>,
    received: std::sync::OnceLock<Duration>,
}

static REPLIES: LazyLock<Vec<Reply>> = LazyLock::new(|| {
    let mut rows = Vec::new();
    rows.resize_with(65536, Reply::default);
    rows
});

#[derive(Clone, Copy)]
struct Stamp {
    index: usize,
    start: Instant,
}

pub(super) fn send_buffered(
    reply: super::ResponseSender,
    mut response: hyper::Response<super::WasiBody>,
) -> bool {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    if SAMPLES.is_none() {
        return reply.send(Ok(response)).is_ok();
    }
    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    let Some(row) = REPLIES.get(index) else {
        return reply.send(Ok(response)).is_ok();
    };
    let stamp = response.extensions_mut().get_or_insert_with(|| Stamp {
        index,
        start: Instant::now(),
    });
    let cpu = super::thread_cpu();
    let start = Instant::now();
    stamp.start = start;
    let ok = reply.send(Ok(response)).is_ok();
    let elapsed = start.elapsed();
    let _ = row.sent.set((elapsed, super::thread_cpu() - cpu));
    ok
}

pub(crate) fn received(response: &mut hyper::Response<super::WasiBody>) {
    if SAMPLES.is_some() {
        let end = Instant::now();
        if let Some(stamp) = response.extensions_mut().remove::<Stamp>() {
            let _ = REPLIES[stamp.index].received.set(end - stamp.start);
        }
    }
}
