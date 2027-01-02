//! Common normalization of request targets for Servlet and WebSocket routes.
use std::borrow::Cow;
#[derive(Debug)]
pub enum InvalidTarget {
    MalformedEscape,
    Unavailable,
}

pub fn canonical_checked(target: &str) -> Result<Cow<'_, str>, InvalidTarget> {
    use InvalidTarget::Unavailable;

    if target == "*" {
        return Ok(Cow::Borrowed(target));
    }
    if target.contains('#') {
        return Err(Unavailable);
    }
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    let relative = path.strip_prefix('/').ok_or(Unavailable)?;
    if path
        .bytes()
        .all(|byte| matches!(byte, b' '..=b'~') && !matches!(byte, b'\\' | b'%' | b';'))
        && !path.contains("//")
        && !relative
            .split('/')
            .any(|segment| matches!(segment, "." | ".."))
    {
        return Ok(Cow::Borrowed(path));
    }

    let mut mapped = String::with_capacity(path.len());
    let mut segments = relative.split('/').peekable();
    while let Some(raw) = segments.next() {
        let segment = decode_segment(raw)?;
        match segment.as_ref() {
            "." | ".." => {
                if segment != raw {
                    return Err(Unavailable);
                }
                if segment == ".." {
                    mapped.truncate(mapped.rfind('/').ok_or(Unavailable)?);
                }
            }
            "" if segments.peek().is_some() => {
                if !raw.is_empty() {
                    return Err(Unavailable);
                }
            }
            _ => {
                mapped.push('/');
                mapped.push_str(&segment);
            }
        }
    }
    if mapped.is_empty() {
        mapped.push('/');
    }
    Ok(Cow::Owned(mapped))
}

pub fn decode_segment(raw: &str) -> Result<Cow<'_, str>, InvalidTarget> {
    use InvalidTarget::{MalformedEscape, Unavailable};

    if !raw.contains(['%', ';']) {
        return valid_segment(raw)
            .then_some(Cow::Borrowed(raw))
            .ok_or(Unavailable);
    }
    let mut decoded = Vec::with_capacity(raw.len());
    let mut parameters = None;
    let mut input = raw.bytes();
    while let Some(byte) = input.next() {
        let value = match byte {
            b'%' => {
                let mut digit = || {
                    input
                        .next()
                        .and_then(|byte| char::from(byte).to_digit(16))
                        .ok_or(MalformedEscape)
                };
                let high = digit()? as u8;
                let low = digit()? as u8;
                (high << 4) | low
            }
            b';' => {
                parameters.get_or_insert(decoded.len());
                byte
            }
            _ => byte,
        };
        decoded.push(value);
    }
    let mut decoded = String::from_utf8(decoded).map_err(|_| MalformedEscape)?;
    // Validate parameters too. An encoded semicolon is part of the path.
    if !valid_segment(&decoded) {
        return Err(Unavailable);
    }
    if let Some(start) = parameters {
        decoded.truncate(start);
    }
    Ok(Cow::Owned(decoded))
}

pub fn valid_segment(segment: &str) -> bool {
    !segment.contains(|unit: char| unit.is_control() || matches!(unit, '/' | '\\'))
}
