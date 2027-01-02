//! Streaming output keeps only open elements and their namespace bindings.
//! The guest writes each returned chunk after the state lock has been released.
use unjw_host_wasmtime::MutexExt;
use super::*;
use abi::output::*;
use std::fmt::Write as _;

#[derive(Default)]
struct Writer {
    stack: Vec<(String, usize)>,
    bindings: Vec<(String, String)>,
    pending: bool,
    empty: bool,
    repair: bool,
}

fn escape(out: &mut String, s: &str, attribute: bool) {
    for ch in s.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' if attribute => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
}

fn qualified(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}:{name}")
    }
}

impl Writer {
    fn pop(&mut self) -> Option<String> {
        let (name, len) = self.stack.pop()?;
        self.bindings.truncate(len);
        Some(name)
    }
    fn finish(&mut self, out: &mut String) {
        if self.pending {
            if self.empty {
                out.push('/');
                self.pop();
            }
            out.push('>');
            self.pending = false;
        }
    }
    fn prefix(&self, uri: &str) -> Option<&str> {
        if uri == "http://www.w3.org/XML/1998/namespace" {
            return Some("xml");
        }
        self.bindings
            .iter()
            .enumerate()
            .rev()
            .find(|(i, (p, v))| v == uri && !self.bindings[*i + 1..].iter().any(|(k, _)| k == p))
            .map(|(_, (p, _))| p.as_str())
    }
    fn declare(&mut self, out: &mut String, p: &str, uri: &str) {
        out.push_str(" xmlns");
        if !p.is_empty() {
            out.push(':');
            out.push_str(p);
        }
        out.push_str("=\"");
        escape(out, uri, true);
        out.push('"');
        self.bindings.push((p.to_owned(), uri.to_owned()));
    }
    fn write(&mut self, op: i32, args: [Option<String>; 4]) -> Option<String> {
        let [p, u, n, v] = args.each_ref().map(|s| s.as_deref());
        let mut out = String::new();
        if !matches!(op, ATTR | NS | BIND | PREFIX) {
            self.finish(&mut out);
        }
        match op {
            START | EMPTY | ATTR => {
                let attr = op == ATTR;
                if attr && !self.pending {
                    return None;
                }
                let uri = u.unwrap_or("");
                let prefix = match (p, u) {
                    (Some(p), _) => p,
                    (_, Some(uri)) if !uri.is_empty() => {
                        self.prefix(uri).or(self.repair.then_some(""))?
                    }
                    _ => "",
                }
                .to_owned();
                let name = qualified(&prefix, n?);
                if attr {
                    out.push(' ');
                    out.push_str(&name);
                    out.push_str("=\"");
                    escape(&mut out, v?, true);
                    out.push('"');
                } else {
                    out.push('<');
                    out.push_str(&name);
                    self.stack.push((name, self.bindings.len()));
                    self.pending = true;
                    self.empty = op == EMPTY;
                }
                if !uri.is_empty() && self.prefix(uri) != Some(prefix.as_str()) {
                    if self.repair {
                        self.declare(&mut out, &prefix, uri);
                    } else {
                        self.bindings.push((prefix, uri.to_string()));
                    }
                }
            }
            NS if self.pending => self.declare(&mut out, p.unwrap_or(""), u?),
            BIND => self
                .bindings
                .push((p.unwrap_or("").to_owned(), u?.to_owned())),
            PREFIX => return self.prefix(u?).map(str::to_owned),
            END | END_DOC => {
                if op == END && self.stack.is_empty() {
                    return None;
                }
                while let Some(name) = self.pop() {
                    out.push_str("</");
                    out.push_str(&name);
                    out.push('>');
                    if op == END {
                        break;
                    }
                }
            }
            DOC => {
                out.push_str("<?xml version=\"");
                out.push_str(n.unwrap_or("1.0"));
                out.push('"');
                if let Some(enc) = v {
                    out.push_str(" encoding=\"");
                    out.push_str(enc);
                    out.push('"');
                } else if n.is_none() {
                    out.push(' ');
                }
                out.push_str("?>");
            }
            TEXT => escape(&mut out, v?, false),
            RAW => out.push_str(v?),
            CDATA => write!(out, "<![CDATA[{}]]>", v?).ok()?,
            COMMENT => write!(out, "<!--{}-->", v.unwrap_or("")).ok()?,
            ENTITY => write!(out, "&{};", v?).ok()?,
            PI => {
                out.push_str("<?");
                out.push_str(n?);
                if let Some(data) = v {
                    out.push(' ');
                    out.push_str(data);
                }
                out.push_str("?>");
            }
            _ => return None,
        }
        Some(out)
    }
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::StaxOutput.name(),
        |mut caller: Caller<'_, T>, repair: i32| {
            ExternRef::new(
                &mut caller,
                Mutex::new(Writer {
                    repair: repair != 0,
                    ..Writer::default()
                }),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StaxWrite.name(),
        |mut caller: Caller<'_, T>,
         state: Handle,
         op: i32,
         p: Option<GuestArray>,
         u: Option<GuestArray>,
         n: Option<GuestArray>,
         v: Option<GuestArray>,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            let mut read = |a: Option<GuestArray>| a.map(|a| string(&mut caller, &a)).transpose();
            let args = [read(p)?, read(u)?, read(n)?, read(v)?];
            let result = data::<Mutex<Writer>, _>(&caller, &state)?
                .lock_unpoisoned()
                .write(op, args);
            result
                .map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}
