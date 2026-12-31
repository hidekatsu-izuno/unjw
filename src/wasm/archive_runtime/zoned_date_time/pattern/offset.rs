//! Offset pattern letters for date-time formatters.

use super::*;

struct Layout {
    colon: bool,
    minutes: bool,
    seconds: bool,
    localized: bool,
    zero: &'static str,
}

impl Layout {
    fn for_field(letter: u8, width: usize) -> Self {
        if letter == b'Z' {
            return Self {
                colon: width >= 4,
                minutes: true,
                seconds: width >= 4,
                localized: width == 4,
                zero: if width == 5 { "Z" } else { "+0000" },
            };
        }
        Self {
            colon: matches!(width, 3 | 5),
            minutes: width >= 2,
            seconds: width >= 4,
            localized: false,
            zero: if letter == b'X' {
                "Z"
            } else {
                match width {
                    1 => "+00",
                    2 | 4 => "+0000",
                    _ => "+00:00",
                }
            },
        }
    }
}

pub(super) fn description(letter: u8, width: usize) -> String {
    let layout = Layout::for_field(letter, width);
    if layout.localized {
        return "LocalizedOffset(FULL)".into();
    }
    let pattern = match (layout.minutes, layout.colon, layout.seconds) {
        (false, _, _) => "+HHmm",
        (true, false, false) => "+HHMM",
        (true, true, false) => "+HH:MM",
        (true, false, true) => "+HHMMss",
        (true, true, true) => "+HH:MM:ss",
    };
    format!("Offset({pattern},'{}')", layout.zero)
}

pub(super) fn render(seconds: i32, letter: u8, width: usize, prefix: &str) -> String {
    let layout = Layout::for_field(letter, width);
    let sign = if seconds < 0 { '-' } else { '+' };
    let magnitude = offset_magnitude(seconds);
    let (hour, minute, second) = (
        magnitude / 3600,
        magnitude / 60 % 60,
        if layout.seconds { magnitude % 60 } else { 0 },
    );
    if seconds == 0 || (!layout.localized && hour | minute | second == 0) {
        return if layout.localized {
            prefix
        } else {
            layout.zero
        }
        .into();
    }

    let separator = if layout.colon { ":" } else { "" };
    let mut text = format!(
        "{}{sign}{hour:02}",
        if layout.localized { prefix } else { "" }
    );
    if layout.minutes || minute != 0 || second != 0 {
        text.push_str(&format!("{separator}{minute:02}"));
    }
    if second != 0 {
        text.push_str(&format!("{separator}{second:02}"));
    }
    text
}

// A syntactically complete offset with an invalid hour is a value error.
// It must not roll back into a missing optional offset.
pub(super) fn check_hour(hour: i64, release: i32) -> Result<(), ParseError> {
    if release != 8 && hour > 23 {
        return Err(ParseError::invalid(
            "Value out of range: Hour[0-23], Minute[0-59], Second[0-59]",
        ));
    }
    Ok(())
}

pub(super) fn parse(
    parser: &mut Parser<'_>,
    letter: u8,
    width: usize,
    insensitive: bool,
    lenient: bool,
    release: i32,
    prefix: &str,
) -> Result<i32, ParseError> {
    let start = parser.position;
    let layout = Layout::for_field(letter, width);
    let mark = if layout.localized {
        prefix
    } else {
        layout.zero
    };
    if consume(parser, mark, insensitive) && !layout.localized {
        return Ok(0);
    }
    if layout.localized && parser.position == start {
        return Err(ParseError::syntax(start));
    }
    let sign = if parser.take(b'+') {
        1
    } else if parser.take(b'-') {
        -1
    } else if layout.localized {
        return Ok(0);
    } else {
        return Err(ParseError::syntax(start));
    };

    let hour = parser.number(2, 2).map_err(|_| ParseError::syntax(start))? as i32;
    if !layout.localized && hour > 59 {
        return Err(ParseError::syntax(start));
    }
    let minutes = if layout.localized {
        Some(localized_part(parser, start)?)
    } else {
        parser.offset_part(!layout.colon)
    };
    if layout.minutes && minutes.is_none() && !lenient {
        return Err(ParseError::syntax(start));
    }
    let second = if layout.localized {
        if parser.current() == Some(u16::from(b':')) {
            localized_part(parser, start)?
        } else {
            0
        }
    } else if minutes.is_some() && (layout.seconds || lenient || release == 8 && letter != b'Z' && width == 3) {
        parser.offset_part(!layout.colon).unwrap_or(0)
    } else {
        0
    };
    if !layout.localized {
        check_hour(i64::from(hour), release)?;
    }
    Ok(sign * (hour * 3600 + minutes.unwrap_or(0) * 60 + second))
}

fn localized_part(parser: &mut Parser<'_>, start: usize) -> Result<i32, ParseError> {
    if !parser.take(b':') {
        return Err(ParseError::syntax(start));
    }
    parser
        .number(2, 2)
        .map(|value| value as i32)
        .map_err(|_| ParseError::syntax(start))
}

fn consume(parser: &mut Parser<'_>, marker: &str, insensitive: bool) -> bool {
    let marker: Vec<_> = marker.encode_utf16().collect();
    let tail = &parser.text[parser.position..];
    if tail
        .get(..marker.len())
        .is_some_and(|value| value == marker || insensitive && insensitive_eq(value, &marker))
    {
        parser.position += marker.len();
        true
    } else {
        false
    }
}
