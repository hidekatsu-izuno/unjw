use unjw::{java::identifier::digit_value, wasm::archive_runtime::sql_date_time as abi};

use unjw::java::numbers::parse_signed;

pub(super) enum Error {
    Format,
    Number(Vec<u16>),
}

type Parsed<T> = Result<T, Error>;

pub(super) fn value(input: &[u16], kind: i32, release: i32) -> Parsed<([i32; 6], i32)> {
    let ([year, month, day], time) = match kind {
        abi::TIME => ([1970, 1, 1], Some(input)),
        abi::TIMESTAMP => {
            let input = trim(input);
            let space = position(input, b' ').ok_or(Error::Format)?;
            (date(&input[..space], release)?, Some(&input[space + 1..]))
        }
        _ => (date(input, release)?, None),
    };
    if kind == abi::DATE {
        // The legacy JDBC calendar switches from Julian to Gregorian in
        // October 1582. Both calendars have the same month lengths that year.
        let length = unjw::java::civil::month_length(year.into(), month.into(), year >= 1582);
        if year == 0 || i64::from(day) > length {
            return Err(Error::Format);
        }
    }
    let ([hour, minute, second], nanos) = match time {
        Some(time) => clock(time, kind == abi::TIMESTAMP, release)?,
        None => ([0; 3], 0),
    };
    Ok(([year, month, day, hour, minute, second], nanos))
}

fn date(text: &[u16], release: i32) -> Parsed<[i32; 3]> {
    let first = position(text, b'-')
        .filter(|&value| value == 4)
        .ok_or(Error::Format)?;
    let suffix = &text[first + 1..];
    let second = position(suffix, b'-')
        .filter(|size| (1..=2).contains(size))
        .ok_or(Error::Format)?;
    let days = &suffix[second + 1..];
    if !(1..=2).contains(&days.len()) {
        return Err(Error::Format);
    }
    let year = number(&text[..first], release)?;
    let month = number(&suffix[..second], release)?;
    let day = number(days, release)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(Error::Format);
    }
    Ok([year, month, day])
}

fn clock(text: &[u16], fraction: bool, release: i32) -> Parsed<([i32; 3], i32)> {
    let first = position(text, b':').ok_or(Error::Format)?;
    if first == 0 && !fraction {
        return Err(Error::Format);
    }
    let suffix = &text[first + 1..];
    let second = position(suffix, b':').ok_or(Error::Format)?;
    let tail = &suffix[second + 1..];
    if tail.is_empty() {
        return Err(Error::Format);
    }
    let hour = number(&text[..first], release)?;
    let minute = number(&suffix[..second], release)?;
    if let Some(period) = fraction.then(|| position(tail, b'.')).flatten() {
        let digits = &tail[period + 1..];
        if digits.is_empty() {
            return Err(Error::Format);
        }
        let second = number(&tail[..period], release)?;
        if digits.len() > 9 || digit_value(i32::from(digits[0]), release, 10).is_none() {
            return Err(Error::Format);
        }
        let nanos = number(digits, release)? * 10i32.pow(9 - digits.len() as u32);
        return Ok(([hour, minute, second], nanos));
    }
    Ok(([hour, minute, number(tail, release)?], 0))
}

fn trim(text: &[u16]) -> &[u16] {
    let first = text
        .iter()
        .position(|&item| item > 32)
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|&item| item > 32)
        .map_or(first, |last| last + 1);
    &text[first..end]
}

fn position(text: &[u16], unit: u8) -> Option<usize> {
    text.iter().position(|&item| item == u16::from(unit))
}

fn number(text: &[u16], release: i32) -> Parsed<i32> {
    if let Some(value) = parse_signed(text, 10, release, false) {
        return Ok(value as i32);
    }
    let prefix = if release < 9 {
        "For input string: \"".to_owned()
    } else if text.is_empty() {
        String::new()
    } else {
        format!("Error at index {} in: \"", failure_index(text, release))
    };
    let mut detail: Vec<_> = prefix.encode_utf16().collect();
    if !prefix.is_empty() {
        detail.extend_from_slice(text);
        detail.push(u16::from(b'"'));
    }
    Err(Error::Number(detail))
}

fn failure_index(text: &[u16], release: i32) -> usize {
    let start = usize::from(matches!(text.first(), Some(43 | 45)));
    let limit = if text.first() == Some(&45) {
        i32::MIN
    } else {
        -i32::MAX
    };
    let mut value = 0i32;
    for (index, &unit) in text.iter().enumerate().skip(start) {
        let next = digit_value(i32::from(unit), release, 10)
            .and_then(|digit| value.checked_mul(10)?.checked_sub(digit as i32));
        match next {
            Some(next) if next >= limit => value = next,
            _ => return index,
        }
    }
    start
}
