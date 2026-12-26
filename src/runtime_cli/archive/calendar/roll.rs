//! GregorianCalendar field rolling in local time.

use super::{
    AM_PM, Calendar, CalendarResult, DAY_OF_MONTH, DAY_OF_WEEK, DAY_OF_WEEK_IN_MONTH, DAY_OF_YEAR,
    ERA, HOUR, HOUR_MILLIS, HOUR_OF_DAY, MAXIMUM, MINIMUM, MONTH, WEEK_OF_MONTH, WEEK_OF_YEAR,
    YEAR, ZONE_OFFSET, abi, civil, month_length, on_calendar, period_start, weekday,
};

impl Calendar {
    pub(super) fn roll(&mut self, field: i32, amount: i64) -> CalendarResult<()> {
        if amount == 0 {
            return Ok(());
        }
        let field = usize::try_from(field)
            .ok()
            .filter(|&field| field < ZONE_OFFSET)
            .ok_or(abi::INVALID_DATE)?;
        self.complete()?;
        let instant = self.time.expect("complete calendar");
        let day = self.local_day(instant);
        let cutover = self.cutover_day();
        let (year, month, dom) = civil(day, cutover);
        let value = self.fields[field];
        let wrap = |low, high| rolled(value, amount, low, high);
        match field {
            HOUR | HOUR_OF_DAY => self.roll_hour(day, field, amount),
            MONTH => {
                let max = self.actual_maximum(MONTH, instant);
                let month = wrap(0, max) + 1;
                self.set(MONTH, month - 1);
                let gregorian = on_calendar(year, month, dom, true) >= cutover;
                let max_day = month_length(year, month, gregorian);
                if dom > max_day {
                    self.set(DAY_OF_MONTH, max_day);
                }
            }
            WEEK_OF_YEAR => self.roll_week(day, year, instant, amount),
            WEEK_OF_MONTH | DAY_OF_MONTH | DAY_OF_WEEK_IN_MONTH => {
                let start = period_start(year, month, cutover);
                let end = period_start(year + i64::from(month == 12), month % 12 + 1, cutover);
                let offset = (day - start).rem_euclid(7);
                let target = match field {
                    WEEK_OF_MONTH => {
                        let week = wrap(1, self.actual_maximum(field, instant));
                        let weekday = (weekday(day) - self.first_day).rem_euclid(7);
                        (self.week_start(start) + (week - 1) * 7 + weekday)
                            .clamp(start, (end - 1).max(start))
                    }
                    DAY_OF_MONTH => start + rolled(day - start, amount, 0, end - start - 1),
                    _ => start + (wrap(1, self.actual_maximum(field, instant)) - 1) * 7 + offset,
                };
                self.set(DAY_OF_MONTH, civil(target, cutover).2);
            }
            DAY_OF_YEAR => {
                let start = period_start(year, 1, cutover);
                let target = start + wrap(1, self.actual_maximum(field, instant)) - 1;
                let (_, month, dom) = civil(target, cutover);
                self.set(MONTH, month - 1);
                self.set(DAY_OF_MONTH, dom);
            }
            DAY_OF_WEEK => {
                let from_start = (weekday(day) - self.first_day).rem_euclid(7);
                let mut target = day - from_start + rolled(from_start, amount, 0, 6);
                // A partial week at either end of the year may put the requested
                // weekday outside it. Use the nearest such weekday in this year.
                let target_year = civil(target, cutover).0;
                if target_year < year {
                    target += 7;
                } else if target_year > year {
                    target -= 7;
                }
                let (year, month, dom) = civil(target, cutover);
                self.set(ERA, i64::from(year > 0));
                self.set(YEAR, if year > 0 { year } else { 1 - year });
                self.set(MONTH, month - 1);
                self.set(DAY_OF_MONTH, dom);
            }
            _ => self.set(
                field,
                wrap(MINIMUM[field], self.limit(abi::MAXIMUM, field)?),
            ),
        }
        Ok(())
    }

    fn roll_hour(&mut self, day: i64, field: usize, amount: i64) {
        let max = MAXIMUM[field];
        // A full cycle leaves the instant unchanged, even in a DST overlap.
        if amount % (max + 1) == 0 {
            return;
        }
        let current = self.fields[HOUR_OF_DAY];
        let half_day = if field == HOUR {
            12 * self.fields[AM_PM]
        } else {
            0
        };
        let within_hour = self.clock_millis() % HOUR_MILLIS;
        let offset = self.explicit_offsets();
        let convert =
            |hour| self.resolve_wall(day, (hour + half_day) * HOUR_MILLIS + within_hour, offset);
        let hour = rolled(self.fields[field], amount, 0, max);
        let mut target = convert(hour);
        if self.fields_at(target, offset)[HOUR_OF_DAY] == current {
            target = convert(rolled(hour, amount.signum(), 0, max));
        }
        self.set_time(target);
    }

    fn roll_week(&mut self, day: i64, year: i64, instant: i64, mut amount: i64) {
        let cutover = self.cutover_day();
        let gregorian_year = civil(cutover, cutover).0;
        let julian_year = civil(cutover - 1, cutover).0;
        if year == gregorian_year || year == julian_year {
            let week = self.fields[WEEK_OF_YEAR];
            let max = self.actual_maximum(WEEK_OF_YEAR, instant);
            let first = day - (week - 1) * 7;
            let last = first + (max - 1) * 7;
            let start_calendar = if year != julian_year || self.cutover == i64::MIN {
                i64::MIN
            } else {
                i64::MAX
            };
            let min = 1 + i64::from(civil(first, start_calendar).0 != year);
            let max = max - i64::from(civil(last, cutover).0 != year);
            let target = first + (rolled(week, amount, min, max) - 1) * 7;
            let (_, month, dom) = civil(target, cutover);
            self.set(MONTH, month - 1);
            self.set(DAY_OF_MONTH, dom);
            return;
        }

        let week_year = self.week_year(day, year);
        let mut week = self.fields[WEEK_OF_YEAR];
        let max = self.actual_maximum(WEEK_OF_YEAR, instant);
        let start = self.year_week(year);
        let next = period_start(year + 1, 1, self.cutover_day());
        let offset = (weekday(day) - self.first_day).rem_euclid(7);
        let first = start + offset;
        let mut min_week = 1;
        let mut max_week = max;
        if week_year == year {
            if first < period_start(year, 1, self.cutover_day()) {
                min_week += 1;
            }
            if first + (max - 1) * 7 >= next {
                max_week -= 1;
            }
        } else if week_year > year {
            amount += i64::from(amount < 0);
            week = max;
        } else {
            if amount > 0 {
                amount -= week - max;
            }
            week = 1;
        }
        let new_week = rolled(week, amount, min_week, max_week);
        let mut target = first + (new_week - 1) * 7;
        if new_week == 1 && amount > 0 && target < period_start(year, 1, self.cutover_day()) {
            target += 7;
        }
        let (_, month, dom) = civil(target, self.cutover_day());
        self.set(MONTH, month - 1);
        self.set(DAY_OF_MONTH, dom);
    }
}

fn rolled(value: i64, amount: i64, low: i64, high: i64) -> i64 {
    low + (value + amount - low).rem_euclid((high - low + 1).max(1))
}
