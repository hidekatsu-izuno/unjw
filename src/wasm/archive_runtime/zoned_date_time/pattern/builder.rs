//! Numeric and predefined printer/parser elements added by the formatter builder.

use super::*;
use crate::wasm::archive_runtime::chrono::{self, ABSENT, Field as ChronoField, NANOS_PER_SECOND};

// Custom slots refer to an immutable array of field objects owned by the
// guest formatter. No Java references are cached in the shared pattern.
#[derive(Clone, Copy)]
pub enum Selector {
    Standard(ChronoField),
    ModifiedJulianDay,
    Custom(usize),
}

impl From<ChronoField> for Selector {
    fn from(field: ChronoField) -> Self {
        Self::Standard(field)
    }
}

impl Selector {
    fn label(self) -> &'static str {
        match self {
            Self::Standard(field) => field.label(),
            Self::ModifiedJulianDay => "ModifiedJulianDay",
            Self::Custom(_) => "TemporalField",
        }
    }

    pub(super) fn value(
        self,
        date: DateTime,
        available: i32,
        release: i32,
        custom: Option<i64>,
        remaining: &[(ChronoField, i64)],
    ) -> Result<i64, (String, bool)> {
        match self {
            Self::Standard(field)
                if available & ACCESSOR != 0 || available & APPLICATION != 0 && calendar_date::is_date(field) =>
            {
                custom
            }
            Self::Standard(field) => remaining_value(remaining, field)
                .or_else(|| chrono_value(date, available, field, release)),
            Self::ModifiedJulianDay => Self::Standard(ChronoField::EpochDay)
                .value(date, available, release, custom, remaining)?
                .checked_add(40_587),
            Self::Custom(_) => custom,
        }
        .ok_or_else(|| (format!("Unsupported field: {}", self.label()), true))
    }

    fn capture(self, parsed: &mut Parsed, value: i64, start: usize) -> Result<(), ParseError> {
        match self {
            Self::Standard(field) => parsed.capture(field, value, start),
            Self::ModifiedJulianDay => parsed.capture(
                ChronoField::EpochDay,
                value.checked_sub(40_587).ok_or_else(|| ParseError::invalid("long overflow"))?,
                start,
            ),
            Self::Custom(slot) => {
                parsed.custom.push((slot, value, start));
                Ok(())
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Sign {
    Normal,
    Always,
    Never,
    NotNegative,
    ExceedsPad,
}

#[derive(Clone, Copy)]
pub(super) enum Number {
    // DD prints at least two digits and accepts up to three.
    DayOfYear,
    Value {
        min: usize,
        max: usize,
        sign: Sign,
    },
    Fraction {
        min: usize,
        max: usize,
        point: bool,
        range: (i64, i64),
    },
}

impl Number {
    pub(super) fn fixed_width(self, release: i32) -> Option<usize> {
        match self {
            Self::Value {
                min,
                max,
                sign: Sign::NotNegative,
            } if min == max => Some(min),
            Self::Fraction {
                min,
                max,
                point: false,
                ..
            } if min == max && release >= 11 => Some(min),
            _ => None,
        }
    }

    pub(super) fn format(self, number: i64, field: Selector) -> Result<String, (String, bool)> {
        match self {
            Self::DayOfYear => Ok(format!("{number:02}")),
            Self::Value { min, max, sign } => {
                let magnitude = number.unsigned_abs();
                let digits = magnitude.to_string();
                if digits.len() > max {
                    return Err((
                        format!(
                            "Field {} cannot be printed as the value {number} exceeds the maximum print width of {max}",
                            field.label()
                        ),
                        false,
                    ));
                }
                let prefix = match (number < 0, sign) {
                    (true, Sign::NotNegative) => {
                        return Err((
                            format!(
                                "Field {} cannot be printed as the value {number} cannot be negative according to the SignStyle",
                                field.label()
                            ),
                            false,
                        ));
                    }
                    (true, Sign::Never) => "",
                    (true, _) => "-",
                    (false, Sign::Always) => "+",
                    (false, Sign::ExceedsPad) if digits.len() > min => "+",
                    _ => "",
                };
                if prefix.is_empty() && digits.len() >= min {
                    Ok(digits)
                } else {
                    Ok(format!("{prefix}{digits:0>min$}"))
                }
            }
            Self::Fraction {
                min,
                max,
                point,
                range,
                ..
            } => {
                let (lower, upper) = range;
                if !(lower..=upper).contains(&number) {
                    return Err((
                        format!(
                            "Invalid value for {} (valid values {lower} - {upper}): {number}",
                            field.label()
                        ),
                        false,
                    ));
                }
                let size = i128::from(upper) - i128::from(lower) + 1;
                let scaled =
                    (i128::from(number) - i128::from(lower)) * 10i128.pow(max as u32) / size;
                let mut digits = format!("{scaled:0max$}");
                // Keep every leading zero when a nonzero fraction is smaller
                // than the display precision. Otherwise trim trailing zeros.
                if scaled != 0 || number == lower {
                    while digits.len() > min && digits.ends_with('0') {
                        digits.pop();
                    }
                }
                if point && !digits.is_empty() {
                    digits.insert(0, '.');
                }
                Ok(digits)
            }
        }
    }

    pub(super) fn parse(
        self,
        field: Selector,
        parser: &mut Parser<'_>,
        after_number: bool,
        following: &[Part],
        parsed: &mut Parsed,
        release: i32,
    ) -> Result<(), ParseError> {
        let start = parser.position;
        let value = match self {
            Self::DayOfYear => {
                let max = reserved_width(parser, following, 2, 3, release);
                parse_integer(parser, 2, max, false).ok_or_else(|| ParseError::syntax(start))?
            }
            Self::Value { min, max, sign } => {
                let fixed = min == max;
                let adjacent = after_number || matches!(following.first(), Some(Part::Number(_, next))
                    if next.fixed_width(release).is_some());
                let (min, max) = if parsed.lenient && !(adjacent && self.fixed_width(release).is_some()) {
                    (1, 9)
                } else {
                    (min, max)
                };
                let positive = parser.take(b'+');
                let negative = !positive && parser.take(b'-');
                let allowed = match sign {
                    Sign::Normal => parsed.lenient || !positive,
                    Sign::Always => parsed.lenient || positive || negative,
                    Sign::NotNegative | Sign::Never => (!positive && !negative) || (parsed.lenient && !fixed),
                    Sign::ExceedsPad => true,
                };
                if !allowed {
                    return Err(ParseError::syntax(start));
                }
                let first = parser.position;
                let max = reserved_width(parser, following, min, max, release);
                let value = parse_integer(parser, min, max, negative)
                    .ok_or_else(|| ParseError::syntax(first))?;
                if !parsed.lenient && ((negative && value == 0)
                    || (sign == Sign::ExceedsPad
                        && !negative
                        && positive != (parser.position - first > min)))
                {
                    return Err(ParseError::syntax(start));
                }
                return field.capture(parsed, value, first);
            }
            Self::Fraction {
                min,
                max,
                point,
                range,
                ..
            } => {
                let (min, max) = if parsed.lenient { (0, 9) } else { (min, max) };
                if point && !parser.take(b'.') {
                    return if min == 0 {
                        Ok(())
                    } else {
                        Err(ParseError::syntax(start))
                    };
                }
                let first = parser.position;
                let max = if point {
                    max
                } else {
                    reserved_width(parser, following, min, max, release)
                };
                let value = parser.number(min, max)?;
                let digits = parser.position - first;
                if digits == 0 && !point {
                    return Ok(());
                }
                let (lower, upper) = range;
                let size = i128::from(upper) - i128::from(lower) + 1;
                let scaled = i128::from(value) * size / 10i128.pow(digits as u32);
                (scaled + i128::from(lower)) as i64
            }
        };
        field.capture(parsed, value, start)
    }
}

// Preserve the exact UTF-16 units, including unpaired surrogates. Formatter
// snapshots share the immutable table even when the builder keeps growing.
pub type LookupEntry = (Option<i64>, Option<Vec<u16>>);

pub(super) struct TextLookup {
    labels: std::collections::HashMap<Option<i64>, Option<Vec<u16>>>,
    parse_order: Vec<Option<i64>>,
}

impl TextLookup {
    pub(super) fn format(&self, number: i64, output: &mut Vec<u16>) {
        if let Some(Some(label)) = self.labels.get(&Some(number)) {
            output.extend_from_slice(label);
        } else {
            output.extend(number.to_string().encode_utf16());
        }
    }

    pub(super) fn parse(
        &self,
        field: Selector,
        parser: &mut Parser<'_>,
        fields: &mut Parsed,
        insensitive: bool,
        release: i32,
    ) -> Result<(), ParseError> {
        let start = parser.position;
        let input = &parser.text[start..];
        for key in &self.parse_order {
            let label = self.labels[key].as_ref().ok_or_else(|| {
                ParseError::invalid(match release {
                    8 | 11 => "null",
                    17 => r#"Cannot invoke "String.length()" because "<local9>" is null"#,
                    _ => r#"Cannot invoke "String.length()" because "itText" is null"#,
                })
            })?;
            if input.get(..label.len()).is_some_and(|prefix| {
                prefix == label || insensitive && insensitive_eq(prefix, label)
            }) {
                let number = key.ok_or_else(|| ParseError::invalid(if release <= 11 { "null" } else {
                    r#"Cannot invoke "java.lang.Long.longValue()" because the return value of "java.util.Map$Entry.getValue()" is null"#
                }))?;
                field.capture(fields, number, start)?;
                parser.position += label.len();
                return Ok(());
            }
        }
        if fields.lenient {
            return field.capture(fields, text_number(parser)?, start);
        }
        Err(ParseError::syntax(start))
    }
}

pub(super) fn text_number(parser: &mut Parser<'_>) -> Result<i64, ParseError> {
    let negative = !parser.take(b'+') && parser.take(b'-');
    parse_integer(parser, 1, 9, negative).ok_or_else(|| ParseError::syntax(parser.position))
}

impl Pattern {
    pub fn next_custom(&self) -> Selector {
        Selector::Custom(self.custom_count)
    }

    fn register(&mut self, field: Selector) -> Selector {
        if matches!(field, Selector::Custom(_)) {
            self.custom_count += 1;
        }
        field
    }

    pub fn append_lookup(&mut self, field: impl Into<Selector>, entries: Vec<LookupEntry>) -> bool {
        // Sorting a null label against another label fails during construction.
        // A single null label only fails when the parser tries to read it.
        if entries.iter().any(|(_, v)| v.is_none()) && entries.iter().any(|(_, v)| v.is_some()) {
            return false;
        }
        // Prefer the longest match. For a repeated label the last mapping wins.
        let mut parse_order: Vec<_> = entries.iter().rev().map(|(key, _)| *key).collect();
        let labels: std::collections::HashMap<_, _> = entries.into_iter().collect();
        parse_order.sort_by_key(|key| std::cmp::Reverse(labels[key].as_ref().map_or(0, Vec::len)));
        let field = self.register(field.into());
        self.parts.push(Part::Lookup(
            field,
            std::sync::Arc::new(TextLookup {
                labels,
                parse_order,
            }),
        ));
        true
    }

    pub fn append_value(
        &mut self,
        field: impl Into<Selector>,
        width: Option<i32>,
    ) -> Result<(), String> {
        if let Some(width) = width
            && !(1..=19).contains(&width)
        {
            return Err(format!(
                "The width must be from 1 to 19 inclusive but was {width}"
            ));
        }
        let field = self.register(field.into());
        let (min, max, sign) = match width {
            Some(w) => (w as usize, w as usize, Sign::NotNegative),
            None => (1, 19, Sign::Normal),
        };
        self.parts
            .push(Part::Number(field, Number::Value { min, max, sign }));
        Ok(())
    }

    pub fn append_signed(
        &mut self,
        field: Selector,
        min: i32,
        max: i32,
        ordinal: i32,
    ) -> Result<(), String> {
        let sign = match ordinal {
            0 => Sign::Normal,
            1 => Sign::Always,
            2 => Sign::Never,
            3 if min == max => return self.append_value(field, Some(min)),
            3 => Sign::NotNegative,
            4 => Sign::ExceedsPad,
            _ => return Err("Invalid SignStyle".into()),
        };
        for (name, width) in [("minimum", min), ("maximum", max)] {
            if !(1..=19).contains(&width) {
                return Err(format!(
                    "The {name} width must be from 1 to 19 inclusive but was {width}"
                ));
            }
        }
        if max < min {
            return Err(format!(
                "The maximum width must exceed or equal the minimum width but {max} < {min}"
            ));
        }
        let field = self.register(field);
        self.parts.push(Part::Number(
            field,
            Number::Value {
                min: min as usize,
                max: max as usize,
                sign,
            },
        ));
        Ok(())
    }

    fn text_style(style: i32) -> Result<(bool, usize), String> {
        let standalone = style % 2 == 1;
        let width = match style {
            0 | 1 => 4,
            2 | 3 => 3,
            4 | 5 => 5,
            _ => return Err("Invalid text style".into()),
        };
        Ok((standalone, width))
    }

    pub fn append_quarter_text(&mut self, style: i32) -> Result<(), String> {
        let (standalone, width) = Self::text_style(style)?;
        self.parts.push(Part::Quarter(width, standalone));
        Ok(())
    }

    pub fn append_text(&mut self, field: ChronoField, style: i32) -> Result<(), String> {
        let (standalone, width) = Self::text_style(style)?;
        let part = match field {
            // The effective chronology is only known when formatting or parsing.
            ChronoField::Era => Field::Era(standalone),
            ChronoField::MonthOfYear => Field::Month(standalone),
            ChronoField::DayOfWeek => Field::Weekday(standalone),
            ChronoField::AmPmOfDay if !standalone => Field::AmPm,
            _ => return self.append_value(field, None),
        };
        self.parts.push(Part::Field(part, width));
        Ok(())
    }

    pub fn append_fraction(
        &mut self,
        field: ChronoField,
        min: i32,
        max: i32,
        point: bool,
        release: i32,
    ) -> Result<(), String> {
        let [lower, large_min, small_max, upper] = field.range(release).0;
        if lower != large_min || small_max != upper {
            return Err(format!(
                "Field must have a fixed set of values: {}",
                field.label()
            ));
        }
        self.append_fraction_range(field.into(), min, max, point, (lower, upper))
    }

    pub fn append_fraction_range(
        &mut self,
        field: Selector,
        min: i32,
        max: i32,
        point: bool,
        range: (i64, i64),
    ) -> Result<(), String> {
        if !(0..=9).contains(&min) {
            return Err(format!(
                "Minimum width must be from 0 to 9 inclusive but was {min}"
            ));
        }
        if !(1..=9).contains(&max) {
            return Err(format!(
                "Maximum width must be from 1 to 9 inclusive but was {max}"
            ));
        }
        if max < min {
            return Err(format!(
                "Maximum width must exceed or equal the minimum width but {max} < {min}"
            ));
        }
        let field = self.register(field);
        self.parts.push(Part::Number(
            field,
            Number::Fraction {
                min: min as usize,
                max: max as usize,
                point,
                range,
            },
        ));
        Ok(())
    }

    pub fn append_offset_id(&mut self) {
        self.parts.push(Part::Field(Field::Offset(b'X'), 5));
    }

    pub fn append_formatter(&mut self, source: Option<&Self>, style: i32) {
        self.parts.push(Part::Boundary);
        if let Some(source) = source {
            let offset = self.custom_count;
            self.parts
                .extend(source.parts.iter().cloned().map(|mut part| {
                    match &mut part {
                        Part::Number(Selector::Custom(i), _)
                        | Part::Lookup(Selector::Custom(i), _) => *i += offset,
                        _ => {}
                    }
                    part
                }));
            self.custom_count += source.custom_count;
        } else if style == BASIC_ISO_DATE {
            // Require minutes in the optional basic offset, so a following
            // literal '-' and a time such as 17:45 cannot consume it as -17.
            self.case_insensitive(true);
            self.append_pattern(&"uuuuMMdd[XXXX]".encode_utf16().collect::<Vec<_>>())
                .expect("basic ISO date pattern");
        } else if style == RFC_1123 {
            self.case_insensitive(true);
            self.parts.push(Part::Rfc1123);
        } else {
            if !matches!(style, ISO_TIME | ISO_DATE) {
                self.case_insensitive(true);
            }
            if !time_only(style) {
                let date: Vec<_> = "uuuu-MM-dd".encode_utf16().collect();
                self.append_pattern(&date).expect("ISO date pattern");
            }
            if !date_only(style) {
                if !time_only(style) {
                    self.append_literal(vec![u16::from(b'T')]);
                }
                self.parts.push(Part::IsoTime);
            }
            if optional_offset(style)
                || matches!(
                    style,
                    ISO_OFFSET_DATE | ISO_OFFSET_TIME | ISO_OFFSET | ISO_ZONED
                )
            {
                self.parts.push(Part::IsoOffset {
                    require_minutes: matches!(style, ISO_OFFSET_TIME | ISO_OFFSET_DATE),
                    optional: optional_offset(style),
                });
            }
            if matches!(style, ISO_ZONED | ISO_OPTIONAL_DATE_TIME) {
                self.parts.push(Part::IsoRegion);
            }
        }
        self.parts.push(Part::Boundary);
    }
}

fn parse_integer(parser: &mut Parser<'_>, min: usize, max: usize, negative: bool) -> Option<i64> {
    let start = parser.position;
    let mut value = 0i64;
    for _ in 0..max {
        let Some(digit) = parser.digit() else { break };
        let digit = i64::from(digit);
        let next = value.checked_mul(10).and_then(|shifted| {
            if negative {
                shifted.checked_sub(digit)
            } else {
                shifted.checked_add(digit)
            }
        });
        let Some(next) = next else {
            parser.position -= 1;
            break;
        };
        value = next;
    }
    (parser.position - start >= min).then_some(value)
}

pub(super) fn iso_region(parser: &Parser<'_>) -> Option<(usize, Zone)> {
    if parser.current()? != u16::from(b'[') {
        return None;
    }
    let start = parser.position + 1;
    let count = parser.text[start..]
        .iter()
        .position(|&unit| unit == u16::from(b']'))?;
    let name = String::from_utf16(&parser.text[start..start + count]).ok()?;
    Some((start + count + 1, zone(&name, false).ok()?))
}

pub(super) fn chrono_value(value: DateTime, available: i32, field: ChronoField, release: i32) -> Option<i64> {
    let (day, local_seconds) = value.local();
    if field == ChronoField::OffsetSeconds {
        return (available & OFFSET != 0).then_some(i64::from(value.offset));
    }
    if available & INSTANT != 0 {
        match field {
            ChronoField::InstantSeconds => return Some(value.seconds),
            ChronoField::NanoOfSecond => return Some(value.nanos.into()),
            ChronoField::MicroOfSecond => return Some(i64::from(value.nanos / 1000)),
            ChronoField::MilliOfSecond => return Some(i64::from(value.nanos / 1_000_000)),
            _ => {}
        }
    }
    if field == ChronoField::InstantSeconds {
        return (available & (DATE | TIME | OFFSET) == DATE | TIME | OFFSET)
            .then_some(value.seconds);
    }
    if available & (HIJRAH | DATE) == HIJRAH | DATE
        && field.units().0 as i32 >= chrono::Unit::Days as i32
    {
        return hijrah::execute(
            release,
            chrono::FIELD_GET,
            field as i32,
            [day, ABSENT, 0, 0],
        )
        .ok()
        .map(|parts| parts[0]);
    }
    if available & (JAPANESE | DATE) == JAPANESE | DATE
        && field.units().0 as i32 >= chrono::Unit::Days as i32
    {
        return japanese::execute(
            release,
            chrono::FIELD_GET,
            field as i32,
            [day, ABSENT, 0, 0],
        )
        .ok()
        .map(|parts| parts[0]);
    }
    if let Some(kind) = calendar(available) {
        if available & DATE != 0
            && matches!(
                field,
                ChronoField::Year
                    | ChronoField::YearOfEra
                    | ChronoField::Era
                    | ChronoField::ProlepticMonth
            )
        {
            return shifted::execute(
                release,
                kind,
                chrono::FIELD_GET,
                field as i32,
                [day, ABSENT, 0, 0],
            )
            .ok()
            .map(|parts| parts[0]);
        }
    }
    let partial = match available & (YEAR_ONLY | YEAR_MONTH | MONTH_DAY) {
        YEAR_ONLY => chrono::YEAR_ONLY,
        YEAR_MONTH => chrono::YEAR_MONTH,
        MONTH_DAY => chrono::MONTH_DAY,
        _ => 0,
    };
    let day = if available & DATE != 0 || partial != 0 {
        day
    } else {
        ABSENT
    };
    let time = if available & TIME != 0 {
        local_seconds * NANOS_PER_SECOND + i64::from(value.nanos)
    } else {
        ABSENT
    };
    chrono::execute(
        release,
        chrono::FIELD_GET,
        field as i32,
        [day, time, 0, partial],
    )
    .ok()
    .map(|parts| parts[0])
}

impl Parsed {
    pub(super) fn parse_time(
        &mut self,
        parser: &mut Parser<'_>,
        rfc: bool,
    ) -> Result<(), ParseError> {
        let start = parser.position;
        let (hour, minute, second, nanos) = parser.time(rfc, self.strict_rfc)?;
        set(&mut self.hour, hour, start)?;
        set(&mut self.minute, minute, start)?;
        set(&mut self.second, second, start)?;
        set(&mut self.nanos, nanos, start)
    }

    pub(super) fn parse_rfc(
        &mut self,
        parser: &mut Parser<'_>,
        release: i32,
    ) -> Result<(), ParseError> {
        let start = parser.position;
        let weekday = parser
            .text_value(&WEEKDAYS)
            .filter(|_| parser.take(b',') && parser.take(b' '));
        if let Some(weekday) = weekday {
            set(&mut self.weekday, i64::from(weekday + 1), start)?;
        } else {
            parser.position = start;
        }
        set(&mut self.day, parser.rfc_day(self.strict_rfc)?, parser.position)?;
        parser.expect(b' ')?;
        let month = parser
            .text_value(&MONTHS)
            .ok_or_else(|| ParseError::syntax(parser.position))?;
        set(&mut self.month, i64::from(month + 1), parser.position)?;
        parser.expect(b' ')?;
        set(&mut self.year, parser.rfc_year(self.strict_rfc)?, parser.position)?;
        parser.expect(b' ')?;
        self.parse_time(parser, true)?;
        parser.expect(b' ')?;
        set(
            &mut self.offset,
            parser.offset(true, release == 8)?,
            parser.position,
        )
    }

    pub(super) fn capture(
        &mut self,
        field: ChronoField,
        value: i64,
        index: usize,
    ) -> Result<(), ParseError> {
        use ChronoField::*;
        let slot = match field {
            Year => &mut self.year,
            YearOfEra => &mut self.year_of_era,
            Era => &mut self.era,
            MonthOfYear => &mut self.month,
            DayOfMonth => &mut self.day,
            DayOfYear => &mut self.ordinal,
            DayOfWeek => &mut self.weekday,
            HourOfDay => &mut self.hour,
            ClockHourOfDay => &mut self.clock_hour_day,
            ClockHourOfAmPm => &mut self.clock_hour_half,
            HourOfAmPm => &mut self.hour_half,
            AmPmOfDay => &mut self.am_pm,
            MinuteOfHour => &mut self.minute,
            SecondOfMinute => &mut self.second,
            NanoOfSecond => {
                let value = i32::try_from(value).map_err(|_| ParseError::syntax(index))?;
                return set(&mut self.nanos, value, index);
            }
            OffsetSeconds => {
                let value = i32::try_from(value).map_err(|_| ParseError::syntax(index))?;
                return set(&mut self.offset, value, index);
            }
            _ => {
                if let Some((_, previous)) =
                    self.remaining.iter().find(|&&(other, _)| field == other)
                {
                    return if previous == &value {
                        Ok(())
                    } else {
                        Err(ParseError::syntax(index))
                    };
                }
                self.remaining.push((field, value));
                return Ok(());
            }
        };
        set(slot, value, index)
    }
}
