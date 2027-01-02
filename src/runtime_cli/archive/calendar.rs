//! Mutable native state for Calendar and GregorianCalendar.

use crate::runtime_cli::MutexExt;
pub(super) use unjw::java::civil;
mod builder;
mod names;
mod description;
mod protected;
mod date;
mod date_parse;
pub(super) mod parse;
mod roll;

use std::{cmp::Ordering, sync::Mutex};

use unjw::wasm::archive_runtime::{Import, MODULE, calendar as abi};
use jiff::{
    Timestamp,
    tz::{AmbiguousOffset, TimeZone},
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef, error::Context};

use self::civil::{
    MILLIS_PER_DAY as DAY, civil, month_length, on_calendar, period_start, week_start, weekday,
};
use super::{Runtime, date_format, legacy_time_zone, locale};

use crate::runtime_cli::archive::Handle;
type CalendarResult<T> = std::result::Result<T, i32>;

const ERA: usize = 0;
const YEAR: usize = 1;
const MONTH: usize = 2;
const WEEK_OF_YEAR: usize = 3;
const WEEK_OF_MONTH: usize = 4;
const DAY_OF_MONTH: usize = 5;
const DAY_OF_YEAR: usize = 6;
const DAY_OF_WEEK: usize = 7;
const DAY_OF_WEEK_IN_MONTH: usize = 8;
const AM_PM: usize = 9;
const HOUR: usize = 10;
const HOUR_OF_DAY: usize = 11;
const MINUTE: usize = 12;
const SECOND: usize = 13;
const MILLISECOND: usize = 14;
const ZONE_OFFSET: usize = 15;
const DST_OFFSET: usize = 16;
const FIELD_COUNT: usize = 17;

const HOUR_MILLIS: i64 = 3_600_000;
const MINUTE_MILLIS: i64 = 60_000;

const MINIMUM: [i64; FIELD_COUNT] = [
    0,
    1,
    0,
    1,
    0,
    1,
    1,
    1,
    1,
    0,
    0,
    0,
    0,
    0,
    0,
    -13 * HOUR_MILLIS,
    0,
];
const MAXIMUM: [i64; FIELD_COUNT] = [
    1,
    292_278_994,
    11,
    53,
    6,
    31,
    366,
    7,
    6,
    1,
    11,
    23,
    59,
    59,
    999,
    14 * HOUR_MILLIS,
    2 * HOUR_MILLIS,
];
const LEAST_MAXIMUM: [i64; FIELD_COUNT] = [
    1,
    292_269_054,
    11,
    52,
    4,
    28,
    365,
    7,
    4,
    1,
    11,
    23,
    59,
    59,
    999,
    14 * HOUR_MILLIS,
    20 * MINUTE_MILLIS,
];

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    builder::link(linker)?;
    names::link(linker)?;
    description::link(linker)?;
    protected::link(linker)?;
    date::link(linker, runtime)?;
    date_parse::link(linker, runtime)?;
    linker.func_wrap(
        MODULE,
        Import::CalendarNewZone.name(),
        move |mut caller: Caller<'_, T>,
              location: Option<Rooted<StructRef>>,
              zone: legacy_time_zone::Handle,
              release: i32,
              kind: i32,
              time: i64|
              -> Result<Handle> {
            let parts = location.as_ref()
                .map(|value| locale::decimal_locale(&mut caller, value))
                .transpose()?
                .unwrap_or_else(|| locale::default_format_locale(runtime(caller.data_mut()), true));
            let symbols = date_format::symbols(release, &parts);
            let zone = legacy_time_zone::state(&caller, &zone)?;
            let mut calendar = Calendar::new(zone, symbols, kind, time);
            if kind == abi::FACTORY {
                let extension = location.as_ref()
                    .map(|value| locale::calendar_type(&mut caller, value))
                    .transpose()?.flatten();
                if extension.as_deref().map_or(parts[0] == "th" && parts[2] == "TH", |ca| ca == "buddhist") {
                    calendar.kind = abi::builder::BUDDHIST;
                } else if extension.as_deref() == Some("japanese") {
                    calendar.kind = abi::builder::JAPANESE;
                }
            }
            ExternRef::new(&mut caller, Mutex::new(calendar))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CalendarCopy.name(),
        |mut caller: Caller<'_, T>, handle: Handle| -> Result<Handle> {
            let copy = state(&caller, &handle)?.lock_unpoisoned().clone();
            ExternRef::new(&mut caller, Mutex::new(copy))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CalendarCopyZone.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         zone: legacy_time_zone::Handle|
         -> Result<Handle> {
            let mut copy = state(&caller, &handle)?.lock_unpoisoned().clone();
            copy.zone = legacy_time_zone::state(&caller, &zone)?;
            ExternRef::new(&mut caller, Mutex::new(copy))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CalendarSetZone.name(),
        |caller: Caller<'_, T>, handle: Handle, zone: legacy_time_zone::Handle| -> Result<()> {
            let zone = legacy_time_zone::state(&caller, &zone)?;
            let mut calendar = state(&caller, &handle)?.lock_unpoisoned();
            calendar.zone = zone;
            calendar.complete = false;
            calendar.partial = false;
            calendar.all_fields = false;
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CalendarOp.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         op: i32,
         field: i32,
         value: i64|
         -> Result<(i64, i32)> {
            let mut state = state(&caller, &handle)?.lock_unpoisoned();
            Ok(match state.operation(op, field, value) {
                Ok(value) => (value, abi::OK),
                Err(status) => (0, status),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CalendarCompare.name(),
        |caller: Caller<'_, T>, a: Handle, b: Handle, op: i32| -> Result<(i32, i32)> {
            // Release each lock before opening the next handle, including self-comparisons.
            let a = state(&caller, &a)?.lock_unpoisoned().clone();
            let b = state(&caller, &b)?.lock_unpoisoned().clone();
            if op != abi::COMPARE_TIME {
                let a_zone = a.zone.lock_unpoisoned().clone();
                let b_zone = b.zone.lock_unpoisoned().clone();
                let equal = a.kind == b.kind
                    && a.lenient == b.lenient
                    && a.first_day == b.first_day
                    && a.min_days == b.min_days
                    && a_zone.same_zone(&b_zone)
                    && (op != abi::EQUAL_GREGORIAN || a.cutover == b.cutover)
                    && a.compare(&b).is_ok_and(|order| order == Ordering::Equal);
                return Ok((i32::from(equal), abi::OK));
            }
            Ok(match a.compare(&b) {
                Ok(order) => (order as i32, abi::OK),
                Err(status) => (0, status),
            })
        },
    )?;
    Ok(())
}

fn state<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Mutex<Calendar>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid Calendar handle")
}

#[derive(Clone)]
struct Calendar {
    kind: i32,
    zone: legacy_time_zone::Shared,
    cutover: i64,
    lenient: bool,
    first_day: i64,
    min_days: i64,
    time: Option<i64>,
    last_time: i64,
    partial: bool,
    all_fields: bool,
    complete: bool,
    fields: [i64; FIELD_COUNT],
    stamps: [u64; FIELD_COUNT],
    next_stamp: u64,
}

pub(super) fn legacy_date_parts(runtime: &Runtime, millis: i64) -> [i32; 6] {
    let calendar = legacy_default_calendar(runtime);
    let fields = calendar.fields_at(millis, [None; 2]);
    let year = if fields[ERA] == 0 {
        1 - fields[YEAR]
    } else {
        fields[YEAR]
    };
    [
        year as i32,
        fields[MONTH] as i32 + 1,
        fields[DAY_OF_MONTH] as i32,
        fields[HOUR_OF_DAY] as i32,
        fields[MINUTE] as i32,
        fields[SECOND] as i32,
    ]
}

pub(super) fn legacy_date_millis(runtime: &Runtime, parts: [i32; 6]) -> Result<i64> {
    resolve_parts(legacy_default_calendar(runtime), parts)
}

fn resolve_parts(mut calendar: Calendar, parts: [i32; 6]) -> Result<i64> {
    let [year, month, day, hour, minute, second] = parts.map(i64::from);
    let (era, year) = if year > 0 { (1, year) } else { (0, 1 - year) };
    for (field, value) in [
        (ERA, era),
        (YEAR, year),
        (MONTH, month - 1),
        (DAY_OF_MONTH, day),
        (HOUR_OF_DAY, hour),
        (MINUTE, minute),
        (SECOND, second),
    ] {
        calendar.set(field, value);
    }
    calendar
        .resolve()
        .map_err(|code| wasmtime::format_err!("could not resolve legacy Java date ({code})"))
}

fn legacy_default_calendar(runtime: &Runtime) -> Calendar {
    let zone = runtime
        .legacy_time_zone_default
        .clone()
        .unwrap_or_else(|| legacy_time_zone::shared(date_format::default_zone(runtime)));
    Calendar::empty(zone, 1, 1)
}

impl Calendar {
    fn new(
        zone: legacy_time_zone::Shared,
        symbols: &date_format::Symbols,
        kind: i32,
        time: i64,
    ) -> Self {
        let mut calendar = Self::empty(zone, symbols.first_day, symbols.min_days);
        if kind != abi::EMPTY_GREGORIAN {
            calendar.set_time(time);
        }
        calendar
    }

    fn empty(zone: legacy_time_zone::Shared, first_day: i64, min_days: i64) -> Self {
        Self {
            zone,
            kind: abi::builder::GREGORY,
            cutover: civil::CUTOVER * DAY,
            lenient: true,
            first_day,
            min_days,
            time: None,
            last_time: 0,
            partial: false,
            all_fields: false,
            complete: false,
            fields: [0; FIELD_COUNT],
            stamps: [0; FIELD_COUNT],
            next_stamp: 2,
        }
    }

    fn operation(&mut self, op: i32, field: i32, value: i64) -> CalendarResult<i64> {
        match op {
            abi::KIND => return Ok(i64::from(self.kind)),
            abi::COMPLETE => self.complete()?,
            abi::COMPUTE_TIME => {
                self.invalidate();
                self.resolve()?;
            }
            abi::COMPUTE_FIELDS => {
                let time = self.time.unwrap_or(self.last_time);
                self.fields = self.fields_at(time, self.explicit_offsets());
                self.stamps.fill(1);
                self.complete = true;
            }
            abi::RAW_FIELD | abi::FIELD | abi::SET_FIELD | abi::CLEAR_FIELD | abi::IS_SET => {
                if op == abi::FIELD {
                    self.complete()?;
                }
                let field = usize::try_from(field)
                    .ok()
                    .filter(|&field| field < FIELD_COUNT)
                    .ok_or(abi::INVALID_FIELD)?;
                match op {
                    abi::RAW_FIELD | abi::FIELD => return Ok(self.display_field(field)),
                    abi::SET_FIELD => self.set_public(field, value)?,
                    abi::CLEAR_FIELD => {
                        self.fields[field] = 0;
                        self.stamps[field] = 0;
                        self.invalidate();
                    }
                    abi::IS_SET => return Ok(i64::from(self.stamps[field] != 0)),
                    _ => unreachable!(),
                }
            }
            abi::CLEAR => {
                self.fields.fill(0);
                self.stamps.fill(0);
                self.invalidate();
            }
            abi::TIME => return self.resolve(),
            abi::SET_TIME => self.set_time(value),
            abi::LENIENT => return Ok(i64::from(self.lenient)),
            abi::SET_LENIENT => self.lenient = value != 0,
            abi::FIRST_DAY => return Ok(self.first_day),
            abi::SET_FIRST_DAY => {
                self.first_day = value;
                self.update_weeks();
            }
            abi::MIN_DAYS => return Ok(self.min_days),
            abi::SET_MIN_DAYS => {
                self.min_days = value;
                self.update_weeks();
            }
            abi::CUTOVER => return Ok(self.cutover),
            abi::SET_CUTOVER => {
                self.complete()?;
                self.cutover = value;
                self.complete = false;
            }
            abi::LEAP => {
                let cutover = self.cutover_day();
                let (gregorian_year, month, _) = civil(cutover, i64::MIN);
                let julian_year = civil(cutover - 1, i64::MAX).0;
                let gregorian = value > gregorian_year
                    || (value == gregorian_year && (gregorian_year != julian_year || month < 3));
                return Ok(i64::from(month_length(value, 2, gregorian) == 29));
            }
            abi::ADD => self.add(field, value)?,
            abi::ROLL => self.roll(field, value)?,
            abi::WEEK_YEAR | abi::WEEKS_IN_YEAR => {
                let time = if op == abi::WEEK_YEAR {
                    self.complete()?;
                    self.time.expect("complete calendar")
                } else {
                    self.normalized_time()?
                };
                let day = self.local_day(time);
                let (year, _, _) = civil(day, self.cutover_day());
                let year = self.week_year(day, year);
                if op == abi::WEEK_YEAR {
                    return Ok(year);
                }
                return Ok((self.year_week(year + 1) - self.year_week(year)) / 7);
            }
            abi::SET_WEEK_DATE => self.set_week_date(field as i64, value)?,
            abi::INIT_HOUR => {
                self.fields[AM_PM] = i64::from((12..=23).contains(&value));
                self.fields[HOUR] = value - self.fields[AM_PM] * 12;
                self.stamps[AM_PM] = 1;
                self.stamps[HOUR] = 1;
            }
            abi::MINIMUM..=abi::ACTUAL_MAXIMUM => {
                let field = usize::try_from(field)
                    .ok()
                    .filter(|&field| field < FIELD_COUNT)
                    .ok_or(abi::INVALID_FIELD)?;
                return self.limit(op, field);
            }
            abi::HASH => {
                let time = self.normalized_time()?;
                let clock_hash = (time ^ (time >> 32)) as i32;
                let zone = self.zone.lock_unpoisoned().raw_at(Timestamp::UNIX_EPOCH) as i32;
                let settings = i32::from(self.lenient)
                    | (self.first_day as i32) << 1
                    | (self.min_days as i32) << 4
                    | zone << 7;
                let mut hash = clock_hash ^ settings;
                if field != 0 {
                    hash ^= (self.cutover_day() + 719_163) as i32;
                }
                return Ok(i64::from(hash));
            }
            _ => unreachable!("unknown Calendar operation"),
        }
        Ok(0)
    }

    fn limit(&self, op: i32, field: usize) -> CalendarResult<i64> {
        let cutover = self.cutover_day();
        let (cutover_year, cutover_month, _) = civil(cutover, cutover);
        let varies = matches!(
            field,
            YEAR | MONTH
                | WEEK_OF_YEAR
                | WEEK_OF_MONTH
                | DAY_OF_MONTH
                | DAY_OF_YEAR
                | DAY_OF_WEEK_IN_MONTH
        );
        let value = match op {
            abi::GREATEST_MINIMUM if field == DAY_OF_MONTH => {
                self.minimum_day(cutover_year, cutover_month)
            }
            abi::ACTUAL_MINIMUM if field == DAY_OF_MONTH => {
                let day = self.local_day(self.normalized_time()?);
                let (year, month, _) = civil(day, cutover);
                self.minimum_day(year, month)
            }
            abi::MAXIMUM if varies && cutover_year <= 200 => self
                .actual_maximum(field, self.cutover)
                .max(self.actual_maximum(field, self.cutover.wrapping_sub(1)))
                .max(MAXIMUM[field]),
            abi::LEAST_MAXIMUM if varies => self
                .actual_maximum(field, self.cutover)
                .min(self.actual_maximum(field, self.cutover.wrapping_sub(1)))
                .min(LEAST_MAXIMUM[field]),
            abi::ACTUAL_MAXIMUM if varies => self.actual_maximum(field, self.normalized_time()?),
            abi::ACTUAL_MAXIMUM | abi::MAXIMUM => MAXIMUM[field],
            abi::LEAST_MAXIMUM => LEAST_MAXIMUM[field],
            _ => MINIMUM[field],
        };
        if self.kind == abi::builder::BUDDHIST && field == YEAR
            && matches!(op, abi::MAXIMUM | abi::LEAST_MAXIMUM | abi::ACTUAL_MAXIMUM)
        {
            return Ok(value + 543);
        }
        Ok(value)
    }

    fn compare(&self, other: &Self) -> CalendarResult<Ordering> {
        let other_time = other.normalized_time()?;
        Ok(self.normalized_time()?.cmp(&other_time))
    }

    fn normalized_time(&self) -> CalendarResult<i64> {
        if let Some(time) = self.time {
            Ok(time)
        } else {
            let mut copy = self.clone();
            copy.lenient = true;
            copy.resolve()
        }
    }

    fn minimum_day(&self, year: i64, month: i64) -> i64 {
        let cutover = self.cutover_day();
        civil(period_start(year, month, cutover), cutover).2
    }

    fn actual_maximum(&self, field: usize, instant: i64) -> i64 {
        let cutover = self.cutover_day();
        let day = self.local_day(instant);
        let (year, month, _) = civil(day, cutover);
        let year_start = period_start(year, 1, cutover);
        let year_end = period_start(year + 1, 1, cutover);
        let month_start = period_start(year, month, cutover);
        let next_month = month % 12 + 1;
        let next_year = year + i64::from(next_month == 1);
        let month_end = period_start(next_year, next_month, cutover);
        match field {
            YEAR => self.maximum_year(instant, year > 0),
            MONTH => civil(year_end - 1, cutover).1 - 1,
            WEEK_OF_YEAR => (self.week_start(year_end) - self.week_start(year_start)) / 7,
            WEEK_OF_MONTH => {
                let cutover_year = civil(cutover, cutover).0;
                let last_julian_year = civil(cutover - 1, cutover).0;
                let last_day = if year == cutover_year || year == last_julian_year {
                    day + (month_end - 1 - day).div_euclid(7) * 7
                } else {
                    month_end - 1
                };
                (last_day - self.week_start(month_start)).div_euclid(7) + 1
            }
            DAY_OF_MONTH => civil(month_end - 1, cutover).2,
            DAY_OF_YEAR => year_end - year_start,
            DAY_OF_WEEK_IN_MONTH => {
                let first = month_start + (day - month_start).rem_euclid(7);
                (month_end - first + 6) / 7
            }
            _ => MAXIMUM[field],
        }
    }

    fn maximum_year(&self, instant: i64, common_era: bool) -> i64 {
        let fields = self.fields_at(instant, self.explicit_offsets());
        let offset = year_offset(&fields);
        if common_era {
            let end = self.fields_at(i64::MAX, [None; 2]);
            end[YEAR] - i64::from(offset > year_offset(&end))
        } else {
            let [raw, dst] = self.offsets(i64::MIN, [None; 2]);
            let local = i128::from(i64::MIN) + i128::from(raw + dst);
            let day = local.div_euclid(i128::from(DAY)) as i64;
            let gregorian = instant >= self.cutover;
            let system = if gregorian { i64::MIN } else { i64::MAX };
            let year = civil(day, system).0;
            let first = on_calendar(year, 1, 1, gregorian);
            let end = (day - first) * DAY + local.rem_euclid(i128::from(DAY)) as i64;
            1 - year - i64::from(offset < end)
        }
    }

    fn cutover_day(&self) -> i64 {
        self.cutover.div_euclid(DAY) + i64::from(self.cutover == i64::MAX)
    }

    fn invalidate(&mut self) {
        self.time = None;
        self.partial = false;
        self.all_fields = false;
        self.complete = false;
    }

    fn set(&mut self, field: usize, value: i64) {
        if self.time.is_some() && !self.complete {
            self.complete().expect("resolved calendar time");
        }
        // set() invalidates the instant but retains areAllFieldsSet until
        // the next normalization. clear() resets both field flags.
        let all = self.complete || self.all_fields;
        self.invalidate();
        self.all_fields = all;
        self.fields[field] = value;
        self.stamps[field] = self.next_stamp;
        self.next_stamp += 1;
    }

    fn complete(&mut self) -> CalendarResult<()> {
        let time = self.resolve()?;
        if !self.complete {
            let zone = self.explicit_offsets();
            self.fields = self.fields_at(time, zone);
            self.stamps.fill(1);
            self.complete = true;
        }
        Ok(())
    }

    fn set_time(&mut self, time: i64) {
        self.time = Some(time);
        self.fields = self.fields_at(time, [None; 2]);
        self.stamps.fill(1);
        self.complete = true;
    }

    fn update_weeks(&mut self) {
        let Some(time) = self.time else {
            return;
        };
        let fields = self.fields_at(time, self.explicit_offsets());
        for field in [WEEK_OF_YEAR, WEEK_OF_MONTH] {
            if self.stamps[field] == 1 {
                self.fields[field] = fields[field];
            }
        }
    }

    fn year_week(&self, year: i64) -> i64 {
        self.week_start(period_start(year, 1, self.cutover_day()))
    }

    fn week_start(&self, day: i64) -> i64 {
        week_start(day, self.first_day, self.min_days)
    }

    fn week_year(&self, day: i64, year: i64) -> i64 {
        if day < self.year_week(year) {
            year - 1
        } else if day >= self.year_week(year + 1) {
            year + 1
        } else {
            year
        }
    }

    fn offsets(&self, instant: i64, overrides: [Option<i64>; 2]) -> [i64; 2] {
        let [raw, dst] = self.zone.lock_unpoisoned().offsets(instant);
        [overrides[0].unwrap_or(raw), overrides[1].unwrap_or(dst)]
    }

    fn explicit_offsets(&self) -> [Option<i64>; 2] {
        [ZONE_OFFSET, DST_OFFSET]
            .map(|field| (self.stamps[field] > 1).then_some(self.fields[field]))
    }

    fn local_day(&self, instant: i64) -> i64 {
        let total_offset: i64 = self
            .offsets(instant, self.explicit_offsets())
            .into_iter()
            .sum();
        (i128::from(instant) + i128::from(total_offset)).div_euclid(i128::from(DAY)) as i64
    }

    fn fields_at(&self, instant: i64, overrides: [Option<i64>; 2]) -> [i64; FIELD_COUNT] {
        let [raw, dst] = self.offsets(instant, overrides);
        let local = i128::from(instant) + i128::from(raw + dst);
        let day = local.div_euclid(i128::from(DAY)) as i64;
        let time = local.rem_euclid(i128::from(DAY)) as i64;
        let cutover = self.cutover_day();
        let (year, month, dom) = civil(day, cutover);
        let year_start = period_start(year, 1, cutover);
        let month_start = period_start(year, month, cutover);
        let week_year = self.week_year(day, year);
        let hour = time / HOUR_MILLIS;
        [
            i64::from(year > 0),
            if year > 0 { year } else { 1 - year },
            month - 1,
            (day - self.year_week(week_year)).div_euclid(7) + 1,
            (day - self.week_start(month_start)).div_euclid(7) + 1,
            dom,
            day - year_start + 1,
            weekday(day),
            (day - month_start) / 7 + 1,
            hour / 12,
            hour % 12,
            hour,
            time / MINUTE_MILLIS % 60,
            time / 1000 % 60,
            time % 1000,
            raw,
            dst,
        ]
    }

    fn resolve(&mut self) -> CalendarResult<i64> {
        if let Some(time) = self.time {
            return Ok(time);
        }

        if !self.lenient {
            for (field, &stamp) in self.stamps.iter().enumerate() {
                if stamp > 1
                    && !(MINIMUM[field]..=self.limit(abi::MAXIMUM, field)?)
                        .contains(&self.fields[field])
                {
                    return Err(abi::INVALID_DATE);
                }
            }
        }
        let era = self.value(ERA, 1);
        let year = self.value(YEAR, 1970);
        let year = match era {
            0 => 1 - year,
            1 => year,
            _ => return Err(abi::INVALID_DATE),
        };
        let hours = self.selected_hour();
        let local_millis = hours * HOUR_MILLIS
            + self.fields[MINUTE] * MINUTE_MILLIS
            + self.fields[SECOND] * 1000
            + self.fields[MILLISECOND];
        let carry = local_millis.div_euclid(DAY);
        let in_day = local_millis.rem_euclid(DAY);
        let date = self.selected_date();
        let cutover = self.cutover_day();
        let gregorian = self.date_day(date, year, true) + carry;
        let julian = self.date_day(date, year, false) + carry;
        let absolute = if gregorian >= cutover {
            gregorian
        } else {
            julian
        };
        let overrides = self.explicit_offsets();
        let time = self.resolve_wall(absolute, in_day, overrides);
        let normalized = self.fields_at(time, overrides);
        if !self.lenient {
            for (field, &stamp) in self.stamps.iter().enumerate() {
                if stamp <= 1 || self.fields[field] == normalized[field] {
                    continue;
                }
                // YEAR selects the week year when resolving WEEK_OF_YEAR.
                // Keep the actual civil year in the resulting fields.
                if field == YEAR && date == WEEK_OF_YEAR {
                    let day = self.local_day(time);
                    if self.week_year(day, civil(day, cutover).0) == year {
                        continue;
                    }
                }
                return Err(abi::INVALID_DATE);
            }
        }
        // GregorianCalendar normalizes related fields together, leaving
        // the original set of stamps intact until complete() runs.
        let selected = |indices: &[usize]| indices.iter().any(|&i| self.stamps[i] != 0);
        let civil = date != DAY_OF_YEAR && date != WEEK_OF_YEAR
            || selected(&[MONTH, DAY_OF_MONTH, DAY_OF_WEEK]);
        let weeks = selected(&[WEEK_OF_YEAR, WEEK_OF_MONTH, DAY_OF_YEAR, DAY_OF_WEEK_IN_MONTH]);
        let clock = selected(&[HOUR, HOUR_OF_DAY, AM_PM, MINUTE, SECOND, MILLISECOND]);
        let zone = selected(&[ZONE_OFFSET, DST_OFFSET]);
        for (field, value) in normalized.into_iter().enumerate() {
            if match field {
                ERA | YEAR => true,
                MONTH | DAY_OF_MONTH | DAY_OF_WEEK => civil,
                WEEK_OF_YEAR | WEEK_OF_MONTH | DAY_OF_YEAR | DAY_OF_WEEK_IN_MONTH => weeks,
                ZONE_OFFSET | DST_OFFSET => zone,
                _ => clock,
            } {
                self.fields[field] = value;
            }
        }
        self.partial = true;
        self.all_fields = false;
        self.time = Some(time);
        Ok(time)
    }

    fn resolve_wall(&self, day: i64, in_day: i64, overrides: [Option<i64>; 2]) -> i64 {
        let zone = self.zone.lock_unpoisoned();
        if zone.is_simple() {
            // GregorianCalendar queries non-IANA zones using local standard time.
            let wall = day.wrapping_mul(DAY).wrapping_add(in_day);
            let raw = overrides[0].unwrap_or_else(|| i64::from(zone.raw_offset()));
            let standard = wall.wrapping_sub(raw);
            let dst = overrides[1].unwrap_or_else(|| zone.offsets(standard)[1]);
            return standard.wrapping_sub(dst);
        }
        let adjustment = i64::from(zone.adjustment);
        let shifted = in_day - adjustment;
        resolve_wall(
            &zone.zone,
            day + shifted.div_euclid(DAY),
            shifted.rem_euclid(DAY),
            [overrides[0].map(|raw| raw - adjustment), overrides[1]],
        )
    }

    fn value(&self, field: usize, default: i64) -> i64 {
        if self.stamps[field] == 0 {
            default
        } else {
            self.fields[field]
        }
    }

    fn selected_hour(&self) -> i64 {
        let stamp = self.stamps;
        let combined = combined_stamp(stamp[HOUR], stamp[AM_PM]);
        if stamp[HOUR_OF_DAY] >= combined && stamp[HOUR_OF_DAY] != 0 {
            self.fields[HOUR_OF_DAY]
        } else {
            self.fields[HOUR] + 12 * self.fields[AM_PM]
        }
    }

    fn selected_date(&self) -> usize {
        let stamp = self.stamps;
        let dom = stamp[DAY_OF_MONTH];
        let doy = stamp[DAY_OF_YEAR];
        let dow = stamp[DAY_OF_WEEK];
        let mut wom = combined_stamp(stamp[WEEK_OF_MONTH], dow);
        let mut dowim = combined_stamp(stamp[DAY_OF_WEEK_IN_MONTH], dow);
        let mut woy = combined_stamp(stamp[WEEK_OF_YEAR], dow);
        let mut best = dom.max(doy).max(wom).max(dowim).max(woy);
        if best == 0 {
            wom = stamp[WEEK_OF_MONTH];
            dowim = stamp[DAY_OF_WEEK_IN_MONTH].max(dow);
            woy = stamp[WEEK_OF_YEAR];
            best = wom.max(dowim).max(woy);
        }
        if best == dom {
            DAY_OF_MONTH
        } else if (best == wom && stamp[WEEK_OF_MONTH] >= stamp[WEEK_OF_YEAR])
            || (best == dowim && stamp[DAY_OF_WEEK_IN_MONTH] >= stamp[WEEK_OF_YEAR])
        {
            if dowim != best
                || (wom == dowim && stamp[WEEK_OF_MONTH] >= stamp[DAY_OF_WEEK_IN_MONTH])
            {
                WEEK_OF_MONTH
            } else {
                DAY_OF_WEEK_IN_MONTH
            }
        } else if best == doy {
            DAY_OF_YEAR
        } else {
            WEEK_OF_YEAR
        }
    }

    fn date_day(&self, field: usize, year: i64, gregorian: bool) -> i64 {
        let dow = self.value(DAY_OF_WEEK, self.first_day);
        let offset = (dow - self.first_day).rem_euclid(7);
        if field == DAY_OF_YEAR || field == WEEK_OF_YEAR {
            let start = period_start(year, 1, self.cutover_day());
            return if field == DAY_OF_YEAR {
                start + self.value(DAY_OF_YEAR, 1) - 1
            } else {
                self.week_start(start) + (self.value(WEEK_OF_YEAR, 1) - 1) * 7 + offset
            };
        }

        let month = self.fields[MONTH];
        let year = year + month.div_euclid(12);
        let month = month.rem_euclid(12) + 1;
        let first = on_calendar(year, month, 1, gregorian);
        match field {
            DAY_OF_MONTH => first + self.value(DAY_OF_MONTH, 1) - 1,
            WEEK_OF_MONTH => self.week_start(first) + (self.fields[WEEK_OF_MONTH] - 1) * 7 + offset,
            DAY_OF_WEEK_IN_MONTH => {
                let occurrence = self.value(DAY_OF_WEEK_IN_MONTH, 1);
                if occurrence >= 0 {
                    first + (dow - weekday(first)).rem_euclid(7) + (occurrence - 1) * 7
                } else {
                    let last = first + month_length(year, month, gregorian) - 1;
                    last - (weekday(last) - dow).rem_euclid(7) + (occurrence + 1) * 7
                }
            }
            _ => unreachable!("calendar date fields"),
        }
    }

    fn set_week_date(&mut self, year: i64, packed: i64) -> CalendarResult<()> {
        let dow = packed >> 32;
        let week = i64::from(packed as i32);
        if !(1..=7).contains(&dow) {
            return Err(abi::INVALID_DATE);
        }
        let current = self.local_day(self.normalized_time()?);
        let current_year = civil(current, self.cutover_day()).0;
        let absolute_year = if current_year > 0 { year } else { 1 - year };
        let day =
            self.year_week(absolute_year) + (week - 1) * 7 + (dow - self.first_day).rem_euclid(7);
        let (target_year, month, dom) = civil(day, self.cutover_day());
        if !self.lenient && self.week_year(day, target_year) != year {
            return Err(abi::INVALID_DATE);
        }

        self.set(ERA, i64::from(target_year > 0));
        self.set(
            YEAR,
            if target_year > 0 {
                target_year
            } else {
                1 - target_year
            },
        );
        self.set(MONTH, month - 1);
        self.set(DAY_OF_MONTH, dom);
        self.fields[WEEK_OF_YEAR] = week;
        self.complete()
    }

    fn clock_millis(&self) -> i64 {
        self.fields[HOUR_OF_DAY] * HOUR_MILLIS
            + self.fields[MINUTE] * MINUTE_MILLIS
            + self.fields[SECOND] * 1000
            + self.fields[MILLISECOND]
    }

    fn add(&mut self, field: i32, amount: i64) -> CalendarResult<()> {
        if amount == 0 {
            return Ok(());
        }
        let field = usize::try_from(field)
            .ok()
            .filter(|&field| field < ZONE_OFFSET)
            .ok_or(abi::INVALID_DATE)?;
        self.complete()?;
        let time = self.time.expect("complete calendar");
        let old_offset = self.fields[ZONE_OFFSET] + self.fields[DST_OFFSET];
        let day = (i128::from(time) + i128::from(old_offset)).div_euclid(i128::from(DAY)) as i64;
        match field {
            ERA | YEAR | MONTH => {
                let (mut year, mut month, dom) = civil(day, self.cutover_day());
                match field {
                    ERA => {
                        let era = (self.fields[ERA] + amount).clamp(0, 1);
                        if era != self.fields[ERA] {
                            year = 1 - year;
                        }
                    }
                    YEAR => year += amount,
                    MONTH => {
                        let months = month - 1 + amount;
                        year += months.div_euclid(12);
                        month = months.rem_euclid(12) + 1;
                    }
                    _ => unreachable!(),
                }
                let mut date = self.clone();
                if field != ERA {
                    let length = month_length(
                        year,
                        month,
                        on_calendar(year, month, dom, true) >= self.cutover_day(),
                    );
                    date.set(DAY_OF_MONTH, dom.min(length));
                }
                date.set(ERA, i64::from(year > 0));
                date.set(YEAR, if year > 0 { year } else { 1 - year });
                date.set(MONTH, month - 1);
                *self = date;
            }
            HOUR | HOUR_OF_DAY | MINUTE | SECOND | MILLISECOND => {
                let unit = match field {
                    HOUR | HOUR_OF_DAY => HOUR_MILLIS,
                    MINUTE => MINUTE_MILLIS,
                    SECOND => 1000,
                    _ => 1,
                };
                self.set_time(time.wrapping_add(amount * unit));
            }
            _ => {
                let delta = match field {
                    WEEK_OF_YEAR | WEEK_OF_MONTH | DAY_OF_WEEK_IN_MONTH => amount * DAY * 7,
                    AM_PM => amount * (DAY / 2),
                    _ => amount * DAY,
                };
                let day = day + (self.clock_millis() + delta).div_euclid(DAY);
                let elapsed = time.wrapping_add(delta);
                let actual_offset: i64 = self.offsets(elapsed, [None; 2]).into_iter().sum();
                let adjusted = elapsed.wrapping_add(old_offset - actual_offset);
                let result = if self.local_day(adjusted) == day {
                    adjusted
                } else {
                    elapsed
                };
                self.set_time(result);
            }
        }
        Ok(())
    }
}

fn year_offset(fields: &[i64; FIELD_COUNT]) -> i64 {
    (fields[DAY_OF_YEAR] - 1) * DAY
        + fields[HOUR_OF_DAY] * HOUR_MILLIS
        + fields[MINUTE] * MINUTE_MILLIS
        + fields[SECOND] * 1000
        + fields[MILLISECOND]
        - fields[ZONE_OFFSET]
        - fields[DST_OFFSET]
}

fn combined_stamp(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 { 0 } else { a.max(b) }
}

pub(super) fn timestamp(millis: i64) -> Timestamp {
    Timestamp::from_millisecond(millis).unwrap_or(if millis < 0 {
        Timestamp::MIN
    } else {
        Timestamp::MAX
    })
}

pub(super) fn standard_offset(zone: &TimeZone, instant: Timestamp) -> i64 {
    let current = zone.to_offset_info(instant);
    if !current.dst().is_dst() {
        return i64::from(current.offset().seconds()) * 1000;
    }
    let preceding = zone
        .preceding(instant)
        .take(4)
        .find(|transition| !transition.dst().is_dst());
    let standard = preceding.or_else(|| {
        zone.following(instant)
            .take(4)
            .find(|transition| !transition.dst().is_dst())
    });
    i64::from(
        standard
            .map_or(current.offset(), |transition| transition.offset())
            .seconds(),
    ) * 1000
}

fn zone_offsets(zone: &TimeZone, millis: i64) -> [i64; 2] {
    // OpenJDK's ZoneInfo transition table starts at 1900-01-01 UTC.
    if millis < -2_208_988_800_000 {
        return [standard_offset(zone, Timestamp::now()), 0];
    }
    let instant = timestamp(millis);
    let total = i64::from(zone.to_offset(instant).seconds()) * 1000;
    let raw = standard_offset(zone, instant);
    [raw, total - raw]
}

fn resolve_wall(zone: &TimeZone, day: i64, in_day: i64, overrides: [Option<i64>; 2]) -> i64 {
    let wall = i128::from(day) * i128::from(DAY) + i128::from(in_day);
    let (year, month, date) = civil(day, i64::MIN);
    let datetime = i16::try_from(year).ok().and_then(|year| {
        jiff::civil::DateTime::new(
            year,
            month as i8,
            date as i8,
            (in_day / HOUR_MILLIS) as i8,
            (in_day / MINUTE_MILLIS % 60) as i8,
            (in_day / 1000 % 60) as i8,
            ((in_day % 1000) * 1_000_000) as i32,
        )
        .ok()
    });
    let instant = timestamp(wall.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64);
    let offset = if day < -25_567 {
        standard_offset(zone, Timestamp::now())
    } else {
        let offset = datetime.map_or_else(
            || zone.to_offset(instant),
            |datetime| match zone.to_ambiguous_timestamp(datetime).offset() {
                AmbiguousOffset::Unambiguous { offset } => offset,
                AmbiguousOffset::Gap { before, .. } => before,
                AmbiguousOffset::Fold { after, .. } => after,
            },
        );
        i64::from(offset.seconds()) * 1000
    };
    let total = if overrides == [None; 2] {
        offset
    } else {
        let [raw, dst] = zone_offsets(zone, (wall - i128::from(offset)) as i64);
        overrides[0].unwrap_or(raw) + overrides[1].unwrap_or(dst)
    };
    (wall - i128::from(total)) as i64
}
