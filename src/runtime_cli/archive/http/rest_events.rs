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
    fn push(&mut self, bytes: &[u8], limit: usize) -> (Vec<Record>, bool) {
        let mut out = Vec::new();
        for &b in bytes {
            // Count wire bytes of non-empty lines including their terminators.
            // The blank separator itself is not part of either event.
            let split_crlf = std::mem::take(&mut self.cr) && b == b'\n';
            if !matches!(b, b'\r' | b'\n')
                || !self.line.is_empty()
                || (split_crlf && self.size != 0)
            {
                if self.size >= limit {
                    // Deliver preceding events even if the next one overflows
                    // in the same transport read.
                    *self = Self::default();
                    return (out, true);
                }
                self.size += 1;
            }
            if split_crlf {
                continue;
            }
            if b != b'\r' && b != b'\n' {
                self.line.push(b);
                continue;
            }
            self.cr = b == b'\r';
            let line = String::from_utf8_lossy(&self.line);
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
            self.line.clear();
        }
        (out, false)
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
