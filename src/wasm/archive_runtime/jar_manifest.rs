//! Byte-level parsing and folding for java.util.jar.Manifest.

use super::charset_decoder::decode_utf8_with_replacement as utf8;
use crate::java::manifest::physical_lines;

/// JarFile only searches overlays when the effective feature exceeds 8,
/// but the search itself includes versions/8. Names are looked up using
/// canonical decimal spelling, so e.g. "08" cannot supply that overlay.
pub const BASE_FEATURE: i32 = 8;

pub fn overlay_feature(number: &str) -> Option<i32> {
    if !matches!(number.as_bytes().first(), Some(b'1'..=b'9')) {
        return None;
    }
    number.parse::<i32>().ok().filter(|&n| n >= BASE_FEATURE)
}

/// The last JarFileLookup argument normally carries the JDK release.
/// A nested Spring Boot JarFile uses its own rules on every JDK.
pub const BOOT_NESTED_LOOKUP: i32 = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VersionedDirectories {
    All,
    WithFiles,
    None,
}

impl VersionedDirectories {
    pub fn for_loader(release: u32, boot_nested: bool) -> Self {
        match release {
            _ if boot_nested => Self::WithFiles,
            0..=11 => Self::All,
            12..=24 => Self::WithFiles,
            _ => Self::None,
        }
    }
}

/// Central-directory positions used by JarFile and the deployment index.
#[derive(Default)]
pub struct ManifestIndex {
    legacy: Option<usize>,
    last: Option<(u64, usize)>,
}

impl ManifestIndex {
    pub const PATH: &[u8] = b"META-INF/MANIFEST.MF";

    pub fn observe(&mut self, name: &[u8], index: usize, offset: u64) {
        if name.eq_ignore_ascii_case(Self::PATH) {
            // Older JarFile looks up the standard spelling before falling back
            // to the first matching name. ZIP lookup returns its last copy.
            if self.legacy.is_none() || name == Self::PATH {
                self.legacy = Some(index);
            }
            // The ZIP index collapses duplicate names at their first slot.
            // Compare physical positions to retain central-directory order.
            self.last = self.last.max(Some((offset, index)));
        }
    }

    pub fn selected(&self, release: u16) -> Option<usize> {
        if release < 17 {
            self.legacy
        } else {
            self.last.map(|(_, index)| index)
        }
    }
}

pub const END: i32 = 0;
pub const ATTRIBUTE: i32 = 1;
pub const SECTION: i32 = 2;
pub const INVALID: i32 = 3;
pub const NEED_INPUT: i32 = 4;
pub const VERSION_LINE: i32 = 1;
pub const LEGACY_FOLD: i32 = 2;

#[derive(Debug)]
pub enum Record {
    Attribute(String, String),
    Section(String),
    Invalid(String),
    NeedInput,
    End,
}

enum Pending {
    Attribute(String, Vec<u8>),
    Section(Vec<u8>),
}

impl Pending {
    fn value(&mut self) -> &mut Vec<u8> {
        match self {
            Self::Attribute(_, value) | Self::Section(value) => value,
        }
    }
}

pub struct Parser {
    target: u16,
    input: Vec<u8>,
    cursor: usize,
    line: usize,
    pending: Option<Pending>,
    next_section: bool,
    eof: bool,
    terminated: bool,
}

impl Parser {
    pub fn new(target: u16) -> Self {
        Self {
            target,
            input: Vec::new(),
            cursor: 0,
            line: 0,
            pending: None,
            next_section: false,
            eof: false,
            terminated: false,
        }
    }

    pub fn push(&mut self, bytes: &[u8], eof: bool) {
        self.input.drain(..self.cursor);
        self.cursor = 0;
        self.input.extend_from_slice(bytes);
        self.eof = eof;
    }

    pub fn record(&mut self) -> Record {
        if self.terminated {
            return Record::End;
        }
        loop {
            let available = &self.input[self.cursor..];
            if (self.eof || !available.is_empty())
                && !available.starts_with(b" ")
                && let Some(header) = self.pending.take()
            {
                return self.commit(header);
            }
            let next = if self.target == 8 {
                legacy_line(available)
            } else {
                physical_lines(available).next()
            };
            let Some((line, terminator)) = next else {
                return if self.eof {
                    Record::End
                } else {
                    Record::NeedInput
                };
            };
            let consumed = line.len() + terminator;
            if line.len() >= 512 || self.target == 8 && consumed > 512 {
                self.line += 1;
                return self.fail("line too long");
            }
            if terminator == 0 {
                return if self.eof {
                    Record::End
                } else {
                    Record::NeedInput
                };
            }
            if consumed == available.len() && available.last() == Some(&b'\r') && !self.eof {
                return Record::NeedInput;
            }
            self.cursor += consumed;
            self.line += 1;
            if line.is_empty() {
                self.next_section = true;
                continue;
            }
            if let Some(suffix) = line.strip_prefix(b" ") {
                if let Some(previous) = self.pending.as_mut() {
                    previous.value().extend_from_slice(suffix);
                } else {
                    return self.fail(if self.next_section {
                        "invalid manifest format"
                    } else {
                        "misplaced continuation line"
                    });
                }
                continue;
            }
            let Some((name, value)) = header(line) else {
                return self.fail(if self.next_section {
                    "invalid manifest format"
                } else {
                    "invalid header field"
                });
            };
            if self.next_section {
                if !name.eq_ignore_ascii_case(b"name") {
                    return self.fail("invalid manifest format");
                }
                self.pending = Some(Pending::Section(value.to_vec()));
                self.next_section = false;
            } else {
                let name = if self.target < 17 {
                    name.iter().copied().map(char::from).collect()
                } else {
                    utf8(name)
                };
                self.pending = Some(Pending::Attribute(name, value.to_vec()));
            }
        }
    }

    fn commit(&mut self, pending: Pending) -> Record {
        match pending {
            Pending::Attribute(name, value) => {
                if !valid_name(&name) {
                    self.fail(&format!("invalid header field name: {name}"))
                } else {
                    Record::Attribute(name, utf8(&value))
                }
            }
            Pending::Section(name) => Record::Section(utf8(&name)),
        }
    }

    fn fail(&mut self, reason: &str) -> Record {
        self.terminated = true;
        Record::Invalid(if self.target >= 17 {
            format!("{reason} (line {})", self.line)
        } else {
            reason.to_owned()
        })
    }
}

fn legacy_line(bytes: &[u8]) -> Option<(&[u8], usize)> {
    if bytes.is_empty() {
        return None;
    }
    let Some(newline) = bytes.iter().position(|&byte| byte == b'\n') else {
        return Some((bytes, 0));
    };
    let line = &bytes[..newline];
    Some(match line.strip_suffix(b"\r") {
        Some(line) => (line, 2),
        None => (line, 1),
    })
}

fn header(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let colon = line.iter().position(|&byte| byte == b':')?;
    let value = line[colon + 1..].strip_prefix(b" ")?;
    Some((&line[..colon], value))
}

fn valid_name(name: &str) -> bool {
    (1..=70).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub fn fold(name: &[u16], value: &[u16], version: bool, legacy: bool) -> Vec<u8> {
    let mut header = utf16(name);
    header.extend_from_slice(b": ");
    header.extend_from_slice(&utf16(value));
    let width = if legacy { 70 } else { 72 };
    if (version || header.len() <= width) && !header.iter().any(|b| matches!(b, b'\r' | b'\n')) {
        header.extend_from_slice(b"\r\n");
        return header;
    }

    // A physical blank line ends a manifest section. Encode each embedded
    // newline as a continuation, including empty lines and trailing breaks.
    // Count the leading space against the byte limit of the next line.
    let mut output = Vec::with_capacity(header.len() + 2);
    let mut column = 0;
    let mut bytes = header.into_iter().peekable();
    while let Some(byte) = bytes.next() {
        let newline = matches!(byte, b'\r' | b'\n');
        if newline || (!version && column == width) {
            output.extend_from_slice(b"\r\n ");
            column = 1;
            if newline {
                if byte == b'\r' {
                    bytes.next_if_eq(&b'\n');
                }
                continue;
            }
        }
        output.push(byte);
        column += 1;
    }
    output.extend_from_slice(b"\r\n");
    output
}

fn utf16(value: &[u16]) -> Vec<u8> {
    let mut output = Vec::with_capacity(value.len());
    for decoded in char::decode_utf16(value.iter().copied()) {
        let mut chunk = [0; 4];
        output.extend_from_slice(decoded.unwrap_or('?').encode_utf8(&mut chunk).as_bytes());
    }
    output
}
