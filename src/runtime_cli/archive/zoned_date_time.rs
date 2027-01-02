//! Date-time patterns use the deployment's locale providers.
mod patterns;
use unjw::wasm::archive_runtime::zoned_date_time as abi;
use unjw_host_wasmtime::{GuestArray, char_array, units};
use unjw_time::zoned_date_time::parsed;
use wasmtime::{Caller, Linker, Result};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    patterns::link(linker)?;
    unjw_time::zoned_date_time::link(linker, move |state| {
        super::date_format::default_zone(runtime(state)).zone
    })
}
