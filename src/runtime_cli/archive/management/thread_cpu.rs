//! Native CPU time charged to the Java continuation running in each interval.

use crate::runtime_cli::MutexExt;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread::{self, ThreadId},
};

use unjw::wasm::archive_runtime::{self as abi, Import, management::*};
use wasmtime::{Caller, Linker, Result};

use super::super::Runtime;

const MAIN: i64 = 1;

#[derive(Clone, Copy, Default)]
struct Times {
    total: i64,
    user: i64,
}

impl Times {
    fn since(self, earlier: Self) -> Self {
        let total = self.total.saturating_sub(earlier.total).max(0);
        let user = self.user.saturating_sub(earlier.user).max(0);
        Self { total, user }
    }

    fn add(self, more: Self) -> Self {
        Self {
            total: self.total.saturating_add(more.total),
            user: self.user.saturating_add(more.user),
        }
    }
}

struct Interval {
    java_id: i64,
    native: ThreadId,
    start: Times,
}

impl Interval {
    fn elapsed(&self) -> Option<Times> {
        if self.native == thread::current().id() {
            sample().map(|now| now.since(self.start))
        } else {
            None
        }
    }
}

struct State {
    supported: bool,
    enabled: bool,
    invocations: usize,
    active: Option<Interval>,
    totals: HashMap<i64, Times>,
}

impl State {
    fn new() -> Self {
        let supported = sample().is_some();
        Self {
            supported,
            enabled: supported,
            invocations: 0,
            active: None,
            totals: HashMap::new(),
        }
    }

    fn change_thread(&mut self, java_id: Option<i64>) {
        if let Some(interval) = self.active.take()
            && let Some(elapsed) = interval.elapsed()
        {
            let total = self.totals.entry(interval.java_id).or_default();
            *total = total.add(elapsed);
        }
        if self.supported
            && let Some(java_id) = java_id
            && let Some(start) = sample()
        {
            self.active = Some(Interval {
                java_id,
                native: thread::current().id(),
                start,
            });
        }
    }

    fn time(&self, java_id: i64, user: bool) -> i64 {
        if !self.enabled {
            return -1;
        }
        let total = self.totals.get(&java_id).copied().unwrap_or_default();
        let measured = self
            .active
            .as_ref()
            .filter(|interval| interval.java_id == java_id)
            .and_then(Interval::elapsed)
            .map_or(total, |elapsed| total.add(elapsed));
        if user {
            measured.user.min(measured.total)
        } else {
            measured.total
        }
    }
}

pub(in crate::runtime_cli) struct Tracking(Arc<Mutex<State>>);

impl Tracking {
    pub(in crate::runtime_cli) fn new() -> Self {
        Self(Arc::new(Mutex::new(State::new())))
    }

    pub(in crate::runtime_cli) fn enter(&self) -> Invocation {
        let mut state = self.0.lock_unpoisoned();
        if state.invocations == 0 {
            state.change_thread(Some(MAIN));
        }
        state.invocations += 1;
        Invocation(Arc::clone(&self.0))
    }
}

pub(in crate::runtime_cli) struct Invocation(Arc<Mutex<State>>);

impl Drop for Invocation {
    fn drop(&mut self) {
        let mut state = self.0.lock_unpoisoned();
        state.invocations -= 1;
        if state.invocations == 0 {
            state.change_thread(None);
        }
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ThreadCpuMetric.name(),
        move |mut caller: Caller<'_, T>, operation: i32, argument: i64| -> i64 {
            let Some(metrics) = &runtime(caller.data_mut()).thread_cpu else {
                return if operation == THREAD_CPU_SUPPORTED {
                    0
                } else {
                    -1
                };
            };
            let mut state = metrics.0.lock_unpoisoned();
            match operation {
                THREAD_CPU_SUPPORTED => i64::from(state.supported),
                THREAD_CPU_ENABLED => i64::from(state.enabled),
                THREAD_CPU_SET_ENABLED => {
                    state.enabled = state.supported && argument != 0;
                    0
                }
                THREAD_CPU_TOTAL | THREAD_CPU_USER => {
                    state.time(argument, operation == THREAD_CPU_USER)
                }
                _ => -1,
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ThreadCpuSchedule.name(),
        move |mut caller: Caller<'_, T>, phase: i32, java_id: i64| {
            if let Some(metrics) = &runtime(caller.data_mut()).thread_cpu {
                let mut state = metrics.0.lock_unpoisoned();
                match phase {
                    THREAD_CPU_RESUME => state.change_thread(Some(java_id)),
                    THREAD_CPU_PAUSE => state.change_thread(None),
                    THREAD_CPU_END => {
                        state.change_thread(None);
                        state.totals.remove(&java_id);
                    }
                    _ => {}
                }
            }
        },
    )?;
    Ok(())
}

// Linux exposes a high resolution total and a separate user time for the
// running native thread. Both clocks exclude time spent asleep or descheduled.
#[cfg(target_os = "linux")]
fn sample() -> Option<Times> {
    use std::mem::MaybeUninit;

    let mut usage = MaybeUninit::<libc::rusage>::uninit();
    // rustix exposes the total CPU clock but not per-thread user time.
    // SAFETY: getrusage initializes the output on success only.
    let user = unsafe {
        if libc::getrusage(libc::RUSAGE_THREAD, usage.as_mut_ptr()) != 0 {
            return None;
        }
        usage.assume_init().ru_utime
    };
    use rustix::time::{ClockId, DynamicClockId, clock_gettime_dynamic};
    let total = clock_gettime_dynamic(DynamicClockId::Known(ClockId::ThreadCPUTime)).ok()?;
    let nanos = |seconds: i64, fraction| {
        i64::try_from(i128::from(seconds) * 1_000_000_000 + fraction).unwrap_or(i64::MAX)
    };
    Some(Times {
        total: nanos(total.tv_sec, i128::from(total.tv_nsec)),
        user: nanos(i64::from(user.tv_sec), i128::from(user.tv_usec) * 1000),
    })
}

#[cfg(not(target_os = "linux"))]
fn sample() -> Option<Times> {
    None
}
