//! Shared budget for fork/join kernels. A caller always keeps its own lane.
//! Only borrowed slices and scalar values enter the scoped worker jobs.
#[cfg(target_os = "linux")]
mod pressure;
#[cfg(feature = "compiler")]
pub(super) mod range;
pub(super) mod reduction;
mod throughput;
pub(super) use throughput::Throughput;

use rayon_core::{ThreadPool, ThreadPoolBuilder};
use std::{
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

pub(super) static TRACE: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("UNJW_TRACE_COMPUTE").is_some());
static LIMIT: AtomicUsize = AtomicUsize::new(usize::MAX);
static DETACHED: AtomicUsize = AtomicUsize::new(0);
static EXECUTOR: LazyLock<Mutex<Executor>> = LazyLock::new(Default::default);

#[cfg(feature = "compiler")]
pub(super) fn configure(limit: Option<std::num::NonZeroUsize>) {
    LIMIT.store(limit.map_or(usize::MAX, |v| v.get()), Ordering::Relaxed);
}

pub(super) fn cpu_limit() -> usize {
    LIMIT.load(Ordering::Relaxed)
}

#[derive(Default)]
struct Executor {
    pool: Option<ThreadPool>,
    sampled: Option<Instant>,
    prefetch_requested: bool,
    capacity: usize,
    sequence: i32,
    trials: std::collections::VecDeque<(Work, Trial)>,
    #[cfg(target_os = "linux")]
    previous: Option<Usage>,
    #[cfg(target_os = "linux")]
    pressure: pressure::Pressure,
    #[cfg(target_os = "linux")]
    peak_lanes: usize,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
struct Usage {
    idle: u64,
    total: u64,
    cpus: rustix::thread::CpuSet,
    process: Duration,
    wall: Instant,
}

#[cfg(target_os = "linux")]
fn process_cpu() -> Duration {
    use rustix::time::{ClockId, clock_gettime};
    let time = clock_gettime(ClockId::ProcessCPUTime);
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

pub(super) fn transfer<R>(kind: &str, bytes: usize, copy: impl FnOnce() -> R) -> R {
    let start = TRACE.then(Instant::now);
    let result = copy();
    if let Some(start) = start {
        eprintln!(
            "unjw transfer kind={kind} bytes={bytes} transfer_us={}",
            start.elapsed().as_micros()
        );
    }
    result
}

#[cfg(target_os = "linux")]
impl Usage {
    // Count only CPUs in our affinity mask, including sparse masks.
    fn sample() -> Option<Self> {
        let set = rustix::thread::sched_getaffinity(None).ok()?;
        let mut sum = Self {
            process: process_cpu(),
            wall: Instant::now(),
            idle: 0,
            total: 0,
            cpus: rustix::thread::CpuSet::new(),
        };
        let stat = std::fs::read_to_string("/proc/stat").ok()?;
        for line in stat
            .lines()
            .skip(1)
            .take_while(|line| line.starts_with("cpu"))
        {
            let mut fields = line[3..].split_ascii_whitespace();
            let id: usize = fields.next()?.parse().ok()?;
            if id >= rustix::thread::CpuSet::MAX_CPU || !set.is_set(id) {
                continue;
            }
            for (index, field) in fields.take(8).enumerate() {
                let ticks: u64 = field.parse().ok()?;
                sum.total += ticks;
                if index == 3 || index == 4 {
                    sum.idle += ticks;
                }
            }
            sum.cpus.set(id);
        }
        (sum.cpus.count() > 0).then_some(sum)
    }

    fn available(self, old: Self, active: usize) -> Option<usize> {
        if self.cpus != old.cpus {
            return None;
        }
        let elapsed = self.total.checked_sub(old.total)?;
        let idle = self.idle.checked_sub(old.idle)?;
        let interval = self.wall.checked_duration_since(old.wall)?.as_secs_f64();
        if elapsed == 0 || idle > elapsed || interval <= 0.0 {
            return None;
        }
        // Discount our own work, otherwise a busy pool appears to be
        // competing with itself and repeatedly shrinks and grows.
        let used = self.process.checked_sub(old.process)?.as_secs_f64() / interval;
        let spare = idle as f64 * self.cpus.count() as f64 / elapsed as f64;
        let available = (spare + used.min(active as f64)).round() as usize;
        Some(available.max(1).min(self.cpus.count() as usize))
    }
}

const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);

struct Load {
    at: Instant,
    hardware: usize,
    #[cfg(target_os = "linux")]
    usage: Option<Usage>,
    #[cfg(target_os = "linux")]
    pressure: Vec<pressure::Counters>,
}

impl Load {
    fn read(at: Instant) -> Self {
        Self {
            at,
            hardware: std::thread::available_parallelism().map_or(1, |n| n.get()),
            #[cfg(target_os = "linux")]
            usage: Usage::sample(),
            #[cfg(target_os = "linux")]
            pressure: pressure::sample().unwrap_or_default(),
        }
    }
}

// A scheduler with an existing owner thread can prefetch the next load
// reading. One outstanding ticket bounds the queue even if the owner is
// blocked. A cancelled ticket cannot suppress a synchronous refresh.
static PREFETCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(super) struct Refresh {
    previous: Instant,
    #[cfg(target_os = "linux")]
    affinity: rustix::thread::CpuSet,
}

impl Drop for Refresh {
    fn drop(&mut self) {
        PREFETCH.store(false, Ordering::Release);
    }
}

impl Refresh {
    pub(super) fn run(self) {
        let now = Instant::now();
        if now.duration_since(self.previous) >= SAMPLE_INTERVAL {
            return;
        }
        let reading = Load::read(now);
        #[cfg(target_os = "linux")]
        if reading.usage.is_none_or(|sample| sample.cpus != self.affinity) {
            return;
        }
        if let Ok(mut executor) = EXECUTOR.try_lock()
            && executor.sampled == Some(self.previous)
        {
            executor.apply(reading);
            if *TRACE {
                eprintln!("unjw load source=owner elapsed_us={}", now.elapsed().as_micros());
            }
        }
    }
}

impl Executor {
    fn prefetch(&mut self, now: Instant) -> Option<Box<Refresh>> {
        let previous = self.sampled?;
        let age = now.duration_since(previous);
        // Allow a tenth of an interval for queueing and filesystem I/O.
        if age < SAMPLE_INTERVAL - SAMPLE_INTERVAL / 10
            || age >= SAMPLE_INTERVAL
            || self.prefetch_requested
            || PREFETCH.load(Ordering::Acquire)
        {
            return None;
        }
        #[cfg(target_os = "linux")]
        let affinity = rustix::thread::sched_getaffinity(None).ok()?;
        PREFETCH
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .ok()?;
        // An owner that has lent its own lane may decline this ticket.
        // Do not retry on every admission while the pool is saturated.
        self.prefetch_requested = true;
        Some(Box::new(Refresh {
            previous,
            #[cfg(target_os = "linux")]
            affinity,
        }))
    }

    fn refresh(&mut self, now: Instant) {
        if self.sampled.is_some_and(|t| now.duration_since(t) < SAMPLE_INTERVAL) {
            return;
        }
        self.apply(Load::read(now));
        if *TRACE {
            eprintln!("unjw load source=caller elapsed_us={}", now.elapsed().as_micros());
        }
    }

    fn apply(&mut self, reading: Load) {
        let now = reading.at;
        let capacity = reading.hardware;
        #[cfg(target_os = "linux")]
        let capacity = {
            let hardware = capacity;
            let mut capacity = hardware;
            let sample = reading.usage;
            // Idle helpers are retained between calls. Count lanes actually
            // dispatched during the interval, not the size of the pool.
            let outstanding = 1 + DETACHED.load(Ordering::Acquire);
            let active = std::mem::replace(&mut self.peak_lanes, outstanding).max(outstanding);
            if let (Some(new), Some(old)) = (sample, self.previous) {
                if new.cpus != old.cpus {
                    // Helpers inherit the caller's affinity at creation. Even a
                    // same-sized replacement mask needs fresh helpers.
                    self.pool = None;
                    self.trials.clear();
                } else if let Some(free) = new.available(old, active) {
                    capacity = capacity.min(free);
                }
            }
            if *TRACE && let (Some(a), Some(b)) = (self.previous, sample) {
                eprintln!(
                    "unjw usage interval_us={} process_cpu_us={}",
                    b.wall.saturating_duration_since(a.wall).as_micros(),
                    b.process.saturating_sub(a.process).as_micros()
                );
            }
            self.previous = sample;
            let available = capacity;
            capacity = available.min(self.pressure.update(hardware, active, reading.pressure));
            if *TRACE {
                eprintln!(
                    "unjw capacity available={available} peak_lanes={active} after_cgroup={capacity}"
                );
            }
            capacity
        };
        self.sampled = Some(now);
        self.prefetch_requested = false;
        if self.capacity != capacity {
            self.trials.clear();
        }
        self.capacity = capacity;
    }

    fn reserve_pool(&mut self, requested: usize, cap: usize) -> Option<usize> {
        let limit = self.capacity.min(cap);
        let lanes = requested.min(limit);
        let current = self
            .pool
            .as_ref()
            .map_or(1, |p| p.current_num_threads() + 1);
        if current > limit || current < lanes {
            self.pool = None;
            if lanes > 1 {
                self.pool = ThreadPoolBuilder::new()
                    .thread_name(|i| format!("unjw-compute-{i}"))
                    .num_threads(lanes - 1)
                    .build()
                    .ok();
            }
        }
        self.pool.as_ref().map(|_| lanes)
    }

    // Detached jobs reserve one lane each before submission. Retain idle
    // helpers across transient load changes, without widening admission.
    // Scoped algorithms may use every worker and still need reserve_pool.
    fn reserve_detached(&mut self, lanes: usize, cap: usize) -> bool {
        if lanes > self.capacity.min(cap) {
            return false;
        }
        if let Some(pool) = &self.pool {
            let width = pool.current_num_threads() + 1;
            if (lanes..=cap).contains(&width) {
                return true;
            }
        }
        // Grow in small batches when starting or expanding the pool.
        self.reserve_pool(lanes.max(4), cap).is_some()
    }

    fn run<R>(
        &mut self,
        requested: usize,
        cap: usize,
        work: impl FnOnce(&ThreadPool, usize) -> R,
    ) -> Option<R> {
        let lanes = self.reserve_pool(requested, cap)?;
        let pool = self.pool.as_ref()?;
        #[cfg(target_os = "linux")]
        {
            self.peak_lanes = self.peak_lanes.max(lanes);
        }
        Some(work(pool, lanes))
    }
}

// Only compare calls with the same operation, element type and size.
// Never replay a calculation to obtain a timing sample.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Work {
    // Java short and char share u16 storage but have different comparators.
    Sort(u8, usize),
    IntArray(i32, usize),
    IntMap(usize),
    IntSum(usize),
    IntDot(usize),
    #[cfg(feature = "compiler")]
    IntRange(u64, usize),
    Matrix(usize),
}

impl Work {
    fn name(self) -> &'static str {
        match self {
            Self::Sort(..) => "sort",
            Self::IntArray(..) => "int-array",
            Self::IntMap(_) => "int-map",
            Self::IntDot(_) => "int-dot",
            Self::IntSum(_) => "int-sum",
            #[cfg(feature = "compiler")]
            Self::IntRange(..) => "int-range",
            Self::Matrix(_) => "matrix",
        }
    }

    fn minimum(self) -> usize {
        // Only sort has its actual serial implementation inside the host.
        // A one-lane host kernel would not measure the Wasm fallback.
        if matches!(self, Self::Sort(..)) { 1 } else { 2 }
    }
}

// A timed kernel returns a positive ticket after committing its result or
// a negative ticket to request the original Wasm path. Zero and one retain
// the ordinary unmeasured fallback/success semantics.
struct Pending {
    ticket: i32,
    start: Instant,
    lanes: usize,
}

struct Trial {
    timed: bool,
    pending: Option<Pending>,
    ceiling: usize,
    best: usize,
    candidate: usize,
    samples: [Duration; 6],
    count: usize,
    cooldown: usize,
}

impl Trial {
    fn new(ceiling: usize) -> Self {
        Self {
            ceiling,
            timed: false,
            pending: None,
            best: ceiling,
            candidate: ceiling - 1,
            samples: [Duration::ZERO; 6],
            count: 0,
            cooldown: 0,
        }
    }

    fn lanes(&self) -> usize {
        if self.cooldown == 0 && self.count % 2 == 1 {
            self.candidate
        } else {
            self.best
        }
    }

    fn record(&mut self, elapsed: Duration, minimum: usize) {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return;
        }
        // Interleave samples to limit bias from changes in background load.
        let index = self.count / 2 + 3 * (self.count % 2);
        self.samples[index] = elapsed;
        self.count += 1;
        if self.count != 6 {
            return;
        }
        self.samples[..3].sort_unstable();
        self.samples[3..].sort_unstable();
        let (small, large) = if self.best < self.candidate {
            (self.samples[1], self.samples[4])
        } else {
            (self.samples[4], self.samples[1])
        };
        // Prefer fewer lanes unless the extra lane saves at least 5%.
        let faster = large.as_nanos() * 100 <= small.as_nanos() * 95;
        let high = self.best.max(self.candidate);
        let low = self.best.min(self.candidate);
        self.best = if faster { high } else { low };
        let direction = if faster { 1 } else { -1 };
        self.candidate = self.best.saturating_add_signed(direction);
        if !(minimum..=self.ceiling).contains(&self.candidate) {
            self.candidate = if faster { low } else { high };
        }
        self.count = 0;
        self.cooldown = 12;
    }
}

impl Executor {
    fn trial(&mut self, key: Work, ceiling: usize) -> &mut Trial {
        if let Some(index) = self.trials.iter().position(|(work, _)| *work == key) {
            let (_, trial) = self.trials.remove(index).unwrap();
            if trial.ceiling == ceiling {
                self.trials.push_front((key, trial));
                return &mut self.trials[0].1;
            }
        }
        self.trials.truncate(15);
        self.trials.push_front((key, Trial::new(ceiling)));
        &mut self.trials[0].1
    }
}

// A failed sample means another operation owns the pool. Keep any
// previous tuning decision, but do not admit new work without a fresh check.
pub(super) fn available_lanes() -> Option<usize> {
    let cap = cpu_limit();
    if cap < 2 {
        return Some(1);
    }
    Some(LaneBudget::sample()?.0.capacity.min(cap))
}

/// CPU reservations for work already scheduled on another executor.
/// One caller owns the group and serializes admission and completion.
/// When that caller is idle, the group can also use its reserved lane.
#[derive(Default)]
pub(super) struct LaneGroup {
    helpers: Vec<BorrowedLane>,
    lent: bool,
}

struct BorrowedLane;

impl Drop for BorrowedLane {
    fn drop(&mut self) {
        DETACHED.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Sample before locking the caller's work queue. Hold the budget only
/// through admission, so a concurrent fork cannot spend the same capacity.
pub(super) struct LaneBudget(std::sync::MutexGuard<'static, Executor>);

impl LaneBudget {
    pub(super) fn sample() -> Option<Self> {
        let mut executor = EXECUTOR.try_lock().ok()?;
        executor.refresh(Instant::now());
        Some(Self(executor))
    }

    pub(super) fn sample_with_prefetch(ticket: &mut Option<Box<Refresh>>) -> Option<Self> {
        let mut executor = EXECUTOR.try_lock().ok()?;
        let now = Instant::now();
        executor.refresh(now);
        *ticket = executor.prefetch(now);
        Some(Self(executor))
    }

    pub(super) fn acquire(mut self, group: &mut LaneGroup, caller_idle: bool) -> bool {
        let capacity = self.0.capacity.min(cpu_limit());
        group.reserve(caller_idle, &mut self.0, capacity)
    }
}

impl LaneGroup {
    pub(super) fn caller_lent(&self) -> bool {
        self.lent
    }

    fn reserve(&mut self, caller_idle: bool, _executor: &mut Executor, capacity: usize) -> bool {
        let outstanding = DETACHED.load(Ordering::Acquire);
        if outstanding + 2 <= capacity {
            DETACHED.fetch_add(1, Ordering::AcqRel);
            self.helpers.push(BorrowedLane);
            #[cfg(target_os = "linux")]
            {
                _executor.peak_lanes = _executor.peak_lanes.max(outstanding + 2);
            }
            true
        } else if caller_idle && !self.lent && outstanding != 0
            && outstanding == self.helpers.len() && outstanding < capacity
        {
            // DETACHED already leaves one lane for the caller. Never
            // transfer it while another group has work in flight.
            self.lent = true;
            true
        } else {
            false
        }
    }

    /// Reservations are interchangeable. The first completion returns
    /// the caller lane, regardless of which job originally borrowed it.
    pub(super) fn release(&mut self) {
        if !std::mem::take(&mut self.lent) {
            self.helpers.pop().expect("missing CPU reservation");
        }
    }
}

pub(super) fn can_submit(parked: usize) -> bool {
    available_lanes().is_some_and(|lanes| DETACHED.load(Ordering::Acquire).max(parked) + 1 < lanes)
}

// One lazily allocated mailbox per owner. Admission bounds outstanding
// work. Workers never block on delivery, including during shutdown.
pub(super) struct Completions<K, R>(Option<(
    std::sync::mpsc::Sender<(K, Option<R>)>,
    std::sync::mpsc::Receiver<(K, Option<R>)>,
)>);

impl<K, R> Default for Completions<K, R> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K: Send + 'static, R: Send + 'static> Completions<K, R> {
    pub(super) fn sender(&mut self, key: K) -> impl FnOnce(Option<R>) + Send + 'static + use<K, R> {
        let tx = self.0.get_or_insert_with(std::sync::mpsc::channel).0.clone();
        move |result| {
            let _ = tx.send((key, result));
        }
    }

    pub(super) fn receiver(&self) -> &std::sync::mpsc::Receiver<(K, Option<R>)> {
        &self.0.as_ref().expect("pending computation").1
    }
}

/// Reserve one helper while the caller runs another unit of work. Snapshot
/// creation only runs after admission. No borrowed Store data can escape.
pub(super) fn submit<T: Send + 'static, R: Send + 'static, E>(
    snapshot: impl FnOnce() -> Result<Option<T>, E>,
    compute: impl FnOnce(T) -> Option<R> + Send + 'static,
    complete: impl FnOnce(Option<R>) + Send + 'static,
) -> Result<bool, E> {
    let cap = LIMIT.load(Ordering::Relaxed);
    let Ok(mut executor) = EXECUTOR.try_lock() else {
        return Ok(false);
    };
    if cap < 2 {
        return Ok(false);
    }
    executor.refresh(Instant::now());
    let lanes = DETACHED.load(Ordering::Acquire) + 2;
    if !executor.reserve_detached(lanes, cap) {
        return Ok(false);
    }
    let Some(input) = snapshot()? else {
        return Ok(false);
    };
    let previous = DETACHED.fetch_add(1, Ordering::AcqRel);
    #[cfg(target_os = "linux")]
    {
        executor.peak_lanes = executor.peak_lanes.max(previous + 2);
    }
    debug_assert!(previous + 2 <= lanes);
    let queued = TRACE.then(Instant::now);
    executor.pool.as_ref().unwrap().spawn(move || {
        let delay = queued.map(|start| start.elapsed());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| compute(input)));
        DETACHED.fetch_sub(1, Ordering::AcqRel);
        complete(result.ok().flatten());
        if let Some(delay) = delay {
            eprintln!("unjw compute handoff_us={}", delay.as_micros());
        }
    });
    Ok(true)
}

/// Never block a nested or competing caller waiting for extra lanes.
/// None means the callback was never entered, so serial fallback is safe.
pub(super) fn try_parallel<R>(
    key: Work,
    requested: usize,
    work: impl FnOnce(&ThreadPool, usize) -> R,
) -> Option<R> {
    dispatch(key, requested, None, work)
}

pub(super) fn dispatch<R>(
    key: Work,
    requested: usize,
    mut ticket: Option<&mut i32>,
    work: impl FnOnce(&ThreadPool, usize) -> R,
) -> Option<R> {
    let timed = ticket.is_some();
    let minimum = if timed { 1 } else { key.minimum() };
    let operation = key.name();
    let cap = LIMIT.load(Ordering::Relaxed);
    let start = TRACE.then(Instant::now);
    let mut lanes = 1;
    let mut reason = "limit";
    let result = if requested.min(cap) < 2 {
        None
    } else if let Ok(mut executor) = EXECUTOR.try_lock()
        && DETACHED.load(Ordering::Acquire) == 0
    {
        reason = "capacity";
        executor.refresh(Instant::now());
        let ceiling = executor.capacity.min(cap).min(requested);
        let tune = ceiling > minimum;
        // A serial sort probe still needs an existing pool to enter run().
        if executor.pool.is_none() {
            executor.trials.clear();
        }
        let target = if tune {
            let trial = executor.trial(key, ceiling);
            if trial.timed != timed {
                *trial = Trial::new(ceiling);
                trial.timed = timed;
            }
            // A trap, cancellation or overlapping call can leave a sample
            // unfinished. Never let a late completion affect the next trial.
            trial.pending = None;
            trial.lanes()
        } else {
            ceiling
        };
        let mut elapsed = None;
        let begin = Instant::now();
        let result = if timed && target == 1 && tune {
            reason = "wasm";
            None
        } else {
            executor.run(target, cap, |pool, n| {
                lanes = n;
                reason = if n == 1 {
                    "serial"
                } else if n < ceiling {
                    "feedback"
                } else {
                    "parallel"
                };
                let before = Instant::now();
                let result = work(pool, n);
                elapsed = Some(before.elapsed());
                result
            })
        };
        if tune && lanes == target {
            if let Some(out) = ticket.take() {
                executor.sequence = executor.sequence.checked_add(1).unwrap_or(2).max(2);
                *out = if lanes == 1 {
                    -executor.sequence
                } else {
                    executor.sequence
                };
                executor.trials[0].1.pending = Some(Pending {
                    ticket: *out,
                    start: begin,
                    lanes,
                });
            } else if let Some(time) = elapsed {
                executor.trials[0].1.record(time, minimum);
            }
        }
        result
    } else {
        reason = "busy";
        None
    };
    if let Some(start) = start {
        eprintln!(
            "unjw compute {operation} lanes={lanes} reason={reason} dispatch_us={}",
            start.elapsed().as_micros()
        );
    }
    result
}

// Never retain the pool lock while Wasm executes. A missed sample can
// safely be discarded, since it has no bearing on the computed result.
pub(super) fn finish(ticket: i32) {
    let end = Instant::now();
    if let Ok(mut executor) = EXECUTOR.try_lock() {
        executor.complete(ticket, end);
    }
}

impl Executor {
    fn complete(&mut self, ticket: i32, end: Instant) {
        for (key, trial) in &mut self.trials {
            if trial.pending.as_ref().is_some_and(|p| p.ticket == ticket) {
                let pending = trial.pending.take().unwrap();
                let time = end.duration_since(pending.start);
                trial.record(time, 1);
                if *TRACE {
                    eprintln!(
                        "unjw sample {} lanes={} total_us={}",
                        key.name(),
                        pending.lanes,
                        time.as_micros()
                    );
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_prefetch_is_bounded_and_never_extends_the_deadline() {
        let start = Instant::now();
        let mut executor = Executor::default();
        assert!(executor.prefetch(start).is_none());
        executor.sampled = Some(start);
        assert!(executor.prefetch(start + SAMPLE_INTERVAL / 2).is_none());
        let near = start + SAMPLE_INTERVAL - Duration::from_millis(1);
        let ticket = executor.prefetch(near).unwrap();
        assert!(executor.prefetch(near).is_none());
        drop(ticket);
        assert!(executor.prefetch(near).is_none());
        let deadline = start + SAMPLE_INTERVAL;
        executor.refresh(deadline);
        assert_eq!(executor.sampled, Some(deadline));
        assert!(executor.prefetch(deadline + SAMPLE_INTERVAL).is_none());
        assert!(executor.prefetch(near + SAMPLE_INTERVAL).is_some());
    }

    #[test]
    fn idle_caller_lane_returns_on_first_completion() {
        let _guard = EXECUTOR.lock().unwrap();
        let mut executor = Executor::default();
        let mut group = LaneGroup::default();
        let mut other = LaneGroup::default();
        assert!(!group.reserve(true, &mut executor, 1));
        assert!(group.reserve(false, &mut executor, 2));
        assert!(!group.reserve(false, &mut executor, 2));
        assert!(!other.reserve(true, &mut executor, 2));
        assert!(!group.reserve(true, &mut executor, 1));
        assert!(group.reserve(true, &mut executor, 2));
        assert!(group.caller_lent());
        assert!(!group.reserve(true, &mut executor, 2));
        group.release();
        assert!(!group.caller_lent());
        assert_eq!(DETACHED.load(Ordering::Acquire), 1);
        assert!(other.reserve(true, &mut executor, 3));
        assert!(!group.reserve(true, &mut executor, 3));
        drop(other);
        group.release();
        assert_eq!(DETACHED.load(Ordering::Acquire), 0);
    }

    #[test]
    fn completion_is_once_only_and_must_match_the_current_ticket() {
        let mut executor = Executor::default();
        let key = Work::IntDot(1 << 20);
        let start = Instant::now();
        let end = start + Duration::from_millis(5);
        let trial = executor.trial(key, 2);
        trial.timed = true;
        trial.pending = Some(Pending {
            ticket: 2,
            start,
            lanes: 2,
        });
        executor.complete(3, end);
        assert_eq!(executor.trial(key, 2).count, 0);
        executor.complete(2, end);
        executor.complete(2, end);
        let trial = executor.trial(key, 2);
        assert_eq!(trial.count, 1);
        assert_eq!(trial.lanes(), 1);
        trial.pending = Some(Pending {
            ticket: -3,
            start,
            lanes: 1,
        });
        executor.complete(2, end);
        executor.complete(-3, end);
        let trial = executor.trial(key, 2);
        assert_eq!(trial.count, 2);
        assert_eq!(trial.samples[3], Duration::from_millis(5));
        assert_eq!(trial.lanes(), 2);
    }

    #[test]
    fn feedback_reduces_then_recovers_without_replaying() {
        let mut trial = Trial::new(2);
        for (lanes, ms) in [(2, 99), (1, 100), (2, 98), (1, 100), (2, 1), (1, 200)] {
            assert_eq!(trial.lanes(), lanes);
            trial.record(Duration::from_millis(ms), 1);
        }
        for _ in 0..12 {
            assert_eq!(trial.lanes(), 1);
            trial.record(Duration::from_millis(10), 1);
        }
        for _ in 0..3 {
            assert_eq!(trial.lanes(), 1);
            trial.record(Duration::from_millis(10), 1);
            assert_eq!(trial.lanes(), 2);
            trial.record(Duration::from_millis(6), 1);
        }
        assert_eq!(trial.lanes(), 2);
    }

    #[test]
    fn feedback_is_bounded_and_respects_capacity() {
        let mut executor = Executor::default();
        for n in 128..=1024 {
            executor
                .trial(Work::Matrix(n), 4)
                .record(Duration::from_millis(1), 2);
        }
        assert_eq!(executor.trials.len(), 16);
        let key = Work::Matrix(1024);
        assert_eq!(executor.trial(key, 4).lanes(), 3);
        assert_eq!(executor.trial(key, 2).lanes(), 2);
        let mut trial = Trial::new(4);
        for _ in 0..100 {
            assert!((2..=4).contains(&trial.lanes()));
            trial.record(Duration::from_millis(10), 2);
        }
        assert_eq!(trial.best, 2);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pool_reservation_does_not_count_idle_threads() {
        let mut e = Executor {
            capacity: 4,
            ..Default::default()
        };
        assert_eq!(e.reserve_pool(4, 4), Some(4));
        assert_eq!(e.peak_lanes, 0);
        assert_eq!(e.run(2, 4, |_, lanes| lanes), Some(2));
        assert_eq!(e.peak_lanes, 2);
    }

    #[test]
    fn detached_budget_changes_reuse_idle_workers() {
        let mut executor = Executor { capacity: 4, ..Default::default() };
        let workers = |e: &Executor| {
            e.pool.as_ref().unwrap().broadcast(|_| std::thread::current().id())
        };
        assert!(executor.reserve_detached(2, 4));
        let original = workers(&executor);
        assert_eq!(original.len(), 3);
        executor.capacity = 2;
        assert!(!executor.reserve_detached(3, 4));
        assert!(executor.reserve_detached(2, 4));
        assert_eq!(workers(&executor), original);
        executor.capacity = 4;
        assert!(executor.reserve_detached(4, 4));
        assert_eq!(workers(&executor), original);
        // An explicit cap still shrinks the pool.
        assert!(executor.reserve_detached(2, 2));
        assert_eq!(workers(&executor).len(), 1);
    }

    #[test]
    fn cap_and_reuse() {
        let mut e = Executor {
            sampled: Some(Instant::now()),
            capacity: 8,
            ..Default::default()
        };
        assert_eq!(e.run(4, 1, |_, _| ()), None);
        let first = e
            .run(6, 3, |pool, n| {
                assert_eq!(n, 3);
                assert_eq!(pool.current_num_threads(), 2);
                pool.broadcast(|_| std::thread::current().id())
            })
            .unwrap();
        assert_eq!(
            e.run(2, 3, |pool, n| {
                assert_eq!(n, 2);
                pool.broadcast(|_| std::thread::current().id())
            })
            .unwrap(),
            first
        );
        assert!(e.run(4, 1, |_, _| ()).is_none());
        assert!(e.pool.is_none());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn pressure_reduces_parallelism() {
        let mut cpus = rustix::thread::CpuSet::new();
        for id in [0, 2, 4, 6] {
            cpus.set(id);
        }
        let old = Usage {
            idle: 100,
            total: 200,
            cpus,
            process: Duration::ZERO,
            wall: Instant::now(),
        };
        let new = Usage {
            total: 600,
            wall: old.wall + Duration::from_secs(1),
            process: Duration::from_secs(2),
            ..old
        };
        assert_eq!(new.available(old, 3), Some(2));
        assert_eq!(Usage { idle: 300, ..new }.available(old, 1), Some(3));
        assert_eq!(old.available(old, 1), None);
        let busy = Usage {
            process: Duration::ZERO,
            ..new
        };
        assert_eq!(busy.available(old, 4), Some(1));
        let recovered = Usage {
            idle: busy.idle + 400,
            total: busy.total + 400,
            wall: busy.wall + Duration::from_secs(1),
            ..busy
        };
        assert_eq!(recovered.available(busy, 1), Some(4));
        assert_eq!(Usage { idle: 501, ..busy }.available(old, 4), None);
        cpus.unset(2);
        cpus.set(3);
        assert_eq!(Usage { cpus, ..new }.available(old, 4), None);
    }
}
