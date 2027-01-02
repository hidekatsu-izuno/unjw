//! Parsing and formatting of Java integers with release-specific digit rules.

pub(super) use unjw::java::numbers::parse_signed as parse;
use unjw::{
    java::numbers::radix_digit,
    wasm::archive_runtime::{Import, MODULE},
};
use wasmtime::{Caller, Linker, Result};

use super::http::{GuestArray, char_array, char_array_from_slice, units};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::FormatIntegerRadix.name(),
        |mut caller: Caller<'_, T>, value: i64, radix: i32, unsigned: i32, template: GuestArray| {
            let radix = if (2..=36).contains(&radix) {
                radix as u64
            } else {
                10
            };
            let mut magnitude = if unsigned != 0 {
                value as u64
            } else {
                value.unsigned_abs()
            };
            let mut result = [0_u16; 65];
            let mut start = result.len();
            loop {
                let digit = (magnitude % radix) as usize;
                start -= 1;
                result[start] = u16::from(b"0123456789abcdefghijklmnopqrstuvwxyz"[digit]);
                magnitude /= radix;
                if magnitude == 0 {
                    break;
                }
            }
            if unsigned == 0 && value < 0 {
                start -= 1;
                result[start] = u16::from(b'-');
            }
            char_array_from_slice(&mut caller, &template, &result[start..])
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ParseSignedInteger.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, radix: i32, release: i32, wide: i32| {
            let text = units(&mut caller, &input)?;
            let error = if radix < 2 {
                format!("radix {radix} less than Character.MIN_RADIX")
                    .encode_utf16()
                    .collect()
            } else if radix > 36 {
                format!("radix {radix} greater than Character.MAX_RADIX")
                    .encode_utf16()
                    .collect()
            } else if let Some(value) = parse(&text, radix, release, wide != 0) {
                return Ok((value, None));
            } else {
                invalid_input(&text, radix, release)
            };
            Ok((0, Some(char_array(&mut caller, &input, error)?)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ParseUnsignedInteger.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, radix: i32, release: i32, wide: i32| {
            let text = units(&mut caller, &input)?;
            match parse_unsigned(&text, radix, release, wide != 0) {
                Ok(value) => Ok((value as i64, None)),
                Err(error) => Ok((0, Some(char_array(&mut caller, &input, error)?))),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PackageVersionCompatible.name(),
        |mut caller: Caller<'_, T>,
         current: GuestArray,
         desired: Option<GuestArray>,
         release: i32| {
            let version = units(&mut caller, &current)?;
            let desired = desired
                .as_ref()
                .map(|input| units(&mut caller, input))
                .transpose()?;
            match compare_versions(&version, desired.as_deref(), release) {
                Ok(Some(compatible)) => Ok((i32::from(compatible), None)),
                Ok(None) => Ok((2, None)),
                Err(error) => Ok((0, Some(char_array(&mut caller, &current, error)?))),
            }
        },
    )?;
    Ok(())
}

fn compare_versions(
    current: &[u16],
    desired: Option<&[u16]>,
    release: i32,
) -> std::result::Result<Option<bool>, Vec<u16>> {
    if current.is_empty() {
        return Err("Empty version string".encode_utf16().collect());
    }
    let current = version_components(current, release)?;
    let Some(desired) = desired else {
        return Ok(None);
    };
    let desired = version_components(desired, release)?;
    Ok(Some(current >= desired))
}

fn version_components(input: &[u16], release: i32) -> std::result::Result<Vec<i64>, Vec<u16>> {
    let mut components = Vec::new();
    for text in input.split(|&unit| unit == u16::from(b'.')) {
        let value =
            parse(text, 10, release, false).ok_or_else(|| invalid_input(text, 10, release))?;
        if value < 0 {
            let normalized: Vec<_> = value.to_string().encode_utf16().collect();
            return Err(invalid_input(&normalized, 10, release));
        }
        components.push(value);
    }
    components.truncate(
        components
            .iter()
            .rposition(|&value| value != 0)
            .map_or(0, |index| index + 1),
    );
    Ok(components)
}

fn parse_unsigned(
    input: &[u16],
    radix: i32,
    release: i32,
    wide: bool,
) -> std::result::Result<u64, Vec<u16>> {
    let invalid_radix = || {
        if radix < 2 {
            Some(
                format!("radix {radix} less than Character.MIN_RADIX")
                    .encode_utf16()
                    .collect(),
            )
        } else if radix > 36 {
            Some(
                format!("radix {radix} greater than Character.MAX_RADIX")
                    .encode_utf16()
                    .collect(),
            )
        } else {
            None
        }
    };
    if release >= 25
        && let Some(error) = invalid_radix()
    {
        return Err(error);
    }
    let Some(&first) = input.first() else {
        return Err(invalid_input(input, radix, release));
    };
    if first == u16::from(b'-') {
        return Err(surround(
            "Illegal leading minus sign on unsigned string ",
            input,
            ".",
        ));
    }
    if let Some(error) = invalid_radix() {
        return Err(error);
    }
    let overflow = || {
        surround(
            "String value ",
            input,
            if wide {
                " exceeds range of unsigned long."
            } else {
                " exceeds range of unsigned int."
            },
        )
    };
    let invalid = || invalid_input(input, radix, release);
    if release < 25 {
        if !wide {
            let value = parse(input, radix, release, true).ok_or_else(invalid)?;
            return u32::try_from(value).map(u64::from).map_err(|_| overflow());
        }
        if input.len() <= 12 || (radix == 10 && input.len() <= 18) {
            return parse(input, radix, release, true)
                .map(|value| value as u64)
                .ok_or_else(invalid);
        }
        let (last, prefix) = input.split_last().expect("nonempty unsigned input");
        // The older Long parser reads a signed prefix and then the final
        // digit. Its errors can refer to the prefix instead of the input.
        let initial = match parse_positive_prefix(prefix, radix, release) {
            Ok(value) => value as u64,
            Err(_) if release == 8 => return Err(invalid_input(prefix, radix, release)),
            Err(index) => {
                return Err(surround(
                    &format!("Error at index {index} in: \""),
                    prefix,
                    "\"",
                ));
            }
        };
        let digit = radix_digit(*last, radix, release)
            .ok_or_else(|| surround("Bad digit at end of ", input, ""))?;
        return initial
            .checked_mul(radix as u64)
            .and_then(|value| value.checked_add(u64::from(digit)))
            .ok_or_else(overflow);
    }
    let digits = if first == u16::from(b'+') {
        &input[1..]
    } else {
        input
    };
    if digits.is_empty() {
        return Err(invalid());
    }
    let maximum = if wide { u64::MAX } else { u64::from(u32::MAX) };
    let radix_u64 = radix as u64;
    let (limit, remainder) = (maximum / radix_u64, maximum % radix_u64);
    let mut result = 0;
    for &unit in digits {
        let digit = u64::from(radix_digit(unit, radix, release).ok_or_else(invalid)?);
        if result > limit || (result == limit && digit > remainder) {
            return Err(overflow());
        }
        result = result * radix_u64 + digit;
    }
    Ok(result)
}

fn parse_positive_prefix(
    input: &[u16],
    radix: i32,
    release: i32,
) -> std::result::Result<i64, usize> {
    let start = usize::from(input.first() == Some(&u16::from(b'+')));
    if start == input.len() {
        return Err(start);
    }
    input
        .iter()
        .enumerate()
        .skip(start)
        .try_fold(0_i64, |value, (index, &unit)| {
            let digit = radix_digit(unit, radix, release).ok_or(index)?;
            value
                .checked_mul(i64::from(radix))
                .and_then(|value| value.checked_add(i64::from(digit)))
                .ok_or(index)
        })
}

fn surround(prefix: &str, text: &[u16], suffix: &str) -> Vec<u16> {
    prefix
        .encode_utf16()
        .chain(text.iter().copied())
        .chain(suffix.encode_utf16())
        .collect()
}

fn invalid_input(text: &[u16], radix: i32, release: i32) -> Vec<u16> {
    let mut message: Vec<_> = "For input string: \"".encode_utf16().collect();
    message.extend_from_slice(text);
    message.push(u16::from(b'"'));
    if radix != 10 && release >= 17 {
        message.extend(format!(" under radix {radix}").encode_utf16());
    }
    message
}
