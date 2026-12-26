mod arithmetic;
use super::*;
use regex::Regex;
use std::sync::LazyLock;

// Magnitudes in field ID order, followed by the sign.
type Fields = [String; 7];
static LEXICAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(-?)P(?:([0-9]+)Y)?(?:([0-9]+)M)?(?:([0-9]+)D)?(?:T(?:([0-9]+)H)?(?:([0-9]+)M)?(?:([0-9]+(?:\.[0-9]*)?|\.[0-9]+)S)?)?$").unwrap()
});
pub(super) fn nanos(x: &str) -> i64 {
    let Some((_, frac)) = x.split_once('.') else {
        return 0;
    };
    frac.bytes()
        .take(9)
        .chain(std::iter::repeat(b'0'))
        .take(9)
        .fold(0, |n, c| n * 10 + (c.saturating_sub(b'0')) as i64)
}

// Calendar.add preserves the greater of the two decimal scales, including
// trailing zeros, and borrows a second for a negative fractional difference.
pub(super) fn add_fraction(current: &str, duration: &str) -> Result<(i64, String), i32> {
    fn digits(s: &str) -> &[u8] {
        s.split_once('.').map_or(&[], |(_, frac)| frac.as_bytes())
    }
    let f = read(duration);
    let sign = sign(&f);
    let a = digits(current);
    let b = digits(&f[5]);
    let mut carry = 0i64;
    let mut out = vec![b'0'; a.len().max(b.len())];
    for (i, byte) in out.iter_mut().enumerate().rev() {
        let digit = |v: &[u8]| match v.get(i) {
            Some(d) if d.is_ascii_digit() => Ok((d - b'0') as i64),
            None => Ok(0),
            _ => Err(INVALID),
        };
        let sum = digit(a)? + sign * digit(b)? + carry;
        carry = sum.div_euclid(10);
        *byte += sum.rem_euclid(10) as u8;
    }
    Ok((
        carry,
        if out.is_empty() {
            "0".into()
        } else {
            format!("0.{}", String::from_utf8(out).map_err(|_| INVALID)?)
        },
    ))
}
fn integer(s: &str) -> Result<i64, i32> {
    if s.is_empty() {
        return Ok(0);
    }
    s.split('.')
        .next()
        .unwrap_or_default()
        .parse::<u64>()
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or(UNSUPPORTED)
}
// java.math.BigInteger.intValue returns the low 32 bits even for large fields.
fn int_value(s: &str) -> i32 {
    s.bytes().take_while(u8::is_ascii_digit).fold(0i32, |v, b| {
        v.wrapping_mul(10).wrapping_add((b - b'0') as i32)
    })
}
fn read(s: &str) -> Fields {
    let mut f = Fields::default();
    for (x, y) in f.iter_mut().zip(s.split('|')) {
        *x = y.to_owned()
    }
    f
}
fn sign(f: &Fields) -> i64 {
    if f[..6]
        .iter()
        .all(|x| x.bytes().all(|b| b == b'0' || b == b'.'))
    {
        0
    } else if f[6] == "-1" {
        -1
    } else {
        1
    }
}
pub(super) fn parts(s: &str) -> Result<(i64, i64), i32> {
    let f = read(s);
    let k = sign(&f);
    let mut v = [0; 6];
    for (n, field) in v.iter_mut().zip(&f) {
        *n = integer(field)?;
    }
    let months = (v[0] as i128 * 12 + v[1] as i128) * k as i128;
    let seconds =
        (v[2] as i128 * 86400 + v[3] as i128 * 3600 + v[4] as i128 * 60 + v[5] as i128) * k as i128;
    Ok((
        months.try_into().map_err(|_| UNSUPPORTED)?,
        seconds.try_into().map_err(|_| UNSUPPORTED)?,
    ))
}
fn mask(f: &Fields) -> [bool; 6] {
    std::array::from_fn(|i| !f[i].is_empty())
}
fn scale(s: &str) -> usize {
    s.split_once('.').map_or(0, |(_, x)| x.len())
}
// The specialized factory variants carry excess units without inventing
// zero fields absent from the original duration.
fn normalize(f: &mut Fields) -> Result<(), i32> {
    for (i, radix) in [(5, 60), (4, 60), (3, 24), (1, 12)] {
        let value = integer(&f[i])?;
        if value < radix {
            continue;
        }
        let carry = integer(&f[i - 1])?
            .checked_add(value / radix)
            .ok_or(UNSUPPORTED)?;
        f[i - 1] = carry.to_string();
        let suffix = f[i].find('.').map_or("", |p| &f[i][p..]);
        f[i] = format!("{}{suffix}", value % radix);
    }
    Ok(())
}
fn from_millis(kind: i32, arg: i64) -> Output {
    let ms = arg.unsigned_abs();
    let days = ms / 86400000;
    let (y, m, d) = calendar::date(days as i64);
    let mut f = Fields::default();
    if kind != 1 {
        f[0] = (y - 1970).to_string();
        f[1] = (m - 1).to_string()
    }
    if kind != 2 {
        f[2] = if kind == 1 {
            days.to_string()
        } else {
            (d - 1).to_string()
        };
        let rem = ms % 86400000;
        f[3] = (rem / 3600000).to_string();
        f[4] = (rem / 60000 % 60).to_string();
        f[5] = format!("{}.{:03}", rem / 1000 % 60, rem % 1000)
    }
    f[6] = arg.signum().to_string();
    text(f.join("|"))
}
fn at(s: &str, y: i64, m: i64) -> Result<(i128, String), i32> {
    let (months, sec) = parts(s)?;
    let (carry, fraction) = add_fraction("", s)?;
    let month = months.checked_add(m - 1).ok_or(UNSUPPORTED)?;
    if months.unsigned_abs() > 1_000_000_000_000 {
        return Err(UNSUPPORTED);
    }
    let days = calendar::days(y + month.div_euclid(12), month.rem_euclid(12) + 1, 1);
    Ok((
        days as i128 * 86400 + sec as i128 + carry as i128,
        if fraction == "0" {
            fraction
        } else {
            fraction
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        },
    ))
}
pub(super) fn apply(op: i32, a: &str, b: &str, arg: i64) -> Output {
    let mut f = read(a);
    match op {
        50..=52 | 56..=58 => {
            let k = if op < 53 {
                let cap = LEXICAL.captures(a).ok_or(INVALID)?;
                if a.ends_with('T') {
                    return Err(INVALID);
                }
                for i in 0..6 {
                    f[i] = cap.get(i + 2).map_or_else(String::new, |x| {
                        let value = x.as_str().trim_end_matches('.').trim_start_matches('0');
                        if value.is_empty() || value.starts_with('.') {
                            format!("0{value}")
                        } else {
                            value.to_owned()
                        }
                    });
                }
                f[6] = if &cap[1] == "-" { "-1" } else { "1" }.into();
                op - DUR_PARSE
            } else {
                op - DUR_CHECK
            };
            let m = mask(&f);
            if !m.iter().any(|&x| x) || k == 1 && (m[0] || m[1]) || k == 2 && m[2..].contains(&true)
            {
                return Err(INVALID);
            }
            if k != 0 {
                normalize(&mut f)?;
                // Preserve the factory subtype without setting omitted fields
                // to zero, which would change isSet() and the lexical form.
                let subtype = if k == 1 {
                    "dayTimeDuration"
                } else {
                    "yearMonthDuration"
                };
                return text(format!("{}|{subtype}", f.join("|")));
            }
        }
        53..=55 => return from_millis(op - DUR_MILLIS, arg),
        60..=66 | 70..=75 => {
            let i = (op % 10) as usize;
            f[i] = if i == 6 {
                if arg == 0 { "-1".into() } else { "1".into() }
            } else if op >= 70 {
                if b.starts_with('-') {
                    return Err(INVALID);
                }
                b.into()
            } else if arg == UNDEF as i64 {
                String::new()
            } else if arg < 0 {
                return Err(INVALID);
            } else {
                arg.to_string()
            };
        }
        80..=85 => return number(int_value(&f[(op - DUR_GET) as usize])),
        86 => return number(sign(&f) as i32),
        DUR_FRACTION => return number((nanos(&f[5]) / 1_000_000 * sign(&f)) as i32),
        DUR_NORMAL => {
            f[0].clear();
            f[1].clear();
            f[2] = arg.unsigned_abs().to_string();
            f[6] = arg.signum().to_string();
        }
        DUR_FIELD | DUR_ISSET => {
            let value = f.get(arg as usize).ok_or(INVALID)?;
            return if op == DUR_ISSET {
                number(!value.is_empty() as i32)
            } else if value.is_empty() {
                missing()
            } else {
                Ok((value.clone(), (arg == 5) as i32))
            };
        }
        DUR_FORMAT => {
            let mut s = if sign(&f) < 0 { "-P" } else { "P" }.to_string();
            for (i, letter) in "YMDHMS".chars().enumerate() {
                if i == 3 && mask(&f)[3..].contains(&true) {
                    s.push('T')
                }
                if !f[i].is_empty() {
                    s.push_str(&f[i]);
                    s.push(letter)
                }
            }
            return text(s);
        }
        DUR_TYPE => {
            if let Some(subtype) = a.split('|').nth(7) {
                return text(subtype.to_owned());
            }
            return text(
                match mask(&f) {
                    [true, true, true, true, true, true] => "duration",
                    [true, true, false, false, false, false] => "yearMonthDuration",
                    [false, false, true, true, true, true] => "dayTimeDuration",
                    _ => return Err(STATE),
                }
                .into(),
            );
        }
        DUR_COMPARE => {
            let mut result = None;
            for (y, m) in [(1696, 9), (1697, 2), (1903, 3), (1903, 7)] {
                let r = at(a, y, m)?.cmp(&at(b, y, m)?) as i32;
                if result.is_some_and(|x| x != r) {
                    return number(2);
                }
                result = Some(r)
            }
            return number(result.unwrap());
        }
        DUR_HASH => {
            let (s, n) = at(a, 1696, 9)?;
            return number((s * 1000 + nanos(&n) as i128 / 1_000_000) as i32);
        }
        DUR_NEG => f[6] = (-sign(&f)).to_string(),
        DUR_ADD | DUR_SUB => return arithmetic::add(&f, &read(b), op == DUR_SUB),
        DUR_MUL => {
            return if b.is_empty() {
                arithmetic::multiply(&f, &arg.to_string())
            } else {
                arithmetic::multiply(&f, b)
            };
        }
        _ => return Err(INVALID),
    }
    text(f.join("|"))
}
