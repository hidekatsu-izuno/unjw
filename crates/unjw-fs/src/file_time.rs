//! Host arithmetic for Java file timestamps.

use unjw::wasm::archive_runtime::{MODULE, filesystem::file_time::FileTime};

use super::{Caller, GuestArray, Import, Linker, Result, char_array};

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::FileTimeConvert.name(),
        |value: i64, unit: i32, nanos: i32, target: i32| FileTime { value, unit, nanos }.to(target),
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileTimeInstant.name(),
        |value: i64, unit: i32, nanos: i32| {
            let instant = FileTime { value, unit, nanos }.instant();
            (instant.seconds, instant.nanos)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileTimeCompare.name(),
        |value: i64, unit: i32, nanos: i32, other: i64, other_unit: i32, other_nanos: i32| {
            FileTime { value, unit, nanos }.compare(FileTime {
                value: other,
                unit: other_unit,
                nanos: other_nanos,
            }) as i32
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileTimeString.name(),
        |mut caller: Caller<'_, T>,
         template: GuestArray,
         value: i64,
         unit: i32,
         nanos: i32,
         cached: i32| {
            let text = FileTime { value, unit, nanos }.format(cached != 0);
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    Ok(())
}
