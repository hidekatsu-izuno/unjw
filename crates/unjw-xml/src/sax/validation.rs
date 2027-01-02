//! Incremental validation of the internal DTD alongside fastxml's event parser.
//!
//! Fastxml validates DOCTYPE syntax internally and omits it from the public
//! event stream. Load the grammar from the same prolog passed to fastxml.

mod grammar;
mod types;

use std::{borrow::Cow, io};

use fastxml::event::XmlEvent;
use unjw::wasm::archive_runtime::sax as abi;

use grammar::{Content, Grammar};

type SendEvent<'a> = dyn FnMut(i32, &[String], i32, i32) -> io::Result<()> + 'a;
#[derive(Default)]
pub(super) struct Validator {
    grammar: Option<Grammar>,
    initialized: bool,
    elements: Vec<Element>,
    types: types::State,
    flags: i32,
}

struct Element {
    name: String,
    states: Vec<usize>,
    invalid: bool,
}

pub(super) enum Event {
    Unchanged,
    Attributes(Vec<(String, String)>, Vec<(String, &'static str)>),
    Whitespace,
}

impl Validator {
    pub(super) fn new(flags: i32) -> Self {
        Self {
            flags,
            ..Self::default()
        }
    }

    pub(super) fn load(&mut self, prefix: &[u8], resolved: bool) -> io::Result<()> {
        self.grammar = Grammar::parse(
            std::str::from_utf8(prefix).map_err(io::Error::other)?,
            resolved,
        )?;
        Ok(())
    }

    pub(super) fn accept(
        &mut self,
        event: &XmlEvent,
        injected: usize,
        send: &mut SendEvent<'_>,
    ) -> io::Result<Event> {
        match event {
            XmlEvent::StartElement {
                name,
                prefix,
                attributes,
                namespace_decls,
                line,
                column,
                ..
            } => {
                let name = prefix
                    .as_ref()
                    .map_or_else(|| name.to_string(), |prefix| format!("{prefix}:{name}"));
                let line = line
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0);
                let column = column
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0);
                let mut error =
                    |message: String| send(abi::VALIDITY_ERROR, &[message], line, column);
                if !self.initialized {
                    self.initialized = true;
                    if let Some(grammar) = &self.grammar {
                        types::declarations(
                            grammar,
                            self.flags & abi::LEGACY_DTD_ERRORS != 0,
                            &mut error,
                        )?;
                    }
                    let root = self.grammar.as_ref().map(|grammar| grammar.root.as_str());
                    if root != Some(&name) {
                        let root = root.unwrap_or("null");
                        error(format!(
                            "Document root element \"{name}\", must match DOCTYPE root \"{root}\"."
                        ))?;
                    }
                    if self.grammar.is_none() {
                        error("Document is invalid: no grammar found.".into())?;
                    }
                }
                let Some(grammar) = &self.grammar else {
                    return Ok(Event::Unchanged);
                };
                if let Some(parent) = self.elements.last_mut()
                    && let Some(content) = grammar.elements.get(&parent.name)
                {
                    match &content.model {
                        Content::Any => {}
                        Content::Empty => parent.invalid = true,
                        Content::Mixed(names) => parent.invalid |= !names.contains(&name),
                        Content::Children(matcher) => {
                            parent.states = matcher.advance(&parent.states, &name);
                            parent.invalid |= parent.states.is_empty();
                        }
                    }
                }
                let mut defaults = Vec::new();
                let states = if let Some(declaration) = grammar.elements.get(&name) {
                    declaration.model.start()
                } else {
                    error(format!("Element type \"{name}\" must be declared."))?;
                    Vec::new()
                };
                let mut present: Vec<_> = attributes
                    .iter()
                    .map(|(name, value)| (Cow::Borrowed(name.as_str()), value.as_str()))
                    .collect();
                present.extend(
                    namespace_decls[..namespace_decls.len() - injected]
                        .iter()
                        .map(|namespace| {
                            let key = if namespace.prefix().is_empty() {
                                Cow::Borrowed("xmlns")
                            } else {
                                Cow::Owned(format!("xmlns:{}", namespace.prefix()))
                            };
                            (key, namespace.uri())
                        }),
                );
                let declared = grammar.attributes.get(&name).map_or(&[][..], Vec::as_slice);
                for a in declared {
                    let key = a.rule.name.as_ref();
                    if !present.iter().any(|(n, _)| n == key) {
                        if a.required {
                            error(format!(
                                "Attribute \"{key}\" is required and must be specified for element type \"{name}\"."
                            ))?;
                        } else if let Some(value) = &a.rule.default {
                            defaults.push((key.to_owned(), value.to_string()));
                        }
                    }
                }
                for (key, value) in present
                    .iter()
                    .map(|(k, v)| (k.as_ref(), *v))
                    .chain(defaults.iter().map(|(k, v)| (k.as_str(), v.as_str())))
                {
                    if let Some(a) = declared.iter().find(|a| a.rule.name.as_ref() == key) {
                        self.types
                            .check(a, value, grammar, self.flags, &mut error)?;
                    } else {
                        error(format!(
                            "Attribute \"{key}\" must be declared for element type \"{name}\"."
                        ))?;
                    }
                }
                self.elements.push(Element {
                    name,
                    states,
                    invalid: false,
                });
                if !declared.is_empty() {
                    return Ok(Event::Attributes(
                        defaults,
                        declared
                            .iter()
                            .map(|a| (a.rule.name.to_string(), a.rule.kind))
                            .collect(),
                    ));
                }
            }
            XmlEvent::Eof => self.types.finish(self.flags, send)?,
            XmlEvent::EndElement { .. } => {
                let Some(element) = self.elements.pop() else {
                    return Ok(Event::Unchanged);
                };
                let Some(declaration) = self
                    .grammar
                    .as_ref()
                    .and_then(|grammar| grammar.elements.get(&element.name))
                else {
                    return Ok(Event::Unchanged);
                };
                let cause = if element.invalid {
                    Some("must match")
                } else if !declaration.model.accepts(&element.states) {
                    Some("is incomplete, it must match")
                } else {
                    None
                };
                if let Some(cause) = cause {
                    send(
                        abi::VALIDITY_ERROR,
                        &[format!(
                            "The content of element type \"{}\" {cause} \"{}\".",
                            element.name, declaration.syntax
                        )],
                        0,
                        0,
                    )?;
                }
            }
            XmlEvent::Text(value) | XmlEvent::CData(value) => {
                let Some(element) = self.elements.last_mut() else {
                    return Ok(Event::Unchanged);
                };
                let Some(declaration) = self
                    .grammar
                    .as_ref()
                    .and_then(|grammar| grammar.elements.get(&element.name))
                else {
                    return Ok(Event::Unchanged);
                };
                match &declaration.model {
                    Content::Empty => {
                        element.invalid |= matches!(event, XmlEvent::CData(_)) || !value.is_empty();
                    }
                    Content::Children(_) => {
                        let spaces = value
                            .bytes()
                            .all(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
                        if matches!(event, XmlEvent::Text(_)) && spaces {
                            return Ok(Event::Whitespace);
                        }
                        element.invalid |= !value.is_empty();
                    }
                    Content::Any | Content::Mixed(_) => {}
                }
            }
            XmlEvent::Comment(_) | XmlEvent::ProcessingInstruction { .. } => {
                if let Some(element) = self.elements.last()
                    && self
                        .grammar
                        .as_ref()
                        .and_then(|grammar| grammar.elements.get(&element.name))
                        .is_some_and(|declaration| matches!(declaration.model, Content::Empty))
                {
                    let kind = if matches!(event, XmlEvent::Comment(_)) {
                        "comment"
                    } else {
                        "processing instruction"
                    };
                    send(
                        abi::VALIDITY_ERROR,
                        &[format!(
                            "The content of element type \"{}\" must match \"EMPTY\".  Children of type \"{kind}\" are not allowed.",
                            element.name
                        )],
                        0,
                        0,
                    )?;
                }
            }
            _ => {}
        }
        Ok(Event::Unchanged)
    }
}
