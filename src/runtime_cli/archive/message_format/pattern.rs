//! Compiled Java MessageFormat patterns, with offsets measured in UTF-16 units.

use super::super::{Runtime, date_format::MessageDate};
use super::list::{Kind, List};
use super::number::{self, Decimal, Style};
use std::sync::Arc;

pub(super) struct Context<'a> {
    pub runtime: &'a Runtime,
    pub release: i32,
    pub location: Option<&'a [String; 4]>,
}
use crate::runtime_cli::archive::big_integer::digit;
use unjw::wasm::archive_runtime::message_format as abi;

const QUOTE: u16 = b'\'' as u16;
const OPEN: u16 = b'{' as u16;
const CLOSE: u16 = b'}' as u16;
const COMMA: u16 = b',' as u16;

#[derive(Debug)]
pub(super) struct Error {
    pub message: Vec<u16>,
    pub status: i32,
}

impl Error {
    pub const BAD_CHOICE_NUMBER: i32 = -1;

    pub fn invalid(text: impl AsRef<str>) -> Self {
        Self {
            message: text.as_ref().encode_utf16().collect(),
            status: 0,
        }
    }
}

pub(super) struct Program {
    pub parts: Vec<Part>,
    pub argument_count: usize,
    pub occurrences: usize,
    pub element_limit: usize,
    quote_braces: bool,
}

pub(super) enum Part {
    Literal(Vec<u16>),
    Argument { index: usize, format: Format },
}

pub(super) enum Format {
    Plain,
    Number(Style),
    Choice(Choice),
    Date(Box<MessageDate>),
    List(Arc<List>),
    Temporal(Arc<super::temporal::Temporal>),
}

impl Format {
    pub fn tag(&self) -> i32 {
        match self {
            Self::Plain => abi::PLAIN,
            Self::Number(_) => abi::NUMBER,
            Self::Choice(_) => abi::CHOICE,
            Self::Date(_) => abi::DATE,
            Self::Temporal(_) => abi::TEMPORAL,
            Self::List(_) => abi::LIST,
        }
    }

    pub(super) fn write_pattern(&self, result: &mut Vec<u16>) {
        match self {
            Self::Plain | Self::Temporal(_) => {}
            Self::List(list) => result.extend(
                match list.kind {
                    Kind::Standard => ",list",
                    Kind::Or => ",list,or",
                    Kind::Unit => ",list,unit",
                }
                .encode_utf16(),
            ),
            Self::Date(date) => result.extend_from_slice(&date.pattern),
            Self::Number(style) => {
                result.extend(",number".encode_utf16());
                if let Some(style) = style.keyword() {
                    result.push(COMMA);
                    result.extend(style.encode_utf16());
                }
            }
            Self::Choice(choice) => {
                result.extend(",choice,".encode_utf16());
                result.extend_from_slice(&choice.pattern);
            }
        }
    }
}

impl Program {
    // A format returned by getFormats() is independent of subsequent applyPattern calls.
    pub(super) fn adapter(format: &Format) -> Self {
        let format = match format {
            Format::List(list) => Format::List(list.clone()),
            Format::Temporal(temporal) => Format::Temporal(temporal.clone()),
            _ => unreachable!(),
        };
        Self {
            parts: vec![Part::Argument { index: 0, format }],
            argument_count: 1,
            occurrences: 1,
            element_limit: 1,
            quote_braces: true,
        }
    }

    pub fn compile(pattern: &[u16], ctx: &Context) -> Result<Self, Error> {
        let mut parts = Vec::new();
        let mut literal = Vec::new();
        let mut argument_count = 0;
        let mut occurrences = 0;
        let mut cursor = 0;
        let mut quoted = false;
        while let Some(&unit) = pattern.get(cursor) {
            cursor += 1;
            if unit == QUOTE {
                if pattern.get(cursor) == Some(&QUOTE) {
                    literal.push(QUOTE);
                    cursor += 1;
                } else {
                    quoted = !quoted;
                }
            } else if unit == OPEN && !quoted {
                if !literal.is_empty() {
                    parts.push(Part::Literal(std::mem::take(&mut literal)));
                }
                let (element, consumed) = element(&pattern[cursor..], ctx)?;
                cursor += consumed;
                if let Some((index, format)) = element {
                    argument_count = argument_count.max(index + 1);
                    occurrences += 1;
                    parts.push(Part::Argument { index, format });
                }
            } else {
                literal.push(unit);
            }
        }
        if !literal.is_empty() {
            parts.push(Part::Literal(literal));
        }
        Ok(Self {
            parts,
            argument_count,
            occurrences,
            element_limit: occurrences,
            quote_braces: ctx.release >= 25,
        })
    }

    pub fn pattern(&self, overrides: &[Option<Vec<u16>>]) -> Vec<u16> {
        let mut result = Vec::new();
        for (step, part) in self.parts.iter().enumerate() {
            match part {
                Part::Literal(text) => quote_literal(text, &mut result),
                Part::Argument { index, format } => {
                    result.push(OPEN);
                    result.extend(index.to_string().encode_utf16());
                    let start = result.len();
                    if let Some(Some(value)) = overrides.get(step) {
                        result.extend_from_slice(value);
                    } else {
                        format.write_pattern(&mut result);
                    }
                    if self.quote_braces && !matches!(format, Format::Choice(_)) {
                        quote_subpattern(&mut result, start);
                    }
                    result.push(CLOSE);
                }
            }
        }
        result
    }
}

// JDK 25 protects braces in embedded patterns, preserving existing quotes.
// Rebuild only when an unquoted brace actually requires a change.
fn quote_subpattern(output: &mut Vec<u16>, start: usize) {
    let source = &output[start..];
    if !source.iter().any(|c| matches!(*c, OPEN | CLOSE)) {
        return;
    }
    let mut input = source.iter().copied().peekable();
    let (mut quoted, mut emitting, mut changed) = (false, false, false);
    let mut result = Vec::new();
    while let Some(ch) = input.next() {
        if ch == QUOTE {
            if input.next_if_eq(&QUOTE).is_some() {
                result.extend([QUOTE, QUOTE]);
            } else {
                quoted = !quoted;
            }
        } else {
            let brace = matches!(ch, OPEN | CLOSE);
            changed |= brace && !quoted;
            if emitting != (quoted || brace) {
                result.push(QUOTE);
                emitting = !emitting;
            }
            result.push(ch);
        }
    }
    if changed {
        if emitting {
            result.push(QUOTE);
        }
        output.truncate(start);
        output.extend(result);
    }
}

fn quote_literal(text: &[u16], output: &mut Vec<u16>) {
    let mut quoted = false;
    for &unit in text {
        match unit {
            OPEN if !quoted => {
                quoted = true;
                output.push(QUOTE);
            }
            QUOTE => output.push(QUOTE),
            OPEN => {}
            _ if quoted => {
                quoted = false;
                output.push(QUOTE);
            }
            _ => {}
        }
        output.push(unit);
    }
    if quoted {
        output.push(QUOTE);
    }
}

fn element(input: &[u16], ctx: &Context) -> Result<(Option<(usize, Format)>, usize), Error> {
    let mut segments: [Vec<u16>; 3] = std::array::from_fn(|_| Vec::new());
    let mut segment = 0;
    let mut braces = 0;
    let mut quoted = false;
    for (offset, &unit) in input.iter().enumerate() {
        if quoted {
            segments[segment].push(unit);
            if unit == QUOTE {
                quoted = false;
            }
            continue;
        }
        match unit {
            CLOSE if braces == 0 => {
                let [index, name, style] = segments;
                let index = argument_index(&index)?;
                return Ok((Some((index, format(&name, &style, ctx)?)), offset + 1));
            }
            COMMA if segment < 2 => {
                segment += 1;
                continue;
            }
            QUOTE => quoted = true,
            OPEN => braces += 1,
            CLOSE => braces -= 1,
            0x20 if segment == 1 && segments[1].is_empty() => continue,
            _ => {}
        }
        segments[segment].push(unit);
    }
    if braces != 0 {
        return Ok((None, input.len()));
    }
    Err(Error::invalid("Unmatched braces in the pattern."))
}

fn argument_index(text: &[u16]) -> Result<usize, Error> {
    let (sign, digits) = match text.split_first() {
        Some((&0x002b, digits)) => (1i64, digits),
        Some((&0x002d, digits)) => (-1i64, digits),
        _ => (1i64, text),
    };
    let parsed = (!digits.is_empty()).then_some(0i64).and_then(|zero| {
        digits.iter().try_fold(zero, |number, &unit| {
            let number = 10 * number + i64::from(digit(unit, 10)?);
            (number <= i64::from(i32::MAX) + i64::from(sign < 0)).then_some(number)
        })
    });
    let Some(index) = parsed.map(|number| number * sign) else {
        let mut error = Error::invalid("can't parse argument number: ");
        error.message.extend_from_slice(text);
        return Err(error);
    };
    if index < 0 {
        return Err(Error::invalid(format!("negative argument number: {index}")));
    }
    if index >= 10_000 {
        return Err(Error::invalid(format!(
            "{index} exceeds the ArgumentIndex implementation limit"
        )));
    }
    Ok(index as usize)
}

fn format(name: &[u16], style: &[u16], ctx: &Context) -> Result<Format, Error> {
    let release = ctx.release;
    let spelling = String::from_utf16_lossy(name);
    let style_text = String::from_utf16_lossy(style);
    let keyword = style_text.trim_ascii().to_ascii_lowercase();
    let name = spelling.trim_ascii().to_ascii_lowercase();
    match name.as_str() {
        "" => Ok(Format::Plain),
        "number" => Ok(Format::Number(match keyword.as_str() {
            "" => Style::Number,
            "integer" => Style::Integer,
            "currency" => Style::Currency,
            "percent" => Style::Percent,
            "compact_short" if release >= 25 => Style::Compact(false),
            "compact_long" if release >= 25 => Style::Compact(
                ctx.location
                    .is_some_and(|loc| Decimal::distinct_long(&number::symbols(release, loc))),
            ),
            _ => {
                let decimal = Box::new(Decimal::compile(&style_text)?);
                let pattern = decimal.pattern();
                Style::Custom(decimal, pattern)
            }
        })),
        "choice" => Ok(Format::Choice(Choice::compile(style, release).map_err(
            |err| {
                if err.status == Error::BAD_CHOICE_NUMBER {
                    Error::invalid("Choice Pattern incorrect")
                } else {
                    err
                }
            },
        )?)),
        "date" | "time" => {
            let location = ctx.location.ok_or_else(|| Error {
                status: abi::NULL_LOCALE,
                message: Vec::new(),
            })?;
            let date =
                MessageDate::new(ctx.runtime, release, location, Some(name == "time"), style)
                    .map_err(Error::invalid)?;
            Ok(Format::Date(Box::new(date)))
        }
        "list" if release >= 25 => {
            let kind = match keyword.as_str() {
                "" => Kind::Standard,
                "or" => Kind::Or,
                "unit" => Kind::Unit,
                _ => {
                    return Err(Error::invalid(format!(
                        "Unexpected modifier for List: {style_text}"
                    )));
                }
            };
            let location = ctx.location.ok_or_else(|| Error {
                status: abi::NULL_LOCALE,
                message: vec![],
            })?;
            Ok(Format::List(Arc::new(List::new(location, kind))))
        }
        _ if release >= 25 => super::temporal::compile(&name, &keyword, style, ctx)?
            .map(|value| Format::Temporal(Arc::new(value)))
            .ok_or_else(|| Error::invalid(format!("unknown format type: {spelling}"))),
        _ => Err(Error::invalid(format!("unknown format type: {spelling}"))),
    }
}

#[derive(Clone)]
pub(super) struct Choice {
    pub pattern: Vec<u16>,
    pub arms: Vec<(f64, Vec<u16>)>,
    // Keep literal opening braces separate from nested argument starts.
    quoted_opens: Vec<(usize, usize)>,
}

impl Choice {
    pub fn compile(pattern: &[u16], release: i32) -> Result<Self, Error> {
        let mut arms = Vec::new();
        let mut quoted_opens = Vec::new();
        let mut limit = None;
        let mut text = Vec::new();
        let mut quoted = false;
        let mut input = pattern.iter().copied().peekable();
        while let Some(unit) = input.next() {
            match unit {
                QUOTE if input.peek() == Some(&QUOTE) => {
                    input.next();
                    text.push(QUOTE);
                }
                QUOTE => quoted = !quoted,
                OPEN if quoted && limit.is_some() => {
                    quoted_opens.push((arms.len(), text.len()));
                    text.push(OPEN);
                }
                // In JDK 25 the first relation starts the format portion.
                // Any further relations before the next '|' are label text.
                0x0023 | 0x003c | 0x2264 if !quoted && (release < 25 || limit.is_none()) => {
                    if text.is_empty() || limit.is_some() {
                        return Err(Error::invalid(
                            "Each interval must contain a number before a format",
                        ));
                    }
                    let bound = match text.as_slice() {
                        [0x221e] => f64::INFINITY,
                        [0x2d, 0x221e] => f64::NEG_INFINITY,
                        value => super::super::floating_parse::parse_units(value, true, release)
                            .map(f64::from_bits)
                            .map_err(|message| Error {
                                message,
                                status: Error::BAD_CHOICE_NUMBER,
                            })?,
                    };
                    let bound = if unit == 0x003c && bound.is_finite() {
                        bound.next_up()
                    } else {
                        bound
                    };
                    if arms.last().is_some_and(|(previous, _)| bound <= *previous) {
                        return Err(Error::invalid(
                            "Incorrect order of intervals, must be in ascending order",
                        ));
                    }
                    limit = Some(bound);
                    text.clear();
                }
                0x007c if !quoted => {
                    if let Some(bound) = limit.take() {
                        arms.push((bound, std::mem::take(&mut text)));
                    } else if release < 25 {
                        // Legacy parsers commit an empty format with the last
                        // limit, retaining any unfinished numeric segment.
                        let previous = arms.last().map_or(0.0, |(bound, _)| *bound);
                        arms.push((previous, Vec::new()));
                    }
                }
                _ => text.push(unit),
            }
        }
        if let Some(bound) = limit {
            arms.push((bound, text));
        }
        let mut choice = Self::from_arms(arms, release);
        if !quoted_opens.is_empty() {
            choice.pattern = pattern.to_vec();
            choice.quoted_opens = quoted_opens;
        }
        Ok(choice)
    }

    pub fn from_arms(arms: Vec<(f64, Vec<u16>)>, release: i32) -> Self {
        let mut pattern = Vec::new();
        for (i, (bound, text)) in arms.iter().enumerate() {
            if i > 0 {
                pattern.push(b'|' as u16);
            }
            // Choose the shorter inclusive or exclusive representation.
            let lower = bound.next_down();
            let label = if bound.is_infinite() {
                if bound.is_sign_negative() {
                    "-∞<".into()
                } else {
                    "∞<".into()
                }
            } else {
                let inclusive = (bound - bound.round_ties_even()).abs()
                    < (lower - lower.round_ties_even()).abs();
                let mut label = unjw::wasm::archive_runtime::floating_text_for_release(
                    (if inclusive { *bound } else { lower }).to_bits() as i64,
                    true,
                    release as u16,
                );
                label.push(if inclusive { '#' } else { '<' });
                label
            };
            pattern.extend(label.encode_utf16());
            let quoted = text
                .iter()
                .any(|ch| matches!(ch, 0x23 | 0x3c | 0x2264 | 0x7c));
            if quoted {
                pattern.push(QUOTE);
            }
            for &ch in text {
                pattern.push(ch);
                if ch == QUOTE {
                    pattern.push(QUOTE);
                }
            }
            if quoted {
                pattern.push(QUOTE);
            }
        }
        Self {
            pattern,
            arms,
            quoted_opens: Vec::new(),
        }
    }

    fn index(&self, value: f64) -> usize {
        self.arms
            .iter()
            .take_while(|(limit, _)| value >= *limit)
            .count()
            .saturating_sub(1)
    }

    pub fn select(&self, value: f64) -> Option<&[u16]> {
        self.arms
            .get(self.index(value))
            .map(|(_, text)| text.as_slice())
    }

    pub fn message(&self, value: f64) -> Option<Vec<u16>> {
        let index = self.index(value);
        let (_, text) = self.arms.get(index)?;
        let mut result = Vec::with_capacity(text.len());
        let mut from = 0;
        for &(arm, offset) in &self.quoted_opens {
            if arm == index {
                result.extend_from_slice(&text[from..offset]);
                result.extend([QUOTE, OPEN, QUOTE]);
                from = offset + 1;
            }
        }
        result.extend_from_slice(&text[from..]);
        Some(result)
    }

    pub fn parse(&self, value: &[u16]) -> Option<(f64, usize)> {
        self.arms
            .iter()
            .filter(|(_, text)| !text.is_empty() && value.starts_with(text))
            .fold(None, |best, (value, text)| {
                if best.is_none_or(|(_, length)| text.len() > length) {
                    Some((*value, text.len()))
                } else {
                    best
                }
            })
    }
}
