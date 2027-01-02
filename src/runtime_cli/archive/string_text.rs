//! String operations on UTF-16 units, including unpaired surrogates.
pub(super) mod bidi;
mod idn;

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result};

use super::http::{GuestArray, char_array, units};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    bidi::link(linker)?;
    idn::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::NormalizeString.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, form: i32, test: i32, release: i32| {
            let text = units(&mut caller, &input)?;
            wasmtime::ensure!((0..4).contains(&form), "invalid normalization form");
            // Null denotes unchanged input. A check needs just a non-null
            // sentinel on failure and need not allocate a new WasmGC array.
            match normalize(&text, form, test != 0, release) {
                Some(_) if test != 0 => Ok(Some(input)),
                Some(output) => char_array(&mut caller, &input, output).map(Some),
                None => Ok(None),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StringOffset.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, index: i32, count: i32| -> Result<i32> {
            Ok(offset(&units(&mut caller, &input)?, index, count).unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StringIndent.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, n: i32, strip: i32| {
            let max_units = (super::super::heap::max_memory(&caller) / 2).min(i64::from(i32::MAX));
            indent(
                &units(&mut caller, &input)?,
                n,
                strip != 0,
                max_units as usize,
            )
            .map(|out| char_array(&mut caller, &input, out))
            .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StringJavaLiteral.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| {
            let text = units(&mut caller, &input)?;
            char_array(&mut caller, &input, java_literal(&text))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StringTranslateEscapes.name(),
        |mut caller: Caller<'_, T>, input: GuestArray| -> Result<(i32, GuestArray)> {
            let (invalid, output) = match escapes(&units(&mut caller, &input)?) {
                Ok(text) => (0, text),
                Err(unit) => {
                    // Java formats %c as a single UTF-16 unit, even for a surrogate.
                    let mut message: Vec<_> = "Invalid escape sequence: \\".encode_utf16().collect();
                    message.push(unit);
                    message.extend(format!(" \\\\u{unit:04X}").encode_utf16());
                    (1, message)
                }
            };
            Ok((invalid, char_array(&mut caller, &input, output)?))
        },
    )?;
    Ok(())
}

/// Split at isolated surrogates and characters unassigned in the selected
/// Java release. They are inert boundaries, not replacement characters.
fn normalize(input: &[u16], form: i32, test: bool, release: i32) -> Option<Vec<u16>> {
    use icu_normalizer::{ComposingNormalizer as Compose, DecomposingNormalizer as Decompose};
    use unjw::java::identifier::{CharacterProperty, character_property};

    let mut output = Vec::new();
    let mut start = 0;
    let mut copied = 0;
    let mut index = 0;
    for point in char::decode_utf16(input.iter().copied())
        .map(Some)
        .chain([None])
    {
        let width = match point {
            Some(Ok(ch))
                if ch.is_ascii()
                    || character_property(
                        ch as i32,
                        release,
                        CharacterProperty::IsDefined as i32,
                        0,
                    ) != 0 =>
            {
                index += ch.len_utf16();
                continue;
            }
            Some(Ok(ch)) => ch.len_utf16(),
            Some(Err(_)) => 1,
            None => 0,
        };
        let run = &input[start..index];
        if !run.is_empty() {
            let scalars = char::decode_utf16(run.iter().copied())
                .map(|point| point.expect("isolated surrogates split the run"));
            let mut convert = |normalized: &mut dyn Iterator<Item = char>| {
                let mut offset = start;
                let mut changed = false;
                for ch in normalized {
                    let mut buf = [0; 2];
                    let units = ch.encode_utf16(&mut buf);
                    if !changed && input[offset..index].starts_with(units) {
                        offset += units.len();
                        continue;
                    }
                    if test {
                        return false;
                    }
                    if !changed {
                        output.extend_from_slice(&input[copied..offset]);
                        changed = true;
                    }
                    output.extend_from_slice(units);
                }
                if !changed && offset < index {
                    if test {
                        return false;
                    }
                    output.extend_from_slice(&input[copied..offset]);
                    changed = true;
                }
                if changed {
                    copied = index;
                }
                true
            };
            let complete = match form {
                0 => convert(&mut Decompose::new_nfd().normalize_iter(scalars)),
                1 => convert(&mut Compose::new_nfc().normalize_iter(scalars)),
                2 => convert(&mut Decompose::new_nfkd().normalize_iter(scalars)),
                3 => convert(&mut Compose::new_nfkc().normalize_iter(scalars)),
                _ => unreachable!(),
            };
            if !complete {
                return Some(Vec::new());
            }
        }
        index += width;
        start = index;
    }
    if copied == 0 {
        return None;
    }
    output.extend_from_slice(&input[copied..]);
    Some(output)
}

fn offset(input: &[u16], index: i32, count: i32) -> Option<i32> {
    let mut i = usize::try_from(index).ok()?;
    if i > input.len() {
        return None;
    }
    for _ in 0..count.unsigned_abs() {
        if count < 0 {
            i = i.checked_sub(1)?;
            if matches!(input[i], 0xdc00..=0xdfff)
                && i > 0
                && matches!(input[i - 1], 0xd800..=0xdbff)
            {
                i -= 1;
            }
        } else {
            let first = *input.get(i)?;
            i += 1;
            if matches!(first, 0xd800..=0xdbff) && matches!(input.get(i), Some(0xdc00..=0xdfff)) {
                i += 1;
            }
        }
    }
    i32::try_from(i).ok()
}

// Character.isWhitespace excludes non-breaking spaces and includes file separators.
pub(super) use unjw::java::bidi::whitespace;

fn lines(mut input: &[u16]) -> impl Iterator<Item = &[u16]> {
    std::iter::from_fn(move || {
        if input.is_empty() {
            return None;
        }
        let end = input
            .iter()
            .position(|c| matches!(c, 10 | 13))
            .unwrap_or(input.len());
        let (line, rest) = input.split_at(end);
        input = match rest {
            [13, 10, tail @ ..] | [_, tail @ ..] => tail,
            [] => &[],
        };
        Some(line)
    })
}

fn leading(line: &[u16]) -> usize {
    line.iter().take_while(|&&c| whitespace(c)).count()
}

fn indent(input: &[u16], n: i32, strip: bool, max_units: usize) -> Option<Vec<u16>> {
    let terminated = matches!(input.last(), Some(10 | 13));
    let remove = if !strip {
        n.min(0).unsigned_abs() as usize
    } else if terminated {
        0
    } else {
        // A final blank line also limits incidental indentation.
        let mut min = usize::MAX;
        let mut last = 0;
        for line in lines(input) {
            last = leading(line);
            if last < line.len() {
                min = min.min(last);
            }
        }
        min.min(last)
    };
    let padding = n.max(0) as usize;
    let mut out = Vec::new();
    if padding > 0 {
        // Reject an oversized result before expanding even the first line.
        let total = lines(input).try_fold(0usize, |sum, line| {
            sum.checked_add(padding + line.len() + 1)
        })?;
        if total > max_units {
            return None;
        }
        out.try_reserve_exact(total).ok()?;
    }
    for line in lines(input) {
        let start = remove.min(leading(line));
        let mut end = line.len();
        if strip {
            while end > start && whitespace(line[end - 1]) {
                end -= 1;
            }
        }
        let size = out.len().checked_add(padding + end - start + 1)?;
        if size > max_units {
            return None;
        }
        out.try_reserve(size - out.len()).ok()?;
        out.resize(out.len() + padding, 32);
        out.extend_from_slice(&line[start..end]);
        out.push(10);
    }
    if strip && !terminated {
        out.pop();
    }
    Some(out)
}

// StringEditor emits a Java source literal per UTF-16 code unit, including
// separate escapes for both halves of supplementary characters.
fn java_literal(text: &[u16]) -> Vec<u16> {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut out = Vec::with_capacity(text.len() + 2);
    out.push(34);
    for &ch in text {
        let escaped = match ch {
            8 => b'b',
            9 => b't',
            10 => b'n',
            12 => b'f',
            13 => b'r',
            34 | 92 => ch as u8,
            32..=126 => {
                out.push(ch);
                continue;
            }
            _ => {
                out.extend([92, 117]);
                for shift in [12, 8, 4, 0] {
                    out.push(u16::from(HEX[((ch >> shift) & 15) as usize]));
                }
                continue;
            }
        };
        out.extend([92, u16::from(escaped)]);
    }
    out.push(34);
    out
}

fn escapes(input: &[u16]) -> std::result::Result<Vec<u16>, u16> {
    let mut it = input.iter().copied().peekable();
    let mut out = Vec::with_capacity(input.len());
    while let Some(c) = it.next() {
        if c != 92 {
            out.push(c);
            continue;
        }
        let unit = it.next().unwrap_or(0);
        let escaped = u8::try_from(unit).map_err(|_| unit)?;
        out.push(match escaped {
            b'b' => 8,
            b't' => 9,
            b'n' => 10,
            b'f' => 12,
            b'r' => 13,
            b's' => 32,
            34 | 39 | 92 => u16::from(escaped),
            10 => continue,
            13 => {
                it.next_if_eq(&10);
                continue;
            }
            b'0'..=b'7' => {
                let mut value = u16::from(escaped - b'0');
                for _ in 0..if value <= 3 { 2 } else { 1 } {
                    let Some(digit) = it.next_if(|d| (48..=55).contains(d)) else {
                        break;
                    };
                    value = value * 8 + digit - 48;
                }
                value
            }
            _ => return Err(unit),
        });
    }
    Ok(out)
}
