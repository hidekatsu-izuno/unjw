//! Find Java Scanner lines and tokens in a UTF-16 input window.

use unjw::wasm::archive_runtime::{Import, MODULE, regex as abi};
use wasmtime::{Caller, ExternRef, Linker, Result, ensure, error::Context};

use super::{GuestArray, Handle, Matcher, Program, program, units};
mod captures;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ScannerAdvance.name(), advance::<T>)?;
    linker.func_wrap(MODULE, Import::ScannerText.name(), description::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ScannerNumberMatch.name(),
        captures::snapshot::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ScannerSource.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| {
            let text = units(&mut caller, &input)?;
            ExternRef::new(&mut caller, text)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ScannerNumber.name(),
        |mut caller: Caller<'_, T>, token: GuestArray, format: i32, decimal: i32, grouping: i32| {
            let text = units(&mut caller, &token)?;
            let normalized = normalize(&text, format, decimal as u16, grouping as u16);
            normalized
                .map(|value| super::char_array_from_slice(&mut caller, &token, &value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ScannerScan.name(),
        |caller: Caller<'_, T>,
         input: Handle,
         delimiter: Option<Handle>,
         position: i32,
         flags: i32| {
            let text = crate::runtime_cli::archive::host_ref::<Vec<u16>, _>(&caller, &input, "invalid scanner source")?;
            let position = usize::try_from(position)?;
            ensure!(position <= text.len(), "invalid scanner position");
            let open = flags & abi::SCANNER_OPEN != 0;
            let (start, end, after, incomplete) = if let Some(delimiter) = delimiter {
                let delimiter = program(&caller, &delimiter)?;
                let presence = flags & abi::SCANNER_PRESENCE != 0;
                token(&delimiter, text, position, presence)
            } else {
                let (start, end, after) = line(text, position);
                let partial = end.is_none_or(|end| {
                    end == text.len() || (end + 1 == text.len() && text[end] == 0x0d)
                });
                (start, end, after, partial)
            };
            if open && incomplete {
                // Preserve the token start so a consuming scan can compact
                // past a completed delimiter before reading the next chunk.
                let begin = if start < text.len() { start } else { position };
                let hint = if delimiter.is_none() {
                    // One more unit resolves a pending CR, even when that
                    // unit is ordinary text on the next line.
                    if end.is_some_and(|end| end < text.len()) {
                        0
                    } else {
                        abi::REFILL_LINE
                    }
                } else if flags & abi::SCANNER_PRESENCE != 0 {
                    abi::REFILL_PRESENCE
                } else if start == text.len() {
                    abi::REFILL_LEADING
                } else {
                    abi::REFILL_TOKEN
                };
                return Ok((begin as i32, abi::SCANNER_NEED_INPUT, hint));
            }
            if flags & abi::SCANNER_LEGACY != 0
                && end.is_some_and(|end| splits_surrogate(text, start, end))
            {
                return Ok((start as i32, -2, start as i32));
            }
            Ok((start as i32, end.map_or(-1, |end| end as i32), after as i32))
        },
    )?;
    Ok(())
}

fn description<T>(
    mut caller: Caller<'_, T>, delimiter: GuestArray, position: i32, valid:i32, flags:i32,
    locale: wasmtime::Rooted<wasmtime::StructRef>, release: i32,
) -> Result<GuestArray> {
    use super::super::locale;
    let (parts, number) = locale::decimal_symbols_locale(&mut caller, &locale, release)?;
    let key = match number.as_deref() {
        Some(id @ ("latn" | "arab" | "arabext" | "deva" | "thai")) => format!("scanner-{id}"),
        _ => "scanner".to_owned(),
    };
    let symbols = locale::description_data(release, parts.each_ref().map(String::as_str), &key)?
        .context("missing Scanner symbols")?;
    let mut text: Vec<_> = "java.util.Scanner[delimiters=".encode_utf16().collect();
    text.extend(units(&mut caller, &delimiter)?);
    text.extend(format!("][position={position}][match valid={}][need input={}][source closed={}][skipped={}]", valid!=0, flags & 2 != 0, flags & 1 != 0, flags & 4 != 0).encode_utf16());
    text.extend(symbols.encode_utf16());
    super::char_array_from_slice(&mut caller, &delimiter, &text)
}

// Inspect only the freshly written part of the CharBuffer. No borrowed
// guest data survives a call back into the application's Readable.
fn advance<T: 'static>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    start: i32,
    end: i32,
    mut hint: i32,
) -> Result<i32> {
    let mut offset = u32::try_from(start)?;
    let end = u32::try_from(end)?;
    ensure!(
        offset <= end && end <= input.len(&caller)?,
        "invalid scanner refill"
    );
    let mut buffer = [0; 512];
    while offset < end {
        let count = buffer.len().min((end - offset) as usize);
        let units = &mut buffer[..count];
        input.copy_i16_range_to_slice(&mut caller, offset, units)?;
        for &unit in units.iter() {
            let unit = unit as u16;
            if hint == abi::REFILL_LINE {
                if line_separator(unit) {
                    return Ok(0);
                }
                continue;
            }
            // This unversioned refill hint only selects a window. The
            // delimiter program checks the target JDK's actual predicate.
            let space = matches!(unit, 9..=13 | 28..=32 | 0x1680 | 0x2000..=0x2006 | 0x2008..=0x200a | 0x2028 | 0x2029 | 0x205f | 0x3000);
            match (hint, space) {
                (abi::REFILL_TOKEN, true) | (abi::REFILL_PRESENCE, false) => return Ok(0),
                (abi::REFILL_LEADING, false) => hint = abi::REFILL_TOKEN,
                _ => {}
            }
        }
        offset += count as u32;
    }
    Ok(hint)
}

fn line_separator(unit: u16) -> bool {
    matches!(unit, 0x0a | 0x0d | 0x85 | 0x2028 | 0x2029)
}

fn splits_surrogate(text: &[u16], start: usize, end: usize) -> bool {
    end > start
        && end < text.len()
        && matches!(
            (text[end - 1], text[end]),
            (0xd800..=0xdbff, 0xdc00..=0xdfff)
        )
}

fn line(text: &[u16], start: usize) -> (usize, Option<usize>, usize) {
    if start == text.len() {
        return (start, None, start);
    }
    let separator = text[start..]
        .iter()
        .position(|&unit| line_separator(unit))
        .map(|offset| start + offset);
    let Some(end) = separator else {
        return (start, Some(text.len()), text.len());
    };
    let width = if text[end..].starts_with(&[0x0d, 0x0a]) {
        2
    } else {
        1
    };
    (start, Some(end), end + width)
}

fn token(
    delimiter: &Program,
    text: &[u16],
    mut start: usize,
    presence: bool,
) -> (usize, Option<usize>, usize, bool) {
    let mut matcher = Matcher::new(text.len());
    matcher.anchoring = false;
    matcher.transparent = true;
    matcher.from = start;
    if matcher.search(delimiter, text, abi::LOOKING_AT, 0) == 1 {
        start = matcher.last;
    }
    if start == text.len() {
        return (start, None, start, true);
    }
    if presence {
        // hasNext() needs a token start, not a complete token.
        return (start, Some(start), start, false);
    }
    matcher.reset(text.len());
    matcher.from = start;
    let mut found = matcher.search(delimiter, text, abi::FIND, 0) == 1;
    if found && matcher.last == start {
        // An empty separator at the current cursor does not make an empty token.
        found = matcher.search(delimiter, text, abi::FIND, 0) == 1;
    }
    let end = if found {
        matcher.first as usize
    } else {
        text.len()
    };
    // A partial earlier delimiter (e.g. "#," for "#,#|,") can displace
    // this match. A greedy extension at the same start cannot move the
    // token boundary and must not block next() waiting for another read.
    let incomplete = !found || matcher.ends.required || matcher.ends.earlier_hit;
    (start, Some(end), end, incomplete)
}

// Positive formats are integer radices. Zero is BigDecimal, -1 additionally
// accepts floating-point special values and Java hexadecimal literals.
fn normalize(text: &[u16], format: i32, decimal: u16, grouping: u16) -> Option<Vec<u16>> {
    use super::super::big_integer::digit;
    let mut result = Vec::with_capacity(text.len());
    let mut rest = text;
    if let Some((&sign @ (43 | 45), tail)) = rest.split_first() {
        result.push(sign);
        rest = tail;
    }
    if format < 0 {
        let literal = String::from_utf16(rest).ok()?;
        if matches!(literal.as_str(), "NaN" | "Infinity") {
            return Some(text.to_vec());
        }
        if literal.starts_with("0x") || literal.starts_with("0X") {
            let (mantissa, exponent) = literal[2..].split_once(['p', 'P'])?;
            let (whole, fraction) = mantissa.split_once('.')?;
            let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            return (!fraction.is_empty()
                && !exponent.is_empty()
                && whole
                    .bytes()
                    .chain(fraction.bytes())
                    .all(|v| v.is_ascii_hexdigit())
                && exponent.bytes().all(|v| v.is_ascii_digit()))
            .then(|| text.to_vec());
        }
    }
    let radix = if format > 0 {
        u32::try_from(format).ok()?
    } else {
        10
    };
    if !(2..=36).contains(&radix) {
        return None;
    }
    let mut exponent = false;
    let mut fraction = false;
    let mut grouped = false;
    let mut width = 0;
    let mut digits = 0;
    let mut first_zero = false;
    for &ch in rest {
        if let Some(n) = digit(ch, radix) {
            if digits == 0 {
                first_zero = n == 0;
            }
            digits += 1;
            width += 1;
            result.push(char::from_digit(n, radix)? as u16);
        } else if ch == grouping && !fraction && !exponent {
            if first_zero || !(1..=3).contains(&width) || (grouped && width != 3) {
                return None;
            }
            grouped = true;
            width = 0;
        } else if format <= 0 && !exponent && (ch == decimal || matches!(ch, 69 | 101)) {
            if grouped && width != 3 {
                return None;
            }
            grouped = false;
            if ch == decimal {
                if fraction {
                    return None;
                }
                fraction = true;
                result.push(46);
            } else {
                if digits == 0 {
                    return None;
                }
                exponent = true;
                digits = 0;
                result.push(101);
            }
        } else if exponent && matches!(ch, 43 | 45) && result.last() == Some(&101) {
            result.push(ch);
        } else {
            return None;
        }
    }
    (digits != 0 && (!grouped || width == 3)).then_some(result)
}
