//! Java decimal arithmetic over the same signed BIGNUMs used by BigInteger.

mod context;

use std::{cmp::Ordering, fmt::Write as _};

use unjw::wasm::archive_runtime::{self as abi, Import, big_decimal as op, big_integer as int};
use openssl::bn::{BigNum, BigNumContext, BigNumRef};
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{
    big_integer as integer,
    http::{GuestArray, char_array, units},
};

use crate::runtime_cli::archive::Handle;
type Decimal = (BigNum, i32);
type Arithmetic<T> = std::result::Result<T, i32>;

enum ParseError {
    Ordinary(&'static str),
    Always(&'static str),
    Character(u16),
    Empty,
}

impl ParseError {
    fn message(self, release: i32) -> Option<Vec<u16>> {
        match self {
            Self::Always(message) => Some(message.encode_utf16().collect()),
            Self::Ordinary(message) if release >= 11 => Some(message.encode_utf16().collect()),
            Self::Character(character) if release >= 11 => Some("Character ".encode_utf16()
                .chain([character])
                .chain(" is neither a decimal digit number, decimal point, nor \"e\" notation exponential mark.".encode_utf16()).collect()),
            _ => None,
        }
    }
}

// DecimalFormat supplies normalized ASCII digits. Divide with the original
// scale as the preferred scale, including for percent and per-mille patterns.
pub(super) fn parse_formatted(text: &str, multiplier: u32, release: i32) -> Option<(BigNum, i32)> {
    let (value, scale) = parse(&text.encode_utf16().collect::<Vec<_>>(), release).ok()?;
    if multiplier == 1 {
        return Some((value, scale));
    }
    let divisor = BigNum::from_u32(multiplier).ok()?;
    divide_exact(&value, scale, &divisor, 0).ok()
}

fn parse(input: &[u16], release: i32) -> std::result::Result<Decimal, ParseError> {
    let Some(&first) = input.first() else {
        return Err(ParseError::Empty);
    };
    let (sign, body) = match first {
        45 => ("-", &input[1..]),
        43 => ("", &input[1..]),
        _ => ("", input),
    };
    let compact = body.len() <= 18;
    let mut coefficient = String::from(sign);
    let mut decimal_point = false;
    let mut fraction = 0_i64;
    let mut exponent = 0;
    for (index, &unit) in body.iter().enumerate() {
        match unit {
            46 if !decimal_point => decimal_point = true,
            46 => {
                return Err(ParseError::Ordinary(
                    "Character array contains more than one decimal point.",
                ));
            }
            69 | 101 => {
                exponent = parse_exponent(&body[index + 1..], release)?;
                break;
            }
            _ => {
                let digit = integer::digit(unit, 10).ok_or(if compact {
                    ParseError::Character(unit)
                } else {
                    ParseError::Ordinary(
                        "Character array is missing \"e\" notation exponential mark.",
                    )
                })?;
                coefficient.push(char::from(b'0' + digit as u8));
                fraction += i64::from(decimal_point);
            }
        }
    }
    if coefficient.len() == sign.len() {
        return Err(ParseError::Ordinary("No digits found."));
    }
    let scale = i32::try_from(fraction - exponent).map_err(|_| {
        if release < 21 {
            ParseError::Always("Scale out of range.")
        } else {
            ParseError::Ordinary("Exponent overflow.")
        }
    })?;
    let coefficient = integer::decimal(&coefficient).ok_or(ParseError::Empty)?;
    Ok((coefficient, scale))
}

fn parse_exponent(input: &[u16], release: i32) -> std::result::Result<i64, ParseError> {
    let (sign, mut digits) = match input.first() {
        Some(45) => (-1, &input[1..]),
        Some(43) => (1, &input[1..]),
        Some(_) => (1, input),
        None => return Err(ParseError::Empty),
    };
    if digits.is_empty() {
        return Err(ParseError::Empty);
    }
    while digits.len() > 10 && integer::digit(digits[0], 10) == Some(0) {
        digits = &digits[1..];
    }
    if digits.len() > 10 {
        return Err(ParseError::Ordinary("Too many nonzero exponent digits."));
    }
    let mut value = 0_i64;
    for &digit in digits {
        let digit = integer::digit(digit, 10).ok_or(ParseError::Ordinary("Not a digit."))?;
        value = 10 * value + i64::from(digit);
    }
    let value = sign * value;
    if release < 21 && i32::try_from(value).is_err() {
        return Err(ParseError::Ordinary("Exponent overflow."));
    }
    Ok(value)
}

// DecimalFormat rounds the magnitude, but CEILING and FLOOR need the sign.
pub(super) fn rounded_magnitude(
    magnitude: f64,
    negative: bool,
    places: usize,
    mode: op::Rounding,
) -> Option<String> {
    if magnitude.fract() == 0.0 {
        return Some(magnitude.to_string());
    }
    // A short spelling can hide a non-zero remainder for directed modes
    // and UNNECESSARY. Only nearest rounding can use the spelling here.
    if matches!(
        mode,
        op::Rounding::HalfEven | op::Rounding::HalfUp | op::Rounding::HalfDown
    ) {
        let shortest = magnitude.to_string();
        if shortest
            .split_once('.')
            .is_none_or(|(_, fraction)| fraction.len() <= places)
        {
            return Some(shortest);
        }
        if matches!(mode, op::Rounding::HalfEven) {
            return Some(format!("{magnitude:.places$}"));
        }
    }
    let signed = if negative { -magnitude } else { magnitude };
    let (coefficient, scale) = exact_double(signed.to_bits())?;
    let (rounded, _) = set_scale(&coefficient, scale, places as i32, mode).ok()?;
    let digits = digits(&rounded).ok()?;
    let magnitude = digits.trim_start_matches('-');
    if places == 0 {
        return Some(magnitude.to_owned());
    }
    let mut text = format!("{magnitude:0>width$}", width = places + 1);
    text.insert(text.len() - places, '.');
    Some(text)
}

// Formatter's shortest decimal can end in 5 even though the actual
// magnitude is just below the rounding boundary.
pub(super) fn below_decimal_half(value: f64, exponent: i32, position: usize) -> Option<bool> {
    let (coefficient, scale) = exact_double(value.to_bits())?;
    let digits = digits(&coefficient).ok()?;
    let actual = digits.len() as i32 - scale - 1;
    Some(
        actual < exponent
            || (actual == exponent
                && digits.as_bytes().get(position).copied().unwrap_or(b'0') < b'5'),
    )
}

fn exact_double(bits: u64) -> Option<Decimal> {
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent == 0x7ff {
        return None;
    }
    let fraction = bits & ((1 << 52) - 1);
    let (mut mantissa, mut power) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    if mantissa == 0 {
        return Some((BigNum::new().ok()?, 0));
    }
    let remove = (mantissa.trailing_zeros() as i32).min((-power).max(0));
    mantissa >>= remove;
    power += remove;
    let mut numerator = BigNum::from_slice(&mantissa.to_be_bytes()).ok()?;
    numerator.set_negative(bits >> 63 != 0);
    if power >= 0 {
        return Some((integer::unary(&numerator, int::SHIFT_LEFT, power)?, 0));
    }
    let five = BigNum::from_u32(5).ok()?;
    let fraction = integer::unary(&five, int::POW, -power)?;
    Some((
        integer::binary(&numerator, &fraction, int::MULTIPLY)?,
        -power,
    ))
}

fn zero(value: &BigNumRef) -> bool {
    value.num_bits() == 0
}

fn check_scale(scale: i64, value: &BigNumRef) -> Arithmetic<i32> {
    i32::try_from(scale).or_else(|_| {
        let too_high = scale > i64::from(i32::MAX);
        if zero(value) {
            Ok(if too_high { i32::MAX } else { i32::MIN })
        } else {
            Err(if too_high {
                op::UNDERFLOW
            } else {
                op::OVERFLOW
            })
        }
    })
}

fn digits(value: &BigNumRef) -> Arithmetic<String> {
    integer::render(value, 10).ok_or(op::RANGE)
}

fn power_of_ten_bits(places: i32) -> i64 {
    i64::from(places) * 3_321_928 / 1_000_000 + 1
}

fn scale_up(value: &BigNumRef, places: i64) -> Arithmetic<BigNum> {
    if places == 0 || zero(value) {
        return value.to_owned().map_err(|_| op::RANGE);
    }
    let places = i32::try_from(places).map_err(|_| op::UNDERFLOW)?;
    // A Java BigInteger cannot exceed Integer.MAX_VALUE bits. Avoid building
    // a power outside that magnitude when a scale differs by billions.
    if power_of_ten_bits(places) + i64::from(value.num_bits()) - 2 > i64::from(i32::MAX) {
        return Err(op::RANGE);
    }
    let ten = BigNum::from_u32(10).map_err(|_| op::RANGE)?;
    let power = integer::unary(&ten, int::POW, places).ok_or(op::RANGE)?;
    integer::binary(value, &power, int::MULTIPLY).ok_or(op::RANGE)
}

fn rescale(value: &BigNumRef, from: i32, to: i32, exact: bool) -> Arithmetic<BigNum> {
    let mode = if exact {
        op::Rounding::Unnecessary
    } else {
        op::Rounding::Down
    };
    rescale_with_rounding(value, from, to, mode)
}

fn set_scale(value: &BigNumRef, from: i32, to: i32, mode: op::Rounding) -> Arithmetic<Decimal> {
    let drop = i64::from(from) - i64::from(to);
    if drop > 0 && !zero(value) {
        let drop = i32::try_from(drop).map_err(|_| op::UNDERFLOW)?;
        if power_of_ten_bits(drop) > i64::from(i32::MAX) {
            return Err(op::RANGE);
        }
    }
    Ok((rescale_with_rounding(value, from, to, mode)?, to))
}

fn rescale_with_rounding(
    value: &BigNumRef,
    from: i32,
    to: i32,
    mode: op::Rounding,
) -> Arithmetic<BigNum> {
    let change = i64::from(to) - i64::from(from);
    if change >= 0 || zero(value) {
        return scale_up(value, change.max(0));
    }
    let drop = i32::try_from(-change).map_err(|_| op::UNDERFLOW)? as usize;
    let source = digits(value)?;
    let sign = usize::from(value.is_negative());
    let magnitude = &source.as_bytes()[sign..];
    let (keep, round_up) = round_digits(magnitude, drop, mode, value.is_negative())?;
    let whole = if keep == 0 {
        BigNum::new().map_err(|_| op::RANGE)?
    } else {
        integer::decimal(&source[..sign + keep]).ok_or(op::RANGE)?
    };
    if round_up {
        add_unit(whole, value.is_negative())
    } else {
        Ok(whole)
    }
}

// Shared by setScale and DecimalFormat. A drop larger than the coefficient
// includes implicit zeroes between the rounding point and the first digit.
pub(super) fn round_digits(
    magnitude: &[u8],
    drop: usize,
    mode: op::Rounding,
    negative: bool,
) -> Arithmetic<(usize, bool)> {
    let keep = magnitude.len().saturating_sub(drop);
    let (retained, discarded) = magnitude.split_at(keep);
    let round_up = if discarded.iter().any(|&digit| digit != b'0') {
        let odd = retained.last().is_some_and(|&digit| digit % 2 != 0);
        increment(mode, negative, odd, || {
            if discarded.len() != drop {
                return Ok(Ordering::Less);
            }
            Ok(discarded[0].cmp(&b'5').then_with(|| {
                if discarded[1..].iter().any(|&digit| digit != b'0') {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            }))
        })?
    } else {
        false
    };
    Ok((keep, round_up))
}

fn add_unit(whole: BigNum, negative: bool) -> Arithmetic<BigNum> {
    let mut unit = BigNum::from_u32(1).map_err(|_| op::RANGE)?;
    unit.set_negative(negative);
    integer::binary(&whole, &unit, int::ADD).ok_or(op::RANGE)
}

fn increment(
    mode: op::Rounding,
    negative: bool,
    odd: bool,
    compare_half: impl FnOnce() -> Arithmetic<Ordering>,
) -> Arithmetic<bool> {
    use op::Rounding::*;
    Ok(match mode {
        Unnecessary => return Err(op::ROUNDING),
        Up => true,
        Down => false,
        Ceiling => !negative,
        Floor => negative,
        HalfUp | HalfDown | HalfEven => match compare_half()? {
            Ordering::Greater => true,
            Ordering::Equal => matches!(mode, HalfUp) || matches!(mode, HalfEven) && odd,
            Ordering::Less => false,
        },
    })
}

fn divide(
    left: &BigNumRef,
    ls: i32,
    right: &BigNumRef,
    rs: i32,
    scale: i32,
    rounding: i32,
) -> Arithmetic<Decimal> {
    let mode = *op::Rounding::VALUES
        .get(rounding as usize)
        .ok_or(op::RANGE)?;
    let scale_with_divisor = check_scale(i64::from(scale) + i64::from(rs), left)?;
    // Java checks the scale sums before raising either coefficient. The
    // subsequent adjustment uses signed 32-bit arithmetic.
    let (raise_left, raise_right) = if scale_with_divisor > ls {
        (scale.wrapping_add(rs).wrapping_sub(ls).max(0), 0)
    } else {
        let scale_with_dividend = check_scale(i64::from(ls) - i64::from(scale), right)?;
        (0, scale_with_dividend.wrapping_sub(rs).max(0))
    };
    let power = raise_left.max(raise_right);
    if power_of_ten_bits(power) > i64::from(i32::MAX) {
        return Err(op::RANGE);
    }
    let scaled_left = (raise_left != 0)
        .then(|| scale_up(left, i64::from(raise_left)))
        .transpose()?;
    let scaled_right = (raise_right != 0)
        .then(|| scale_up(right, i64::from(raise_right)))
        .transpose()?;
    let left = scaled_left.as_deref().unwrap_or(left);
    let right = scaled_right.as_deref().unwrap_or(right);
    if zero(right) {
        return Err(if left.num_bits() <= 63 && power < 19 {
            op::DIVIDE_BY_ZERO
        } else {
            op::BIG_DIVIDE_BY_ZERO
        });
    }
    let negative = left.is_negative() != right.is_negative();
    let mut quotient = BigNum::new().map_err(|_| op::RANGE)?;
    let mut remainder = BigNum::new().map_err(|_| op::RANGE)?;
    let mut context = BigNumContext::new().map_err(|_| op::RANGE)?;
    quotient
        .div_rem(&mut remainder, left, right, &mut context)
        .map_err(|_| op::RANGE)?;
    if !zero(&remainder)
        && increment(mode, negative, quotient.is_odd(), || {
            let mut double = BigNum::new().map_err(|_| op::RANGE)?;
            double.lshift1(&remainder).map_err(|_| op::RANGE)?;
            Ok(double.ucmp(right))
        })?
    {
        quotient = add_unit(quotient, negative)?;
    }
    Ok((quotient, scale))
}

fn binary(
    left: &BigNumRef,
    ls: i32,
    right: &BigNumRef,
    rs: i32,
    operation: i32,
) -> Arithmetic<Decimal> {
    if operation == op::DIVIDE_EXACT {
        return divide_exact(left, ls, right, rs);
    }
    if operation == op::DIVIDE_INTEGRAL {
        return divide_integral(left, ls, right, rs);
    }
    if operation == op::MULTIPLY {
        let scale = check_scale(i64::from(ls) + i64::from(rs), left)?;
        return Ok((
            integer::binary(left, right, int::MULTIPLY).ok_or(op::RANGE)?,
            scale,
        ));
    }
    let scale = ls.max(rs);
    // Addition and subtraction borrow both coefficients. At most one
    // needs rescaling, and zero has the same coefficient at every scale.
    let scaled;
    let (left, right): (&BigNumRef, &BigNumRef) = match ls.cmp(&rs) {
        Ordering::Less if !zero(left) => {
            scaled = scale_up(left, i64::from(rs) - i64::from(ls))?;
            (&scaled, right)
        }
        Ordering::Greater if !zero(right) => {
            scaled = scale_up(right, i64::from(ls) - i64::from(rs))?;
            (left, &scaled)
        }
        _ => (left, right),
    };
    let operation = if operation == op::ADD {
        int::ADD
    } else {
        int::SUBTRACT
    };
    Ok((
        integer::binary(left, right, operation).ok_or(op::RANGE)?,
        scale,
    ))
}

fn divide_exact(left: &BigNumRef, ls: i32, right: &BigNumRef, rs: i32) -> Arithmetic<Decimal> {
    if zero(right) {
        return Err(if zero(left) {
            op::UNDEFINED_DIVISION
        } else {
            op::EXACT_DIVIDE_BY_ZERO
        });
    }
    let preferred = i64::from(ls) - i64::from(rs);
    if zero(left) {
        let scale = check_scale(preferred, left)?;
        return Ok((left.to_owned().map_err(|_| op::RANGE)?, scale));
    }
    check_division_scale(left, right, preferred)?;

    let gcd = integer::binary(left, right, int::GCD).ok_or(op::RANGE)?;
    let mut coefficient = integer::binary(left, &gcd, int::DIVIDE).ok_or(op::RANGE)?;
    coefficient.set_negative(left.is_negative() != right.is_negative());
    let mut denominator = integer::binary(right, &gcd, int::DIVIDE).ok_or(op::RANGE)?;
    denominator.set_negative(false);

    let digits = denominator.to_vec();
    let whole_bytes = digits.iter().rev().take_while(|&&digit| digit == 0).count();
    let twos =
        whole_bytes as i32 * 8 + digits[digits.len() - 1 - whole_bytes].trailing_zeros() as i32;
    if twos != 0 {
        let mut shifted = BigNum::new().map_err(|_| op::RANGE)?;
        shifted.rshift(&denominator, twos).map_err(|_| op::RANGE)?;
        denominator = shifted;
    }
    let mut fives = 0;
    for (power, exponent) in [(1_220_703_125, 13), (5, 1)] {
        while denominator.mod_word(power).map_err(|_| op::RANGE)? == 0 {
            denominator.div_word(power).map_err(|_| op::RANGE)?;
            fives += exponent;
        }
    }
    if denominator.num_bits() != 1 {
        return Err(op::NON_TERMINATING_DIVISION);
    }
    let scale = i32::try_from(preferred + i64::from(twos.max(fives)))
        .map_err(|_| op::NON_TERMINATING_DIVISION)?;
    match twos.cmp(&fives) {
        Ordering::Less => {
            let mut shifted = BigNum::new().map_err(|_| op::RANGE)?;
            shifted
                .lshift(&coefficient, fives - twos)
                .map_err(|_| op::RANGE)?;
            coefficient = shifted;
        }
        Ordering::Greater => {
            let five = BigNum::from_u32(5).map_err(|_| op::RANGE)?;
            let power = integer::unary(&five, int::POW, twos - fives).ok_or(op::RANGE)?;
            coefficient = integer::binary(&coefficient, &power, int::MULTIPLY).ok_or(op::RANGE)?;
        }
        Ordering::Equal => {}
    }
    Ok((coefficient, scale))
}

fn divide_integral(left: &BigNumRef, ls: i32, right: &BigNumRef, rs: i32) -> Arithmetic<Decimal> {
    if zero(right) {
        return Err(if zero(left) {
            op::UNDEFINED_DIVISION
        } else {
            op::EXACT_DIVIDE_BY_ZERO
        });
    }
    let difference = i64::from(ls) - i64::from(rs);
    let preferred = difference.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    if zero(left) || compare_magnitude(left, ls, right, rs)? == Ordering::Less {
        return Ok((BigNum::new().map_err(|_| op::RANGE)?, preferred));
    }

    let working_bound = difference.abs() + 5 * i64::from(right.num_bits()) + 3;
    if working_bound > i64::from(i32::MAX) / 4 {
        let (x, y, adjust) = normalized_precisions(left, right)?;
        let precision = (x + (10 * y + 2) / 3 + difference.abs() + 2).min(i64::from(i32::MAX));
        let working = precision + y - x - adjust;
        check_scale(difference + working, left)?;
        let power = check_scale(working.abs(), left)?;
        if power_of_ten_bits(power) > i64::from(i32::MAX) {
            return Err(op::RANGE);
        }
    }

    // Keep an exact integer in its compact representation when a negative
    // preferred scale would otherwise require materializing trailing zeros.
    if preferred < 0
        && let Ok((coefficient, scale)) = divide_exact(left, ls, right, rs)
        && scale <= 0
    {
        return Ok((coefficient, scale));
    }

    let (coefficient, _) = divide(left, ls, right, rs, 0, op::Rounding::Down as i32)?;
    if preferred >= 0 {
        return Ok((scale_up(&coefficient, i64::from(preferred))?, preferred));
    }
    let text = digits(&coefficient)?;
    let zeros = text.bytes().rev().take_while(|&unit| unit == b'0').count();
    let removed = zeros.min((-i64::from(preferred)) as usize);
    if removed == 0 {
        return Ok((coefficient, 0));
    }
    let coefficient = integer::decimal(&text[..text.len() - removed]).ok_or(op::RANGE)?;
    Ok((coefficient, -(removed as i64) as i32))
}

fn check_division_scale(left: &BigNumRef, right: &BigNumRef, preferred: i64) -> Arithmetic<()> {
    let status = op::NON_TERMINATING_DIVISION;
    i32::try_from(preferred).map_err(|_| status)?;
    // The JDK's temporary precision can reject a working scale beyond the
    // signed range even when removing decimal zeroes would fit the quotient.
    let bound = (i64::from(right.num_bits()) * 13 + 2) / 3;
    if preferred.max(0) + bound > i64::from(i32::MAX) {
        let (x, y, adjust) = normalized_precisions(left, right)?;
        let precision = (x + (10 * y + 2) / 3).min(i64::from(i32::MAX));
        let working = precision + y - x - adjust;
        i32::try_from(working).map_err(|_| status)?;
        i32::try_from(preferred + working).map_err(|_| status)?;
    }
    Ok(())
}

fn normalized_precisions(left: &BigNumRef, right: &BigNumRef) -> Arithmetic<(i64, i64, i64)> {
    let lhs = digits(left)?;
    let rhs = digits(right)?;
    let lhs = lhs.trim_start_matches('-');
    let rhs = rhs.trim_start_matches('-');
    let length = lhs.len().max(rhs.len());
    let left = lhs.bytes().chain(std::iter::repeat(b'0')).take(length);
    let right = rhs.bytes().chain(std::iter::repeat(b'0')).take(length);
    let adjust = i64::from(left.cmp(right) == Ordering::Greater);
    Ok((lhs.len() as i64, rhs.len() as i64, adjust))
}

fn unary(value: &BigNumRef, scale: i32, operation: i32, argument: i32) -> Arithmetic<Decimal> {
    match operation {
        op::NEGATE | op::ABS => Ok((
            integer::unary(
                value,
                if operation == op::ABS {
                    int::ABS
                } else {
                    int::NEGATE
                },
                0,
            )
            .ok_or(op::RANGE)?,
            scale,
        )),
        op::SET_SCALE => set_scale(value, scale, argument, op::Rounding::Unnecessary),
        op::SET_SCALE_WITH_ROUNDING..=op::SET_SCALE_LAST => {
            let mode = op::Rounding::VALUES[(operation - op::SET_SCALE_WITH_ROUNDING) as usize];
            set_scale(value, scale, argument, mode)
        }
        op::ROUND_CONTEXT..=op::ROUND_CONTEXT_LAST => {
            let mode = op::Rounding::VALUES[(operation - op::ROUND_CONTEXT) as usize];
            round_context(value, scale, argument, mode)
        }
        op::INTEGER | op::INTEGER_EXACT => {
            Ok((rescale(value, scale, 0, operation == op::INTEGER_EXACT)?, 0))
        }
        op::POW => {
            if !(0..=999_999_999).contains(&argument) {
                return Err(op::INVALID_OPERATION);
            }
            let result_scale = check_scale(i64::from(scale) * i64::from(argument), value)?;
            // Reject coefficients known to exceed BigInteger's bit limit before allocating.
            let bits = i64::from(value.num_bits() - 1) * i64::from(argument) + 1;
            if bits > i64::from(i32::MAX) {
                return Err(op::RANGE);
            }
            let coefficient = integer::unary(value, int::POW, argument).ok_or(op::RANGE)?;
            Ok((coefficient, result_scale))
        }
        op::STRIP_ZEROES => {
            if zero(value) {
                return Ok((BigNum::new().map_err(|_| op::RANGE)?, 0));
            }
            let content = digits(value)?;
            let trimmed = content.trim_end_matches('0');
            let result_scale = check_scale(
                i64::from(scale) - (content.len() - trimmed.len()) as i64,
                value,
            )?;
            Ok((integer::decimal(trimmed).ok_or(op::RANGE)?, result_scale))
        }
        _ => {
            let shift = i64::from(argument) * if operation == op::MOVE_LEFT { 1 } else { -1 };
            let adjusted = check_scale(i64::from(scale) + shift, value)?;
            let result_scale = if operation == op::SCALE_BY_POWER {
                adjusted
            } else {
                adjusted.max(0)
            };
            Ok((
                scale_up(value, i64::from(result_scale) - i64::from(adjusted))?,
                result_scale,
            ))
        }
    }
}

fn round_context(
    value: &BigNumRef,
    scale: i32,
    precision: i32,
    mode: op::Rounding,
) -> Arithmetic<Decimal> {
    let mut coefficient = value.to_owned().map_err(|_| op::RANGE)?;
    let mut scale = scale;
    if precision == 0 {
        return Ok((coefficient, scale));
    }
    loop {
        let digits = digits(&coefficient)?;
        let drop = digits.trim_start_matches('-').len() as i64 - i64::from(precision);
        if drop <= 0 {
            return Ok((coefficient, scale));
        }
        let working_scale = i64::from(scale) - drop;
        let rounded_scale = i32::try_from(working_scale).map_err(|_| {
            if working_scale as i32 > 0 {
                op::UNDERFLOW
            } else {
                op::OVERFLOW
            }
        })?;
        coefficient = rescale_with_rounding(&coefficient, scale, rounded_scale, mode)?;
        scale = rounded_scale;
    }
}

fn parse_context(input: &[u16], release: i32) -> Option<(i32, i32)> {
    let value = String::from_utf16(input).ok()?;
    let (precision, rounding) = value
        .strip_prefix("precision=")?
        .split_once(" roundingMode=")?;
    let precision: Vec<_> = precision.encode_utf16().collect();
    let precision = super::integer_parse::parse(&precision, 10, release, false)? as i32;
    let rounding = op::Rounding::NAMES
        .iter()
        .position(|&name| name == rounding)?;
    Some((precision, rounding as i32))
}

fn compare(left: &BigNumRef, ls: i32, right: &BigNumRef, rs: i32) -> Arithmetic<Ordering> {
    if ls == rs {
        return Ok(left.cmp(right));
    }
    let sign = |value: &BigNumRef| integer::read(value, int::SIGN, 0).expect("BigInteger sign");
    let (a, b) = (sign(left), sign(right));
    if a != b || a == 0 {
        return Ok(a.cmp(&b));
    }
    let result = compare_magnitude(left, ls, right, rs)?;
    Ok(if a < 0 { result.reverse() } else { result })
}

fn compare_magnitude(
    left: &BigNumRef,
    ls: i32,
    right: &BigNumRef,
    rs: i32,
) -> Arithmetic<Ordering> {
    if ls == rs {
        return Ok(left.ucmp(right));
    }
    let left = digits(left)?;
    let right = digits(right)?;
    let (left, right) = (left.trim_start_matches('-'), right.trim_start_matches('-'));
    let left_position = left.len() as i64 - i64::from(ls);
    let right_position = right.len() as i64 - i64::from(rs);
    let result = left_position.cmp(&right_position).then_with(|| {
        let length = left.len().max(right.len());
        let mut left = left.bytes().chain(std::iter::repeat(b'0')).take(length);
        let right = right.bytes().chain(std::iter::repeat(b'0')).take(length);
        left.by_ref().cmp(right)
    });
    Ok(result)
}

// Binary32 can represent every binary16 midpoint exactly. Only when
// conversion lands on a midpoint can rounding twice change the result.
fn half_bits(value: &BigNumRef, scale: i32, rounded: f32) -> Arithmetic<u16> {
    use super::floating::{from_half, to_half};
    let sign = if value.is_negative() { 0x8000 } else { 0 };
    let magnitude = rounded.abs();
    let bits = to_half(magnitude.to_bits());
    let number = |bits| f32::from_bits(from_half(bits));
    if magnitude == number(bits) || magnitude > 65520.0 {
        return Ok(sign | bits);
    }
    let lower = if magnitude < number(bits) { bits - 1 } else { bits };
    // The overflow threshold uses the hypothetical finite successor of 65504.
    let upper_value = if lower == 0x7bff { 65536.0 } else { number(lower + 1) };
    if magnitude != (number(lower) + upper_value) * 0.5 {
        return Ok(sign | bits);
    }
    let (midpoint, places) = exact_double(f64::from(magnitude).to_bits()).ok_or(op::RANGE)?;
    let rounded = match compare_magnitude(value, scale, &midpoint, places)? {
        Ordering::Less => lower,
        Ordering::Greater => lower + 1,
        Ordering::Equal => bits,
    };
    Ok(sign | rounded)
}

fn read(value: &BigNumRef, scale: i32, operation: i32, argument: i32) -> Arithmetic<i64> {
    match operation {
        op::PRECISION => Ok(digits(value)?.trim_start_matches('-').len() as i64),
        op::TO_LONG => {
            if scale <= 0 {
                let unscaled = integer::read(value, int::LONG, 0).ok_or(op::RANGE)?;
                return Ok(unscaled.wrapping_mul(10_i64.wrapping_pow(scale.unsigned_abs())));
            }
            let whole = rescale(value, scale, 0, false)?;
            integer::read(&whole, int::LONG, 0).ok_or(op::RANGE)
        }
        op::EXACT_LONG => {
            if zero(value) {
                return Ok(0);
            }
            if digits(value)?.trim_start_matches('-').len() as i64 - i64::from(scale) > 19 {
                return Err(op::OVERFLOW);
            }
            let whole = rescale(value, scale, 0, true)?;
            if integer::read(&whole, int::BIT_LENGTH, 0).ok_or(op::RANGE)? > i64::from(argument) {
                return Err(op::OVERFLOW);
            }
            integer::read(&whole, int::LONG, 0).ok_or(op::RANGE)
        }
        op::HALF_BITS | op::FLOAT_BITS | op::DOUBLE_BITS => {
            let text = format!("{}E{}", digits(value)?, -i64::from(scale));
            if operation == op::HALF_BITS {
                let rounded = text.parse::<f32>().map_err(|_| op::RANGE)?;
                Ok(i64::from(half_bits(value, scale, rounded)?))
            } else if operation == op::FLOAT_BITS {
                Ok(i64::from(
                    text.parse::<f32>().map_err(|_| op::RANGE)?.to_bits(),
                ))
            } else {
                Ok(text.parse::<f64>().map_err(|_| op::RANGE)?.to_bits() as i64)
            }
        }
        _ => Err(op::RANGE),
    }
}

fn render(value: &BigNumRef, scale: i32, mode: i32) -> Arithmetic<String> {
    let source = digits(value)?;
    let negative = value.is_negative();
    let digits = source.trim_start_matches('-');
    let exponent = digits.len() as i64 - 1 - i64::from(scale);
    if mode == op::PLAIN || (scale >= 0 && exponent >= -6) {
        if scale == 0 {
            return Ok(source);
        }
        if scale < 0 && zero(value) {
            return Ok("0".to_owned());
        }
        let mut output = String::new();
        let size = (digits.len() as i64 - i64::from(scale)).max(i64::from(scale) + 2)
            + i64::from(negative);
        if size > i64::from(i32::MAX) {
            return Err(op::RANGE);
        }
        output.try_reserve(size as usize).map_err(|_| op::RANGE)?;
        if negative {
            output.push('-');
        }
        let point = digits.len() as i64 - i64::from(scale);
        if scale < 0 {
            output.push_str(digits);
            zeroes(&mut output, scale.unsigned_abs() as usize);
        } else if point <= 0 {
            output.push_str("0.");
            zeroes(&mut output, (-point) as usize);
            output.push_str(digits);
        } else {
            output.push_str(&digits[..point as usize]);
            output.push('.');
            output.push_str(&digits[point as usize..]);
        }
        return Ok(output);
    }
    let mut coefficient = String::new();
    if negative {
        coefficient.push('-');
    }
    let mut written_exponent = exponent;
    let leading = if mode == op::ENGINEERING {
        let remainder = exponent.rem_euclid(3);
        written_exponent -= remainder;
        remainder as usize + 1
    } else {
        1
    };
    if mode == op::ENGINEERING && zero(value) {
        coefficient.push_str(match leading {
            1 => "0",
            2 => "0.00",
            _ => "0.0",
        });
        if leading > 1 {
            written_exponent += 3;
        }
    } else if leading >= digits.len() {
        coefficient.push_str(digits);
        zeroes(&mut coefficient, leading - digits.len());
    } else {
        coefficient.push_str(&digits[..leading]);
        coefficient.push('.');
        coefficient.push_str(&digits[leading..]);
    }
    if written_exponent != 0 || mode != op::ENGINEERING {
        write!(coefficient, "E{written_exponent:+}").expect("write decimal exponent");
    }
    Ok(coefficient)
}

fn zeroes(output: &mut String, count: usize) {
    output.extend(std::iter::repeat_n('0', count));
}

pub(super) fn json_number(input: &[u16]) -> Option<String> {
    let (value, scale) = parse(input, 25).ok()?;
    render(&value, scale, op::SCIENTIFIC).ok()
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::MathContextParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, release: i32| {
            let text = units(&mut caller, &input)?;
            Ok(parse_context(&text, release).unwrap_or((0, -1)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, offset: i32, length: i32, release: i32| {
            let text = units(&mut caller, &input)?;
            let parsed = usize::try_from(offset)
                .ok()
                .zip(usize::try_from(length).ok())
                .and_then(|(start, len)| text.get(start..start + len))
                .ok_or(ParseError::Always(
                    "Bad offset or len arguments for char[] input.",
                ))
                .and_then(|text| parse(text, release));
            match parsed {
                Ok((value, scale)) => Ok((Some(ExternRef::new(&mut caller, value)?), scale, None)),
                Err(error) => Ok((
                    None,
                    0,
                    error
                        .message(release)
                        .map(|message| char_array(&mut caller, &input, message))
                        .transpose()?,
                )),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalExactDouble.name(),
        |mut caller: Caller<'_, T>, bits: i64| match exact_double(bits as u64) {
            Some((value, scale)) => Ok((Some(ExternRef::new(&mut caller, value)?), scale)),
            None => Ok((None, 0)),
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalContext.name(),
        |mut caller: Caller<'_, T>, left: Handle, ls: i32, right: Handle, rs: i32,
         operation: i32, precision: i32, rounding: i32| {
            let result = context::calculate(
                integer::value(&caller, &left)?, ls, integer::value(&caller, &right)?, rs,
                operation, precision, rounding,
            );
            marshal(&mut caller, result)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalBinary.name(),
        |mut caller: Caller<'_, T>,
         left: Handle,
         ls: i32,
         right: Handle,
         rs: i32,
         operation: i32| {
            let result = binary(
                integer::value(&caller, &left)?,
                ls,
                integer::value(&caller, &right)?,
                rs,
                operation,
            );
            marshal(&mut caller, result)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalDivide.name(),
        |mut caller: Caller<'_, T>,
         left: Handle,
         ls: i32,
         right: Handle,
         rs: i32,
         scale: i32,
         rounding: i32| {
            let result = divide(
                integer::value(&caller, &left)?,
                ls,
                integer::value(&caller, &right)?,
                rs,
                scale,
                rounding,
            );
            marshal(&mut caller, result)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalUnary.name(),
        |mut caller: Caller<'_, T>, input: Handle, scale: i32, operation: i32, argument: i32| {
            let result = unary(integer::value(&caller, &input)?, scale, operation, argument);
            marshal(&mut caller, result)
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::BigDecimalRead.name(),
        |caller: Caller<'_, T>, input: Handle, scale: i32, operation: i32, argument: i32| match read(integer::value(&caller, &input)?, scale, operation, argument) {
            Ok(value) => Ok((op::OK, value)),
            Err(status) => Ok((status, 0)),
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalCompare.name(),
        |caller: Caller<'_, T>, left: Handle, ls: i32, right: Handle, rs: i32| {
            Ok(compare(
                integer::value(&caller, &left)?,
                ls,
                integer::value(&caller, &right)?,
                rs,
            )
            .map_err(|_| wasmtime::format_err!("BigDecimal comparison failed"))?
                as i32)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigDecimalRender.name(),
        |mut caller: Caller<'_, T>, input: Handle, scale: i32, mode: i32, template: GuestArray| {
            render(integer::value(&caller, &input)?, scale, mode)
                .ok()
                .map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}

fn marshal<T>(
    caller: &mut Caller<'_, T>,
    result: Arithmetic<Decimal>,
) -> Result<(Option<Handle>, i32, i32)> {
    match result {
        Ok((value, scale)) => Ok((Some(ExternRef::new(caller, value)?), scale, op::OK)),
        Err(status) => Ok((None, 0, status)),
    }
}
