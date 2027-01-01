//! SAX names and prefix callbacks derived from fastxml's element events.

use std::{
    collections::{HashMap, HashSet},
    io,
};

use fastxml::event::XmlEvent;
use unjw::wasm::archive_runtime::sax as abi;

use super::validation;

const XML: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS: &str = "http://www.w3.org/2000/xmlns/";

pub(super) struct Events {
    pub(super) element_only: HashSet<String>,
    scanner_namespaces: bool,
    bindings: HashMap<String, String>,
    elements: Vec<Element>,
}

struct Element {
    names: [String; 3],
    restore: Vec<(String, Option<String>)>,
}

impl Events {
    pub(super) fn new(flags: i32) -> Self {
        Self {
            element_only: HashSet::new(),
            scanner_namespaces: flags & abi::NAMESPACES != 0,
            bindings: HashMap::from([("xml".into(), XML.into())]),
            elements: Vec::new(),
        }
    }

    pub(super) fn inside(&self) -> bool {
        !self.elements.is_empty()
    }

    pub(super) fn accept(
        &mut self,
        event: &XmlEvent,
        injected: usize,
        validity: validation::Event,
        mut options: impl FnMut() -> io::Result<i32>,
        mut send: impl FnMut(i32, &[String], i32, i32) -> io::Result<()>,
    ) -> fastxml::error::Result<()> {
        match event {
            XmlEvent::Declaration {
                version,
                encoding,
                standalone,
            } => {
                let standalone = match standalone {
                    Some(true) => "yes",
                    Some(false) => "no",
                    None => "",
                };
                send(
                    abi::XML_DECLARATION,
                    &[
                        version.clone().unwrap_or_default(),
                        encoding.clone().unwrap_or_default(),
                        standalone.to_owned(),
                    ],
                    0,
                    0,
                )?;
            }
            XmlEvent::StartElement {
                name,
                prefix,
                attributes,
                namespace_decls,
                line,
                column,
                ..
            } => {
                let line = position(*line);
                let column = position(*column);
                let mut flags = options()?;
                let mut restore = Vec::with_capacity(namespace_decls.len());
                if self.scanner_namespaces {
                    for ns in namespace_decls {
                        if ns.prefix() == "xml" {
                            continue;
                        }
                        let prefix = ns.prefix().to_owned();
                        let uri = ns.uri().to_owned();
                        let old = self.bindings.insert(prefix.clone(), uri.clone());
                        if flags & abi::NAMESPACES != 0 {
                            send(abi::START_PREFIX, &[prefix.clone(), uri], line, column)?;
                        }
                        restore.push((prefix, old));
                    }
                    if !restore.is_empty() {
                        flags = options()?;
                    }
                }
                let prefix = prefix.as_deref();
                let qname =
                    prefix.map_or_else(|| name.to_string(), |prefix| format!("{prefix}:{name}"));
                let names = self.name(prefix, name, qname, false)?;
                let defaults = match &validity {
                    validation::Event::Attributes(defaults, _) => defaults.as_slice(),
                    _ => &[],
                };
                let mut values = Vec::with_capacity(
                    3 + 4 * (attributes.len() + namespace_decls.len() + defaults.len()),
                );
                values.extend(element_names(&names, flags));
                // fastxml separates namespace bindings from ordinary attributes.
                // Emit bindings before explicit attributes and DTD defaults.
                for ns in &namespace_decls[..namespace_decls.len() - injected] {
                    self.namespace_attr(&mut values, ns.prefix(), ns.uri(), flags);
                }
                let mut expanded = HashSet::new();
                for (qname, value) in attributes
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str()))
                    .chain(
                        defaults
                            .iter()
                            .map(|(key, value)| (key.as_str(), value.as_str())),
                    )
                {
                    if let Some(p) = super::bindings::prefix(qname) {
                        self.namespace_attr(&mut values, p, value, flags);
                        continue;
                    }
                    let (prefix, local) = qname
                        .split_once(':')
                        .map_or((None, qname), |(p, l)| (Some(p), l));
                    let names = self.name(prefix, local, qname.to_owned(), true)?;
                    if self.scanner_namespaces
                        && !expanded.insert((names[0].clone(), names[1].clone()))
                    {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "Duplicate XML attribute name",
                        )
                        .into());
                    }
                    values.extend(names);
                    values.push(value.to_string());
                }
                // Attribute rows are four strings wide. One optional trailing
                // flag string is ignored by older readers' integer division.
                if let validation::Event::Attributes(_, declared) = &validity {
                    let flags: String = values[3..]
                        .chunks_exact_mut(4)
                        .map(|row| {
                            let qname = &row[2];
                            let Some((_, kind)) = declared.iter().find(|(n, _)| n == qname) else {
                                return '2';
                            };
                            let flags = if defaults.iter().any(|(n, _)| n == qname) {
                                1
                            } else {
                                3
                            };
                            let ty = abi::ATTRIBUTE_TYPES
                                .iter()
                                .position(|n| n == kind)
                                .unwrap_or(0);
                            if ty != 0 {
                                row[3] = super::super::dom::dtd::normalize(
                                    kind,
                                    std::mem::take(&mut row[3]),
                                );
                            }
                            char::from(b'0' + flags + 4 * ty as u8)
                        })
                        .collect();
                    values.push(flags);
                }
                self.elements.push(Element { names, restore });
                send(abi::START_ELEMENT, &values, line, column)?;
            }
            XmlEvent::EndElement { .. } => {
                let element = self.elements.pop().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Missing XML start tag")
                })?;
                send(
                    abi::END_ELEMENT,
                    &element_names(&element.names, options()?),
                    0,
                    0,
                )?;
                let report_prefixes =
                    !element.restore.is_empty() && options()? & abi::NAMESPACES != 0;
                for (prefix, binding) in element.restore {
                    if report_prefixes {
                        send(abi::END_PREFIX, std::slice::from_ref(&prefix), 0, 0)?;
                    }
                    if let Some(uri) = binding {
                        self.bindings.insert(prefix, uri);
                    } else {
                        self.bindings.remove(&prefix);
                    }
                }
            }
            XmlEvent::Text(text) if !self.elements.is_empty() && !text.is_empty() => {
                let kind = match validity {
                    validation::Event::Whitespace => abi::IGNORABLE_WHITESPACE,
                    _ if self.element_only.contains(&self.elements.last().unwrap().names[2])
                        && text.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')) =>
                        abi::IGNORABLE_WHITESPACE,
                    _ => abi::TEXT,
                };
                send(kind, std::slice::from_ref(text), 0, 0)?;
            }
            XmlEvent::CData(text) => {
                send(abi::START_CDATA, &[], 0, 0)?;
                if !text.is_empty() {
                    send(abi::TEXT, std::slice::from_ref(text), 0, 0)?;
                }
                send(abi::END_CDATA, &[], 0, 0)?;
            }
            XmlEvent::Comment(text) => {
                send(abi::COMMENT, std::slice::from_ref(text), 0, 0)?;
            }
            XmlEvent::ProcessingInstruction { target, content } => {
                send(
                    abi::PROCESSING_INSTRUCTION,
                    &[target.clone(), content.clone().unwrap_or_default()],
                    0,
                    0,
                )?;
            }
            XmlEvent::Eof => send(abi::END_DOCUMENT, &[], 0, 0)?,
            _ => {}
        }
        Ok(())
    }

    fn namespace_attr(&self, values: &mut Vec<String>, prefix: &str, value: &str, flags: i32) {
        let default = prefix.is_empty();
        let declaration = self.scanner_namespaces || default;
        let aware = flags & abi::NAMESPACES != 0;
        if declaration && aware && flags & abi::NAMESPACE_PREFIXES == 0 {
            return;
        }
        let qualified = if default {
            "xmlns".to_owned()
        } else {
            format!("xmlns:{prefix}")
        };
        let (uri, local) = if declaration && aware && flags & abi::XMLNS_URIS == 0 {
            ("", "")
        } else if self.scanner_namespaces {
            (XMLNS, if default { "xmlns" } else { prefix })
        } else {
            ("", qualified.as_str())
        };
        values.extend([
            uri.to_owned(),
            local.to_owned(),
            qualified,
            value.to_owned(),
        ]);
    }

    fn name(
        &self,
        prefix: Option<&str>,
        local: &str,
        qualified: String,
        attribute: bool,
    ) -> io::Result<[String; 3]> {
        if !self.scanner_namespaces {
            return Ok([String::new(), qualified.clone(), qualified]);
        }
        let uri = match prefix {
            Some(prefix) => self
                .bindings
                .get(prefix)
                .filter(|uri| !uri.is_empty())
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Unbound XML prefix {prefix}"),
                    )
                })?
                .as_str(),
            None if attribute => "",
            None => self.bindings.get("").map(String::as_str).unwrap_or(""),
        };
        Ok([uri.to_owned(), local.to_owned(), qualified])
    }
}

fn element_names(names: &[String; 3], flags: i32) -> [String; 3] {
    let [uri, mut local, qualified] = names.clone();
    if flags & abi::NAMESPACES == 0 {
        local.clear();
    }
    [uri, local, qualified]
}

fn position(position: Option<usize>) -> i32 {
    position.and_then(|n| i32::try_from(n).ok()).unwrap_or(0)
}
