//! Localized pattern letters share their arithmetic with WeekFields.
use super::*;
use week::Field as W;

pub(super) fn kind(flags: i32) -> i32 {
    match flags & CALENDAR {
        JAPANESE => japanese::CALENDAR,
        HIJRAH => hijrah::CALENDAR,
        _ => calendar(flags).unwrap_or(0),
    }
}

pub(super) fn number(
    rule: week::Rule,
    field: W,
    day: i64,
    flags: i32,
    remaining: &Remaining,
) -> Result<i64, (String, bool)> {
    let value = if flags & DATE != 0 {
        rule.calendar_value(kind(flags), field, day)
    } else if matches!(field, W::Day) {
        let weekday = remaining_value(&remaining.chrono, ChronoField::DayOfWeek);
        if let Some(d) = weekday {
            range("DayOfWeek", d, 1, 7).map_err(|e| (e.cause.unwrap_or_default(), false))?;
        }
        weekday.map(|d| (d - rule.first_day).rem_euclid(7) + 1)
    } else {
        remaining
            .week
            .as_ref()
            .and_then(|input| input.value(rule, field))
    };
    value.ok_or_else(|| {
        let missing = if remaining_value(&remaining.chrono, ChronoField::DayOfWeek).is_none() {
            "DayOfWeek"
        } else {
            match field {
                W::WeekBasedYear => "Year",
                W::Month => "DayOfMonth",
                _ => "DayOfYear",
            }
        };
        (format!("Unsupported field: {missing}"), true)
    })
}

#[derive(Clone)]
pub(super) struct Input {
    rule: week::Rule,
    reduced: bool,
    year: Option<i64>,
    week: Option<i64>,
    month: Option<i64>,
    day: Option<i64>,
}

pub(super) fn read(
    field: W,
    width: usize,
    rule: week::Rule,
    parser: &mut Parser<'_>,
    fields: &mut Parsed,
    following: &[Part],
    release: i32,
) -> Result<(), ParseError> {
    let first = parser.position;
    let following = if release == 8 { &[] } else { following };
    let input = fields.week.get_or_insert(Input {
        rule,
        reduced: false,
        year: None,
        week: None,
        month: None,
        day: None,
    });
    if matches!(field, W::WeekBasedYear) {
        let mut year = read_year(parser, following, width, 19, release)?;
        if width == 2 && fields.calendar & APPLICATION != 0 {
            input.reduced = true;
        } else if width == 2 {
            let base = rule
                .calendar_value(kind(fields.calendar), field, epoch_day(2000, 1, 1))
                .ok_or_else(|| ParseError::syntax(first))?;
            year = base + (year - base).rem_euclid(100);
        }
        return set(&mut input.year, year, first);
    }
    let (slot, max) = match field {
        W::Day => (&mut input.day, width),
        W::Month => (&mut input.month, 1),
        W::WeekBased => (&mut input.week, 2),
        _ => unreachable!(),
    };
    let max = reserved_width(parser, following, width, max, release);
    let n = year_digits(parser, width, max).ok_or_else(|| ParseError::syntax(first))?;
    set(slot, n, first)
}

impl Input {
    // The guest has already converted localized weekdays to DAY_OF_WEEK
    // and expanded reduced years. Keep only fields left in the provider map.
    pub(super) fn remaining(&self, pairs: &[i64]) -> Option<Box<Self>> {
        let read = |field: W| {
            let i = field as usize * 2;
            (pairs[i] != 0).then_some(pairs[i + 1])
        };
        let input = Self {
            rule: self.rule,
            reduced: false,
            day: None,
            year: read(W::WeekBasedYear),
            week: read(W::WeekBased),
            month: read(W::Month),
        };
        input.has_unresolved().then(|| Box::new(input))
    }

    pub(super) fn raw(&self) -> [(Option<i64>, bool); 5] {
        [
            (self.day, false),
            (self.month, false),
            (None, false),
            (self.week, false),
            (self.year, self.reduced),
        ]
    }

    pub(super) fn has_unresolved(&self) -> bool {
        self.year.is_some() || self.week.is_some() || self.month.is_some()
    }
    pub(super) fn value(&self, rule: week::Rule, field: W) -> Option<i64> {
        if self.rule.first_day != rule.first_day || self.rule.minimum != rule.minimum {
            return None;
        }
        match field {
            W::WeekBasedYear => self.year,
            W::WeekBased => self.week,
            W::Month => self.month,
            W::Day => self.day,
            _ => None,
        }
    }

    fn label(&self, field: W) -> String {
        let day = [
            "MONDAY",
            "TUESDAY",
            "WEDNESDAY",
            "THURSDAY",
            "FRIDAY",
            "SATURDAY",
            "SUNDAY",
        ][self.rule.first_day as usize - 1];
        format!("{}[WeekFields[{day},{}]]", field.name(), self.rule.minimum)
    }

    pub(super) fn prepare(&mut self, parsed: &mut Parsed) -> Result<(), ParseError> {
        // parseUnresolved exposes the localized day until resolution consumes it.
        if let Some(n) = self.day.take() {
            if !(1..=7).contains(&n) {
                range(&self.label(W::Day), n, 1, 7)?;
            }
            let iso = (n + self.rule.first_day - 2) % 7 + 1;
            if let Some(old) = parsed.weekday
                && old != iso
            {
                return Err(ParseError::invalid(format!(
                    "Conflict found: DayOfWeek {old} differs from DayOfWeek {iso}"
                )));
            }
            parsed.weekday = Some(iso);
        }
        Ok(())
    }

    pub(super) fn resolve(
        &self,
        p: &Parsed,
        date: Option<i64>,
        release: i32,
        style: Resolver,
    ) -> Result<Option<i64>, ParseError> {
        let cal = kind(p.calendar);
        let rule = self.rule;
        if let Some(day) = date {
            for (field, n) in [
                (W::WeekBasedYear, self.year),
                (W::WeekBased, self.week),
                (W::Month, self.month),
            ] {
                if let Some(n) = n
                    && let Some(actual) = rule.calendar_value(cal, field, day)
                    && n != actual
                {
                    let label = self.label(field);
                    let (y, m, d) = civil_date(day);
                    return Err(ParseError::invalid(format!(
                        "Conflict found: Field {label} {actual} differs from {label} {n} derived from {}",
                        date_text(y, m, d)
                    )));
                }
            }
            return Ok(date);
        }
        let Some(weekday) = p.weekday else {
            return Ok(None);
        };
        range("DayOfWeek", weekday, 1, 7)?;
        let dow = (weekday - rule.first_day).rem_euclid(7) + 1;
        let first = |y, m| {
            if p.calendar == 0 {
                style.date(y, m, 1)
            } else {
                calendar_date::numeric(p.calendar, release, style, y, m, 1, None)
            }
        };
        let day = if let (Some(y), Some(m), Some(w)) = (p.year, p.month, self.month) {
            if style != Resolver::Lenient && w > 6 {
                return Err(ParseError::invalid(format!(
                    "Invalid value for {} (valid values 0/1 - 4/6): {w}",
                    self.label(W::Month)
                )));
            }
            let start = first(y, m)?;
            let d = rule.first_week(start) + (w - 1) * 7 + dow - 1;
            if style == Resolver::Strict && !week::Rule::same_month(cal, start, d) {
                return Err(ParseError::invalid(
                    "Strict mode rejected resolved date as it is in a different month",
                ));
            }
            d
        } else if let (None, Some(y), Some(w)) = (p.year, self.year, self.week) {
            range("Year", y, -MAX_YEAR, MAX_YEAR)?;
            if style != Resolver::Lenient {
                // Newer JDKs refine the range against the numeric week-year
                // before constructing the date in the requested chronology.
                if release >= 21 {
                    let max = rule.weeks_in_year(y);
                    if !(1..=max).contains(&w) {
                        range(&self.label(W::WeekBased), w, 1, max)?;
                    }
                } else if !(1..=53).contains(&w) {
                    return Err(ParseError::invalid(format!(
                        "Invalid value for {} (valid values 1 - 52/53): {w}",
                        self.label(W::WeekBased)
                    )));
                }
            }
            let d = rule
                .week_date(cal, first(y, 1)?, w, dow, style == Resolver::Lenient)
                .ok_or_else(|| ParseError::invalid("Invalid week-based-year"))?;
            if style == Resolver::Strict && rule.calendar_value(cal, W::WeekBasedYear, d) != Some(y)
            {
                return Err(ParseError::invalid(
                    "Strict mode rejected resolved date as it is in a different week-based-year",
                ));
            }
            d
        } else {
            return Ok(None);
        };
        calendar_date::valid_day(p.calendar, day).map(Some)
    }
}
