//! Bounded, opt-in Linux timing for synchronous HTTP requests. Keep log I/O
//! off the request path: a write after responding can change keep-alive reuse.
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

// Keep counters with the Store, since a driver may run several Stores.
// Exclude nested re-entry into Wasm from the time attributed to imports.
#[cfg(feature = "trace-imports")]
#[derive(Default)]
pub(super) struct Imports {
    depth: usize,
    entered: Option<Duration>,
    cpu: Duration,
    calls: u64,
    pub(super) write_cpu: Duration,
}

#[cfg(feature = "trace-imports")]
impl Imports {
    pub(super) fn enabled(&self) -> bool {
        self.entered.is_some()
    }
}

#[cfg(feature = "trace-imports")]
pub(super) fn install(store: &mut wasmtime::Store<super::Host>) {
    if SAMPLES.is_none() {
        return;
    }
    store.call_hook(|mut state, event| {
        use wasmtime::CallHook::*;
        let t = &mut state.data_mut().imports;
        let now = super::thread_cpu();
        if let Some(start) = t.entered.take() {
            t.cpu += now.saturating_sub(start);
        }
        match event {
            CallingWasm => {
                if t.depth == 0 {
                    t.cpu = Duration::ZERO;
                    t.calls = 0;
                    t.write_cpu = Duration::ZERO;
                }
                t.depth += 1;
            }
            ReturningFromWasm => {
                t.depth -= 1;
                if t.depth > 0 {
                    t.entered = Some(now);
                }
            }
            CallingHost => {
                t.calls += 1;
                t.entered = Some(now);
            }
            ReturningFromHost => {}
        }
        Ok(())
    });
}

struct Row {
    imports: Option<(u64, Duration, Duration)>,
    executor: i32,
    times: [u64; 7],
    local: bool,
    driver: i32,
    client: Client,
    reply: Option<&'static Reply>,
    claimed: Option<Duration>,
    start: Instant,
}

static SAMPLES: LazyLock<Option<Mutex<Vec<Row>>>> = LazyLock::new(|| {
    std::env::var_os("UNJW_TRACE_SERVLET_PHASES").map(|_| Mutex::new(Vec::with_capacity(65536)))
});

#[derive(Clone, Copy)]
struct Client {
    port: u16,
    admitted_ns: u64,
}

#[derive(Clone, Copy)]
struct Queued {
    at: Instant,
    driver: i32,
    claimed: Option<Instant>,
    reply: Option<&'static Reply>,
    client: Client,
}

pub(super) fn reply_slot(extensions: &hyper::http::Extensions) -> Option<&'static Reply> {
    SAMPLES.as_ref()?;
    extensions.get::<Queued>()?.reply
}

pub(crate) fn mark<B>(request: &mut hyper::Request<B>, socket: Option<super::SocketConnection>) {
    if SAMPLES.is_some() {
        // Retain the accepting driver even when execution moves to the owner.
        let driver = rustix::thread::gettid().as_raw_nonzero().get();
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        // Bind both sides before dispatch. Replies and handler completions
        // can arrive in different orders even on the same driver.
        let slot = REPLIES.get(NEXT.fetch_add(1, Ordering::Relaxed));
        // CLOCK_MONOTONIC is shared with the loopback load generator.
        let time = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
        request.extensions_mut().insert(Queued {
            at: Instant::now(),
            driver,
            claimed: None,
            reply: slot,
            client: Client {
                port: socket.map_or(0, |s| s.remote().port()),
                admitted_ns: time.tv_sec as u64 * 1_000_000_000 + time.tv_nsec as u64,
            },
        });
    }
}

pub(crate) fn claimed<B>(request: &mut hyper::Request<B>) {
    if SAMPLES.is_some()
        && let Some(queued) = request.extensions_mut().get_mut::<Queued>()
    {
        queued.claimed = Some(Instant::now());
    }
}

pub(super) struct Sample {
    queue: Duration,
    driver: i32,
    client: Client,
    reply: Option<&'static Reply>,
    claimed: Option<Duration>,
    start: Instant,
    cpu: Duration,
}

pub(super) fn begin<B>(request: &mut hyper::Request<B>) -> Option<Sample> {
    if SAMPLES.is_none() {
        return None;
    }
    let queued = request.extensions().get::<Queued>()?;
    let start = Instant::now();
    Some(Sample {
        queue: start - queued.at,
        driver: queued.driver,
        client: queued.client,
        reply: queued.reply,
        claimed: queued.claimed.map(|claim| start - claim),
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
        _host: &super::Host,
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
                #[cfg(feature = "trace-imports")]
                imports: Some((_host.imports.calls, _host.imports.cpu, _host.imports.write_cpu)),
                #[cfg(not(feature = "trace-imports"))]
                imports: None,
                executor: rustix::thread::gettid().as_raw_nonzero().get(),
                times: values.map(|d| d.as_nanos() as u64),
                local,
                driver: self.driver,
                client: self.client,
                reply: self.reply,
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
                if let (Some((_, wall, cpu)), Some(received)) = (row.sent.get(), row.received.get()) {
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
        for Row { imports, times: [q, a, b, c, d, e, f], local, driver, claimed, start, reply, client, executor } in rows.drain(..) {
            let (handoff, receive) = reply.and_then(|row| {
                let (sent, _, _) = row.sent.get()?;
                Some((sent.duration_since(start).as_nanos() as i128,
                      row.received.get()?.as_nanos() as i128))
            }).unwrap_or((-1, -1));
            let extra = imports.map_or_else(String::new, |(n, d, write)| {
                format!(" {n} {} {}", d.as_nanos(), write.as_nanos())
            });
            let _ = writeln!(
                log,
                "unjw phases {q} {a} {b} {c} {d} {e} {f} {} {driver} {} {} {handoff} {receive} {} {} {executor}{extra}",
                u8::from(local),
                (start - origin).as_nanos(),
                claimed.map_or(-1, |d| d.as_nanos() as i128),
                client.port, client.admitted_ns
            );
        }
    }
}

// I/O can resume before send returns. Give both threads an independent
// slot so neither waits for the other to record a timestamp.
#[derive(Default)]
pub(super) struct Reply {
    sent: std::sync::OnceLock<(Instant, Duration, Duration)>,
    received: std::sync::OnceLock<Duration>,
}

static REPLIES: LazyLock<Vec<Reply>> = LazyLock::new(|| {
    let mut rows = Vec::new();
    rows.resize_with(65536, Reply::default);
    rows
});

#[derive(Clone, Copy)]
struct Stamp {
    row: &'static Reply,
    start: Instant,
}

pub(super) fn send_buffered(
    row: Option<&'static Reply>,
    reply: super::ResponseSender,
    mut response: hyper::Response<super::WasiBody>,
) -> bool {
    let Some(row) = row else {
        return reply.send(Ok(response)).is_ok();
    };
    let stamp = response.extensions_mut().get_or_insert_with(|| Stamp {
        row,
        start: Instant::now(),
    });
    let cpu = super::thread_cpu();
    let start = Instant::now();
    stamp.start = start;
    let ok = reply.send(Ok(response)).is_ok();
    let elapsed = start.elapsed();
    let _ = row.sent.set((start, elapsed, super::thread_cpu() - cpu));
    ok
}

pub(crate) fn received(response: &mut hyper::Response<super::WasiBody>) {
    if SAMPLES.is_some() {
        let end = Instant::now();
        if let Some(stamp) = response.extensions_mut().remove::<Stamp>() {
            let _ = stamp.row.received.set(end - stamp.start);
        }
    }
}
