//! Standalone archive imports for Java zone resolution and date-time formatting.

mod patterns;
mod recurrence;

use unjw::wasm::archive_runtime::{Import, MODULE, zoned_date_time as abi};
use wasmtime::{Caller, Linker, Result, ensure};

use super::{
    Runtime, date_format,
    http::{GuestArray, char_array, units},
};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    patterns::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, format: i32, release: i32| {
            let text = units(&mut caller, &input)?;
            parsed(
                &mut caller,
                &input,
                &text,
                abi::parse(&text, format, release),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedFormat.name(),
        |mut caller: Caller<'_, T>,
         template: GuestArray,
         format: i32,
         seconds: i64,
         nanos: i32,
         offset: i32,
         region: Option<GuestArray>| {
            ensure!(
                offset.abs_diff(0) <= abi::MAX_OFFSET as u32,
                "invalid date-time offset"
            );
            let region = region
                .map(|id| units(&mut caller, &id).map(|units| String::from_utf16_lossy(&units)))
                .transpose()?;
            let value = abi::DateTime {
                seconds,
                nanos,
                offset,
            };
            let (text, error) = match value.format(format, region.as_deref()) {
                Ok(text) => (text, 0),
                Err(error) => (error, 1),
            };
            Ok((
                char_array(&mut caller, &template, text.encode_utf16())?,
                error,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedField.name(),
        |field: i32, seconds: i64, nanos: i32, offset: i32| {
            abi::DateTime {
                seconds,
                nanos,
                offset,
            }
            .field(field)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedZone.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, offset_only: i32| {
            let text = String::from_utf16_lossy(&units(&mut caller, &input)?);
            let (status, offset, text) = match abi::zone(&text, offset_only != 0) {
                Ok(zone) => {
                    let offset = if zone.id.starts_with(['+', '-']) || zone.id == "Z" {
                        zone.fixed.unwrap()
                    } else {
                        abi::REGION
                    };
                    (0, offset, zone.id)
                }
                Err(failure) => (if failure.unknown { 2 } else { 1 }, 0, failure.message),
            };
            Ok((
                status,
                offset,
                char_array(&mut caller, &input, text.encode_utf16())?,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedOffsetAt.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, seconds: i64| {
            Ok(zone(&mut caller, &input)?.offset(seconds))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedSeasonOffsets.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, seconds: i64| {
            Ok(zone(&mut caller, &input)?.season_offsets(seconds))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedLocalOffsets.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, seconds: i64| {
            Ok(zone(&mut caller, &input)?.local_offsets(seconds))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedTransition.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, seconds: i64, nanos: i32, mode: i32| {
            let zone = zone(&mut caller, &input)?;
            let transition = match mode {
                abi::TRANSITION_STANDARD => zone.next_standard_transition(seconds),
                abi::TRANSITION_HISTORY => recurrence::schedule(&zone.id).and_then(|schedule| {
                    if seconds >= schedule.until {
                        return None;
                    }
                    zone.transition(seconds, nanos, true)
                        .filter(|t| t.seconds <= schedule.until)
                }),
                abi::TRANSITION_RULE | abi::TRANSITION_RULE_TIME => {
                    return Ok(recurrence::rule(
                        &zone.id,
                        seconds,
                        mode == abi::TRANSITION_RULE_TIME,
                    ));
                }
                abi::TRANSITION_LOCAL => zone.local_transition(seconds),
                abi::TRANSITION_NEXT => zone.transition(seconds, nanos, true),
                abi::TRANSITION_PREVIOUS => zone.transition(seconds, nanos, false),
                _ => return Err(wasmtime::Error::msg("unknown zone transition operation")),
            };
            Ok(transition.map_or((0, 0, 0, 0), |value| {
                (1, value.seconds, value.before, value.after)
            }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedRulesFixed.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| {
            Ok(i32::from(zone(&mut caller, &input)?.is_fixed()))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LocalZoneOffset.name(),
        move |mut caller: Caller<'_, T>, seconds: i64| -> Result<i32> {
            let timestamp = jiff::Timestamp::from_second(seconds)
                .map_err(|error| wasmtime::Error::msg(error.to_string()))?;
            let zone = date_format::default_zone(runtime(caller.data_mut()));
            Ok(zone.zone.to_offset(timestamp).seconds())
        },
    )?;
    Ok(())
}

fn zone<T>(caller: &mut Caller<'_, T>, input: &GuestArray) -> Result<abi::Zone> {
    let text = String::from_utf16_lossy(&units(caller, input)?);
    abi::zone(&text, false).map_err(|failure| wasmtime::Error::msg(failure.message))
}

type Parsed = (
    i64,
    i32,
    i32,
    i32,
    Option<GuestArray>,
    Option<GuestArray>,
    Option<GuestArray>,
);

fn parsed<T>(
    caller: &mut Caller<'_, T>,
    input: &GuestArray,
    text: &[u16],
    result: std::result::Result<(abi::DateTime, Option<String>), abi::ParseError>,
) -> Result<Parsed> {
    Ok(match result {
        Ok((value, region)) => {
            let region = region
                .map(|id| char_array(caller, input, id.encode_utf16()))
                .transpose()?;
            (
                value.seconds,
                value.nanos,
                value.offset,
                -1,
                region,
                None,
                None,
            )
        }
        Err(error) => {
            let message = char_array(caller, input, error.message(text))?;
            let cause = error
                .cause
                .map(|cause| char_array(caller, input, cause.encode_utf16()))
                .transpose()?;
            (0, 0, 0, error.index as i32, None, Some(message), cause)
        }
    })
}
