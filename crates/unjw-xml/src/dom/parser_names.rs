//! fastxml checks XML 1.0 fourth-edition names. Pass fifth-edition names
//! through the same parser using distinct ASCII NCNames for each component.
//! Restore them before namespace resolution and DTD attribute lookup.
use super::{HashMap, valid_name};
use std::{borrow::Cow, collections::HashSet, sync::Arc};

#[derive(Default)]
pub(super) struct Names(HashMap<String, Arc<str>>);

impl Names {
    pub(super) fn original<'a>(&'a self, name: &'a str) -> &'a str {
        self.0.get(name).map_or(name, AsRef::as_ref)
    }

    pub(super) fn element(&self, name: &Arc<str>) -> Arc<str> {
        self.0.get(name.as_ref()).unwrap_or(name).clone()
    }

    pub(super) fn attribute(&self, name: &str) -> Arc<str> {
        match name.split_once(':') {
            Some((p, n)) if !self.0.is_empty() => {
                format!("{}:{}", self.original(p), self.original(n)).into()
            }
            _ => self.original(name).into(),
        }
    }

    pub(super) fn prepare<'a>(&mut self, input: &'a [u8]) -> Option<Cow<'a, [u8]>> {
        if input.is_ascii() {
            return Some(Cow::Borrowed(input));
        }
        let text = std::str::from_utf8(input).ok()?;
        let mut aliases = HashMap::new();
        let mut marker = String::new();
        let mut out = Vec::new();
        let mut copied = 0;
        let mut rest = input;
        let mut tag = Vec::new();
        while let Some(pos) = memchr::memchr(b'<', rest) {
            rest = &rest[pos..];
            let start = input.len() - rest.len();
            tag.clear();
            let dtd = rest.starts_with(b"<!DOCTYPE");
            if super::super::sax::markup(&mut rest, &mut tag, dtd).is_err() {
                break; // Leave malformed trailing markup for the parser.
            }
            if tag.is_ascii() || tag.starts_with(b"<!") || tag.starts_with(b"<?") {
                continue;
            }
            let mut quote = None;
            let mut begin = 1;
            for (i, &b) in tag.iter().enumerate().skip(1) {
                if let Some(q) = quote {
                    if q == b {
                        quote = None;
                        begin = i + 1;
                    }
                    continue;
                }
                if matches!(b, b'\'' | b'"') {
                    quote = Some(b);
                }
                if b.is_ascii_whitespace() || matches!(b, b':' | b'/' | b'=' | b'>') {
                    let part = &text[start + begin..start + i];
                    if !part.is_ascii() && valid_name(part) {
                        if marker.is_empty() {
                            let used: HashSet<_> = text
                                .split("_unjw")
                                .skip(1)
                                .filter_map(|s| s.split('_').next()?.parse::<usize>().ok())
                                .collect();
                            let id = (0..).find(|i| !used.contains(i))?;
                            marker = format!("_unjw{id}_");
                        }
                        let alias = aliases.entry(part).or_insert_with(|| {
                            let key = format!("{marker}{}", self.0.len());
                            self.0.insert(key.clone(), Arc::from(part));
                            key
                        });
                        out.extend_from_slice(&input[copied..start + begin]);
                        out.extend_from_slice(alias.as_bytes());
                        copied = start + i;
                    }
                    begin = i + 1;
                }
            }
        }
        if copied == 0 {
            return Some(Cow::Borrowed(input));
        }
        out.extend_from_slice(&input[copied..]);
        Some(Cow::Owned(out))
    }
}
