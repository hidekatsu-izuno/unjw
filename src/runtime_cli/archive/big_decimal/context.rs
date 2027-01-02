//! Significant-digit operations on decimal coefficients.
use super::*;

pub(super) fn calculate(
    left: &BigInt,
    ls: i32,
    right: &BigInt,
    rs: i32,
    operation: i32,
    precision: i32,
    rounding: i32,
) -> Arithmetic<Decimal> {
    let mode = *op::Rounding::VALUES
        .get(rounding as usize)
        .ok_or(op::RANGE)?;
    if operation == op::SQRT {
        return sqrt(left, ls, precision, mode);
    }
    if operation == op::POWER {
        return power(left, ls, rs, precision, mode);
    }
    if precision == 0 {
        return binary(left, ls, right, rs, operation);
    }
    if operation == op::DIVIDE_EXACT {
        return quotient(left, ls, right, rs, precision, mode);
    }
    if operation == op::DIVIDE_INTEGRAL {
        let (value, scale) = divide_integral(left, ls, right, rs)?;
        return round_context(&value, scale, precision, op::Rounding::Unnecessary).map_err(|err| {
            if err == op::ROUNDING {
                op::DIVISION_IMPOSSIBLE
            } else {
                err
            }
        });
    }
    if matches!(operation, op::ADD | op::SUBTRACT) && ls != rs {
        // Preserve a distant operand's sign and sticky bit without creating
        // a coefficient proportional to a potentially billion-place gap.
        let (large, low, small, high) = if ls < rs {
            (left, ls, right, rs)
        } else {
            (right, rs, left, ls)
        };
        if !zero(large) {
            let cutoff = i64::from(low) + i64::from(precision) + 2;
            if i64::from(high) - digits(small)?.len() as i64 > cutoff {
                let sticky = small.signum();
                let (value, scale) = if ls < rs {
                    binary(left, ls, &sticky, cutoff as i32, operation)?
                } else {
                    binary(&sticky, cutoff as i32, right, rs, operation)?
                };
                return round_context(&value, scale, precision, mode);
            }
        }
    }
    let (value, scale) = binary(left, ls, right, rs, operation)?;
    round_context(&value, scale, precision, mode)
}

fn quotient(
    left: &BigInt,
    ls: i32,
    right: &BigInt,
    rs: i32,
    p: i32,
    mode: op::Rounding,
) -> Arithmetic<Decimal> {
    match divide_exact(left, ls, right, rs) {
        Ok((value, scale)) => return round_context(&value, scale, p, mode),
        Err(op::NON_TERMINATING_DIVISION) => {}
        Err(error) => return Err(error),
    }
    let (x, y, adjust) = normalized_precisions(left, right)?;
    let scale = check_scale(
        i64::from(ls) - i64::from(rs) + i64::from(p) + y - x - adjust,
        left,
    )?;
    let (value, scale) = divide(left, ls, right, rs, scale, mode as i32)?;
    round_context(&value, scale, p, mode)
}

fn power(base: &BigInt, scale: i32, n: i32, p: i32, mode: op::Rounding) -> Arithmetic<Decimal> {
    if p == 0 || n == 0 {
        return unary(base, scale, op::POW, n);
    }
    let exponent = n.unsigned_abs();
    let length = exponent.ilog10() as i32 + 1;
    if exponent > 999_999_999 || length > p {
        return Err(op::INVALID_OPERATION);
    }
    // ANSI X3.274 uses the destination precision plus guard digits at
    // each multiplication and takes the reciprocal only at the end.
    let working = p.checked_add(length + 1).ok_or(op::INVALID_OPERATION)?;
    let one = BigInt::from(1);
    let mut acc = (one.clone(), 0);
    for bit in (0..32 - exponent.leading_zeros()).rev() {
        if exponent & (1 << bit) != 0 {
            acc = calculate(
                &acc.0,
                acc.1,
                base,
                scale,
                op::MULTIPLY,
                working,
                mode as i32,
            )?;
        }
        if bit != 0 {
            acc = calculate(
                &acc.0,
                acc.1,
                &acc.0,
                acc.1,
                op::MULTIPLY,
                working,
                mode as i32,
            )?;
        }
    }
    if n < 0 {
        acc = quotient(&one, 0, &acc.0, acc.1, working, mode)?;
    }
    round_context(&acc.0, acc.1, p, mode)
}

fn sqrt(value: &BigInt, scale: i32, p: i32, mode: op::Rounding) -> Arithmetic<Decimal> {
    if value.is_negative() {
        return Err(op::NEGATIVE_SQRT);
    }
    let preferred = scale / 2;
    if zero(value) {
        return Ok((BigInt::ZERO, preferred));
    }
    // Make the exponent even, then use an integer square root. An exact
    // root can be rounded directly, without adding artificial trailing zeros.
    let input = scale_up(value, i64::from(scale & 1))?;
    let root_scale = (scale >> 1) + (scale & 1);
    let root = integer::unary(&input, int::SQRT, 0).ok_or(op::RANGE)?;
    let square = integer::binary(&root, &root, int::MULTIPLY).ok_or(op::RANGE)?;
    if square == input {
        let (root, scale) = if root_scale > preferred {
            (rescale(&root, root_scale, preferred, true)?, preferred)
        } else {
            (root, root_scale)
        };
        return round_context(&root, scale, p, mode).map_err(|err| {
            if err == op::ROUNDING {
                op::INEXACT_SQRT
            } else {
                err
            }
        });
    }
    if p == 0 || matches!(mode, op::Rounding::Unnecessary) {
        return Err(op::INEXACT_SQRT);
    }
    // Keep a guard digit and a nonzero sticky digit for the irrational tail.
    let extra = (i64::from(p) + 1 - digits(&root)?.len() as i64).max(0);
    let mut extended = if extra == 0 {
        root
    } else {
        let scaled = scale_up(&input, 2 * extra)?;
        integer::unary(&scaled, int::SQRT, 0).ok_or(op::RANGE)?
    };
    extended *= 10;
    extended += 1;
    let result_scale = check_scale(i64::from(root_scale) + extra + 1, value)?;
    let (rounded, scale) = round_context(&extended, result_scale, p, mode)?;
    // A rounded zero in the last place need not be retained beyond
    // the preferred scale, even when the root itself is irrational.
    if scale > preferred {
        let (stripped, reduced) = unary(&rounded, scale, op::STRIP_ZEROES, 0)?;
        if reduced < preferred {
            return Ok((rescale(&stripped, reduced, preferred, true)?, preferred));
        }
        return Ok((stripped, reduced));
    }
    Ok((rounded, scale))
}
