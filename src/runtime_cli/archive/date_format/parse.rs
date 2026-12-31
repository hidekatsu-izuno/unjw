//! Parsing a SimpleDateFormat pattern into ordered Calendar fields.

use super::*;
use crate::runtime_cli::archive::{big_integer::digit, calendar::parse as calendar_parse};
use calendar_parse::{Field, Fields};

type Parsed<T> = std::result::Result<T, usize>;
// Ordinary parse failures carry a Java string index. A null label instead
// raises an exception and leaves the caller's ParsePosition untouched.
const NULL_LABEL: usize = usize::MAX;

pub(in crate::runtime_cli) fn servlet_parse_http_date(input: &[u16]) -> Option<i64> {
    static FORMATS: OnceLock<[Program; 3]> = OnceLock::new();
    let formats = FORMATS.get_or_init(|| {
        let context = servlet_date_context();
        let (start, year) = calendar_parse::century_start(&context.zone, context.symbols);
        // The Servlet reference connector also accepts the two obsolete HTTP dates.
        [
            "EEE, dd MMM yyyy HH:mm:ss z",
            "EEEEEE, dd-MMM-yy HH:mm:ss zzz",
            "EEE MMMM d HH:mm:ss yyyy",
        ]
        .map(|pattern| Program {
            parts: compile(&pattern.encode_utf16().collect::<Vec<_>>())
                .expect("valid HTTP date pattern"),
            context: context.clone(),
            century: (start, year as i32),
        })
    });
    formats
        .iter()
        .find_map(|format| parse_message(format, input).map(|(value, _)| value))
}

pub(super) fn parse_message(format: &Program, input: &[u16]) -> Option<(i64, usize)> {
    let mut parsed = Parser {
        source: input,
        at: 0,
        fields: Vec::new(),
        zone: None,
        preferred: [None; 2],
        ambiguous: None,
        century_year: i64::from(format.century.1),
    };
    parsed.parse(format).ok()?;
    calendar_parse::establish_date(
        &format.context.zone,
        format.context.symbols,
        &parsed.fields,
        parsed.zone,
        parsed.ambiguous,
        format.century.0,
    )
    .ok()
    .map(|value| (value, parsed.at))
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DateCentury.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         calendar: Option<Handle>,
         start: i64|
         -> Result<(i64, i32)> {
            if let Some(calendar) = calendar {
                let year = calendar_parse::explicit_century(&caller, &calendar, start)?;
                return Ok((start, year));
            }
            Ok(program(&caller, &handle)?.century)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyDateParse.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              source: GuestArray,
              calendar: Handle,
              start: i32,
              century: i64,
              century_year: i32|
              -> Result<(i64, i32, i32, Option<GuestArray>)> {
            let input = units(&mut caller, &source)?;
            let format = program(&caller, &handle)?;
            let preferred = if format
                .parts
                .iter()
                .any(|part| matches!(part, Part::Field(b'z' | b'Z', _)))
            {
                let release = format.context.symbols.release;
                [
                    calendar_parse::zone_id(&caller, &calendar, release)?,
                    legacy_time_zone::default_id(runtime(caller.data_mut()), release),
                ]
            } else {
                [None; 2]
            };
            let program = program(&caller, &handle)?;
            if start < 0 && !program.parts.is_empty() {
                return Ok((0, start, -2, None));
            }
            let (century, century_year) = if century_year == i32::MIN {
                program.century
            } else {
                (century, century_year)
            };
            let mut parsed = Parser {
                source: &input,
                at: start as usize,
                fields: Vec::new(),
                zone: None,
                preferred,
                ambiguous: None,
                century_year: i64::from(century_year),
            };
            let syntax = parsed.parse(program);
            if let Some(zone) = parsed.zone {
                if calendar_parse::same_zone(&caller, &calendar, zone)? {
                    parsed.zone = None;
                }
            }
            let end = match syntax {
                Err(NULL_LABEL) => return Ok((0, start, -3, None)),
                Err(index) => (0, start, index as i32),
                Ok(()) => match calendar_parse::establish(
                    &caller,
                    &calendar,
                    &parsed.fields,
                    parsed.zone,
                    parsed.ambiguous,
                    century,
                )? {
                    Ok(value) => (value, parsed.at as i32, -1),
                    Err(_) => (0, start, parsed.at as i32),
                },
            };
            let zone = parsed
                .zone
                .map(|zone| char_array(&mut caller, &source, zone.encode_utf16()))
                .transpose()?;
            Ok((end.0, end.1, end.2, zone))
        },
    )?;
    Ok(())
}

struct Parser<'a> {
    source: &'a [u16],
    at: usize,
    fields: Fields,
    zone: Option<&'static str>,
    preferred: [Option<&'static str>; 2],
    ambiguous: Option<Field>,
    century_year: i64,
}

impl Parser<'_> {
    fn parse(&mut self, program: &Program) -> Parsed<()> {
        let symbols = program.context.symbols;
        let custom = program.context.custom.as_ref().map(|data| &data.labels);
        let standalone = program
            .parts
            .iter()
            .filter(|part| matches!(part, Part::Field(_, _)))
            .count()
            == 1;
        for (index, part) in program.parts.iter().enumerate() {
            let (letter, count) = match part {
                Part::Literal(text) => {
                    for &unit in text {
                        self.take(unit)?;
                    }
                    continue;
                }
                Part::Field(letter, count) => (*letter, *count),
            };
            // A quoted digit also starts a numeric run. Do not let the
            // preceding field consume the literal that follows it.
            let adjacent = match program.parts.get(index + 1) {
                Some(Part::Field(next, width)) => numeric(*next, *width),
                Some(Part::Literal(text)) => text.first().is_some_and(|&u| digit(u, 10).is_some()),
                None => false,
            };
            self.parse_field(letter, count, adjacent, standalone, symbols, custom)?;
        }
        Ok(())
    }

    fn parse_field(
        &mut self,
        letter: u8,
        count: usize,
        adjacent: bool,
        standalone: bool,
        symbols: &Symbols,
        custom: Option<&[date_symbols::Labels; 6]>,
    ) -> Parsed<()> {
        let start = self.at;
        while matches!(self.source.get(self.at), Some(9 | 32)) {
            self.at += 1;
        }
        if self.at >= self.source.len() {
            return Err(self.at);
        }
        if let Some(labels) = custom {
            let named: Option<(Field, &[usize], usize)> = match letter {
                b'G' => Some((Field::Era, &[5], 0)),
                b'M' if count >= 3 => Some((Field::Month, &[0, 1], 0)),
                b'E' => Some((Field::Weekday, &[2, 3], 1)),
                b'a' => Some((Field::AmPm, &[4], 0)),
                _ => None,
            };
            if let Some((field, groups, first)) = named {
                // Within each array Java chooses the first longest match.
                // A match in the long names skips the short names entirely.
                for &group in groups {
                    let mut best = (0, 0);
                    for (i, entry) in labels[group].iter().enumerate().skip(first) {
                        let name = entry.as_deref().ok_or(NULL_LABEL)?;
                        if name.len() > best.0
                            && matches_units(self.source, start, name.iter().copied())
                        {
                            best = (name.len(), i);
                        }
                    }
                    if best.0 != 0 {
                        self.at = start + best.0;
                        self.fields.push((field, best.1 as i64));
                        return Ok(());
                    }
                }
                return Err(self.at);
            }
        }
        let field = match letter {
            b'G' => (Field::Era, self.text(start, &[&symbols.eras], 0)?),
            b'M' | b'L' if count >= 3 => {
                let names: [&[&str]; 2] = if letter == b'L' || standalone {
                    [&symbols.standalone, &symbols.short_standalone]
                } else {
                    [&symbols.months, &symbols.short_months]
                };
                (Field::Month, self.text(start, &names, 0)?)
            }
            b'E' => (
                Field::Weekday,
                self.text(start, &[&symbols.weekdays, &symbols.short_weekdays], 1)?,
            ),
            b'a' => (Field::AmPm, self.text(start, &[symbols.abbreviated_am_pm(), &symbols.am_pm], 0)?),
            b'z' | b'Z' | b'X' => return self.zone(letter, count, start, symbols),
            _ => {
                let number_start = self.at;
                let limit = adjacent.then(|| start.saturating_add(count));
                let mut value = self.integer(limit)?;
                let field = match letter {
                    b'y' => Field::Year,
                    b'Y' => Field::WeekYear,
                    b'M' | b'L' => {
                        value -= 1;
                        Field::Month
                    }
                    b'w' => Field::WeekOfYear,
                    b'W' => Field::WeekOfMonth,
                    b'd' => Field::Day,
                    b'D' => Field::DayOfYear,
                    b'F' => Field::WeekdayInMonth,
                    b'u' => {
                        if (1..=7).contains(&value) {
                            value = value % 7 + 1;
                        } else {
                            value = -value.abs();
                        }
                        Field::Weekday
                    }
                    b'H' | b'k' => {
                        if letter == b'k' && value == 24 {
                            value = 0;
                        }
                        Field::HourOfDay
                    }
                    b'K' | b'h' => {
                        if letter == b'h' && value == 12 {
                            value = 0;
                        }
                        Field::Hour
                    }
                    b'm' => Field::Minute,
                    b's' => Field::Second,
                    b'S' => Field::Millisecond,
                    _ => unreachable!("compiled date field"),
                };
                if matches!(field, Field::Year | Field::WeekYear) && count <= 2 {
                    let ambiguous = self.at - number_start == 2
                        && self.source[number_start..self.at]
                            .iter()
                            .all(|&unit| digit(unit, 10).is_some());
                    if ambiguous {
                        let start = self.century_year.rem_euclid(100);
                        value += self.century_year - start + i64::from(value < start) * 100;
                        if value == self.century_year {
                            self.ambiguous = Some(field);
                        }
                    }
                }
                (field, value)
            }
        };
        self.fields.push(field);
        Ok(())
    }

    fn integer(&mut self, limit: Option<usize>) -> Parsed<i64> {
        let end = limit.unwrap_or(self.source.len()).min(self.source.len());
        let negative = self.at < end && self.source[self.at] == u16::from(b'-');
        let start = self.at;
        self.at += usize::from(negative);
        // DecimalFormat returns Long for signed 64-bit integers and Double
        // outside that range. Number.intValue() narrows the former and
        // saturates the latter. Keep the extra magnitude bit for Long.MIN_VALUE.
        let mut value = 0u64;
        let mut found = false;
        while self.at < end {
            let Some(part) = digit(self.source[self.at], 10) else {
                break;
            };
            value = value.saturating_mul(10).saturating_add(u64::from(part));
            self.at += 1;
            found = true;
        }
        if !found {
            return Err(start);
        }
        Ok(i64::from(if negative {
            if value > i64::MIN.unsigned_abs() {
                i32::MIN
            } else {
                (value as i32).wrapping_neg()
            }
        } else if value > i64::MAX as u64 {
            i32::MAX
        } else {
            value as i32
        }))
    }

    fn text(&mut self, start: usize, groups: &[&[&str]], first: usize) -> Parsed<i64> {
        for group in groups {
            let best = group
                .iter()
                .enumerate()
                .skip(first)
                .filter(|&(_, &name)| !name.is_empty() && starts_with(self.source, start, name))
                .max_by_key(|&(_, name)| name.encode_utf16().count());
            if let Some((value, name)) = best {
                self.at = start + name.encode_utf16().count();
                return Ok(value as i64);
            }
        }
        Err(self.at)
    }

    fn take(&mut self, wanted: u16) -> Parsed<()> {
        if self.source.get(self.at) != Some(&wanted) {
            return Err(self.at);
        }
        self.at += 1;
        Ok(())
    }

    fn zone(&mut self, letter: u8, count: usize, start: usize, symbols: &Symbols) -> Parsed<()> {
        let next = self.source.get(self.at).copied();
        let offset = match (letter, next) {
            (b'X', Some(90)) => {
                self.at += 1;
                0
            }
            (b'X', Some(43 | 45)) => self.offset(count >= 2, count == 3, false)?,
            (b'X', _) => return Err(self.at + 1),
            (_, Some(43 | 45)) => self.offset(true, false, false)?,
            _ if starts_with(self.source, start, "GMT") => {
                self.at = start + 3;
                if matches!(self.source.get(self.at), Some(43 | 45)) {
                    self.offset(true, true, true)?
                } else {
                    0
                }
            }
            _ => {
                let initial = *self.source.get(start).ok_or(self.at)?;
                let matches = |name: &str| starts_with(self.source, self.at, name);
                let (length, zone, dst) = preferred_zone(
                    symbols.release,
                    symbols.tag,
                    [self.zone.or(self.preferred[0]), self.preferred[1]],
                    matches,
                )
                .or_else(|| {
                    [(symbols.utc, "UTC", 0), (symbols.gmt, "GMT", 0)]
                        .into_iter()
                        .chain(english_zones(symbols.release, initial))
                        .filter(|(name, _, _)| matches(name))
                        .map(|(name, id, dst)| (name.encode_utf16().count(), id, Some(dst)))
                        .max_by_key(|entry| entry.0)
                })
                .ok_or(self.at)?;
                self.at += length;
                self.zone = Some(zone);
                self.fields
                    .retain(|&(field, _)| field != Field::RawOffset && field != Field::DstOffset);
                if let Some(dst) = dst {
                    self.fields.push((Field::DstOffset, dst));
                }
                return Ok(());
            }
        };
        self.fields.push((Field::RawOffset, offset));
        self.fields.push((Field::DstOffset, 0));
        Ok(())
    }

    fn offset(&mut self, minutes: bool, colon: bool, flexible_hour: bool) -> Parsed<i64> {
        let negative = self.source[self.at] == u16::from(b'-');
        self.at += 1;
        let mut hour = self.ascii_digit()?;
        if !flexible_hour || self.source.get(self.at) != Some(&u16::from(b':')) {
            hour = hour * 10 + self.ascii_digit()?;
        }
        if hour > 23 {
            return Err(self.at);
        }
        let mut minute = 0;
        if minutes {
            if colon {
                self.take(u16::from(b':'))?;
            }
            minute = self.ascii_digit()? * 10 + self.ascii_digit()?;
            if minute > 59 {
                return Err(self.at);
            }
        }
        let offset = (hour * 60 + minute) * 60_000;
        Ok(if negative { -offset } else { offset })
    }

    fn ascii_digit(&mut self) -> Parsed<i64> {
        let value = self.source.get(self.at).copied().ok_or(self.at)?;
        if !(u16::from(b'0')..=u16::from(b'9')).contains(&value) {
            return Err(self.at);
        }
        self.at += 1;
        Ok(i64::from(value - u16::from(b'0')))
    }
}

fn numeric(letter: u8, width: usize) -> bool {
    b"yYwWDdFukHKhmsS".contains(&letter) || (matches!(letter, b'M' | b'L') && width < 3)
}

fn starts_with(source: &[u16], start: usize, name: &str) -> bool {
    matches_units(source, start, name.encode_utf16())
}

fn matches_units(source: &[u16], start: usize, mut name: impl Iterator<Item = u16>) -> bool {
    let mut rest = source.get(start..).unwrap_or_default().iter();
    name.all(|a| {
        let Some(&b) = rest.next() else { return false };
        a == b
            || char::from_u32(u32::from(a))
                .zip(char::from_u32(u32::from(b)))
                .is_some_and(|(a, b)| {
                    a.to_uppercase().eq(b.to_uppercase()) || a.to_lowercase().eq(b.to_lowercase())
                })
    })
}
