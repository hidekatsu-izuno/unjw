//! Management of the Wasmtime GC heap and compiled module images.

use std::time::Duration;

use unjw::wasm::archive_runtime::{self as abi, Import, management::*};
use wasmtime::{AsContext, AsContextMut, Caller, Linker, Module, Result, StoreContext};

use super::super::Runtime;
use crate::runtime_cli::finalization;

#[derive(Clone, Copy)]
struct GcSample {
    count: u64,
    time: Duration,
}

impl GcSample {
    fn read<T: 'static>(store: &StoreContext<'_, T>) -> Self {
        Self {
            count: store.gc_collection_count(),
            time: store.gc_collection_time().unwrap_or_default(),
        }
    }
}

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Memory {
    image_bytes: i64,
    verbose: Option<GcSample>,
}

impl Memory {
    pub(in crate::runtime_cli::archive) fn record_image(&mut self, module: &Module) {
        let image = module.image_range();
        let bytes = image.end.addr().saturating_sub(image.start.addr());
        self.image_bytes = self.image_bytes.saturating_add(as_long(bytes));
    }
}

pub(in crate::runtime_cli) fn report_gc<T: 'static>(
    mut store: impl AsContextMut<Data = T>,
    runtime: fn(&mut T) -> &mut Runtime,
) {
    #[cfg(feature = "native-access")]
    {
        let epoch = store.as_context().gc_weak_collection_epoch();
        runtime(store.as_context_mut().data_mut()).prune_native_loaders(epoch);
    }
    let Some(previous) = runtime(store.as_context_mut().data_mut()).memory.verbose else {
        return;
    };
    let context = store.as_context();
    let current = GcSample::read(&context);
    let collections = current.count.saturating_sub(previous.count);
    if collections == 0 {
        return;
    }
    eprintln!(
        "[gc] Wasmtime Copying: {} collections, {} ms total, {} bytes allocated",
        collections,
        current.time.saturating_sub(previous.time).as_millis(),
        context.gc_heap_allocated_bytes(),
    );
    runtime(store.as_context_mut().data_mut()).memory.verbose = Some(current);
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::MemoryUsageSample.name(),
        move |mut caller: Caller<'_, T>, kind: i32| -> Result<_> {
            report_gc(&mut caller, runtime);
            if kind == MEMORY_NON_HEAP {
                let bytes = runtime(caller.data_mut()).memory.image_bytes;
                return Ok((-1, bytes, bytes, -1));
            }
            let store = caller.as_context();
            let initial = store.engine().get_gc_heap_initial_size();
            let (used, capacity) = match kind {
                MEMORY_HEAP => (store.gc_heap_allocated_bytes(), store.gc_heap_capacity()),
                MEMORY_HEAP_PEAK => store.gc_heap_peak_usage(),
                MEMORY_HEAP_COLLECTION => match store.gc_heap_post_collection_usage() {
                    Some(snapshot) => snapshot,
                    None => return Ok((-1, -1, -1, -1)),
                },
                _ => wasmtime::bail!("unknown memory usage sample"),
            };
            Ok((
                i64::try_from(initial).unwrap_or(-1),
                as_long(used),
                as_long(capacity),
                i64::try_from(store.gc_heap_maximum_bytes()).unwrap_or(-1),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::MemoryManagementControl.name(),
        move |mut caller: Caller<'_, T>, operation: i32, argument: i32| -> Result<i32> {
            report_gc(&mut caller, runtime);
            match operation {
                MEMORY_PENDING_FINALIZATION => finalization::pending_archived(&mut caller, runtime),
                MEMORY_VERBOSE => Ok(i32::from(
                    runtime(caller.data_mut()).memory.verbose.is_some(),
                )),
                MEMORY_SET_VERBOSE => {
                    let sample = (argument != 0).then(|| GcSample::read(&caller.as_context()));
                    let verbose = &mut runtime(caller.data_mut()).memory.verbose;
                    if verbose.is_some() != sample.is_some() {
                        *verbose = sample;
                    }
                    Ok(0)
                }
                MEMORY_RESET_HEAP_PEAK => {
                    caller.as_context_mut().gc_reset_heap_peak_usage();
                    Ok(0)
                }
                _ => wasmtime::bail!("unknown memory management control"),
            }
        },
    )?;
    Ok(())
}

fn as_long(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}
