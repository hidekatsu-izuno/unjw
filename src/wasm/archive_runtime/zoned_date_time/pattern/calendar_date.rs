//! Resolve built-in calendar fields before combining a date with a wall time.
//! The result keeps an epoch day so offsets and local-date queries stay ISO.
use super::*;
use crate::wasm::archive_runtime::{
    chrono::{self, Field as F},
    local_date as date,
};

pub(super) fn is_date(field: F) -> bool {
    (F::DayOfWeek as i32..=F::Era as i32).contains(&(field as i32))
}

pub(super) fn get(cal: i32, release: i32, epoch: i64, f: F) -> Option<i64> {
    let op = chrono::FIELD_GET;
    let args = [epoch, chrono::ABSENT, 0, 0];
    match cal {
        HIJRAH => hijrah::execute(release, op, f as i32, args),
        JAPANESE => japanese::execute(release, op, f as i32, args),
        _ => shifted::execute(release, calendar(cal)?, op, f as i32, args),
    }
    .ok()
    .map(|r| r[0])
}

pub(in crate::wasm::archive_runtime::zoned_date_time) fn components(
    cal: i32,
    epoch: i64,
) -> Result<(i64, u32, u32), String> {
    if cal == HIJRAH {
        let (y, m, d) = hijrah::parts(epoch).map_err(|e| e.message)?;
        return Ok((y, m as u32, d as u32));
    }
    if cal == JAPANESE {
        japanese::supported(epoch).map_err(|e| e.message)?;
    }
    let (y, m, d) = civil_date(epoch);
    Ok((y + calendar(cal).map_or(0, shifted::year_shift), m, d))
}

fn check(cal: i32, release: i32, f: F, value: i64) -> Result<i64, ParseError> {
    let r = match cal {
        HIJRAH => hijrah::range(f),
        JAPANESE => japanese::range(f),
        _ => calendar(cal).and_then(|c| shifted::range(f, shifted::year_shift(c))),
    }
    .unwrap_or_else(|| f.range(release));
    if !(r.0[0]..=r.0[3]).contains(&value) {
        return Err(ParseError::invalid(format!(
            "Invalid value for {} (valid values {r}): {value}",
            f.label()
        )));
    }
    Ok(value)
}

fn failure(e: date::Failure) -> ParseError {
    ParseError::invalid(e.message)
}

pub(super) fn valid_day(cal: i32, day: i64) -> Result<i64, ParseError> {
    match cal {
        HIJRAH => {
            hijrah::parts(day).map_err(failure)?;
        }
        JAPANESE => {
            japanese::supported(day).map_err(failure)?;
        }
        _ => range("EpochDay", day, date::MIN_DAY, date::MAX_DAY)?,
    }
    Ok(day)
}

fn plus_days(cal: i32, start: i64, n: i64) -> Result<i64, ParseError> {
    let day = n
        .checked_sub(1)
        .and_then(|offset| start.checked_add(offset))
        .ok_or_else(ParseError::overflow)?;
    valid_day(cal, day)
}

pub(in crate::wasm::archive_runtime::zoned_date_time) fn numeric(
    cal: i32,
    release: i32,
    style: Resolver,
    y: i64,
    m: i64,
    d: i64,
    ordinal: Option<(i64, i64)>,
) -> Result<i64, ParseError> {
    let year = ordinal.map_or(y, |v| v.0);
    check(cal, release, F::Year, year)?;
    let iso = year - calendar(cal).map_or(0, shifted::year_shift);
    if let Some((_, n)) = ordinal {
        if style != Resolver::Lenient {
            check(cal, release, F::DayOfYear, n)?;
            return if cal == HIJRAH {
                hijrah::local(release, date::HIJRAH_YEAR_DAY, year, n, 0)
            } else {
                date::of_year_day(iso, n)
            }
            .map_err(failure);
        }
        let start = if cal == HIJRAH {
            hijrah::local(release, date::HIJRAH_OF, year, 1, 1).map_err(failure)?
        } else {
            epoch_day(iso, 1, 1)
        };
        return plus_days(cal, start, n);
    }
    if cal != HIJRAH {
        return valid_day(cal, style.date(iso, m, d)?);
    }
    if style == Resolver::Lenient {
        let months = m
            .checked_sub(1)
            .ok_or_else(ParseError::overflow)?;
        let first = hijrah::local(
            release,
            date::HIJRAH_OF,
            year + months.div_euclid(12),
            months.rem_euclid(12) + 1,
            1,
        )
        .map_err(failure)?;
        return plus_days(cal, first, d);
    }
    check(cal, release, F::MonthOfYear, m)?;
    check(cal, release, F::DayOfMonth, d)?;
    let result = hijrah::local(release, date::HIJRAH_OF, year, m, d);
    if result.is_err() && d == 30 && style == Resolver::Smart {
        return hijrah::local(release, date::HIJRAH_OF, year, m, 29).map_err(failure);
    }
    result.map_err(failure)
}

impl Parsed {
    pub(super) fn calendar_date(
        &mut self,
        release: i32,
        style: Resolver,
    ) -> Result<Option<i64>, ParseError> {
        let cal = self.calendar;
        if let Some(day) = self.unresolved(F::EpochDay) {
            valid_day(cal, day)?;
            self.cross_check(day, release)?;
            return Ok(Some(day));
        }
        if let Some(month) = self.unresolved(F::ProlepticMonth) {
            if style != Resolver::Lenient {
                check(cal, release, F::ProlepticMonth, month)?;
            }
            self.remaining.retain(|&(f, _)| f != F::ProlepticMonth);
            merge(&mut self.month, month.rem_euclid(12) + 1, F::MonthOfYear)?;
            merge(&mut self.year, month.div_euclid(12), F::Year)?;
        }
        if let Some(era) = self.era {
            check(cal, release, F::Era, era)?;
        }
        let mut imperial = None;
        if let Some(n) = self.year_of_era {
            if style != Resolver::Lenient || cal == JAPANESE {
                check(cal, release, F::YearOfEra, n)?;
            }
            if cal == JAPANESE {
                let era = self
                    .era
                    .or_else(|| (style != Resolver::Strict && self.year.is_none()).then_some(3));
                if let Some(era) = era {
                    let year = japanese::year(era, 1).map_err(failure)? + n - 1;
                    imperial = Some((year, era, n));
                }
            } else if self.era.is_some() || self.year.is_some() || style != Resolver::Strict {
                let era = self
                    .era
                    .take()
                    .unwrap_or_else(|| i64::from(self.year.unwrap_or(1) > 0));
                let n = i32::try_from(n).map_err(|_| ParseError::invalid("integer overflow"))?;
                let y = if era == 0 { 1_i32.wrapping_sub(n) } else { n };
                merge(&mut self.year, i64::from(y), F::Year)?;
                self.year_of_era = None;
            }
        }
        let Some(y) = imperial.map(|v| v.0).or(self.year) else {
            return Ok(None);
        };
        let day = if let (Some(m), Some(d)) = (self.month, self.day) {
            self.month = None;
            self.day = None;
            if let Some((_, era, n)) = imperial
                && style == Resolver::Strict
            {
                check(cal, release, F::MonthOfYear, m)?;
                check(cal, release, F::DayOfMonth, d)?;
                japanese::of((era << 32) | n, m, d, false).map_err(failure)?
            } else {
                let result = numeric(cal, release, style, y, m, d, None)?;
                if let Some((_, era, n)) = imperial
                    && style == Resolver::Smart
                    && n > 1
                    && japanese::era(result) != era
                    && japanese::year_of_era(result) > 1
                {
                    let name = japanese::NAMES[(era + 1) as usize];
                    return Err(ParseError::invalid(format!(
                        "Invalid YearOfEra for Era: {name} {n}"
                    )));
                }
                result
            }
        } else if let Some(d) = self.ordinal.take() {
            if let Some((_, era, n)) = imperial
                && style != Resolver::Lenient
            {
                check(cal, release, F::DayOfYear, d)?;
                japanese::of((era << 32) | n, d, 0, true).map_err(failure)?
            } else {
                numeric(cal, release, style, y, 1, 1, Some((y, d)))?
            }
        } else {
            return Ok(None);
        };
        if imperial.is_some() {
            self.era = None;
            self.year_of_era = None;
        } else {
            self.year = None;
        }
        self.cross_check(day, release)?;
        Ok(Some(day))
    }

    fn cross_check(&self, day: i64, release: i32) -> Result<(), ParseError> {
        for (f, parsed) in [
            (F::Year, self.year),
            (F::Era, self.era),
            (F::YearOfEra, self.year_of_era),
            (F::MonthOfYear, self.month),
            (F::DayOfMonth, self.day),
            (F::DayOfYear, self.ordinal),
            (F::DayOfWeek, self.weekday),
        ] {
            if let Some(value) = parsed
                && let Some(actual) = get(self.calendar, release, day, f)
                && actual != value
            {
                let name = f.label();
                let text = match self.calendar {
                    JAPANESE => japanese::text(day),
                    HIJRAH => hijrah::text(day).unwrap_or_default(),
                    _ => shifted::text(calendar(self.calendar).unwrap(), day),
                };
                return Err(ParseError::invalid(format!(
                    "Conflict found: Field {name} {actual} differs from {name} {value} derived from {text}"
                )));
            }
        }
        Ok(())
    }
}
fn merge(slot: &mut Option<i64>, n: i64, f: F) -> Result<(), ParseError> {
    if let Some(old) = slot
        && *old != n
    {
        let name = f.label();
        return Err(ParseError::invalid(format!(
            "Conflict found: {name} {old} differs from {name} {n}"
        )));
    }
    *slot = Some(n);
    Ok(())
}
