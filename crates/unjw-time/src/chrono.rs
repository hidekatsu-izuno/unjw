//! Compact arithmetic for standard fields and units on Wasm GC local temporals.

use unjw::wasm::archive_runtime::{Import, MODULE, chrono as abi, local_date};
use wasmtime::{Caller, Linker, Result};

use unjw_host_wasmtime::{GuestArray, char_array};

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ShiftedDateFormat.name(),
        |mut caller: Caller<'_, T>, calendar: i32, day: i64, template: GuestArray| {
            if !matches!(
                calendar,
                abi::shifted::MINGUO
                    | abi::shifted::THAI
                    | abi::japanese::CALENDAR
                    | abi::hijrah::CALENDAR
            ) || !(local_date::MIN_DAY..=local_date::MAX_DAY).contains(&day)
            {
                wasmtime::bail!("invalid calendar date");
            }
            let value = if calendar == abi::hijrah::CALENDAR {
                abi::hijrah::text(day).ok_or_else(|| wasmtime::Error::msg("invalid Hijrah day"))?
            } else if calendar == abi::japanese::CALENDAR {
                abi::japanese::text(day)
            } else {
                abi::shifted::text(calendar, day)
            };
            char_array(&mut caller, &template, value.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ChronoOp.name(),
        |mut caller: Caller<'_, T>,
         release: i32,
         operation: i32,
         ordinal: i32,
         day: i64,
         time: i64,
         argument: i64,
         other_time: i64,
         template: GuestArray|
         -> Result<(i64, i64, i64, i64, i32, Option<GuestArray>)> {
            let calendar = operation & !7;
            let operation = operation & 7;
            let valid = match operation {
                abi::FIELD_GET..=abi::FIELD_WITH => abi::Field::at(ordinal).is_some(),
                abi::UNIT_PLUS..=abi::UNIT_UNTIL => abi::Unit::at(ordinal).is_some(),
                _ => false,
            };
            let valid_day = |day| {
                day == abi::ABSENT || (local_date::MIN_DAY..=local_date::MAX_DAY).contains(&day)
            };
            let valid_time = |time| time == abi::ABSENT || (0..abi::NANOS_PER_DAY).contains(&time);
            if !valid
                || !valid_day(day)
                || !valid_time(time)
                || (day == abi::ABSENT && time == abi::ABSENT)
                || (operation == abi::UNIT_UNTIL
                    && (!valid_day(argument)
                        || !valid_time(other_time)
                        || (day == abi::ABSENT) != (argument == abi::ABSENT)
                        || (time == abi::ABSENT) != (other_time == abi::ABSENT)))
            {
                return Err(wasmtime::Error::msg("invalid local temporal operation"));
            }
            let args = [day, time, argument, other_time];
            let result = match calendar {
                abi::hijrah::CALENDAR if time == abi::ABSENT => {
                    abi::hijrah::execute(release, operation, ordinal, args)
                }
                abi::japanese::CALENDAR if time == abi::ABSENT => {
                    abi::japanese::execute(release, operation, ordinal, args)
                }
                0 => abi::execute(release, operation, ordinal, args),
                abi::shifted::MINGUO | abi::shifted::THAI if time == abi::ABSENT => {
                    abi::shifted::execute(release, calendar, operation, ordinal, args)
                }
                _ => wasmtime::bail!("invalid local calendar"),
            };
            match result {
                Ok([a, b, c, d]) => Ok((a, b, c, d, 0, None)),
                Err(error) => Ok((
                    0,
                    0,
                    0,
                    0,
                    error.status,
                    Some(char_array(
                        &mut caller,
                        &template,
                        error.message.encode_utf16(),
                    )?),
                )),
            }
        },
    )?;
    Ok(())
}
