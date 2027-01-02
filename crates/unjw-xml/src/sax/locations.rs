//! Record events before DTD expansion or namespace injection changes the input.
//! A replacement has its own line and column. Closing it resumes the parent.
use super::super::stax::position::Position;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub(crate) struct Cursor {
    pub at: Position,
    cr: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            at: Position::START,
            cr: false,
        }
    }
}

impl Cursor {
    pub(crate) fn advance(&mut self, mut bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if self.cr && bytes.starts_with(b"\n") {
            bytes = &bytes[1..];
        }
        self.cr = bytes.ends_with(b"\r");
        while let Some(i) = memchr::memchr(b'\r', bytes) {
            self.at.advance(&bytes[..i]);
            self.at.advance(b"\n");
            bytes = &bytes[i + 1..];
            bytes = bytes.strip_prefix(b"\n").unwrap_or(bytes);
        }
        self.at.advance(bytes);
    }
}

#[derive(Default)]
pub(crate) struct Locations {
    pub main: Cursor,
    tags: VecDeque<Position>,
    pub entities: VecDeque<Position>,
}

impl Locations {
    pub(crate) fn tag(&mut self, raw: &[u8], at: Position) {
        if matches!(raw.get(1), Some(b'!' | b'?')) {
            return;
        }
        self.tags.push_back(at);
        if raw.ends_with(b"/>") {
            self.tags.push_back(at);
        }
    }
    pub(super) fn element(&mut self) -> Option<Position> {
        self.tags.pop_front()
    }
    pub(crate) fn predefined(&mut self, at: Position) {
        self.entities.extend([at, at]);
    }
}
