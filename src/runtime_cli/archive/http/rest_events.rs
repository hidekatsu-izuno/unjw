//! Parse the SSE wire format incrementally. Keep partial UTF-8 sequences
//! until a line break, including CRLF pairs split across transport reads.
use super::{
    GuestArray, array, array_field,
    cookie_value::{Object, new_string},
    structure,
};
use crate::runtime_cli::{
    archive::{Handle, host_ref},
    http_io::GuestBytes,
};
use std::sync::{Arc, Mutex};
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, ExternRef, Linker, Result, Val};

#[derive(Default)]
struct Parser {
    line: Vec<u8>,
    cr: bool,
    started: bool,
    size: usize,
    id: Option<String>,
    name: Option<String>,
    comment: Option<String>,
    data: Option<String>,
    retry: Option<i64>,
}

type Record = [Option<String>; 5];

fn append(dest: &mut Option<String>, value: &str) {
    if let Some(s) = dest {
        s.push('\n');
        s.push_str(value);
    } else {
        *dest = Some(value.to_owned());
    }
}

impl Parser {
    fn push(&mut self, mut bytes: &[u8], limit: usize) -> (Vec<Record>, bool) {
        let mut out = Vec::new();
        while !bytes.is_empty() {
            // A CR has already completed the line. Count its optional LF
            // only for non-empty lines, even across two transport reads.
            if std::mem::take(&mut self.cr) && bytes[0] == b'\n' {
                if self.size != 0 {
                    if self.size >= limit {
                        *self = Self::default();
                        return (out, true);
                    }
                    self.size += 1;
                }
                bytes = &bytes[1..];
                continue;
            }
            let end = memchr::memchr2(b'\r', b'\n', bytes);
            let len = end.unwrap_or(bytes.len());
            let terminator = end.is_some() && (len != 0 || !self.line.is_empty());
            let count = len + usize::from(terminator);
            if count > limit.saturating_sub(self.size) {
                *self = Self::default();
                return (out, true);
            }
            self.size += count;
            if end.is_none() {
                self.line.extend_from_slice(bytes);
                break;
            }
            self.cr = bytes[len] == b'\r';
            if self.line.is_empty() {
                // Decode complete lines directly from the guest read buffer.
                self.consume(&bytes[..len], &mut out);
            } else {
                let mut pending = std::mem::take(&mut self.line);
                pending.extend_from_slice(&bytes[..len]);
                self.consume(&pending, &mut out);
                // Keep at most one ordinary read buffer between events.
                if pending.capacity() <= 8192 {
                    pending.clear();
                    self.line = pending;
                }
            }
            bytes = &bytes[len + 1..];
        }
        (out, false)
    }

    fn consume(&mut self, bytes: &[u8], out: &mut Vec<Record>) {
        let line = String::from_utf8_lossy(bytes);
        let line = if std::mem::replace(&mut self.started, true) {
            &*line
        } else {
            line.strip_prefix('\u{feff}').unwrap_or(&line)
        };
        if line.is_empty() {
            self.size = 0;
            if self.data.is_some() || self.id.is_some() || self.retry.is_some() {
                out.push([
                    self.id.take(),
                    self.name.take(),
                    self.comment.take(),
                    self.data.take(),
                    self.retry.take().map(|n| n.to_string()),
                ]);
            }
            self.name = None;
            self.comment = None;
        } else {
            let (key, val) = line.split_once(':').unwrap_or((line, ""));
            let val = val.strip_prefix(' ').unwrap_or(val);
            match key {
                "" => append(&mut self.comment, val),
                "event" => self.name = Some(val.to_owned()),
                "id" if !val.contains('\0') => self.id = Some(val.to_owned()),
                "data" => append(&mut self.data, val),
                "retry" if !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit()) => {
                    if let Ok(delay) = val.parse() {
                        self.retry = Some(delay);
                    }
                }
                _ => {}
            }
        }
    }
}

type State = Arc<Mutex<Parser>>;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestRetry.name(),
        |mut caller: Caller<'_, T>, value: Object| -> Result<i64> {
            let Some(header) = super::cookie_value::read_string(&mut caller, Some(value))? else {
                return Ok(-1);
            };
            let s = header.trim();
            if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
                return Ok(s
                    .parse::<i64>()
                    .ok()
                    .and_then(|n| n.checked_mul(1000))
                    .unwrap_or(-1));
            }
            Ok(httpdate::parse_http_date(s)
                .ok()
                .map(|t| {
                    t.duration_since(std::time::SystemTime::now())
                        .unwrap_or_default()
                        .as_millis() as i64
                })
                .unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestEvents.name(),
        |mut caller: Caller<'_, T>,
         state: Option<Handle>,
         bytes: GuestArray,
         n: i32,
         limit: i32,
         source: Object,
         items: GuestArray|
         -> Result<(Handle, GuestArray, i32)> {
            let handle = match state {
                Some(h) => h,
                None => ExternRef::new(&mut caller, State::default())?,
            };
            let parser = host_ref::<State, _>(&caller, &handle, "invalid SSE parser")?.clone();
            let data = GuestBytes::new(&caller, &bytes, 0, n)?;
            let (records, exceeded) = data.with_range(&mut caller, 0, data.len(), |slice| {
                parser
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(slice, limit.max(0) as usize)
            })?;
            if records.is_empty() && items.len(&caller)? == 0 {
                return Ok((handle, items, i32::from(exceeded)));
            }
            let chars = array_field(&mut caller, &source, 0)?;
            let mut result = Vec::with_capacity(records.len() * 5);
            for field in records.into_iter().flatten() {
                result.push(match field {
                    None => Val::AnyRef(None),
                    Some(s) => structure(new_string(&mut caller, &source, &chars, &s)?),
                });
            }
            Ok((
                handle,
                array(&mut caller, &items, &result)?,
                i32::from(exceeded),
            ))
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_utf8_survive_every_split() {
        let body = "\u{feff}: hello\r\nid:42\revent: msg\nretry: 15\r\ndata:東京🚀\r\ndata:two\n\ndata:\r\r".as_bytes();
        let expected = [
            [
                Some("42".into()),
                Some("msg".into()),
                Some("hello".into()),
                Some("東京🚀\ntwo".into()),
                Some("15".into()),
            ],
            [None, None, None, Some(String::new()), None],
        ];
        for split in 0..=body.len() {
            let mut parser = Parser::default();
            let mut actual = Vec::new();
            for chunk in [&body[..split], &[], &body[split..]] {
                let (records, overflow) = parser.push(chunk, body.len());
                assert!(!overflow);
                actual.extend(records);
            }
            assert_eq!(actual.as_slice(), &expected, "split {split}");
        }
    }

    #[test]
    fn crlf_counts_only_for_content_lines() {
        let body = b"data:a\r\n\r\ndata:bb\r\n\r\n";
        for split in 0..=body.len() {
            let mut parser = Parser::default();
            let mut actual = Vec::new();
            let mut overflow = false;
            for chunk in [&body[..split], &body[split..]] {
                let (records, exceeded) = parser.push(chunk, 8);
                actual.extend(records);
                if exceeded {
                    overflow = true;
                    break;
                }
            }
            assert!(overflow, "split {split}");
            assert_eq!(actual.len(), 1);
            assert_eq!(actual[0][3].as_deref(), Some("a"));
        }
    }

    #[test]
    fn complete_lines_do_not_fill_scratch_and_oversize_scratch_is_released() {
        let mut parser = Parser::default();
        let (records, overflow) = parser.push(b"data:one\n\n", 9);
        assert!(!overflow);
        assert_eq!(records.len(), 1);
        assert_eq!(parser.line.capacity(), 0);
        for chunk in [b"data:".as_slice(), &[b'x'; 8192], &[b'y'; 8192]] {
            let (records, overflow) = parser.push(chunk, 20000);
            assert!(!overflow && records.is_empty());
        }
        let (records, overflow) = parser.push(b"\n\ndata:z\n\n", 20000);
        assert!(!overflow);
        assert_eq!(records[0][3].as_ref().unwrap().len(), 16384);
        assert_eq!(records[1][3].as_deref(), Some("z"));
        assert!(parser.line.capacity() <= 8192);
    }
}
