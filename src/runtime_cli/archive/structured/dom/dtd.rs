//! fastxml consumes the prolog without emitting DTD events. Only application
//! resolvers supply external subsets. No system identifier is fetched here.
mod external;
pub(in crate::runtime_cli::archive::structured) use external::{
    Entities as SaxEntities, Expansion, SaxResolver,
};
mod parameters;
use super::super::dtd_values::Entities;
use super::*;
use std::borrow::Cow;
use std::io;

#[derive(Clone)]
pub(in super::super) struct AttributeRule {
    pub(in super::super) name: Arc<str>,
    pub(in super::super) kind: &'static str,
    pub(in super::super) default: Option<Arc<str>>,
}

pub(in super::super) type AttributeLists = HashMap<String, Vec<AttributeRule>>;

pub(in super::super) type Defaults = Option<Arc<AttributeLists>>;

pub(in super::super) fn defaults(bytes: &[u8]) -> Defaults {
    parse(bytes, false)
        .ok()
        .flatten()
        .map(|(dt, _)| dt.attributes)
}

impl AttributeRule {
    pub(in super::super) fn parse<'a>(
        input: &mut &'a str,
        entities: &mut Entities,
    ) -> io::Result<(Self, &'a str, Option<&'a str>)> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid DTD attribute declaration",
            )
        };
        let name = Arc::from(word(input).ok_or_else(invalid)?);
        let mut choices = None;
        let mut enumeration = |input: &mut &'a str| -> io::Result<()> {
            let (list, rest) = input
                .strip_prefix('(')
                .and_then(|s| s.split_once(')'))
                .ok_or_else(invalid)?;
            choices = Some(list);
            *input = rest.trim_start();
            Ok(())
        };
        let kind = if input.starts_with('(') {
            enumeration(input)?;
            "NMTOKEN"
        } else {
            match word(input).ok_or_else(invalid)? {
                "CDATA" => "CDATA",
                "ID" => "ID",
                "IDREF" => "IDREF",
                "IDREFS" => "IDREFS",
                "NMTOKEN" => "NMTOKEN",
                "NMTOKENS" => "NMTOKENS",
                "ENTITY" => "ENTITY",
                "ENTITIES" => "ENTITIES",
                "NOTATION" => {
                    enumeration(input)?;
                    "NOTATION"
                }
                _ => return Err(invalid()),
            }
        };
        let mode = input.split_whitespace().next().unwrap_or("");
        let default = if input.starts_with("#REQUIRED") || input.starts_with("#IMPLIED") {
            word(input).ok_or_else(invalid)?;
            None
        } else {
            let value = input.strip_prefix("#FIXED").unwrap_or(input);
            let (literal, rest) = entities.attribute_literal(value)?;
            *input = rest.trim_start();
            Some(Arc::from(normalize(kind, literal)))
        };
        Ok((
            Self {
                name,
                kind,
                default,
            },
            mode,
            choices,
        ))
    }
}

pub(in super::super) fn normalize(kind: &str, mut text: String) -> String {
    if kind != "CDATA" && text.contains(' ') {
        let mut space = true;
        text.retain(|c| {
            let keep = c != ' ' || !space;
            space = c == ' ';
            keep
        });
        if space {
            text.pop();
        }
    }
    text
}

#[derive(Default, Clone)]
pub(super) struct Declaration {
    pub(super) kind: i32,
    pub(super) name: String,
    pub(super) public: Option<String>,
    pub(super) system: Option<String>,
    pub(super) notation: Option<String>,
    pub(super) subset: Option<String>,
    pub(super) attached: bool,
    declarations: Vec<Declaration>,
    pub(super) attributes: Arc<AttributeLists>,
    pub(super) element_only: std::collections::HashSet<String>,
    ids: HashMap<usize, Id>,
}

impl Declaration {
    pub(super) fn new(kind: i32, name: String) -> Self {
        Self {
            kind,
            name,
            ..Self::default()
        }
    }
    pub(super) fn copy(&self) -> Self {
        let mut copy = self.clone();
        copy.ids.clear();
        copy
    }
    pub(super) fn field(&self, op: i32) -> Option<&str> {
        match op {
            doc::DTD_PUBLIC => self.public.as_deref(),
            doc::DTD_SYSTEM => self.system.as_deref(),
            doc::DTD_SUBSET => self.subset.as_deref(),
            doc::DTD_NOTATION => self.notation.as_deref(),
            _ => None,
        }
    }
    pub(super) fn count(&self, kind: i32) -> i32 {
        self.declarations
            .iter()
            .filter(|item| item.kind == kind)
            .count() as i32
    }
    fn identifiers(&mut self, mut rest: &str) -> Option<()> {
        let token = word(&mut rest)?;
        if token == "PUBLIC" {
            self.public = Some(quoted(&mut rest)?.to_owned());
        }
        if matches!(token, "PUBLIC" | "SYSTEM") {
            self.system = quoted(&mut rest).map(str::to_owned);
        }
        if word(&mut rest) == Some("NDATA") {
            self.notation = word(&mut rest).map(str::to_owned);
        }
        Some(())
    }
    fn read_subset(&mut self, input: &str) -> io::Result<()> {
        self.visit_subset(input, |_, _| Ok(()))
    }

    fn visit_subset(
        &mut self,
        mut input: &str,
        mut send: impl FnMut(i32, &[String]) -> io::Result<()>,
    ) -> io::Result<()> {
        use unjw::wasm::archive_runtime::sax as abi;
        let mut entities = Entities::default();
        while !input.is_empty() {
            input = input.trim_start();
            if let Some(comment) = input.strip_prefix("<!--") {
                let Some((_, next)) = comment.split_once("-->") else {
                    break;
                };
                input = next;
                continue;
            }
            let Some(end) = delimiter(input, b">") else {
                break;
            };
            let mut declaration = &input[..end];
            input = &input[end + 1..];
            let kind = match word(&mut declaration) {
                Some("<!ELEMENT") => {
                    if let Some(name) = word(&mut declaration) {
                        if declaration.starts_with('(') && !declaration.contains("#PCDATA") {
                            self.element_only.insert(name.to_owned());
                        }
                        let model = declaration.split_ascii_whitespace().collect();
                        send(abi::ELEMENT_DECL, &[name.into(), model])?;
                    }
                    continue;
                }
                Some("<!ATTLIST") => {
                    let Some(element) = word(&mut declaration) else {
                        continue;
                    };
                    let rules = Arc::make_mut(&mut self.attributes)
                        .entry(element.to_owned())
                        .or_default();
                    while !declaration.is_empty() {
                        let (rule, mode, choices) = AttributeRule::parse(&mut declaration, &mut entities)?;
                        if !rules.iter().any(|old| old.name == rule.name) {
                            let kind = match choices {
                                Some(values) => {
                                    let prefix = if rule.kind == "NOTATION" { "NOTATION " } else { "" };
                                    format!("{prefix}({})", values.split_ascii_whitespace().collect::<String>())
                                }
                                None => rule.kind.to_owned(),
                            };
                            let mode = if mode.starts_with('#') { mode } else { "" };
                            send(abi::ATTRIBUTE_DECL, &[
                                element.into(), rule.name.to_string(), kind, mode.into(),
                                rule.default.as_deref().unwrap_or_default().into(),
                            ])?;
                            rules.push(rule);
                        }
                    }
                    continue;
                }
                Some("<!ENTITY") => doc::XML_ENTITY,
                Some("<!NOTATION") => doc::XML_NOTATION,
                _ => continue,
            };
            let Some(name) = word(&mut declaration) else {
                continue;
            };
            if name == "%" {
                continue;
            }
            if kind == doc::XML_ENTITY {
                entities.declare(name, declaration)?;
            }
            let mut item = Declaration::new(kind, name.into());
            let _ = item.identifiers(declaration);
            if kind == doc::XML_ENTITY && let Some(value) = entities.replacement(name) {
                send(abi::INTERNAL_ENTITY_DECL, &[name.into(), value.into()])?;
            } else {
                let mut values = vec![name.into(), item.public.clone().unwrap_or_default(),
                                      item.system.clone().unwrap_or_default()];
                let event = if kind == doc::XML_NOTATION {
                    abi::NOTATION_DECL
                } else if let Some(notation) = &item.notation {
                    values.push(notation.clone());
                    abi::UNPARSED_ENTITY_DECL
                } else {
                    abi::EXTERNAL_ENTITY_DECL
                };
                send(event, &values)?;
            }
            self.declarations.push(item);
        }
        self.declarations
            .sort_by(|a, b| (a.kind, &a.name).cmp(&(b.kind, &b.name)));
        self.declarations
            .dedup_by(|a, b| a.kind == b.kind && a.name == b.name);
        Ok(())
    }
}

impl Tree {
    pub(super) fn declaration(
        &mut self,
        id: Id,
        kind: i32,
        name: Option<&str>,
        index: i32,
    ) -> Option<Id> {
        let Kind::Dtd(dt) = &self.nodes[id].kind else {
            return None;
        };
        let mut candidates = dt
            .declarations
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == kind);
        let (key, item) = if let Some(name) = name {
            candidates.find(|(_, item)| item.name == name)?
        } else {
            candidates.nth(usize::try_from(index).ok()?)?
        };
        if let Some(&existing) = dt.ids.get(&key) {
            return Some(existing);
        }
        let item = item.clone();
        let new = self.add(Kind::Dtd(Box::new(item)));
        if let Kind::Dtd(dt) = &mut self.nodes[id].kind {
            dt.ids.insert(key, new);
        }
        Some(new)
    }
}

fn word<'a>(s: &mut &'a str) -> Option<&'a str> {
    *s = s.trim_start();
    if s.is_empty() {
        return None;
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    let (token, rest) = s.split_at(end);
    *s = rest.trim_start();
    Some(token)
}
fn quoted<'a>(s: &mut &'a str) -> Option<&'a str> {
    let quote = s.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (value, rest) = s[1..].split_once(quote)?;
    *s = rest.trim_start();
    Some(value)
}
fn delimiter(s: &str, delimiters: &[u8]) -> Option<usize> {
    let mut pos = 0;
    while let Some(&ch) = s.as_bytes().get(pos) {
        if delimiters.contains(&ch) {
            return Some(pos);
        }
        if matches!(ch, b'\'' | b'"') {
            pos += 1;
            pos += s.as_bytes()[pos..].iter().position(|&c| c == ch)?;
        } else if s.as_bytes()[pos..].starts_with(b"<!--") {
            pos += 4;
            pos += s[pos..].find("-->")? + 2;
        }
        pos += 1;
    }
    None
}
pub(super) fn parse(bytes: &[u8], skip_comments: bool) -> io::Result<Option<(Declaration, usize)>> {
    prepare(bytes, skip_comments, None, None, None).map(|(_, doctype)| doctype)
}

pub(in super::super) fn validation_input<'a>(
    bytes: &'a [u8],
    original: &mut super::super::validation::locations::Original,
) -> io::Result<Cow<'a, [u8]>> {
    prepare(bytes, false, None, Some(original), None).map(|(input, _)| input)
}

pub(super) struct External<'a>(Option<Arc<str>>, &'a mut parameters::Resolve<'a>);

// The parser and metadata reader consume the same expanded declarations.
// DocumentType.getInternalSubset retains the original internal subset.
pub(super) fn prepare<'a>(
    bytes: &'a [u8],
    skip_comments: bool,
    external: Option<External<'_>>,
    original: Option<&mut super::super::validation::locations::Original>,
    reference_target: Option<&str>,
) -> io::Result<(Cow<'a, [u8]>, Option<(Declaration, usize)>)> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid XML DTD subset");
    let Some((mut dt, before, offset)) = header(bytes, skip_comments) else {
        return Ok((Cow::Borrowed(bytes), None));
    };
    let mut input = Cow::Borrowed(bytes);
    let expand_subset = dt.subset.as_ref().is_some_and(|s| {
        s.contains("<!ENTITY") && (external.is_some() || original.is_some() || reference_target.is_some() || s.contains('%'))
    });
    if expand_subset || (external.is_some() && dt.system.is_some()) {
        let end = offset + dt.subset.as_ref().map_or(0, |text| text.len() + 2);
        let mut content = None;
        let origin = original.map(|map| {
            let mut cursor = super::super::sax::locations::Cursor::default();
            let head = &bytes[..end];
            cursor.advance(head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head));
            (map, cursor)
        });
        let expanded = match external {
            Some(External(base, resolve)) => {
                let tail = std::str::from_utf8(&bytes[end..]).map_err(|_| invalid())?;
                let (expanded, body) =
                    parameters::resolved(&dt, base, resolve, tail, origin, reference_target).ok_or_else(invalid)?;
                content = body;
                Some(expanded)
            }
            None if origin.is_some() || reference_target.is_some() => {
                let tail = std::str::from_utf8(&bytes[end..]).map_err(|_| invalid())?;
                // Local declarations only. A system identifier alone never
                // authorizes loading a resource.
                let system = dt.system.take();
                let (expanded, body) = parameters::resolved(&dt, None, &mut |_| None, tail, origin, reference_target)
                    .ok_or_else(invalid)?;
                dt.system = system;
                content = body;
                Some(expanded)
            }
            None => parameters::declarations(dt.subset.as_deref(), None),
        }
        .ok_or_else(invalid)?;
        dt.read_subset(&expanded)?;
        let mut output = Vec::with_capacity(bytes.len() - (end - offset) + expanded.len() + 2);
        output.extend_from_slice(&bytes[..offset]);
        output.push(b'[');
        output.extend_from_slice(expanded.as_bytes());
        output.push(b']');
        output.extend_from_slice(
            content
                .as_deref()
                .map(str::as_bytes)
                .unwrap_or(&bytes[end..]),
        );
        input = Cow::Owned(output);
    } else if let Some(subset) = dt.subset.take() {
        dt.read_subset(&subset)?;
        dt.subset = Some(subset);
    }
    Ok((input, Some((dt, before))))
}

pub(in super::super) fn sax_declarations(
    subset: &str,
    send: impl FnMut(i32, &[String]) -> io::Result<()>,
) -> io::Result<(Defaults, std::collections::HashSet<String>)> {
    let mut dt = Declaration::default();
    dt.visit_subset(subset, send)?;
    Ok((Some(dt.attributes), dt.element_only))
}

pub(in super::super) fn identifiers(bytes: &[u8]) -> Option<[String; 3]> {
    let (dt, _, _) = header(bytes, false)?;
    Some([
        dt.name,
        dt.public.unwrap_or_default(),
        dt.system.unwrap_or_default(),
    ])
}

fn header(bytes: &[u8], skip_comments: bool) -> Option<(Declaration, usize, usize)> {
    let mut s = std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).ok()?;
    let mut before = 0;
    loop {
        s = s.trim_start();
        if let Some(pi) = s.strip_prefix("<?") {
            if !pi
                .strip_prefix("xml")
                .is_some_and(|s| s.starts_with(char::is_whitespace))
            {
                before += 1;
            }
            s = pi.split_once("?>")?.1;
        } else if let Some(comment) = s.strip_prefix("<!--") {
            before += usize::from(!skip_comments);
            s = comment.split_once("-->")?.1;
        } else {
            break;
        }
    }
    s = s.strip_prefix("<!DOCTYPE")?;
    let end = delimiter(s, b"[>")?;
    let mut header = &s[..end];
    let mut dt = Declaration::new(doc::XML_DOCTYPE, word(&mut header)?.to_owned());
    let _ = dt.identifiers(header);
    if s.as_bytes()[end] == b'[' {
        let body = &s[end + 1..];
        let subset = &body[..delimiter(body, b"]")?];
        dt.subset = Some(subset.to_owned());
    }
    dt.attached = true;
    Some((dt, before, bytes.len() - s.len() + end))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    external::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::DomDocumentType.name(),
        |mut caller: Caller<'_, T>,
         document: Handle,
         name: GuestArray,
         public: Option<GuestArray>,
         system: Option<GuestArray>|
         -> Result<(i32, i32)> {
            let name = String::from_utf16_lossy(&units(&mut caller, &name)?);
            if !valid_name(&name) {
                return Ok((doc::DOM_INVALID_CHARACTER_ERR, 0));
            }
            if name.split(':').any(|s| !valid_name(s)) || name.matches(':').count() > 1 {
                return Ok((doc::DOM_NAMESPACE_ERR, 0));
            }
            let mut declaration = Declaration::new(doc::XML_DOCTYPE, name);
            declaration.public = input(&mut caller, public)?.map(|v| String::from_utf16_lossy(&v));
            declaration.system = input(&mut caller, system)?.map(|v| String::from_utf16_lossy(&v));
            let document = xml(&caller, &document)?;
            let id = document.with_tree(|_, tree| tree.add(Kind::Dtd(Box::new(declaration))));
            Ok((0, i32::try_from(id)?))
        },
    )?;
    Ok(())
}
