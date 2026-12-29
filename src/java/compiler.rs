//! Front end for the Rust implementation of the Java compiler API.

pub mod classpath;
mod constants;
pub mod emit;
pub mod enter;
mod input;
mod numbers;
#[doc(hidden)]
pub mod platform;
mod quoted;
pub mod resolve;
mod signature;
mod symbol;
pub mod syntax;
mod word;

use super::{
    JavaVersion,
    identifier::{CharacterProperty, character_property, identifier_flags},
};
use input::Input;
pub use symbol::Symbol;
pub use word::Keyword;

/// A half-open range of UTF-16 offsets into the original source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    translated: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TokenKind {
    End,
    Invalid,
    Identifier(String),
    /// The parser decides where a lone underscore is allowed for the release.
    Underscore,
    Keyword(Keyword),
    Symbol(Symbol),
    Boolean(bool),
    Null,
    Number(Number),
    Character(u16),
    String(Vec<u16>),
    TextBlock(Vec<u16>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Number {
    pub kind: NumberKind,
    pub radix: u8,
    /// The source spelling after removing underscores and normalizing digits.
    pub spelling: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumberKind {
    Int,
    Long,
    Float,
    Double,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Comment {
    pub kind: CommentKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommentKind {
    Line,
    Block,
    Documentation,
    MarkdownDocumentation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticKind {
    MalformedUnicodeEscape,
    IllegalCharacter(u32),
    UnclosedComment,
    IllegalDot,
    IllegalUnderscore,
    NonAsciiDigit,
    InvalidBinaryNumber,
    InvalidHexNumber,
    MalformedFloatingPoint,
    EmptyCharacter,
    InvalidCharacterLength,
    LineEndInCharacter,
    UnclosedCharacter,
    UnclosedString,
    UnclosedTextBlock,
    InvalidTextBlockOpening,
    IllegalEscape,
    TextBlocksUnavailable,
    SpaceEscapeUnavailable,
}

#[derive(Debug)]
pub struct Tokenization {
    pub tokens: Vec<Token>,
    pub comments: Vec<Comment>,
    pub diagnostics: Vec<Diagnostic>,
    input: Input,
    release: JavaVersion,
}

impl Tokenization {
    /// Returns the lexeme after Unicode escapes and line ending normalization.
    pub fn text(&self, token: &Token) -> &[u16] {
        &self.input.units[token.translated.start..token.translated.end]
    }

    /// Maps a boundary within a lexeme into the raw source. A parser can use
    /// this when splitting closing generic brackets out of a shift token.
    pub fn raw_offset(&self, token: &Token, boundary: usize) -> Option<usize> {
        let size = token.translated.end - token.translated.start;
        match boundary.cmp(&size) {
            std::cmp::Ordering::Less => Some(self.input.start(token.translated.start + boundary)),
            std::cmp::Ordering::Equal => Some(token.span.end),
            std::cmp::Ordering::Greater => None,
        }
    }
}

/// Scan Java source after applying Unicode escapes and normalizing line endings.
pub fn tokenize(source: &[u16], release: JavaVersion) -> Tokenization {
    let language_level = i32::from(release.release());
    let mut diagnostics = Vec::new();
    let input = Input::translate(source, language_level, &mut diagnostics);
    let mut scanner = Scanner {
        input: &input,
        release: language_level,
        position: 0,
        comments: Vec::new(),
        diagnostics,
    };
    let mut tokens = Vec::new();
    while scanner.position < input.units.len() {
        let start = scanner.position;
        let Some(kind) = scanner.next_token() else {
            continue;
        };
        tokens.push(Token {
            kind,
            span: input.span(start, scanner.position),
            translated: Span {
                start,
                end: scanner.position,
            },
        });
    }
    let end = Span {
        start: source.len(),
        end: source.len(),
    };
    let translated_end = Span {
        start: input.units.len(),
        end: input.units.len(),
    };
    tokens.push(Token {
        kind: TokenKind::End,
        span: end,
        translated: translated_end,
    });
    let Scanner {
        comments,
        mut diagnostics,
        ..
    } = scanner;
    diagnostics.sort_by_key(|diagnostic| diagnostic.span.start);
    Tokenization {
        tokens,
        comments,
        diagnostics,
        input,
        release,
    }
}

struct Scanner<'a> {
    input: &'a Input,
    release: i32,
    position: usize,
    comments: Vec<Comment>,
    diagnostics: Vec<Diagnostic>,
}

impl Scanner<'_> {
    fn token(&mut self) -> TokenKind {
        let start = self.position;
        match self.ascii(0) {
            Some(b'0'..=b'9') => return TokenKind::Number(self.number(false)),
            Some(b'.') if self.digit(10, 1).is_some() => {
                return TokenKind::Number(self.number(true));
            }
            Some(b'"') if self.starts_with(b"\"\"\"") => return self.text_block(),
            Some(b'"') => return self.quoted(),
            Some(b'\'') => return self.character(),
            _ => {}
        }

        let (point, width) = self.point(0).expect("token starts in the source");
        let identifier_start = if let Some(byte) = self.ascii(0) {
            byte.is_ascii_alphabetic() || matches!(byte, b'$' | b'_')
        } else {
            identifier_flags(point, self.release) & 1 != 0
        };
        if identifier_start {
            return self.identifier();
        }
        if self.digit(10, 0).is_some() {
            return TokenKind::Number(self.number(false));
        }
        if self.starts_with(b"..") && !self.starts_with(b"...") {
            self.position += 2;
            self.report(DiagnosticKind::IllegalDot, start + 1, self.position);
            return TokenKind::Invalid;
        }
        if let Some(symbol) = self.symbol() {
            return TokenKind::Symbol(symbol);
        }
        self.position += width;
        self.report(
            DiagnosticKind::IllegalCharacter(point as u32),
            start,
            self.position,
        );
        TokenKind::Invalid
    }

    fn next_token(&mut self) -> Option<TokenKind> {
        let start = self.position;
        match self.ascii(0) {
            Some(b' ' | b'\t' | b'\n' | b'\x0c') => {
                self.position += 1;
                return None;
            }
            Some(0x1a) if self.position + 1 == self.input.units.len() => {
                self.position += 1;
                return None;
            }
            Some(b'/') => {}
            _ => return Some(self.token()),
        }
        let kind = match self.ascii(1) {
            Some(b'/') => {
                let markdown = self.release >= 23 && self.ascii(2) == Some(b'/');
                self.position += 2;
                self.line_end();
                if markdown {
                    self.markdown_lines();
                    CommentKind::MarkdownDocumentation
                } else {
                    CommentKind::Line
                }
            }
            Some(b'*') => {
                let doc = self.ascii(2) == Some(b'*') && self.ascii(3) != Some(b'/');
                self.position += 2;
                while self.skip_to(b'*') && self.ascii(1) != Some(b'/') {
                    self.position += 1;
                }
                if self.at_end() {
                    self.report(DiagnosticKind::UnclosedComment, start, self.position);
                    return Some(TokenKind::Invalid);
                }
                self.position += 2;
                if doc {
                    CommentKind::Documentation
                } else {
                    CommentKind::Block
                }
            }
            _ => return Some(self.token()),
        };
        self.comments.push(Comment {
            kind,
            span: self.input.span(start, self.position),
        });
        None
    }

    // The byte may occur in either half of an unrelated UTF-16 unit.
    // Only a matching whole unit terminates the scan.
    fn skip_to(&mut self, byte: u8) -> bool {
        let units = &self.input.units;
        while let Some(offset) = memchr::memchr(byte, bytemuck::cast_slice(&units[self.position..]))
        {
            self.position += offset / 2;
            if units[self.position] == u16::from(byte) {
                return true;
            }
            self.position += 1;
        }
        self.position = units.len();
        false
    }

    fn line_end(&mut self) {
        self.skip_to(b'\n');
    }

    fn markdown_lines(&mut self) {
        while !self.at_end() {
            let end = self.position;
            self.position += 1;
            while matches!(self.ascii(0), Some(b' ' | b'\t' | b'\x0c')) {
                self.position += 1;
            }
            if !self.starts_with(b"///") {
                self.position = end;
                break;
            }
            self.line_end();
        }
    }

    fn identifier(&mut self) -> TokenKind {
        let mut identifier = String::new();
        while let Some((point, width)) = self.point(0) {
            if let Some(byte) = self.ascii(0) {
                if byte.is_ascii_alphanumeric() || matches!(byte, b'$' | b'_') {
                    identifier.push(char::from(byte));
                } else if (byte == 0x1a && self.position + 1 == self.input.units.len())
                    || !matches!(byte, 0..=8 | 0x0e..=0x1b | 0x7f)
                {
                    break;
                }
                self.position += 1;
                continue;
            }
            if identifier_flags(point, self.release) & 2 == 0 {
                break;
            }
            if character_property(
                point,
                self.release,
                CharacterProperty::IsIdentifierIgnorable as i32,
                0,
            ) == 0
                && let Some(point) = char::from_u32(point as u32)
            {
                identifier.push(point);
            }
            self.position += width;
        }
        match Keyword::from_word(&identifier) {
            Some(Keyword::True) => TokenKind::Boolean(true),
            Some(Keyword::False) => TokenKind::Boolean(false),
            Some(Keyword::Null) => TokenKind::Null,
            Some(Keyword::Underscore) => TokenKind::Underscore,
            Some(keyword) => TokenKind::Keyword(keyword),
            None => TokenKind::Identifier(identifier),
        }
    }

    fn symbol(&mut self) -> Option<Symbol> {
        let mut chars = [0; 4];
        let mut count = 0;
        for (offset, slot) in chars.iter_mut().enumerate() {
            let Some(byte) = self.ascii(offset) else {
                break;
            };
            *slot = byte;
            count += 1;
        }
        for length in (1..=count).rev() {
            if let Some(symbol) = Symbol::from_ascii(&chars[..length]) {
                self.position += length;
                return Some(symbol);
            }
        }
        None
    }

    fn at_end(&self) -> bool {
        self.position == self.input.units.len()
    }

    fn point(&self, offset: usize) -> Option<(i32, usize)> {
        let position = self.position + offset;
        let &unit = self.input.units.get(position)?;
        if (0xd800..=0xdbff).contains(&unit)
            && let Some(&low @ 0xdc00..=0xdfff) = self.input.units.get(position + 1)
        {
            let point = (i32::from(unit - 0xd800) << 10) + i32::from(low - 0xdc00) + 0x10000;
            Some((point, 2))
        } else {
            Some((i32::from(unit), 1))
        }
    }

    fn ascii(&self, offset: usize) -> Option<u8> {
        let &unit = self.input.units.get(self.position + offset)?;
        u8::try_from(unit).ok().filter(u8::is_ascii)
    }

    fn starts_with(&self, text: &[u8]) -> bool {
        text.iter()
            .enumerate()
            .all(|(offset, &byte)| self.ascii(offset) == Some(byte))
    }

    fn report(&mut self, kind: DiagnosticKind, start: usize, end: usize) {
        self.diagnostics.push(Diagnostic {
            kind,
            span: self.input.span(start, end),
        });
    }
}

#[cfg(test)]
mod tests;
