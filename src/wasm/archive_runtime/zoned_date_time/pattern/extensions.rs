//! Builder operations with no direct pattern-letter equivalent.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum ReducedBase {
    Value(i64),
    EpochDay(i64),
    Guest(usize),
}

impl ReducedBase {
    fn value(self, field: ChronoField, calendar: i32, release: i32) -> Result<Option<i64>, String> {
        use crate::wasm::archive_runtime::local_date::{MAX_DAY, MIN_DAY};
        let day = match self {
            Self::Value(n) => return Ok(Some(n)),
            Self::EpochDay(day) => day,
            Self::Guest(_) => return Ok(None),
        };
        // A guest ChronoLocalDate may return any long from toEpochDay().
        // Check it when the reduced field is used, before converting to seconds.
        if !(MIN_DAY..=MAX_DAY).contains(&day) {
            return Err(format!(
                "Invalid value for EpochDay (valid values {MIN_DAY} - {MAX_DAY}): {day}"
            ));
        }
        Ok(builder::chrono_value(
            DateTime {
                seconds: day * DAY_SECONDS,
                nanos: 0,
                offset: 0,
            },
            DATE | (calendar & CALENDAR),
            field,
            release,
        ))
    }
}

#[derive(Clone)]
pub(super) enum Directive {
    Strict(bool),
    Pad(usize, u16),
    Default(ChronoField, i64),
    Reduced(ChronoField, usize, usize, ReducedBase),
    Chronology(i32),
    Offset(String, String, bool),
    Localized(Option<usize>, String, Box<Pattern>),
    Region,
    ZoneOrOffset,
    Preferred(u8, usize, Vec<String>),
}

pub enum DirectiveStatus {
    Appended,
    ReducedRangeOverflow,
}

impl Pattern {
    pub fn directive(
        &mut self,
        operation: i32,
        field: i32,
        a: i32,
        b: i32,
        value: i64,
        first: String,
        second: String,
    ) -> Result<DirectiveStatus, String> {
        use Directive::*;
        let chrono =
            || ChronoField::at(field).ok_or_else(|| "Unsupported temporal field".to_string());
        let directive = match operation {
            0 => Strict(a != 0),
            1 => {
                if a < 1 {
                    return Err(format!("The pad width must be at least one but was {a}"));
                }
                Pad(a as usize, b as u16)
            }
            2 => Default(chrono()?, value),
            3 | 15 | 16 => {
                if !(1..=10).contains(&a) {
                    return Err(format!(
                        "The minWidth must be from 1 to 10 inclusive but was {a}"
                    ));
                }
                if !(1..=10).contains(&b) {
                    return Err(format!(
                        "The maxWidth must be from 1 to 10 inclusive but was {a}"
                    ));
                }
                if b < a {
                    return Err(format!(
                        "Maximum width must exceed or equal the minimum width but {b} < {a}"
                    ));
                }
                let field = chrono()?;
                let [min, _, _, max] = field.range(25).0;
                if operation == 3 && !(min..=max).contains(&value) {
                    return Err("The base value must be within the range of the field".into());
                }
                // A numeric base has to fit the complete window into a Java int.
                // A ChronoLocalDate base has no such builder-time restriction.
                if operation == 3 && value + 10_i64.pow(b as u32) > i64::from(i32::MAX) {
                    return Ok(DirectiveStatus::ReducedRangeOverflow);
                }
                let base = if operation == 16 {
                    self.guest_dates = true;
                    let slot = self.custom_count;
                    self.custom_count += 1;
                    ReducedBase::Guest(slot)
                } else if operation == 15 {
                    ReducedBase::EpochDay(value)
                } else {
                    ReducedBase::Value(value)
                };
                Reduced(field, a as usize, b as usize, base)
            }
            4 => Chronology(a),
            5 => {
                let lengths = [
                    "+HH",
                    "+HHmm",
                    "+HH:mm",
                    "+HHMM",
                    "+HH:MM",
                    "+HHMMss",
                    "+HH:MM:ss",
                    "+HHMMSS",
                    "+HH:MM:SS",
                    "+HHmmss",
                    "+HH:mm:ss",
                ];
                if !lengths.contains(&first.as_str())
                    && !lengths.contains(&first.replacen("+H", "+HH", 1).as_str())
                {
                    return Err(format!("Invalid zone offset pattern: {first}"));
                }
                Offset(first, second, false)
            }
            6 => {
                if !matches!(a, 0 | 2) {
                    return Err("Style must be either full or short".into());
                }
                Offset(
                    if a == 0 { "+HH:MM:ss" } else { "+H:mm:ss" }.into(),
                    String::new(),
                    true,
                )
            }
            7 => Region,
            14 => ZoneOrOffset,
            8 => {
                self.parts.push(Part::Field(Field::Zone(b'V'), 2));
                return Ok(DirectiveStatus::Appended);
            }
            9 | 10 | 11 => {
                let width = match a {
                    0 | 1 => 4,
                    4 | 5 if operation == 11 => 5,
                    _ => 1,
                };
                let kind = match operation {
                    9 => Field::Zone(b'z'),
                    10 => Field::Zone(b'v'),
                    _ => Field::Period,
                };
                if let Field::Zone(letter) = kind
                    && !first.is_empty()
                {
                    self.parts.push(Part::Extra(Preferred(
                        letter,
                        width,
                        first.lines().map(str::to_owned).collect(),
                    )));
                } else {
                    self.parts.push(Part::Field(kind, width));
                }
                return Ok(DirectiveStatus::Appended);
            }
            12 => {
                let index = match (a, b) {
                    (-1, -1) => return Err("Either dateStyle or timeStyle must be non-null".into()),
                    (-1, t) => 4 + t,
                    (d, -1) => d,
                    (d, t) => 8 + d * 4 + t,
                };
                Localized(Some(index as usize), String::new(), Box::default())
            }
            13 => {
                validate_skeleton(&first)?;
                Localized(None, first, Box::default())
            }
            _ => return Err("Unknown date-time builder operation".into()),
        };
        self.parts.push(Part::Extra(directive));
        Ok(DirectiveStatus::Appended)
    }

    pub fn bind_styles(&mut self, styles: &[&str], locale: &str) {
        for part in &mut self.parts {
            if let Part::Extra(Directive::Localized(index, template, layout)) = part {
                **layout = if let Some(i) = index {
                    Self::localized(styles.get(*i).copied().unwrap_or_default())
                } else {
                    // A valid template can be unavailable in this locale.
                    // Defer the error until use so withLocale can still rebind it.
                    match localized_skeleton(template, locale) {
                        Ok(text) => Self::localized(&text),
                        Err(error) => Self {
                            parts: vec![Part::Invalid(error)],
                            ..Self::default()
                        },
                    }
                };
            }
        }
    }
    pub fn has_styles(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p, Part::Extra(Directive::Localized(..))))
    }
}

fn chronology<'a>(mask: i32, style: i32, names: &Names<'a>) -> &'a str {
    let (id, index) = match mask {
        JAPANESE => ("Japanese", 0),
        MINGUO => ("Minguo", 1),
        THAI => ("ThaiBuddhist", 2),
        HIJRAH => ("Hijrah-umalqura", 3),
        _ => {
            return names
                .iso_chronology
                .get(style as usize)
                .copied()
                .unwrap_or("ISO");
        }
    };
    if style >= 0 {
        names.calendar_eras.chronology(index)
    } else {
        id
    }
}

pub(super) fn reduced_digits(
    parser: &mut Parser<'_>,
    lenient: bool,
    width: usize,
    max: usize,
) -> Result<(bool, usize, i64), ParseError> {
    let signed = lenient && width != max;
    let negative = signed && !parser.take(b'+') && parser.take(b'-');
    let digits = parser.position;
    let n = parser.number(
        if lenient { 1 } else { width },
        if lenient { 9 } else { max },
    )?;
    Ok((negative, digits, n))
}

impl Directive {
    pub(super) fn render(
        &self,
        out: &mut Vec<u16>,
        dt: DateTime,
        available: i32,
        remaining: &Remaining,
        zone: Option<&str>,
        names: &Names<'_>,
        release: i32,
        custom: Option<i64>,
    ) -> Result<(), (String, bool)> {
        use Directive::*;
        match self {
            Strict(_) | Pad(..) | Default(..) => {}
            ZoneOrOffset if available & ZONE == 0 && available & OFFSET != 0 => {
                if !(-MAX_OFFSET..=MAX_OFFSET).contains(&dt.offset) {
                    return Err(("Zone offset not in valid range: -18:00 to +18:00".into(), false));
                }
                out.extend(offset_id(dt.offset).encode_utf16())
            }
            ZoneOrOffset => {
                return Part::Field(Field::Zone(b'V'), 2).render(
                    out, dt, available, remaining, zone, names, release, false, None,
                );
            }
            Preferred(letter, width, _) => {
                return Part::Field(Field::Zone(*letter), *width).render(
                    out, dt, available, remaining, zone, names, release, false, None,
                );
            }
            Region => {
                let id = zone
                    .filter(|s| !s.starts_with(['+', '-']) && *s != "Z")
                    .ok_or_else(|| (ZONE_QUERY_ERROR.into(), true))?;
                out.extend(id.encode_utf16());
            }
            Chronology(text) => {
                if available & NO_CHRONOLOGY != 0 {
                    return Err((CHRONO_QUERY_ERROR.into(), true));
                }
                let name = chronology(available & CALENDAR, *text, names);
                out.extend(name.encode_utf16());
            }
            Reduced(f, width, max, base) => {
                let n = Selector::Standard(*f).value(
                    dt,
                    available,
                    release,
                    custom,
                    &remaining.chrono,
                )?;
                let power = 10_i64.pow(*width as u32);
                let base = base
                    .value(*f, available, release)
                    .map_err(|message| (message, false))?
                    .ok_or_else(|| (format!("Unsupported field: {}", f.label()), true))?;
                let modulus = if n >= base && n < base.saturating_add(power) {
                    power
                } else {
                    10_i64.pow(*max as u32)
                };
                // Math.abs(Long.MIN_VALUE) stays negative. Apply the sign
                // check to the remainder, just like NumberPrinterParser.
                let digits = n.wrapping_abs() % modulus;
                if digits < 0 {
                    return Err(builder::negative_value(f.label(), digits));
                }
                out.extend(format!("{digits:0width$}").encode_utf16());
            }
            Localized(_, _, pat) => {
                out.extend(pat.format_fields(dt, available, remaining, zone, names, release)?)
            }
            Offset(layout, zero, localized) => {
                if available & OFFSET == 0 {
                    return Err(("Unsupported field: OffsetSeconds".into(), true));
                }
                let magnitude = offset_magnitude(dt.offset);
                let mut s = String::new();
                if *localized {
                    s.push_str(names.offset_prefix)
                }
                // Zero is determined after dropping components omitted by the layout.
                let precision = if layout.contains(['S', 's']) {
                    1
                } else if layout.contains(['M', 'm']) {
                    60
                } else {
                    3600
                };
                // Localized offsets retain the sign of a nonzero input even
                // when the two printed hour digits and minutes are all zero.
                if dt.offset == 0 || (!*localized && magnitude < precision) {
                    s.push_str(zero)
                } else {
                    s.push(if dt.offset < 0 { '-' } else { '+' });
                    let h = magnitude / 3600;
                    let m = magnitude / 60 % 60;
                    let sec = magnitude % 60;
                    s.push_str(&if layout.starts_with("+HH") {
                        format!("{h:02}")
                    } else {
                        h.to_string()
                    });
                    let sep = if layout.contains(':') { ":" } else { "" };
                    let seconds = layout.contains('S') || layout.contains('s') && sec != 0;
                    if layout.contains('M') || layout.contains('m') && (m != 0 || seconds) {
                        s.push_str(&format!("{sep}{m:02}"))
                    }
                    if seconds {
                        s.push_str(&format!("{sep}{sec:02}"))
                    }
                }
                out.extend(s.encode_utf16());
            }
        }
        Ok(())
    }

    pub(super) fn read(
        &self,
        parser: &mut Parser<'_>,
        fields: &mut Parsed,
        names: &Names<'_>,
        insensitive: &mut bool,
        release: i32,
    ) -> Result<(), ParseError> {
        use Directive::*;
        let start = parser.position;
        match self {
            Strict(strict) => fields.lenient = !*strict,
            Pad(width, pad) => {
                if !fields.lenient && parser.text.len() - start < *width {
                    return Err(ParseError::syntax(start));
                }
                while parser.position - start < *width
                    && parser.text.get(parser.position) == Some(pad)
                {
                    parser.position += 1;
                }
            }
            Default(f, v) => {
                let _ = fields.capture(*f, *v, start);
            }
            Reduced(f, width, max, base) => {
                let (negative, digits, n) = reduced_digits(parser, fields.lenient, *width, *max)?;
                let pivot = base
                    .value(*f, fields.calendar, release)
                    .map_err(ParseError::invalid)?;
                let unit = 10_i64.pow(*width as u32);
                let value = if negative && n != 0 {
                    -n
                } else if parser.position - digits == *width {
                    // Reduced years carry the magnitude of the trailing digits.
                    if let ReducedBase::EpochDay(day) = base
                        && matches!(f, ChronoField::Year | ChronoField::YearOfEra)
                    {
                        let index = usize::from(*f == ChronoField::YearOfEra);
                        fields.reduced_years[index] = Some((*day, unit, n));
                    }
                    let base = pivot.ok_or_else(|| ParseError::syntax(start))?;
                    let suffix = if base > 0 { n } else { -n };
                    base.saturating_add((suffix - base).rem_euclid(unit))
                } else {
                    n
                };
                fields.capture(*f, value, start)?;
            }
            Preferred(letter, width, ids) => {
                Part::Field(Field::Zone(*letter), *width).read(
                    parser,
                    fields,
                    false,
                    &[],
                    names,
                    insensitive,
                    release,
                )?;
                let parsed = &parser.text[start..parser.position];
                for id in zone_names::preferred(release, names.locale_tag, ids) {
                    for style in [0, 2, 4] {
                        if let Some(name) = zone_names::display(
                            release,
                            'F',
                            names.locale_tag,
                            id,
                            style + usize::from(*width < 4),
                        ) {
                            let name: Vec<_> = name.encode_utf16().collect();
                            if parsed == name.as_slice()
                                || *insensitive && insensitive_eq(parsed, &name)
                            {
                                fields.zone = Some(
                                    parse_zone(id, false)
                                        .ok_or_else(|| ParseError::syntax(start))?,
                                );
                                fields.later_offset = style == 0;
                                return Ok(());
                            }
                        }
                    }
                }
            }
            Region | ZoneOrOffset => Part::Field(Field::Zone(b'V'), 2).read(
                parser,
                fields,
                false,
                &[],
                names,
                insensitive,
                release,
            )?,
            Chronology(localized) => {
                let mut best = None;
                for mask in [0, JAPANESE, MINGUO, THAI, HIJRAH] {
                    let name = chronology(mask, *localized, names)
                        .encode_utf16()
                        .collect::<Vec<_>>();
                    if let Some(prefix) = parser.text[start..].get(..name.len())
                        && (prefix == name.as_slice()
                            || *insensitive && insensitive_eq(prefix, &name))
                        && best.is_none_or(|(length, _)| name.len() > length)
                    {
                        best = Some((name.len(), mask));
                    }
                }
                let (used, mask) = best.ok_or_else(|| ParseError::syntax(start))?;
                fields.calendar = mask;
                fields.parsed_chronology = Some(mask);
                // A chronology can be parsed after a reduced year. Recompute
                // the pivot from the original date for each chronology change.
                for (index, field) in [ChronoField::Year, ChronoField::YearOfEra]
                    .into_iter()
                    .enumerate()
                {
                    if let Some((day, unit, n)) = fields.reduced_years[index] {
                        let base = ReducedBase::EpochDay(day)
                            .value(field, mask, release)
                            .map_err(ParseError::invalid)?
                            .ok_or_else(|| ParseError::syntax(start))?;
                        let suffix = if base > 0 { n } else { -n };
                        let value = base + (suffix - base).rem_euclid(unit);
                        if index == 0 {
                            fields.year = Some(value);
                        } else {
                            fields.year_of_era = Some(value);
                        }
                    }
                }
                parser.position += used;
            }
            Localized(_, _, pat) => {
                for (i, part) in pat.parts.iter().enumerate() {
                    part.read(
                        parser,
                        fields,
                        i > 0 && matches!(pat.parts[i - 1], Part::Number(..)),
                        &pat.parts[i + 1..],
                        names,
                        insensitive,
                        release,
                    )?;
                }
            }
            Offset(layout, zero, localized) => {
                let localized = *localized;
                let prefix = if localized {
                    names.offset_prefix
                } else {
                    zero.as_str()
                };
                let units = prefix.encode_utf16().collect::<Vec<_>>();
                if !units.is_empty() && parser.text[start..].get(..units.len()).is_some_and(|head|
                    head == units || *insensitive && insensitive_eq(head, &units)
                ) {
                    parser.position += units.len();
                    if !localized || !matches!(parser.text.get(parser.position), Some(43 | 45)) {
                        return fields.capture(ChronoField::OffsetSeconds, 0, start);
                    }
                } else if localized {
                    return Err(ParseError::syntax(start));
                }
                let sign = if parser.take(b'+') {
                    1
                } else if parser.take(b'-') {
                    -1
                } else if zero.is_empty() {
                    return fields.capture(ChronoField::OffsetSeconds, 0, start);
                } else {
                    return Err(ParseError::syntax(start));
                };
                let padded = layout.starts_with("+HH");
                // Lenient offsets permit optional minutes and seconds. An
                // hour-only pattern accepts either compact or separated input.
                let layout = if fields.lenient && !localized {
                    let tail = &parser.text[parser.position..];
                    let colon = layout.contains(':') || (!layout.contains(['m', 'M'])
                        && (tail.get(2) == Some(&58) || !padded && tail.get(1) == Some(&58)));
                    match (padded, colon) {
                        (true, true) => "+HH:mm:ss",
                        (true, false) => "+HHmmss",
                        (false, true) => "+H:mm:ss",
                        (false, false) => "+Hmmss",
                    }
                } else {
                    layout.as_str()
                };
                // For compact +HMM[ss] forms, leave pairs of digits for the
                // minutes and seconds. The '+' accounts for the second hour digit.
                let max_hour = if !padded && !layout.contains(':') {
                    let digits = parser.text[parser.position..]
                        .iter()
                        .take(layout.len())
                        .take_while(|&&unit| (48..=57).contains(&unit))
                        .count();
                    2 - digits % 2
                } else {
                    2
                };
                let hour = parser.number(if padded { 2 } else { 1 }, max_hour)
                    .map_err(|_| ParseError::syntax(start))?;
                if !localized && padded && hour > 59 {
                    return Err(ParseError::syntax(start));
                }
                let mut n = hour * 3600;
                for (letter, scale) in [('M', 60), ('S', 1)] {
                    let required = layout.contains(letter);
                    if !required && !layout.contains(letter.to_ascii_lowercase()) {
                        break;
                    }
                    let saved = parser.position;
                    if layout.contains(':') && !parser.take(b':') {
                        if required {
                            return Err(ParseError::syntax(start));
                        }
                        break;
                    }
                    match parser.number(2, 2) {
                        Ok(v) if v < 60 => n += v * scale,
                        _ if required => return Err(ParseError::syntax(start)),
                        _ => {
                            parser.position = saved;
                            break;
                        }
                    }
                }
                if !localized {
                    offset::check_hour(hour, release)?;
                }
                fields.capture(ChronoField::OffsetSeconds, sign * n, start)?;
            }
        }
        Ok(())
    }
}

impl Pattern {
    pub(super) fn filter_fields(&self, fields: Parsed) -> Result<Parsed, ParseError> {
        let Some(mask) = self.resolver_mask else {
            return Ok(fields);
        };
        let mut kept = Parsed {
            calendar: fields.calendar,
            parsed_chronology: fields.parsed_chronology,
            zone: fields.zone.clone(),
            leap_second: fields.leap_second,
            ..Parsed::default()
        };
        for &(f, v) in fields.application_fields(None).remaining_fields() {
            if mask & (1i64 << (f as i32)) != 0 {
                kept.capture(f, v, 0)?;
            }
        }
        Ok(kept)
    }

    pub fn positional(
        &self,
        text: &[u16],
        names: &Names<'_>,
        release: i32,
        calendar: i32,
        resolver: Resolver,
        zone: Option<&str>,
        raw: bool,
    ) -> Result<(Resolved, usize), ParseError> {
        let (parsed, end) = self.read_prefix(text, names, false, release, calendar, resolver)?;
        let resolved = self.position_result(parsed, release, resolver, zone, raw)?;
        Ok((resolved, end))
    }

    pub(super) fn position_result(
        &self,
        parsed: Parsed,
        release: i32,
        resolver: Resolver,
        zone: Option<&str>,
        raw: bool,
    ) -> Result<Resolved, ParseError> {
        let resolved = if raw {
            let offset = parsed.offset;
            let mut result = parsed.application_fields(None);
            result.offset = offset.map(|n| n as i32);
            if self.iso_week {
                result.retain_iso_week();
            }
            result
        } else {
            self.filter_fields(parsed)?
                .resolve(zone, release, resolver)?
        };
        Ok(resolved)
    }
    pub fn description(&self) -> String {
        self.describe(&mut Vec::new())
    }

    // Positions are UTF-8 byte boundaries in the returned host string.
    pub fn describe(&self, inserts: &mut Vec<(usize, usize)>) -> String {
        use std::fmt::Write;
        let mut text = String::new();
        let mut padding = None;
        for part in &self.parts {
            if let Part::Extra(Directive::Pad(width, pad)) = part {
                padding = Some((*width, *pad));
                text.push_str("Pad(");
                continue;
            }
            match part {
                Part::Quarter(1, _) => text.push_str("Value(QuarterOfYear)"),
                Part::Quarter(2, _) => text.push_str("Value(QuarterOfYear,2)"),
                Part::Quarter(4, false) => text.push_str("Text(QuarterOfYear)"),
                Part::Quarter(width, standalone) => {
                    let style = match width { 3 => "SHORT", 4 => "FULL", _ => "NARROW" };
                    let suffix = if *standalone { "_STANDALONE" } else { "" };
                    let _ = write!(text, "Text(QuarterOfYear,{style}{suffix})");
                }
                Part::Literal(v) if v == &[39] => text.push_str("''"),
                Part::Literal(v) => {
                    let _ = write!(
                        text,
                        "'{}'",
                        String::from_utf16_lossy(v).replace('\'', "''")
                    );
                }
                Part::Start(_) => text.push('['),
                Part::End => text.push(']'),
                Part::Field(f, w) => {
                    let field = f.attributes().1.map(|f| f.label()).unwrap_or("ZoneId");
                    let style = match w {
                        4 => "FULL",
                        5 => "NARROW",
                        _ => "SHORT",
                    };
                    let item = match f {
                        Field::Year(_) if *w == 1 => format!("Value({field})"),
                        Field::Year(_) if *w == 2 => {
                            format!("ReducedValue({field},2,2,2000-01-01)")
                        }
                        Field::Year(_) => format!(
                            "Value({field},{w},19,{})",
                            if *w >= 4 { "EXCEEDS_PAD" } else { "NORMAL" }
                        ),
                        Field::Period => format!("DayPeriod({style})"),
                        Field::Month(true) | Field::Weekday(true) if *w >= 3 =>
                            format!("Text({field},{style}_STANDALONE)"),
                        Field::Month(_) | Field::Era(_) | Field::Weekday(_) if *w == 4 =>
                            format!("Text({field})"),
                        Field::Month(_) if *w >= 3 => format!("Text({field},{style})"),
                        Field::Era(_) | Field::Weekday(_) | Field::AmPm => {
                            format!("Text({field},{style})")
                        }
                        Field::Zone(b'V') => "ZoneId()".into(),
                        Field::Zone(_) => format!("ZoneText({style})"),
                        Field::Offset(letter) => offset::description(*letter, *w),
                        Field::Fraction => format!("Fraction(NanoOfSecond,{w},{w})"),
                        _ if *w == 1 => format!("Value({field})"),
                        _ => format!("Value({field},{w})"),
                    };
                    text.push_str(&item);
                }
                Part::Insensitive(value) => {
                    let _ = write!(text, "ParseCaseSensitive({})", !value);
                }
                Part::Extra(Directive::Strict(v)) => {
                    let _ = write!(text, "ParseStrict({v})");
                }
                Part::Extra(Directive::Reduced(f, min, max, base)) => {
                    let _ = write!(text, "ReducedValue({},{min},{max},", f.label());
                    match base {
                        ReducedBase::Guest(slot) => inserts.push((text.len(), *slot)),
                        ReducedBase::Value(n) => text.push_str(&n.to_string()),
                        ReducedBase::EpochDay(day) => {
                            let (year, month, date) = civil_date(*day);
                            text.push_str(&date_text(year, month, date));
                        }
                    }
                    text.push(')');
                }
                Part::Extra(Directive::Offset(layout, zero, _)) => {
                    let _ = write!(text, "Offset({layout},'{zero}')");
                }
                Part::Extra(Directive::ZoneOrOffset) => text.push_str("ZoneOrOffsetId()"),
                Part::Extra(Directive::Preferred(_, w, _)) => text.push_str(if *w == 4 {
                    "ZoneText(FULL)"
                } else {
                    "ZoneText(SHORT)"
                }),
                Part::Extra(Directive::Region) => text.push_str("ZoneRegionId()"),
                Part::Extra(Directive::Chronology(_)) => text.push_str("ChronologyId()"),
                Part::Extra(Directive::Localized(_, _, p)) => text.push_str(&p.description()),
                Part::Extra(Directive::Default(..) | Directive::Pad(..)) | Part::Boundary(None) => {}
                Part::Boundary(Some(delimiter)) => text.push(*delimiter),
                Part::Number(field, n) => {
                    let key = match field {
                        Selector::Standard(f) => f.label(),
                        _ => "TemporalField",
                    };
                    match n {
                        builder::Number::Fraction { min, max, point, .. } => {
                            let suffix = if *point { ",DecimalPoint" } else { "" };
                            let _ = write!(text, "Fraction({key},{min},{max}{suffix})");
                        }
                        builder::Number::DayOfYear => text.push_str("Value(DayOfYear,2,3,NOT_NEGATIVE)"),
                        builder::Number::Value { min, max, sign } => {
                            use builder::Sign;
                            let label = match sign {
                                Sign::Normal => "NORMAL",
                                Sign::Always => "ALWAYS",
                                Sign::Never => "NEVER",
                                Sign::NotNegative => "NOT_NEGATIVE",
                                Sign::ExceedsPad => "EXCEEDS_PAD",
                            };
                            if *min == 1 && *max == 19 && *sign == Sign::Normal {
                                let _ = write!(text, "Value({key})");
                            } else if min == max && *sign == Sign::NotNegative {
                                let _ = write!(text, "Value({key},{min})");
                            } else {
                                let _ = write!(text, "Value({key},{min},{max},{label})");
                            }
                        }
                    }
                }
                Part::Instant(_) => text.push_str("Instant()"),
                Part::IsoTime => text.push_str(concat!(
                    "Value(HourOfDay,2)':'Value(MinuteOfHour,2)",
                    "[':'Value(SecondOfMinute,2)[Fraction(NanoOfSecond,0,9,DecimalPoint)]]",
                )),
                Part::IsoOffset { .. } => text.push_str("Offset(+HH:MM:ss,'Z')"),
                Part::IsoRegion => text.push_str("['['ZoneRegionId()']']"),
                Part::Invalid(e) => text.push_str(e),
                Part::Rfc1123 => text.push_str("RFC_1123_DATE_TIME"),
                Part::Lookup(Selector::Standard(field), _) => {
                    let _ = write!(text, "Text({})", field.label());
                }
                Part::Lookup(..) => text.push_str("Text(TemporalField)"),
                Part::Week(week::Field::WeekBasedYear, width) => match width {
                    1 => text.push_str("Localized(WeekBasedYear)"),
                    2 => text.push_str("Localized(ReducedValue(WeekBasedYear,2,2,2000-01-01))"),
                    _ => {
                        let sign = if *width < 4 { "NORMAL" } else { "EXCEEDS_PAD" };
                        let _ = write!(text, "Localized(WeekBasedYear,{width},19,{sign})");
                    }
                },
                Part::Week(field, width) => {
                    let _ = write!(text, "Localized({},{width})", field.name());
                }
            }
            if let Some((width, pad)) = padding.take() {
                let _ = write!(text, ",{width}");
                if pad != 32 {
                    let _ = write!(text, ",'{}'", String::from_utf16_lossy(&[pad]));
                }
                text.push(')');
            }
        }
        text
    }
}
