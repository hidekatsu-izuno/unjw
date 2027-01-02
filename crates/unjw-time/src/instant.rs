use std::{
    fmt::Write as _,
    time::{SystemTime, UNIX_EPOCH},
};

use unjw::wasm::archive_runtime::{Import, MODULE, instant::*};
use wasmtime::{Caller, Linker, Result, ensure};

use unjw_host_wasmtime::{GuestArray, char_array, units};

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DurationScale.name(),
        |seconds: i64, nanos: i32, amount: i64| {
            let (seconds, fraction) = duration_product(seconds, nanos, amount);
            match i64::try_from(seconds) {
                Ok(seconds) => (seconds, fraction as i32),
                Err(_) => (0, -1),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PeriodParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<(i32, i32, i32, i32, i32)> {
            let text = String::from_utf16_lossy(&units(&mut caller, &input)?);
            Ok(match parse_period(&text) {
                Ok([years, months, weeks, days]) => (years, months, weeks, days, 0),
                Err(status) => (0, 0, 0, 0, status),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DurationParse.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         release: i32|
         -> Result<(i64, i32, Option<GuestArray>)> {
            let text = String::from_utf16_lossy(&units(&mut caller, &input)?);
            match parse_duration(&text, release) {
                Ok((seconds, nanos)) => Ok((seconds, nanos, None)),
                Err(DurationError { message, .. }) => Ok((
                    0,
                    0,
                    Some(char_array(&mut caller, &input, message.encode_utf16())?),
                )),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DurationParseDetailed.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         release: i32|
         -> Result<(i64, i32, Option<GuestArray>, i32, Option<GuestArray>)> {
            let text = String::from_utf16_lossy(&units(&mut caller, &input)?);
            match parse_duration(&text, release) {
                Ok((seconds, nanos)) => Ok((seconds, nanos, None, 0, None)),
                Err(error) => {
                    let message = char_array(&mut caller, &input, error.message.encode_utf16())?;
                    let (kind, detail) = match error.cause {
                        None => (0, None),
                        Some((kind, detail)) => (
                            kind,
                            Some(char_array(&mut caller, &input, detail.encode_utf16())?),
                        ),
                    };
                    Ok((0, 0, Some(message), kind, detail))
                }
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DurationArithmetic.name(),
        |mut caller: Caller<'_, T>,
         anchor: GuestArray,
         seconds: i64,
         nanos: i32,
         rhs: i64,
         fraction: i32,
         op: i32|
         -> Result<(i64, i32, Option<GuestArray>)> {
            match duration_arithmetic(seconds, nanos, rhs, fraction, op) {
                Ok((seconds, nanos)) => Ok((seconds, nanos, None)),
                Err(message) => Ok((
                    0,
                    0,
                    Some(char_array(&mut caller, &anchor, message.encode_utf16())?),
                )),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DurationFormat.name(),
        |mut caller: Caller<'_, T>, anchor: GuestArray, seconds: i64, nanos: i32, release: i32| {
            ensure!(
                (0..1_000_000_000).contains(&nanos),
                "invalid Duration nanoseconds"
            );
            let text = format_duration(seconds, nanos, release);
            char_array(&mut caller, &anchor, text.encode_utf16())
        },
    )?;
    linker.func_wrap(MODULE, Import::InstantNow.name(), |release: i32| {
        let (seconds, nanos) = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => (
                duration.as_secs() as i64,
                i64::from(duration.subsec_nanos()),
            ),
            Err(error) => {
                let duration = error.duration();
                (
                    -(duration.as_secs() as i64),
                    -i64::from(duration.subsec_nanos()),
                )
            }
        };
        let seconds = seconds + nanos.div_euclid(NANOS_PER_SECOND);
        let mut nanos = nanos.rem_euclid(NANOS_PER_SECOND) as i32;
        if release == 8 {
            nanos -= nanos % 1_000_000;
        }
        (seconds, nanos)
    })?;
    linker.func_wrap(
        MODULE,
        Import::InstantMath.name(),
        |operation: i32, seconds: i64, nanos: i32, amount: i64, unit: i32| {
            ensure!(
                matches!(operation, NORMALIZE | ADD | SUBTRACT),
                "invalid Instant operation"
            );
            ensure!(
                matches!(unit, SECONDS | MILLIS | NANOS | CHRONO_BASE..=CHRONO_LAST),
                "invalid Instant unit"
            );
            let result = if operation == NORMALIZE {
                Instant::normalize(seconds, amount)
            } else {
                Instant { seconds, nanos }.shift(operation, amount, unit)
            };
            Ok(match result {
                Ok(value) => (OK, value.seconds, value.nanos),
                Err(error) => (error.status(), 0, 0),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InstantUntil.name(),
        |seconds: i64, nanos: i32, end_seconds: i64, end_nanos: i32, ordinal: i32, release: i32| {
            use unjw::wasm::archive_runtime::chrono::Unit;
            ensure!(
                (0..=Unit::Days as i32).contains(&ordinal),
                "invalid Instant difference unit"
            );
            let unit = Unit::at(ordinal).unwrap();
            let end = Instant {
                seconds: end_seconds,
                nanos: end_nanos,
            };
            Ok(
                match (Instant { seconds, nanos }).until(end, unit, release) {
                    Ok(result) => (OK, result),
                    Err(error) => (error.status(), 0),
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InstantEpochMilli.name(),
        |seconds: i64, nanos: i32| match (Instant { seconds, nanos }).epoch_milli() {
            Ok(millis) => (OK, millis),
            Err(error) => (error.status(), 0),
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InstantParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, release: i32| {
            let text = units(&mut caller, &input)?;
            match parse(&text, release) {
                Ok(value) => Ok((value.seconds, value.nanos, -1, 0, None, None)),
                Err(error) => {
                    let (message, cause) = parse_message(&text, &error, release);
                    let message = char_array(&mut caller, &input, message)?;
                    let (kind, cause) = if let Some((kind, cause)) = cause {
                        (
                            kind,
                            Some(char_array(&mut caller, &input, cause.encode_utf16())?),
                        )
                    } else {
                        (0, None)
                    };
                    Ok((0, 0, error.index as i32, kind, Some(message), cause))
                }
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InstantFormat.name(),
        |mut caller: Caller<'_, T>, anchor: GuestArray, seconds: i64, nanos: i32| {
            let text = Instant { seconds, nanos }.format();
            char_array(&mut caller, &anchor, text.encode_utf16())
        },
    )?;
    Ok(())
}

fn format_duration(seconds: i64, nanos: i32, release: i32) -> String {
    let negative_fraction = seconds < 0 && nanos != 0;
    let effective = seconds + i64::from(negative_fraction && release > 8);
    let mut rest = effective % 60;
    let hours = effective / 3600;
    let minutes = effective % 3600 / 60;
    let mut result = String::from("PT");
    if hours != 0 {
        let _ = write!(result, "{hours}H");
    }
    if minutes != 0 {
        let _ = write!(result, "{minutes}M");
    }
    if rest == 0 && nanos == 0 && result.len() > 2 {
        return result;
    }
    let negative_fraction = negative_fraction && (release > 8 || rest < 0);
    if negative_fraction && release == 8 {
        rest += 1;
    }
    if negative_fraction && rest == 0 {
        result.push('-');
    }
    let _ = write!(result, "{rest}");
    if nanos != 0 {
        let fraction = if negative_fraction {
            1_000_000_000 - nanos
        } else {
            nanos
        };
        result.push('.');
        result.push_str(format!("{fraction:09}").trim_end_matches('0'));
    }
    result.push('S');
    result
}

fn parse_message(
    text: &[u16],
    error: &ParseError,
    release: i32,
) -> (Vec<u16>, Option<(i32, String)>) {
    let mut message: Vec<_> = "Text '".encode_utf16().collect();
    message.extend(text.iter().take(64));
    if text.len() > 64 {
        message.extend("...".encode_utf16());
    }
    message.extend("' could not be parsed".encode_utf16());
    let mut cause = None;
    match error.kind {
        ParseErrorKind::Syntax => {
            message.extend(format!(" at index {}", error.index).encode_utf16())
        }
        ParseErrorKind::Trailing => {
            message.extend(format!(", unparsed text found at index {}", error.index).encode_utf16())
        }
        ParseErrorKind::OffsetRange => {
            cause = Some((
                PARSED_OFFSET_RANGE,
                "Value out of range: Hour[0-23], Minute[0-59], Second[0-59]".into(),
            ))
        }
        ParseErrorKind::Range(value) => {
            cause = Some((PARSED_INSTANT_RANGE, unresolved(value, release)))
        }
    }
    if let Some((_, cause)) = &cause {
        message.extend(": ".encode_utf16());
        message.extend(cause.encode_utf16());
    }
    (message, cause)
}

fn unresolved(value: Instant, release: i32) -> String {
    let fields = [
        ("InstantSeconds", value.seconds),
        ("NanoOfSecond", i64::from(value.nanos)),
        ("MicroOfSecond", i64::from(value.nanos / 1_000)),
        ("MilliOfSecond", i64::from(value.nanos / 1_000_000)),
    ];
    // Keep the field order used by typical OpenJDK builds for these releases.
    let order = match release {
        8 => [0, 2, 1, 3],
        11 => [0, 2, 3, 1],
        17 | 21 => [0, 1, 3, 2],
        _ => [1, 0, 3, 2],
    };
    let fields = order.map(|index| {
        let (name, value) = fields[index];
        format!("{name}={value}")
    });
    format!(
        "Unable to obtain Instant from TemporalAccessor: {{{}}},ISO of type java.time.format.Parsed",
        fields.join(", ")
    )
}

// Check the entire grammar before converting numbers, as Period.parse does.
// Week conversion runs in the guest through Math.multiplyExact and addExact.
fn parse_period(text: &str) -> std::result::Result<[i32; 4], i32> {
    let (sign, text) = match text.as_bytes().first() {
        Some(b'-') => (-1, &text[1..]),
        Some(b'+') => (1, &text[1..]),
        _ => (1, text),
    };
    let mut rest = text
        .strip_prefix(['P', 'p'])
        .filter(|s| !s.is_empty())
        .ok_or(1)?;
    let mut parts = ["0"; 4];
    let mut next = 0;
    while !rest.is_empty() {
        let bytes = rest.as_bytes();
        let start = usize::from(matches!(bytes[0], b'-' | b'+'));
        let digits = bytes[start..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count();
        if digits == 0 {
            return Err(1);
        }
        let end = start + digits;
        let unit = bytes.get(end).ok_or(1)?.to_ascii_uppercase();
        let index = b"YMWD"
            .iter()
            .position(|&c| c == unit)
            .filter(|&i| i >= next)
            .ok_or(1)?;
        parts[index] = &rest[..end];
        next = index + 1;
        rest = &rest[end + 1..];
    }
    let mut result = [0; 4];
    for (value, part) in result.iter_mut().zip(parts) {
        *value = part
            .parse::<i32>()
            .map_err(|_| 2)?
            .checked_mul(sign)
            .ok_or(3)?;
    }
    Ok(result)
}

const BILLION: i128 = 1_000_000_000;

fn duration_product(seconds: i64, nanos: i32, amount: i64) -> (i128, i128) {
    // The full product can need 157 bits. Split it before multiplying.
    let subsecond = i128::from(nanos) * i128::from(amount);
    (
        i128::from(seconds) * i128::from(amount) + subsecond.div_euclid(BILLION),
        subsecond.rem_euclid(BILLION),
    )
}

fn duration_arithmetic(
    seconds: i64,
    nanos: i32,
    rhs: i64,
    fraction: i32,
    op: i32,
) -> std::result::Result<(i64, i32), String> {
    let total = i128::from(seconds) * BILLION + i128::from(nanos);
    let divisor = i128::from(rhs);
    let (whole, rem) = match op {
        DURATION_RATIO => {
            let denominator = divisor * BILLION + i128::from(fraction);
            if denominator == 0 {
                return Err(if total == 0 {
                    "Division undefined"
                } else {
                    "Division by zero"
                }
                .into());
            }
            return i64::try_from(total / denominator)
                .map(|n| (n, 0))
                .map_err(|_| "Overflow".into());
        }
        DURATION_DIVIDE => {
            if divisor == 0 {
                return Err("Cannot divide by zero".into());
            }
            let quotient = total / divisor;
            (quotient.div_euclid(BILLION), quotient.rem_euclid(BILLION))
        }
        DURATION_MULTIPLY => duration_product(seconds, nanos, rhs),
        _ => return Err("Unknown duration operation".into()),
    };
    if let Ok(seconds) = i64::try_from(whole) {
        return Ok((seconds, rem as i32));
    }
    // BigDecimal divides into whole seconds and a signed remainder before
    // Duration normalizes a negative fraction.
    if whole == i128::from(i64::MIN) - 1 && rem != 0 {
        return Err("long overflow".into());
    }
    let (magnitude, fraction) = if whole < 0 && rem != 0 {
        (-whole - 1, BILLION - rem)
    } else {
        (whole.abs(), rem)
    };
    let sign = if whole < 0 { "-" } else { "" };
    Err(format!(
        "Exceeds capacity of Duration: {sign}{magnitude}{fraction:09}"
    ))
}

struct DurationError {
    message: &'static str,
    cause: Option<(i32, String)>,
}

impl From<&'static str> for DurationError {
    fn from(message: &'static str) -> Self {
        Self {
            message,
            cause: None,
        }
    }
}

fn duration_overflow(message: &'static str) -> DurationError {
    DurationError {
        message,
        cause: Some((DURATION_ARITHMETIC_ERROR, "long overflow".into())),
    }
}

fn duration_number_error(message: &'static str, digits: &str, release: i32) -> DurationError {
    let detail = if release == 8 {
        format!("For input string: \"{digits}\"")
    } else {
        let negative = digits.starts_with('-');
        let mut value = 0i64;
        let mut index = 0;
        for (pos, byte) in digits.bytes().enumerate() {
            if byte.is_ascii_digit() {
                let digit = i64::from(byte - b'0');
                let Some(next) = value
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(if negative { -digit } else { digit }))
                else {
                    index = pos;
                    break;
                };
                value = next;
            }
        }
        format!("Error at index {index} in: \"{digits}\"")
    };
    DurationError {
        message,
        cause: Some((DURATION_NUMBER_ERROR, detail)),
    }
}

// ISO-8601 Duration permits a sign on the entire duration and on each field.
// Keep fractional seconds separate until all whole-second additions succeed.
fn parse_duration(text: &str, release: i32) -> std::result::Result<(i64, i32), DurationError> {
    const INVALID: &str = "Text cannot be parsed to a Duration";
    const OVERFLOW: &str = "Text cannot be parsed to a Duration: overflow";
    let mut input = text.as_bytes();
    let take_sign = |s: &mut &[u8]| {
        let negative = s.first() == Some(&b'-');
        if negative || s.first() == Some(&b'+') {
            *s = &s[1..];
        }
        negative
    };
    let negate = take_sign(&mut input);
    if !matches!(input.first(), Some(b'P' | b'p')) {
        return Err(INVALID.into());
    }
    input = &input[1..];
    let mut time = false;
    let mut last = 0;
    let mut fields = [None; 4];
    let mut nanos = 0i64;
    while !input.is_empty() {
        if input[0].eq_ignore_ascii_case(&b'T') {
            if time || (input.len() == 1 && input[0] == b'T') {
                return Err(INVALID.into());
            }
            time = true;
            input = &input[1..];
            continue;
        }
        let raw = input;
        let negative = take_sign(&mut input);
        let length = input.iter().take_while(|b| b.is_ascii_digit()).count();
        if length == 0 {
            return Err(INVALID.into());
        }
        input = &input[length..];
        let digits = std::str::from_utf8(&raw[..raw.len() - input.len()]).map_err(|_| INVALID)?;
        let fraction = matches!(input.first(), Some(b'.' | b','));
        if fraction {
            input = &input[1..];
            let mut scale = 100_000_000;
            while let Some(digit @ b'0'..=b'9') = input.first().copied() {
                if scale == 0 {
                    return Err(INVALID.into());
                }
                nanos += i64::from(digit - b'0') * scale;
                scale /= 10;
                input = &input[1..];
            }
        }
        let unit = input.first().ok_or(INVALID)?.to_ascii_uppercase();
        let (rank, scale, error) = match (unit, time, fraction) {
            (b'D', false, false) => (1, 86400, "Text cannot be parsed to a Duration: days"),
            (b'H', true, false) => (2, 3600, "Text cannot be parsed to a Duration: hours"),
            (b'M', true, false) => (3, 60, "Text cannot be parsed to a Duration: minutes"),
            (b'S', true, _) => (4, 1, "Text cannot be parsed to a Duration: seconds"),
            _ => return Err(INVALID.into()),
        };
        if rank <= last {
            return Err(INVALID.into());
        }
        last = rank;
        fields[rank - 1] = Some((digits, scale, error));
        if negative && (release >= 9 || digits.bytes().any(|b| matches!(b, b'1'..=b'9'))) {
            nanos = -nanos;
        }
        input = &input[1..];
    }
    if last == 0 {
        return Err(INVALID.into());
    }
    // The entire syntax is validated before Java parses each numeric group.
    let mut parts = [0i64; 4];
    for (slot, field) in parts.iter_mut().zip(fields) {
        if let Some((digits, scale, error)) = field {
            let value = digits
                .parse::<i64>()
                .map_err(|_| duration_number_error(error, digits, release))?;
            *slot = value
                .checked_mul(scale)
                .ok_or_else(|| duration_overflow(error))?;
        }
    }
    let seconds = parts
        .into_iter()
        .rev()
        .try_fold(0i64, i64::checked_add)
        .ok_or_else(|| duration_overflow(OVERFLOW))?;
    let total = i128::from(seconds) * BILLION + i128::from(nanos);
    if total.div_euclid(BILLION) < i128::from(i64::MIN) {
        return Err(duration_overflow(OVERFLOW));
    }
    let total = if negate { -total } else { total };
    let seconds = i64::try_from(total.div_euclid(BILLION)).map_err(|_| DurationError {
        message: OVERFLOW,
        cause: Some((
            DURATION_ARITHMETIC_ERROR,
            format!("Exceeds capacity of Duration: {total}"),
        )),
    })?;
    Ok((seconds, total.rem_euclid(BILLION) as i32))
}

#[test]
fn negative_fraction_crossing_minute_boundary() {
    for (text, value) in [("PT-0.1S", (-1, 900_000_000)), ("PT-1M-0.1S", (-61, 900_000_000))] {
        assert_eq!(parse_duration(text, 17).ok(), Some(value));
        assert_eq!(format_duration(value.0, value.1, 17), text);
    }
}
