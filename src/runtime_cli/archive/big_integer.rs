//! Signed Java BigInteger values backed by OpenSSL BIGNUMs.

mod prime;

use std::borrow::Cow;

use unjw::wasm::archive_runtime::{self as abi, Import, big_integer as op};
use openssl::bn::{BigNum, BigNumContext, BigNumRef};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

use super::http::{GuestArray, char_array, units};
use crate::runtime_cli::http_io::bytes_array;

use crate::runtime_cli::archive::Handle;

pub(super) fn value<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a BigNum> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid BigInteger reference")
}

pub(super) use unjw::java::numbers::{decimal,digit,parse_big_integer as parse};
pub(super) fn render(value: &BigNumRef, radix: i32) -> Option<String> {
    if radix == 10 || !(2..=36).contains(&radix) {
        return Some(value.to_dec_str().ok()?.to_string());
    }
    let mut remaining = value.to_owned().ok()?;
    remaining.set_negative(false);
    let mut digits = Vec::new();
    loop {
        let digit = remaining.div_word(radix as u32).ok()? as u32;
        digits.push(char::from_digit(digit, radix as u32)?);
        if remaining.num_bits() == 0 {
            break;
        }
    }
    if value.is_negative() {
        digits.push('-');
    }
    Some(digits.into_iter().rev().collect())
}

fn complement(bytes: &mut [u8]) {
    // Trailing zeroes stay zero. Only the first nonzero byte from the
    // right needs the carry; the more significant bytes simply invert.
    if let Some(index) = bytes.iter().rposition(|&byte| byte != 0) {
        bytes[index] = bytes[index].wrapping_neg();
        for byte in &mut bytes[..index] {
            *byte = !*byte;
        }
    }
}

fn from_bytes(mut bytes: Cow<'_, [u8]>, sign: i32) -> Option<BigNum> {
    let negative = match sign {
        op::TWOS_COMPLEMENT => {
            let negative = bytes.first()? & 0x80 != 0;
            if negative {
                complement(bytes.to_mut());
            }
            negative
        }
        -1 | 0 | 1 => {
            if sign == 0 && bytes.iter().any(|&byte| byte != 0) {
                return None;
            }
            sign < 0
        }
        _ => return None,
    };
    let mut value = if bytes.is_empty() {
        BigNum::new()
    } else {
        BigNum::from_slice(&bytes)
    }
    .ok()?;
    value.set_negative(negative);
    Some(value)
}

fn sign_byte(value: &BigNumRef) -> u8 {
    if value.is_negative() { 0xff } else { 0 }
}

fn to_bytes(value: &BigNumRef) -> Vec<u8> {
    let mut bytes = value.to_vec();
    let sign = sign_byte(value);
    if sign != 0 {
        complement(&mut bytes);
    }
    if bytes.first().is_none_or(|byte| (byte ^ sign) & 0x80 != 0) {
        bytes.insert(0, sign);
    }
    bytes
}

fn java_bits(value: &BigNumRef) -> Option<BigNum> {
    let mut magnitude = value.to_owned().ok()?;
    if magnitude.is_negative() {
        magnitude.set_negative(false);
        magnitude.sub_word(1).ok()?;
    }
    Some(magnitude)
}

fn java_hash(value: &BigNumRef) -> i32 {
    let mut hash = 0i32;
    for group in value.to_vec().rchunks(4).rev() {
        let word = group
            .iter()
            .fold(0i32, |value, &byte| (value << 8) | i32::from(byte));
        hash = hash.wrapping_mul(31).wrapping_add(word);
    }
    if value.is_negative() {
        hash.wrapping_neg()
    } else {
        hash
    }
}

pub(super) fn read(value: &BigNumRef, method: i32, arg: i32) -> Option<i64> {
    Some(match method {
        op::SIGN => {
            if value.is_negative() {
                -1
            } else {
                i64::from(value.num_bits() != 0)
            }
        }
        op::BIT_LENGTH => i64::from(java_bits(value)?.num_bits()),
        op::BIT_COUNT => java_bits(value)?
            .to_vec()
            .iter()
            .map(|byte| i64::from(byte.count_ones()))
            .sum(),
        op::LOWEST_BIT => {
            let magnitude = value.to_vec();
            match magnitude.iter().rev().position(|&byte| byte != 0) {
                Some(index) => {
                    (index * 8) as i64
                        + i64::from(magnitude[magnitude.len() - 1 - index].trailing_zeros())
                }
                None => -1,
            }
        }
        op::LONG => {
            let bits = value
                .to_vec()
                .iter()
                .fold(0i64, |value, &byte| (value << 8) | i64::from(byte));
            if value.is_negative() {
                bits.wrapping_neg()
            } else {
                bits
            }
        }
        op::FLOAT_BITS => i64::from(value.to_dec_str().ok()?.parse::<f32>().ok()?.to_bits()),
        op::DOUBLE_BITS => value.to_dec_str().ok()?.parse::<f64>().ok()?.to_bits() as i64,
        op::HASH => i64::from(java_hash(value)),
        op::TEST_BIT => i64::from(java_bits(value)?.is_bit_set(arg) ^ value.is_negative()),
        _ => return None,
    })
}

fn bit_binary(left: &BigNumRef, right: &BigNumRef, operation: i32) -> Option<BigNum> {
    let lhs = to_bytes(left);
    let rhs = to_bytes(right);
    let length = lhs.len().max(rhs.len());
    let a = lhs
        .iter()
        .copied()
        .rev()
        .chain(std::iter::repeat(sign_byte(left)));
    let b = rhs
        .iter()
        .copied()
        .rev()
        .chain(std::iter::repeat(sign_byte(right)));
    let mut bytes: Vec<_> = a
        .zip(b)
        .take(length)
        .map(|(a, b)| match operation {
            op::AND => a & b,
            op::OR => a | b,
            op::XOR => a ^ b,
            _ => a & !b,
        })
        .collect();
    bytes.reverse();
    from_bytes(Cow::Owned(bytes), op::TWOS_COMPLEMENT)
}

pub(super) fn binary(left: &BigNumRef, right: &BigNumRef, operation: i32) -> Option<BigNum> {
    let mut output = BigNum::new().ok()?;
    match operation {
        op::ADD => output.checked_add(left, right),
        op::SUBTRACT => output.checked_sub(left, right),
        op::MIN => return left.min(right).to_owned().ok(),
        op::MAX => return left.max(right).to_owned().ok(),
        op::AND | op::OR | op::XOR | op::AND_NOT => return bit_binary(left, right, operation),
        _ => {
            let mut ctx = BigNumContext::new().ok()?;
            match operation {
                op::MULTIPLY => output.checked_mul(left, right, &mut ctx),
                op::DIVIDE => output.checked_div(left, right, &mut ctx),
                op::REMAINDER => output.checked_rem(left, right, &mut ctx),
                op::MOD if !right.is_negative() => output.nnmod(left, right, &mut ctx),
                op::GCD => output.gcd(left, right, &mut ctx),
                op::MOD_INVERSE if !right.is_negative() && right.num_bits() == 1 => {
                    return Some(output);
                }
                op::MOD_INVERSE if !right.is_negative() => {
                    output.mod_inverse(left, right, &mut ctx)
                }
                _ => return None,
            }
        }
    }
    .ok()?;
    Some(output)
}

fn sqrt(input: &BigNumRef, context: &mut openssl::bn::BigNumContextRef) -> Option<BigNum> {
    if input.is_negative() {
        return None;
    }
    if input.num_bits() <= 1 {
        return input.to_owned().ok();
    }
    let mut estimate = BigNum::new().ok()?;
    let length = input.num_bits();
    estimate.set_bit(length / 2 + length % 2).ok()?;
    let mut quotient = BigNum::new().ok()?;
    let mut sum = BigNum::new().ok()?;
    let mut next = BigNum::new().ok()?;
    loop {
        quotient.checked_div(input, &estimate, context).ok()?;
        sum.checked_add(&estimate, &quotient).ok()?;
        next.rshift1(&sum).ok()?;
        if next >= estimate {
            return Some(estimate);
        }
        std::mem::swap(&mut next, &mut estimate);
    }
}

fn pair(left: &BigNumRef, right: Option<&BigNum>, operation: i32) -> Option<(BigNum, BigNum)> {
    let mut context = BigNumContext::new().ok()?;
    let mut remainder = BigNum::new().ok()?;
    if operation == op::DIVIDE {
        let mut quotient = BigNum::new().ok()?;
        quotient
            .div_rem(&mut remainder, left, right?, &mut context)
            .ok()?;
        Some((quotient, remainder))
    } else {
        let root = sqrt(left, &mut context)?;
        let mut square = BigNum::new().ok()?;
        square.checked_mul(&root, &root, &mut context).ok()?;
        remainder.checked_sub(left, &square).ok()?;
        Some((root, remainder))
    }
}

pub(super) fn unary(input: &BigNumRef, operation: i32, arg: i32) -> Option<BigNum> {
    match operation {
        op::NEGATE | op::ABS => {
            let mut output = input.to_owned().ok()?;
            output.set_negative(operation == op::NEGATE && !input.is_negative());
            Some(output)
        }
        op::POW => {
            let exponent = BigNum::from_u32(u32::try_from(arg).ok()?).ok()?;
            let mut output = BigNum::new().ok()?;
            let mut context = BigNumContext::new().ok()?;
            output.exp(input, &exponent, &mut context).ok()?;
            Some(output)
        }
        op::SQRT => {
            let mut context = BigNumContext::new().ok()?;
            sqrt(input, &mut context)
        }
        op::SHIFT_LEFT | op::SHIFT_RIGHT => {
            let shift = if operation == op::SHIFT_LEFT {
                i64::from(arg)
            } else {
                -i64::from(arg)
            };
            let mut output = BigNum::new().ok()?;
            if shift >= 0 {
                output.lshift(input, i32::try_from(shift).ok()?).ok()?;
            } else {
                let magnitude = java_bits(input)?;
                output
                    .rshift(&magnitude, (-shift).min(i64::from(i32::MAX)) as i32)
                    .ok()?;
                if input.is_negative() {
                    output.add_word(1).ok()?;
                    output.set_negative(true);
                }
            }
            Some(output)
        }
        op::NOT => {
            let bytes = to_bytes(input).into_iter().map(|byte| !byte).collect();
            from_bytes(Cow::Owned(bytes), op::TWOS_COMPLEMENT)
        }
        op::SET_BIT | op::CLEAR_BIT | op::FLIP_BIT => {
            let index = usize::try_from(arg).ok()?;
            let mut bytes = to_bytes(input);
            let needed = index / 8 + 2;
            if needed > bytes.len() {
                let original = bytes.len();
                bytes.try_reserve_exact(needed - original).ok()?;
                bytes.resize(needed, sign_byte(input));
                bytes.rotate_right(needed - original);
            }
            let byte = bytes.len() - 1 - index / 8;
            let bit = 1u8 << (index % 8);
            match operation {
                op::SET_BIT => bytes[byte] |= bit,
                op::CLEAR_BIT => bytes[byte] &= !bit,
                _ => bytes[byte] ^= bit,
            }
            from_bytes(Cow::Owned(bytes), op::TWOS_COMPLEMENT)
        }
        _ => None,
    }
}

fn mod_pow(base: &BigNumRef, exponent: &BigNumRef, modulus: &BigNumRef) -> Option<BigNum> {
    if modulus.is_negative() || modulus.num_bits() == 0 {
        return None;
    }
    let mut result = BigNum::new().ok()?;
    if modulus.num_bits() == 1 {
        return Some(result);
    }
    let mut context = BigNumContext::new().ok()?;
    if exponent.is_negative() {
        let mut magnitude = exponent.to_owned().ok()?;
        magnitude.set_negative(false);
        let mut positive = BigNum::new().ok()?;
        positive
            .mod_exp(base, &magnitude, modulus, &mut context)
            .ok()?;
        result.mod_inverse(&positive, modulus, &mut context).ok()?;
    } else {
        result.mod_exp(base, exponent, modulus, &mut context).ok()?;
    }
    Some(result)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    prime::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, radix: i32| {
            let value = parse(&units(&mut caller, &input)?, radix);
            value
                .map(|value| ExternRef::new(&mut caller, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerFromLong.name(),
        |mut caller: Caller<'_, T>, input: i64| {
            let mut value = BigNum::from_slice(&input.unsigned_abs().to_be_bytes())?;
            value.set_negative(input < 0);
            ExternRef::new(&mut caller, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerFromBytes.name(),
        |mut caller: Caller<'_, T>, sign: i32, array: GuestArray, start: i32, length: i32| {
            array
                .with_i8_range(
                    &mut caller,
                    u32::try_from(start)?,
                    usize::try_from(length)?,
                    |bytes| from_bytes(Cow::Borrowed(bytes), sign),
                )?
                .map(|value| ExternRef::new(&mut caller, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerRender.name(),
        |mut caller: Caller<'_, T>, handle: Handle, radix: i32, template: GuestArray| {
            let content =
                render(value(&caller, &handle)?, radix).context("formatting BigInteger")?;
            char_array(&mut caller, &template, content.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerToBytes.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let bytes = to_bytes(value(&caller, &handle)?);
            bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerRead.name(),
        |caller: Caller<'_, T>, handle: Handle, method: i32, arg: i32| {
            read(value(&caller, &handle)?, method, arg).context("reading BigInteger")
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerCompare.name(),
        |caller: Caller<'_, T>, left: Handle, right: Handle| {
            Ok(value(&caller, &left)?.cmp(value(&caller, &right)?) as i32)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerUnary.name(),
        |mut caller: Caller<'_, T>, input: Handle, operation: i32, arg: i32| {
            let output = unary(value(&caller, &input)?, operation, arg);
            output
                .map(|value| ExternRef::new(&mut caller, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerBinary.name(),
        |mut caller: Caller<'_, T>, left: Handle, right: Handle, operation: i32| {
            let output = binary(value(&caller, &left)?, value(&caller, &right)?, operation);
            output
                .map(|value| ExternRef::new(&mut caller, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerPair.name(),
        |mut caller: Caller<'_, T>, left: Handle, right: Option<Handle>, operation: i32| {
            let lhs = value(&caller, &left)?;
            let rhs = right
                .as_ref()
                .map(|right| value(&caller, right))
                .transpose()?;
            match pair(lhs, rhs, operation) {
                Some((first, remainder)) => Ok((
                    Some(ExternRef::new(&mut caller, first)?),
                    Some(ExternRef::new(&mut caller, remainder)?),
                )),
                None => Ok((None, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BigIntegerModPow.name(),
        |mut caller: Caller<'_, T>, base: Handle, exponent: Handle, modulus: Handle| {
            let output = mod_pow(
                value(&caller, &base)?,
                value(&caller, &exponent)?,
                value(&caller, &modulus)?,
            );
            output
                .map(|value| ExternRef::new(&mut caller, value))
                .transpose()
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_complement_keeps_negative_boundaries_and_positive_sign_bytes() {
        for (value, encoded) in [
            ("0", &[0][..]),
            ("127", &[127]),
            ("128", &[0, 128]),
            ("-128", &[128]),
            ("-129", &[255, 127]),
            ("-256", &[255, 0]),
        ] {
            let value = decimal(value).unwrap();
            assert_eq!(to_bytes(&value), encoded);
            assert_eq!(
                from_bytes(Cow::Borrowed(encoded), op::TWOS_COMPLEMENT).unwrap(),
                value
            );
        }
        let negative = decimal("-129").unwrap();
        assert_eq!(
            render(&unary(&negative, op::SHIFT_RIGHT, 7).unwrap(), 10).unwrap(),
            "-2"
        );
        assert!(read(&negative, op::TEST_BIT, 2048).unwrap() != 0);
    }

    #[test]
    fn byte_magnitudes_and_signed_inputs() {
        assert!(from_bytes(Cow::Borrowed(&[]), op::TWOS_COMPLEMENT).is_none());
        assert!(from_bytes(Cow::Borrowed(&[0, 1]), 0).is_none());
        for sign in -1..=1 {
            for bytes in [&[][..], &[0], &[0, 0]] {
                let value = from_bytes(Cow::Borrowed(bytes), sign).unwrap();
                assert_eq!(to_bytes(&value), [0]);
            }
        }
        let data = [0xff, 0x80, 0, 0];
        for (sign, expected) in [
            (1, "4286578688"),
            (-1, "-4286578688"),
            (op::TWOS_COMPLEMENT, "-8388608"),
        ] {
            let value = from_bytes(Cow::Borrowed(&data), sign).unwrap();
            assert_eq!(value, decimal(expected).unwrap());
        }
        for n in -1024_i32..=1024 {
            let mut bytes = n.to_be_bytes();
            complement(&mut bytes);
            assert_eq!(bytes, (-n).to_be_bytes());
        }
    }

    #[test]
    fn square_root_and_division_return_signed_remainders() {
        let input = decimal("123456789012345678901234567890").unwrap();
        let (root, remainder) = pair(&input, None, op::SQRT).unwrap();
        let square = binary(&root, &root, op::MULTIPLY).unwrap();
        assert_eq!(binary(&square, &remainder, op::ADD).unwrap(), input);
        assert!(remainder <= unary(&root, op::SHIFT_LEFT, 1).unwrap());

        let dividend = decimal("-17").unwrap();
        let divisor = decimal("5").unwrap();
        let (quotient, remainder) = pair(&dividend, Some(&divisor), op::DIVIDE).unwrap();
        assert_eq!(quotient, decimal("-3").unwrap());
        assert_eq!(remainder, decimal("-2").unwrap());
        assert_eq!(
            mod_pow(&dividend, &decimal("-3").unwrap(), &decimal("1").unwrap())
                .unwrap()
                .num_bits(),
            0
        );
    }
}
