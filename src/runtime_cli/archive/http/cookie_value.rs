//! Parsing and value semantics of java.net.HttpCookie.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::time::{SystemTime, UNIX_EPOCH};

use unjw::wasm::archive_runtime::{self as abi, Import, cookie::*};
use wasmtime::{Caller, Linker, Result, Val, error::Context};

use super::{GuestArray, array, array_field, string_storage, string, struct_like, structure};
use crate::runtime_cli::archive::{
    Runtime,
    big_integer::digit,
    calendar::civil::{CUTOVER, MILLIS_PER_DAY, civil, month_length, on_calendar, weekday},
    date_format, legacy_time_zone,
    object::Payload as _,
};

pub(super) use crate::runtime_cli::archive::Object;
type Outcome = (i32, Option<GuestArray>, Option<Object>);

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::HttpCookieOperation.name(),
        move |caller: Caller<'_, T>, op, first, second, template| {
            operate(caller, runtime, op, first, second, template)
        },
    )?;
    Ok(())
}

fn operate<T>(
    mut caller: Caller<'_, T>,
    runtime: fn(&mut T) -> &mut Runtime,
    op: i32,
    first: Option<Object>,
    second: Option<Object>,
    template: Option<GuestArray>,
) -> Result<Outcome> {
    let mut result = (0, None, None);
    match op {
        NAME_CHECK | LOWER_CASE => {
            if let Some(text) = first {
                let chars = array_field(&mut caller, &text, 0)?;
                let value = string(&mut caller, &chars)?;
                let updated = if op == NAME_CHECK {
                    let name = trim(&value);
                    if !valid_name(name) {
                        return Ok((INVALID_NAME, None, None));
                    }
                    name.to_owned()
                } else {
                    value.to_lowercase()
                };
                result.2 = Some(if value == updated {
                    text
                } else {
                    new_string(&mut caller, &text, &chars, &updated)?
                });
            }
        }
        op if op & 0xff == PARSE => {
            let release = match op >> PROFILE_SHIFT {
                profile @ (8 | 11 | 17 | 21 | 25) => profile,
                _ => wasmtime::bail!("invalid HttpCookie date profile"),
            };
            let input = first.context("missing HttpCookie.parse input")?;
            let witness = second.context("missing HttpCookie witness")?;
            let objects = template.context("missing HttpCookie list witness")?;
            let chars = array_field(&mut caller, &input, 0)?;
            let header = string(&mut caller, &chars)?;
            let cookies = match parse(&header, release, runtime(caller.data_mut())) {
                Ok(cookies) => cookies,
                Err(code) => return Ok((code, None, None)),
            };
            let values = cookies
                .iter()
                .map(|cookie| {
                    materialize(&mut caller, &witness, &input, &chars, cookie).map(structure)
                })
                .collect::<Result<Vec<_>>>()?;
            result.1 = Some(array(&mut caller, &objects, &values)?);
        }
        DOMAIN_MATCH => {
            let domain = read_string(&mut caller, first)?;
            let host = read_string(&mut caller, second)?;
            result.0 = i32::from(domain_matches(domain.as_deref(), host.as_deref(), false));
        }
        TEXT => {
            let value = read_cookie(&mut caller, &first.context("missing HttpCookie object")?)?;
            let witness = second.context("missing HttpCookie string witness")?;
            let chars = array_field(&mut caller, &witness, 0)?;
            result.2 = Some(new_string(&mut caller, &witness, &chars, &value.text())?);
        }
        EQUAL | HASH | EXPIRED => {
            let value = read_cookie(&mut caller, &first.context("missing HttpCookie object")?)?;
            result.0 = match op {
                EQUAL => {
                    let other =
                        read_cookie(&mut caller, &second.context("missing compared HttpCookie")?)?;
                    i32::from(value.same_key(&other))
                }
                HASH => value.hash(),
                _ => i32::from(value.expired()),
            };
        }
        _ => wasmtime::bail!("invalid HttpCookie operation"),
    }
    Ok(result)
}

#[derive(Default)]
pub(super) struct Cookie {
    pub name: String,
    pub value: Option<String>,
    pub comment: Option<String>,
    pub comment_url: Option<String>,
    pub domain: Option<String>,
    pub path: Option<String>,
    pub ports: Option<String>,
    pub max_age: i64,
    pub created: i64,
    pub flags: i32,
    pub version: i32,
}

impl Cookie {
    pub(super) fn text(&self) -> String {
        use std::fmt::Write;
        let value = self.value.as_deref().unwrap_or("null");
        if self.version == 0 {
            return format!("{}={value}", self.name);
        }
        let mut result = format!("{}=\"{value}\"", self.name);
        for (attribute, value) in [
            ("Path", &self.path),
            ("Domain", &self.domain),
            ("Port", &self.ports),
        ] {
            if let Some(value) = value {
                write!(result, ";${attribute}=\"{value}\"").expect("write to string");
            }
        }
        result
    }

    pub(super) fn same_key(&self, other: &Self) -> bool {
        self.name.eq_ignore_ascii_case(&other.name)
            && self.domain == other.domain
            && self.path == other.path
    }

    fn hash(&self) -> i32 {
        let hash = |text: &str| {
            text.encode_utf16().fold(0i32, |hash, unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            })
        };
        hash(&self.name.to_ascii_lowercase())
            .wrapping_add(hash(self.domain.as_deref().unwrap_or("")))
            .wrapping_add(hash(self.path.as_deref().unwrap_or("")))
    }

    pub(super) fn expired(&self) -> bool {
        expired(self.max_age, self.created)
    }
}

pub(super) fn expired(max_age: i64, created: i64) -> bool {
    max_age == 0 || max_age > 0 && (now() - created) / 1000 > max_age
}

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

pub(super) fn new_string<T>(
    caller: &mut Caller<'_, T>,
    witness: &Object,
    chars: &GuestArray,
    value: &str,
) -> Result<Object> {
    let chars = string_storage(caller, chars, value.encode_utf16())?;
    struct_like(caller, witness, &[Val::AnyRef(Some(chars.into()))])
}

pub(super) fn read_string<T>(
    caller: &mut Caller<'_, T>,
    reference: Option<Object>,
) -> Result<Option<String>> {
    if let Some(reference) = reference {
        let chars = array_field(&mut *caller, &reference, 0)?;
        string(caller, &chars).map(Some)
    } else {
        Ok(None)
    }
}

pub(super) fn string_field<T>(
    caller: &mut Caller<'_, T>,
    object: &Object,
    field: u32,
) -> Result<Option<Object>> {
    super::reference_field(&mut *caller, object, field)?
        .map(|value| {
            value
                .rooted_struct(&mut *caller)?
                .context("invalid HttpCookie string")
        })
        .transpose()
}

pub(super) fn read_cookie<T>(caller: &mut Caller<'_, T>, object: &Object) -> Result<Cookie> {
    let mut text = |field| {
        let value = string_field(caller, object, field)?;
        read_string(caller, value)
    };
    Ok(Cookie {
        name: text(NAME)?.context("missing cookie name")?,
        value: text(VALUE)?,
        comment: text(COMMENT)?,
        comment_url: text(COMMENT_URL)?,
        domain: text(DOMAIN)?,
        path: text(PATH)?,
        ports: text(PORTS)?,
        max_age: object
            .payload_field(&mut *caller, MAX_AGE as usize)?
            .unwrap_i64(),
        created: object
            .payload_field(&mut *caller, CREATED as usize)?
            .unwrap_i64(),
        flags: object
            .payload_field(&mut *caller, FLAGS as usize)?
            .unwrap_i32(),
        version: object
            .payload_field(&mut *caller, VERSION as usize)?
            .unwrap_i32(),
    })
}

pub(super) fn materialize<T>(
    caller: &mut Caller<'_, T>,
    witness: &Object,
    string: &Object,
    chars: &GuestArray,
    cookie: &Cookie,
) -> Result<Object> {
    let mut values = Vec::with_capacity(11);
    for value in [
        Some(cookie.name.as_str()),
        cookie.value.as_deref(),
        cookie.comment.as_deref(),
        cookie.comment_url.as_deref(),
        cookie.domain.as_deref(),
        cookie.path.as_deref(),
        cookie.ports.as_deref(),
    ] {
        values.push(if let Some(value) = value {
            structure(new_string(caller, string, chars, value)?)
        } else {
            Val::AnyRef(None)
        });
    }
    values.extend([
        Val::I64(cookie.max_age),
        Val::I64(cookie.created),
        Val::I32(cookie.flags),
        Val::I32(cookie.version),
    ]);
    struct_like(caller, witness, &values)
}

fn trim(value: &str) -> &str {
    value.trim_matches(|character| character <= ' ')
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('$')
        && name
            .bytes()
            .all(|byte| (33..127).contains(&byte) && !matches!(byte, b',' | b';'))
}

fn unquote(value: &str) -> &str {
    if value.len() <= 2 {
        return value;
    }
    for quote in ['"', '\''] {
        if let Some(value) = value
            .strip_prefix(quote)
            .and_then(|value| value.strip_suffix(quote))
        {
            return value;
        }
    }
    value
}

fn parse(
    header: &str,
    release: i32,
    runtime: &mut Runtime,
) -> std::result::Result<Vec<Cookie>, i32> {
    let lower = header.to_ascii_lowercase();
    let version = i32::from(
        !lower.contains("expires=")
            && (lower.contains("version=")
                || lower.contains("max-age")
                || lower.starts_with("set-cookie2:")),
    );
    let start = if lower.starts_with("set-cookie2:") {
        "set-cookie2:".len()
    } else if lower.starts_with("set-cookie:") {
        "set-cookie:".len()
    } else {
        0
    };
    let header = &header[start..];
    if version == 0 {
        return parse_one(header, version, release, runtime).map(|cookie| vec![cookie]);
    }
    let mut quoted = false;
    header
        .split(|character| {
            if character == '"' {
                quoted = !quoted;
            }
            character == ',' && !quoted
        })
        .map(|value| parse_one(value, version, release, runtime))
        .collect()
}

fn parse_one(
    header: &str,
    version: i32,
    release: i32,
    runtime: &mut Runtime,
) -> std::result::Result<Cookie, i32> {
    let mut fields = header.split(';').filter(|part| !part.is_empty());
    let pair = fields.next().ok_or(EMPTY_HEADER)?;
    let (name, value) = pair.split_once('=').ok_or(INVALID_PAIR)?;
    let name = trim(name);
    if !valid_name(name) {
        return Err(INVALID_NAME);
    }
    let mut cookie = Cookie {
        name: name.to_owned(),
        value: Some(unquote(trim(value)).to_owned()),
        max_age: -1,
        version,
        created: now(),
        ..Cookie::default()
    };
    // Defer Expires so Max-Age takes precedence in either order.
    let mut expires = None;
    let mut has_max_age = false;
    for field in fields {
        let (name, value) = field
            .split_once('=')
            .map_or((field, None), |(name, value)| {
                (name, Some(unquote(trim(value))))
            });
        let name = trim(name).to_ascii_lowercase();
        match name.as_str() {
            "comment" if cookie.comment.is_none() => cookie.comment = value.map(str::to_owned),
            "commenturl" if cookie.comment_url.is_none() => {
                cookie.comment_url = value.map(str::to_owned)
            }
            "domain" if cookie.domain.is_none() => cookie.domain = value.map(str::to_lowercase),
            "path" if cookie.path.is_none() => cookie.path = value.map(str::to_owned),
            "port" if cookie.ports.is_none() => cookie.ports = Some(value.unwrap_or("").to_owned()),
            "discard" => cookie.flags |= DISCARD,
            "secure" => cookie.flags |= SECURE,
            "httponly" => cookie.flags |= HTTP_ONLY,
            "max-age" => {
                let age = value.and_then(decimal).ok_or(INVALID_AGE)?;
                if cookie.max_age == -1 {
                    cookie.max_age = age;
                    has_max_age = true;
                }
            }
            "expires" if expires.is_none() => expires = value,
            "version" => {
                if matches!(value.and_then(decimal).and_then(|number| i32::try_from(number).ok()), Some(number) if !matches!(number, 0 | 1))
                {
                    return Err(INVALID_VERSION);
                }
            }
            _ => {}
        }
    }
    if !has_max_age && let Some(deadline) = expires.and_then(|text| expiry(text, release, runtime))
    {
        cookie.max_age = deadline.saturating_sub(cookie.created).max(0) / 1000;
    }
    Ok(cookie)
}

pub(super) fn decimal(mut input: &str) -> Option<i64> {
    let (number, _) = take_decimal(&mut input)?;
    input.is_empty().then_some(number)
}

fn take_decimal(input: &mut &str) -> Option<(i64, usize)> {
    let negative = input.starts_with('-');
    let unsigned = input.strip_prefix(['-', '+']).unwrap_or(input);
    let mut number = 0i64;
    let mut length = 0;
    let mut end = 0;
    for character in unsigned.chars() {
        let Some(value) = u16::try_from(u32::from(character))
            .ok()
            .and_then(|unit| digit(unit, 10))
        else {
            break;
        };
        // Accumulate negatively so Long.MIN_VALUE is representable throughout.
        number = number.checked_mul(10)?.checked_sub(i64::from(value))?;
        length += 1;
        end += character.len_utf8();
    }
    if length == 0 {
        return None;
    }
    *input = &unsigned[end..];
    Some((
        if negative {
            number
        } else {
            number.checked_neg()?
        },
        length,
    ))
}

const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn expiry(input: &str, release: i32, runtime: &mut Runtime) -> Option<i64> {
    let dates = [Some("-"), Some(" "), None]
        .map(|separator| ExpiryDate::parse(input, separator, release, runtime));
    // A literal year must get the first chance, including for two-digit input.
    for date in dates.iter().flatten() {
        if let Some(millis) = date.millis(date.year) {
            return Some(millis);
        }
    }
    dates.into_iter().flatten().find_map(|date| {
        if date.year_digits != 2 || !(0..100).contains(&date.year) {
            return None;
        }
        let millis = date.millis(cookie_year(date.year))?;
        // The final century adjustment uses the UTC calendar, after applying the offset.
        let utc_day = millis.div_euclid(MILLIS_PER_DAY);
        let (year, month, day) = civil(utc_day, CUTOVER);
        let adjusted = on_calendar(cookie_year(year % 100), month, day, true);
        Some(millis + (adjusted - utc_day) * MILLIS_PER_DAY)
    })
}

fn cookie_year(year: i64) -> i64 {
    if year < 70 { 2000 + year } else { 1900 + year }
}

#[derive(Clone, Copy)]
struct ExpiryDate {
    weekday: i64,
    day: i64,
    month: i64,
    year: i64,
    year_digits: usize,
    millis_in_day: i64,
    offset: DateOffset,
}

#[derive(Clone, Copy)]
enum DateOffset {
    Fixed(i64),
    Named(&'static str, Option<i64>),
}

impl DateOffset {
    fn at(self, local: i64) -> i64 {
        match self {
            Self::Fixed(offset) => offset,
            Self::Named(zone, dst) => {
                let rules = legacy_time_zone::lookup(zone);
                let estimate =
                    local.saturating_sub(i64::from(rules.raw_offset()) + dst.unwrap_or(0));
                let [raw, seasonal] = rules.offsets(estimate);
                raw + dst.unwrap_or(seasonal)
            }
        }
    }
}

impl ExpiryDate {
    fn parse(
        mut input: &str,
        separator: Option<&str>,
        release: i32,
        runtime: &mut Runtime,
    ) -> Option<Self> {
        let weekday = date_name(&mut input, &WEEKDAYS)?;
        let (day, month) = if let Some(separator) = separator {
            input = input.strip_prefix(", ")?;
            let (day, _) = date_number(&mut input)?;
            input = input.strip_prefix(separator)?;
            (day, date_name(&mut input, &MONTHS)?)
        } else {
            input = input.strip_prefix(' ')?;
            let month = date_name(&mut input, &MONTHS)?;
            input = input.strip_prefix(' ')?;
            (date_number(&mut input)?.0, month)
        };
        input = input.strip_prefix(separator.unwrap_or(" "))?;
        let (year, year_digits) = date_number(&mut input)?;
        input = input.strip_prefix(' ')?;
        let (hour, _) = date_number(&mut input)?;
        input = input.strip_prefix(':')?;
        let (minute, _) = date_number(&mut input)?;
        input = input.strip_prefix(':')?;
        let (second, _) = date_number(&mut input)?;
        if !(0..24).contains(&hour) || !(0..60).contains(&minute) || !(0..60).contains(&second) {
            return None;
        }
        let offset = if separator.is_none()
            && let Some(zone) = input.strip_prefix(" GMT").filter(|zone| !zone.is_empty())
        {
            // Preserve the legacy weekday-month-day format's explicit
            // offset after the GMT prefix, e.g. GMT-0500.
            date_offset(zone, release, runtime)?
        } else {
            // RFC 6265 section 5.1.1 interprets cookie-date fields in UTC.
            // A trailing zone token is not a required literal "GMT".
            if !input.is_empty() && !input.starts_with([' ', '\t']) {
                return None;
            }
            DateOffset::Fixed(0)
        };
        Some(Self {
            weekday,
            day,
            month,
            year,
            year_digits,
            millis_in_day: ((hour * 60 + minute) * 60 + second) * 1000,
            offset,
        })
    }

    fn millis(self, year: i64) -> Option<i64> {
        if !(1..=292_278_994).contains(&year) || !(1..=31).contains(&self.day) {
            return None;
        }
        let gregorian = on_calendar(year, self.month, self.day, true) >= CUTOVER;
        if self.day > month_length(year, self.month, gregorian) {
            return None;
        }
        let day = on_calendar(year, self.month, self.day, gregorian);
        if (!gregorian && day >= CUTOVER) || self.weekday != weekday(day) {
            return None;
        }
        let midnight = day.checked_mul(MILLIS_PER_DAY)?;
        let offset = self.offset.at(midnight.saturating_add(self.millis_in_day));
        midnight.checked_add(self.millis_in_day - offset)
    }
}

fn date_number(input: &mut &str) -> Option<(i64, usize)> {
    *input = input.trim_start_matches([' ', '\t']);
    if input.starts_with('+') {
        return None;
    }
    take_decimal(input)
}

fn date_name(input: &mut &str, names: &[&str]) -> Option<i64> {
    let text = input.trim_start_matches([' ', '\t']);
    let end = text
        .find(|ch: char| !ch.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    let index = names.iter().position(|full| {
        name.eq_ignore_ascii_case(full) || name.eq_ignore_ascii_case(&full[..3])
    })?;
    *input = rest;
    Some(index as i64 + 1)
}

fn date_offset(input: &str, release: i32, runtime: &mut Runtime) -> Option<DateOffset> {
    let input = input.trim_start_matches([' ', '\t']);
    let prefix = input.get(..3)?;
    if prefix.eq_ignore_ascii_case("UTC") {
        return Some(DateOffset::Fixed(0));
    }
    let gmt = prefix.eq_ignore_ascii_case("GMT");
    let input = if gmt { &input[3..] } else { input };
    let negative = input.starts_with('-');
    let Some(value) = input.strip_prefix(['-', '+']) else {
        if gmt {
            return Some(DateOffset::Fixed(0));
        }
        let matches = |name: &str| {
            input
                .get(..name.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(name))
        };
        // HttpCookie parses the legacy suffix with Locale.US and a GMT calendar.
        let zones = [Some("GMT"), legacy_time_zone::default_id(runtime, release)];
        if let Some((_, id, dst)) = date_format::preferred_zone(release, "en-US", zones, matches) {
            return Some(DateOffset::Named(id, dst));
        }
        return date_format::english_zones(release, u16::from(input.as_bytes()[0]))
            .filter(|(name, _, _)| matches(name))
            .max_by_key(|(name, _, _)| name.len())
            .map(|(_, zone, dst)| DateOffset::Named(zone, Some(dst)));
    };
    let (hour, minute) = if gmt {
        value
            .split_once(':')
            .filter(|(hour, _)| matches!(hour.len(), 1 | 2))?
    } else {
        value.split_at_checked(2)?
    };
    let minute = minute.get(..2)?;
    if !hour
        .bytes()
        .chain(minute.bytes())
        .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour = hour.parse::<i64>().ok()?;
    let minute = minute.parse::<i64>().ok()?;
    let offset = hour * 60 + minute;
    let offset = if negative { -offset } else { offset };
    (minute < 60 && (-13 * 60..=14 * 60).contains(&offset))
        .then_some(DateOffset::Fixed(offset * 60_000))
}

pub(super) fn domain_matches(domain: Option<&str>, host: Option<&str>, old_cookie: bool) -> bool {
    let (Some(domain), Some(host)) = (domain, host) else {
        return false;
    };
    let local = domain.eq_ignore_ascii_case(".local");
    let embedded = domain.strip_prefix('.').unwrap_or(domain);
    if !local
        && !embedded
            .split_once('.')
            .is_some_and(|(_, suffix)| !suffix.is_empty())
    {
        return false;
    }
    if !host.contains('.')
        && (local || !old_cookie && domain.eq_ignore_ascii_case(&format!("{host}.local")))
    {
        return true;
    }
    if domain.eq_ignore_ascii_case(host)
        || domain
            .strip_prefix('.')
            .is_some_and(|value| value.eq_ignore_ascii_case(host))
    {
        return true;
    }
    let Some(prefix) = host.len().checked_sub(domain.len()) else {
        return false;
    };
    host.split_at_checked(prefix).is_some_and(|(head, tail)| {
        (old_cookie || !head.contains('.')) && tail.eq_ignore_ascii_case(domain)
    })
}
