//! Immutable snapshots let guest clone() share state while keeping edits atomic.
//! Template expressions remain verbatim until expansion, including regex quantifiers.
use super::super::{Handle, crypto::strings, host_ref};
use super::*;
use unjw::wasm::archive_runtime::uri::rest::*;
use std::{collections::HashMap, fmt::Write};
use wasmtime::ExternRef;

#[derive(Default, Clone)]
struct Builder {
    scheme: Option<String>,
    user: Option<String>,
    host: Option<String>,
    port: Option<String>,
    path: String,
    query: Option<String>,
    fragment: Option<String>,
}

fn expression(text: &str) -> Option<usize> {
    let mut depth = 0;
    let mut escaped = false;
    for (i, b) in text.bytes().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        match b {
            b'\\' => escaped = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}
// Search outside path templates, where regular expressions may include any separator.
fn locate(text: &str, needle: u8) -> Option<usize> {
    let mut pos = 0;
    while pos < text.len() {
        let b = text.as_bytes()[pos];
        if b == needle {
            return Some(pos);
        }
        if b == b'{' {
            pos += expression(&text[pos..])?;
        } else {
            pos += 1;
        }
    }
    None
}
fn split(text: &str, sep: u8) -> (&str, Option<&str>) {
    locate(text, sep).map_or((text, None), |i| (&text[..i], Some(&text[i + 1..])))
}

// Match separators only in the last path segment. A regex inside a template
// can include both '/' and ';', neither one starts an actual URI component.
fn matrix_start(path: &str) -> usize {
    let mut last = 0;
    while let Some(index) = locate(&path[last..], b'/') {
        last += index + 1;
    }
    locate(&path[last..], b';').map_or(path.len(), |index| last + index)
}

fn encode(text: &str, component: i32, template: bool, encoded: bool) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if template && b == b'{' {
            let n = expression(&text[i..])?;
            let var = &text[i + 1..i + n - 1];
            if var.split(':').next()?.trim().is_empty() {
                return None;
            }
            out.push_str(&text[i..i + n]);
            i += n;
            continue;
        }
        if template && b == b'}' {
            return None;
        }
        if encoded
            && b == b'%'
            && bytes
                .get(i + 1..i + 3)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
        {
            out.push_str(&text[i..i + 3]);
            i += 3;
            continue;
        }
        let safe = b.is_ascii_alphanumeric()
            || b"-._~".contains(&b)
            || match component {
                SCHEME => b"+".contains(&b),
                HOST => b"[]:".contains(&b),
                USER => path_char(b) && !b"/@".contains(&b),
                SEGMENTS => path_char(b) && !b"/;".contains(&b),
                MATRIX_PARAM => path_char(b) && !b"/;=".contains(&b),
                QUERY_PARAM => b"!*'()".contains(&b),
                QUERY | FRAGMENT | SPECIFIC => broad(b),
                _ => path_char(b),
            };
        if safe {
            out.push(char::from(b));
        } else if b == b' ' && component == QUERY_PARAM {
            out.push('+');
        } else {
            write!(out, "%{b:02X}").unwrap();
        }
        i += 1;
    }
    Some(out)
}
fn literal(text: &str, component: i32) -> Option<String> {
    encode(text, component, true, true)
}

impl Builder {
    fn parse(&mut self, text: &str, specific: bool) -> Option<()> {
        let (base, fragment) = split(text, b'#');
        if let Some(fragment) = fragment {
            self.fragment = Some(literal(fragment, FRAGMENT)?);
        }
        let (base, query) = split(base, b'?');
        if let Some(query) = query {
            self.query = Some(literal(query, QUERY)?);
        } else if specific {
            self.query = None;
        }
        let mut rest = base;
        if specific {
            self.host = None;
            self.user = None;
            self.port = None;
        } else if let (scheme, Some(tail)) = split(base, b':')
            && !scheme.contains('/')
        {
            self.scheme = Some(scheme.to_owned());
            rest = tail;
        }
        if let Some(authority) = rest.strip_prefix("//") {
            let end = locate(authority, b'/').unwrap_or(authority.len());
            rest = &authority[end..];
            let (first, after) = split(&authority[..end], b'@');
            self.user = after.and_then(|_| literal(first, USER));
            let hostport = after.unwrap_or(first);
            let start = if hostport.starts_with('[') {
                hostport.find(']')? + 1
            } else {
                0
            };
            let end = locate(&hostport[start..], b':').map_or(hostport.len(), |i| i + start);
            self.host = Some(literal(&hostport[..end], HOST)?);
            self.port = hostport.get(end + 1..).map(str::to_owned);
        }
        if specific || !rest.is_empty() {
            self.path = literal(rest, PATH)?;
        }
        Some(())
    }

    fn append(&mut self, value: &str) {
        if value.is_empty() {
            return;
        }
        if !self.path.is_empty() && !self.path.ends_with('/') && !value.starts_with('/') {
            self.path.push('/');
        }
        let value = if self.path.ends_with('/') {
            value.strip_prefix('/').unwrap_or(value)
        } else {
            value
        };
        self.path.push_str(value);
    }

    fn params(&mut self, op: i32, args: &[Option<String>]) -> Option<()> {
        let query = matches!(op, QUERY_PARAM | REPLACE_QUERY_PARAM);
        let replace = matches!(op, REPLACE_QUERY_PARAM | REPLACE_MATRIX_PARAM);
        let kind = if query { QUERY_PARAM } else { MATRIX_PARAM };
        let sep = if query { '&' } else { ';' };
        let name = literal(args.first()?.as_deref()?, kind)?;
        let (base, params) = if query {
            ("", self.query.as_deref())
        } else {
            let split = matrix_start(&self.path);
            (&self.path[..split], self.path.get(split + 1..))
        };
        let mut entries = Vec::new();
        let mut old = params;
        while let Some(next) = old {
            let (entry, tail) = split(next, sep as u8);
            if !entry.is_empty() && !(replace && split(entry, b'=').0 == name) {
                entries.push(entry.to_owned());
            }
            old = tail;
        }
        if args.len() == 1 && !replace {
            entries.push(name.clone());
        }
        for value in &args[1..] {
            let val = literal(value.as_deref()?, kind)?;
            entries.push(format!("{name}={val}"));
        }
        let joined = entries.join(&sep.to_string());
        if query {
            self.query = (!joined.is_empty()).then_some(joined);
        } else {
            let mut path = base.to_owned();
            if !joined.is_empty() {
                path.push(';');
                path += &joined;
            }
            self.path = path;
        }
        Some(())
    }

    fn expand(&mut self, op: i32, args: &[Option<String>], flags: i32) -> Option<()> {
        let positional = op == BUILD;
        let mut values = HashMap::new();
        let mut next = args.iter();
        if !positional {
            if args.len() % 2 != 0 {
                return None;
            }
            for pair in args.chunks_exact(2) {
                values.insert(pair[0].as_deref()?.to_owned(), pair[1].as_deref()?);
            }
        }
        for (value, kind) in [
            (self.scheme.as_mut(), SCHEME),
            (self.user.as_mut(), USER),
            (self.host.as_mut(), HOST),
            (self.port.as_mut(), PORT),
            (Some(&mut self.path), PATH),
            (self.query.as_mut(), QUERY_PARAM),
            (self.fragment.as_mut(), FRAGMENT),
        ] {
            let Some(value) = value else { continue };
            let mut remaining = value.as_str();
            let mut out = String::new();
            while let Some(pos) = remaining.find('{') {
                out += &remaining[..pos];
                remaining = &remaining[pos..];
                let end = expression(remaining)?;
                let name = remaining[1..end - 1].split(':').next()?.trim();
                if positional && !values.contains_key(name) {
                    values.insert(name.to_owned(), next.next()?.as_deref()?);
                }
                if let Some(text) = values.get(name) {
                    let kind = if kind == PATH && flags & ALLOW_SLASH == 0 {
                        SEGMENTS
                    } else {
                        kind
                    };
                    out += &encode(text, kind, false, flags & ENCODED != 0)?;
                } else if op == RESOLVE {
                    out += &remaining[..end];
                } else {
                    return None;
                }
                remaining = &remaining[end..];
            }
            out += remaining;
            *value = out;
        }
        Some(())
    }

    fn apply(&mut self, op: i32, args: &[Option<String>], flags: i32) -> Option<()> {
        let first = args.first().and_then(Option::as_deref);
        let optional = |kind| match first {
            Some(s) => Some(Some(literal(s, kind)?)),
            None => Some(None),
        };
        match op {
            URI | SPECIFIC => self.parse(first?, op == SPECIFIC)?,
            SCHEME => {
                if let Some(s) = first
                    && !s.contains('{')
                    && (!s.starts_with(|c: char| c.is_ascii_alphabetic())
                        || !s
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b)))
                {
                    return None;
                }
                self.scheme = optional(SCHEME)?;
            }
            HOST => {
                if first == Some("") {
                    return None;
                }
                self.host = optional(HOST)?;
            }
            USER => self.user = optional(USER)?,
            PORT => {
                self.port = match flags {
                    -1 => None,
                    0.. => Some(flags.to_string()),
                    _ => return None,
                }
            }
            PATH | SEGMENTS => {
                if args.is_empty() && op == PATH {
                    return None;
                }
                for part in args {
                    self.append(&literal(part.as_deref()?, op)?);
                }
            }
            REPLACE_PATH => self.path = literal(first.unwrap_or(""), PATH)?,
            QUERY => self.query = optional(QUERY)?,
            MATRIX => {
                self.path.truncate(matrix_start(&self.path));
                if let Some(s) = first.filter(|s| !s.is_empty()) {
                    self.path.push(';');
                    self.path += &literal(s.trim_start_matches(';'), PATH)?;
                }
            }
            MATRIX_PARAM | REPLACE_MATRIX_PARAM | QUERY_PARAM | REPLACE_QUERY_PARAM => {
                self.params(op, args)?
            }
            FRAGMENT => self.fragment = optional(FRAGMENT)?,
            BUILD | MAP | RESOLVE => self.expand(op, args, flags)?,
            TEMPLATE => {}
            _ => return None,
        }
        Some(())
    }

    fn render(&self) -> String {
        let mut s = String::new();
        if let Some(scheme) = &self.scheme {
            s += scheme;
            s.push(':');
        }
        if let Some(host) = &self.host {
            s += "//";
            if let Some(user) = &self.user {
                s += user;
                s.push('@');
            }
            s += host;
            if let Some(port) = &self.port {
                s.push(':');
                s += port;
            }
            if !self.path.is_empty() && !self.path.starts_with('/') {
                s.push('/');
            }
        }
        s += &self.path;
        if let Some(query) = &self.query {
            s.push('?');
            s += query;
        }
        if let Some(fragment) = &self.fragment {
            s.push('#');
            s += fragment;
        }
        s
    }
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestUriTransform.name(),
        |mut caller: Caller<'_, T>,
         state: Option<Handle>,
         op: i32,
         args: GuestArray,
         flags: i32,
         template: GuestArray| {
            let mut builder = match state {
                Some(s) => host_ref::<Builder, _>(&caller, &s, "invalid URI builder")?.clone(),
                None => Builder::default(),
            };
            let values = strings(&mut caller, &args)?;
            if builder.apply(op, &values, flags).is_none() {
                return Ok((None, None, 1));
            }
            if matches!(op, BUILD | MAP | TEMPLATE) {
                let text = builder.render();
                if op != TEMPLATE && parse(&text).is_err() {
                    return Ok((None, None, 2));
                }
                return Ok((
                    None,
                    Some(char_array(&mut caller, &template, text.encode_utf16())?),
                    0,
                ));
            }
            Ok((Some(ExternRef::new(&mut caller, builder)?), None, 0))
        },
    )?;
    Ok(())
}
