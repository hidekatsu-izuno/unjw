//! Adapt a resolver-backed DTD for the streaming SAX event parser.
use super::super::dom::{Defaults, SaxResolver};
use super::*;
use std::io::{BufRead, Read};

#[allow(clippy::too_many_arguments)]
pub(super) fn parse<T: 'static>(
    caller: Caller<'_, T>,
    context: Rooted<StructRef>,
    read: Option<Func>,
    event: Option<Func>,
    scratch: GuestArray,
    chars: GuestArray,
    text: Rooted<StructRef>,
    items: GuestArray,
    encoding: Option<GuestArray>,
    flags: i32,
    resolver: GuestRef,
    entity_context: Rooted<StructRef>,
    resolve: Option<Func>,
    bytes: GuestArray,
    base: Option<GuestArray>,
) -> Result<GuestRef> {
    let entity = SaxResolver {
        resolver,
        context: entity_context,
        resolve,
        bytes,
        base,
    };
    parse_input(
        caller,
        context,
        read,
        event,
        scratch,
        chars,
        text,
        items,
        encoding,
        flags,
        Some(entity),
    )
}

// Look only at the prolog. Replay every byte, including comments and PIs,
// and stop at the first ordinary element without reading the document body.
pub(in super::super) fn doctype(input: &mut impl BufRead, prefix: &mut Vec<u8>) -> io::Result<Option<usize>> {
    prolog(input, prefix, false)
}

pub(super) fn prolog(
    input: &mut impl BufRead,
    prefix: &mut Vec<u8>,
    need_root: bool,
) -> io::Result<Option<usize>> {
    let mut head = input.fill_buf()?.trim_ascii_start();
    if head.starts_with(b"<?xml")
        && let Some(stop) = head.windows(2).position(|s| s == b"?>")
    {
        head = head[stop + 2..].trim_ascii_start();
    }
    if !need_root && matches!(head, [b'<', b'a'..=b'z' | b'A'..=b'Z' | b'_', ..]) {
        return Ok(None);
    }
    loop {
        if input.read_until(b'<', prefix)? == 0 || !prefix.ends_with(b"<") {
            return Ok(None);
        }
        let mut next = [0u8; 1];
        input.read_exact(&mut next)?;
        prefix.push(next[0]);
        let close: &[u8] = match next[0] {
            b'?' => b"?>",
            b'!' => {
                input.read_exact(&mut next)?;
                prefix.push(next[0]);
                if next[0] == b'D' {
                    let start = prefix.len() - 3;
                    markup(input, prefix, true)?;
                    return Ok(Some(start));
                }
                if next[0] != b'-' {
                    return Ok(None);
                }
                b"-->"
            }
            _ => return Ok(None),
        };
        loop {
            if input.read_until(b'>', prefix)? == 0 {
                return Ok(None);
            }
            if prefix.ends_with(close) {
                break;
            }
        }
    }
}

// prolog has consumed '<' and the first byte of the root name. Preserve
// the remaining bytes for replay, even if the name crosses buffer boundaries.
pub(super) fn root(input: &mut impl BufRead, prefix: &mut Vec<u8>) -> io::Result<Option<String>> {
    if !matches!(prefix.as_slice(), [.., b'<', _]) {
        return Ok(None);
    }
    let start = prefix.len() - 1;
    loop {
        let buf = input.fill_buf()?;
        if buf.is_empty() {
            return Ok(None);
        }
        let len = buf.iter().take_while(|c| !c.is_ascii_whitespace() && !matches!(**c, b'/' | b'>')).count();
        let done = len < buf.len();
        prefix.extend_from_slice(&buf[..len]);
        input.consume(len);
        if done {
            return Ok(std::str::from_utf8(&prefix[start..]).ok()
                .filter(|name| super::super::dom::valid_name(name)).map(str::to_owned));
        }
    }
}

pub(super) fn attributes(
    event: &fastxml::event::XmlEvent,
    injected: usize,
    defaults: &Defaults,
) -> validation::Event {
    use fastxml::event::XmlEvent;
    if let Some(defaults) = defaults
        && let XmlEvent::StartElement {
            name,
            prefix,
            attributes,
            namespace_decls,
            ..
        } = event
    {
        let name = prefix
            .as_ref()
            .map_or_else(|| name.to_string(), |p| format!("{p}:{name}"));
        if let Some(rules) = defaults.get(&name) {
            let mut values = Vec::new();
            let mut declared = Vec::new();
            for rule in rules {
                let key = rule.name.as_ref();
                declared.push((key.to_owned(), rule.kind));
                if let Some(value) = &rule.default
                    && !attributes.iter().any(|(a, _)| a == key)
                    && !namespace_decls[..namespace_decls.len() - injected]
                        .iter()
                        .any(|ns| bindings::prefix(key) == Some(ns.prefix()))
                {
                    values.push((key.to_owned(), value.to_string()));
                }
            }
            return validation::Event::Attributes(values, declared);
        }
    }
    validation::Event::Unchanged
}

// Stop on the unquoted end of the tag or DTD. Comments, CDATA and
// processing instructions are opaque to entity expansion.
pub(in super::super) fn markup(input: &mut impl BufRead, out: &mut Vec<u8>, dtd: bool) -> io::Result<()> {
    let mut quote = 0;
    let mut subset = false;
    let mut close: Option<&[u8]> = None;
    loop {
        let mut b = [0];
        input.read_exact(&mut b)?;
        let ch = b[0];
        out.push(ch);
        if let Some(end) = close {
            if ch == b'>' && out.ends_with(end) {
                if !dtd {
                    return Ok(());
                }
                close = None;
            }
        } else if quote != 0 {
            if quote == ch {
                quote = 0;
            }
        } else if out.ends_with(b"<!--") {
            close = Some(b"-->");
        } else if out.ends_with(b"<?") {
            close = Some(b"?>");
        } else if out.ends_with(b"<![CDATA[") {
            close = Some(b"]]>");
        } else if matches!(ch, 39 | 34) {
            quote = ch;
        } else if dtd && ch == b'[' {
            subset = true;
        } else if dtd && ch == b']' {
            subset = false;
        } else if ch == b'>' && !subset {
            return Ok(());
        }
    }
}

type Replace<'a> = dyn FnMut(Option<&str>) -> io::Result<(String, bool)> + 'a;
pub(super) struct Body<'a, R> {
    input: R,
    replace: Option<&'a mut Replace<'a>>,
    bindings: Option<&'a bindings::Bindings>,
    pending: io::Cursor<Vec<u8>>,
    locations: Option<&'a RefCell<locations::Locations>>,
    resume: bool,
    depth: usize,
    separated: bool,
}

impl<'a, R> Body<'a, R> {
    pub(super) fn new(
        input: R,
        replace: Option<&'a mut Replace<'a>>,
        bindings: Option<&'a bindings::Bindings>,
        locations: Option<&'a RefCell<locations::Locations>>,
    ) -> Self {
        Self {
            input,
            replace,
            bindings,
            pending: io::Cursor::default(),
            locations,
            resume: false,
            depth: 0,
            separated: false,
        }
    }
}

impl<R: BufRead> Read for Body<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        loop {
            let n = self.pending.read(out)?;
            if n != 0 {
                return Ok(n);
            }
            if self.resume {
                let (text, more) = self.replace.as_mut().unwrap()(None)?;
                self.resume = more;
                self.pending = io::Cursor::new(text.into_bytes());
                continue;
            }
            let buf = self.input.fill_buf()?;
            if buf.is_empty() {
                return Ok(0);
            }
            let n = buf
                .iter()
                .take(out.len())
                .take_while(|&&b| b != b'<' && (b != b'&' || self.replace.is_none()))
                .count();
            if n > 0 {
                if let Some(map) = self.locations {
                    map.borrow_mut().main.advance(&buf[..n]);
                }
                out[..n].copy_from_slice(&buf[..n]);
                self.input.consume(n);
                return Ok(n);
            }
            let ch = buf[0];
            // Let fastxml flush preceding character data before a resolver
            // can invoke Java. A callback failure must stop the read here.
            if ch == b'&' && self.depth != 0 && !self.separated {
                self.pending = io::Cursor::new(lexical::SEPARATOR.as_bytes().to_vec());
                self.separated = true;
                continue;
            }
            self.separated = false;
            self.input.consume(1);
            self.pending.set_position(0);
            let raw = self.pending.get_mut();
            raw.clear();
            raw.push(ch);
            if ch == b'<' {
                markup(&mut self.input, raw, false)?;
                if let Some(map) = self.locations {
                    let mut map = map.borrow_mut();
                    map.main.advance(raw);
                    let at = map.main.at;
                    map.tag(raw, at);
                }
                if self.replace.is_some() {
                    match raw[1] {
                        b'?' if self.depth != 0 && raw.starts_with(lexical::PREFIX.as_bytes()) => {
                            raw.insert(lexical::PREFIX.len(), b'-')
                        }
                        b'?' | b'!' => (),
                        b'/' => self.depth = self.depth.saturating_sub(1),
                        _ if !raw.ends_with(b"/>") => self.depth += 1,
                        _ => (),
                    }
                }
                if let Some(bindings) = self.bindings {
                    bindings.apply(raw)?;
                }
            } else {
                self.input.read_until(b';', raw)?;
                if let Some(map) = self.locations {
                    map.borrow_mut().main.advance(raw);
                }
                let text = std::str::from_utf8(raw).map_err(io::Error::other)?;
                let (chunk, more) = self.replace.as_mut().unwrap()(Some(text))?;
                self.resume = more;
                *raw = chunk.into_bytes();
            }
        }
    }
}

pub(super) fn extract<T, U: 'static>(
    bridge: &mut Bridge<'_, U>,
    value: Result<super::super::dom::Expansion<T>>,
) -> io::Result<T> {
    use super::super::dom::Expansion;
    match value {
        Ok(Expansion::Value(data)) => Ok(data),
        Ok(Expansion::Invalid) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid XML entity",
        )),
        Ok(Expansion::Exception(e)) => {
            bridge.failure = Some(Failure::Java(e));
            Err(io::Error::other("SAX resolver failed"))
        }
        Err(error) => {
            bridge.failure = Some(Failure::Host(error));
            Err(io::Error::other("SAX resolver failed"))
        }
    }
}
