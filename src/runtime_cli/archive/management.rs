mod baggage;
pub(super) mod memory;
mod object_name;
mod permission;
mod rmi;
pub(super) mod runtime;
mod service_url;
pub(super) mod thread_cpu;
mod trace;

use std::collections::{BTreeMap, BTreeSet};

use unjw::wasm::archive_runtime::{self as abi, Import, management::*};
use wasmtime::{
    ArrayRef, ArrayRefPre, AsContext, Caller, EqRef, Linker, Result, Rooted, Val, WeakGcRef, ensure,
};

use super::Runtime;
use crate::runtime_cli::{container_metrics, native_memory::read_load_average};

#[derive(Default)]
pub(super) struct Measurements {
    cgroup: Option<container_metrics::Snapshot>,
    #[cfg(target_os = "linux")]
    system_cpu: Option<(u64, u64)>,
    #[cfg(target_os = "linux")]
    process_cpu: Option<(std::time::Instant, i64)>,
}

#[derive(Default)]
pub(super) struct Synchronizers {
    held: BTreeMap<i64, Vec<WeakGcRef>>,
    epoch: u64,
}

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!([JmxNameInt, JmxNameParse, JmxNameText], |l, _, _, _| {
            object_name::link(l)
        }),
        service!([JmxPermission], |l, _, _, _| permission::link(l)),
        service!([JmxRestoreUrl, JmxServiceUrl], |l, _, _, _| {
            service_url::link(l)
        }),
        #[cfg(feature = "remote-rmi")]
        service!([RemoteRmi], |l, r, _, _| rmi::remote(l, r)),
        service!(
            [RmiIdentity, RmiIdentityText, RmiMethodHash],
            |l, _, _, _| rmi::link(l)
        ),
        service!([TelemetryEnabled, TelemetryLog], |l, r, _, _| {
            super::telemetry::link(l, r)
        }),
        service!([TraceHeader, TraceState], |l, _, _, _| trace::link(l)),
        service!([BaggageDecode, BaggageEncode], |l, _, _, _| baggage::link(
            l
        )),
        service!(
            [MemoryManagementControl, MemoryUsageSample],
            |l, r, _, _| memory::link(l, r)
        ),
        service!(
            [
                RuntimeInputArguments,
                RuntimeManagementMetric,
                RuntimeManagementName
            ],
            |l, r, _, _| runtime::link(l, r)
        ),
        service!([ThreadCpuMetric, ThreadCpuSchedule], |l, r, _, _| {
            thread_cpu::link(l, r)
        }),
        service!(
            [OperatingSystemLoad, OperatingSystemMemory],
            |l, r, _, _| operating_system(l, r)
        ),
        service!([GarbageCollectorMetric], |l, _, _, _| garbage_collection(l)),
        service!(
            [FindDeadlockedThreads, FindLegacyDeadlockedThreads],
            |l, _, _, _| deadlocks(l)
        ),
        service!([OwnedSynchronizers, TrackSynchronizer], |l, r, _, _| {
            synchronizers(l, r)
        }),
    ]
}

fn operating_system<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::OperatingSystemMemory.name(),
        move |mut caller: Caller<'_, T>, which: i32| {
            let state = runtime(caller.data_mut());
            let snapshot = state
                .operating_system
                .cgroup
                .get_or_insert_with(|| container_metrics::Snapshot::capture(&state.mounts));
            memory_quantity(which, *snapshot).unwrap_or(-1)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::OperatingSystemLoad.name(),
        move |mut caller: Caller<'_, T>, which: i32| {
            runtime(caller.data_mut()).operating_system.load(which)
        },
    )?;
    Ok(())
}

fn garbage_collection<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GarbageCollectorMetric.name(),
        |caller: Caller<'_, T>, metric: i32| {
            let store = caller.as_context();
            match metric {
                GC_COLLECTION_COUNT => {
                    i64::try_from(store.gc_collection_count()).unwrap_or(i64::MAX)
                }
                GC_COLLECTION_TIME => store.gc_collection_time().map_or(-1, |time| {
                    i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
                }),
                _ => -1,
            }
        },
    )?;
    Ok(())
}

fn deadlocks<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    for (import, legacy) in [
        (Import::FindDeadlockedThreads, false),
        (Import::FindLegacyDeadlockedThreads, true),
    ] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>, graph: super::http::GuestArray, entries: i32| {
                let entries = u32::try_from(entries)?;
                let width = if legacy { 3 } else { 2 };
                ensure!(
                    entries % width == 0 && entries <= graph.len(&caller)?,
                    "invalid thread wait graph length"
                );
                let mut waits = BTreeMap::new();
                let mut started = BTreeMap::new();
                for index in (0..entries).step_by(width as usize) {
                    let mut element = |offset| {
                        graph
                            .get(&mut caller, index + offset)?
                            .i64()
                            .ok_or_else(|| wasmtime::format_err!("invalid thread wait graph array"))
                    };
                    let thread = element(0)?;
                    waits.insert(thread, element(1)?);
                    if legacy {
                        started.insert(element(2)?, thread);
                    }
                }
                let ids = if legacy {
                    deadlocked(&waits, started.values().rev().copied(), true)
                } else {
                    deadlocked(&waits, waits.keys().copied(), false)
                };
                if ids.is_empty() {
                    return Ok(None);
                }
                let ty = graph.ty(&caller)?;
                let array = ArrayRefPre::new(&mut caller, ty);
                let ids = ids.into_iter().map(Val::I64).collect::<Vec<_>>();
                ArrayRef::new_fixed(&mut caller, &array, &ids).map(Some)
            },
        )?;
    }
    Ok(())
}

fn synchronizers<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TrackSynchronizer.name(),
        move |mut caller: Caller<'_, T>, lock: Option<Rooted<EqRef>>, from: i64, to: i64| {
            if from == to {
                return Ok(());
            }
            let Some(lock) = lock else {
                return Ok(());
            };
            let epoch = caller.as_context().gc_weak_collection_epoch();
            let synchronizers = &mut runtime(caller.data_mut()).synchronizers;
            if synchronizers.epoch != epoch {
                synchronizers.epoch = epoch;
                synchronizers.held.retain(|_, locks| {
                    locks.retain(|item| !item.is_cleared());
                    !locks.is_empty()
                });
            }
            if let Some(mut previous) = synchronizers.held.remove(&from) {
                let mut index = 0;
                while index < previous.len() {
                    let remove = match previous[index].upgrade(&mut caller)? {
                        Some(existing) => Rooted::ref_eq(&caller, &existing, &lock.to_anyref())?,
                        None => true,
                    };
                    if remove {
                        previous.swap_remove(index);
                    } else {
                        index += 1;
                    }
                }
                if !previous.is_empty() {
                    runtime(caller.data_mut())
                        .synchronizers
                        .held
                        .insert(from, previous);
                }
            }
            if to >= 0 {
                let item = WeakGcRef::new(&mut caller, lock.to_anyref())?;
                runtime(caller.data_mut())
                    .synchronizers
                    .held
                    .entry(to)
                    .or_default()
                    .push(item);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::OwnedSynchronizers.name(),
        move |mut caller: Caller<'_, T>, owner: i64, shape: super::http::GuestArray| {
            let held = runtime(caller.data_mut())
                .synchronizers
                .held
                .get(&owner)
                .cloned()
                .unwrap_or_default();
            let mut objects = Vec::with_capacity(held.len());
            for item in held {
                if let Some(object) = item.upgrade(&mut caller)? {
                    objects.push(Val::AnyRef(Some(object.into())));
                }
            }
            let ty = shape.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_fixed(&mut caller, &array, &objects)
        },
    )?;
    Ok(())
}

fn deadlocked(
    waits: &BTreeMap<i64, i64>,
    starts: impl IntoIterator<Item = i64>,
    legacy: bool,
) -> Vec<i64> {
    let mut visited = BTreeSet::new();
    let mut cycles = Vec::new();
    for start in starts {
        if visited.contains(&start) {
            continue;
        }
        let mut path = Vec::new();
        let mut offset = BTreeMap::new();
        let mut next = start;
        while let Some(&owner) = waits.get(&next) {
            if let Some(&first) = offset.get(&next) {
                // Java 8 reports the entire traversal that first discovered the cycle.
                cycles.extend_from_slice(&path[if legacy { 0 } else { first }..]);
                break;
            }
            if !visited.insert(next) {
                break;
            }
            offset.insert(next, path.len());
            path.push(next);
            if owner == next {
                break;
            }
            next = owner;
        }
    }
    cycles
}

#[cfg(test)]
mod deadlock_tests {
    use super::*;

    #[test]
    fn leaves_threads_waiting_on_a_cycle_out_of_the_result() {
        let waits = BTreeMap::from([(1, 2), (2, 3), (3, 2), (4, 1), (5, 6), (7, 8), (8, 7)]);
        assert_eq!(
            deadlocked(&waits, waits.keys().copied(), false),
            [2, 3, 7, 8]
        );
        assert_eq!(deadlocked(&waits, [4, 3, 2, 1], true), [4, 1, 2, 3]);
    }
}

impl Measurements {
    fn load(&mut self, which: i32) -> f64 {
        match which {
            LOAD_AVERAGE | LOAD_AVERAGE_FIVE | LOAD_AVERAGE_FIFTEEN => {
                let index = match which {
                    LOAD_AVERAGE => 0,
                    LOAD_AVERAGE_FIVE => 1,
                    _ => 2,
                };
                let mut sample = [-1.0; 3];
                read_load_average(&mut sample, index + 1);
                sample[index as usize]
            }
            #[cfg(target_os = "linux")]
            SYSTEM_CPU_LOAD => self.system_load().unwrap_or(-1.0),
            #[cfg(target_os = "linux")]
            PROCESS_CPU_LOAD => self.process_load().unwrap_or(-1.0),
            _ => -1.0,
        }
    }

    #[cfg(target_os = "linux")]
    fn system_load(&mut self) -> Option<f64> {
        let text = std::fs::read_to_string("/proc/stat").ok()?;
        let mut fields = text
            .lines()
            .next()?
            .strip_prefix("cpu ")?
            .split_ascii_whitespace();
        let counters: [u64; 8] = std::array::from_fn(|_| {
            fields
                .next()
                .and_then(|field| field.parse().ok())
                .unwrap_or(0)
        });
        let total = counters.into_iter().fold(0, u64::saturating_add);
        let idle = counters[3].saturating_add(counters[4]);
        let (previous_total, previous_idle) = self.system_cpu.replace((total, idle))?;
        let diff = total.checked_sub(previous_total)?;
        let idle_diff = idle.checked_sub(previous_idle)?;
        (diff != 0).then(|| diff.saturating_sub(idle_diff) as f64 / diff as f64)
    }

    #[cfg(target_os = "linux")]
    fn process_load(&mut self) -> Option<f64> {
        let time = self::process_cpu_time()?;
        let now = std::time::Instant::now();
        let (previous, consumed) = self.process_cpu.replace((now, time))?;
        let cpus = std::thread::available_parallelism().map_or(1, |count| count.get());
        let capacity = now.duration_since(previous).as_secs_f64() * 1e9 * cpus as f64;
        let used = time.checked_sub(consumed)?;
        (capacity > 0.0).then(|| (used as f64 / capacity).clamp(0.0, 1.0))
    }
}

#[cfg(target_os = "linux")]
fn process_cpu_time() -> Option<i64> {
    use rustix::time::{ClockId, DynamicClockId, clock_gettime_dynamic};

    let value = clock_gettime_dynamic(DynamicClockId::Known(ClockId::ProcessCPUTime)).ok()?;
    i64::try_from(i128::from(value.tv_sec) * 1_000_000_000 + i128::from(value.tv_nsec)).ok()
}

fn memory_quantity(which: i32, cgroup: container_metrics::Snapshot) -> Option<i64> {
    #[cfg(target_os = "linux")]
    {
        if which == PROCESS_CPU_TIME {
            return process_cpu_time();
        }
        if which == COMMITTED_VIRTUAL_MEMORY {
            let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
            let pages = statm.split_ascii_whitespace().next()?.parse::<i64>().ok()?;
            let size = rustix::param::page_size();
            return (size > 0).then(|| pages.saturating_mul(size as i64));
        }
        let info = nix::sys::sysinfo::sysinfo().ok()?;
        let bytes = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        let limited = |value: i64, kind: i32| match cgroup.query(kind) {
            limit if limit >= 0 => value.min(limit),
            _ => value,
        };
        Some(match which {
            TOTAL_MEMORY => limited(bytes(info.ram_total()), 2),
            FREE_MEMORY => limited(bytes(info.ram_unused()), 2),
            TOTAL_SWAP => limited(bytes(info.swap_total()), 3),
            FREE_SWAP => limited(bytes(info.swap_free()), 3),
            _ => return None,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (which, cgroup);
        None
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn operating_system_memory_reports_bytes_without_cgroup_limits() {
    let snapshot = container_metrics::Snapshot::default();
    let total = memory_quantity(TOTAL_MEMORY, snapshot).unwrap();
    let swap = memory_quantity(TOTAL_SWAP, snapshot).unwrap();
    assert!(total > 0);
    assert!((0..=total).contains(&memory_quantity(FREE_MEMORY, snapshot).unwrap()));
    assert!((0..=swap).contains(&memory_quantity(FREE_SWAP, snapshot).unwrap()));
    let info = nix::sys::sysinfo::sysinfo().unwrap();
    assert_eq!(total as u64, info.ram_total());
    assert_eq!(swap as u64, info.swap_total());
}
