//! Signed Java BigInteger values shared with BigDecimal coefficients.

mod prime;

use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use unjw::wasm::archive_runtime::{self as abi, Import, big_integer as op};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

use super::http::{GuestArray, char_array, units};
use crate::runtime_cli::http_io::bytes_array;

use crate::runtime_cli::archive::Handle;

pub(super) fn value<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a BigInt> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid BigInteger reference")
}

pub(super) use unjw::java::numbers::{decimal, digit, parse_big_integer as parse};
pub(super) fn render(value: &BigInt, radix: i32) -> Option<String> {
    let radix = if (2..=36).contains(&radix) {
        radix as u32
    } else {
        10
    };
    Some(value.to_str_radix(radix))
}

fn from_bytes(bytes: &[u8], sign: i32) -> Option<BigInt> {
    let sign = match sign {
        op::TWOS_COMPLEMENT => {
            return (!bytes.is_empty()).then(|| BigInt::from_signed_bytes_be(bytes));
        }
        -1 => Sign::Minus,
        0 if bytes.iter().all(|&b| b == 0) => Sign::NoSign,
        1 => Sign::Plus,
        _ => return None,
    };
    Some(BigInt::from_bytes_be(sign, bytes))
}

fn to_bytes(value: &BigInt) -> Vec<u8> {
    value.to_signed_bytes_be()
}

fn java_hash(value: &BigInt) -> i32 {
    let hash = value
        .iter_u32_digits()
        .rev()
        .fold(0i32, |h, word| h.wrapping_mul(31).wrapping_add(word as i32));
    if value.is_negative() {
        hash.wrapping_neg()
    } else {
        hash
    }
}

pub(super) fn read(value: &BigInt, method: i32, arg: i32) -> Option<i64> {
    Some(match method {
        op::SIGN => match value.sign() {
            Sign::Minus => -1,
            Sign::NoSign => 0,
            Sign::Plus => 1,
        },
        // Negative values have the same differing bits as their complement.
        op::BIT_LENGTH => {
            value.bits() as i64
                - i64::from(value.is_negative() && value.trailing_zeros() == Some(value.bits() - 1))
        }
        op::BIT_COUNT => {
            let count: i64 = value
                .iter_u64_digits()
                .map(|d| i64::from(d.count_ones()))
                .sum();
            if value.is_negative() {
                count - 1 + value.trailing_zeros()? as i64
            } else {
                count
            }
        }
        op::LOWEST_BIT => value.trailing_zeros().map_or(-1, |n| n as i64),
        op::LONG => {
            let bits = value.iter_u64_digits().next().unwrap_or(0) as i64;
            if value.is_negative() {
                bits.wrapping_neg()
            } else {
                bits
            }
        }
        op::FLOAT_BITS => i64::from(value.to_f32()?.to_bits()),
        op::DOUBLE_BITS => value.to_f64()?.to_bits() as i64,
        op::HASH => i64::from(java_hash(value)),
        op::TEST_BIT => i64::from(value.bit(u64::try_from(arg).ok()?)),
        _ => return None,
    })
}

pub(super) fn binary(left: &BigInt, right: &BigInt, operation: i32) -> Option<BigInt> {
    Some(match operation {
        op::ADD => left + right,
        op::SUBTRACT => left - right,
        op::MIN => left.min(right).clone(),
        op::MAX => left.max(right).clone(),
        op::AND => left & right,
        op::OR => left | right,
        op::XOR => left ^ right,
        op::AND_NOT => left & !right,
        op::MULTIPLY => left * right,
        op::DIVIDE if !right.is_zero() => left / right,
        op::REMAINDER if !right.is_zero() => left % right,
        op::MOD if right.is_positive() => left.mod_floor(right),
        op::GCD => left.gcd(right),
        op::MOD_INVERSE if right.is_one() => BigInt::ZERO,
        op::MOD_INVERSE if right.is_positive() => left.modinv(right)?,
        _ => return None,
    })
}

fn pair(left: &BigInt, right: Option<&BigInt>, operation: i32) -> Option<(BigInt, BigInt)> {
    if operation == op::DIVIDE {
        let divisor = right.filter(|n| !n.is_zero())?;
        Some(left.div_rem(divisor))
    } else {
        let root = unary(left, op::SQRT, 0)?;
        let remainder = left - &root * &root;
        Some((root, remainder))
    }
}

pub(super) fn unary(input: &BigInt, operation: i32, arg: i32) -> Option<BigInt> {
    Some(match operation {
        op::NEGATE => -input,
        op::ABS => input.abs(),
        op::POW => {
            let exp = u32::try_from(arg).ok()?;
            if input
                .bits()
                .saturating_sub(1)
                .saturating_mul(u64::from(exp))
                >= i32::MAX as u64
            {
                return None;
            }
            input.pow(exp)
        }
        op::SQRT if !input.is_negative() => input.sqrt(),
        op::SHIFT_LEFT | op::SHIFT_RIGHT => {
            let shift = if operation == op::SHIFT_LEFT {
                i64::from(arg)
            } else {
                -i64::from(arg)
            };
            if shift < 0 {
                input >> (-shift as u32)
            } else if !input.is_zero() && input.bits() + shift as u64 > i32::MAX as u64 {
                return None;
            } else {
                input << shift as u32
            }
        }
        op::NOT => !input,
        op::SET_BIT | op::CLEAR_BIT | op::FLIP_BIT => {
            let bit = u64::try_from(arg).ok()?;
            let mut result = input.clone();
            let set = operation == op::SET_BIT || (operation == op::FLIP_BIT && !input.bit(bit));
            if input.bit(bit) != set {
                if bit >= i32::MAX as u64 {
                    return None;
                }
                result.set_bit(bit, set);
            }
            result
        }
        _ => return None,
    })
}

fn mod_pow(base: &BigInt, exponent: &BigInt, modulus: &BigInt) -> Option<BigInt> {
    if !modulus.is_positive() {
        return None;
    }
    if modulus.is_one() {
        return Some(BigInt::ZERO);
    }
    if exponent.is_negative() {
        base.modinv(modulus)
            .map(|inverse| inverse.modpow(&-exponent, modulus))
    } else {
        Some(base.modpow(exponent, modulus))
    }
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
            let value = BigInt::from(input);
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
                    |bytes| from_bytes(bytes, sign),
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
            assert_eq!(from_bytes(encoded, op::TWOS_COMPLEMENT).unwrap(), value);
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
        assert!(from_bytes(&[], op::TWOS_COMPLEMENT).is_none());
        assert!(from_bytes(&[0, 1], 0).is_none());
        for sign in -1..=1 {
            for bytes in [&[][..], &[0], &[0, 0]] {
                let value = from_bytes(bytes, sign).unwrap();
                assert_eq!(to_bytes(&value), [0]);
            }
        }
        let data = [0xff, 0x80, 0, 0];
        for (sign, expected) in [
            (1, "4286578688"),
            (-1, "-4286578688"),
            (op::TWOS_COMPLEMENT, "-8388608"),
        ] {
            let value = from_bytes(&data, sign).unwrap();
            assert_eq!(value, decimal(expected).unwrap());
        }
        for n in -1024_i32..=1024 {
            let value = BigInt::from(n);
            assert_eq!(
                from_bytes(&to_bytes(&value), op::TWOS_COMPLEMENT),
                Some(value)
            );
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
                .bits(),
            0
        );
    }
}
