//! Optional diagnostics for direct archive imports. Counters belong to
//! each Wasm instance, including when deployment workers run concurrently.
use wasmtime::{Global, Instance, Store};

pub(super) struct Counters(Vec<(String, Global, u64)>);

impl Counters {
    pub(super) fn load<T: 'static>(store: &mut Store<T>, instance: Instance) -> Option<Self> {
        std::env::var_os("UNJW_TRACE_HOST_CALLS")?;
        let mut counters: Vec<_> = instance
            .exports(&mut *store)
            .filter_map(|export| {
                let (_, name) = export
                    .name()
                    .strip_prefix(unjw::wasm::archive_runtime::HOST_CALL_COUNTER)?
                    .split_once('/')?;
                let label = name.escape_default().to_string();
                Some((label, export.into_global()?, 0))
            })
            .collect();
        for (_, global, previous) in &mut counters {
            *previous = global.get(&mut *store).i64()? as u64;
        }
        (!counters.is_empty()).then_some(Self(counters))
    }

    pub(super) fn report<T: 'static>(&mut self, store: &mut Store<T>) {
        use std::fmt::Write;
        let mut line = String::from("unjw host-calls");
        for (name, global, previous) in &mut self.0 {
            let Some(value) = global.get(&mut *store).i64() else {
                continue;
            };
            let delta = (value as u64).wrapping_sub(*previous);
            *previous = value as u64;
            if delta != 0 {
                let _ = write!(line, " {name}={delta}");
            }
        }
        eprintln!("{line}");
    }
}
