use crate::java::identifier::digit_value;

use super::{Diagnostic, DiagnosticKind, Span};

/// Source after Java's first two lexical translations, with raw UTF-16 locations.
#[derive(Debug)]
pub(super) struct Input {
    pub(super) units: Vec<u16>,
    boundaries: Vec<Boundary>,
    blocks: Vec<usize>,
    raw_length: usize,
}

// Between changes the translated and raw UTF-16 offsets advance together.
// A malformed escape leaves a gap between the preceding end and next start.
#[derive(Debug)]
struct Boundary {
    position: usize,
    end: usize,
    next: usize,
}

impl Input {
    const BLOCK: usize = 32;

    fn boundary(&mut self, end: usize, next: usize) {
        let position = self.units.len();
        if let Some(last) = self.boundaries.last_mut()
            && last.position == position
        {
            if end == next {
                // LF following CR extends the already emitted newline.
                last.end = end;
            }
            last.next = next;
        } else {
            self.boundaries.push(Boundary {
                position,
                end,
                next,
            });
        }
    }

    pub(super) fn translate(
        source: &[u16],
        release: i32,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut input = Self {
            units: Vec::with_capacity(source.len()),
            boundaries: Vec::new(),
            blocks: Vec::new(),
            raw_length: source.len(),
        };
        let mut offset = 0;
        let mut odd_backslashes = false;
        let mut after_escape = false;
        let mut after_cr = false;
        while offset < source.len() {
            // Search both bytes of each UTF-16 unit with memchr's SIMD
            // implementation. A match in a non-ASCII unit only ends the
            // copy early. Process the entire candidate unit below.
            if !after_cr && source.len() - offset >= 16 {
                let rest = &source[offset..];
                let count = memchr::memchr2(b'\\', b'\r', bytemuck::cast_slice(rest))
                    .map_or(rest.len(), |byte| byte / 2);
                if count != 0 {
                    input.units.extend_from_slice(&rest[..count]);
                    offset += count;
                    odd_backslashes = false;
                    after_escape = false;
                    if offset == source.len() {
                        break;
                    }
                }
            }
            let raw = source[offset];
            let start = offset;
            offset += 1;
            let mut unit = raw;
            let eligible = raw == u16::from(b'\\') && (!odd_backslashes || after_escape);
            let escaped = eligible && source.get(offset) == Some(&u16::from(b'u'));
            if escaped {
                while source.get(offset) == Some(&u16::from(b'u')) {
                    offset += 1;
                }
                let first_digit = offset;
                let mut code = 0;
                for _ in 0..4 {
                    let Some(digit) = source
                        .get(offset)
                        .and_then(|&digit| hex_digit(digit, release))
                    else {
                        break;
                    };
                    code = (code << 4) | u16::from(digit);
                    offset += 1;
                }
                if offset != first_digit + 4 {
                    diagnostics.push(Diagnostic {
                        kind: DiagnosticKind::MalformedUnicodeEscape,
                        span: Span {
                            start: offset,
                            end: (offset + 1).min(source.len()),
                        },
                    });
                    input.boundary(start, offset);
                    continue;
                }
                unit = code;
            }

            odd_backslashes = unit == u16::from(b'\\') && !odd_backslashes;
            after_escape = escaped;
            if after_cr && unit == u16::from(b'\n') {
                input.boundary(offset, offset);
            } else {
                input.units.push(if unit == u16::from(b'\r') {
                    u16::from(b'\n')
                } else {
                    unit
                });
                if escaped {
                    input.boundary(offset, offset);
                }
            }
            after_cr = unit == u16::from(b'\r');
        }
        // Avoid a binary search per token on files with many CRLFs.
        // Each block indexes the first boundary after its start.
        if input.boundaries.len() > 8 {
            let mut i = 0;
            for position in (0..=input.units.len()).step_by(Self::BLOCK) {
                while i < input.boundaries.len() && input.boundaries[i].position <= position {
                    i += 1;
                }
                input.blocks.push(i);
            }
        }
        input
    }

    fn boundary_index(&self, position: usize) -> usize {
        let mut i = if self.blocks.is_empty() {
            0
        } else {
            self.blocks[position / Self::BLOCK]
        };
        while i < self.boundaries.len() && self.boundaries[i].position <= position {
            i += 1;
        }
        i
    }

    fn start_at(&self, position: usize, i: usize) -> usize {
        if i == 0 {
            return position;
        }
        let b = &self.boundaries[i - 1];
        b.next + (position - b.position)
    }

    pub(super) fn start(&self, position: usize) -> usize {
        if position >= self.units.len() {
            self.raw_length
        } else {
            self.start_at(position, self.boundary_index(position))
        }
    }

    pub(super) fn span(&self, start: usize, end: usize) -> Span {
        if self.boundaries.is_empty() {
            return Span { start, end };
        }
        let i = self.boundary_index(start);
        let raw_start = self.start_at(start, i);
        let raw_end = if i == self.boundaries.len() || self.boundaries[i].position > end {
            raw_start + (end - start)
        } else {
            let j = self.boundary_index(end);
            let b = &self.boundaries[j - 1];
            if b.position == end {
                b.end
            } else {
                b.next + (end - b.position)
            }
        };
        Span {
            start: raw_start,
            end: raw_end,
        }
    }
}

fn hex_digit(unit: u16, release: i32) -> Option<u8> {
    if unit < 128 {
        char::from(unit as u8).to_digit(16).map(|digit| digit as u8)
    } else {
        digit_value(i32::from(unit), release, 16).map(|digit| digit as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_translation_preserves_escape_state_and_raw_offsets() {
        // Compare the short scalar tail with the same input followed by
        // enough ordinary text to enable bulk copying at every position.
        for text in [
            "\\\\u0061",
            "\\u005c\\u0062",
            "\\u005cx\\u0062",
            "\\u000d\n",
            "\r\\u000a",
            "\\u0!a\\u0062",
            "\u{5c00}\u{015c}\u{0d00}\u{010d}",
        ] {
            let short: Vec<_> = text.encode_utf16().collect();
            let mut expected_errors = Vec::new();
            let expected = Input::translate(&short, 25, &mut expected_errors);
            for pad in 0..64 {
                let mut source = vec![0x754c; pad];
                source.extend_from_slice(&short);
                source.extend([0x754c; 32]);
                let mut errors = Vec::new();
                let actual = Input::translate(&source, 25, &mut errors);
                assert_eq!(&actual.units[..pad], &source[..pad]);
                assert_eq!(
                    &actual.units[pad..pad + expected.units.len()],
                    expected.units
                );
                assert_eq!(&actual.units[pad + expected.units.len()..], &[0x754c; 32]);
                let shifted = |span: Span| Span {
                    start: span.start + pad,
                    end: span.end + pad,
                };
                for i in 0..expected.units.len() {
                    assert_eq!(
                        actual.span(pad + i, pad + i + 1),
                        shifted(expected.span(i, i + 1))
                    );
                }
                assert_eq!(errors.len(), expected_errors.len());
                for (actual, expected) in errors.iter().zip(&expected_errors) {
                    assert_eq!(actual.kind, expected.kind);
                    assert_eq!(actual.span, shifted(expected.span));
                }
            }
        }
    }

    #[test]
    fn sparse_locations_preserve_gaps_newlines_and_eof() {
        let source: Vec<_> = "a\\u0042\r\\u000a\\u0!界🦀\\u".encode_utf16().collect();
        let mut diagnostics = Vec::new();
        let input = Input::translate(&source, 25, &mut diagnostics);
        assert_eq!(input.units, "aB\n!界🦀".encode_utf16().collect::<Vec<_>>());
        assert_eq!(diagnostics.len(), 2);
        let ranges = [
            (0, 1),
            (1, 7),
            (7, 14),
            (17, 18),
            (18, 19),
            (19, 20),
            (20, 21),
        ];
        for (i, (start, end)) in ranges.into_iter().enumerate() {
            assert_eq!(input.span(i, i + 1), Span { start, end });
            assert_eq!(input.span(i, i), Span { start, end: start });
        }
        assert_eq!(input.span(0, 7), Span { start: 0, end: 21 });
        assert_eq!(input.start(7), source.len());
    }

    #[test]
    fn locations_at_block_boundaries_include_only_consumed_escapes() {
        let source: Vec<_> = "a\\u0062\r\n界".repeat(32).encode_utf16().collect();
        let input = Input::translate(&source, 25, &mut Vec::new());
        for i in 0..32 {
            assert_eq!(input.start(i * 4), i * 10);
            assert_eq!(
                input.span(i * 4 + 1, i * 4 + 3),
                Span {
                    start: i * 10 + 1,
                    end: i * 10 + 9
                }
            );
        }
        assert_eq!(input.span(1, 128), Span { start: 1, end: 320 });
        assert_eq!(
            input.span(128, 128),
            Span {
                start: 320,
                end: 320
            }
        );
    }

    #[test]
    fn ordinary_units_need_no_location_table() {
        let source = vec![0x754c; 65536];
        let input = Input::translate(&source, 25, &mut Vec::new());
        assert_eq!(input.boundaries.capacity(), 0);
        assert_eq!(
            input.span(3, 65536),
            Span {
                start: 3,
                end: 65536
            }
        );
    }
}
