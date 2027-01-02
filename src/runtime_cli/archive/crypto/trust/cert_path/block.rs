//! Determines the extent of one certificate block without reading past it.

use unjw_crypto::base64;

use unjw::wasm::archive_runtime::crypto::certificate_block as status;

enum State {
    Start,
    Tag,
    Length(u8),
    LengthBytes { left: u8, size: usize },
    Content(usize),
    Pem,
    End,
}

pub(super) struct Block {
    state: State,
    bytes: Vec<u8>,
    open_sequences: usize,
    pem_label: Option<Vec<u8>>,
    line: Vec<u8>,
}

impl Block {
    pub(super) fn new() -> Self {
        Self {
            state: State::Start,
            bytes: Vec::new(),
            open_sequences: 0,
            pem_label: None,
            line: Vec::new(),
        }
    }

    pub(super) fn feed(&mut self, input: &[u8]) -> i32 {
        let Some(&byte) = input.first() else {
            return self.eof();
        };
        self.state = match self.state {
            State::Start if byte != 0x30 => {
                self.line.push(byte);
                State::Pem
            }
            State::Start | State::Tag => {
                if byte & 0x1f == 0x1f {
                    return status::MULTI_OCTET_TAG;
                }
                self.bytes.push(byte);
                State::Length(byte)
            }
            State::Length(tag) => {
                self.bytes.push(byte);
                match byte {
                    0x80 if tag & 0x20 == 0 => return status::INDEFINITE_PRIMITIVE,
                    0x80 => {
                        self.open_sequences += 1;
                        State::Tag
                    }
                    0 if tag == 0 && self.open_sequences != 0 => {
                        self.open_sequences -= 1;
                        self.next_tag()
                    }
                    0 => self.next_tag(),
                    1..=127 => State::Content(usize::from(byte)),
                    0x81..=0x84 => State::LengthBytes {
                        left: byte - 0x80,
                        size: 0,
                    },
                    _ => return status::LENGTH_TOO_LARGE,
                }
            }
            State::LengthBytes { left, size } => {
                self.bytes.push(byte);
                let size = (size << 8) | usize::from(byte);
                match left {
                    1 if size > i32::MAX as usize => return status::LENGTH_TOO_LARGE,
                    1 if size == 0 => self.next_tag(),
                    1 => State::Content(size),
                    _ => State::LengthBytes {
                        left: left - 1,
                        size,
                    },
                }
            }
            State::Content(left) => {
                let Some(left) = left.checked_sub(input.len()) else {
                    return status::INCOMPLETE_CONTENT;
                };
                self.bytes.extend_from_slice(input);
                if left == 0 {
                    self.next_tag()
                } else {
                    State::Content(left)
                }
            }
            State::Pem if byte == b'\n' => match self.end_line() {
                Ok(true) => State::End,
                Ok(false) => State::Pem,
                Err(error) => return error,
            },
            State::Pem => {
                self.line.push(byte);
                State::Pem
            }
            State::End => State::End,
        };
        match self.state {
            State::End => 0,
            State::Content(left) => left.min(status::BUFFER_SIZE as usize) as i32,
            _ => 1,
        }
    }

    pub(super) fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes)
    }

    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn next_tag(&self) -> State {
        if self.open_sequences == 0 {
            State::End
        } else {
            State::Tag
        }
    }

    fn eof(&mut self) -> i32 {
        match self.state {
            State::Start => status::EMPTY,
            State::Tag => status::MISSING_TAG,
            State::Length(_) => status::MISSING_LENGTH,
            State::LengthBytes { .. } => status::INCOMPLETE_LENGTH,
            State::Content(_) => status::INCOMPLETE_CONTENT,
            State::Pem => match self.end_line() {
                Ok(true) => 0,
                Ok(false) => status::EMPTY,
                Err(error) => error,
            },
            State::End => 0,
        }
    }

    fn end_line(&mut self) -> Result<bool, i32> {
        let line = self.line.strip_suffix(b"\r").unwrap_or(&self.line);
        let result = match &self.pem_label {
            None => {
                self.pem_label = line
                    .strip_prefix(b"-----BEGIN ")
                    .and_then(|label| label.strip_suffix(b"-----"))
                    .map(<[u8]>::to_vec);
                false
            }
            Some(expected) => {
                if let Some(label) = line.strip_prefix(b"-----END ") {
                    if label.strip_suffix(b"-----") != Some(expected.as_slice()) {
                        return Err(status::PEM);
                    }
                    let input = std::str::from_utf8(&self.bytes).map_err(|_| status::PEM)?;
                    self.bytes = base64::decode_block(input).map_err(|_| status::PEM)?;
                    true
                } else {
                    self.bytes
                        .extend(line.iter().filter(|byte| !byte.is_ascii_whitespace()));
                    false
                }
            }
        };
        self.line.clear();
        Ok(result)
    }
}
