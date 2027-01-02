//! Primitive conversions for JSON numbers with a Java BigDecimal scale.

use unjw::wasm::archive_runtime::document as doc;

pub(super) fn convert(text: &str, operation: i32) -> Option<i64> {
    if operation == doc::DOUBLE_VALUE {
        return text.parse::<f64>().ok().map(|value| value.to_bits() as i64);
    }
    let decimal = Decimal::new(text);
    match operation {
        doc::LONG_VALUE => Some(decimal.wrapping()),
        doc::LONG_EXACT => decimal.exact(),
        doc::INT_EXACT => i32::try_from(decimal.exact()?).ok().map(i64::from),
        _ => None,
    }
}

pub(super) fn is_integral(text: &str) -> bool {
    Decimal::new(text).shift == 0
}

pub(super) fn equal(left: &str, right: &str, ignore_scale: bool) -> bool {
    let left = Decimal::new(left);
    let right = Decimal::new(right);
    let significant = |decimal: &Decimal<'_>| {
        let trim = if ignore_scale {
            decimal
                .digits()
                .rev()
                .take_while(|&digit| digit == 0)
                .count()
        } else {
            0
        };
        (
            decimal.shift.saturating_add(trim as i64),
            decimal.digits().count() - trim,
        )
    };
    let (left_shift, left_count) = significant(&left);
    let (right_shift, right_count) = significant(&right);
    (ignore_scale && left_count == 0 && right_count == 0)
        || (left_shift == right_shift
            && left
                .digits()
                .take(left_count)
                .skip_while(|&digit| digit == 0)
                .eq(right
                    .digits()
                    .take(right_count)
                    .skip_while(|&digit| digit == 0)))
}

struct Decimal<'a> {
    significand: &'a str,
    shift: i64,
    negative: bool,
    whole: usize,
}

impl<'a> Decimal<'a> {
    fn new(text: &'a str) -> Self {
        let (number, exponent) =
            text.split_once(['e', 'E'])
                .map_or((text, 0i64), |(number, raw)| {
                    let exponent = raw.parse().unwrap_or_else(|_| {
                        if raw.starts_with('-') {
                            i64::MIN
                        } else {
                            i64::MAX
                        }
                    });
                    (number, exponent)
                });
        let negative = number.starts_with('-');
        let significand = number.trim_start_matches('-');
        let (digits, fractional) = significand
            .split_once('.')
            .map_or((significand.len(), 0), |(whole, tail)| {
                (whole.len() + tail.len(), tail.len())
            });
        let shift = exponent.saturating_sub(fractional as i64);
        let truncated = shift.min(0).unsigned_abs();
        let whole = digits.saturating_sub(usize::try_from(truncated).unwrap_or(usize::MAX));
        Self {
            significand,
            shift,
            negative,
            whole,
        }
    }

    fn digits(&self) -> impl DoubleEndedIterator<Item = i64> + '_ {
        self.significand
            .bytes()
            .filter(|&byte| byte != b'.')
            .map(|byte| {
                let digit = i64::from(byte - b'0');
                if self.negative { -digit } else { digit }
            })
    }

    fn wrapping(&self) -> i64 {
        let whole = self.digits().take(self.whole).fold(0i64, |value, digit| {
            value.wrapping_mul(10).wrapping_add(digit)
        });
        whole.wrapping_mul(10i64.wrapping_pow(self.shift.clamp(0, 64) as u32))
    }

    fn exact(&self) -> Option<i64> {
        let mut digits = self.digits();
        let whole = digits
            .by_ref()
            .take(self.whole)
            .try_fold(0i64, |value, digit| {
                value.checked_mul(10)?.checked_add(digit)
            })?;
        if digits.any(|digit| digit != 0) {
            return None;
        }
        if whole == 0 || self.shift <= 0 {
            return Some(whole);
        }
        let shift = u32::try_from(self.shift).ok()?;
        whole.checked_mul(10i64.checked_pow(shift)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primitive_conversions_preserve_scale_sign_and_bounds() {
        assert_eq!(
            convert("-9223372036854775808", doc::LONG_EXACT),
            Some(i64::MIN)
        );
        assert_eq!(convert("9223372036854775808", doc::LONG_EXACT), None);
        assert_eq!(
            convert("9223372036854775808", doc::LONG_VALUE),
            Some(i64::MIN)
        );
        assert_eq!(convert("2147483648", doc::INT_EXACT), None);
        assert_eq!(
            convert("-2147483648.00", doc::INT_EXACT),
            Some(i64::from(i32::MIN))
        );
        assert_eq!(convert("1.0010", doc::LONG_EXACT), None);
        assert_eq!(convert("-1.999", doc::LONG_VALUE), Some(-1));
        assert_eq!(
            convert("1.25", doc::DOUBLE_VALUE),
            Some(1.25f64.to_bits() as i64)
        );
        assert_eq!(convert("0e1000000000000", doc::LONG_EXACT), Some(0));
        assert_eq!(convert("1e-1000000000000", doc::LONG_EXACT), None);
        assert_eq!(convert("1e1000000000000", doc::LONG_VALUE), Some(0));
        assert!(!is_integral("1.0"));
        assert!(is_integral("1.0e1"));
    }
}
