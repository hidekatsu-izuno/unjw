//! RowFilter comparisons. Numbers of different Java classes cannot always
//! use Comparable. Preserve decimal precision and arbitrary exponents without
//! converting large integral values to floating point.
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NumericValue {
    NegativeInfinity,
    Negative(std::cmp::Reverse<(i64, Vec<u8>)>),
    Zero,
    Positive(i64, Vec<u8>),
    Infinity,
    Nan,
}
fn number(s: &str) -> Option<NumericValue> {
    match s {
        "NaN" => return Some(NumericValue::Nan),
        "Infinity" => return Some(NumericValue::Infinity),
        "-Infinity" => return Some(NumericValue::NegativeInfinity),
        _ => {}
    }
    let negative = s.starts_with('-');
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (s, exp) = match s.split_once(['e', 'E']) {
        Some((base, e)) => (base, e.parse::<i64>().ok()?),
        None => (s, 0),
    };
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    let mut digits = whole.bytes().chain(fraction.bytes()).collect::<Vec<_>>();
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let Some(first) = digits.iter().position(|&d| d != b'0') else {
        return Some(NumericValue::Zero);
    };
    let place = exp.checked_add(whole.len() as i64 - first as i64)?;
    digits.drain(..first);
    while digits.last() == Some(&b'0') {
        digits.pop();
    }
    Some(if negative {
        NumericValue::Negative(std::cmp::Reverse((place, digits)))
    } else {
        NumericValue::Positive(place, digits)
    })
}

pub fn compare_filter_numbers(left: &str, right: &str) -> Option<Ordering> {
    Some(number(left)?.cmp(&number(right)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_filter_order() {
        let sorted = [
            "-Infinity",
            "-1E+2147483648",
            "-10",
            "-0.01",
            "0",
            "0.0001",
            "1",
            "1.00001",
            "9007199254740992",
            "9007199254740993",
            "1E+2147483647",
            "Infinity",
            "NaN",
        ];
        for pair in sorted.windows(2) {
            assert_eq!(
                compare_filter_numbers(pair[0], pair[1]),
                Some(Ordering::Less)
            );
        }
        assert_eq!(compare_filter_numbers("-0.0", "0"), Some(Ordering::Equal));
        assert_eq!(
            compare_filter_numbers("1.234E+3", "1234.00"),
            Some(Ordering::Equal)
        );
        assert_eq!(compare_filter_numbers("bad", "0"), None);
    }
}
