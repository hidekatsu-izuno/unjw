//! Java numeric input shared by text conversion and image metadata.
use super::{floating::parse, identifier::digit_value};

pub fn parse_signed(input: &[u16], radix: i32, release: i32, wide: bool) -> Option<i64> {
    let (digits, negative) = match input {
        [45, rest @ ..] => (rest, true),
        [43, rest @ ..] => (rest, false),
        _ => (input, false),
    };
    if digits.is_empty() {
        return None;
    }
    // Accumulate the negative magnitude so the minimum signed value fits.
    let value = digits.iter().try_fold(0i64, |value, &unit| {
        let digit = radix_digit(unit, radix, release)?;
        value
            .checked_mul(i64::from(radix))?
            .checked_sub(i64::from(digit))
    })?;
    let value = if negative {
        value
    } else {
        value.checked_neg()?
    };
    (wide || i32::try_from(value).is_ok()).then_some(value)
}

pub fn radix_digit(unit: u16, radix: i32, release: i32) -> Option<u32> {
    if unit <= 0x7f {
        char::from(unit as u8).to_digit(radix as u32)
    } else {
        digit_value(i32::from(unit), release, radix)
    }
}

pub fn parse_units(text: &[u16], wide: bool, release: i32) -> Result<u64, Vec<u16>> {
    let start = text
        .iter()
        .position(|&unit| unit > 32)
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|&unit| unit > 32)
        .map_or(start, |index| index + 1);
    let trimmed = &text[start..end];
    let parsed = String::from_utf16(trimmed)
        .ok()
        .and_then(|text| parse(&text, wide));
    parsed.ok_or_else(|| error_message(text, trimmed, release))
}

fn error_message(original: &[u16], trimmed: &[u16], release: i32) -> Vec<u16> {
    if trimmed.is_empty() {
        return "empty String".encode_utf16().collect();
    }
    let magnitude = match trimmed {
        [43 | 45, rest @ ..] => rest,
        _ => trimmed,
    };
    let (significand, radix) = match magnitude {
        [48, 88 | 120, rest @ ..] => (rest, 16),
        _ => (magnitude, 10),
    };
    if (radix == 10 || release >= 25)
        && significand
            .iter()
            .map_while(|&unit| char::from_u32(u32::from(unit)))
            .take_while(|&ch| ch == '.' || ch.is_digit(radix))
            .filter(|&ch| ch == '.')
            .nth(1)
            .is_some()
    {
        return "multiple points".encode_utf16().collect();
    }
    let mut message: Vec<_> = "For input string: \"".encode_utf16().collect();
    if release < 25 {
        message.extend_from_slice(trimmed);
    } else if original.len() > 1_000 {
        message.extend_from_slice(&original[..497]);
        message.extend(" ... ".encode_utf16());
        message.extend_from_slice(&original[original.len() - 498..]);
    } else {
        message.extend_from_slice(original);
    }
    message.push(u16::from(b'"'));
    message
}

pub use num_bigint::BigInt;
use num_bigint::Sign;

pub fn decimal(text: &str) -> Option<BigInt> {
    if text.is_ascii() {
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return BigInt::parse_bytes(text.as_bytes(), 10);
    }
    parse_big_integer(&text.encode_utf16().collect::<Vec<_>>(), 10)
}

pub fn digit(unit: u16, radix: u32) -> Option<u32> {
    let ch = char::from_u32(u32::from(unit))?;
    if let Some(value) = ch.to_digit(radix) {
        return Some(value);
    }
    let value = match ch {
        'Ａ'..='Ｚ' => u32::from(ch) - u32::from('Ａ') + 10,
        'ａ'..='ｚ' => u32::from(ch) - u32::from('ａ') + 10,
        _ if unicode_general_category::get_general_category(ch)
            == unicode_general_category::GeneralCategory::DecimalNumber =>
        {
            let mut start = u32::from(unit);
            while start > 0
                && char::from_u32(start - 1).is_some_and(|ch| {
                    unicode_general_category::get_general_category(ch)
                        == unicode_general_category::GeneralCategory::DecimalNumber
                })
            {
                start -= 1;
            }
            (u32::from(unit) - start) % 10
        }
        _ => return None,
    };
    (value < radix).then_some(value)
}

pub fn parse_big_integer(input: &[u16], radix: i32) -> Option<BigInt> {
    let radix = u32::try_from(radix)
        .ok()
        .filter(|radix| (2..=36).contains(radix))?;
    let (&first, rest) = input.split_first()?;
    let negative = first == b'-' as u16;
    let digits = if negative || first == b'+' as u16 {
        rest
    } else {
        input
    };
    if digits.is_empty() {
        return None;
    }
    let digits = digits
        .iter()
        .map(|&unit| digit(unit, radix).map(|d| d as u8))
        .collect::<Option<Vec<_>>>()?;
    BigInt::from_radix_be(
        if negative { Sign::Minus } else { Sign::Plus },
        &digits,
        radix,
    )
}
