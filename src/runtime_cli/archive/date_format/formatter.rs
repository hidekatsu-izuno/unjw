//! LocalTime, Date and boxed epoch milliseconds in java.util.Formatter.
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
            let n = if conversion == b's' { millis / 1000 } else { millis };
            return self.digits(&n.to_string());
        }
        let instant = Timestamp::from_millisecond(millis).unwrap_or_else(|_| {
            if millis < 0 { Timestamp::MIN } else { Timestamp::MAX }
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
        let hour = time / 3_600_000;
        let min = time / 60_000 % 60;
        let sec = time / 1000 % 60;
        // TimeZone.SHORT labels can differ from the tzdb abbreviation even
        // for the same instant. Load the versioned table only for %tZ and %tc.
        let short_zone = || {
            if let Some(name) = self.zone.fixed_name.as_deref() {
                return name;
            }
            let dst = usize::from(zone.dst().is_dst());
            self.names[dst].get_or_init(|| {
                let id = self.zone.zone.iana_name()?;
                date_symbols::zone_name(self.release, &self.locale, id, 2 * dst, true)
                    .ok().filter(|name| !name.is_empty())
            }).as_deref().unwrap_or(zone.abbreviation())
        };
        let short_month = labels.short_months[month as usize - 1];
        let short_day = labels.short_weekdays[weekday];
        let text = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let numeric = match conversion {
            b'z' => offset_text(seconds, 2),
            b'Z' => return text(short_zone()),
            b'B' => return text(labels.months[month as usize - 1]),
            b'b' | b'h' => return text(short_month),
            b'A' => return text(labels.weekdays[weekday]),
            b'a' => return text(short_day),
            b'C' => format!("{:02}", year / 100),
            b'Y' => format!("{year:04}"),
            b'y' => format!("{:02}", year % 100),
            b'j' => format!("{:03}", epoch_day - epoch_first_day(civil_year, 1) + 1),
            b'm' => format!("{month:02}"),
            b'd' => format!("{day:02}"),
            b'e' => day.to_string(),
            b'D' => format!("{month:02}/{day:02}/{:02}", year % 100),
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
        ascii.bytes().map(|b| {
            if b.is_ascii_digit() { self.zero + u16::from(b - b'0') } else { u16::from(b) }
        }).collect()
    }
}
