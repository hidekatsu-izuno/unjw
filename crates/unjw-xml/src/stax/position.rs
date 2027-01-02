//! Track XML locations at the tokenizer's consume boundary.

use std::{
    cell::Cell,
    io::{self, BufRead, Read},
};

#[derive(Clone, Copy)]
pub(in super::super) struct Position {
    pub line: i32,
    pub column: i32,
    pub offset: i32,
}

impl Position {
    pub(in super::super) const START: Self = Self {
        line: 1,
        column: 1,
        offset: 0,
    };
    pub(in super::super) const UNKNOWN: Self = Self {
        line: -1,
        column: -1,
        offset: -1,
    };

    pub(in super::super) fn advance(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if byte & 0xc0 == 0x80 {
                continue;
            }
            let units = if byte >= 0xf0 { 2 } else { 1 };
            self.offset = self.offset.saturating_add(units);
            if byte == b'\n' {
                self.line = self.line.saturating_add(1);
                self.column = 1;
            } else {
                self.column = self.column.saturating_add(units);
            }
        }
    }
}

pub(in super::super) struct Tracker {
    current: Cell<Position>,
    before_markup: Cell<Option<Position>>,
}

impl Tracker {
    pub(in super::super) fn new() -> Self {
        Self {
            current: Cell::new(Position::START),
            before_markup: Cell::new(None),
        }
    }

    pub(in super::super) fn position(&self, text: bool, characters: bool) -> Position {
        // The tokenizer consumes the opening '<' when it finishes a text token.
        let mut position = if text {
            self.before_markup
                .get()
                .unwrap_or_else(|| self.current.get())
        } else {
            self.current.get()
        };
        if !characters {
            position.offset = -1;
        }
        position
    }

    fn consume(&self, bytes: &[u8]) {
        let mut position = self.current.get();
        if let Some((&b'<', prefix)) = bytes.split_last() {
            position.advance(prefix);
            self.before_markup.set(Some(position));
            position.advance(b"<");
        } else {
            position.advance(bytes);
            self.before_markup.set(None);
        }
        self.current.set(position);
    }
}

/// Normalize CR and CRLF before fastxml sees them so position advances only
/// when the tokenizer consumes bytes. The pending newline accounts for both
/// original code units of a CRLF when reporting a character offset.
pub(in super::super) struct Positioned<'a, R> {
    source: R,
    tracker: &'a Tracker,
    clean: usize,
    newline: i32,
}

impl<'a, R: BufRead> Positioned<'a, R> {
    pub(in super::super) fn new(source: R, tracker: &'a Tracker) -> Self {
        Self {
            source,
            tracker,
            clean: 0,
            newline: 0,
        }
    }
}

impl<R: BufRead> BufRead for Positioned<'_, R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.newline != 0 {
            return Ok(b"\n");
        }
        if self.clean == 0 {
            let bytes = self.source.fill_buf()?;
            match memchr::memchr(b'\r', bytes) {
                Some(0) => {
                    self.source.consume(1);
                    self.newline = 1;
                    if self.source.fill_buf()?.first() == Some(&b'\n') {
                        self.source.consume(1);
                        self.newline = 2;
                    }
                    return Ok(b"\n");
                }
                Some(index) => self.clean = index,
                None => self.clean = bytes.len(),
            }
        }
        Ok(&self.source.fill_buf()?[..self.clean])
    }

    fn consume(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        if self.newline != 0 {
            self.tracker.consume(b"\n");
            let mut end = self.tracker.current.get();
            end.offset = end.offset.saturating_add(self.newline - 1);
            self.tracker.current.set(end);
            self.newline = 0;
            return;
        }
        let count = count.min(self.clean);
        if let Ok(bytes) = self.source.fill_buf() {
            self.tracker.consume(&bytes[..count]);
        }
        self.source.consume(count);
        self.clean -= count;
    }
}

impl<R: BufRead> Read for Positioned<'_, R> {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        if target.is_empty() {
            return Ok(0);
        }
        let bytes = self.fill_buf()?;
        let count = bytes.len().min(target.len());
        target[..count].copy_from_slice(&bytes[..count]);
        self.consume(count);
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn split_crlf_and_supplementary_character_preserve_reader_offsets() {
        for capacity in 1..7 {
            let raw = "a\r\n😀b\r<c";
            let tracker = Tracker::new();
            let mut source =
                Positioned::new(BufReader::with_capacity(capacity, raw.as_bytes()), &tracker);
            let mut normalized = Vec::new();
            let mut byte = [0];
            while source.read(&mut byte).unwrap() != 0 {
                normalized.push(byte[0]);
                if byte[0] == b'<' {
                    let text_end = tracker.position(true, true);
                    assert_eq!((text_end.line, text_end.column, text_end.offset), (3, 1, 7));
                }
            }
            assert_eq!(normalized, "a\n😀b\n<c".as_bytes());
            let end = tracker.position(false, true);
            assert_eq!((end.line, end.column, end.offset), (3, 3, 9));
            assert_eq!(tracker.position(false, false).offset, -1);
        }
    }
}
