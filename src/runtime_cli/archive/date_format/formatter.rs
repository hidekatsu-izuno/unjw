//! Calendar, TemporalAccessor, Date and boxed epoch milliseconds in java.util.Formatter.
use super::*;

pub(in crate::runtime_cli::archive) struct FormatterDate {
    zone: DateZone,
    symbols: &'static Symbols,
    zero: u16,
    release: i32,
    locale: [String; 4],
    names: [OnceLock<Option<String>>; 2],
}

impl FormatterDate {
    pub(in crate::runtime_cli::archive) fn new(
        runtime: &Runtime,
        release: i32,
        location: &[String; 4],
    ) -> Self {
        Self {
            zone: default_zone(runtime),
            release,
            locale: location.clone(),
            names: Default::default(),
            symbols: symbols(release, location),
            zero: message_format::formatter_symbols(release, location).0 as u16,
        }
    }

    // LocalTime has no date or zone. Use its full precision and reject
    // directives that would require inventing either of those fields.
    pub(in crate::runtime_cli::archive) fn render_time(
        &self,
        nanos: i64,
        conversion: u8,
    ) -> Option<Vec<u16>> {
        let time = nanos / 1_000_000;
        let hour = time / 3_600_000;
        let twelve = (hour + 11) % 12 + 1;
        let min = time / 60_000 % 60;
        let sec = time / 1000 % 60;
        let ms = time % 1000;
        let period = self.symbols.am_pm[(hour / 12) as usize];
        let numeric = match conversion {
            b'H' => format!("{hour:02}"),
            b'I' => format!("{twelve:02}"),
            b'k' => hour.to_string(),
            b'l' => twelve.to_string(),
            b'M' => format!("{min:02}"),
            b'S' => format!("{sec:02}"),
            b'L' => format!("{ms:03}"),
            b'N' if self.release == 8 => format!("{ms:03}000000"),
            b'N' => format!("{:09}", nanos % 1_000_000_000),
            b'p' => return Some(period.encode_utf16().collect()),
            b'R' => format!("{hour:02}:{min:02}"),
            b'T' => format!("{hour:02}:{min:02}:{sec:02}"),
            b'r' => {
                let clock = self.digits(&format!("{twelve:02}:{min:02}:{sec:02}"));
                let mut result = Vec::new();
                let period = period.to_uppercase();
                if self.locale[0] == "hu" {
                    result.extend(period.encode_utf16());
                    result.push(32);
                    result.extend(clock);
                } else {
                    result.extend(clock);
                    result.push(32);
                    result.extend(period.encode_utf16());
                }
                return Some(result);
            }
            _ => return None,
        };
        Some(self.digits(&numeric))
    }

    pub(in crate::runtime_cli::archive) fn render(&self, millis: i64, conversion: u8) -> Vec<u16> {
        // Formatter divides signed epoch values toward zero.
        if matches!(conversion, b's' | b'Q') {
            let n = if conversion == b's' {
                millis / 1000
            } else {
                millis
            };
            return self.digits(&n.to_string());
        }
        let instant = Timestamp::from_millisecond(millis).unwrap_or_else(|_| {
            if millis < 0 {
                Timestamp::MIN
            } else {
                Timestamp::MAX
            }
        });
        let zone = self.zone.zone.to_offset_info(instant);
        let seconds = zone.offset().seconds();
        let local = i128::from(millis) + i128::from(seconds) * 1000;
        let epoch_day = local.div_euclid(86_400_000) as i64;
        let time = local.rem_euclid(86_400_000) as i64;
        if let Some(text) = self.render_time(time * 1_000_000, conversion) {
            return text;
        }
        let (civil_year, month, day) = calendar::civil(epoch_day, calendar::CUTOVER);
        let mut year = civil_year;
        let labels = self.symbols;
        if labels.calendar == "buddhist" {
            year += 543;
        }
        if year <= 0 {
            year = 1 - year;
        }
        let weekday = (epoch_day + 4).rem_euclid(7) as usize + 1;
        // TimeZone.SHORT labels can differ from the tzdb abbreviation even
        // for the same instant. Load the versioned table only for %tZ and %tc.
        let short_zone = || {
            if let Some(name) = self.zone.fixed_name.as_deref() {
                return name;
            }
            let dst = usize::from(zone.dst().is_dst());
            self.names[dst]
                .get_or_init(|| {
                    let id = self.zone.zone.iana_name()?;
                    date_symbols::zone_name(self.release, &self.locale, id, 2 * dst, true)
                        .ok()
                        .filter(|name| !name.is_empty())
                })
                .as_deref()
                .unwrap_or(zone.abbreviation())
        };
        if conversion == b'z' {
            return self.digits(&offset_text(seconds, 2));
        }
        self.render_date(
            conversion,
            year,
            month,
            day,
            weekday,
            epoch_day - epoch_first_day(civil_year, 1) + 1,
            time,
            short_zone,
            false,
        )
    }

    pub(in crate::runtime_cli::archive) fn render_fields(
        &self,
        conversion: u8,
        calendar: bool,
        instant: i64,
        zone: Option<&[u16]>,
        fields: &unjw::wasm::archive_runtime::formatter::date::Fields,
    ) -> Option<Vec<u16>> {
        use unjw::wasm::archive_runtime::formatter::date::*;
        let f = fields;
        if matches!(conversion, b'Q' | b's') {
            if calendar {
                return Some(self.render(instant, conversion));
            }
            let n = if conversion == b'Q' {
                f[EPOCH].wrapping_mul(1000).wrapping_add(f[MILLI])
            } else {
                f[EPOCH]
            };
            return Some(self.digits(&n.to_string()));
        }
        if conversion == b'z' {
            return Some(self.digits(&offset_text(f[OFFSET] as i32, 2)));
        }
        if conversion == b'N' {
            // Calendar supplies milliseconds. Formatter multiplies as a Java int.
            let nanos = if self.release == 8 {
                (f[MILLI] as i32).wrapping_mul(1_000_000)
            } else if calendar {
                (f[NANO] as i32).wrapping_mul(1_000_000)
            } else {
                f[NANO] as i32
            };
            return Some(self.digits(&format!("{nanos:09}")));
        }
        let mut hour = f[HOUR];
        if matches!(conversion, b'I' | b'l' | b'r' | b'p') {
            if !(0..=1).contains(&f[AM_PM]) {
                return None;
            }
            hour = f[CLOCK] % 12 + 12 * f[AM_PM];
        }
        if !(0..24).contains(&hour)
            || !(0..60).contains(&f[MINUTE])
            || !(0..60).contains(&f[SECOND])
            || !(0..1000).contains(&f[MILLI])
        {
            return None;
        }
        let millis = ((hour * 60 + f[MINUTE]) * 60 + f[SECOND]) * 1000 + f[MILLI];
        if let Some(result) = self.render_time(millis * 1_000_000, conversion) {
            return Some(result);
        }
        let name = if let Some(zone) = zone {
            let id = String::from_utf16_lossy(zone);
            if id == "Z" || id.starts_with(['+', '-']) || (!calendar && instant == i64::MIN) {
                id
            } else {
                // Formatter maps a regional ZoneId through legacy TimeZone before
                // looking up its localized short name (including the GMT fallback).
                let normalized;
                let id = if calendar {
                    &id
                } else {
                    normalized = String::from_utf16_lossy(legacy_time_zone::lookup(&id).id());
                    &normalized
                };
                let timestamp = if calendar {
                    Timestamp::from_millisecond(instant)
                } else {
                    Timestamp::from_second(instant)
                };
                let daylight = timestamp.is_ok_and(|time| {
                    unjw::wasm::archive_runtime::zoned_date_time::region_rules(id)
                        .is_some_and(|tz| tz.to_offset_info(time).dst().is_dst())
                });
                date_symbols::zone_name(
                    self.release,
                    &self.locale,
                    id,
                    2 * usize::from(daylight),
                    true,
                )
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| id.clone())
            }
        } else {
            String::new()
        };
        if conversion == b'Z' {
            return Some(name.encode_utf16().collect());
        }
        let extended = conversion == b'F' && self.release >= 25;
        let year = if extended { f[ISO_YEAR] } else { f[YEAR] };
        let month = f[MONTH] + i64::from(calendar);
        let weekday = if calendar {
            f[WEEKDAY]
        } else {
            f[WEEKDAY] % 7 + 1
        };
        if !(0..=12).contains(&month) || !(0..=7).contains(&weekday) {
            return None;
        }
        Some(self.render_date(
            conversion,
            year,
            month.max(1),
            f[DAY],
            weekday.max(1) as usize,
            f[ORDINAL],
            millis,
            || name.as_str(),
            extended && !calendar,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn render_date<'a>(
        &self,
        conversion: u8,
        year: i64,
        month: i64,
        day: i64,
        weekday: usize,
        ordinal: i64,
        time: i64,
        short_zone: impl Fn() -> &'a str,
        extended: bool,
    ) -> Vec<u16> {
        let labels = self.symbols;
        let hour = time / 3_600_000;
        let min = time / 60_000 % 60;
        let sec = time / 1000 % 60;
        let short_month = labels.short_months[month as usize - 1];
        let short_day = labels.short_weekdays[weekday];
        let text = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let numeric = match conversion {
            b'Z' => return text(short_zone()),
            b'B' => return text(labels.months[month as usize - 1]),
            b'b' | b'h' => return text(short_month),
            b'A' => return text(labels.weekdays[weekday]),
            b'a' => return text(short_day),
            b'C' => format!("{:02}", year / 100),
            b'Y' => format!("{year:04}"),
            b'y' => format!("{:02}", year % 100),
            b'j' => format!("{ordinal:03}"),
            b'm' => format!("{month:02}"),
            b'd' => format!("{day:02}"),
            b'e' => day.to_string(),
            b'D' => format!("{month:02}/{day:02}/{:02}", year % 100),
            b'F' if extended && year < 0 => {
                format!("-{:04}-{month:02}-{day:02}", year.unsigned_abs())
            }
            b'F' if extended && year > 9999 => format!("+{year}-{month:02}-{day:02}"),
            b'F' => format!("{year:04}-{month:02}-{day:02}"),
            b'c' => {
                let mut result = text(&format!("{short_day} {short_month} "));
                result.extend(self.digits(&format!("{day:02} {hour:02}:{min:02}:{sec:02} ")));
                result.extend(short_zone().encode_utf16());
                result.extend(self.digits(&format!(" {year:04}")));
                return result;
            }
            _ => unreachable!("validated date/time conversion"),
        };
        self.digits(&numeric)
    }

    fn digits(&self, ascii: &str) -> Vec<u16> {
        ascii
            .bytes()
            .map(|b| {
                if b.is_ascii_digit() {
                    self.zero + u16::from(b - b'0')
                } else {
                    u16::from(b)
                }
            })
            .collect()
    }
}
