use super::{Failure, Flags, Spec, Style, abi, justify, reserve};
use crate::runtime_cli::archive::big_integer;
use num_traits::Signed;

pub(super) fn integer(
    spec: &Spec,
    style: &Style,
    kind: i32,
    value: i64,
    text: Option<Vec<u16>>,
) -> Result<Vec<u16>, Failure> {
    let decimal = spec.conversion == b'd';
    let negative;
    let radix = match spec.conversion {
        b'o' => 8,
        b'x' => 16,
        _ => 10,
    };
    let digits = if kind == abi::BIG_INTEGER {
        let text = String::from_utf16_lossy(&text.unwrap_or_default());
        let integer = big_integer::decimal(&text)
            .ok_or_else(|| Failure::status(abi::Error::OUT_OF_MEMORY))?;
        negative = integer.is_negative();
        let digits = big_integer::render(&integer, radix)
            .ok_or_else(|| Failure::status(abi::Error::OUT_OF_MEMORY))?;
        digits.trim_start_matches('-').to_owned()
    } else if decimal {
        negative = value < 0;
        value.unsigned_abs().to_string()
    } else {
        let mismatch = spec.flags & (Flags::PLUS | Flags::SPACE | Flags::PARENTHESES);
        if !mismatch.is_empty() {
            return Err(Failure::mismatch(mismatch, spec.conversion));
        }
        negative = false;
        let unsigned = match kind {
            abi::BYTE => u64::from(value as u8),
            abi::SHORT => u64::from(value as u16),
            abi::INT => u64::from(value as u32),
            _ => value as u64,
        };
        if radix == 8 {
            format!("{unsigned:o}")
        } else {
            format!("{unsigned:x}")
        }
    };
    let prefix = match (spec.flags.contains(Flags::ALTERNATE), radix) {
        (true, 8) => "0",
        (true, 16) => "0x",
        _ => "",
    };
    assemble(spec, style, negative, prefix, &digits, decimal, Some(0))
}

pub(super) fn floating(spec: &Spec, style: &Style, value: f64) -> Result<Vec<u16>, Failure> {
    if value.is_nan() {
        return justify(
            spec,
            if spec.upper { "NAN" } else { "NaN" }
                .encode_utf16()
                .collect(),
        );
    }
    let negative = value.is_sign_negative();
    if value.is_infinite() {
        return assemble(spec, style, negative, "", "Infinity", false, None);
    }
    let value = value.abs();
    let precision = spec.precision.unwrap_or(6);
    if precision > (64 << 20) {
        return Err(Failure::status(abi::Error::OUT_OF_MEMORY));
    }
    if spec.conversion == b'a' {
        let (text, extra_fractional_digits) = hex_float(value, spec.precision);
        return assemble(
            spec,
            style,
            negative,
            "0x",
            &text,
            false,
            Some(extra_fractional_digits),
        );
    }
    let alternate = spec.flags.contains(Flags::ALTERNATE);
    let mut digits = Decimal::from_float(value, style.release);
    let text = match spec.conversion {
        b'e' => {
            digits.round(value, precision as i32 + 1);
            digits.scientific(precision, alternate)
        }
        b'f' => {
            digits.round(value, digits.exponent + 1 + precision as i32);
            digits.fixed(precision, alternate)
        }
        b'g' => {
            let precision = precision.max(1);
            digits.round(value, precision as i32);
            if digits.exponent < -4 || digits.exponent >= precision as i32 {
                digits.scientific(precision - 1, false)
            } else {
                digits.fixed((precision as i32 - 1 - digits.exponent) as usize, false)
            }
        }
        _ => unreachable!("checked float conversion"),
    };
    assemble(spec, style, negative, "", &text, true, Some(0))
}

fn assemble(
    spec: &Spec,
    style: &Style,
    negative: bool,
    prefix: &str,
    digits: &str,
    decimal: bool,
    zero_pad: Option<usize>,
) -> Result<Vec<u16>, Failure> {
    let flags = spec.flags;
    let parentheses = negative && flags.contains(Flags::PARENTHESES);
    let sign = if parentheses {
        '('
    } else if negative {
        '-'
    } else if flags.contains(Flags::PLUS) {
        '+'
    } else if flags.contains(Flags::SPACE) {
        ' '
    } else {
        '\0'
    };
    let mut chars = Vec::new();
    if sign != '\0' {
        chars.push(sign as u16);
    }
    chars.extend(
        prefix
            .bytes()
            .map(|byte| {
                if spec.upper {
                    byte.to_ascii_uppercase()
                } else {
                    byte
                }
            })
            .map(u16::from),
    );
    let (zero, point, separator, group_size) = if decimal {
        style.symbols
    } else {
        ('0', '.', ',', 0)
    };
    let integer_end = digits.find(['.', 'e']).unwrap_or(digits.len());
    let grouping = flags.contains(Flags::GROUP) && group_size != 0 && !digits.contains('e');
    let separators = if grouping {
        integer_end.saturating_sub(1) / group_size
    } else {
        0
    };
    let total = chars.len() + digits.len() + separators + usize::from(parentheses);
    if let Some(extra) = zero_pad
        && flags.contains(Flags::ZERO)
    {
        let pad = spec.width.unwrap_or(0).saturating_sub(total - extra);
        reserve(&mut chars, pad)?;
        chars.resize(chars.len() + pad, zero as u16);
    }
    reserve(
        &mut chars,
        digits.len() + separators + usize::from(parentheses),
    )?;
    for (index, byte) in digits.bytes().enumerate() {
        if grouping
            && index != 0
            && index < integer_end
            && (integer_end - index).is_multiple_of(group_size)
        {
            chars.push(separator as u16);
        }
        let ch = if decimal && byte.is_ascii_digit() {
            zero as u16 + u16::from(byte - b'0')
        } else if decimal && byte == b'.' {
            point as u16
        } else if spec.upper {
            u16::from(byte.to_ascii_uppercase())
        } else {
            u16::from(byte)
        };
        chars.push(ch);
    }
    if parentheses {
        chars.push(u16::from(b')'));
    }
    justify(spec, chars)
}

struct Decimal {
    // Base 10 digits without a sign or a decimal separator.
    digits: Vec<u8>,
    exponent: i32,
}

impl Decimal {
    fn from_float(value: f64, release: i32) -> Self {
        let text = unjw::wasm::archive_runtime::formatter_floating_text(value, release);
        let (decimal, power) = text
            .split_once('E')
            .map_or((text.as_str(), 0), |(decimal, power)| {
                (decimal, power.parse::<i32>().unwrap())
            });
        let point = decimal.find('.').unwrap_or(decimal.len());
        let digits: Vec<_> = decimal.bytes().filter(u8::is_ascii_digit).collect();
        let Some(first) = digits.iter().position(|&digit| digit != b'0') else {
            return Self {
                digits: vec![b'0'],
                exponent: 0,
            };
        };
        let last = digits.iter().rposition(|&digit| digit != b'0').unwrap();
        Self {
            digits: digits[first..=last].to_vec(),
            exponent: point as i32 - first as i32 - 1 + power,
        }
    }

    fn round(&mut self, value: f64, wanted: i32) {
        if wanted < 0 || (wanted == 0 && self.digits[0] < b'5') {
            self.digits = vec![b'0'];
            self.exponent = 0;
            return;
        }
        let wanted = wanted as usize;
        if wanted >= self.digits.len() {
            return;
        }
        let tie = self.digits[wanted] == b'5' && wanted + 1 == self.digits.len();
        let round_up = self.digits[wanted] >= b'5'
            && !(tie
                && super::super::big_decimal::below_decimal_half(value, self.exponent, wanted)
                    .unwrap_or(false));
        self.digits.truncate(wanted);
        if round_up {
            for digit in self.digits.iter_mut().rev() {
                if *digit != b'9' {
                    *digit += 1;
                    return;
                }
                *digit = b'0';
            }
            self.digits.insert(0, b'1');
            self.exponent += 1;
        }
    }

    fn digit(&self, index: i32) -> char {
        self.digits
            .get(index as usize)
            .copied()
            .map_or('0', char::from)
    }

    fn fixed(&self, precision: usize, alternate: bool) -> String {
        let mut text = String::new();
        for power in (0..=self.exponent.max(0)).rev() {
            text.push(self.digit(self.exponent - power));
        }
        if precision != 0 || alternate {
            text.push('.');
        }
        text.extend((1..=precision as i32).map(|n| self.digit(self.exponent + n)));
        text
    }

    fn scientific(&self, precision: usize, alternate: bool) -> String {
        let mut text = String::from(self.digit(0));
        if precision != 0 || alternate {
            text.push('.');
        }
        text.extend((1..=precision as i32).map(|n| self.digit(n)));
        text.push_str(&format!("e{:+03}", self.exponent));
        text
    }
}

fn hex_float(value: f64, precision: Option<usize>) -> (String, usize) {
    let bits = value.to_bits();
    let fraction = bits & ((1 << 52) - 1);
    let field = (bits >> 52) as i32;
    let mut exponent = if field != 0 {
        field - 1023
    } else if fraction == 0 {
        0
    } else {
        -1022
    };
    let mut mantissa = fraction | (u64::from(field != 0) << 52);
    let precision = precision.map(|value| value.max(1));
    if let Some(precision) = precision.filter(|&value| value < 13) {
        if field == 0 && mantissa != 0 {
            let scale = mantissa.leading_zeros() - 11;
            mantissa <<= scale;
            exponent -= scale as i32;
        }
        let shift = 52 - 4 * precision;
        let low = mantissa & ((1 << shift) - 1);
        let half = 1 << (shift - 1);
        mantissa >>= shift;
        if low > half || (low == half && mantissa & 1 != 0) {
            mantissa += 1;
        }
        if mantissa >> (4 * precision) == 2 {
            mantissa >>= 1;
            exponent += 1;
        }
        mantissa <<= shift;
    }
    let fraction = format!("{:013x}", mantissa & ((1 << 52) - 1));
    let mut digits = fraction.trim_end_matches('0').to_owned();
    let natural_digits = digits.len().max(1);
    let count = precision.unwrap_or(1).max(natural_digits);
    digits.extend(std::iter::repeat_n('0', count - digits.len()));
    // Java applies zero padding before filling trailing zeros to the requested precision.
    (
        format!("{}.{digits}p{exponent}", mantissa >> 52),
        count - natural_digits,
    )
}
