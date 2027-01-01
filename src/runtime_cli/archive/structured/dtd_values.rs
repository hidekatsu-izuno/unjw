//! Attribute defaults in the internal subset are not part of fastxml's event stream.
use std::{collections::HashMap, io};

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid DTD attribute or entity value",
    )
}

fn literal(value: &str) -> io::Result<(&str, &str)> {
    let value = value.trim_start();
    let quote = value
        .chars()
        .next()
        .filter(|c| matches!(c, '\'' | '"'))
        .ok_or_else(invalid)?;
    value[1..].split_once(quote).ok_or_else(invalid)
}

pub(super) fn character(reference: &str) -> io::Result<char> {
    let (digits, radix) = reference
        .strip_prefix('x')
        .map_or((reference, 10), |s| (s, 16));
    u32::from_str_radix(digits, radix).ok().and_then(char::from_u32)
        .filter(|c| matches!(c, '\t' | '\n' | '\r' | ' '..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}'))
        .ok_or_else(invalid)
}

#[derive(Default)]
pub(super) struct Entities {
    // None reserves the first declaration of an external entity without fetching it.
    values: HashMap<String, Option<String>>,
    bytes: usize,
    references: usize,
}

impl Entities {
    pub(super) fn replacement(&self, name: &str) -> Option<&str> {
        self.values.get(name)?.as_deref()
    }

    pub(super) fn declare(&mut self, name: &str, value: &str) -> io::Result<()> {
        if self.values.contains_key(name) {
            return Ok(());
        }
        let replacement = if value.starts_with(['\'', '"']) {
            // XML 4.5 resolves character references at declaration time. Named
            // references are interpreted later in the context of the attribute.
            let raw = literal(value)?.0.replace("\r\n", "\n").replace('\r', "\n");
            let mut text = String::new();
            let mut rest = raw.as_str();
            while let Some((prefix, digits)) = rest.split_once("&#") {
                let (digits, tail) = digits.split_once(';').ok_or_else(invalid)?;
                text.push_str(prefix);
                text.push(character(digits)?);
                rest = tail;
            }
            text.push_str(rest);
            Some(text)
        } else {
            None
        };
        self.values.insert(name.to_owned(), replacement);
        Ok(())
    }

    pub(super) fn attribute_literal<'a>(
        &mut self,
        value: &'a str,
    ) -> io::Result<(String, &'a str)> {
        let (raw, tail) = literal(value)?;
        let mut out = String::new();
        let mut stack = vec![raw];
        while let Some(mut text) = stack.pop() {
            loop {
                let (prefix, reference) = text
                    .split_once('&')
                    .map_or((text, None), |(s, r)| (s, Some(r)));
                if prefix.contains('<') {
                    return Err(invalid());
                }
                let mut chars = prefix.chars().peekable();
                while let Some(c) = chars.next() {
                    if stack.is_empty() && c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    out.push(if matches!(c, '\r' | '\n' | '\t') {
                        ' '
                    } else {
                        c
                    });
                }
                let Some(reference) = reference else { break };
                let (name, rest) = reference.split_once(';').ok_or_else(invalid)?;
                text = rest;
                out.push(match name {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "apos" => '\'',
                    "quot" => '"',
                    _ if name.starts_with('#') => character(&name[1..])?,
                    _ => {
                        let replacement = self
                            .values
                            .get(name)
                            .and_then(Option::as_deref)
                            .ok_or_else(invalid)?;
                        // Charge the whole replacement before scanning it, including
                        // nested references. Empty entities still cost one reference.
                        self.references += 1;
                        self.bytes += replacement.len();
                        if self.references > 64000
                            || self.bytes > 16 * 1024 * 1024
                            || stack.len() >= 64
                        {
                            return Err(invalid());
                        }
                        stack.push(rest);
                        stack.push(replacement);
                        break;
                    }
                });
            }
        }
        Ok((out, tail))
    }
}
