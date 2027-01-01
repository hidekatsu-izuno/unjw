//! Expand parsed entities at their use sites, before fastxml builds the tree.
//! Each replacement must be a balanced fragment in its own right.
use super::*;
use crate::runtime_cli::archive::structured::sax::{lexical, locations::Locations};

impl Subset<'_> {
    pub(super) fn remember(&mut self, mut declaration: &str) -> Option<()> {
        let name = word(&mut declaration)?;
        if self.general.contains_key(name) {
            return Some(());
        }
        let value = if declaration.starts_with(['\'', '"']) {
            let raw = quoted(&mut declaration)?;
            let mut text = String::new();
            let mut rest = raw;
            while let Some((prefix, reference)) = rest.split_once("&#") {
                text.push_str(prefix);
                let (digits, tail) = reference.split_once(';')?;
                text.push(character(digits).ok()?);
                rest = tail;
            }
            text.push_str(rest);
            Some(Parameter::Literal(Resource {
                ids: None,
                start: Cursor::default(),
                text: Arc::from(text),
                base: self.base.clone(),
            }))
        } else {
            let public = match word(&mut declaration)? {
                "PUBLIC" => Some(quoted(&mut declaration)?.to_owned()),
                "SYSTEM" => None,
                _ => return None,
            };
            let system = quoted(&mut declaration)?.to_owned();
            if declaration.is_empty() {
                Some(Parameter::External(Request {
                    name: name.to_owned(),
                    base: self.base.clone(),
                    public,
                    system,
                }))
            } else if word(&mut declaration)? == "NDATA" {
                None
            } else {
                return None;
            }
        };
        self.general.insert(name.to_owned(), value);
        Some(())
    }

    pub(super) fn content(
        &mut self,
        tail: &str,
        origin: Option<(&mut Original, Cursor)>,
        reference_target: Option<&str>,
    ) -> Option<Option<String>> {
        if reference_target.is_none() && origin.is_none()
            && !self
                .general
                .values()
                .any(|v| matches!(v, Some(Parameter::External(_))))
        {
            return Some(None);
        }
        let mut out = String::with_capacity(tail.len());
        let (map, start) = match origin {
            Some((map, at)) => (Some(map), at),
            None => (None, Cursor::default()),
        };
        self.fragment(tail, &mut out, map, start, None, reference_target)?;
        Some(Some(out))
    }

    fn fragment(
        &mut self,
        mut raw: &str,
        out: &mut String,
        mut original: Option<&mut Original>,
        mut cursor: Cursor,
        ids: Option<Ids>,
        reference_target: Option<&str>,
    ) -> Option<()> {
        let mut depth = 0usize;
        while let Some(pos) = raw.find(['<', '&']) {
            if original.is_some() {
                cursor.advance(&raw.as_bytes()[..pos]);
            }
            out.push_str(&raw[..pos]);
            raw = &raw[pos..];
            if let Some(rest) = raw.strip_prefix('&') {
                let (name, tail) = rest.split_once(';')?;
                if original.is_some() {
                    cursor.advance(&raw.as_bytes()[..name.len() + 2]);
                }
                if primitive(name) {
                    out.push_str(&raw[..name.len() + 2]);
                } else {
                    if depth == 0 && self.active.is_empty() {
                        return None;
                    }
                    if let Some(target) = reference_target {
                        // Preserve parsed entities without resolving an external resource.
                        self.general.get(name)?.as_ref()?;
                        if !valid_name(name) {
                            return None;
                        }
                        out.push_str("<?");
                        out.push_str(target);
                        out.push(' ');
                        out.push_str(name);
                        out.push_str("?>");
                        raw = tail;
                        continue;
                    }
                    let resolve = self.resolver.take()?;
                    let replacement = self.enter(name, resolve)?;
                    self.resolver = Some(resolve);
                    let child = original
                        .as_ref()
                        .map(|_| replacement.ids.unwrap_or_else(|| Arc::new([None, None])));
                    self.fragment(
                        &replacement.text,
                        out,
                        original.as_deref_mut(),
                        replacement.start,
                        child,
                        None,
                    )?;
                    self.active.pop();
                }
                raw = tail;
                continue;
            }
            let end = self.markup(raw, &mut depth)?;
            if let Some(map) = original.as_mut() {
                cursor.advance(&raw.as_bytes()[..end]);
                map.tag(&raw[..end], (cursor.at.line, cursor.at.column), &ids);
            }
            out.push_str(&raw[..end]);
            raw = &raw[end..];
        }
        out.push_str(raw);
        (depth == 0).then_some(())
    }

    fn enter(&mut self, name: &str, resolve: &mut Resolve<'_>) -> Option<Resource> {
        if !valid_name(name)
            || self.active.len() >= MAX_DEPTH
            || self.active.iter().any(|n| n == name)
            || self.references >= MAX_REFERENCES
        {
            return None;
        }
        self.references += 1;
        let replacement = match self.general.get(name)?.as_ref()? {
            Parameter::External(request) => resolve(request)?,
            Parameter::Literal(resource) => resource.clone(),
        };
        self.bytes = self.bytes.checked_add(replacement.text.len())?;
        if self.bytes > MAX_BYTES {
            return None;
        }
        self.active.push(name.to_owned());
        Some(replacement)
    }

    fn markup(&self, raw: &str, depth: &mut usize) -> Option<usize> {
        let end = if let Some(comment) = raw.strip_prefix("<!--") {
            4 + comment.find("-->")? + 3
        } else if let Some(data) = raw.strip_prefix("<![CDATA[") {
            9 + data.find("]]>")? + 3
        } else if let Some(pi) = raw.strip_prefix("<?") {
            2 + pi.find("?>")? + 2
        } else {
            if raw.starts_with("<!") {
                return None;
            }
            let end = delimiter(raw, b">")?;
            if raw.starts_with("</") {
                *depth = depth.checked_sub(1)?;
            } else if !raw[..end].ends_with('/') {
                *depth += 1;
            }
            // An external entity is forbidden inside an attribute value.
            for part in raw[..end].split('&').skip(1) {
                let name = part.split_once(';')?.0;
                if matches!(
                    self.general.get(name),
                    Some(Some(Parameter::External(_)) | None)
                ) {
                    return None;
                }
            }
            end + 1
        };
        Some(end)
    }
}

fn primitive(name: &str) -> bool {
    name.starts_with('#') || matches!(name, "amp" | "quot" | "apos" | "lt" | "gt")
}

// A SAX reader must publish the parent's events before resolving its child.
// Keep only each active replacement and the position at which to resume it.
struct Frame {
    text: Arc<str>,
    offset: usize,
    cursor: Cursor,
    depth: usize,
}

#[derive(Default)]
pub(in super::super) struct Stream {
    frames: Vec<Frame>,
    next: Option<String>,
}

impl Stream {
    pub(in super::super) fn chunk(
        &mut self,
        table: &mut Subset<'_>,
        raw: Option<&str>,
        resolve: &mut Resolve<'_>,
        lexical: Option<bool>,
        skip_external: bool,
        locations: &mut Locations,
    ) -> Option<(String, bool)> {
        let mut out = String::new();
        let deferred = self.next.take();
        let name = match raw {
            Some(text) => text.strip_prefix('&')?.strip_suffix(';')?,
            None => deferred.as_deref()?,
        };
        if primitive(name) {
            if lexical.is_some() && !name.starts_with('#') {
                locations.predefined(locations.main.at);
            }
            Self::primitive(&mut out, name, lexical);
            return Some((out, false));
        }
        if skip_external && matches!(table.general.get(name)?, Some(Parameter::External(_))) {
            // Preserve event order without entering the resolver or reading the resource.
            return Some((format!("<?unjw-sax !{name}?>"), false));
        }
        let resource = table.enter(name, resolve)?;
        self.frames.push(Frame {
            text: resource.text,
            offset: 0,
            cursor: resource.start,
            depth: 0,
        });
        if lexical.is_some() {
            locations.entities.push_back(Cursor::default().at);
            out.push_str(&format!("<?unjw-sax +{name}?>"));
        }

        // Only the non-lexical stream coalesces text across entity boundaries.
        // A lexical endEntity must follow all replacement characters.
        let mut pending = 0;
        while let Some(frame) = self.frames.last_mut() {
            let rest = &frame.text[frame.offset..];
            if let Some(pos) = rest.find(['<', '&']) {
                pending = 0;
                out.push_str(&rest[..pos]);
                frame.cursor.advance(rest[..pos].as_bytes());
                let token = &rest[pos..];
                if let Some(reference) = token.strip_prefix('&') {
                    let name = reference.split_once(';')?.0;
                    frame.offset += pos + name.len() + 2;
                    frame.cursor.advance(&token.as_bytes()[..name.len() + 2]);
                    if primitive(name) {
                        if lexical.is_some() && !name.starts_with('#') {
                            locations.predefined(frame.cursor.at);
                        }
                        Self::primitive(&mut out, name, lexical);
                    } else {
                        self.next = Some(name.to_owned());
                        out.push_str(lexical::SEPARATOR);
                        return Some((out, true));
                    }
                } else {
                    let end = table.markup(token, &mut frame.depth)?;
                    frame.cursor.advance(&token.as_bytes()[..end]);
                    locations.tag(&token.as_bytes()[..end], frame.cursor.at);
                    if token.starts_with(lexical::PREFIX) {
                        out.push_str(lexical::PREFIX);
                        out.push('-');
                        out.push_str(&token[lexical::PREFIX.len()..end]);
                    } else {
                        out.push_str(&token[..end]);
                    }
                    frame.offset += pos + end;
                }
                continue;
            }
            if frame.depth != 0 {
                return None;
            }
            out.push_str(rest);
            if lexical.is_none() && !rest.is_empty() {
                pending = if pending == 0 { rest.len() } else { 0 };
            }
            let name = table.active.pop()?;
            if lexical.is_some() {
                frame.cursor.advance(rest.as_bytes());
                locations.entities.push_back(frame.cursor.at);
                out.push_str(&format!("<?unjw-sax -{name}?>"));
            } else if pending == 0 {
                out.push_str(lexical::SEPARATOR);
            }
            self.frames.pop();
        }
        Some((out, false))
    }

    fn primitive(out: &mut String, name: &str, lexical: Option<bool>) {
        if let Some(legacy) = lexical {
            lexical::reference(out, name, legacy);
        } else {
            out.push('&');
            out.push_str(name);
            out.push(';');
            out.push_str(lexical::SEPARATOR);
        }
    }
}
