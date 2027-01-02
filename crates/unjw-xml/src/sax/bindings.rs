//! fastxml checks namespace bindings before publishing a start event, but
//! does not apply ATTLIST defaults. Append missing declarations to the tag
//! and remember their count so Attributes2 can still report DTD order/flags.
use super::super::dom::{Defaults, valid_name};
use fastxml::event::XmlEvent;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    io,
};

pub(super) fn prefix(name: &str) -> Option<&str> {
    if name == "xmlns" {
        Some("")
    } else {
        name.strip_prefix("xmlns:")
    }
}

#[derive(Default)]
pub(super) struct Bindings {
    tags: HashMap<String, Vec<(String, String)>>,
    counts: RefCell<VecDeque<usize>>,
}

impl Bindings {
    pub(super) fn new(defaults: &Defaults) -> Option<Self> {
        let mut result = Self::default();
        for (tag, rules) in defaults.as_ref()?.iter() {
            for rule in rules {
                let (Some(p), Some(uri)) = (prefix(&rule.name), &rule.default) else {
                    continue;
                };
                if rule.name.as_ref() != "xmlns" && (!valid_name(p) || p.contains(':')) {
                    continue;
                }
                let escaped = uri
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('"', "&quot;")
                    .replace('\n', "&#10;")
                    .replace('\r', "&#13;")
                    .replace('\t', "&#9;");
                result.tags.entry(tag.clone()).or_default().push((
                    rule.name.to_string(),
                    format!(" {}=\"{escaped}\"", rule.name),
                ));
            }
        }
        (!result.tags.is_empty()).then_some(result)
    }

    pub(super) fn apply(&self, raw: &mut Vec<u8>) -> io::Result<()> {
        if matches!(raw.get(1), Some(b'!' | b'?' | b'/')) {
            return Ok(());
        }
        let end = raw.len() - if raw.ends_with(b"/>") { 2 } else { 1 };
        let text = std::str::from_utf8(&raw[1..end]).map_err(io::Error::other)?;
        let (tag, mut rest) = text.split_at(text.find(char::is_whitespace).unwrap_or(text.len()));
        let Some(rules) = self.tags.get(tag) else {
            return Ok(());
        };
        let mut present = std::collections::HashSet::new();
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Malformed XML attribute");
        while !rest.trim_start().is_empty() {
            let (name, value) = rest.trim_start().split_once('=').ok_or_else(invalid)?;
            let value = value.trim_start();
            let quote = value
                .chars()
                .next()
                .filter(|c| matches!(c, '\'' | '"'))
                .ok_or_else(invalid)?;
            rest = value[1..].split_once(quote).ok_or_else(invalid)?.1;
            present.insert(name.trim_end());
        }
        let mut extra = String::new();
        let mut count = 0;
        for (name, decl) in rules {
            if !present.contains(name.as_str()) {
                extra.push_str(decl);
                count += 1;
            }
        }
        if count != 0 {
            raw.splice(end..end, extra.bytes());
        }
        self.counts.borrow_mut().push_back(count);
        Ok(())
    }

    pub(super) fn count(&self, event: &XmlEvent) -> io::Result<usize> {
        if let XmlEvent::StartElement {
            name,
            prefix,
            namespace_decls,
            ..
        } = event
        {
            let tag = prefix
                .as_ref()
                .map_or_else(|| name.to_string(), |p| format!("{p}:{name}"));
            if self.tags.contains_key(&tag) {
                let count = self.counts.borrow_mut().pop_front().unwrap_or(0);
                if count > namespace_decls.len() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Missing DTD namespace binding",
                    ));
                }
                return Ok(count);
            }
        }
        Ok(0)
    }
}
