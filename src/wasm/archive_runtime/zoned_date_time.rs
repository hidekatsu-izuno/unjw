//! Gregorian date-time formatting and zone resolution for archive guests.

pub mod pattern;

use std::{collections::HashSet, sync::OnceLock};

use jiff::{
    Timestamp,
    tz::{AmbiguousOffset, TimeZone, TimeZoneDatabase},
};

use super::gregorian::{civil_date, epoch_day, month_length};

pub const TO_STRING: i32 = 0;
pub const RFC_1123: i32 = 1;
pub const ISO_ZONED: i32 = 2;
pub const ISO_OFFSET: i32 = 3;
pub const ISO_LOCAL: i32 = 4;
pub const OFFSET_ID: i32 = 5;
pub const ISO_DATE: i32 = 6;
pub const ISO_TIME: i32 = 7;
pub const LOCAL_TIME_TEXT: i32 = 8;
pub const LOCAL_DATE_TIME_TEXT: i32 = 9;
pub const LOCAL_DATE_TIME_PARSE: i32 = 10;
pub const ISO_OFFSET_TIME: i32 = 11;
pub const ISO_OPTIONAL_DATE: i32 = 12;
pub const ISO_OPTIONAL_TIME: i32 = 13;
pub const ISO_OPTIONAL_DATE_TIME: i32 = 14;
pub const ISO_OFFSET_DATE: i32 = 15;
pub const BASIC_ISO_DATE: i32 = 16;
pub const ISO_ORDINAL_DATE: i32 = 17;
pub const ISO_WEEK_DATE: i32 = 18;
pub const ISO_INSTANT: i32 = 19;

fn date_only(mode: i32) -> bool {
    matches!(
        mode,
        ISO_DATE
            | ISO_OPTIONAL_DATE
            | ISO_OFFSET_DATE
            | BASIC_ISO_DATE
            | ISO_ORDINAL_DATE
            | ISO_WEEK_DATE
    )
}
fn time_only(mode: i32) -> bool {
    matches!(mode, ISO_TIME | ISO_OPTIONAL_TIME | ISO_OFFSET_TIME)
}
fn optional_offset(mode: i32) -> bool {
    matches!(
        mode,
        ISO_OPTIONAL_DATE
            | ISO_OPTIONAL_TIME
            | ISO_OPTIONAL_DATE_TIME
            | ISO_ORDINAL_DATE
            | ISO_WEEK_DATE
    )
}

pub const EPOCH_DAY: i32 = 0;
pub const YEAR: i32 = 1;
pub const MONTH: i32 = 2;
pub const DAY: i32 = 3;
pub const DAY_OF_YEAR: i32 = 4;
pub const WEEKDAY: i32 = 5;
pub const HOUR: i32 = 6;
pub const MINUTE: i32 = 7;
pub const SECOND: i32 = 8;
pub const LOCAL_HASH: i32 = 9;
pub const SECOND_OF_DAY: i32 = 10;

pub const REGION: i32 = i32::MIN;
pub const LOCAL_NORMAL: i32 = 0;
pub const LOCAL_GAP: i32 = 1;
pub const LOCAL_FOLD: i32 = 2;
pub const TRANSITION_LOCAL: i32 = 0;
pub const TRANSITION_NEXT: i32 = 1;
pub const TRANSITION_PREVIOUS: i32 = 2;
pub const TRANSITION_HISTORY: i32 = 3;
pub const TRANSITION_RULE: i32 = 4;
pub const TRANSITION_RULE_TIME: i32 = 5;
pub const TRANSITION_STANDARD: i32 = 6;
pub const DAY_SECONDS: i64 = 86_400;
pub const MAX_OFFSET: i32 = 18 * 3_600;
const MAX_YEAR: i64 = 999_999_999;
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone, Copy)]
pub struct DateTime {
    pub seconds: i64,
    pub nanos: i32,
    pub offset: i32,
}

pub struct Transition {
    pub seconds: i64,
    pub before: i32,
    pub after: i32,
}

impl DateTime {
    pub fn local(self) -> (i64, i64) {
        let local = self.seconds.saturating_add(i64::from(self.offset));
        (local.div_euclid(DAY_SECONDS), local.rem_euclid(DAY_SECONDS))
    }

    pub fn field(self, field: i32) -> i64 {
        let (day, time) = self.local();
        let (year, month, day_of_month) = civil_date(day);
        match field {
            EPOCH_DAY => day,
            YEAR => year,
            MONTH => i64::from(month),
            DAY => i64::from(day_of_month),
            DAY_OF_YEAR => day - epoch_day(year, 1, 1) + 1,
            WEEKDAY => (day + 3).rem_euclid(7) + 1,
            HOUR => time / 3_600,
            MINUTE => time / 60 % 60,
            SECOND => time % 60,
            SECOND_OF_DAY => time,
            LOCAL_HASH => {
                let year = year as i32;
                let date_hash =
                    (year & !0x7ff) ^ ((year << 11) + ((month as i32) << 6) + day_of_month as i32);
                let nanos = time * 1_000_000_000 + i64::from(self.nanos);
                i64::from(date_hash ^ (nanos ^ (nanos >> 32)) as i32)
            }
            _ => 0,
        }
    }

    pub fn format_temporal(
        self,
        style: i32,
        region: Option<&str>,
        available: i32,
    ) -> Result<String, (String, bool)> {
        use pattern::{DATE, OFFSET, TIME};
        let offset = available & OFFSET != 0;
        if !time_only(style) && available & DATE == 0 {
            let missing = if style == RFC_1123 && available & pattern::MONTH_DAY == 0 {
                "DayOfMonth"
            } else if available & pattern::YEAR_ONLY != 0 {
                "MonthOfYear"
            } else if available & pattern::YEAR_MONTH != 0 {
                "DayOfMonth"
            } else {
                "Year"
            };
            return Err((format!("Unsupported field: {missing}"), true));
        }
        if !date_only(style) && available & TIME == 0 {
            return Err(("Unsupported field: HourOfDay".into(), true));
        }
        if matches!(style, BASIC_ISO_DATE | ISO_ORDINAL_DATE | ISO_WEEK_DATE) {
            let (day, _) = self.local();
            let cal = available & pattern::CALENDAR;
            let (year, month, dom) =
                pattern::calendar_date::components(cal, day).map_err(|message| (message, false))?;
            let mut text = match style {
                BASIC_ISO_DATE => {
                    check_four_digit_year(year).map_err(|message| (message, false))?;
                    format!("{year:04}{month:02}{dom:02}")
                }
                ISO_ORDINAL_DATE => {
                    let ordinal = match cal {
                        pattern::HIJRAH => {
                            super::chrono::hijrah::ordinal(day).map_err(|e| (e.message, false))?
                        }
                        pattern::JAPANESE => super::chrono::japanese::ordinal(day),
                        _ => day - epoch_day(civil_date(day).0, 1, 1) + 1,
                    };
                    format!("{}-{ordinal:03}", iso_year(year))
                }
                _ => {
                    // ISO weeks belong to the year containing their Thursday.
                    let weekday = (day + 3).rem_euclid(7) + 1;
                    let thursday = day + 4 - weekday;
                    let week_year = civil_date(thursday).0;
                    let week = (thursday - epoch_day(week_year, 1, 1)) / 7 + 1;
                    format!("{}-W{week:02}-{weekday}", iso_year(week_year))
                }
            };
            if offset {
                let id = offset_id(self.offset);
                if style == BASIC_ISO_DATE {
                    text.push_str(&id.replace(':', ""));
                } else {
                    text.push_str(&id);
                }
            }
            return Ok(text);
        }
        let mode = match style {
            ISO_OPTIONAL_DATE if offset => ISO_OFFSET_DATE,
            ISO_OPTIONAL_DATE => ISO_DATE,
            ISO_OPTIONAL_TIME if offset => ISO_OFFSET_TIME,
            ISO_OPTIONAL_TIME => ISO_TIME,
            ISO_OPTIONAL_DATE_TIME if offset => ISO_ZONED,
            ISO_OPTIONAL_DATE_TIME => ISO_LOCAL,
            ISO_OFFSET_DATE | ISO_OFFSET_TIME | ISO_OFFSET | ISO_ZONED | RFC_1123 if !offset => {
                return Err(("Unsupported field: OffsetSeconds".into(), true));
            }
            _ => style,
        };
        let region = region.filter(|id| !id.starts_with(['+', '-']) && *id != "Z");
        self.format_calendar(mode, region, available & pattern::CALENDAR)
            .map_err(|msg| (msg, false))
    }

    pub fn format(self, mode: i32, region: Option<&str>) -> Result<String, String> {
        self.format_calendar(mode, region, 0)
    }

    fn format_calendar(
        self,
        mode: i32,
        region: Option<&str>,
        calendar: i32,
    ) -> Result<String, String> {
        use std::fmt::Write;
        if mode == OFFSET_ID {
            return Ok(offset_id(self.offset));
        }
        let (epoch, time) = self.local();
        let (year, month, day) = pattern::calendar_date::components(calendar, epoch)?;
        let (hour, minute, second) = (time / 3_600, time / 60 % 60, time % 60);
        if mode == RFC_1123 {
            check_four_digit_year(year)?;
            let offset = rfc_offset(self.offset);
            return Ok(format!(
                "{}, {day} {} {year:04} {hour:02}:{minute:02}:{second:02} {offset}",
                WEEKDAYS[(epoch + 3).rem_euclid(7) as usize],
                MONTHS[month as usize - 1],
            ));
        }
        if mode == ISO_OFFSET_DATE {
            return Ok(date_text(year, month, day) + &offset_id(self.offset));
        }
        if mode == ISO_DATE {
            return Ok(date_text(year, month, day));
        }
        let short = matches!(mode, TO_STRING | LOCAL_TIME_TEXT | LOCAL_DATE_TIME_TEXT);
        let mut text = if matches!(mode, ISO_TIME | ISO_OFFSET_TIME | LOCAL_TIME_TEXT) {
            format!("{hour:02}:{minute:02}")
        } else {
            format!("{}T{hour:02}:{minute:02}", date_text(year, month, day))
        };
        if !short || second != 0 || self.nanos != 0 {
            write!(text, ":{second:02}").unwrap();
        }
        if self.nanos != 0 {
            if short {
                if self.nanos % 1_000_000 == 0 {
                    write!(text, ".{:03}", self.nanos / 1_000_000).unwrap();
                } else if self.nanos % 1000 == 0 {
                    write!(text, ".{:06}", self.nanos / 1000).unwrap();
                } else {
                    write!(text, ".{:09}", self.nanos).unwrap();
                }
            } else {
                let fraction = format!("{:09}", self.nanos);
                write!(text, ".{}", fraction.trim_end_matches('0')).unwrap();
            }
        }
        if !matches!(
            mode,
            ISO_LOCAL | ISO_TIME | LOCAL_TIME_TEXT | LOCAL_DATE_TIME_TEXT
        ) {
            text.push_str(&offset_id(self.offset));
        }
        if matches!(mode, TO_STRING | ISO_ZONED)
            && let Some(region) = region
        {
            write!(text, "[{region}]").unwrap();
        }
        Ok(text)
    }
}

fn check_four_digit_year(year: i64) -> Result<(), String> {
    if year < 0 {
        return Err(format!(
            "Field Year cannot be printed as the value {year} cannot be negative according to the SignStyle"
        ));
    }
    if year > 9999 {
        return Err(format!(
            "Field Year cannot be printed as the value {year} exceeds the maximum print width of 4"
        ));
    }
    Ok(())
}

fn iso_year(year: i64) -> String {
    match year {
        ..=-1 => format!("-{:04}", year.abs()),
        0..=9999 => format!("{year:04}"),
        _ => format!("+{year}"),
    }
}

fn date_text(year: i64, month: u32, day: u32) -> String {
    match year {
        ..=-1 => format!("-{:04}-{month:02}-{day:02}", year.abs()),
        0..=9999 => format!("{year:04}-{month:02}-{day:02}"),
        _ => format!("+{year}-{month:02}-{day:02}"),
    }
}

// A parsed OFFSET_SECONDS without a complete date and time can hold any
// signed int. JDK offset printers take only the last two hour digits.
fn offset_magnitude(seconds: i32) -> u32 {
    seconds.unsigned_abs() % (100 * 3_600)
}

fn rfc_offset(seconds: i32) -> String {
    // RFC 1123 prints only HHMM. If both fields vanish, use the zero text.
    let minutes = offset_magnitude(seconds) / 60;
    if minutes == 0 {
        return "GMT".into();
    }
    let sign = if seconds < 0 { '-' } else { '+' };
    format!("{sign}{:02}{:02}", minutes / 60, minutes % 60)
}

pub fn offset_id(seconds: i32) -> String {
    let magnitude = offset_magnitude(seconds);
    if magnitude == 0 {
        return "Z".into();
    }
    let sign = if seconds < 0 { '-' } else { '+' };
    let (hour, minute, second) = (magnitude / 3_600, magnitude / 60 % 60, magnitude % 60);
    if second == 0 {
        format!("{sign}{hour:02}:{minute:02}")
    } else {
        format!("{sign}{hour:02}:{minute:02}:{second:02}")
    }
}

#[derive(Clone)]
pub struct Zone {
    pub id: String,
    pub fixed: Option<i32>,
    rules: Option<TimeZone>,
}

// ZoneRules has separate timelines for standard time and wall time.
// Generated by tools/ZoneStandardOffsets.java from the reference JDK.
fn standard_history(id: &str) -> Option<&'static [(i64, i32)]> {
    use std::collections::HashMap;
    type Timeline = Vec<(i64, i32)>;
    static TABLE: OnceLock<HashMap<&str, std::sync::Arc<Timeline>>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut table = HashMap::new();
        for line in include_str!("../../runtime_data/zone-standard-offsets.txt").lines() {
            let (offsets, ids) = line.split_once('|').unwrap();
            let mut offsets = offsets.split_whitespace();
            let mut history = vec![(i64::MIN, offsets.next().unwrap().parse().unwrap())];
            for pair in offsets {
                let (second, offset) = pair.split_once(',').unwrap();
                history.push((second.parse().unwrap(), offset.parse().unwrap()));
            }
            let history = std::sync::Arc::new(history);
            for id in ids.split_whitespace() {
                table.insert(id, history.clone());
            }
        }
        table
    });
    Some(table.get(id)?.as_slice())
}

pub fn standard_offset(id: &str, instant: i64) -> Option<i32> {
    let history = standard_history(id)?;
    let end = history.partition_point(|&(second, _)| second <= instant);
    Some(history[end - 1].1)
}

impl Zone {
    pub fn next_standard_transition(&self, instant: i64) -> Option<Transition> {
        let history = standard_history(&self.id)?;
        let next = history.partition_point(|&(second, _)| second <= instant);
        let &(seconds, after) = history.get(next)?;
        Some(Transition {
            seconds,
            before: history[next - 1].1,
            after,
        })
    }

    fn fixed(offset: i32) -> Self {
        Self {
            id: offset_id(offset),
            fixed: Some(offset),
            rules: None,
        }
    }

    pub fn offset(&self, instant: i64) -> i32 {
        self.rules.as_ref().map_or_else(
            || self.fixed.unwrap_or(0),
            |zone| zone.to_offset(Self::timestamp(instant)).seconds(),
        )
    }

    pub fn season_offsets(&self, instant: i64) -> (i32, i32) {
        let Some(zone) = &self.rules else {
            return (self.fixed.unwrap_or(0), 0);
        };
        let time = Self::timestamp(instant);
        let current = zone.to_offset_info(time);
        let wall = current.offset().seconds();
        if let Some(standard) = standard_offset(&self.id, instant) {
            return (standard, wall - standard);
        }
        // TZif marks one season as DST, but does not store its adjustment.
        // OpenJDK treats the lower offset as standard even for negative
        // adjustments such as Ireland's winter and Morocco's Ramadan.
        let daylight = current.dst().is_dst();
        let before = zone.preceding(time).take(4);
        let after = zone.following(time).take(4);
        let standard = before
            .chain(after)
            .filter(|t| t.dst().is_dst() != daylight)
            .filter(|t| wall.abs_diff(t.offset().seconds()) <= 3 * 3600)
            .filter(|t| {
                daylight || time.as_second().abs_diff(t.timestamp().as_second()) <= 370 * 86400
            })
            .min_by_key(|t| time.as_second().abs_diff(t.timestamp().as_second()))
            .map_or(wall, |t| wall.min(t.offset().seconds()));
        (standard, wall - standard)
    }

    fn timestamp(instant: i64) -> Timestamp {
        Timestamp::from_second(instant).unwrap_or_else(|_| {
            let (year, month, day) = civil_date(instant.div_euclid(DAY_SECONDS));
            // Historical rules use their first offset before any transitions.
            // Future recurring rules repeat with the Gregorian calendar.
            let year = if year < 0 {
                1200
            } else {
                2400 + year.rem_euclid(400)
            };
            Timestamp::from_second(
                epoch_day(year, month, day.min(month_length(year, month))) * DAY_SECONDS
                    + instant.rem_euclid(DAY_SECONDS),
            )
            .unwrap()
        })
    }

    pub fn local_offsets(&self, local_seconds: i64) -> (i32, i32, i32) {
        if let Some(offset) = self.fixed {
            return (LOCAL_NORMAL, offset, offset);
        }
        let (year, month, day) = civil_date(local_seconds.div_euclid(DAY_SECONDS));
        let year = match year {
            ..=-10_000 => 1200,
            10_000.. => 2400 + year.rem_euclid(400),
            _ => year,
        };
        let time = local_seconds.rem_euclid(DAY_SECONDS);
        let date = jiff::civil::DateTime::new(
            year as i16,
            month as i8,
            day.min(month_length(year, month)) as i8,
            (time / 3600) as i8,
            (time / 60 % 60) as i8,
            (time % 60) as i8,
            0,
        )
        .expect("archive civil date and time");
        let rules = self.rules.as_ref().expect("the zone has offset rules");
        match rules.to_ambiguous_timestamp(date).offset() {
            AmbiguousOffset::Unambiguous { offset } => {
                (LOCAL_NORMAL, offset.seconds(), offset.seconds())
            }
            AmbiguousOffset::Gap { before, after } => {
                (LOCAL_GAP, before.seconds(), after.seconds())
            }
            AmbiguousOffset::Fold { before, after } => {
                (LOCAL_FOLD, before.seconds(), after.seconds())
            }
        }
    }

    pub fn local_transition(&self, local_seconds: i64) -> Option<Transition> {
        let (kind, before, after) = self.local_offsets(local_seconds);
        if kind == LOCAL_NORMAL {
            return None;
        }
        let earliest = local_seconds - i64::from(before.max(after));
        let latest = local_seconds - i64::from(before.min(after));
        self.transition(earliest, 0, true).filter(|transition| {
            transition.seconds <= latest && transition.before == before && transition.after == after
        })
    }

    pub fn transition(&self, seconds: i64, nanos: i32, forward: bool) -> Option<Transition> {
        let rules = self.rules.as_ref()?;
        let (point, shift, first_recurring_year) = match Timestamp::new(seconds, nanos) {
            Ok(point) => (point, 0, i64::MIN),
            Err(_) if seconds < 0 && forward => (Timestamp::MIN, 0, i64::MIN),
            Err(_) if seconds < 0 => return None,
            Err(_) => {
                // Map far-future dates back by complete Gregorian cycles. A zone
                // without future changes still reports its actual last transition.
                let (year, _, _) = civil_date(seconds.div_euclid(DAY_SECONDS));
                let equivalent = 2400 + year.rem_euclid(400);
                let shift = (epoch_day(year, 1, 1) - epoch_day(equivalent, 1, 1)) * DAY_SECONDS;
                (
                    Timestamp::new(seconds - shift, nanos).ok()?,
                    shift,
                    epoch_day(equivalent - 1, 1, 1) * DAY_SECONDS,
                )
            }
        };
        let convert = |transition: jiff::tz::TimeZoneTransition<'_>| {
            let epoch = transition.timestamp().as_second();
            let preceding = Timestamp::from_second(epoch - 1).ok()?;
            let before = rules.to_offset(preceding).seconds();
            let after = transition.offset().seconds();
            (before != after).then_some(Transition {
                seconds: if epoch >= first_recurring_year {
                    epoch + shift
                } else {
                    epoch
                },
                before,
                after,
            })
        };
        let transition = if forward {
            rules.following(point).find_map(convert)
        } else {
            rules.preceding(point).find_map(convert)
        }?;
        // A mapped recurrence can cross the upper bound of LocalDate.
        let day = (transition.seconds + i64::from(transition.before)).div_euclid(DAY_SECONDS);
        (day <= epoch_day(MAX_YEAR, 12, 31)).then_some(transition)
    }

    pub fn is_fixed(&self) -> bool {
        self.rules.as_ref().is_none_or(|rules| {
            rules.to_fixed_offset().is_ok()
                || !rules.preceding(Timestamp::MAX).any(|transition| {
                    let before = Timestamp::from_second(transition.timestamp().as_second() - 1);
                    before.is_ok_and(|before| rules.to_offset(before) != transition.offset())
                })
        })
    }
}

pub struct ZoneError {
    pub unknown: bool,
    pub message: String,
}

pub fn region_rules(id: &str) -> Option<TimeZone> {
    // tzdb 2026f ends Morocco's clock changes in 2026. Keep the full
    // OpenJDK 25 history in sync with zone-recurrence.txt and the standard
    // offsets, including the later Ramadan transitions (tools/ZoneHistory.java).
    static CASABLANCA: OnceLock<TimeZone> = OnceLock::new();
    static EL_AAIUN: OnceLock<TimeZone> = OnceLock::new();
    let history: Option<(&OnceLock<TimeZone>, &[u8])> = match id {
        "Africa/Casablanca" => Some((
            &CASABLANCA,
            include_bytes!("../../runtime_data/Africa-Casablanca.tzif"),
        )),
        "Africa/El_Aaiun" => Some((
            &EL_AAIUN,
            include_bytes!("../../runtime_data/Africa-El_Aaiun.tzif"),
        )),
        _ => None,
    };
    if let Some((cache, bytes)) = history {
        let rules = cache.get_or_init(|| TimeZone::tzif(id, bytes).expect("bundled TZif history"));
        return Some(rules.clone());
    }
    // OpenJDK retains the System V names dropped from modern IANA data.
    // These use the pre-1987 US rules, not the modern regional calendars.
    if let Some(spec) = id.strip_prefix("SystemV/") {
        return match spec {
            "AST4" | "CST6" | "EST5" | "HST10" | "MST7" | "PST8" | "YST9" =>
                TimeZone::posix(spec).ok(),
            "AST4ADT" | "CST6CDT" | "EST5EDT" | "MST7MDT" | "PST8PDT" | "YST9YDT" =>
                TimeZone::posix(&format!("{spec},M4.5.0,M10.5.0")).ok(),
            _ => None,
        };
    }
    if let Ok(rules) = TimeZone::get(id)
        && rules.iana_name() == Some(id)
    {
        return Some(rules);
    }
    // Some system tzdata builds omit backward links supplied with IANA tzdata.
    // Check the bundled names before using Jiff's case-insensitive lookup.
    static BUNDLED_NAMES: OnceLock<HashSet<String>> = OnceLock::new();
    let database = TimeZoneDatabase::bundled();
    let names =
        BUNDLED_NAMES.get_or_init(|| database.available().map(|id| id.to_string()).collect());
    if names.contains(id) {
        database.get(id).ok()
    } else {
        None
    }
}

pub fn zone(id: &str, offset_only: bool) -> Result<Zone, ZoneError> {
    let starts_with_sign = id.starts_with(['+', '-']);
    if id == "Z" || starts_with_sign || offset_only {
        return numeric_zone(id)
            .map(Zone::fixed)
            .map_err(|message| ZoneError {
                unknown: false,
                message,
            });
    }
    for prefix in ["UTC", "GMT", "UT"] {
        if let Some(suffix) = id.strip_prefix(prefix) {
            if suffix.is_empty() {
                return Ok(Zone {
                    id: prefix.into(),
                    fixed: Some(0),
                    rules: None,
                });
            }
            if suffix.starts_with(['+', '-']) {
                let offset = numeric_zone(suffix).map_err(|_| ZoneError {
                    unknown: false,
                    message: format!("Invalid ID for offset-based ZoneId: {id}"),
                })?;
                let id = if offset == 0 {
                    prefix.into()
                } else {
                    format!("{prefix}{}", offset_id(offset))
                };
                return Ok(Zone {
                    id,
                    fixed: Some(offset),
                    rules: None,
                });
            }
        }
    }
    if id.len() < 2
        || !id.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/~._+-".contains(&b))
    {
        return Err(ZoneError {
            unknown: false,
            message: format!("Invalid ID for region-based ZoneId, invalid format: {id}"),
        });
    }
    if let Some(rules) = region_rules(id) {
        return Ok(Zone {
            id: id.into(),
            fixed: None,
            rules: Some(rules),
        });
    }
    Err(ZoneError {
        unknown: true,
        message: format!("Unknown time-zone ID: {id}"),
    })
}

fn numeric_zone(id: &str) -> Result<i32, String> {
    if id == "Z" {
        return Ok(0);
    }
    let invalid = || format!("Invalid ID for ZoneOffset, invalid format: {id}");
    let bytes = id.as_bytes();
    let digits = bytes.get(1..).ok_or_else(invalid)?;
    let sign = match bytes[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return Err(invalid()),
    };
    let (hour, minute, second) = match digits {
        [_] => (digits, &[][..], &[][..]),
        [_, _] => (digits, &[][..], &[][..]),
        [_, _, _, _] => (&digits[..2], &digits[2..], &[][..]),
        [_, _, b':', _, _] => (&digits[..2], &digits[3..], &[][..]),
        [_, _, _, _, _, _] => (&digits[..2], &digits[2..4], &digits[4..]),
        [_, _, b':', _, _, b':', _, _] => (&digits[..2], &digits[3..5], &digits[6..]),
        _ => return Err(invalid()),
    };
    let number = |digits: &[u8]| -> Result<i32, String> {
        digits.iter().try_fold(0, |sum, &digit| {
            if digit.is_ascii_digit() {
                Ok(sum * 10 + i32::from(digit - b'0'))
            } else {
                Err(format!(
                    "Invalid ID for ZoneOffset, non numeric characters found: {id}"
                ))
            }
        })
    };
    let (hour, minute, second) = (number(hour)?, number(minute)?, number(second)?);
    if hour > 18 {
        return Err(format!(
            "Zone offset hours not in valid range: value {} is not in the range -18 to 18",
            hour * sign
        ));
    }
    if minute > 59 {
        return Err(format!(
            "Zone offset minutes not in valid range: abs(value) {minute} is not in the range 0 to 59"
        ));
    }
    if second > 59 {
        return Err(format!(
            "Zone offset seconds not in valid range: abs(value) {second} is not in the range 0 to 59"
        ));
    }
    let offset = sign * (hour * 3_600 + minute * 60 + second);
    if offset.abs() > MAX_OFFSET {
        return Err("Zone offset not in valid range: -18:00 to +18:00".into());
    }
    Ok(offset)
}

pub struct ParseError {
    pub index: usize,
    pub cause: Option<String>,
    pub arithmetic: bool,
    trailing: bool,
}

impl ParseError {
    fn syntax(index: usize) -> Self {
        Self {
            index,
            cause: None,
            arithmetic: false,
            trailing: false,
        }
    }
    fn trailing(index: usize) -> Self {
        Self {
            index,
            cause: None,
            arithmetic: false,
            trailing: true,
        }
    }
    fn invalid(cause: impl Into<String>) -> Self {
        Self {
            index: 0,
            cause: Some(cause.into()),
            arithmetic: false,
            trailing: false,
        }
    }

    fn overflow() -> Self {
        Self {
            arithmetic: true,
            ..Self::invalid("long overflow")
        }
    }

    pub fn message(&self, text: &[u16]) -> Vec<u16> {
        let mut message: Vec<_> = "Text '".encode_utf16().collect();
        message.extend(text.iter().take(64));
        if text.len() > 64 {
            message.extend("...".encode_utf16());
        }
        message.extend("' could not be parsed".encode_utf16());
        if let Some(cause) = &self.cause {
            message.extend(": ".encode_utf16().chain(cause.encode_utf16()));
        } else if self.trailing {
            message.extend(format!(", unparsed text found at index {}", self.index).encode_utf16());
        } else {
            message.extend(format!(" at index {}", self.index).encode_utf16());
        }
        message
    }
}

pub fn parse(
    text: &[u16],
    mode: i32,
    release: i32,
) -> Result<(DateTime, Option<String>), ParseError> {
    parse_with_resolver(
        text,
        mode,
        release,
        if mode == RFC_1123 {
            Resolver::Smart
        } else {
            Resolver::Strict
        },
        0,
    )
}

pub fn parse_with_resolver(
    text: &[u16],
    mode: i32,
    release: i32,
    resolver: Resolver,
    calendar: i32,
) -> Result<(DateTime, Option<String>), ParseError> {
    let parsed = iso_parts(text, mode, release, resolver, calendar)?;
    let IsoParts {
        local_seconds,
        nanos,
        offset,
        zone,
        ..
    } = parsed;
    if matches!(mode, ISO_TIME | LOCAL_DATE_TIME_PARSE) {
        return Ok((
            DateTime {
                seconds: local_seconds,
                nanos,
                offset: 0,
            },
            None,
        ));
    }
    let offset = offset.ok_or_else(|| {
        let unresolved = DateTime { seconds: local_seconds, nanos, offset: 0 };
        let text = unresolved.format(if mode == ISO_DATE { ISO_DATE } else { TO_STRING }, None).unwrap();
        ParseError::invalid(format!(
            "Unable to obtain ZonedDateTime from TemporalAccessor: {{}},ISO resolved to {} of type java.time.format.Parsed",
            text.trim_end_matches('Z'),
        ))
    })?;
    let bracket_fixed = zone.as_ref().and_then(|zone| {
        (zone.id.starts_with(['+', '-']) || zone.id == "Z")
            .then_some(zone.fixed)
            .flatten()
    });
    let instant_offset = if release == 8 {
        bracket_fixed.unwrap_or(offset)
    } else {
        offset
    };
    let seconds = local_seconds - i64::from(instant_offset);
    let resolved_offset = zone.as_ref().map_or(offset, |zone| zone.offset(seconds));
    let region = zone
        .filter(|zone| !zone.id.starts_with(['+', '-']) && zone.id != "Z")
        .map(|zone| zone.id);
    let value = DateTime {
        seconds,
        nanos,
        offset: resolved_offset,
    };
    super::local_date::execute(
        release,
        super::local_date::OF_EPOCH_DAY,
        value.local().0,
        0,
        0,
    )
    .map_err(|error| ParseError::invalid(error.message))?;
    Ok((value, region))
}

pub fn parse_temporal(
    text: &[u16],
    mode: i32,
    release: i32,
    override_zone: Option<&str>,
    resolver: Resolver,
    calendar: i32,
) -> Result<pattern::Resolved, ParseError> {
    let parts = iso_parts(text, mode, release, resolver, calendar)?;
    Ok(pattern::Resolved::from_iso(
        parts,
        mode,
        release,
        override_zone,
        calendar,
    ))
}

pub const TEXT_STYLES: &[&str] = &[
    "FULL",
    "FULL_STANDALONE",
    "SHORT",
    "SHORT_STANDALONE",
    "NARROW",
    "NARROW_STANDALONE",
];
pub const TEXT_ERA: i32 = 0;
pub const TEXT_MONTH: i32 = 1;
pub const TEXT_DAY: i32 = 2;
pub const TEXT_ISO: i32 = 3;
pub const TEXT_CHRONO_FIELD: i32 = 12;
pub const TEXT_HIJRAH_CALENDAR: i32 = 11;
pub const TEXT_JAPANESE: i32 = 4;
pub const TEXT_MINGUO: i32 = 5;
pub const TEXT_THAI: i32 = 6;
pub const TEXT_HIJRAH: i32 = 7;
pub const TEXT_MINGUO_CALENDAR: i32 = 8;
pub const TEXT_THAI_CALENDAR: i32 = 9;
pub const TEXT_JAPANESE_CALENDAR: i32 = 10;
pub const FORMAT_STYLES: &[&str] = &["FULL", "LONG", "MEDIUM", "SHORT"];
pub const SIGN_STYLES: &[&str] = &["NORMAL", "ALWAYS", "NEVER", "NOT_NEGATIVE", "EXCEEDS_PAD"];
pub const QUARTER_TEXT: i32 = -1;
pub const SIGNED_VALUE: i32 = 5;
pub const RESOLVERS: &[&str] = &["STRICT", "SMART", "LENIENT"];
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Resolver {
    Strict,
    Smart,
    Lenient,
}

impl Resolver {
    pub fn from_ordinal(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Strict,
            1 => Self::Smart,
            2 => Self::Lenient,
            _ => return None,
        })
    }

    fn date(self, year: i64, month: i64, day: i64) -> Result<i64, ParseError> {
        if self == Self::Lenient {
            range("Year", year, -MAX_YEAR, MAX_YEAR)?;
            let month = i128::from(month) - 1;
            let adjusted = i128::from(year) + month.div_euclid(12);
            if adjusted.abs() > i128::from(MAX_YEAR) {
                return Err(ParseError::invalid("Invalid year"));
            }
            let start = epoch_day(adjusted as i64, month.rem_euclid(12) as u32 + 1, 1);
            let epoch = i64::try_from(i128::from(start) + i128::from(day) - 1)
                .map_err(|_| ParseError::overflow())?;
            range(
                "EpochDay",
                epoch,
                epoch_day(-MAX_YEAR, 1, 1),
                epoch_day(MAX_YEAR, 12, 31),
            )?;
            return Ok(epoch);
        }
        range("Year", year, -MAX_YEAR, MAX_YEAR)?;
        range("MonthOfYear", month, 1, 12)?;
        let month = month as u32;
        range("DayOfMonth", day, 1, 31)?;
        let limit = month_length(year, month);
        let mut day = day as u32;
        if day > limit && self == Self::Strict {
            if month == 2 && day == 29 {
                return Err(ParseError::invalid(format!(
                    "Invalid date 'February 29' as '{year}' is not a leap year"
                )));
            }
            return Err(ParseError::invalid(format!(
                "Invalid date '{} {day}'",
                month_name(month)
            )));
        }
        day = day.min(limit);

        Ok(epoch_day(year, month, day))
    }

    fn seconds(self, hour: i64, minute: i64, second: i64, nanos: i32) -> Result<i64, ParseError> {
        if self != Self::Lenient {
            if !(self == Self::Smart && hour == 24 && minute == 0 && second == 0 && nanos == 0) {
                range("HourOfDay", hour, 0, 23)?;
            }
            range("MinuteOfHour", minute, 0, 59)?;
            range("SecondOfMinute", second, 0, 59)?;
        }
        i64::try_from(i128::from(hour) * 3600 + i128::from(minute) * 60 + i128::from(second))
            .map_err(|_| ParseError::overflow())
    }
}

struct IsoParts {
    week_date: Option<(i64, i64, i64)>,
    raw: Option<Box<[(super::chrono::Field, i64)]>>,
    local_seconds: i64,
    nanos: i32,
    offset: Option<i32>,
    zone: Option<Zone>,
}

fn iso_parts(
    text: &[u16],
    mode: i32,
    release: i32,
    resolver: Resolver,
    calendar: i32,
) -> Result<IsoParts, ParseError> {
    iso_prefix(text, mode, release, resolver, calendar, None)
}

/// Parse a message argument, leaving the delimiter for MessageFormat.
pub fn parse_temporal_prefix(
    text: &[u16],
    mode: i32,
    release: i32,
) -> Result<(Option<pattern::Resolved>, usize), ParseError> {
    let resolver = if mode == RFC_1123 {
        Resolver::Smart
    } else {
        Resolver::Strict
    };
    // DateTimeFormatter.toFormat advances ParsePosition on syntactic
    // success even if resolving the fields subsequently fails.
    let mut length = 0;
    match iso_prefix(text, mode, release, resolver, 0, Some(&mut length)) {
        Ok(parts) => Ok((
            Some(pattern::Resolved::from_iso(parts, mode, release, None, 0)),
            length,
        )),
        Err(_) if length > 0 => Ok((None, length)),
        Err(error) => Err(error),
    }
}

fn iso_prefix(
    text: &[u16],
    mode: i32,
    release: i32,
    resolver: Resolver,
    calendar: i32,
    position: Option<&mut usize>,
) -> Result<IsoParts, ParseError> {
    let mut invalid_date = None;
    let mut week_date = None;
    let mut ordinal_date = None;
    let mut p = Parser { text, position: 0 };
    let rfc = mode == RFC_1123;
    let (year, month, day, weekday) = if rfc {
        let weekday = p.text_value(&WEEKDAYS).and_then(|weekday| {
            if p.take(b',') && p.take(b' ') {
                Some(weekday + 1)
            } else {
                None
            }
        });
        if weekday.is_none() {
            p.position = 0;
        }
        let day = p.rfc_day(resolver == Resolver::Strict)?;
        p.expect(b' ')?;
        let month = p
            .text_value(&MONTHS)
            .ok_or_else(|| ParseError::syntax(p.position))?
            + 1;
        p.expect(b' ')?;
        let year = p.rfc_year(resolver == Resolver::Strict)?;
        p.expect(b' ')?;
        (year, i64::from(month), day, weekday)
    } else if mode == BASIC_ISO_DATE {
        (p.number(4, 4)?, p.number(2, 2)?, p.number(2, 2)?, None)
    } else if matches!(mode, ISO_ORDINAL_DATE | ISO_WEEK_DATE) {
        let year = p.year()?;
        p.expect(b'-')?;
        let epoch = if mode == ISO_ORDINAL_DATE {
            let ordinal = p.number(3, 3)?;
            let epoch = epoch_day(year, 1, 1) + ordinal - 1;
            if calendar != 0 {
                ordinal_date = Some((year, ordinal));
            } else if civil_date(epoch).0 != year {
                invalid_date = Some("Invalid day of year");
            }
            epoch
        } else {
            p.expect(b'W')?;
            let week = p.number(2, 2)?;
            p.expect(b'-')?;
            let weekday = p.number(1, 1)?;
            week_date = Some((year, week, weekday));
            let jan4 = epoch_day(year, 1, 4);
            let monday = jan4 - (jan4 + 3).rem_euclid(7) + (week - 1) * 7;
            if !(1..=7).contains(&weekday) || civil_date(monday + 3).0 != year {
                invalid_date = Some("Invalid ISO week date");
            }
            monday + weekday - 1
        };
        let (year, month, day) = civil_date(epoch);
        (year, i64::from(month), i64::from(day), None)
    } else if time_only(mode) {
        (1970, 1, 1, None)
    } else {
        let year = p.year()?;
        p.expect(b'-')?;
        let month = p.number(2, 2)?;
        p.expect(b'-')?;
        let day = p.number(2, 2)?;
        if !date_only(mode) {
            p.expect(b'T')?;
        }
        (year, month, day, None)
    };
    let time_start = p.position;
    let (hour, minute, second, nanos) = if date_only(mode) {
        (0, 0, 0, 0)
    } else {
        p.time(rfc, resolver == Resolver::Strict)?
    };
    let time_end = p.position;
    if rfc {
        p.expect(b' ')?;
    }
    let local_only = matches!(mode, ISO_TIME | LOCAL_DATE_TIME_PARSE);
    let offset = if mode == BASIC_ISO_DATE {
        if p.take(b'Z') {
            Some(0)
        } else if matches!(p.current(), Some(43 | 45)) {
            let start = p.position;
            p.offset(true, false).map_err(|_| p.position = start).ok()
        } else {
            None
        }
    } else if optional_offset(mode) {
        p.optional_offset()
    } else if local_only || mode == ISO_LOCAL || mode == ISO_DATE {
        None
    } else {
        Some(p.offset(
            rfc,
            matches!(mode, ISO_OFFSET_TIME | ISO_OFFSET_DATE) || release == 8,
        )?)
    };
    let zone = if matches!(mode, ISO_ZONED | ISO_OPTIONAL_DATE_TIME)
        && offset.is_some()
        && p.current() == Some(u16::from(b'['))
    {
        let start = p.position;
        let parsed = p.text[start + 1..]
            .iter()
            .position(|&unit| unit == u16::from(b']'))
            .and_then(|end| {
                let name = String::from_utf16(&p.text[start + 1..start + 1 + end]).ok()?;
                Some((start + end + 2, zone(&name, false).ok()?))
            });
        if let Some((end, z)) = parsed {
            p.position = end;
            Some(z)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(position) = position {
        *position = p.position;
    } else if p.position != text.len() {
        return Err(ParseError::trailing(p.position));
    }
    if calendar != pattern::APPLICATION && let Some(message) = invalid_date {
        return Err(ParseError::invalid(message));
    }
    if calendar == pattern::APPLICATION {
        use super::chrono::Field::*;
        let mut raw = Vec::new();
        if !time_only(mode) {
            if let Some((_, _, dow)) = week_date {
                raw.push((DayOfWeek, dow));
            } else if let Some((y, n)) = ordinal_date {
                raw.extend([(Year, y), (DayOfYear, n)]);
            } else {
                raw.extend([(Year, year), (MonthOfYear, month), (DayOfMonth, day)]);
            }
            if let Some(d) = weekday {
                raw.push((DayOfWeek, i64::from(d)));
            }
        }
        if !date_only(mode) {
            raw.extend([(HourOfDay, hour), (MinuteOfHour, minute)]);
            let clock = &text[time_start..time_end];
            if clock.iter().filter(|&&v| v == u16::from(b':')).count() > 1 {
                raw.push((SecondOfMinute, second));
            }
            if clock.contains(&u16::from(b'.')) {
                raw.push((NanoOfSecond, i64::from(nanos)));
            }
        }
        if let Some(o) = offset {
            raw.push((OffsetSeconds, i64::from(o)));
        }
        return Ok(IsoParts {
            week_date,
            raw: Some(raw.into_boxed_slice()),
            zone,
            offset: None,
            nanos: 0,
            local_seconds: 0,
        });
    }
    let epoch = if calendar == 0 || time_only(mode) || mode == ISO_WEEK_DATE {
        resolver.date(year, month, day)?
    } else {
        pattern::calendar_date::numeric(
            calendar,
            release,
            resolver,
            year,
            month,
            day,
            ordinal_date,
        )?
    };
    let (year, month, day) = civil_date(epoch);
    let seconds = resolver.seconds(hour, minute, second, nanos)?;
    if let Some(weekday) = weekday {
        let actual = (epoch + 3).rem_euclid(7) + 1;
        if actual != i64::from(weekday) {
            return Err(ParseError::invalid(format!(
                "Conflict found: Field DayOfWeek {actual} differs from DayOfWeek {weekday} derived from {}",
                date_text(year, month, day),
            )));
        }
    }
    let local_seconds = epoch * DAY_SECONDS + seconds;
    if offset.is_some_and(|offset| offset.abs() > MAX_OFFSET) {
        return Err(ParseError::invalid(
            "Zone offset not in valid range: -18:00 to +18:00",
        ));
    }
    Ok(IsoParts {
        week_date: None,
        raw: None,
        local_seconds,
        nanos,
        offset,
        zone,
    })
}

fn month_name(month: u32) -> &'static str {
    [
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
    ][month as usize - 1]
}

fn range(name: &str, value: i64, min: i64, max: i64) -> Result<(), ParseError> {
    if (min..=max).contains(&value) {
        Ok(())
    } else if name == "DayOfMonth" {
        Err(ParseError::invalid(format!(
            "Invalid value for {name} (valid values 1 - 28/31): {value}"
        )))
    } else {
        Err(ParseError::invalid(format!(
            "Invalid value for {name} (valid values {min} - {max}): {value}"
        )))
    }
}

struct Parser<'a> {
    text: &'a [u16],
    position: usize,
}

impl Parser<'_> {
    // RFC_1123_DATE_TIME accepts variable widths by default. When strict
    // resolution is requested, enforce its documented numeric widths.
    fn rfc_day(&mut self, strict: bool) -> Result<i64, ParseError> {
        self.number(1, if strict { 2 } else { 9 })
    }

    fn rfc_year(&mut self, strict: bool) -> Result<i64, ParseError> {
        if strict { self.number(4, 4) } else { self.number(1, 9) }
    }

    fn time(&mut self, rfc: bool, strict: bool) -> Result<(i64, i64, i64, i32), ParseError> {
        let (min, max) = if rfc && !strict { (1, 9) } else { (2, 2) };
        let hour = self.number(min, max)?;
        self.expect(b':')?;
        let minute = self.number(min, max)?;
        let mut second = 0;
        let mut nanos = 0;
        let optional_start = self.position;
        if self.take(b':') {
            if let Ok(parsed) = self.number(min, max) {
                second = parsed;
                if !rfc && self.take(b'.') {
                    for factor in [
                        100_000_000,
                        10_000_000,
                        1_000_000,
                        100_000,
                        10_000,
                        1_000,
                        100,
                        10,
                        1,
                    ] {
                        let Some(digit) = self.digit() else { break };
                        nanos += digit * factor;
                    }
                }
            } else {
                self.position = optional_start;
            }
        }
        Ok((hour, minute, second, nanos))
    }

    fn current(&self) -> Option<u16> {
        self.text.get(self.position).copied()
    }

    fn take(&mut self, ascii: u8) -> bool {
        let matches = self
            .current()
            .and_then(|unit| u8::try_from(unit).ok())
            .is_some_and(|value| value.eq_ignore_ascii_case(&ascii));
        if matches {
            self.position += 1;
        }
        matches
    }

    fn expect(&mut self, ascii: u8) -> Result<(), ParseError> {
        if self.take(ascii) {
            Ok(())
        } else {
            Err(ParseError::syntax(self.position))
        }
    }

    fn digit(&mut self) -> Option<i32> {
        let digit = self
            .current()?
            .checked_sub(u16::from(b'0'))
            .filter(|&digit| digit < 10)?;
        self.position += 1;
        Some(i32::from(digit))
    }

    fn number(&mut self, min: usize, max: usize) -> Result<i64, ParseError> {
        let start = self.position;
        let mut number = 0;
        for _ in 0..max {
            let Some(digit) = self.digit() else { break };
            number = number * 10 + i64::from(digit);
        }
        if self.position - start >= min {
            Ok(number)
        } else {
            self.position = start;
            Err(ParseError::syntax(start))
        }
    }

    fn year(&mut self) -> Result<i64, ParseError> {
        let start = self.position;
        let negative = self.take(b'-');
        let positive = !negative && self.take(b'+');
        let digits = self.position;
        let value = self.number(4, 10)?;
        let count = self.position - digits;
        if (positive && count <= 4)
            || (!positive && !negative && count > 4)
            || (negative && value == 0)
        {
            return Err(ParseError::syntax(start));
        }
        Ok(if negative { -value } else { value })
    }

    fn text_value(&mut self, values: &[&str]) -> Option<i32> {
        let start = self.position;
        for (index, value) in values.iter().enumerate() {
            if value.bytes().all(|byte| self.take(byte)) {
                return Some(index as i32);
            }
            self.position = start;
        }
        None
    }

    fn optional_offset(&mut self) -> Option<i32> {
        let start = self.position;
        self.offset(false, true)
            .map_err(|_| self.position = start)
            .ok()
    }

    fn offset(&mut self, rfc: bool, require_minutes: bool) -> Result<i32, ParseError> {
        let start = self.position;
        if self
            .text_value(if rfc { &["GMT"] } else { &["Z"] })
            .is_some()
        {
            return Ok(0);
        }
        let sign = if self.take(b'+') {
            1
        } else if self.take(b'-') {
            -1
        } else {
            return Err(ParseError::syntax(start));
        };
        let hour = self.number(2, 2).map_err(|_| ParseError::syntax(start))?;
        let minute = self.offset_part(rfc);
        if require_minutes && minute.is_none() {
            return Err(ParseError::syntax(start));
        }
        let second = minute.and_then(|_| self.offset_part(rfc));
        Ok(sign * (hour as i32 * 3_600 + minute.unwrap_or(0) * 60 + second.unwrap_or(0)))
    }

    fn offset_part(&mut self, compact: bool) -> Option<i32> {
        let start = self.position;
        if !compact && !self.take(b':') {
            return None;
        }
        let value = self.number(2, 2).ok().filter(|&value| value < 60);
        if value.is_none() {
            self.position = start;
        }
        value.map(|value| value as i32)
    }
}
