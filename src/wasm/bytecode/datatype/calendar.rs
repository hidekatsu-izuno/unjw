use super::*;
use regex::Regex;
use std::sync::LazyLock;

// year, month, day, hour, minute, second, fractional second, timezone in minutes
type Date = [String; 8];
static ZONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(Z|([+-])([0-9]{2}):([0-9]{2}))$").unwrap());
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(-?[0-9]{4,})(?:-([0-9]{2})(?:-([0-9]{2}))?)?|--([0-9]{2})(?:-([0-9]{2}))?|---([0-9]{2}))$").unwrap()
});
static TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]{2}):([0-9]{2}):([0-9]{2})(\.[0-9]+)?$").unwrap());
fn parse(mut s: &str) -> Result<Date, i32> {
    let mut d = Date::default();
    if let Some(z) = ZONE.captures(s) {
        let minutes = if &z[1] == "Z" {
            0
        } else {
            let m: i32 = z[4].parse().unwrap();
            (z[3].parse::<i32>().unwrap() * 60 + m) * if &z[2] == "-" { -1 } else { 1 }
        };
        d[7] = minutes.to_string();
        s = &s[..z.get(0).unwrap().start()];
    }
    let (date, time) = if let Some(pair) = s.split_once('T') {
        if pair.0.is_empty() || pair.1.is_empty() {
            return Err(INVALID);
        }
        pair
    } else if s.contains(':') {
        ("", s)
    } else {
        (s, "")
    };
    if !date.is_empty() {
        let cap = DATE.captures(date).ok_or(INVALID)?;
        for (index, i) in [0, 1, 2, 1, 2, 2].into_iter().enumerate() {
            if let Some(x) = cap.get(index + 1) {
                d[i] = canonical(x.as_str())?
            }
        }
    }
    if !time.is_empty() {
        let cap = TIME.captures(time).ok_or(INVALID)?;
        for i in 0..3 {
            d[3 + i] = cap[i + 1].parse::<i32>().unwrap().to_string()
        }
        if let Some(part) = cap.get(4) {
            d[6] = format!("0{}", part.as_str())
        }
    }
    check(&mut d)?;
    Ok(d)
}

fn canonical(raw: &str) -> Result<String, i32> {
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(INVALID);
    }
    let digits = digits.trim_start_matches('0');
    Ok(if digits.is_empty() {
        "0".into()
    } else if raw.starts_with('-') {
        format!("-{digits}")
    } else {
        digits.to_owned()
    })
}

// XMLGregorianCalendar separates a signed remainder from a multiple of a billion.
fn low_year(year: &str) -> i32 {
    let digits = year.trim_start_matches('-');
    let value = digits
        .get(digits.len().saturating_sub(9)..)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    if year.starts_with('-') { -value } else { value }
}
fn component(d: &Date, i: usize) -> i32 {
    if d[i].is_empty() {
        UNDEF
    } else if i == 6 {
        (duration::nanos(&d[i]) / 1_000_000) as i32
    } else if i == 0 {
        low_year(&d[0])
    } else {
        get(d, i, 0) as i32
    }
}
fn get(d: &Date, i: usize, default: i64) -> i64 {
    d[i].parse::<i32>().map(i64::from).unwrap_or(default)
}
fn last(y: i64, m: i64) -> i64 {
    match m {
        2 => 28 + i64::from(y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn valid(d: &Date) -> bool {
    let y = i64::from(low_year(&d[0]));
    let m = get(d, 1, 1);
    d[0] != "0"
        && (1..=12).contains(&m)
        && (1..=last(y, m)).contains(&get(d, 2, 1))
        && (0..=24).contains(&get(d, 3, 0))
        && (0..60).contains(&get(d, 4, 0))
        && (0..=60).contains(&get(d, 5, 0))
        && (get(d, 3, 0) != 24 || (get(d, 4, 0) == 0 && get(d, 5, 0) == 0))
        && (-840..=840).contains(&get(d, 7, 0))
}
fn kind(d: &Date) -> Result<&'static str, i32> {
    let mask = d[..6]
        .iter()
        .fold(0, |m, x| m * 2 + i32::from(!x.is_empty()));
    match mask {
        63 => Ok("dateTime"),
        56 => Ok("date"),
        7 => Ok("time"),
        48 => Ok("gYearMonth"),
        24 => Ok("gMonthDay"),
        32 => Ok("gYear"),
        16 => Ok("gMonth"),
        8 => Ok("gDay"),
        _ => Err(STATE),
    }
}
fn check(d: &mut Date) -> Result<(), i32> {
    if !valid(d) {
        return Err(INVALID);
    }
    if get(d, 3, 0) == 24 {
        shift(d, 0, 0)?;
    }
    Ok(())
}
fn format_date(d: &Date) -> Result<String, i32> {
    let ty = kind(d)?;
    let mut s = String::new();
    if !d[0].is_empty() {
        let y = d[0].trim_start_matches('-');
        if d[0].starts_with('-') {
            s.push('-')
        }
        s.push_str(&format!("{y:0>4}"))
    }
    if !d[1].is_empty() {
        s.push_str(if d[0].is_empty() { "--" } else { "-" });
        s.push_str(&format!("{:02}", get(d, 1, 0)))
    }
    if !d[2].is_empty() {
        s.push_str(if d[1].is_empty() { "---" } else { "-" });
        s.push_str(&format!("{:02}", get(d, 2, 0)))
    }
    if ty == "dateTime" {
        s.push('T')
    }
    if !d[3].is_empty() {
        s.push_str(&format!(
            "{:02}:{:02}:{:02}",
            get(d, 3, 0),
            get(d, 4, 0),
            get(d, 5, 0)
        ));
        if let Some(frac) = d[6].strip_prefix('0') {
            s.push_str(frac)
        }
    }
    if !d[7].is_empty() {
        let z = get(d, 7, 0);
        if z == 0 {
            s.push('Z')
        } else {
            s.push_str(&format!(
                "{}{:02}:{:02}",
                if z < 0 { '-' } else { '+' },
                z.unsigned_abs() / 60,
                z.unsigned_abs() % 60
            ))
        }
    }
    Ok(s)
}

// Day number relative to 1970-01-01, using March-based Gregorian years.
pub(super) fn days(year: i64, m: i64, day: i64) -> i64 {
    let y = year - i64::from(m < 3);
    365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        + (153 * ((m + 9) % 12) + 2) / 5
        + day
        - 719469
}
pub(super) fn date(n: i64) -> (i64, i64, i64) {
    let n = n + 719468;
    let era = n.div_euclid(146097);
    let rem = n.rem_euclid(146097);
    let yr = (rem - rem / 1460 + rem / 36524 - rem / 146096) / 365;
    let day = rem - (365 * yr + yr / 4 - yr / 100);
    let mp = (5 * day + 2) / 153;
    let m = (mp + 2) % 12 + 1;
    (
        era * 400 + yr + i64::from(m < 3),
        m,
        day - (153 * mp + 2) / 5 + 1,
    )
}
fn shift(d: &mut Date, months: i64, seconds: i64) -> Result<(), i32> {
    let y = if d[0].is_empty() {
        2000
    } else {
        d[0].parse::<i64>().map_err(|_| UNSUPPORTED)?
    };
    if y.unsigned_abs() > 10_000_000_000_000 || months.unsigned_abs() > 10_000_000_000_000 {
        return Err(UNSUPPORTED);
    }
    let month = get(d, 1, 1) - 1 + months;
    let y = y + month.div_euclid(12);
    let m = month.rem_euclid(12) + 1;
    let n = days(y, m, get(d, 2, 1).min(last(y, m)));
    let secs = seconds
        .checked_add(get(d, 3, 0) * 3600 + get(d, 4, 0) * 60 + get(d, 5, 0))
        .ok_or(UNSUPPORTED)?;
    let (y, m, day) = date(n + secs.div_euclid(86400));
    let t = secs.rem_euclid(86400);
    for (i, v) in [y, m, day, t / 3600, t / 60 % 60, t % 60]
        .into_iter()
        .enumerate()
    {
        if !d[i].is_empty() {
            d[i] = v.to_string()
        }
    }
    Ok(())
}
fn normalize(d: &mut Date) -> Result<(), i32> {
    if !d[7].is_empty() && d[7] != "0" {
        shift(d, 0, -get(d, 7, 0) * 60)?;
        d[7] = "0".into()
    }
    Ok(())
}
fn compare(a: &Date, b: &Date) -> i32 {
    for i in 0..7 {
        if i != 6 && a[i].is_empty() != b[i].is_empty() {
            return 2;
        }
        let ord = if i == 6 {
            let frac = |s: &str| {
                s.split_once('.')
                    .map_or(String::new(), |(_, v)| v.trim_end_matches('0').to_owned())
            };
            frac(&a[i]).cmp(&frac(&b[i]))
        } else if i == 0 {
            match (a[0].starts_with('-'), b[0].starts_with('-')) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                (negative, _) => {
                    let ord = a[0].len().cmp(&b[0].len()).then(a[0].cmp(&b[0]));
                    if negative { ord.reverse() } else { ord }
                }
            }
        } else {
            get(a, i, 0).cmp(&get(b, i, 0))
        };
        if !ord.is_eq() {
            return ord as i32;
        }
    }
    0
}
pub(super) fn apply(op: i32, a: &str, b: &str, arg: i64) -> Output {
    if op == CAL_PARSE {
        let d = parse(a)?;
        kind(&d).map_err(|_| INVALID)?;
        return text(d.join("|"));
    }
    let mut d: Date = std::array::from_fn(|_| String::new());
    for (x, y) in d.iter_mut().zip(a.split('|')) {
        *x = y.to_owned()
    }
    match op {
        CAL_ZONE => {
            let z = get(&d, 7, arg);
            return if z == UNDEF as i64 {
                number(1)
            } else {
                text(format!(
                    "GMT{}{:02}:{:02}",
                    if z < 0 { '-' } else { '+' },
                    z.unsigned_abs() / 60,
                    z.unsigned_abs() % 60
                ))
            };
        }
        CAL_CHECK => check(&mut d)?,
        CAL_FORMAT => return text(format_date(&d)?),
        CAL_TYPE => return text(kind(&d)?.into()),
        CAL_VALID => return number(valid(&d) as i32),
        CAL_NORMAL => normalize(&mut d)?,
        CAL_COMPARE => {
            let mut rhs: Date = std::array::from_fn(|_| String::new());
            for (x, y) in rhs.iter_mut().zip(b.split('|')) {
                *x = y.to_owned()
            }
            if d[7] != rhs[7] {
                if d[7].is_empty() || rhs[7].is_empty() {
                    let swap = d[7].is_empty();
                    if swap {
                        std::mem::swap(&mut d, &mut rhs)
                    }
                    normalize(&mut d)?;
                    let mut low = rhs.clone();
                    shift(&mut low, 0, -50400)?;
                    shift(&mut rhs, 0, 50400)?;
                    let r = if compare(&d, &low) == -1 {
                        -1
                    } else if compare(&d, &rhs) == 1 {
                        1
                    } else {
                        2
                    };
                    return number(if swap && r != 2 { -r } else { r });
                }
                normalize(&mut d)?;
                normalize(&mut rhs)?;
            }
            return number(compare(&d, &rhs));
        }
        CAL_ADD => {
            let (m, s) = duration::parts(b)?;
            let (carry, fraction) = duration::add_fraction(&d[6], b)?;
            shift(&mut d, m, s.checked_add(carry).ok_or(UNSUPPORTED)?)?;
            if !d[5].is_empty() {
                d[6] = fraction
            }
        }
        CAL_HASH => {
            normalize(&mut d)?;
            let mut h = 1i32;
            for i in 0..6 {
                h = h.wrapping_mul(31).wrapping_add(component(&d, i))
            }
            // compare treats an absent fractional second as zero. Keep
            // getMillisecond()'s undefined sentinel out of the hash.
            let millis = if d[6].is_empty() { 0 } else { component(&d, 6) };
            return number(h.wrapping_mul(31).wrapping_add(millis));
        }
        10..=17 => {
            let i = (op - CAL_GET) as usize;
            return number(component(&d, i));
        }
        20..=27 => {
            let i = (op - CAL_SET) as usize;
            d[i] = if arg == UNDEF as i64 {
                String::new()
            } else {
                if ![
                    i32::MIN as i64..=i32::MAX as i64,
                    1..=12,
                    1..=31,
                    0..=24,
                    0..=59,
                    0..=60,
                    0..=999,
                    -840..=840,
                ][i]
                    .contains(&arg)
                {
                    return Err(INVALID);
                }
                if i == 6 {
                    format!("0.{arg:03}")
                } else {
                    arg.to_string()
                }
            };
        }
        30 | 36 => {
            let i = (op - CAL_BIG) as usize;
            if b.is_empty() {
                d[i].clear()
            } else if i == 0 {
                d[0] = canonical(b)?
            } else {
                if !(0.0..=1.0).contains(&b.parse::<f64>().map_err(|_| INVALID)?) {
                    return Err(INVALID);
                }
                d[6] = b.into()
            }
        }
        40 | 41 | 46 => {
            let i = if op == 46 { 6 } else { 0 };
            if d[i].is_empty() {
                return missing();
            }
            if op == 41 {
                if d[0].trim_start_matches('-').len() <= 9 {
                    return missing();
                }
                let high = d[0].get(..d[0].len() - 9).ok_or(INVALID)?;
                return text(format!("{high}000000000"));
            }
            return text(d[i].clone());
        }
        _ => return Err(INVALID),
    }
    text(d.join("|"))
}
