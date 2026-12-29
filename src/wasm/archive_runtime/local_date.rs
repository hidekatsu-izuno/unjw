//! Numerical and ISO text operations for Java LocalDate.

use super::chrono::japanese;
use super::gregorian::{civil_date, epoch_day, is_leap_year, month_length};

pub const NOW: i32 = 0;
pub const OF: i32 = 1;
pub const OF_YEAR_DAY: i32 = 2;
pub const OF_EPOCH_DAY: i32 = 3;
pub const YEAR: i32 = 4;
pub const MONTH: i32 = 5;
pub const DAY_OF_MONTH: i32 = 6;
pub const DAY_OF_YEAR: i32 = 7;
pub const DAY_OF_WEEK: i32 = 8;
pub const LEAP: i32 = 9;
pub const MONTH_LENGTH: i32 = 10;
pub const YEAR_LENGTH: i32 = 11;
pub const HASH: i32 = 12;
pub const COMPARE: i32 = 13;
pub const PLUS: i32 = 14;
pub const MINUS: i32 = 15;
pub const WITH_YEAR: i32 = 16;
pub const WITH_MONTH: i32 = 17;
pub const WITH_DAY: i32 = 18;
pub const WITH_YEAR_DAY: i32 = 19;
pub const YEAR_MONTH_HASH: i32 = 20;
pub const END_OF_MONTH: i32 = 21;
pub const MONTH_DAY_HASH: i32 = 22;
pub const MONTH_DAY_OF: i32 = 23;
pub const MONTH_DAY_WITH_DAY: i32 = 24;
pub const VALID_YEAR: i32 = 25;
pub const YEAR_LEAP: i32 = 26;
pub const JAPANESE_OF: i32 = 27;
pub const JAPANESE_YEAR_DAY: i32 = 28;
pub const JAPANESE_EPOCH: i32 = 29;
pub const JAPANESE_ERA_DATE: i32 = 30;
pub const JAPANESE_ERA_DAY: i32 = 31;
pub const JAPANESE_YEAR: i32 = 32;
pub const JAPANESE_ERA: i32 = 33;
pub const JAPANESE_LENGTH: i32 = 34;
pub const HIJRAH_OF: i32 = 35;
pub const HIJRAH_YEAR_DAY: i32 = 36;
pub const HIJRAH_EPOCH: i32 = 37;
pub const HIJRAH_LEAP: i32 = 38;
pub const HIJRAH_MONTH_LENGTH: i32 = 39;
pub const HIJRAH_LENGTH: i32 = 40;
pub const HIJRAH_HASH: i32 = 41;
pub const HIJRAH_PERIOD: i32 = 42;
pub const DAYS: i64 = 0;
pub const WEEKS: i64 = 1;
pub const MONTHS: i64 = 2;
pub const YEARS: i64 = 3;

pub const MIN_DAY: i64 = -365_243_219_162;
pub const MAX_DAY: i64 = 365_241_780_471;
const YEAR_RANGE: &str = "-999999999 - 999999999";
pub const INVALID_DATE: i32 = 1;
pub const OVERFLOW: i32 = 2;
pub const HIJRAH_BOUNDS: i32 = 4;

/// The ISO year, month and day components between two Java epoch days.
pub fn period_between(start: i64, end: i64) -> Option<(i32, i32, i32)> {
    if !(MIN_DAY..=MAX_DAY).contains(&start) || !(MIN_DAY..=MAX_DAY).contains(&end) {
        return None;
    }
    let (start_year, start_month, start_day) = civil_date(start);
    let (end_year, end_month, end_day) = civil_date(end);
    let start_month = start_year * 12 + i64::from(start_month - 1);
    let end_month_index = end_year * 12 + i64::from(end_month - 1);
    let mut months = end_month_index - start_month;
    let mut days = i64::from(end_day) - i64::from(start_day);
    if months > 0 && days < 0 {
        months -= 1;
        let adjusted = start_month + months;
        let year = adjusted.div_euclid(12);
        let month = adjusted.rem_euclid(12) as u32 + 1;
        days = end - epoch_day(year, month, start_day.min(month_length(year, month)));
    } else if months < 0 && days > 0 {
        months += 1;
        days -= i64::from(month_length(end_year, end_month));
    }
    Some(((months / 12) as i32, (months % 12) as i32, days as i32))
}

pub const MONTH_NAMES: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];
pub const WEEKDAY_NAMES: [&str; 7] = [
    "MONDAY",
    "TUESDAY",
    "WEDNESDAY",
    "THURSDAY",
    "FRIDAY",
    "SATURDAY",
    "SUNDAY",
];

#[derive(Debug)]
pub struct Failure {
    pub kind: i32,
    pub message: String,
}

impl Failure {
    fn date(message: String) -> Self {
        Self {
            kind: INVALID_DATE,
            message,
        }
    }

    fn overflow() -> Self {
        Self {
            kind: OVERFLOW,
            message: "long overflow".into(),
        }
    }
}

type DateResult = Result<i64, Failure>;

pub fn invalid(field: &str, range: &str, value: i64) -> Failure {
    Failure::date(format!(
        "Invalid value for {field} (valid values {range}): {value}"
    ))
}

fn valid_year(year: i64) -> DateResult {
    if (-999_999_999..=999_999_999).contains(&year) {
        Ok(year)
    } else {
        Err(invalid("Year", YEAR_RANGE, year))
    }
}

fn valid_month(month: i64) -> Result<u32, Failure> {
    if (1..=12).contains(&month) {
        Ok(month as u32)
    } else {
        Err(invalid("MonthOfYear", "1 - 12", month))
    }
}

pub fn of(year: i64, month: i64, day: i64) -> DateResult {
    valid_year(year)?;
    let month = valid_month(month)?;
    if !(1..=31).contains(&day) {
        return Err(invalid("DayOfMonth", "1 - 28/31", day));
    }
    if day > i64::from(month_length(year, month)) {
        let message = if month == 2 && day == 29 {
            format!("Invalid date 'February 29' as '{year}' is not a leap year")
        } else {
            format!("Invalid date '{} {day}'", MONTH_NAMES[month as usize - 1])
        };
        return Err(Failure::date(message));
    }
    Ok(epoch_day(year, month, day as u32))
}

pub(super) fn of_year_day(year: i64, day: i64) -> DateResult {
    valid_year(year)?;
    if !(1..=366).contains(&day) {
        return Err(invalid("DayOfYear", "1 - 365/366", day));
    }
    if day == 366 && !is_leap_year(year) {
        return Err(Failure::date(format!(
            "Invalid date 'DayOfYear 366' as '{year}' is not a leap year"
        )));
    }
    Ok(epoch_day(year, 1, 1) + day - 1)
}

fn of_epoch_day(release: i32, day: i64) -> DateResult {
    if (MIN_DAY..=MAX_DAY).contains(&day) {
        return Ok(day);
    }
    if release == 8 {
        // Java 8 checks the computed year after its wrapping intermediate estimate.
        let mut shifted = day.wrapping_add(719_468);
        let cycles = if shifted < 0 {
            (shifted + 1) / 146_097 - 1
        } else {
            0
        };
        shifted = shifted.wrapping_sub(cycles.wrapping_mul(146_097));
        let mut year = shifted.wrapping_mul(400).wrapping_add(591) / 146_097;
        let days_before = |year: i64| year * 365 + year / 4 - year / 100 + year / 400;
        let mut day_of_year = shifted.wrapping_sub(days_before(year));
        if day_of_year < 0 {
            year -= 1;
            day_of_year = shifted.wrapping_sub(days_before(year));
        }
        let march_month = (day_of_year.wrapping_mul(5).wrapping_add(2) / 153) as i32;
        return Err(invalid(
            "Year",
            YEAR_RANGE,
            year + cycles * 400 + i64::from(march_month / 10),
        ));
    }
    Err(invalid("EpochDay", "-365243219162 - 365241780471", day))
}

fn previous_valid(year: i64, month: u32, day: u32) -> i64 {
    epoch_day(year, month, day.min(month_length(year, month)))
}

fn plus(release: i32, date: i64, amount: i64, unit: i64) -> DateResult {
    let (year, month, day) = civil_date(date);
    match unit {
        DAYS => {
            let dom = i64::from(day).wrapping_add(amount);
            if month == 12 && (32..=59).contains(&dom) {
                valid_year(year + 1)?;
            }
            of_epoch_day(
                release,
                date.checked_add(amount).ok_or_else(Failure::overflow)?,
            )
        }
        WEEKS => plus(
            release,
            date,
            amount.checked_mul(7).ok_or_else(Failure::overflow)?,
            DAYS,
        ),
        MONTHS => {
            let total = (year * 12 + i64::from(month) - 1).wrapping_add(amount);
            let year = valid_year(total.div_euclid(12))?;
            Ok(previous_valid(year, total.rem_euclid(12) as u32 + 1, day))
        }
        YEARS => Ok(previous_valid(
            valid_year(year.wrapping_add(amount))?,
            month,
            day,
        )),
        _ => unreachable!("unknown local date unit"),
    }
}

/// Number of dates strictly before the exclusive endpoint in the step direction.
/// The caller rejects Period.ZERO separately. A negative result denotes division
/// by zero for cancelling components such as P1Y-12M.
pub fn dates_until(start: i64, end: i64, months: i64, days: i64) -> Result<i64, String> {
    if !(MIN_DAY..=MAX_DAY).contains(&start) || !(MIN_DAY..=MAX_DAY).contains(&end) {
        return Err("invalid epoch day".into());
    }
    if months.signum() * days.signum() < 0 {
        return Err("period months and days are of opposite sign".into());
    }
    if start == end {
        return Ok(0);
    }
    let forward = months > 0 || days > 0;
    if forward != (end > start) {
        let relation = if forward { "<" } else { ">" };
        return Err(format!("{} {relation} {}", format(end), format(start)));
    }
    let distance = (end - start).abs();
    if months == 0 {
        return Ok(if days == 0 {
            -1
        } else {
            1 + (distance - 1) / days.saturating_abs()
        });
    }
    // Determine the first excluded index. Months are applied to the original
    // date before adding the days, so clipping in February never accumulates.
    let mut low = 0;
    let mut high = distance;
    while high - low > 1 {
        let i = low + (high - low) / 2;
        let candidate = months
            .checked_mul(i)
            .and_then(|delta| plus(9, start, delta, MONTHS).ok())
            .and_then(|date| date.checked_add(days.checked_mul(i)?));
        if candidate.is_some_and(|date| if forward { date < end } else { date > end }) {
            low = i;
        } else {
            high = i;
        }
    }
    Ok(high)
}

pub fn execute(release: i32, operation: i32, a: i64, b: i64, c: i64) -> DateResult {
    match operation {
        HIJRAH_OF..=HIJRAH_PERIOD => {
            return super::chrono::hijrah::local(release, operation, a, b, c);
        }
        JAPANESE_OF => return japanese::supported(of(a, b, c)?),
        JAPANESE_YEAR_DAY => return japanese::supported(of_year_day(a, b)?),
        JAPANESE_EPOCH => return japanese::supported(of_epoch_day(release, a)?),
        JAPANESE_ERA_DATE | JAPANESE_ERA_DAY => {
            return japanese::of(a, b, c, operation == JAPANESE_ERA_DAY);
        }
        JAPANESE_YEAR => return japanese::year(a, b),
        JAPANESE_ERA => return Ok(japanese::era(of_epoch_day(release, a)?)),
        JAPANESE_LENGTH => return Ok(japanese::length(of_epoch_day(release, a)?)),
        OF => return of(a, b, c),
        MONTH_DAY_OF => return month_day(a, b),
        YEAR_LEAP => return Ok(i64::from(is_leap_year(a))),
        OF_YEAR_DAY => return of_year_day(a, b),
        OF_EPOCH_DAY => return of_epoch_day(release, a),
        DAY_OF_WEEK => return Ok((a + 3).rem_euclid(7) + 1),
        PLUS => return plus(release, a, b, c),
        MINUS if b == i64::MIN => return plus(release, plus(release, a, i64::MAX, c)?, 1, c),
        MINUS => return plus(release, a, -b, c),
        _ => {}
    }
    let (year, month, day) = civil_date(a);
    match operation {
        YEAR => Ok(year),
        MONTH_DAY_WITH_DAY => month_day(i64::from(month), b),
        MONTH_DAY_HASH => Ok(i64::from((month << 6) + day)),
        VALID_YEAR => Ok(i64::from(month != 2 || day != 29 || is_leap_year(b))),
        MONTH => Ok(i64::from(month)),
        DAY_OF_MONTH => Ok(i64::from(day)),
        DAY_OF_YEAR => Ok(a - epoch_day(year, 1, 1) + 1),
        LEAP => Ok(i64::from(is_leap_year(year))),
        MONTH_LENGTH => Ok(i64::from(month_length(year, month))),
        YEAR_LENGTH => Ok(365 + i64::from(is_leap_year(year))),
        YEAR_MONTH_HASH => Ok(i64::from(year as i32 ^ ((month as i32) << 27))),
        END_OF_MONTH => Ok(epoch_day(year, month, month_length(year, month))),
        HASH => {
            let year = year as i32;
            let part = (year << 11)
                .wrapping_add((month as i32) << 6)
                .wrapping_add(day as i32);
            Ok(i64::from((year & !0x7ff) ^ part))
        }
        COMPARE => {
            let (other_year, other_month, other_day) = civil_date(b);
            if year != other_year {
                Ok(year - other_year)
            } else if month != other_month {
                Ok(i64::from(month) - i64::from(other_month))
            } else {
                Ok(i64::from(day) - i64::from(other_day))
            }
        }
        WITH_YEAR => Ok(previous_valid(valid_year(b)?, month, day)),
        WITH_MONTH => Ok(previous_valid(year, valid_month(b)?, day)),
        WITH_DAY => of(year, i64::from(month), b),
        WITH_YEAR_DAY => of_year_day(year, b),
        _ => unreachable!("unknown local date operation"),
    }
}

pub fn format(day: i64) -> String {
    let (year, month, day) = civil_date(day);
    let year = if year < 0 {
        format!("-{:04}", -year)
    } else if year > 9_999 {
        format!("+{year}")
    } else {
        format!("{year:04}")
    };
    format!("{year}-{month:02}-{day:02}")
}

#[derive(Debug)]
pub struct ParseFailure {
    pub index: i32,
    pub message: Vec<u16>,
    pub cause: Option<String>,
}

// MonthDay uses leap year 2000 so every valid month/day has an epoch day.
fn month_day(month: i64, day: i64) -> DateResult {
    let month = valid_month(month)?;
    if (1..=31).contains(&day) && day > i64::from(month_length(2000, month)) {
        return Err(Failure::date(format!(
            "Illegal value for DayOfMonth field, value {day} is not valid for month {}",
            MONTH_NAMES[month as usize - 1]
        )));
    }
    of(2000, i64::from(month), day)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Iso {
    Date,
    YearMonth,
    MonthDay,
    StrictYear,
    Year,
}

pub fn parse(input: &[u16]) -> Result<i64, ParseFailure> {
    parse_iso(input, Iso::Date)
}

pub fn format_iso(day: i64, kind: Iso) -> String {
    let (year, month, d) = civil_date(day);
    match kind {
        Iso::Date => return format(day),
        Iso::StrictYear | Iso::Year => return year.to_string(),
        Iso::MonthDay => return format!("--{month:02}-{d:02}"),
        Iso::YearMonth => {}
    }
    if year < 0 {
        format!("-{:04}-{month:02}", -year)
    } else {
        format!("{year:04}-{month:02}")
    }
}

pub fn parse_iso(input: &[u16], kind: Iso) -> Result<i64, ParseFailure> {
    let mut index = 0;
    let digit = |unit: u16| {
        unit.checked_sub(u16::from(b'0'))
            .filter(|&digit| digit < 10)
            .map(i64::from)
    };
    let error = |index, suffix: &str, cause| {
        let mut message = "Text '".encode_utf16().collect::<Vec<_>>();
        message.extend(&input[..input.len().min(64)]);
        if input.len() > 64 {
            message.extend("...".encode_utf16());
        }
        message.extend(suffix.encode_utf16());
        ParseFailure {
            index,
            message,
            cause,
        }
    };
    let lexical = |index: usize| {
        error(
            index as i32,
            &format!("' could not be parsed at index {index}"),
            None,
        )
    };
    let year = if kind == Iso::MonthDay {
        // MonthDay's formatter matches "--" as a single literal at index zero.
        if !input.starts_with(&[45, 45]) {
            return Err(lexical(0));
        }
        index = 1;
        2000
    } else {
        let sign = match input.first().copied() {
            Some(45) => -1,
            Some(43) => 1,
            _ => 0,
        };
        if sign != 0 {
            index += 1;
        }
        let year_start = index;
        let mut year = 0;
        while index - year_start < if kind == Iso::Year { 9 } else { 10 } {
            let Some(value) = input.get(index).and_then(|&unit| digit(unit)) else {
                break;
            };
            year = year * 10 + value;
            index += 1;
        }
        let width = index - year_start;
        if width < if kind == Iso::Year { 1 } else { 4 } {
            return Err(lexical(year_start));
        }
        if kind != Iso::Year
            && ((sign == 0 && width > 4) || (sign == 1 && width == 4) || (sign == -1 && year == 0))
        {
            return Err(lexical(0));
        }
        if sign == -1 {
            year = -year;
        }
        year
    };
    let (month, day) = if matches!(kind, Iso::Year | Iso::StrictYear) {
        (1, 1)
    } else {
        let two = |index: usize| -> Option<i64> {
            Some(digit(*input.get(index)?)? * 10 + digit(*input.get(index + 1)?)?)
        };
        if input.get(index) != Some(&45) {
            return Err(lexical(index));
        }
        index += 1;
        let month = two(index).ok_or_else(|| lexical(index))?;
        index += 2;
        let day = if kind == Iso::YearMonth {
            1
        } else {
            if input.get(index) != Some(&45) {
                return Err(lexical(index));
            }
            index += 1;
            let day = two(index).ok_or_else(|| lexical(index))?;
            index += 2;
            day
        };
        (month, day)
    };
    if index != input.len() {
        return Err(error(
            index as i32,
            &format!("' could not be parsed, unparsed text found at index {index}"),
            None,
        ));
    }
    of(year, month, day).map_err(|failure| {
        let cause=if kind==Iso::MonthDay {
            format!("Unable to obtain MonthDay from TemporalAccessor: {{MonthOfYear={month}, DayOfMonth={day}}},ISO of type java.time.format.Parsed")
        }else if kind==Iso::YearMonth {
            format!("Unable to obtain YearMonth from TemporalAccessor: {{MonthOfYear={month}, Year={year}}},ISO of type java.time.format.Parsed")
        }else if kind == Iso::StrictYear {
            format!("Unable to obtain Year from TemporalAccessor: {{Year={year}}},ISO of type java.time.format.Parsed")
        }else{failure.message};
        let suffix = format!("' could not be parsed: {cause}");
        error(0, &suffix, Some(cause))
    })
}
