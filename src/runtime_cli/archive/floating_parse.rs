//! Java floating-point strings, with direct rounding to the requested format.

pub(super) use unjw::java::numbers::parse_units;
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result};

use super::http::{GuestArray, char_array, units};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ParseFloating.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, wide: i32, release: i32| {
            let text = units(&mut caller, &input)?;
            let message = match parse_units(&text, wide != 0, release) {
                Ok(bits) => return Ok((bits as i64, None)),
                Err(message) => message,
            };
            Ok((0, Some(char_array(&mut caller, &input, message)?)))
        },
    )?;
    Ok(())
}
