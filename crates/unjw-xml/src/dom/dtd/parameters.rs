//! Resolve parameter entities in declaration order. External resources can
//! only be supplied by the application's resolver, never by host I/O.
mod content;
use super::super::super::{
    dtd_values::character,
    sax::locations::Cursor,
    validation::locations::{Ids, Original},
};
use super::{delimiter, quoted, valid_name, word};
pub(super) use content::Stream;
use std::{collections::HashMap, sync::Arc};

const MAX_DEPTH: usize = 64;
const MAX_REFERENCES: usize = 64_000;
const MAX_BYTES: usize = 16 * 1024 * 1024;

pub(in super::super) struct Request {
    pub name: String,
    pub base: Option<Arc<str>>,
    pub public: Option<String>,
    pub system: String,
}

#[derive(Clone)]
pub(in super::super) struct Resource {
    pub text: Arc<str>,
    pub ids: Option<Ids>,
    pub start: Cursor,
    pub base: Option<Arc<str>>,
}

enum Parameter {
    Literal(Resource),
    External(Request),
}

pub(in super::super) type Resolve<'a> = dyn FnMut(&Request) -> Option<Resource> + 'a;

pub(super) type Notify<'a> = dyn FnMut(bool, &str) -> Option<()> + 'a;

#[derive(Default)]
pub(super) struct Subset<'a> {
    general: HashMap<String, Option<Parameter>>,
    parameters: HashMap<String, Parameter>,
    base: Option<Arc<str>>,
    resolver: Option<&'a mut Resolve<'a>>,
    active: Vec<String>,
    bytes: usize,
    references: usize,
    output: String,
    notify: Option<&'a mut Notify<'a>>,
}

pub(super) fn declarations(internal: Option<&str>, external: Option<&str>) -> Option<String> {
    let mut subset = Subset::default();
    if let Some(text) = internal {
        subset.read(text, false, 0)?;
    }
    if let Some(text) = external {
        subset.read(text.trim_start_matches('\u{feff}'), true, 0)?;
    }
    Some(subset.output)
}

pub(super) fn resolved<'a>(
    doctype: &super::Declaration,
    base: Option<Arc<str>>,
    resolver: &'a mut Resolve<'a>,
    tail: &str,
    origin: Option<(&mut Original, Cursor)>,
    reference_target: Option<&str>,
) -> Option<(String, Option<String>)> {
    let mut subset = load(doctype, base, resolver, None, None)?;
    let content = subset.content(tail, origin, reference_target)?;
    Some((subset.output, content))
}

pub(super) fn load<'a>(
    doctype: &super::Declaration,
    base: Option<Arc<str>>,
    resolver: &'a mut Resolve<'a>,
    notify: Option<&'a mut Notify<'a>>,
    mut supplied: Option<Resource>,
) -> Option<Subset<'a>> {
    let mut subset = Subset {
        base: base.clone(),
        notify,
        resolver: Some(resolver),
        ..Subset::default()
    };
    if let Some(text) = &doctype.subset {
        subset.read(text, false, 0)?;
    }
    if let Some(system) = &doctype.system {
        let request = Request {
            name: "[dtd]".into(),
            base,
            public: doctype.public.clone(),
            system: system.clone(),
        };
        supplied = Some((subset.resolver.as_mut()?)(&request)?);
    }
    if let Some(resource) = supplied {
        subset.base = resource.base;
        if let Some(notify) = &mut subset.notify {
            notify(true, "[dtd]")?;
        }
        subset.read(&resource.text, true, 0)?;
        if let Some(notify) = &mut subset.notify {
            notify(false, "[dtd]")?;
        }
    }
    Some(subset)
}

impl Subset<'_> {
    pub(super) fn detach(self) -> (String, Subset<'static>) {
        (
            self.output,
            Subset {
                general: self.general,
                bytes: self.bytes,
                references: self.references,
                ..Subset::default()
            },
        )
    }
}

impl Subset<'_> {
    fn reference(&mut self, text: &mut &str) -> Option<(Resource, bool)> {
        let (name, tail) = text.strip_prefix('%')?.split_once(';')?;
        self.references += 1;
        if self.references > MAX_REFERENCES || self.active.iter().any(|current| current == name) {
            return None;
        }
        let (value, external) = match self.parameters.get(name)? {
            Parameter::Literal(value) => (value.clone(), false),
            Parameter::External(request) => ((self.resolver.as_mut()?)(request)?, true),
        };
        self.bytes = self.bytes.checked_add(value.text.len())?;
        if self.bytes > MAX_BYTES {
            return None;
        }
        *text = tail;
        Some((value, external))
    }

    fn read(&mut self, mut text: &str, external: bool, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        let mut included = 0usize;
        loop {
            text = text.trim_start();
            if text.is_empty() {
                return (included == 0).then_some(());
            }
            if let Some(comment) = text.strip_prefix("<!--") {
                text = comment.split_once("-->")?.1;
            } else if let Some(pi) = text.strip_prefix("<?") {
                text = pi.split_once("?>")?.1;
            } else if text.starts_with('%') {
                let name = text[1..].split_once(';')?.0;
                let (replacement, loaded) = self.reference(&mut text)?;
                let previous = std::mem::replace(&mut self.base, replacement.base);
                self.active.push(name.to_owned());
                if let Some(notify) = &mut self.notify {
                    notify(true, &format!("%{name}"))?;
                }
                self.read(&replacement.text, external || loaded, depth + 1)?;
                if let Some(notify) = &mut self.notify {
                    notify(false, &format!("%{name}"))?;
                }
                self.active.pop();
                self.base = previous;
            } else if let Some(section) = text.strip_prefix("<![") {
                if !external {
                    return None;
                }
                let (condition, body) = section.split_once('[')?;
                match self.tokens(condition, true, depth)?.trim() {
                    "INCLUDE" => {
                        included += 1;
                        text = body;
                    }
                    "IGNORE" => text = skip_ignored(body)?,
                    _ => return None,
                }
            } else if let Some(rest) = text.strip_prefix("]]>") {
                included = included.checked_sub(1)?;
                text = rest;
            } else {
                let body = text.strip_prefix("<!")?;
                let end = delimiter(body, b"<[]>")?;
                if body.as_bytes()[end] != b'>' {
                    return None;
                }
                self.declaration(&body[..end], external, depth)?;
                text = &body[end + 1..];
            }
        }
    }

    fn declaration(&mut self, mut body: &str, external: bool, depth: usize) -> Option<()> {
        let kind = word(&mut body)?;
        if !matches!(kind, "ELEMENT" | "ATTLIST" | "ENTITY" | "NOTATION") {
            return None;
        }
        if kind == "ENTITY" && body.starts_with('%') && body[1..].starts_with(char::is_whitespace) {
            word(&mut body)?;
            let name = word(&mut body)?;
            if !valid_name(name) {
                return None;
            }
            let value = if body.starts_with(['\'', '"']) {
                let raw = quoted(&mut body)?;
                if !body.is_empty() {
                    return None;
                }
                Parameter::Literal(Resource {
                    ids: None,
                    start: Cursor::default(),
                    text: Arc::from(self.entity_value(raw, external, true)?),
                    base: self.base.clone(),
                })
            } else {
                let public = match word(&mut body)? {
                    "PUBLIC" => Some(quoted(&mut body)?.to_owned()),
                    "SYSTEM" => None,
                    _ => return None,
                };
                let system = quoted(&mut body)?.to_owned();
                if !body.is_empty() {
                    return None;
                }
                Parameter::External(Request {
                    name: format!("%{name}"),
                    public,
                    system,
                    base: self.base.clone(),
                })
            };
            self.parameters.entry(name.into()).or_insert(value);
            return Some(());
        }
        let mut expanded = self.tokens(body, external, depth)?;
        if kind == "ENTITY" {
            let mut declaration = expanded.as_str();
            let name = word(&mut declaration)?;
            if declaration.starts_with(['\'', '"']) && declaration.contains('%') {
                let quote = declaration.chars().next()?;
                let value = self.entity_value(quoted(&mut declaration)?, external, false)?;
                if !declaration.is_empty() {
                    return None;
                }
                let escape = if quote == '"' { "&#34;" } else { "&#39;" };
                expanded = format!("{name} {quote}{}{quote}", value.replace(quote, escape));
            }
        }
        // Only complete declarations can enter the internal subset. In
        // particular a replacement must not close it or start another tag.
        let checked = format!("{expanded}>");
        if delimiter(&checked, b"<[]>")? != expanded.len() {
            return None;
        }
        if kind == "ENTITY" && self.resolver.is_some() {
            self.remember(&expanded)?;
        }
        self.output.push_str("\n<!");
        self.output.push_str(kind);
        self.output.push(' ');
        self.output.push_str(&checked);
        Some(())
    }

    // XML adds spaces around parameter entities in markup. Quoted attribute
    // defaults and external identifiers do not recognize parameter references.
    fn tokens(&mut self, mut raw: &str, external: bool, depth: usize) -> Option<String> {
        if depth > MAX_DEPTH {
            return None;
        }
        let mut out = String::new();
        while let Some(pos) = raw.find(['%', '\'', '"']) {
            out.push_str(&raw[..pos]);
            raw = &raw[pos..];
            if raw.starts_with('%') {
                if !external {
                    return None;
                }
                let name = raw[1..].split_once(';')?.0;
                let (value, _) = self.reference(&mut raw)?;
                self.active.push(name.to_owned());
                out.push(' ');
                out.push_str(&self.tokens(&value.text, true, depth + 1)?);
                self.active.pop();
                out.push(' ');
            } else {
                let end = raw[1..].find(raw.chars().next()?)? + 2;
                out.push_str(&raw[..end]);
                raw = &raw[end..];
            }
        }
        out.push_str(raw);
        Some(out)
    }

    // Inside an entity value replacement text is inserted without padding.
    // Numeric references in a parameter entity are resolved on declaration.
    fn entity_value(&mut self, mut raw: &str, external: bool, parameter: bool) -> Option<String> {
        let mut out = String::new();
        while let Some(pos) = raw.find(['%', '&']) {
            out.push_str(&raw[..pos]);
            raw = &raw[pos..];
            if raw.starts_with('%') {
                if !external {
                    return None;
                }
                out.push_str(&self.reference(&mut raw)?.0.text);
            } else if parameter && raw.starts_with("&#") {
                let (digits, tail) = raw[2..].split_once(';')?;
                out.push(character(digits).ok()?);
                raw = tail;
            } else {
                out.push('&');
                raw = &raw[1..];
            }
        }
        out.push_str(raw);
        Some(out)
    }
}

// Ignored text is not XML markup. Even unmatched quotes, comments and
// undefined references are inert, but nested section delimiters still count.
fn skip_ignored(text: &str) -> Option<&str> {
    let mut depth = 1usize;
    let mut pos = 0;
    while let Some(bytes) = text.as_bytes().get(pos..pos + 3) {
        match bytes {
            b"<![" => {
                depth += 1;
                pos += 3;
            }
            b"]]>" => {
                depth -= 1;
                pos += 3;
                if depth == 0 {
                    return Some(&text[pos..]);
                }
            }
            _ => pos += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_are_shared_across_subsets_even_for_empty_replacements() {
        let mut subset = Subset::default();
        subset
            .read("<!ENTITY % empty ''><!ENTITY % space ' '>", false, 0)
            .unwrap();
        subset.references = MAX_REFERENCES - 1;
        assert!(subset.read("%empty;", true, 0).is_some());
        assert!(subset.read("%empty;", true, 0).is_none());
        subset.references = 0;
        subset.bytes = MAX_BYTES - 1;
        assert!(subset.read("%space;", true, 0).is_some());
        assert!(subset.read("%space;", true, 0).is_none());
    }

    #[test]
    fn local_references_cannot_escape_the_subset_or_load_external_data() {
        for dtd in [
            "<!ENTITY % close ']><r/>'>%close;",
            "<!ENTITY % close ']><r/>'><!ATTLIST r %close;>",
            "<!ENTITY % file SYSTEM 'urn:unavailable'>%file;",
            "<!ENTITY % loop '&#37;loop;'>%loop;",
            "<!ENTITY % loop '&#37;loop;'><!ATTLIST r %loop;>",
        ] {
            assert!(declarations(None, Some(dtd)).is_none(), "{dtd}");
        }
    }

    #[test]
    fn internal_references_must_be_between_declarations() {
        let internal = "<!ENTITY % attrs \"name CDATA 'ok'\">";
        assert!(declarations(Some(internal), Some("<!ATTLIST r %attrs;>")).is_some());
        let invalid = format!("{internal}<!ATTLIST r %attrs;>");
        assert!(declarations(Some(&invalid), None).is_none());
        assert!(declarations(Some("<![INCLUDE[ ]]>"), None).is_none());
    }
}
