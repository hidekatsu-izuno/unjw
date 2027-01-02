//! Current StAX event and its in-scope namespaces.

use std::{
    collections::{HashMap, HashSet},
    io,
};

use fastxml::{event::XmlEvent, namespace::Namespace};
use unjw::wasm::archive_runtime::stax as abi;

use super::position::Position;
use super::worker::{Document, Message, Worker};

const XML: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS: &str = "http://www.w3.org/2000/xmlns/";

pub(super) struct Cursor {
    pub characters: bool,
    pub position: Position,
    coalescing: bool,
    active_prefixes_only: bool,
    worker: Option<Worker>,
    event: Event,
    document: Option<Document>,
    elements: Vec<Element>,
    bindings: HashMap<String, String>,
    saved_namespaces: Vec<Namespace>,
    result: Option<String>,
}

enum Event {
    Initial,
    StartDocument,
    EndDocument,
    Start(Vec<Attribute>),
    End,
    Text(String),
    Comment(String),
    Dtd(String),
    Instruction(String, Option<String>),
}

struct Name {
    uri: Option<String>,
    prefix: String,
    local: String,
}

struct Attribute {
    specified: bool,
    kind: &'static str,
    name: Name,
    value: String,
}

struct Element {
    name: Name,
    namespaces: Vec<Namespace>,
    restore: Vec<(String, Option<String>)>,
}

impl Cursor {
    pub(super) fn new(flags: i32, label: Option<String>, coalescing: bool) -> Self {
        let characters = flags & abi::CHARACTER_INPUT != 0;
        let (worker, result) = match Worker::spawn(characters, label, coalescing) {
            Ok(worker) => (Some(worker), None),
            Err(error) => (None, Some(error.to_string())),
        };
        Self {
            characters,
            position: Position::UNKNOWN,
            coalescing,
            active_prefixes_only: flags & abi::ACTIVE_PREFIXES_ONLY != 0,
            worker,
            event: Event::Initial,
            document: None,
            elements: Vec::new(),
            bindings: HashMap::new(),
            saved_namespaces: Vec::new(),
            result,
        }
    }

    // A saved StartElement outlives the worker and its element stack. Preserve
    // declaration order for reverse lookups without retaining the input stream.
    pub(super) fn snapshot(&self) -> Self {
        Self {
            characters: self.characters,
            position: self.position,
            coalescing: self.coalescing,
            active_prefixes_only: self.active_prefixes_only,
            worker: None,
            event: Event::Initial,
            document: None,
            elements: Vec::new(),
            bindings: self.bindings.clone(),
            saved_namespaces: self
                .elements
                .iter()
                .rev()
                .flat_map(|element| element.namespaces.iter().rev())
                .chain(&self.saved_namespaces)
                .cloned()
                .collect(),
            result: None,
        }
    }

    pub(super) fn close(&mut self) {
        self.worker = None;
        self.elements.clear();
        self.bindings.clear();
    }

    pub(super) fn advance(
        &mut self,
        operation: i32,
        mut read: impl FnMut() -> io::Result<Vec<u8>>,
    ) -> i32 {
        if self.worker.is_none() {
            return if self.result.is_some() && matches!(self.event, Event::Initial) {
                abi::STREAM_ERROR
            } else {
                abi::NO_MORE
            };
        }
        self.result = None;
        if operation == abi::ELEMENT_TEXT && !matches!(self.event, Event::Start(_)) {
            return self.error("getElementText requires START_ELEMENT");
        }
        let mut text = String::new();
        loop {
            if let Err(error) = self.step(&mut read) {
                self.close();
                return self.error(error.to_string());
            }
            if operation == abi::ELEMENT_TEXT {
                match &self.event {
                    Event::End => {
                        self.result = Some(text);
                        return abi::OK;
                    }
                    Event::Text(value) => text.push_str(value),
                    Event::Comment(_) | Event::Instruction(..) => {}
                    _ => return self.error("Expected text or the closing element"),
                }
            } else if operation == abi::NEXT_TAG {
                match &self.event {
                    Event::Start(_) | Event::End => return self.event.kind(),
                    Event::Text(value) if whitespace(value) => {}
                    Event::Comment(_) | Event::Instruction(..) => {}
                    _ => return self.error("Expected a start or end tag"),
                }
            } else {
                return self.event.kind();
            }
        }
    }

    fn error(&mut self, message: impl Into<String>) -> i32 {
        self.result = Some(message.into());
        abi::STREAM_ERROR
    }

    fn step(&mut self, read: &mut impl FnMut() -> io::Result<Vec<u8>>) -> io::Result<()> {
        let worker = self
            .worker
            .as_ref()
            .ok_or_else(|| io::Error::other("XML cursor is closed"))?;
        worker.resume()?;
        let message = loop {
            match worker.receive()? {
                Message::Read => worker.bytes(read()?)?,
                message => break message,
            }
        };
        if matches!(self.event, Event::End)
            && let Some(element) = self.elements.pop()
        {
            for (prefix, old) in element.restore {
                if let Some(uri) = old {
                    self.bindings.insert(prefix, uri);
                } else {
                    self.bindings.remove(&prefix);
                }
            }
        }
        match message {
            Message::Start(document, position) => {
                self.document = Some(document);
                self.event = Event::StartDocument;
                self.position = position;
            }
            Message::Dtd(text, position) => {
                self.event = Event::Dtd(text);
                self.position = position;
            }
            Message::Event(event, position) => {
                self.event = self.event(event);
                self.position = position;
            }
            Message::Error(message, position) => {
                self.position = position;
                return Err(io::Error::new(io::ErrorKind::InvalidData, message));
            }
            Message::Read => unreachable!("read requests handled above"),
        }
        Ok(())
    }

    fn event(&mut self, event: XmlEvent) -> Event {
        match event {
            XmlEvent::StartElement {
                name,
                prefix,
                mut attributes,
                mut namespace_decls,
                ..
            } => {
                let supplied = attributes.len();
                let rules = self
                    .document
                    .as_ref()
                    .and_then(|doc| doc.defaults.as_ref())
                    .and_then(|lists| match prefix.as_deref() {
                        Some(p) => lists.get(&format!("{p}:{name}")),
                        None => lists.get(name.as_ref()),
                    })
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                for rule in rules {
                    let Some(value) = &rule.default else { continue };
                    let key = rule.name.as_ref();
                    if key == "xmlns" || key.starts_with("xmlns:") {
                        let p = key.strip_prefix("xmlns:").unwrap_or("");
                        if !namespace_decls.iter().any(|ns| ns.prefix() == p) {
                            namespace_decls.push(Namespace::new(p, value.as_ref()));
                        }
                    } else if !attributes.iter().any(|(name, _)| name == key) {
                        attributes.push((key.into(), value.as_ref().into()));
                    }
                }
                let mut restore = Vec::with_capacity(namespace_decls.len());
                for ns in &namespace_decls {
                    let prefix = ns.prefix().to_owned();
                    let old = self.bindings.insert(prefix.clone(), ns.uri().to_owned());
                    restore.push((prefix, old));
                }
                let name = self.name(&name, prefix.as_deref().unwrap_or(""), false);
                self.elements.push(Element {
                    name,
                    namespaces: namespace_decls,
                    restore,
                });
                Event::Start(
                    attributes
                        .into_iter()
                        .enumerate()
                        .map(|(index, (name, value))| {
                            let (prefix, local) =
                                name.split_once(':').unwrap_or(("", name.as_str()));
                            let kind = rules
                                .iter()
                                .find(|rule| rule.name.as_ref() == name.as_str())
                                .map_or("CDATA", |rule| rule.kind);
                            Attribute {
                                specified: index < supplied,
                                kind,
                                name: self.name(local, prefix, true),
                                value: super::super::dom::dtd::normalize(kind, value.to_string()),
                            }
                        })
                        .collect(),
                )
            }
            XmlEvent::EndElement { .. } => Event::End,
            XmlEvent::Text(value) | XmlEvent::CData(value) => Event::Text(value),
            XmlEvent::Comment(value) => Event::Comment(value),
            XmlEvent::ProcessingInstruction { target, content } => {
                Event::Instruction(target, content)
            }
            XmlEvent::Eof => {
                self.close();
                Event::EndDocument
            }
            XmlEvent::Declaration { .. } => unreachable!("declaration handled by the XML worker"),
        }
    }

    fn name(&self, local: &str, prefix: &str, attribute: bool) -> Name {
        let uri = if attribute && prefix.is_empty() {
            None
        } else {
            self.namespace_uri(prefix).map(str::to_owned)
        };
        Name {
            uri,
            local: local.to_owned(),
            prefix: prefix.to_owned(),
        }
    }

    fn element(&self) -> Result<&Element, i32> {
        if matches!(self.event, Event::Start(_) | Event::End) {
            self.elements.last().ok_or(abi::ILLEGAL_STATE)
        } else {
            Err(abi::ILLEGAL_STATE)
        }
    }

    fn attributes(&self) -> Result<&[Attribute], i32> {
        match &self.event {
            Event::Start(attrs) => Ok(attrs),
            _ => Err(abi::ILLEGAL_STATE),
        }
    }

    fn attribute(&self, index: i32) -> Result<&Attribute, i32> {
        self.attributes()?.get(index as usize).ok_or(abi::BAD_INDEX)
    }

    fn namespace(&self, index: i32) -> Result<&Namespace, i32> {
        self.element()?
            .namespaces
            .get(index as usize)
            .ok_or(abi::BAD_INDEX)
    }

    fn namespace_uri(&self, prefix: &str) -> Option<&str> {
        match prefix {
            "xml" => Some(XML),
            "xmlns" => Some(XMLNS),
            prefix => self
                .bindings
                .get(prefix)
                .filter(|uri| !uri.is_empty())
                .map(String::as_str),
        }
    }

    fn prefix_candidates<'a, 'b>(
        &'a self,
        uri: &'b str,
    ) -> impl Iterator<Item = &'a str> + use<'a, 'b> {
        self.elements
            .iter()
            .rev()
            .flat_map(|element| element.namespaces.iter().rev())
            .chain(&self.saved_namespaces)
            .filter(move |ns| ns.uri() == uri)
            .map(Namespace::prefix)
            .chain(match uri {
                XML => Some("xml"),
                XMLNS => Some("xmlns"),
                _ => None,
            })
    }

    pub(super) fn prefixes(&self, uri: &str) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.prefix_candidates(uri)
            .filter(|prefix| !self.active_prefixes_only || self.namespace_uri(prefix) == Some(uri))
            .filter(|prefix| seen.insert(*prefix))
            .collect()
    }

    pub(super) fn integer(&self, selector: i32, index: i32) -> Result<i32, i32> {
        Ok(match selector {
            abi::EVENT => self.event.kind(),
            abi::HAS_NEXT => i32::from(self.worker.is_some()),
            abi::HAS_NAME => i32::from(self.element().is_ok()),
            abi::HAS_TEXT => i32::from(self.event.text().is_ok_and(|text| !text.is_empty())),
            abi::WHITE_SPACE => {
                i32::from(matches!(&self.event, Event::Text(value) if whitespace(value)))
            }
            abi::ATTRIBUTE_COUNT => self.attributes()?.len() as i32,
            abi::NAMESPACE_COUNT => self.element()?.namespaces.len() as i32,
            abi::TEXT_LENGTH => self.event.text()?.encode_utf16().count() as i32,
            abi::STANDALONE => {
                i32::from(self.document.as_ref().and_then(|doc| doc.standalone) == Some(true))
            }
            abi::STANDALONE_SET => i32::from(
                self.document
                    .as_ref()
                    .is_some_and(|doc| doc.standalone.is_some()),
            ),
            abi::ATTRIBUTE_SPECIFIED => i32::from(self.attribute(index)?.specified),
            abi::COALESCING => i32::from(self.coalescing),
            _ => return Err(abi::ILLEGAL_STATE),
        })
    }

    pub(super) fn text(
        &self,
        selector: i32,
        index: i32,
        first: Option<&str>,
        second: Option<&str>,
    ) -> Result<Option<&str>, i32> {
        Ok(match selector {
            abi::TEXT => Some(self.event.text()?),
            abi::LOCAL_NAME => Some(&self.element()?.name.local),
            abi::PREFIX => Some(&self.element()?.name.prefix),
            abi::URI => self
                .element()
                .ok()
                .and_then(|element| element.name.uri.as_deref()),
            abi::SCOPE_URI => self.namespace_uri(first.unwrap_or("")),
            abi::SCOPE_PREFIX => {
                let uri = first.unwrap_or("");
                self.prefix_candidates(uri)
                    .find(|prefix| self.namespace_uri(prefix) == Some(uri))
            }
            abi::DECL_PREFIX => {
                let prefix = self.namespace(index)?.prefix();
                (!prefix.is_empty()).then_some(prefix)
            }
            abi::DECL_URI => Some(self.namespace(index)?.uri()),
            abi::ATTR_LOCAL_NAME => Some(&self.attribute(index)?.name.local),
            abi::ATTR_PREFIX => Some(&self.attribute(index)?.name.prefix),
            abi::ATTR_URI => self.attribute(index)?.name.uri.as_deref(),
            abi::ATTR_VALUE => Some(&self.attribute(index)?.value),
            abi::ATTR_TYPE => Some(self.attribute(index)?.kind),
            abi::ATTR_LOOKUP => self
                .attributes()?
                .iter()
                .find(|attribute| {
                    second == Some(&attribute.name.local)
                        && first
                            .is_none_or(|uri| attribute.name.uri.as_deref().unwrap_or("") == uri)
                })
                .map(|attribute| attribute.value.as_str()),
            abi::PI_TARGET | abi::PI_DATA => match &self.event {
                Event::Instruction(target, data) => {
                    if selector == abi::PI_TARGET {
                        Some(target)
                    } else {
                        data.as_deref()
                    }
                }
                _ => return Err(abi::ILLEGAL_STATE),
            },
            abi::ENCODING => self.document.as_ref().and_then(|doc| match doc.encoding {
                Some("CP037") => doc.scheme.as_deref().or(doc.encoding),
                other => other,
            }),
            abi::ENCODING_SCHEME => self.document.as_ref().and_then(|doc| doc.scheme.as_deref()),
            abi::VERSION => self
                .document
                .as_ref()
                .and_then(|doc| doc.version.as_deref()),
            abi::RESULT_TEXT => self.result.as_deref(),
            abi::REQUIRE => {
                if self.event.kind() != index
                    || first.is_some_and(|uri| {
                        self.element().ok().and_then(|e| e.name.uri.as_deref()) != Some(uri)
                    })
                    || second.is_some_and(|local| {
                        self.element().ok().is_none_or(|e| e.name.local != local)
                    })
                {
                    return Err(abi::STREAM_ERROR);
                }
                None
            }
            _ => return Err(abi::ILLEGAL_STATE),
        })
    }
}

impl Event {
    fn kind(&self) -> i32 {
        match self {
            Self::Initial | Self::StartDocument => abi::START_DOCUMENT,
            Self::EndDocument => abi::END_DOCUMENT,
            Self::Start(_) => abi::START_ELEMENT,
            Self::End => abi::END_ELEMENT,
            Self::Text(_) => abi::CHARACTERS,
            Self::Comment(_) => abi::COMMENT,
            Self::Dtd(_) => abi::DTD,
            Self::Instruction(..) => abi::PROCESSING_INSTRUCTION,
        }
    }

    fn text(&self) -> Result<&str, i32> {
        match self {
            Self::Text(value) | Self::Comment(value) | Self::Dtd(value) => Ok(value),
            _ => Err(abi::ILLEGAL_STATE),
        }
    }
}

fn whitespace(text: &str) -> bool {
    text.bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}
