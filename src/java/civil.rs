//! Conversion between Calendar dates and absolute days.

pub const CUTOVER: i64 = -141_427;
pub const MILLIS_PER_DAY: i64 = 86_400_000;

pub fn civil(days: i64, cutover: i64) -> (i64, i64, i64) {
    if days < cutover {
        let julian = days + 2_440_588 + 32_082;
        let years = (4 * julian + 3).div_euclid(1461);
        let rest = julian - (1461 * years).div_euclid(4);
        let months = (5 * rest + 2) / 153;
        return (
            years - 4800 + months / 10,
            months + 3 - months / 10 * 12,
            rest - (153 * months + 2) / 5 + 1,
        );
    }
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day = shifted.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let yearly_day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * yearly_day + 2) / 153;
    let calendar_month = month + if month < 10 { 3 } else { -9 };
    (
        year + era * 400 + i64::from(calendar_month <= 2),
        calendar_month,
        yearly_day - (153 * month + 2) / 5 + 1,
    )
}

pub fn on_calendar(year: i64, month: i64, day: i64, gregorian: bool) -> i64 {
    let shift = i64::from(month <= 2);
    let year = year + 4800 - shift;
    let month = month + 12 * shift - 3;
    let julian = day + (153 * month + 2) / 5 + year * 365 + year.div_euclid(4);
    let jdn = if gregorian {
        julian - year.div_euclid(100) + year.div_euclid(400) - 32_045
    } else {
        julian - 32_083
    };
    jdn - 2_440_588
}

pub fn period_start(year: i64, month: i64, cutover: i64) -> i64 {
    let julian = on_calendar(year, month, 1, false);
    if julian < cutover {
        julian
    } else {
        on_calendar(year, month, 1, true).max(cutover)
    }
}

pub fn weekday(day: i64) -> i64 {
    (day + 4).rem_euclid(7) + 1
}

pub fn week_start(day: i64, first_day: i64, min_days: i64) -> i64 {
    let offset = (weekday(day) - first_day).rem_euclid(7);
    day - offset + if 7 - offset < min_days { 7 } else { 0 }
}

pub fn month_length(year: i64, month: i64, gregorian: bool) -> i64 {
    let next_year = year + i64::from(month == 12);
    let next_month = month % 12 + 1;
    on_calendar(next_year, next_month, 1, gregorian) - on_calendar(year, month, 1, gregorian)
}
