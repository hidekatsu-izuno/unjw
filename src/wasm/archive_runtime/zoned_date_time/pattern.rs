//! Pattern-based date-time formatting.

use super::*;
use crate::wasm::archive_runtime::chrono::Field as ChronoField;

mod accessor;
mod builder;
mod extensions;
mod skeleton;
pub use skeleton::{localized_skeleton, validate_skeleton};
use extensions::Directive;
pub use extensions::DirectiveStatus;
pub(super) mod calendar_date;
mod day_period;
pub use day_period::DayPeriods;
mod labels;
pub use labels::CalendarLabels;
mod layout;
mod localized_week;
use super::super::chrono::week;
mod offset;
mod preset;
mod resolved;
pub mod zone_names;

pub use layout::{Layout, Plan};
pub use preset::Preset;

pub use builder::{LookupEntry, Selector};
pub use resolved::{Remaining, Resolved};

// A failed query needs the guest temporal's Java toString() in the exception.
pub const QUERY_FAILURE: i32 = -1;
pub const OFFSET_OVERFLOW: &str = "integer overflow";
pub const FORMAT_OVERFLOW: i32 = -2;
// Only this status supplies both halves of a message around a guest field.
// Values >= 4 resume the renderer after a guest callback.
pub const FIELD_NAME_FAILURE: i32 = 3;
pub const ZONE_QUERY_ERROR: &str = "Unable to extract ZoneId from temporal";
pub const CHRONO_QUERY_ERROR: &str = "Unable to extract Chronology from temporal";

// Negative field keys are separate from ChronoField ordinals and packed week keys.
pub const QUARTER_KEY: i32 = -1;
pub const ISO_WEEK_KEY: i32 = -2;
pub const ISO_WEEK_YEAR_KEY: i32 = -3;

pub const DATE: i32 = 1;
pub const TIME: i32 = 2;
pub const ZONE: i32 = 4;
pub const OFFSET: i32 = 8;
pub const ACCESSOR: i32 = 1 << 19;
pub const INSTANT: i32 = 1 << 17;
pub const NO_CHRONOLOGY: i32 = 1 << 18;
// Partial dates share LocalDate storage, but do not expose the filler fields.
pub const YEAR_ONLY: i32 = 16;
pub const YEAR_MONTH: i32 = 32;
pub const MONTH_DAY: i32 = 64;

pub const MINGUO: i32 = 128;
pub const THAI: i32 = 256;
pub const JAPANESE: i32 = 512;
pub const HIJRAH: i32 = 1024;
// The guest owns application calendars. It resolves their raw parse fields
// and supplies the requested date fields when formatting.
pub const APPLICATION: i32 = 2048;
// Providers select a name table independently of their arithmetic.
pub const TEXT_SHIFT: u32 = 5;
pub const UNKNOWN_TEXT: i32 = 1 << 16;
// Only JapaneseChronology shifts ERA. A user chronology can select the
// same labels via getCalendarType() and still use Calendar.ERA numbering.
pub const JAPANESE_ERA: i32 = 1 << 20;
pub const NON_ISO_TEXT: i32 = 1 << 21;
pub const TEXT_CALENDAR: i32 = (CALENDAR << TEXT_SHIFT) | UNKNOWN_TEXT;
pub const TEXT_REPLY: i32 = TEXT_CALENDAR | JAPANESE_ERA | NON_ISO_TEXT;

fn text_calendar(mask: i32) -> i32 {
    if mask & (APPLICATION | ACCESSOR) != 0 {
        (mask & TEXT_CALENDAR) >> TEXT_SHIFT
    } else {
        mask & CALENDAR
    }
}
pub const CALENDAR: i32 = MINGUO | THAI | JAPANESE | HIJRAH;

use crate::wasm::archive_runtime::chrono::{hijrah, japanese, shifted};
fn calendar(available: i32) -> Option<i32> {
    match available & CALENDAR {
        MINGUO => Some(shifted::MINGUO),
        THAI => Some(shifted::THAI),
        _ => None,
    }
}

pub struct Names<'a> {
    pub locale_tag: &'a str,
    pub week: week::Rule,
    pub calendar_eras: CalendarLabels,
    pub eras: [&'a [&'a str]; 6],
    pub narrow_months: [&'a [&'a str]; 2],
    pub narrow_weekdays: [&'a [&'a str]; 2],
    pub months: &'a [&'a str],
    pub short_months: &'a [&'a str],
    pub standalone_months: &'a [&'a str],
    pub short_standalone_months: &'a [&'a str],
    pub standalone_weekdays: &'a [&'a str],
    pub short_standalone_weekdays: &'a [&'a str],
    pub weekdays: &'a [&'a str],
    pub short_weekdays: &'a [&'a str],
    pub iso_chronology: [&'a str;6],
    pub offset_prefix: &'a str,
    pub periods: Option<&'a DayPeriods>,
    pub am_pm: &'a [&'a str],
}

#[derive(Clone, Default)]
pub struct Pattern {
    pub resolver_mask: Option<i64>,
    pub decimal: Option<[u16; 4]>,
    pub iso_week: bool,
    parts: Vec<Part>,
    open: Vec<usize>,
    custom_count: usize,
    guest_dates: bool,
}

#[derive(Default)]
pub struct RenderCursor {
    output: Vec<u16>,
    checkpoints: Vec<(usize, usize, usize)>,
    values: Vec<Option<i64>>,
    offset_present: bool,
    index: usize,
    // Only formatTo(StringBuilder) publishes text between field callbacks.
    published: usize,
    rewind: usize,
}

impl RenderCursor {
    /// Return the edit since the previous callback, in UTF-16 code units.
    /// An optional section may have been visible before a field went missing.
    pub fn builder_edit(&mut self) -> (usize, Vec<u16>) {
        let start = std::mem::replace(&mut self.published, self.output.len());
        (std::mem::take(&mut self.rewind), self.output[start..].to_vec())
    }
}

pub enum RenderStep {
    Field(usize, bool),
    CalendarField {
        field: ChronoField,
        optional: bool,
        reduced: bool,
        text: bool,
    },
    CalendarLabels,
    BaseDate(usize),
    Week(week::Field, bool, bool),
    Quarter(bool),
    Error(String, bool),
    Done(Vec<u16>),
}

#[derive(Clone)]
enum Part {
    // Relative spans survive append(formatter) without rebasing indices.
    Start(usize),
    End,
    Extra(Directive),
    Invalid(String),
    Literal(Vec<u16>),
    Insensitive(bool),
    Field(Field, usize),
    Week(week::Field, usize),
    Quarter(usize, bool),
    Boundary(Option<char>),
    Number(Selector, builder::Number),
    Lookup(Selector, std::sync::Arc<builder::TextLookup>),
    Instant(i32),
    IsoTime,
    IsoOffset {
        require_minutes: bool,
        optional: bool,
    },
    IsoRegion,
    Rfc1123,
}

#[derive(Clone, Copy)]
enum Field {
    Era(bool),
    Year(bool),
    Month(bool),
    Day,
    Weekday(bool),
    Hour,
    ClockHourOfDay,
    ClockHourOfHalfDay,
    HourOfHalfDay,
    AmPm,
    Period,
    Minute,
    Second,
    Fraction,
    Zone(u8),
    Offset(u8),
}

const ASCII_DECIMAL: [u16; 4] = [48, 43, 45, 46];

fn localize(unit: u16, style: [u16; 4]) -> u16 {
    match unit {
        48..=57 => style[0].wrapping_add(unit - 48),
        43 => style[1],
        45 => style[2],
        46 => style[3],
        _ => unit,
    }
}

// Numeric parsers use ASCII units. Preserve UTF-16 positions and reject
// ASCII symbols replaced by the style. Literal and text parts use the original.
fn normalize(unit: u16, style: [u16; 4]) -> u16 {
    let digit = unit.wrapping_sub(style[0]);
    if digit < 10 {
        return digit + 48;
    }
    for i in 1..4 {
        if unit == style[i] {
            return ASCII_DECIMAL[i];
        }
    }
    match unit {
        48..=57 | 43 | 45 | 46 => 0xffff,
        _ => unit,
    }
}

impl Part {
    fn numeric(&self) -> bool {
        match self {
            Part::Number(..) | Part::IsoTime | Part::Week(..) => true,
            Part::Quarter(n, _) | Part::Field(Field::Month(_), n) => *n <= 2,
            Part::Field(
                Field::Zone(_)
                | Field::Offset(_)
                | Field::Era(_)
                | Field::Weekday(_)
                | Field::AmPm
                | Field::Period,
                _,
            ) => false,
            Part::Field(..) => true,
            _ => false,
        }
    }
}

impl Pattern {
    pub fn append_instant(&mut self, precision: i32) {
        self.parts.push(Part::Instant(precision));
    }

    pub fn has_week_fields(&self) -> bool {
        self.parts.iter().any(|part| matches!(part, Part::Week(..)))
    }

    // Localized formatters defer pattern resolution failures until use.
    pub fn localized(template: &str) -> Self {
        Self::compile(&template.encode_utf16().collect::<Vec<_>>()).unwrap_or_else(|error| Self {
            parts: vec![Part::Invalid(error)],
            ..Self::default()
        })
    }

    // Localized ISO layouts omit the era. Resolve it for the effective
    // chronology at use time, since withChronology can change it.
    pub fn localized_era(&self, locale: &str) -> Option<Self> {
        let language = locale.split(['-', '_']).next()?;
        if !matches!(language, "ja" | "en")
            || self.parts.iter().any(|p| matches!(p, Part::Field(Field::Era(_), _)))
        {
            return None;
        }
        let year = self.parts.iter().position(|p| matches!(p, Part::Field(Field::Year(true), _)))?;
        let mut result = self.clone();
        let era = Part::Field(Field::Era(false), 3);
        if language == "ja" {
            result.parts.insert(year, era);
        } else {
            result.parts.insert(year + 1, Part::Literal(vec![b' ' as u16]));
            result.parts.insert(year + 2, era);
        }
        Some(result)
    }

    pub fn compile(pattern: &[u16]) -> Result<Self, String> {
        Self::compile_for(pattern, 25)
    }

    pub fn compile_for(pattern: &[u16], release: i32) -> Result<Self, String> {
        let mut compiled = Self::default();
        compiled.append_for(pattern, release)?;
        compiled.close_optionals();
        Ok(compiled)
    }

    pub fn optional_start(&mut self) {
        self.open.push(self.parts.len());
        self.parts.push(Part::Start(usize::MAX));
    }

    pub fn optional_end(&mut self) -> bool {
        let Some(start) = self.open.pop() else {
            return false;
        };
        if self.parts.len() == start + 1 {
            self.parts.pop();
        } else {
            self.parts.push(Part::End);
            self.parts[start] = Part::Start(self.parts.len() - start);
        }
        true
    }

    pub fn close_optionals(&mut self) {
        while self.optional_end() {}
    }

    pub fn case_insensitive(&mut self, insensitive: bool) {
        self.parts.push(Part::Insensitive(insensitive));
    }

    pub fn append_literal(&mut self, literal: Vec<u16>) {
        if !literal.is_empty() {
            self.parts.push(Part::Literal(literal));
        }
    }

    pub fn append_pattern(&mut self, pattern: &[u16]) -> Result<(), String> {
        self.append_for(pattern, 25)
    }

    pub fn append_for(&mut self, pattern: &[u16], release: i32) -> Result<(), String> {
        let mut literal = Vec::new();
        let mut input = pattern;
        let mut quoted = false;
        while let Some((&unit, remaining)) = input.split_first() {
            input = remaining;
            if unit == u16::from(b'\'') {
                if quoted && input.first() == Some(&unit) {
                    literal.push(unit);
                    input = &input[1..];
                } else {
                    if quoted && literal.is_empty() {
                        literal.push(unit);
                    }
                    self.append_literal(std::mem::take(&mut literal));
                    quoted = !quoted;
                }
            } else if !quoted && u8::try_from(unit).is_ok_and(|value| value.is_ascii_alphabetic()) {
                let letter = unit as u8;
                let repeated = input.iter().take_while(|&&next| next == unit).count();
                input = &input[repeated..];
                let count = repeated + 1;
                self.append_literal(std::mem::take(&mut literal));
                let field = match letter {
                    b'p' => {
                        if !input.first().is_some_and(|&u| {
                            u8::try_from(u).is_ok_and(|b| b.is_ascii_alphabetic())
                        }) {
                            return Err(format!("Pad letter 'p' must be followed by valid pad pattern: {}",
                                String::from_utf16_lossy(pattern)));
                        }
                        self.parts.push(Part::Extra(Directive::Pad(count, 32)));
                        continue;
                    }
                    b'Q' | b'q' if count <= 5 => {
                        self.parts.push(Part::Quarter(count, letter == b'q'));
                        continue;
                    }
                    b'Y' if count <= 19 => {
                        self.parts
                            .push(Part::Week(week::Field::WeekBasedYear, count));
                        continue;
                    }
                    b'w' if count <= 2 => {
                        self.parts.push(Part::Week(week::Field::WeekBased, count));
                        continue;
                    }
                    b'W' if count == 1 => {
                        self.parts.push(Part::Week(week::Field::Month, count));
                        continue;
                    }
                    b'e' | b'c' if count == 1 || (letter == b'e' && count == 2) => {
                        self.parts.push(Part::Week(week::Field::Day, count));
                        continue;
                    }
                    b'c' if count == 2 => return Err(r#"Invalid pattern "cc""#.into()),
                    b'F' if count == 1 => {
                        let field = if release >= 25 {
                            ChronoField::AlignedWeekOfMonth
                        } else {
                            ChronoField::AlignedDayOfWeekInMonth
                        };
                        self.append_value(field, None)?;
                        continue;
                    }
                    b'G' if count <= 5 => Field::Era(false),
                    b'y' | b'u' if count <= 19 => Field::Year(letter == b'y'),
                    b'M' | b'L' if count <= 5 => Field::Month(letter == b'L'),
                    b'D' if count <= 3 => {
                        let field = crate::wasm::archive_runtime::chrono::Field::DayOfYear;
                        if count == 2 && release >= 9 {
                            self.parts
                                .push(Part::Number(field.into(), builder::Number::DayOfYear));
                        } else {
                            self.append_value(field, (count > 1).then_some(count as i32))?;
                        }
                        continue;
                    }
                    b'd' if count <= 2 => Field::Day,
                    b'c' if (3..=5).contains(&count) => Field::Weekday(true),
                    b'e' | b'E' if count <= 5 => Field::Weekday(false),
                    b'H' if count <= 2 => Field::Hour,
                    b'k' if count <= 2 => Field::ClockHourOfDay,
                    b'h' if count <= 2 => Field::ClockHourOfHalfDay,
                    b'K' if count <= 2 => Field::HourOfHalfDay,
                    b'B' if release >= 17 => match count {
                        1 | 4 | 5 => Field::Period,
                        _ => return Err("Wrong number of pattern letters: B".into()),
                    },
                    b'a' if count == 1 => Field::AmPm,
                    b'm' if count <= 2 => Field::Minute,
                    b's' if count <= 2 => Field::Second,
                    b'S' if count <= 9 => Field::Fraction,
                    b'g' if release >= 9 => {
                        self.append_signed(Selector::ModifiedJulianDay, count as i32, 19, 0)?;
                        continue;
                    }
                    b'n' | b'N' | b'A' => {
                        let field = match letter {
                            b'n' => ChronoField::NanoOfSecond,
                            b'N' => ChronoField::NanoOfDay,
                            _ => ChronoField::MilliOfDay,
                        };
                        if release >= 9 {
                            self.append_signed(field.into(), count as i32, 19, 3)?;
                        } else {
                            self.append_value(field, (count > 1).then_some(count as i32))?;
                        }
                        continue;
                    }
                    b'O' => {
                        let style = match count {
                            1 => 2,
                            4 => 0,
                            _ => return Err("Pattern letter count must be 1 or 4: O".into()),
                        };
                        self.directive(6, 0, style, 0, 0, String::new(), String::new())?;
                        continue;
                    }
                    b'z' if count <= 4 => Field::Zone(letter),
                    b'v' if release >= 11 => match count {
                        1 | 4 => Field::Zone(letter),
                        _ if release == 11 => return Err("Wrong number of  pattern letters: v".into()),
                        _ => return Err("Wrong number of pattern letters: v".into()),
                    },
                    b'V' if count == 2 => Field::Zone(letter),
                    b'X' | b'x' | b'Z' if count <= 5 => Field::Offset(letter),
                    b'Q' | b'q' | b'Y' | b'w' | b'W' | b'e' | b'c' | b'F' | b'G' | b'y' | b'u' | b'M' | b'L'
                    | b'd' | b'D' | b'E' | b'H' | b'k' | b'h' | b'K' | b'a' | b'm' | b's'
                    | b'S' | b'z' | b'X' | b'x' | b'Z' => {
                        return Err(format!("Too many pattern letters: {}", char::from(letter)));
                    }
                    b'V' => return Err("Pattern letter count must be 2: V".into()),
                    _ => return Err(format!("Unknown pattern letter: {}", char::from(letter))),
                };
                self.parts.push(Part::Field(field, count));
            } else if !quoted && matches!(unit, 91 | 93) {
                self.append_literal(std::mem::take(&mut literal));
                if unit == u16::from(b'[') {
                    self.optional_start();
                } else if !self.optional_end() {
                    return Err("Pattern invalid as it contains ] without previous [".into());
                }
            } else if !quoted && matches!(unit, 35 | 123 | 125) {
                self.append_literal(std::mem::take(&mut literal));
                return Err(format!(
                    "Pattern includes reserved character: '{}'",
                    unit as u8 as char
                ));
            } else {
                literal.push(unit);
            }
        }
        if quoted {
            return Err(format!(
                "Pattern ends with an incomplete string literal: {}",
                String::from_utf16_lossy(pattern)
            ));
        }
        self.append_literal(literal);
        Ok(())
    }

    pub fn format(
        &self,
        value: DateTime,
        available: i32,
        zone: Option<&str>,
        names: &Names<'_>,
        release: i32,
    ) -> Result<Vec<u16>, (String, bool)> {
        self.format_fields(
            value,
            available,
            &Remaining::default(),
            zone,
            names,
            release,
        )
    }

    pub fn format_fields(
        &self,
        value: DateTime,
        available: i32,
        remaining: &Remaining,
        zone: Option<&str>,
        names: &Names<'_>,
        release: i32,
    ) -> Result<Vec<u16>, (String, bool)> {
        let mut cursor = RenderCursor::default();
        match self.advance(
            &mut cursor,
            value,
            available,
            remaining,
            zone,
            names,
            release,
            None,
        ) {
            RenderStep::Done(text) => Ok(text),
            RenderStep::Error(message, unsupported) => Err((message, unsupported)),
            RenderStep::Field(..)
            | RenderStep::CalendarField { .. }
            | RenderStep::Week(..)
            | RenderStep::Quarter(..)
            | RenderStep::BaseDate(_)
            | RenderStep::CalendarLabels => Err(("Unsupported field: TemporalField".into(), true)),
        }
    }

    fn pad_section(&self, output: &mut Vec<u16>, begin: usize, index: usize) -> Result<(), RenderStep> {
        if index > 0 && let Part::Extra(Directive::Pad(width, pad)) = self.parts[index - 1] {
            let size = output.len() - begin;
            if size > width {
                return Err(RenderStep::Error(
                    format!("Cannot print as output of {size} characters exceeds pad width of {width}"),
                    false,
                ));
            }
            output.splice(begin..begin, std::iter::repeat_n(pad, width - size));
        }
        Ok(())
    }

    // Stop before each application callback. Never hold a host lock while
    // executing Java code, which may reenter the same formatter.
    pub fn advance(
        &self,
        cursor: &mut RenderCursor,
        value: DateTime,
        available: i32,
        remaining: &Remaining,
        zone: Option<&str>,
        names: &Names<'_>,
        release: i32,
        mut reply: Option<Option<i64>>,
    ) -> RenderStep {
        if available & (JAPANESE | DATE) == JAPANESE | DATE
            && japanese::supported(value.local().0).is_err()
        {
            return RenderStep::Error(japanese::MINIMUM.into(), false);
        }
        if available & (HIJRAH | DATE) == HIJRAH | DATE
            && let Err(e) = hijrah::parts(value.local().0)
        {
            return RenderStep::Error(e.message, false);
        }
        let RenderCursor {
            output,
            checkpoints,
            values,
            offset_present,
            index,
            published,
            rewind,
        } = cursor;
        while *index < self.parts.len() {
            match &self.parts[*index] {
                Part::Start(span) => checkpoints.push((index.saturating_add(*span), output.len(), *index)),
                Part::End => {
                    if let Some((_, begin, start)) = checkpoints.pop()
                        && let Err(error) = self.pad_section(output, begin, start)
                    {
                        return error;
                    }
                }
                part => {
                    let accessor = available & ACCESSOR != 0;
                    let requests = if accessor { part.requests() } else { &[] };
                    if !requests.is_empty() {
                        if let Some(item) = reply.take() {
                            values.push(item);
                        }
                        if let Some(&(field, optional)) = requests.get(values.len()) {
                            if !matches!(part, Part::IsoTime) || values.len() != 3 || values[2].is_some() {
                                return RenderStep::CalendarField {
                                    field, optional: optional || !checkpoints.is_empty(),
                                    reduced: false, text: false,
                                };
                            }
                        }
                    }
                    // Keep the temporal field across the base date callback.
                    // Missing optional fields must not invoke the base date.
                    let bound;
                    let part = if let Part::Extra(Directive::Reduced(
                        f,
                        min,
                        max,
                        extensions::ReducedBase::Guest(slot),
                    )) = part
                    {
                        if values.is_empty() {
                            let raw = if accessor
                                || (available & APPLICATION != 0 && part.calendar_field().is_some())
                            {
                                let Some(v) = reply.take() else {
                                    return RenderStep::CalendarField {
                                        field: *f,
                                        optional: !checkpoints.is_empty(),
                                        reduced: false,
                                        text: false,
                                    };
                                };
                                v
                            } else {
                                None
                            };
                            if Selector::Standard(*f)
                                .value(value, available, release, raw, &remaining.chrono)
                                .is_ok()
                            {
                                values.push(raw);
                                return RenderStep::BaseDate(*slot);
                            }
                            // Preserve the field's standard missing-value diagnostic.
                            reply = Some(raw);
                            part
                        } else {
                            let Some(Some(day)) = reply.take() else {
                                return RenderStep::BaseDate(*slot);
                            };
                            reply = values.pop();
                            bound = Part::Extra(Directive::Reduced(
                                *f,
                                *min,
                                *max,
                                extensions::ReducedBase::EpochDay(day),
                            ));
                            &bound
                        }
                    } else {
                        part
                    };
                    let custom = match part {
                        Part::Lookup(Selector::Custom(slot), _)
                        | Part::Number(Selector::Custom(slot), _) => {
                            let Some(value) = reply.take() else {
                                return RenderStep::Field(*slot, !checkpoints.is_empty());
                            };
                            value
                        }
                        Part::Quarter(..) if accessor => {
                            // A partial accessor may expose QuarterOfYear directly,
                            // without exposing any of the constituent date fields.
                            let Some(value) = reply.take() else {
                                return RenderStep::Quarter(!checkpoints.is_empty());
                            };
                            value
                        }
                        Part::Week(field, width) if available & (APPLICATION | ACCESSOR) != 0 => {
                            let Some(value) = reply.take() else {
                                return RenderStep::Week(
                                    *field,
                                    !checkpoints.is_empty(),
                                    matches!(field, week::Field::WeekBasedYear) && *width == 2,
                                );
                            };
                            value
                        }
                        _ if accessor && let Some(field) = part.standard_field() => {
                            let Some(value) = reply.take() else {
                                return RenderStep::CalendarField {
                                    field,
                                    optional: !checkpoints.is_empty()
                                        || matches!(part, Part::IsoOffset { optional: true, .. }),
                                    reduced: false,
                                    text: part.calendar_text(),
                                };
                            };
                            value
                        }
                        _ if available & APPLICATION != 0
                            && let Some(field) = part.calendar_field() =>
                        {
                            let Some(value) = reply.take() else {
                                return RenderStep::CalendarField {
                                    field,
                                    optional: !checkpoints.is_empty(),
                                    reduced: matches!(part, Part::Field(Field::Year(_), 2)),
                                    text: part.calendar_text(),
                                };
                            };
                            value
                        }
                        Part::Field(Field::AmPm, _)
                            if available & (APPLICATION | TIME) == APPLICATION | TIME =>
                        {
                            // Time comes from the original accessor, not the provider date.
                            if reply.take().is_none() {
                                return RenderStep::CalendarLabels;
                            }
                            None
                        }
                        _ => None,
                    };
                    // The optional region in ISO_DATE_TIME is nested inside
                    // the optional offset, even if zoneId() returns a region.
                    if accessor && matches!(part, Part::IsoOffset { .. }) {
                        *offset_present = custom.is_some();
                    }
                    let zone = if accessor && matches!(part, Part::IsoRegion) && !*offset_present {
                        None
                    } else {
                        zone
                    };
                    let begin = output.len();
                    let result = if !requests.is_empty() {
                        let rendered = part.render_accessor(output, values);
                        values.clear();
                        rendered
                    } else {
                        part.render(
                        output,
                        value,
                        available,
                        remaining,
                        zone,
                        names,
                        release,
                        !checkpoints.is_empty(),
                        custom,
                        )
                    };
                    if let Err((message, missing)) = result {
                        if missing && let Some((end, length, start)) = checkpoints.pop() {
                            if length < *published {
                                *rewind += *published - length;
                                *published = length;
                            }
                            output.truncate(length);
                            if let Err(error) = self.pad_section(output, length, start) {
                                return error;
                            }
                            *index = end;
                            continue;
                        }
                        return RenderStep::Error(message, missing);
                    }
                    if let Err(error) = self.pad_section(output, begin, *index) {
                        return error;
                    }
                    if let Some(style) = self.decimal
                        && part.numeric()
                    {
                        for unit in &mut output[begin..] {
                            *unit = localize(*unit, style);
                        }
                    }
                }
            }
            *index += 1;
        }
        let mut text = std::mem::take(output);
        if *published != 0 {
            text.drain(..std::mem::take(published));
        }
        RenderStep::Done(text)
    }

    pub fn parse(
        &self,
        text: &[u16],
        names: &Names<'_>,
        override_zone: Option<&str>,
        release: i32,
        resolver: Resolver,
        calendar: i32,
    ) -> Result<(DateTime, Option<String>), ParseError> {
        self.parse_fields(text, names, false, release, calendar, resolver)?
            .zoned(override_zone, release, resolver)
    }

    pub fn parse_temporal(
        &self,
        text: &[u16],
        names: &Names<'_>,
        override_zone: Option<&str>,
        insensitive: bool,
        release: i32,
        resolver: Resolver,
        calendar: i32,
    ) -> Result<Resolved, ParseError> {
        if calendar & APPLICATION != 0 {
            return Ok(self
                .parse_fields(text, names, insensitive, release, calendar, resolver)?
                .application_fields(override_zone));
        }
        self.parse_fields(text, names, insensitive, release, calendar, resolver)?
            .resolve(override_zone, release, resolver)
    }

    pub fn parse_prefix(
        &self,
        text: &[u16],
        names: &Names<'_>,
        release: i32,
    ) -> Result<(Option<Resolved>, usize), ParseError> {
        let (parsed, length) = self.read_prefix(text, names, false, release, 0, Resolver::Smart)?;
        Ok((parsed.resolve(None, release, Resolver::Smart).ok(), length))
    }

    fn parse_fields(
        &self,
        text: &[u16],
        names: &Names<'_>,
        insensitive: bool,
        release: i32,
        calendar: i32,
        resolver: Resolver,
    ) -> Result<Parsed, ParseError> {
        let (fields, length) = self.read_prefix(text, names, insensitive, release, calendar, resolver)?;
        if length != text.len() {
            return Err(ParseError::trailing(length));
        }
        self.filter_fields(fields)
    }

    fn read_prefix(
        &self,
        text: &[u16],
        names: &Names<'_>,
        insensitive: bool,
        release: i32,
        calendar: i32,
        resolver: Resolver,
    ) -> Result<(Parsed, usize), ParseError> {
        let mut state = ParseCursor::new(insensitive, calendar);
        state.fields.strict_rfc = resolver == Resolver::Strict;
        self.read_parts(&mut state, text, names, release, false, None)?;
        Ok((state.fields, state.position))
    }

    // Pause only at a text field actually reached by the parser. Optional
    // rollback restores fields and input position, never application calls.
    fn read_parts(
        &self,
        state: &mut ParseCursor,
        text: &[u16],
        names: &Names<'_>,
        release: i32,
        provider: bool,
        mut labels: Option<i32>,
    ) -> Result<(), ParseError> {
        let numeric = self.decimal.map(|style| {
            text.iter()
                .map(|&u| normalize(u, style))
                .collect::<Vec<_>>()
        });
        let mut parser = Parser {
            text,
            position: state.position,
        };
        while state.index < self.parts.len() {
            match &self.parts[state.index] {
                Part::Start(span) => state.checkpoints.push((
                    state.index.saturating_add(*span),
                    parser.position,
                    state.fields.clone(),
                )),
                Part::End => {
                    state.checkpoints.pop();
                }
                part => {
                    if provider && part.calendar_text() {
                        let Some(mask) = labels.take() else { break };
                        state.fields.calendar = APPLICATION | (mask & TEXT_CALENDAR);
                    }
                    parser.text = if part.numeric() {
                        numeric.as_deref().unwrap_or(text)
                    } else {
                        text
                    };
                    // A padded field parses its own bounded slice. Adjacent
                    // numeric fields outside it cannot reserve any of its digits.
                    let result = (|| {
                        let mut following = &self.parts[state.index + 1..];
                        let end = state.pad_end.take();
                        if let Some(end) = end {
                            if !state.fields.lenient && end > text.len() {
                                return Err(ParseError::syntax(parser.position));
                            }
                            parser.text = &parser.text[..end.min(text.len())];
                            following = &[];
                        }
                        if let Part::Extra(Directive::Pad(width, _)) = part {
                            state.pad_end = Some(parser.position + width);
                        }
                        let content_start = parser.position;
                        let bound;
                        let part = if let Part::Extra(Directive::Reduced(
                            f,
                            min,
                            max,
                            extensions::ReducedBase::Guest(slot),
                        )) = part
                        {
                            if let Some(day) = state.day.take() {
                                bound = Part::Extra(Directive::Reduced(
                                    *f,
                                    *min,
                                    *max,
                                    extensions::ReducedBase::EpochDay(day),
                                ));
                                &bound
                            } else {
                                // A failed optional must not call the application.
                                // Check the digits first, then suspend at this part.
                                let mut probe = Parser {
                                    text: parser.text,
                                    position: parser.position,
                                };
                                extensions::reduced_digits(
                                    &mut probe,
                                    state.fields.lenient,
                                    *min,
                                    *max,
                                )?;
                                state.pad_end = end;
                                state.request = Some(*slot);
                                return Ok(());
                            }
                        } else {
                            part
                        };
                        part.read(
                            &mut parser,
                            &mut state.fields,
                            state.index > 0
                                && matches!(self.parts[state.index - 1], Part::Number(..)),
                            following,
                            names,
                            &mut state.insensitive,
                            release,
                        )?;
                        if end.is_some_and(|end| !state.fields.lenient && parser.position != end) {
                            return Err(ParseError::syntax(content_start));
                        }
                        Ok(())
                    })();
                    if state.request.is_some() {
                        break;
                    }
                    if let Err(error) = result {
                        // Case directives are parser settings, not parsed field values.
                        if error.cause.is_none()
                            && let Some((end, position, previous)) = state.checkpoints.pop()
                        {
                            state.fields = previous;
                            parser.position = position;
                            state.index = end;
                            continue;
                        }
                        return Err(error);
                    }
                }
            }
            state.index += 1;
        }
        state.position = parser.position;
        Ok(())
    }
}

struct ParseCursor {
    request: Option<usize>,
    day: Option<i64>,
    pad_end: Option<usize>,
    index: usize,
    position: usize,
    insensitive: bool,
    fields: Parsed,
    checkpoints: Vec<(usize, usize, Parsed)>,
}

impl ParseCursor {
    fn new(insensitive: bool, calendar: i32) -> Self {
        Self {
            request: None,
            day: None,
            pad_end: None,
            index: 0,
            position: 0,
            insensitive,
            fields: Parsed {
                calendar,
                ..Parsed::default()
            },
            checkpoints: Vec::new(),
        }
    }
}

pub const REQUEST_LABELS: i32 = -2;
// Successful provider parse with localized fields in the result buffer.
pub const PROVIDER_WEEKS: i32 = -3;
/// Resolution failed at index zero with an ArithmeticException.
pub const ARITHMETIC_ERROR: i32 = -4;

impl Pattern {
    pub fn has_guest_dates(&self) -> bool {
        self.guest_dates
    }
}

pub const REQUEST_DATE: i32 = -5;
// Rendering reserves 16..=19 for quarter and week fields.
pub const RENDER_DATE: i32 = 20;

pub struct ProviderParse {
    calendar: i32,
    resolver: Resolver,
    text: Vec<u16>,
    zone: Option<String>,
    state: ParseCursor,
}

impl ProviderParse {
    pub fn new(text: Vec<u16>, zone: Option<String>, calendar: i32, resolver: Resolver) -> Self {
        let mut state = ParseCursor::new(false, calendar);
        state.fields.strict_rfc = resolver == Resolver::Strict;
        Self {
            text,
            zone,
            calendar,
            resolver,
            state,
        }
    }

    pub fn request(&self) -> i32 {
        self.state
            .request
            .map_or(REQUEST_LABELS, |slot| REQUEST_DATE - slot as i32)
    }

    pub fn supply_day(&mut self, day: i64) {
        if self.state.request.take().is_some() {
            self.state.day = Some(day);
        }
    }

    pub fn calendar(&self) -> i32 {
        self.calendar
    }

    fn scanned(
        &mut self,
        pattern: &Pattern,
        names: &Names<'_>,
        release: i32,
        labels: Option<i32>,
        provider: bool,
    ) -> Result<bool, ParseError> {
        pattern.read_parts(
            &mut self.state,
            &self.text,
            names,
            release,
            provider,
            labels,
        )?;
        Ok(self.state.index == pattern.parts.len())
    }

    pub fn positioned(
        &mut self,
        pattern: &Pattern,
        names: &Names<'_>,
        release: i32,
        raw: bool,
    ) -> Result<Option<(Resolved, usize)>, ParseError> {
        if !self.scanned(pattern, names, release, None, false)? {
            return Ok(None);
        }
        let parsed = std::mem::take(&mut self.state.fields);
        let value =
            pattern.position_result(parsed, release, self.resolver, self.zone.as_deref(), raw)?;
        Ok(Some((value, self.state.position)))
    }

    pub fn zoned(
        &mut self,
        pattern: &Pattern,
        names: &Names<'_>,
        release: i32,
    ) -> Result<Option<(DateTime, Option<String>)>, ParseError> {
        if !self.scanned(pattern, names, release, None, false)? {
            return Ok(None);
        }
        if self.state.position != self.text.len() {
            return Err(ParseError::trailing(self.state.position));
        }
        let parsed = pattern.filter_fields(std::mem::take(&mut self.state.fields))?;
        parsed
            .zoned(self.zone.as_deref(), release, self.resolver)
            .map(Some)
    }

    pub fn text(&self) -> &[u16] {
        &self.text
    }

    pub fn advance(
        &mut self,
        pattern: &Pattern,
        names: &Names<'_>,
        release: i32,
        labels: Option<i32>,
    ) -> Result<Option<Resolved>, ParseError> {
        let provider = self.calendar == APPLICATION;
        if !self.scanned(pattern, names, release, labels, provider)? {
            return Ok(None);
        }
        if self.state.position != self.text.len() {
            return Err(ParseError::trailing(self.state.position));
        }
        let parsed = std::mem::take(&mut self.state.fields);
        if provider {
            Ok(Some(parsed.application_fields(self.zone.as_deref())))
        } else {
            pattern
                .filter_fields(parsed)?
                .resolve(self.zone.as_deref(), release, self.resolver)
                .map(Some)
        }
    }
}

fn remaining_value(fields: &[(ChronoField, i64)], key: ChronoField) -> Option<i64> {
    fields.iter().find_map(|&(f, n)| (f == key).then_some(n))
}

impl Part {
    fn calendar_text(&self) -> bool {
        matches!(
            self,
            Part::Field(Field::Era(_) | Field::Weekday(_) | Field::AmPm, _)
                | Part::Field(Field::Month(_), 3..=5)
        )
    }

    fn calendar_field(&self) -> Option<ChronoField> {
        self.standard_field().filter(|&field| calendar_date::is_date(field))
    }

    fn standard_field(&self) -> Option<ChronoField> {
        let field = match self {
            Part::IsoOffset { .. } => ChronoField::OffsetSeconds,
            Part::Number(Selector::ModifiedJulianDay, _) => ChronoField::EpochDay,
            Part::Field(field, _) => field.attributes().1?,
            Part::Number(Selector::Standard(f), _)
            | Part::Extra(Directive::Reduced(f, ..))
            | Part::Lookup(Selector::Standard(f), _) => *f,
            _ => return None,
        };
        Some(field)
    }

    fn render(
        &self,
        output: &mut Vec<u16>,
        value: DateTime,
        available: i32,
        remaining: &Remaining,
        zone: Option<&str>,
        names: &Names<'_>,
        release: i32,
        optional: bool,
        custom: Option<i64>,
    ) -> Result<(), (String, bool)> {
        // Offset printers use Math.toIntExact even for optional sections.
        // Numeric appendValue and zone queries use different conversions.
        if matches!(
            self,
            Part::IsoOffset { .. }
                | Part::Field(Field::Offset(_), _)
                | Part::Extra(Directive::Offset(..))
                | Part::Rfc1123
        ) && custom
            .or_else(|| remaining_value(&remaining.chrono, ChronoField::OffsetSeconds))
            .is_some_and(|n| i32::try_from(n).is_err())
        {
            return Err((OFFSET_OVERFLOW.into(), false));
        }
        let (field, width) = match self {
            Part::Start(_) | Part::End => unreachable!(),
            Part::Invalid(message) => return Err((message.clone(), false)),
            Part::Literal(text) => {
                output.extend_from_slice(text);
                return Ok(());
            }
            Part::Quarter(width, _) => {
                let quarter = custom.or(remaining.quarter).or_else(|| {
                    if available & (CALENDAR | APPLICATION | YEAR_ONLY) != 0 {
                        return None;
                    }
                    let month = if available & DATE != 0 {
                        value.field(MONTH)
                    } else {
                        remaining_value(&remaining.chrono, ChronoField::MonthOfYear)?
                    };
                    Some(month.wrapping_add(2) / 3)
                }).ok_or_else(|| ("Unsupported field: QuarterOfYear".to_string(), true))?;
                if *width >= 3 && (1..=4).contains(&quarter) {
                    output.extend(names.quarters(*width)[quarter as usize - 1].encode_utf16());
                } else if *width == 2 {
                    let fixed = builder::Number::Value {
                        min: 2,
                        max: 2,
                        sign: builder::Sign::NotNegative,
                    };
                    output.extend(fixed.format(quarter, "QuarterOfYear")?.encode_utf16());
                } else {
                    output.extend(quarter.to_string().encode_utf16());
                }
                return Ok(());
            }
            Part::Extra(d) => {
                return d.render(
                    output, value, available, remaining, zone, names, release, custom,
                );
            }
            Part::Insensitive(_) | Part::Boundary(_) => return Ok(()),
            Part::Lookup(field, table) => {
                table.format(
                    field.value(value, available, release, custom, &remaining.chrono)?,
                    output,
                );
                return Ok(());
            }
            Part::Number(field, number) => {
                output.extend(
                    number
                        .format(
                            field.value(value, available, release, custom, &remaining.chrono)?,
                            field.label(),
                        )?
                        .encode_utf16(),
                );
                return Ok(());
            }
            Part::Instant(precision) => {
                if available & INSTANT == 0
                    && available & (DATE | TIME | OFFSET) != DATE | TIME | OFFSET
                {
                    return Err(("Unsupported field: InstantSeconds".into(), true));
                }
                let instant = crate::wasm::archive_runtime::instant::Instant {
                    seconds: value.seconds,
                    nanos: value.nanos,
                };
                output.extend(instant.format_precision(*precision).encode_utf16());
                return Ok(());
            }
            Part::IsoTime | Part::Rfc1123 => {
                let (style, required) = if matches!(self, Part::IsoTime) {
                    (ISO_TIME, TIME)
                } else {
                    (RFC_1123, DATE | TIME | OFFSET)
                };
                for (bit, field) in [
                    (DATE, "DayOfMonth"),
                    (TIME, "HourOfDay"),
                    (OFFSET, "OffsetSeconds"),
                ] {
                    if required & bit != 0 && available & bit == 0 {
                        return Err((format!("Unsupported field: {field}"), true));
                    }
                }
                output.extend(
                    value
                        .format(style, zone)
                        .map_err(|message| (message, false))?
                        .encode_utf16(),
                );
                return Ok(());
            }
            Part::IsoOffset { optional, .. } => {
                if available & ACCESSOR != 0 {
                    if let Some(offset) = custom {
                        output.extend(offset_id(offset as i32).encode_utf16());
                        return Ok(());
                    }
                }
                if *optional && available & OFFSET == 0 {
                    return Ok(());
                }
                if available & OFFSET == 0 {
                    return Err(("Unsupported field: OffsetSeconds".into(), true));
                }
                output.extend(offset_id(value.offset).encode_utf16());
                return Ok(());
            }
            Part::IsoRegion => {
                if let Some(id) = zone.filter(|id| !id.starts_with(['+', '-']) && *id != "Z") {
                    output.push(u16::from(b'['));
                    output.extend(id.encode_utf16());
                    output.push(u16::from(b']'));
                }
                return Ok(());
            }
            Part::Week(field, width) => {
                let n = if available & (APPLICATION | ACCESSOR) != 0 {
                    custom.ok_or_else(|| (format!("Unsupported field: {}", field.name()), true))?
                } else {
                    localized_week::number(
                        names.week,
                        *field,
                        value.local().0,
                        available,
                        remaining,
                    )?
                };
                if matches!(field, week::Field::WeekBasedYear) {
                    render_year(output, n, *width);
                } else {
                    output.extend(format!("{n:0w$}", w = *width).encode_utf16());
                }
                return Ok(());
            }
            Part::Field(field, width) => (*field, *width),
        };
        let (required, key, selector) = field.attributes();
        // A field that survived resolution is available only under its exact
        // key. In particular Year does not imply YearOfEra or Era.
        let provider = (available & APPLICATION != 0 && required & DATE != 0)
            || (available & ACCESSOR != 0 && key.is_some());
        let raw = if provider {
            custom
        } else if available & required == 0 {
            key.and_then(|key| remaining_value(&remaining.chrono, key))
        } else {
            None
        };
        if (provider || available & required == 0) && raw.is_none() {
            let name = key.map_or("ZoneId", ChronoField::label);
            if required == ZONE && !optional {
                return Err((ZONE_QUERY_ERROR.into(), false));
            }
            return Err((format!("Unsupported field: {name}"), true));
        }
        let mut number = if let Some(number) = raw {
            number
        } else if available & HIJRAH != 0 && matches!(selector, YEAR | MONTH | DAY) {
            let (y, m, d) = hijrah::parts(value.local().0).map_err(|e| (e.message, false))?;
            match selector {
                YEAR => y,
                MONTH => m,
                _ => d,
            }
        } else {
            value.field(selector)
        };
        if raw.is_none() && selector == YEAR {
            if let Some(kind) = calendar(available) {
                number += shifted::year_shift(kind);
            }
        }
        // CalendarDataUtility takes int keys, while ISO text maps use Long.
        // Keep the original value for numeric fallback and numeric patterns.
        let calendar_name = available & (CALENDAR | APPLICATION | NON_ISO_TEXT) != 0;
        let name_key = if calendar_name {
            i64::from(number as i32)
        } else {
            number
        };
        match field {
            Field::Month(standalone) if width >= 3 => {
                match name_key {
                    // Calendar.UNDECIMBER has an empty display name.
                    13 if calendar_name => {}
                    1..=12 => {
                        let month = name_key as usize;
                        let label = if text_calendar(available) == HIJRAH {
                            names
                                .calendar_eras
                                .hijrah_month(Names::era_style(standalone, width), month)
                        } else {
                            names.months(standalone, width)[month - 1]
                        };
                        output.extend(label.encode_utf16());
                    }
                    _ => output.extend(number.to_string().encode_utf16()),
                }
            }
            Field::Era(true) if available & (CALENDAR | APPLICATION) == 0 => {
                // A complete ISO date supplies the year, a partial parse the era.
                let era = raw.unwrap_or_else(|| i64::from(number > 0));
                output.extend(era.to_string().encode_utf16());
            }
            Field::Era(standalone) if raw.is_some() => {
                let labels = names.provider_eras(available, standalone, width, release);
                // ISO keys are longs. Calendar name lookup narrows to int,
                // but the numeric fallback still prints the original long.
                let index = if available & (JAPANESE_ERA | JAPANESE) != 0 {
                    if number == -999 {
                        0
                    } else {
                        i64::from((number as i32).wrapping_add(2))
                    }
                } else {
                    name_key
                };
                if let Some(label) = usize::try_from(index)
                    .ok()
                    .and_then(|i| labels.get(i))
                    .copied()
                    .flatten()
                {
                    output.extend(label.encode_utf16());
                } else {
                    output.extend(number.to_string().encode_utf16());
                }
            }
            Field::Era(standalone) => {
                let index = usize::from(number > 0);
                let label = if available & HIJRAH != 0 {
                    names
                        .calendar_eras
                        .date_era(9 * 6 + Names::era_style(standalone, width), release)
                } else if available & JAPANESE != 0 {
                    let slot = (japanese::era(value.local().0) + 1) as usize * 6
                        + Names::era_style(standalone, width);
                    names.calendar_eras.date_era(slot, release)
                } else if let Some(kind) = calendar(available) {
                    let first = if kind == shifted::MINGUO { 5 } else { 7 };
                    let slot = (first + index) * 6 + Names::era_style(standalone, width);
                    names.calendar_eras.date_era(slot, release)
                } else {
                    names.era_names(standalone, width)[index]
                };
                output.extend(label.encode_utf16());
            }
            Field::Weekday(standalone) => {
                // Calendar is Sunday-first. Its text provider maps indices
                // above SATURDAY to SUNDAY after the Java int addition.
                let index = if calendar_name {
                    let index = (number as i32).wrapping_add(1);
                    if index > 7 { 1 } else { index }
                } else if (1..=7).contains(&number) {
                    number as i32 % 7 + 1
                } else {
                    -1
                };
                if (1..=7).contains(&index) {
                    output.extend(names.weekdays(standalone, width)[index as usize].encode_utf16());
                } else {
                    output.extend(number.to_string().encode_utf16());
                }
            }
            Field::Year(era) => {
                let year = if raw.is_some() {
                    number
                } else if era && available & JAPANESE != 0 {
                    japanese::year_of_era(value.local().0)
                } else if era && number <= 0 {
                    1 - number
                } else {
                    number
                };
                render_year(output, year, width);
            }
            Field::Fraction => {
                let digits = raw.unwrap_or(i64::from(value.nanos)) / 10_i64.pow((9 - width) as u32);
                output.extend(format!("{digits:0width$}").encode_utf16());
            }
            Field::Period => {
                let label = names
                    .periods
                    .and_then(|p| p.format(width, number / 60))
                    .ok_or_else(|| ("Unsupported field: DayPeriod".to_string(), true))?;
                output.extend(label.encode_utf16());
            }
            Field::AmPm => {
                let index = raw.unwrap_or(number / 12);
                let key = if raw.is_some() { name_key } else { index };
                let label = match key {
                    0..=1 => names.am_pm.get(key as usize).copied(),
                    2..=11 if calendar_name => {
                        names.periods.and_then(|p| p.calendar_name(key as usize))
                    }
                    _ => None,
                };
                if let Some(name) = label {
                    output.extend(name.encode_utf16());
                } else {
                    output.extend(index.to_string().encode_utf16());
                }
            }
            Field::ClockHourOfDay => {
                let hour = if number == 0 { 24 } else { number };
                output.extend(format!("{hour:0width$}").encode_utf16());
            }
            Field::ClockHourOfHalfDay | Field::HourOfHalfDay => {
                let hour = number % 12;
                let hour = if hour == 0 && matches!(field, Field::ClockHourOfHalfDay) {
                    12
                } else {
                    hour
                };
                output.extend(format!("{hour:0width$}").encode_utf16());
            }
            Field::Offset(letter) => {
                output.extend(
                    offset::render(raw.map_or(value.offset, |n| n as i32), letter, width, names.offset_prefix).encode_utf16(),
                );
            }
            Field::Zone(letter) => {
                let id = zone.map_or_else(|| offset_id(value.offset), str::to_owned);
                let label = if letter == b'V' {
                    None
                } else {
                    // A zone override on a LocalDateTime does not supply an
                    // instant. A gap or fold has no unique daylight/standard name.
                    let instant = if letter == b'v' {
                        None
                    } else if available & INSTANT != 0 || available & (DATE | TIME | OFFSET) == DATE | TIME | OFFSET {
                        Some(value.seconds)
                    } else if available & (DATE | TIME) == DATE | TIME {
                        super::zone(&id, false).ok().and_then(|region| {
                            let (kind, offset, _) = region.local_offsets(value.seconds);
                            (kind == LOCAL_NORMAL).then(|| value.seconds - i64::from(offset))
                        })
                    } else {
                        None
                    };
                    let base = if instant.is_none() {
                        4
                    } else if super::zone(&id, false)
                        .is_ok_and(|region| region.season_offsets(instant.unwrap()).1 != 0)
                    {
                        2
                    } else {
                        0
                    };
                    let style = base + usize::from(width < 4);
                    zone_names::display(release, 'F', names.locale_tag, &id, style)
                        .or_else(|| {
                            // Some regions have no DateFormatSymbols row in the
                            // root locale. Use the TimeZone name or GMT offset.
                            if release < 25 || base == 4 {
                                return None;
                            }
                            let rules = region_rules(&id)?;
                            zone_names::display(release, 'T', names.locale_tag, &id, style ^ 1)
                                .or_else(|| {
                                    let at = Timestamp::from_second(instant?).ok()?;
                                    let seconds = rules.to_offset(at).seconds();
                                    Some(offset::render(seconds, b'Z', 4, "GMT"))
                                })
                        })
                };
                output.extend(label.as_deref().unwrap_or(&id).encode_utf16());
            }
            _ => output.extend(format!("{number:0width$}").encode_utf16()),
        }
        Ok(())
    }

    fn read(
        &self,
        parser: &mut Parser<'_>,
        fields: &mut Parsed,
        after_number: bool,
        following: &[Part],
        names: &Names<'_>,
        case_insensitive: &mut bool,
        release: i32,
    ) -> Result<(), ParseError> {
        let first = parser.position;
        let insensitive = *case_insensitive;
        let (field, width) = match self {
            Part::Start(_) | Part::End => unreachable!(),
            Part::Literal(literal) => {
                let tail = &parser.text[parser.position..];
                if !tail.get(..literal.len()).is_some_and(|value| {
                    value == literal || insensitive && insensitive_eq(value, literal)
                }) {
                    return Err(ParseError::syntax(parser.position));
                }
                parser.position += literal.len();
                return Ok(());
            }
            Part::Insensitive(value) => {
                *case_insensitive = *value;
                return Ok(());
            }
            Part::Invalid(message) => return Err(ParseError::invalid(message.clone())),
            Part::Quarter(width, _) => {
                let quarter = if *width >= 3 && fields.lenient {
                    lenient_text(
                        parser, insensitive,
                        [3, 4, 5].map(|width| &names.quarters(width)[..]),
                        |index| index as i64 + 1,
                    )?
                } else if *width >= 3 {
                    parse_name(parser, names.quarters(*width), insensitive)? as i64 + 1
                } else {
                    let max = if *width == 2 { 2 } else { 19 };
                    let limit = reserved_width(parser, following, *width, max, release);
                    year_digits(parser, *width, limit).ok_or_else(|| ParseError::syntax(first))?
                };
                return set(&mut fields.quarter, quarter, first);
            }
            Part::Extra(d) => return d.read(parser, fields, names, case_insensitive, release),
            Part::Boundary(_) => return Ok(()),
            Part::Lookup(field, table) => {
                table.parse(*field, parser, fields, insensitive, release)?;
                return Ok(());
            }
            Part::Number(field, number) => {
                number.parse(*field, parser, after_number, following, fields, release)?;
                return Ok(());
            }
            Part::Instant(precision) => {
                use crate::wasm::archive_runtime::instant;
                if *precision == 0 {
                    return Err(ParseError::invalid(
                        "Maximum width must be from 1 to 9 inclusive but was 0",
                    ));
                }
                let (value, length, leap) =
                    instant::parse_prefix(&parser.text[first..], release, *precision, insensitive)
                        .map_err(|e| match e.kind {
                            instant::ParseErrorKind::OffsetRange => ParseError::invalid(
                                "Value out of range: Hour[0-23], Minute[0-59], Second[0-59]",
                            ),
                            _ => ParseError::syntax(first + e.index),
                        })?;
                fields.capture(ChronoField::InstantSeconds, value.seconds, first)?;
                fields.capture(ChronoField::NanoOfSecond, i64::from(value.nanos), first)?;
                fields.leap_second |= leap;
                parser.position += length;
                return Ok(());
            }
            Part::IsoTime => {
                fields.parse_time(parser, false)?;
                return Ok(());
            }
            Part::IsoOffset { optional: true, .. } => {
                if let Some(offset) = parser.optional_offset() {
                    set(&mut fields.offset, i64::from(offset), first)?;
                }
                return Ok(());
            }
            Part::IsoOffset {
                require_minutes, ..
            } => {
                set(
                    &mut fields.offset,
                    i64::from(parser.offset(false, *require_minutes || release == 8)?),
                    first,
                )?;
                return Ok(());
            }
            Part::IsoRegion => {
                if fields.offset.is_some()
                    && let Some((end, zone)) = builder::iso_region(parser)
                {
                    fields.zone = Some(zone);
                    parser.position = end;
                    *case_insensitive = false;
                }
                return Ok(());
            }
            Part::Rfc1123 => {
                fields.parse_rfc(parser, release)?;
                return Ok(());
            }
            Part::Week(field, width) => {
                return localized_week::read(
                    *field, *width, names.week, parser, fields, following, release,
                );
            }
            Part::Field(field, width) => (*field, *width),
        };
        let width = if fields.lenient && width==2 && !matches!(field,Field::Offset(_) | Field::Zone(_) | Field::Fraction | Field::Year(_)) {1} else {width};
        let number_width = if width == 1 { 2 } else { width };
        match field {
            Field::Era(standalone) => {
                let era = if fields.calendar & APPLICATION != 0 {
                    let labels = names.provider_eras(fields.calendar, standalone, width, release);
                    let options = labels.map(|v| v.unwrap_or(""));
                    if options.iter().enumerate().all(|(index, label)| {
                        label.is_empty()
                            || (label.len() == 1 && label.as_bytes()[0] == b'0' + index as u8)
                    }) {
                        read_year(parser, following, 1, 19, release)?
                    } else {
                        parse_name(parser, &options, insensitive)? as i64
                    }
                } else if fields.calendar == 0 && fields.lenient {
                    lenient_text(parser, insensitive, names.eras, |index| index as i64)?
                } else if fields.calendar == 0 && standalone {
                    read_year(parser, following, 1, 19, release)?
                } else if fields.calendar == 0 {
                    parse_name(parser, names.era_names(standalone, width), insensitive)? as i64
                } else {
                    let (start, count, base) = match fields.calendar {
                        JAPANESE => (0, 5, -1),
                        MINGUO => (5, 2, 0),
                        THAI => (7, 2, 0),
                        HIJRAH => (9, 1, 1),
                        _ => return Err(ParseError::syntax(first)),
                    };
                    let style = Names::era_style(standalone, width);
                    let mut labels = [""; 5];
                    for (n, label) in labels[..count].iter_mut().enumerate() {
                        *label = names
                            .calendar_eras
                            .date_era((start + n) * 6 + style, release);
                    }
                    base + parse_name(parser, &labels[..count], insensitive)? as i64
                };
                set(&mut fields.era, era, first)?;
            }
            Field::Year(era) => {
                let year = if fields.lenient && width == 2 {
                    let max = reserved_width(parser, following, 1, 9, release);
                    parser.number(1, max)?
                } else {
                    read_year(parser, following, width, 10, release)?
                };
                let year = if width == 2 && parser.position - first == 2 {
                    // Reduced years use 2000-01-01 converted to the effective
                    // calendar, including its then-current year of era.
                    let base = if fields.calendar == 0 || fields.calendar & APPLICATION != 0 {
                        // Preserve the token for application_fields, which can
                        // only evaluate the effective base date in the guest.
                        fields.reduced[usize::from(era)] = true;
                        2000
                    } else if era && fields.calendar == JAPANESE {
                        // An era starts at year 1. Using Heisei 12 (2000-01-01)
                        // as a pivot turns years 01 through 11 into 101 through 111.
                        1
                    } else {
                        use crate::wasm::archive_runtime::chrono::Field as F;
                        let f = if era { F::YearOfEra } else { F::Year };
                        calendar_date::get(fields.calendar, release, epoch_day(2000, 1, 1), f)
                            .ok_or_else(|| ParseError::syntax(first))?
                    };
                    base + (year - base).rem_euclid(100)
                } else {
                    year
                };
                let slot = if era {
                    &mut fields.year_of_era
                } else {
                    &mut fields.year
                };
                set(slot, year, first)?;
            }
            Field::Month(standalone) if width >= 3 => {
                let hijrah;
                let values = if text_calendar(fields.calendar) == HIJRAH {
                    let style = Names::era_style(standalone, width);
                    hijrah = std::array::from_fn::<_, 12, _>(|i| {
                        names.calendar_eras.hijrah_month(style, i + 1)
                    });
                    &hijrah[..]
                } else {
                    names.months(standalone, width)
                };
                // Non-ISO text iterators require unambiguous labels. A
                // duplicated narrow month switches the parser to numbers.
                let month = if fields.lenient && text_calendar(fields.calendar) != HIJRAH {
                    lenient_text(
                        parser, insensitive,
                        TEXT_STYLES.map(|(standalone, width)| names.months(standalone, width)),
                        |index| index as i64 + 1,
                    )?
                } else if fields.calendar & APPLICATION != 0 && duplicate_labels(values) {
                    read_year(parser, following, 1, 19, release)?
                } else {
                    (parse_name(parser, values, insensitive)? + 1) as i64
                };
                set(&mut fields.month, month, first)?;
            }
            Field::Weekday(standalone) => {
                let iso_day = |index: usize| ((index + 5) % 7 + 1) as i64;
                let weekday = if fields.lenient {
                    lenient_text(
                        parser, insensitive,
                        TEXT_STYLES.map(|(standalone, width)| names.weekdays(standalone, width)),
                        iso_day,
                    )?
                } else {
                    iso_day(parse_name(parser, names.weekdays(standalone, width), insensitive)?)
                };
                set(&mut fields.weekday, weekday, first)?;
            }
            Field::Period => {
                let periods = names.periods.ok_or_else(|| ParseError::syntax(first))?;
                fields.period = Some(periods.parse(parser, width, insensitive)?);
            }
            Field::AmPm => {
                let half_day = if fields.lenient {
                    lenient_text(parser, insensitive, [names.am_pm], |index| index as i64)?
                } else {
                    parse_name(parser, names.am_pm, insensitive)? as i64
                };
                set(&mut fields.am_pm, half_day, first)?;
            }
            Field::Month(_)
            | Field::Day
            | Field::Hour
            | Field::ClockHourOfDay
            | Field::ClockHourOfHalfDay
            | Field::HourOfHalfDay
            | Field::Minute
            | Field::Second => {
                let target = match field {
                    Field::Month(_) => &mut fields.month,
                    Field::Day => &mut fields.day,
                    Field::Hour => &mut fields.hour,
                    Field::ClockHourOfDay => &mut fields.clock_hour_day,
                    Field::ClockHourOfHalfDay => &mut fields.clock_hour_half,
                    Field::HourOfHalfDay => &mut fields.hour_half,
                    Field::Minute => &mut fields.minute,
                    _ => &mut fields.second,
                };
                let max = reserved_width(parser, following, width, number_width, release);
                set(target, parser.number(width, max)?, first)?;
            }
            Field::Fraction => {
                // Older fraction parsers point at the first invalid digit
                // when the full field fits, but at its start for short input.
                let digits = if matches!(release, 8 | 11) && parser.text.len() - first >= width {
                    let mut digits = 0;
                    for _ in 0..width {
                        digits = digits * 10
                            + parser
                                .digit()
                                .ok_or_else(|| ParseError::syntax(parser.position))?;
                    }
                    digits
                } else {
                    parser.number(width, width)? as i32
                };
                let nanos = digits * 10_i32.pow((9 - width) as u32);
                set(&mut fields.nanos, i64::from(nanos), first)?;
            }
            Field::Offset(letter) => {
                let value = offset::parse(
                    parser,
                    letter,
                    width,
                    insensitive,
                    fields.lenient,
                    release,
                    names.offset_prefix,
                )?;
                set(&mut fields.offset, i64::from(value), first)?;
            }
            Field::Zone(letter) => {
                let length = parser.text[first..]
                    .iter()
                    .take_while(|&&unit| {
                        u8::try_from(unit).is_ok_and(|value| {
                            value.is_ascii_alphanumeric() || b"_/:+-~.".contains(&value)
                        })
                    })
                    .count();
                let id = String::from_utf16_lossy(&parser.text[first..first + length]);
                let exact = zone_prefix(&id, insensitive);
                // VV accepts only IDs. For textual zones, prefer the longest
                // name, including ambiguous abbreviations such as CET.
                if letter != b'V'
                    && let Some((used, target, later)) = zone_names::parse(
                        release, names.locale_tag, width < 4, &parser.text[first..], insensitive,
                    )
                    && exact.as_ref().is_none_or(|(_, n)| used >= *n)
                {
                    fields.zone = Some(parse_zone(target, false).ok_or_else(|| ParseError::syntax(first))?);
                    fields.later_offset = later;
                    parser.position += used;
                } else {
                    let (zone, used) = exact.ok_or_else(|| ParseError::syntax(first))?;
                    fields.zone = Some(zone);
                    fields.later_offset = false;
                    parser.position += used;
                }
            }
        }
        Ok(())
    }
}

fn render_year(output: &mut Vec<u16>, year: i64, width: usize) {
    let magnitude = year.unsigned_abs();
    let text = if width == 2 {
        format!("{:02}", magnitude % 100)
    } else if year < 0 {
        format!("-{magnitude:0width$}")
    } else if width >= 4 && magnitude.to_string().len() > width {
        format!("+{year}")
    } else {
        format!("{year:0width$}")
    };
    output.extend(text.encode_utf16());
}
fn read_year(
    parser: &mut Parser<'_>,
    following: &[Part],
    width: usize,
    max_width: usize,
    release: i32,
) -> Result<i64, ParseError> {
    let first = parser.position;
    let negative = width != 2 && parser.take(b'-');
    let positive = !negative && width >= 4 && parser.take(b'+');
    let digits = parser.position;
    let max = if width == 2 {
        2
    } else {
        reserved_width(parser, following, width, width.max(max_width), release)
    };
    let year = year_digits(parser, width, max).ok_or_else(|| ParseError::syntax(first))?;
    let count = parser.position - digits;
    if (negative && year == 0) || (width >= 4 && !negative && positive != (count > width)) {
        return Err(ParseError::syntax(first));
    }
    Ok(if negative { -year } else { year })
}
fn year_digits(parser: &mut Parser<'_>, min: usize, max: usize) -> Option<i64> {
    let start = parser.position;
    let mut value = 0i64;
    for _ in 0..max {
        let Some(digit) = parser.digit() else { break };
        value = value.checked_mul(10)?.checked_add(i64::from(digit))?;
    }
    (parser.position - start >= min).then_some(value)
}

fn set<T: Copy + PartialEq>(
    target: &mut Option<T>,
    value: T,
    index: usize,
) -> Result<(), ParseError> {
    if target.is_some_and(|prior| prior != value) {
        return Err(ParseError::syntax(index));
    }
    *target = Some(value);
    Ok(())
}

fn reserved_width(
    parser: &Parser<'_>,
    following: &[Part],
    min: usize,
    max: usize,
    release: i32,
) -> usize {
    if min == max {
        return max;
    }
    let digits = following
        .iter()
        .map_while(|part| match part {
            Part::Field(
                Field::Year(_)
                | Field::Month(_)
                | Field::Day
                | Field::Hour
                | Field::ClockHourOfDay
                | Field::ClockHourOfHalfDay
                | Field::HourOfHalfDay
                | Field::Minute
                | Field::Second,
                2,
            ) => Some(2),
            Part::Field(Field::Fraction, width) if release >= 11 => Some(*width),
            Part::Quarter(2, _) => Some(2),
            // JDK 8 treated localized fields as independent parsers.
            Part::Week(..) if release == 8 => None,
            Part::Week(_, 2) => Some(2),
            Part::Week(week::Field::Day | week::Field::Month, 1) => Some(1),
            Part::Extra(Directive::Reduced(_, min, max, _)) if min == max => Some(*min),
            Part::Number(_, number) => number.fixed_width(release),
            _ => None,
        })
        .sum::<usize>();
    if digits == 0 {
        return max;
    }
    let available = parser.text[parser.position..]
        .iter()
        .take(max.saturating_add(digits))
        .take_while(|&&unit| (u16::from(b'0')..=u16::from(b'9')).contains(&unit))
        .count();
    available.saturating_sub(digits).clamp(min, max)
}

// A zone may be followed immediately by a literal or the next field.
// Only ASCII zone characters reach this function, so byte and UTF-16
// positions agree. Full parses still check for trailing input.
fn zone_prefix(id: &str, insensitive: bool) -> Option<(Zone, usize)> {
    let matches = |prefix: &str| {
        id.get(..prefix.len()).is_some_and(|s| {
            s == prefix || insensitive && s.eq_ignore_ascii_case(prefix)
        })
    };
    let prefix = ["GMT0", "UTC", "GMT", "UT"]
        .into_iter()
        .find(|s| matches(s))
        .unwrap_or("");
    let rest = &id[prefix.len()..];
    if rest.starts_with(['+', '-']) && prefix != "GMT0" {
        // ZoneId parsers require minutes and accept optional seconds.
        for width in [9, 6] {
            if rest.as_bytes().get(3) == Some(&b':')
                && (width == 6 || rest.as_bytes().get(6) == Some(&b':'))
                && let Some(candidate) = id.get(..prefix.len() + width)
                && let Some(zone) = parse_zone(candidate, insensitive)
            {
                return Some((zone, candidate.len()));
            }
        }
        if prefix.is_empty() {
            return None;
        }
    }
    if !prefix.is_empty() {
        return Some((zone(prefix, false).ok()?, prefix.len()));
    }
    if let Some(zone) = parse_zone(id, insensitive) {
        return Some((zone, id.len()));
    }
    // Bound lookups by the length of registered IDs, even for long input.
    static MAX_ZONE_LEN: OnceLock<usize> = OnceLock::new();
    let max = *MAX_ZONE_LEN.get_or_init(|| {
        TimeZoneDatabase::bundled().available().map(|s| s.as_str().len()).max().unwrap_or(0)
            .max("SystemV/YST9YDT".len())
    });
    (1..=max.min(id.len().saturating_sub(1))).rev().find_map(|n| {
        parse_zone(&id[..n], insensitive).map(|zone| (zone, n))
    })
}

fn parse_zone(id: &str, insensitive: bool) -> Option<Zone> {
    if let Ok(exact) = zone(id, false) {
        return Some(exact);
    }
    if !insensitive {
        return None;
    }
    // System V identifiers are retained by the JDK but are absent from
    // the IANA database used by the case-insensitive lookup below.
    let upper = id.to_ascii_uppercase();
    if let Some(spec) = upper.strip_prefix("SYSTEMV/") {
        return zone(&format!("SystemV/{spec}"), false).ok();
    }
    if let Ok(named) = zone(&upper, false) {
        return Some(named);
    }
    let rules = TimeZone::get(id)
        .ok()
        .or_else(|| TimeZoneDatabase::bundled().get(id).ok())?;
    zone(rules.iana_name()?, false).ok()
}

impl Field {
    fn attributes(self) -> (i32, Option<ChronoField>, i32) {
        match self {
            Self::Era(_) => (DATE | YEAR_ONLY | YEAR_MONTH, Some(ChronoField::Era), YEAR),
            Self::Year(true) => (
                DATE | YEAR_ONLY | YEAR_MONTH,
                Some(ChronoField::YearOfEra),
                YEAR,
            ),
            Self::Year(false) => (DATE | YEAR_ONLY | YEAR_MONTH, Some(ChronoField::Year), YEAR),
            Self::Month(_) => (
                DATE | YEAR_MONTH | MONTH_DAY,
                Some(ChronoField::MonthOfYear),
                MONTH,
            ),
            Self::Day => (DATE | MONTH_DAY, Some(ChronoField::DayOfMonth), DAY),
            Self::Weekday(_) => (DATE, Some(ChronoField::DayOfWeek), WEEKDAY),
            Self::Hour => (TIME, Some(ChronoField::HourOfDay), HOUR),
            Self::ClockHourOfDay => (TIME, Some(ChronoField::ClockHourOfDay), HOUR),
            Self::ClockHourOfHalfDay => (TIME, Some(ChronoField::ClockHourOfAmPm), HOUR),
            Self::HourOfHalfDay => (TIME, Some(ChronoField::HourOfAmPm), HOUR),
            Self::Period => (TIME, Some(ChronoField::HourOfDay), SECOND_OF_DAY),
            Self::AmPm => (TIME, Some(ChronoField::AmPmOfDay), HOUR),
            Self::Minute => (TIME, Some(ChronoField::MinuteOfHour), MINUTE),
            Self::Second => (TIME, Some(ChronoField::SecondOfMinute), SECOND),
            Self::Fraction => (TIME, Some(ChronoField::NanoOfSecond), 0),
            Self::Zone(_) => (ZONE, None, 0),
            Self::Offset(_) => (OFFSET, Some(ChronoField::OffsetSeconds), 0),
        }
    }
}

impl<'a> Names<'a> {
    fn era_style(standalone: bool, width: usize) -> usize {
        let style = match width {
            4 => 0,
            5 => 4,
            _ => 2,
        };
        style + usize::from(standalone)
    }

    // Calendar.ERA uses zero-based indices even for a provider with
    // calendar type "japanese". Only JapaneseChronology shifts those values.
    fn provider_eras(
        &self,
        flags: i32,
        standalone: bool,
        width: usize,
        release: i32,
    ) -> [Option<&'a str>; 6] {
        let style = Self::era_style(standalone, width);
        let mut labels = [None; 6];
        let (offset, first, count) = match text_calendar(flags) {
            0 => {
                for (slot, label) in labels.iter_mut().zip(self.era_names(standalone, width)) {
                    *slot = Some(*label);
                }
                return labels;
            }
            JAPANESE => (0, 1, 5),
            MINGUO => (5, 0, 2),
            THAI => (7, 0, 2),
            HIJRAH => (9, 1, 1),
            _ => return labels,
        };
        if first == 1 {
            labels[0] = Some(self.calendar_eras.provider_zero(offset == 9, style));
        }
        for i in 0..count {
            labels[first + i] = Some(
                self.calendar_eras
                    .date_era((offset + i) * 6 + style, release),
            );
        }
        labels
    }

    fn era_names(&self, standalone: bool, width: usize) -> &'a [&'a str] {
        self.eras[Self::era_style(standalone, width)]
    }

    fn quarters(&self, width: usize) -> &'static [&'static str; 4] {
        let language = self.locale_tag.split(['-', '_']).next().unwrap_or("");
        match (language, width) {
            (_, 5) => &["1", "2", "3", "4"],
            ("ja", 4) => &["第1四半期", "第2四半期", "第3四半期", "第4四半期"],
            ("en", 4) => &["1st quarter", "2nd quarter", "3rd quarter", "4th quarter"],
            ("de", 4) => &["1. Quartal", "2. Quartal", "3. Quartal", "4. Quartal"],
            ("fr", 4) => &["1er trimestre", "2e trimestre", "3e trimestre", "4e trimestre"],
            ("fr", 3) => &["T1", "T2", "T3", "T4"],
            _ => &["Q1", "Q2", "Q3", "Q4"],
        }
    }

    pub fn months(&self, standalone: bool, width: usize) -> &'a [&'a str] {
        match (standalone, width) {
            (_, 5) => self.narrow_months[usize::from(standalone)],
            (true, 3) => self.short_standalone_months,
            (true, _) => self.standalone_months,
            (false, 3) => self.short_months,
            _ => self.months,
        }
    }

    pub fn weekdays(&self, standalone: bool, width: usize) -> &'a [&'a str] {
        if width == 5 {
            return self.narrow_weekdays[usize::from(standalone)];
        }
        if standalone {
            return if width <= 3 {
                self.short_standalone_weekdays
            } else {
                self.standalone_weekdays
            };
        }
        if width <= 3 {
            self.short_weekdays
        } else {
            self.weekdays
        }
    }
}

fn duplicate_labels(options: &[&str]) -> bool {
    options
        .iter()
        .enumerate()
        .any(|(i, name)| !name.is_empty() && options[..i].contains(name))
}

const TEXT_STYLES: [(bool, usize); 6] = [
    (false, 4), (true, 4), (false, 3), (true, 3), (false, 5), (true, 5),
];

// parseLenient accepts every text style, longest match first. Only fall
// back to a number if no label matched (including narrow numeric labels).
fn lenient_text<'a>(
    parser: &mut Parser<'_>,
    insensitive: bool,
    styles: impl IntoIterator<Item = &'a [&'a str]>,
    value: impl Fn(usize) -> i64,
) -> Result<i64, ParseError> {
    let input = &parser.text[parser.position..];
    if let Some((index, len)) = styles.into_iter()
        .flat_map(|labels| labels.iter().enumerate())
        .filter_map(|(index, label)| Some((index, match_label(input, label, insensitive)?)))
        .max_by_key(|&(_, len)| len)
    {
        parser.position += len;
        return Ok(value(index));
    }
    builder::text_number(parser)
}

fn parse_name(
    parser: &mut Parser<'_>,
    options: &[&str],
    insensitive: bool,
) -> Result<usize, ParseError> {
    let input = &parser.text[parser.position..];
    let (index, len) = options
        .iter()
        .enumerate()
        .filter_map(|(index, text)| Some((index, match_label(input, text, insensitive)?)))
        .max_by_key(|&(_, len)| len)
        .ok_or_else(|| ParseError::syntax(parser.position))?;
    parser.position += len;
    Ok(index)
}

fn match_label(input: &[u16], text: &str, insensitive: bool) -> Option<usize> {
    if text.is_empty() {
        return None;
    }
    let len = text.encode_utf16().count();
    let value = input.get(..len)?;
    if value.iter().copied().eq(text.encode_utf16()) {
        return Some(len);
    }
    (insensitive && insensitive_eq(value, &text.encode_utf16().collect::<Vec<_>>())).then_some(len)
}

fn insensitive_eq(left: &[u16], right: &[u16]) -> bool {
    left.iter().zip(right).all(|(&left, &right)| {
        left == right
            || char::from_u32(left.into())
                .zip(char::from_u32(right.into()))
                .is_some_and(|(left, right)| {
                    left.to_uppercase().eq(right.to_uppercase())
                        || left.to_lowercase().eq(right.to_lowercase())
                })
    })
}

#[derive(Clone, Default)]
struct Parsed {
    strict_rfc: bool,
    lenient: bool,
    leap_second: bool,
    reduced: [bool; 2],
    reduced_years: [Option<(i64, i64, i64)>; 2],
    calendar: i32,
    parsed_chronology: Option<i32>,
    week: Option<localized_week::Input>,
    year: Option<i64>,
    era: Option<i64>,
    year_of_era: Option<i64>,
    month: Option<i64>,
    quarter: Option<i64>,
    day: Option<i64>,
    ordinal: Option<i64>,
    weekday: Option<i64>,
    hour: Option<i64>,
    clock_hour_day: Option<i64>,
    clock_hour_half: Option<i64>,
    hour_half: Option<i64>,
    am_pm: Option<i64>,
    period: Option<day_period::Interval>,
    minute: Option<i64>,
    second: Option<i64>,
    nanos: Option<i64>,
    zone: Option<Zone>,
    later_offset: bool,
    offset: Option<i64>,
    remaining: Vec<(super::super::chrono::Field, i64)>,
    custom: Vec<(usize, i64, usize)>,
}

impl Parsed {
    fn zoned(
        self,
        override_zone: Option<&str>,
        release: i32,
        resolver: Resolver,
    ) -> Result<(DateTime, Option<String>), ParseError> {
        let resolved = self.resolve(override_zone, release, resolver)?;
        let local = resolved.local_seconds().ok_or_else(|| {
            ParseError::invalid("Unable to obtain ZonedDateTime from parsed fields")
        })?;
        let nanos = resolved
            .time
            .map_or(0, |time| (time % 1_000_000_000) as i32);
        let zone = resolved.zone.or_else(|| resolved.offset.map(Zone::fixed)).ok_or_else(|| {
            let time = DateTime { seconds: local, nanos, offset: 0 };
            let text = time.format(LOCAL_DATE_TIME_TEXT, None).unwrap();
            ParseError::invalid(format!("Unable to obtain ZonedDateTime from TemporalAccessor: {{}},ISO resolved to {text} of type java.time.format.Parsed"))
        })?;
        let instant = resolved.instant.expect("date, time, and zone");
        let value = DateTime {
            seconds: instant,
            nanos,
            offset: zone.offset(instant),
        };
        let region = (!zone.id.starts_with(['+', '-']) && zone.id != "Z").then_some(zone.id);
        Ok((value, region))
    }
}
