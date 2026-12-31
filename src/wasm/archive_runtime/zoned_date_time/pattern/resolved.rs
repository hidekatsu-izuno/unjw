//! The date, time, and unresolved fields exposed by a formatter's parse result.

use super::{super::super::chrono, *};
use chrono::{ABSENT, Field, NANOS_PER_SECOND};

// An unresolved localized week belongs to a specific WeekFields definition.
// Keep its extra storage off the common path for complete dates.
#[derive(Clone, Default)]
pub struct Remaining {
    iso_week: Option<(i64, i64)>,
    pub(super) quarter: Option<i64>,
    pub(super) chrono: Vec<(Field, i64)>,
    pub(super) week: Option<Box<localized_week::Input>>,
}

impl Remaining {
    pub fn is_empty(&self) -> bool {
        self.iso_week.is_none() && self.chrono.is_empty() && self.week.is_none() && self.quarter.is_none()
    }
}

#[derive(Clone)]
pub struct Resolved {
    // An explicit ISO ID (zero) must override a non-ISO formatter.
    pub parsed_chronology: Option<i32>,
    pub leap_second: bool,
    pub excess_days: i32,
    reduced: [bool; 2],
    calendar: i32,
    pub date: Option<i64>,
    pub time: Option<i64>,
    pub instant: Option<i64>,
    pub offset: Option<i32>,
    pub(super) zone: Option<Zone>,
    later_offset: bool,
    remaining: Remaining,
    custom: Vec<(usize, i64, usize)>,
}

impl Resolved {
    pub fn from_instant(instant: crate::wasm::archive_runtime::instant::Instant) -> Self {
        let nanos = i64::from(instant.nanos);
        Self {
            parsed_chronology: None,
            leap_second: false,
            excess_days: 0,
            reduced: [false; 2],
            calendar: 0,
            date: None,
            time: None,
            instant: Some(instant.seconds),
            offset: None,
            zone: None,
            later_offset: false,
            custom: Vec::new(),
            remaining: Remaining {
                iso_week: None,
                quarter: None,
                week: None,
                chrono: vec![
                    (Field::NanoOfSecond, nanos),
                    (Field::MicroOfSecond, nanos / 1000),
                    (Field::MilliOfSecond, nanos / 1_000_000),
                ],
            },
        }
    }

    pub(super) fn fixed_local(day: i64, time: Option<i64>) -> Self {
        Self {
            parsed_chronology: None,
            leap_second: false,
            excess_days: 0,
            reduced: [false; 2],
            calendar: 0,
            date: Some(day),
            time,
            instant: None,
            offset: None,
            zone: None,
            later_offset: false,
            custom: Vec::new(),
            remaining: Remaining::default(),
        }
    }

    pub(in crate::wasm::archive_runtime::zoned_date_time) fn from_iso(
        parsed: IsoParts,
        mode: i32,
        release: i32,
        override_zone: Option<&str>,
        calendar: i32,
    ) -> Self {
        if let Some(raw) = parsed.raw {
            let mut result = Parsed {
                zone: parsed.zone,
                remaining: raw.into_vec(),
                ..Parsed::default()
            }
            .application_fields(override_zone);
            result.remaining.iso_week = parsed.week_date.map(|(year, week, _)| (year, week));
            return result;
        }
        let date = (!time_only(mode)).then_some(parsed.local_seconds.div_euclid(DAY_SECONDS));
        let time = (!date_only(mode)).then_some(
            parsed.local_seconds.rem_euclid(DAY_SECONDS) * NANOS_PER_SECOND
                + i64::from(parsed.nanos),
        );
        let zone = parsed
            .zone
            .or_else(|| override_zone.and_then(|id| zone(id, false).ok()));
        let mut value = Self {
            parsed_chronology: None,
            leap_second: false,
            excess_days: 0,
            reduced: [false; 2],
            calendar,
            date,
            time,
            zone,
            later_offset: false,
            instant: None,
            offset: parsed.offset,
            custom: Vec::new(),
            remaining: Remaining::default(),
        };
        value.resolve_instant(release);
        value
    }

    // Return the resolved components together. Formatting a Parsed value
    // needs neither a temporary guest date nor a separate call per field.
    pub fn render_parts(&self) -> (i64, i32, i32, i32) {
        let offset = self.offset.unwrap_or_default();
        let time = self.time.unwrap_or_default();
        let seconds = self.date.unwrap_or_default() * DAY_SECONDS + time / NANOS_PER_SECOND
            - i64::from(offset);
        let mut flags = self.calendar;
        if self.date.is_some() {
            flags |= DATE;
        }
        if self.time.is_some() {
            flags |= TIME;
        }
        if self.offset.is_some() {
            flags |= OFFSET;
        }
        if self.zone.is_some() {
            flags |= ZONE;
        }
        if let Some(instant) = self.instant
            && self.date.is_none()
        {
            let nanos = remaining_value(&self.remaining.chrono, Field::NanoOfSecond).unwrap_or(0);
            return (instant, nanos as i32, offset, flags | INSTANT);
        }
        (seconds, (time % NANOS_PER_SECOND) as i32, offset, flags)
    }

    // Preset formatters do not have a list of pattern parts. Identify the
    // first required field in print order, just as a compiled pattern does.
    pub fn missing_date_field(&self, style: i32) -> Option<&'static str> {
        if self.date.is_some() || time_only(style) {
            return None;
        }
        use Field::*;
        let keys: &[Field] = match style {
            ISO_ORDINAL_DATE => &[Year, DayOfYear],
            ISO_WEEK_DATE => return Some("WeekBasedYear"),
            RFC_1123 => &[DayOfMonth, MonthOfYear, Year],
            _ => &[Year, MonthOfYear, DayOfMonth],
        };
        keys.iter()
            .find(|&&f| remaining_value(&self.remaining.chrono, f).is_none())
            .map(|f| f.label())
    }

    // Parsed.fieldValues contains the unresolved fields as well as any
    // resolved offset and instant. The date and time are printed separately.
    pub fn diagnostic_fields(&self) -> String {
        let mut fields = self
            .remaining
            .chrono
            .iter()
            .map(|(f, v)| format!("{}={v}", f.label()))
            .collect::<Vec<_>>();
        if let Some(offset) = self.offset
            && remaining_value(&self.remaining.chrono, Field::OffsetSeconds).is_none()
        {
            fields.push(format!("OffsetSeconds={offset}"));
        }
        if let Some(instant) = self.instant
            && remaining_value(&self.remaining.chrono, Field::InstantSeconds).is_none()
        {
            fields.push(format!("InstantSeconds={instant}"));
        }
        if let Some(quarter) = self.remaining.quarter {
            fields.push(format!("QuarterOfYear={quarter}"));
        }
        if let Some((year, week)) = self.remaining.iso_week {
            fields.push(format!("WeekBasedYear={year}"));
            fields.push(format!("WeekOfWeekBasedYear={week}"));
        }
        format!("{{{}}}", fields.join(", "))
    }

    // A chronology override requires an epoch day when any date field is present.
    pub fn override_error(&self, available: i32) -> Option<String> {
        let target = available & CALENDAR;
        if target == self.calendar
            || self.date.is_some()
            || !self
                .remaining
                .chrono
                .iter()
                .any(|&(f, _)| calendar_date::is_date(f))
        {
            return None;
        }
        let name = |calendar| match calendar {
            HIJRAH => hijrah::ID,
            JAPANESE => "Japanese",
            MINGUO => "Minguo",
            THAI => "ThaiBuddhist",
            _ => "ISO",
        };
        let mut detail = format!("{},{}", self.diagnostic_fields(), name(self.calendar));
        if let Some(zone) = self.zone_id() {
            detail.push(',');
            detail.push_str(zone);
        }
        if let Some(time) = self.time {
            let clock = DateTime {
                seconds: time / NANOS_PER_SECOND,
                nanos: (time % NANOS_PER_SECOND) as i32,
                offset: 0,
            };
            detail.push_str(" resolved to ");
            detail.push_str(&clock.format(LOCAL_TIME_TEXT, None).ok()?);
        }
        Some(format!(
            "Unable to apply override chronology '{}' because the temporal object being formatted contains date fields but does not represent a whole date: {detail}",
            name(target)
        ))
    }

    pub fn zone_id(&self) -> Option<&str> {
        self.zone.as_ref().map(|zone| zone.id.as_str())
    }

    // Only unresolved fields participate in the mutable map passed to
    // TemporalField.resolve. Resolved dates and times remain on the accessor.
    pub fn provider_weeks(&self) -> Option<[(Option<i64>, bool); 5]> {
        if self.calendar != APPLICATION {
            return None;
        }
        Some(self.remaining.week.as_ref()?.raw())
    }

    pub fn remaining_fields(&self) -> &[(Field, i64)] {
        &self.remaining.chrono
    }

    pub fn reduced_year(&self, field: Field) -> bool {
        match field {
            Field::Year => self.reduced[0],
            Field::YearOfEra => self.reduced[1],
            _ => false,
        }
    }

    pub fn render_fields(&self) -> &Remaining {
        &self.remaining
    }

    pub(super) fn retain_iso_week(&mut self) {
        if let Some(week) = self.remaining.week.take() {
            let [day, _, _, number, year] = week.raw();
            self.remaining.iso_week = year.0.zip(number.0);
            if let Some(day) = day.0 {
                self.remaining.chrono.push((Field::DayOfWeek, day));
            }
        }
    }

    pub fn parsed_iso_week(&self) -> Option<(i64, i64)> {
        self.remaining.iso_week
    }

    pub fn parsed_quarter(&self) -> Option<i64> {
        self.remaining.quarter
    }

    pub fn week_value(&self, key: i32) -> Option<i64> {
        let field = week::Field::at(key & 7)?;
        let rule = week::Rule::new((key >> 3) & 7, (key >> 6) & 7)?;
        if let Some(day) = self.date {
            return rule.calendar_value(localized_week::kind(self.calendar), field, day);
        }
        if key & week::DISTINCT_ISO != 0 {
            return None;
        }
        self.remaining.week.as_ref()?.value(rule, field)
    }

    pub fn resolve_changes(
        &self,
        fields: &[i64],
        release: i32,
        resolver: Resolver,
    ) -> Result<Self, ParseError> {
        let mut pending = Parsed {
            parsed_chronology: self.parsed_chronology,
            leap_second: self.leap_second,
            quarter: self.remaining.quarter,
            // Provider weeks are resolved as canonical WeekFields keys in
            // the guest. Replaying them here would apply ISO arithmetic.
            week: if self.calendar == APPLICATION {
                None
            } else {
                self.remaining.week.as_deref().cloned()
            },
            calendar: self.calendar,
            zone: self.zone.clone(),
            later_offset: self.later_offset,
            offset: self.get(Field::OffsetSeconds, release),
            ..Parsed::default()
        };
        if let Some(epoch) = self.date {
            pending.capture(Field::EpochDay, epoch, 0)?;
        }
        if let Some(nanos) = self.time {
            pending.capture(Field::NanoOfDay, nanos, 0)?;
        }
        let (fields, weeks) = fields.split_at(fields.len().min(Field::NAMES.len() * 2));
        for (i, entry) in fields.chunks_exact(2).enumerate() {
            if entry[0] != 0 {
                let field =
                    Field::at(i as i32).ok_or_else(|| ParseError::invalid("Invalid field"))?;
                pending.capture(field, entry[1], 0)?;
            }
        }
        let mut result = pending.resolve(None, release, resolver)?;
        if weeks.len() == 10
            && let Some(input) = &self.remaining.week
        {
            result.remaining.week = input.remaining(weeks);
        }
        Ok(result)
    }

    pub fn custom_value(&self, slot: usize) -> Option<(i64, usize)> {
        self.custom
            .binary_search_by_key(&slot, |entry| entry.0)
            .ok()
            .map(|i| (self.custom[i].1, self.custom[i].2))
    }

    pub fn with_resolved_fields(
        &self,
        date: i64,
        time: i64,
        region: Option<&str>,
        release: i32,
    ) -> Option<Self> {
        use crate::wasm::archive_runtime::local_date::{MAX_DAY, MIN_DAY};

        // A user-defined ChronoLocalDate can supply arbitrary longs. Check the
        // clock and epoch day before resolve_instant converts them to seconds.
        if (date != ABSENT && !(MIN_DAY..=MAX_DAY).contains(&date))
            || (time != ABSENT && !(0..chrono::NANOS_PER_DAY).contains(&time))
        {
            return None;
        }
        let mut result = self.clone();
        if let Some(id) = region {
            if self.zone_id().is_some_and(|old| old != id) {
                return None;
            }
            result.zone = Some(zone(id, false).ok()?);
        }
        for (slot, value) in [(&mut result.date, date), (&mut result.time, time)] {
            if value != ABSENT {
                if slot.is_some_and(|old| old != value) {
                    return None;
                }
                *slot = Some(value);
            }
        }
        result.resolve_instant(release);
        Some(result)
    }

    pub fn get(&self, field: Field, release: i32) -> Option<i64> {
        match field {
            Field::InstantSeconds => self.instant.or_else(|| remaining_value(&self.remaining.chrono, field)),
            Field::OffsetSeconds => remaining_value(&self.remaining.chrono, field)
                .or_else(|| self.offset.map(i64::from)),
            _ => self
                .remaining
                .chrono
                .iter()
                .find_map(|&(candidate, value)| (candidate == field).then_some(value))
                .or_else(|| {
                    if self.calendar != 0 && calendar_date::is_date(field) {
                        return calendar_date::get(self.calendar, release, self.date?, field);
                    }
                    chrono::execute(
                        release,
                        chrono::FIELD_GET,
                        field as i32,
                        [
                            self.date.unwrap_or(ABSENT),
                            self.time.unwrap_or(ABSENT),
                            0,
                            0,
                        ],
                    )
                    .ok()
                    .map(|result| result[0])
                }),
        }
    }

    pub(super) fn local_seconds(&self) -> Option<i64> {
        Some(self.date? * DAY_SECONDS + self.time? / NANOS_PER_SECOND)
    }

    fn resolve_instant(&mut self, release: i32) {
        if let Some(local) = self.local_seconds() {
            let zone_offset = self.zone.as_ref().map(|zone| {
                let (kind, before, after) = zone.local_offsets(local);
                if kind == LOCAL_FOLD && self.later_offset { after } else { before }
            });
            let offset = if release == 8 {
                zone_offset.or(self.offset)
            } else {
                self.offset.or(zone_offset)
            };
            self.instant = offset.map(|offset| local - i64::from(offset));
        }
    }
}

impl Parsed {
    // Keep the field names as written. In particular a provider may use
    // YearOfEra without Era, a 13th month, or a non-Gregorian ordinal.
    pub(super) fn application_fields(mut self, override_zone: Option<&str>) -> Resolved {
        use Field::*;
        self.remaining.extend(
            [
                (Year, self.year),
                (YearOfEra, self.year_of_era),
                (Era, self.era),
                (MonthOfYear, self.month),
                (DayOfMonth, self.day),
                (DayOfYear, self.ordinal),
                (DayOfWeek, self.weekday),
                (HourOfDay, self.hour),
                (ClockHourOfDay, self.clock_hour_day),
                (ClockHourOfAmPm, self.clock_hour_half),
                (HourOfAmPm, self.hour_half),
                (AmPmOfDay, self.am_pm),
                (MinuteOfHour, self.minute),
                (SecondOfMinute, self.second),
                (NanoOfSecond, self.nanos),
                (OffsetSeconds, self.offset),
            ]
            .into_iter()
            .filter_map(|(f, v)| Some((f, v?))),
        );
        Resolved {
            parsed_chronology: self.parsed_chronology,
            leap_second: self.leap_second,
            excess_days: 0,
            reduced: self.reduced,
            calendar: APPLICATION,
            date: None,
            time: None,
            instant: None,
            offset: None,
            later_offset: self.later_offset,
            zone: self
                .zone
                .or_else(|| override_zone.and_then(|id| zone(id, false).ok())),
            remaining: Remaining {
                iso_week: None,
                quarter: self.quarter,
                chrono: self.remaining,
                week: self.week.map(Box::new),
            },
            custom: self.custom,
        }
    }

    // Resolve a parsed instant in the selected zone before merging the
    // remaining date and time fields. Keeping the instant's actual offset
    // distinguishes the two occurrences of a local time during a DST fold.
    fn resolve_instant_fields(&mut self) -> Result<(), ParseError> {
        use crate::wasm::archive_runtime::instant::{MAX_SECOND, MIN_SECOND};
        let Some(instant) = self.unresolved(Field::InstantSeconds) else {
            return Ok(());
        };
        if self.zone.is_none() && self.offset.is_none() {
            return Ok(());
        }
        if !(MIN_SECOND..=MAX_SECOND).contains(&instant) {
            return Err(ParseError::invalid("Instant exceeds minimum or maximum instant"));
        }
        let offset = match &self.zone {
            Some(zone) => zone.offset(instant),
            None => self.offset.unwrap() as i32,
        };
        if !(-MAX_OFFSET..=MAX_OFFSET).contains(&offset) {
            return Err(ParseError::invalid("Zone offset not in valid range: -18:00 to +18:00"));
        }
        let local = instant + i64::from(offset);
        for (field, value) in [
            (Field::EpochDay, local.div_euclid(DAY_SECONDS)),
            (Field::SecondOfDay, local.rem_euclid(DAY_SECONDS)),
        ] {
            self.capture(field, value, 0).map_err(|_| {
                ParseError::invalid(format!(
                    "Conflict found: {} differs from value derived from InstantSeconds",
                    field.label()
                ))
            })?;
        }
        set_hour(&mut self.offset, i64::from(offset), "OffsetSeconds", "InstantSeconds")
    }

    pub(super) fn resolve(
        mut self,
        override_zone: Option<&str>,
        release: i32,
        resolver: Resolver,
    ) -> Result<Resolved, ParseError> {
        if self.zone.is_none() {
            self.zone = override_zone.and_then(|id| zone(id, false).ok());
        }
        self.resolve_instant_fields()?;
        // The default midpoint for AM/PM is only valid without other time fields.
        self.resolve_time_fields(release, resolver)?;
        self.resolve_fraction(resolver)?;
        self.resolve_clock(release, resolver)?;
        self.resolve_period(resolver)?;
        let mut week = self.week.take();
        if let Some(input) = &mut week {
            input.prepare(&mut self)?;
        }
        let mut date = if self.calendar == APPLICATION {
            // The provider has already consumed the fields it resolved.
            // Do not run the ISO resolver on any partial date it left behind.
            self.calendar = 0;
            self.unresolved(Field::EpochDay)
        } else if self.calendar == 0 {
            self.date(resolver)?
        } else {
            self.calendar_date(release, resolver)?
        };
        if let Some(input) = &week {
            date = input.resolve(&self, date, release, resolver)?;
        }
        if let (Some(day), Some(quarter)) = (date, self.quarter) {
            let actual = (i64::from(civil_date(day).1) + 2) / 3;
            if actual != quarter {
                return Err(ParseError::invalid(format!(
                    "Conflict found: QuarterOfYear {quarter} differs from QuarterOfYear {actual}"
                )));
            }
            self.quarter = None;
        }
        let (time, next_day) = self.time(resolver)?;
        if let Some(time) = time {
            self.check_clock(time)?;
        }
        if let Some(day) = &mut date {
            *day += next_day;
            if self.calendar != 0 && next_day != 0 {
                calendar_date::valid_day(self.calendar, *day)?;
            }
            range(
                "EpochDay",
                *day,
                epoch_day(-MAX_YEAR, 1, 1),
                epoch_day(MAX_YEAR, 12, 31),
            )?;
        }
        let instant = self.unresolved(Field::InstantSeconds);
        let mut remaining = std::mem::take(&mut self.remaining);
        if date.is_some() {
            // EpochDay is consumed by the date. A clock overflow can change it.
            remaining.retain(|&(field, _)| field != Field::EpochDay);
        } else {
            remaining.extend(
                [
                    (Field::Year, self.year),
                    (Field::YearOfEra, self.year_of_era),
                    (Field::Era, self.era),
                    (Field::MonthOfYear, self.month),
                    (Field::DayOfMonth, self.day),
                    (Field::DayOfYear, self.ordinal),
                    (Field::DayOfWeek, self.weekday),
                ]
                .into_iter()
                .filter_map(|(field, value)| Some((field, value?))),
            );
        }
        if time.is_none() {
            // Partial seconds imply fractional fields, even without a clock.
            if self.second.is_some() || instant.is_some() {
                let nanos = *self.nanos.get_or_insert(0);
                remaining.extend([
                    (Field::MicroOfSecond, nanos / 1_000),
                    (Field::MilliOfSecond, nanos / 1_000_000),
                ]);
            }
            remaining.extend(
                [
                    (Field::HourOfDay, self.hour),
                    (Field::HourOfAmPm, self.hour_half),
                    (Field::AmPmOfDay, self.am_pm),
                    (Field::MinuteOfHour, self.minute),
                    (Field::SecondOfMinute, self.second),
                    (Field::NanoOfSecond, self.nanos),
                ]
                .into_iter()
                .filter_map(|(field, value)| Some((field, value?))),
            );
        }
        // ZoneOffset uses Long.intValue(), but getLong and numeric printers
        // must still see the exact input, including a nonzero upper word.
        let offset = self.offset.map(|n| n as i32);
        if let Some(raw) = self.offset && i32::try_from(raw).is_err() {
            remaining.push((Field::OffsetSeconds, raw));
        }
        let mut result = Resolved {
            parsed_chronology: self.parsed_chronology,
            leap_second: self.leap_second,
            excess_days: if date.is_none() { next_day as i32 } else { 0 },
            reduced: [false; 2],
            calendar: self.calendar,
            date,
            time,
            instant,
            offset,
            later_offset: self.later_offset,
            zone: self.zone,
            remaining: Remaining {
                iso_week: None,
                quarter: self.quarter,
                chrono: remaining,
                week: week
                    .filter(|input| date.is_none() && input.has_unresolved())
                    .map(Box::new),
            },
            custom: self.custom,
        };
        if result.local_seconds().is_some()
            && offset.is_some_and(|offset| !(-MAX_OFFSET..=MAX_OFFSET).contains(&offset))
        {
            return Err(ParseError::invalid(
                "Zone offset not in valid range: -18:00 to +18:00",
            ));
        }
        result.resolve_instant(release);
        Ok(result)
    }

    pub(super) fn unresolved(&self, field: Field) -> Option<i64> {
        self.remaining
            .iter()
            .find_map(|&(candidate, value)| (candidate == field).then_some(value))
    }

    fn resolve_fraction(&mut self, style: Resolver) -> Result<(), ParseError> {
        use Field::{MicroOfSecond, MilliOfSecond};
        let micro = self.unresolved(MicroOfSecond);
        let milli = self.unresolved(MilliOfSecond);
        if style != Resolver::Lenient && let Some(nanos) = self.nanos {
            range("NanoOfSecond", nanos, 0, NANOS_PER_SECOND - 1)?;
        }
        if micro.is_none() && milli.is_none() {
            return Ok(());
        }
        self.remaining
            .retain(|&(f, _)| !matches!(f, MicroOfSecond | MilliOfSecond));
        if let Some(nanos) = self.nanos {
            // When nanos were supplied, the coarser units must agree with them.
            for (field, value, scale) in [
                (MicroOfSecond, micro, 1_000),
                (MilliOfSecond, milli, 1_000_000),
            ] {
                if let Some(value) = value {
                    if style != Resolver::Lenient {
                        range(field.label(), value, 0, NANOS_PER_SECOND / scale - 1)?;
                    }
                    let merged = value.wrapping_mul(scale).wrapping_add(nanos % scale);
                    set_hour(&mut self.nanos, merged, "NanoOfSecond", field.label())?;
                }
            }
        } else {
            // Without nanos, Parsed converts to nanos with Java long arithmetic
            // and checks the resulting field rather than the original unit.
            let mut micros = micro;
            if let Some(ms) = milli {
                let us = ms.wrapping_mul(1_000).wrapping_add(micro.unwrap_or(0) % 1_000);
                set_hour(&mut micros, us, "MicroOfSecond", "MilliOfSecond")?;
            }
            self.nanos = micros.map(|us| us.wrapping_mul(1_000));
            if style != Resolver::Lenient && let Some(nanos) = self.nanos {
                range("NanoOfSecond", nanos, 0, NANOS_PER_SECOND - 1)?;
            }
        }
        Ok(())
    }

    fn resolve_time_fields(&mut self, release: i32, resolver: Resolver) -> Result<(), ParseError> {
        use Field::{MicroOfDay, MilliOfDay, MinuteOfDay, NanoOfDay, SecondOfDay};
        for (field, units_per_second) in [
            (NanoOfDay, NANOS_PER_SECOND),
            (MicroOfDay, 1_000_000),
            (MilliOfDay, 1_000),
            (SecondOfDay, 1),
            (MinuteOfDay, 1),
        ] {
            let Some(value) = self.unresolved(field) else {
                continue;
            };
            if resolver != Resolver::Lenient {
                let [min, _, _, max] = field.range(release).0;
                range(field.label(), value, min, max)?;
            }
            // Preserve the precision of the input until resolve_fraction merges
            // any finer fields. 2 ms is compatible with 2,004 us, for example.
            let fraction = value % units_per_second;
            match field {
                NanoOfDay => {
                    set_hour(&mut self.nanos, fraction, "NanoOfSecond", field.label())?;
                }
                MicroOfDay | MilliOfDay => {
                    let target = if field == MicroOfDay {
                        Field::MicroOfSecond
                    } else {
                        Field::MilliOfSecond
                    };
                    let mut previous = self.unresolved(target);
                    if previous.is_some() {
                        set_hour(&mut previous, fraction, target.label(), field.label())?;
                    } else {
                        self.remaining.push((target, fraction));
                    }
                }
                _ => {}
            }
            let minutes = if field == MinuteOfDay {
                value
            } else {
                let seconds = value / units_per_second;
                set_hour(&mut self.second, seconds % 60, "SecondOfMinute", field.label())?;
                seconds / 60
            };
            set_hour(&mut self.hour, minutes / 60, "HourOfDay", field.label())?;
            set_hour(&mut self.minute, minutes % 60, "MinuteOfHour", field.label())?;
        }
        // Subsequent queries must see the normalized clock, not the raw day
        // value (which may be negative or include excess days in lenient mode).
        self.remaining.retain(|&(field, _)| {
            !matches!(field, NanoOfDay | MicroOfDay | MilliOfDay | SecondOfDay | MinuteOfDay)
        });
        Ok(())
    }

    // Keep the three year-related fields independent until resolution. A
    // strict parse without a sign or era can leave YearOfEra unresolved.
    fn resolve_year(&mut self, resolver: Resolver) -> Result<(), ParseError> {
        let Some(value) = self.year_of_era else {
            if let Some(era) = self.era {
                range("Era", era, 0, 1)?;
            }
            return Ok(());
        };
        if resolver != Resolver::Lenient && !(1..=MAX_YEAR + 1).contains(&value) {
            return Err(ParseError::invalid(format!(
                "Invalid value for YearOfEra (valid values 1 - 999999999/1000000000): {value}"
            )));
        }
        let bce = match self.era {
            Some(0) => true,
            Some(1) => false,
            Some(other) => {
                return Err(ParseError::invalid(format!(
                    "Invalid value for era: {other}"
                )));
            }
            None => match self.year {
                Some(year) => year <= 0,
                None if resolver == Resolver::Strict => return Ok(()),
                None => false,
            },
        };
        let year = if bce {
            1i64.checked_sub(value)
                .ok_or_else(ParseError::overflow)?
        } else {
            value
        };
        if let Some(previous) = self.year
            && previous != year
        {
            return Err(ParseError::invalid(format!(
                "Conflict found: Year {previous} differs from Year {year}"
            )));
        }
        self.year = Some(year);
        self.year_of_era = None;
        self.era = None;
        Ok(())
    }

    fn aligned_date(&mut self, year: i64, resolver: Resolver) -> Result<Option<i64>, ParseError> {
        use Field::*;
        for (week_field, day_field, limit) in [
            (AlignedWeekOfMonth, AlignedDayOfWeekInMonth, 5),
            (AlignedWeekOfYear, AlignedDayOfWeekInYear, 53),
        ] {
            let Some(week) = self.unresolved(week_field) else { continue };
            let month = if week_field == AlignedWeekOfMonth {
                let Some(month) = self.month else { continue };
                month
            } else {
                1
            };
            let aligned = self.unresolved(day_field);
            let Some(day) = aligned.or(self.weekday) else { continue };
            if resolver != Resolver::Lenient {
                range(week_field.label(), week, 1, limit)?;
                range(if aligned.is_some() { day_field.label() } else { "DayOfWeek" }, day, 1, 7)?;
            }
            let first = resolver.date(year, month, 1)?;
            // An aligned day counts from the start of the period. An ISO
            // weekday selects the next matching day in the same seven days.
            let offset = if aligned.is_some() {
                i128::from(day) - 1
            } else {
                self.weekday = None;
                let weekday = i128::from(day) - 1;
                weekday.div_euclid(7) * 7 + (weekday - i128::from(first + 3)).rem_euclid(7)
            };
            let epoch = i128::from(first) + (i128::from(week) - 1) * 7 + offset;
            let epoch = i64::try_from(epoch).map_err(|_| ParseError::overflow())?;
            range("EpochDay", epoch, epoch_day(-MAX_YEAR, 1, 1), epoch_day(MAX_YEAR, 12, 31))?;
            let (actual_year, actual_month, _) = civil_date(epoch);
            if week_field == AlignedWeekOfMonth {
                if resolver == Resolver::Strict && i64::from(actual_month) != month {
                    return Err(ParseError::invalid("Strict mode rejected resolved date as it is in a different month"));
                }
                self.month = None;
            } else if resolver == Resolver::Strict && actual_year != year {
                return Err(ParseError::invalid("Strict mode rejected resolved date as it is in a different year"));
            }
            self.remaining.retain(|&(f, _)| f != week_field && f != day_field);
            return Ok(Some(epoch));
        }
        Ok(None)
    }

    fn date(&mut self, resolver: Resolver) -> Result<Option<i64>, ParseError> {
        if let Some(epoch) = self.unresolved(Field::EpochDay) {
            range(
                "EpochDay",
                epoch,
                epoch_day(-MAX_YEAR, 1, 1),
                epoch_day(MAX_YEAR, 12, 31),
            )?;
            let (year, month, day) = civil_date(epoch);
            for (name, parsed, actual) in [
                ("Year", self.year, year),
                ("Era", self.era, i64::from(year >= 1)),
                (
                    "YearOfEra",
                    self.year_of_era,
                    if year >= 1 { year } else { 1 - year },
                ),
                ("MonthOfYear", self.month, i64::from(month)),
                ("DayOfMonth", self.day, i64::from(day)),
                ("DayOfYear", self.ordinal, epoch - epoch_day(year, 1, 1) + 1),
                ("DayOfWeek", self.weekday, (epoch + 3).rem_euclid(7) + 1),
            ] {
                if let Some(parsed) = parsed
                    && parsed != actual
                {
                    return Err(ParseError::invalid(format!(
                        "Conflict found: Field {name} {actual} differs from {name} {parsed} derived from {}",
                        date_text(year, month, day)
                    )));
                }
            }
            return Ok(Some(epoch));
        }
        if let Some(value) = self.unresolved(Field::ProlepticMonth) {
            if resolver != Resolver::Lenient {
                range("ProlepticMonth", value, -MAX_YEAR * 12, MAX_YEAR * 12 + 11)?;
            }
            set_hour(&mut self.month, value.rem_euclid(12) + 1, "MonthOfYear", "ProlepticMonth")?;
            set_hour(&mut self.year, value.div_euclid(12), "Year", "ProlepticMonth")?;
            self.remaining.retain(|&(field, _)| field != Field::ProlepticMonth);
        }
        self.resolve_year(resolver)?;
        let Some(year) = self.year else {
            return Ok(None);
        };
        let epoch = if let (Some(month), Some(day)) = (self.month, self.day) {
            resolver.date(year, month, day)?
        } else if let Some(epoch) = self.aligned_date(year, resolver)? {
            epoch
        } else if let Some(n) = self.ordinal.take() {
            if resolver == Resolver::Lenient {
                range("Year", year, -MAX_YEAR, MAX_YEAR)?;
                let day = epoch_day(year, 1, 1)
                    .checked_add(n)
                    .and_then(|d| d.checked_sub(1))
                    .ok_or_else(ParseError::overflow)?;
                range(
                    "EpochDay",
                    day,
                    epoch_day(-MAX_YEAR, 1, 1),
                    epoch_day(MAX_YEAR, 12, 31),
                )?;
                day
            } else {
                crate::wasm::archive_runtime::local_date::of_year_day(year, n)
                    .map_err(|e| ParseError::invalid(e.message))?
            }
        } else {
            return Ok(None);
        };
        let (year, month, day) = civil_date(epoch);
        let check = |name: &str, parsed: i64, actual: i64| {
            if parsed != actual {
                Err(ParseError::invalid(format!(
                    "Conflict found: Field {name} {actual} differs from {name} {parsed} derived from {}",
                    date_text(year, month, day)
                )))
            } else {
                Ok(())
            }
        };
        if let Some(ordinal) = self.ordinal {
            check("DayOfYear", ordinal, epoch - epoch_day(year, 1, 1) + 1)?;
        }
        match (self.month, self.day) {
            (Some(m), None) => check("MonthOfYear", m, i64::from(month))?,
            (None, Some(d)) => check("DayOfMonth", d, i64::from(day))?,
            _ => {}
        }
        if let Some(era) = self.era {
            let actual = i64::from(year >= 1);
            if actual != era {
                return Err(ParseError::invalid(format!(
                    "Conflict found: Field Era {actual} differs from Era {era} derived from {}",
                    date_text(year, month, day),
                )));
            }
        }
        if let Some(weekday) = self.weekday {
            let actual = (epoch + 3).rem_euclid(7) + 1;
            if actual != weekday {
                return Err(ParseError::invalid(format!(
                    "Conflict found: Field DayOfWeek {actual} differs from DayOfWeek {weekday} derived from {}",
                    date_text(year, month, day),
                )));
            }
        }
        Ok(Some(epoch))
    }

    fn resolve_clock(&mut self, release: i32, resolver: Resolver) -> Result<(), ParseError> {
        if let Some(clock) = self.clock_hour_day.take() {
            if resolver != Resolver::Lenient && (clock != 0 || resolver == Resolver::Strict) {
                range("ClockHourOfDay", clock, 1, 24)?;
            }
            set_hour(
                &mut self.hour,
                if clock == 24 { 0 } else { clock },
                "HourOfDay",
                "ClockHourOfDay",
            )?;
        }
        if let Some(clock) = self.clock_hour_half.take() {
            if resolver != Resolver::Lenient && (clock != 0 || resolver == Resolver::Strict) {
                range("ClockHourOfAmPm", clock, 1, 12)?;
            }
            set_hour(
                &mut self.hour_half,
                if clock == 12 { 0 } else { clock },
                "HourOfAmPm",
                "ClockHourOfAmPm",
            )?;
        }
        if let Some(hour) = self.hour_half
            && resolver != Resolver::Lenient
            && (release >= 17 || self.am_pm.is_none())
        {
            range("HourOfAmPm", hour, 0, 11)?;
        }
        if let Some(half_day) = self.am_pm {
            if resolver != Resolver::Lenient {
                range("AmPmOfDay", half_day, 0, 1)?;
            }
            let hour_of_day = |hour| {
                half_day.checked_mul(12)
                    .and_then(|base| base.checked_add(hour))
                    .ok_or_else(ParseError::overflow)
            };
            if let Some(hour) = self.hour_half {
                set_hour(
                    &mut self.hour,
                    hour_of_day(hour)?,
                    "HourOfDay",
                    "AmPmOfDay",
                )?;
                self.hour_half = None;
                self.am_pm = None;
            } else if release >= 17
                && resolver != Resolver::Strict
                && self.period.is_none()
                && self.hour.is_none()
                && self.minute.is_none()
                && self.second.is_none()
                && self.nanos.is_none()
            {
                self.hour = Some(hour_of_day(6)?);
                self.am_pm = None;
            }
        }
        Ok(())
    }

    fn check_clock(&self, time: i64) -> Result<(), ParseError> {
        let hour = time / (3600 * NANOS_PER_SECOND);
        for (field, expected, actual) in [
            ("AmPmOfDay", self.am_pm, hour / 12),
            ("HourOfAmPm", self.hour_half, hour % 12),
        ] {
            if let Some(expected) = expected
                && expected != actual
            {
                let clock = DateTime {
                    seconds: time / NANOS_PER_SECOND,
                    nanos: (time % NANOS_PER_SECOND) as i32,
                    offset: 0,
                }
                .format(LOCAL_TIME_TEXT, None)
                .expect("resolved time");
                return Err(ParseError::invalid(format!(
                    "Conflict found: Field {field} {actual} differs from {field} {expected} derived from {clock}"
                )));
            }
        }
        Ok(())
    }

    // Only trailing fields can default to zero. A gap leaves the clock unresolved.
    pub(super) fn clock_has_gap(&self) -> bool {
        (self.minute.is_none() && self.second.is_some())
            || (self.second.is_none() && self.nanos.is_some())
    }

    fn time(&self, resolver: Resolver) -> Result<(Option<i64>, i64), ParseError> {
        let nanos = self.nanos.unwrap_or(0);
        if self.hour.is_some() && self.clock_has_gap() {
            return Ok((None, 0));
        }
        let minute = self.minute.unwrap_or(0);
        let second = self.second.unwrap_or(0);
        let Some(hour) = self.hour else {
            if resolver != Resolver::Lenient {
                resolver.seconds(self.hour.unwrap_or(0), minute, second, nanos as i32)?;
            }
            return Ok((None, 0));
        };
        let total = if resolver == Resolver::Lenient {
            // Parsed.resolveTime checks each term, even if a later term cancels it.
            let mut total = 0i64;
            for (value, scale) in [
                (hour, 3600 * NANOS_PER_SECOND),
                (minute, 60 * NANOS_PER_SECOND),
                (second, NANOS_PER_SECOND),
                (nanos, 1),
            ] {
                total = value
                    .checked_mul(scale)
                    .and_then(|term| total.checked_add(term))
                    .ok_or_else(ParseError::overflow)?;
            }
            total
        } else {
            resolver.seconds(hour, minute, second, nanos as i32)? * NANOS_PER_SECOND + nanos
        };
        let day = DAY_SECONDS * NANOS_PER_SECOND;
        Ok((Some(total.rem_euclid(day)), total.div_euclid(day)))
    }
}

pub(super) fn set_hour(
    field: &mut Option<i64>,
    value: i64,
    target: &str,
    source: &str,
) -> Result<(), ParseError> {
    if let Some(previous) = *field
        && previous != value
    {
        return Err(ParseError::invalid(format!(
            "Conflict found: {target} {previous} differs from {target} {value} while resolving  {source}"
        )));
    }
    *field = Some(value);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm::archive_runtime::local_date::{MAX_DAY, MIN_DAY};

    #[test]
    fn provider_fields_are_checked_before_instant_resolution() {
        let mut parsed = Resolved::fixed_local(0, None);
        parsed.date = None;
        parsed.offset = Some(0);
        let attach = |date, time| parsed.with_resolved_fields(date, time, None, 25);
        for day in [i64::MIN + 1, MIN_DAY - 1, MAX_DAY + 1, i64::MAX] {
            assert!(attach(day, 0).is_none());
        }
        for time in [-1, chrono::NANOS_PER_DAY, i64::MAX] {
            assert!(attach(0, time).is_none());
        }
        assert!(attach(ABSENT, ABSENT).is_some());
        assert!(attach(MIN_DAY, 0).is_some());
        assert!(attach(MAX_DAY, chrono::NANOS_PER_DAY - 1).is_some());
    }
}
