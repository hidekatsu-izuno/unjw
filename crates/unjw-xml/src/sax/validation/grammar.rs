use super::super::super::{dom::dtd::AttributeRule, dtd_values::Entities};
use std::{
    collections::{HashMap, HashSet},
    io,
};

mod model;
use model::Matcher;

pub(super) struct Grammar {
    pub(super) root: String,
    pub(super) elements: HashMap<String, Declaration>,
    pub(super) attributes: indexmap::IndexMap<String, Vec<Attribute>>,
    pub(super) notations: HashSet<String>,
    pub(super) unparsed: HashSet<String>,
}

pub(super) struct Declaration {
    pub(super) syntax: String,
    pub(super) model: Content,
}

pub(super) struct Attribute {
    pub rule: AttributeRule,
    pub required: bool,
    pub fixed: bool,
    pub choices: Vec<String>,
}
pub(super) enum Content {
    Any,
    Empty,
    Mixed(HashSet<String>),
    Children(Matcher),
}

impl Content {
    fn parse(value: &str) -> io::Result<Self> {
        match value {
            "ANY" => Ok(Self::Any),
            "EMPTY" => Ok(Self::Empty),
            _ => {
                if let Some(mixed) = value.strip_prefix("(#PCDATA") {
                    let mixed = mixed
                        .strip_suffix(")*")
                        .or_else(|| mixed.strip_suffix(')'))
                        .ok_or_else(invalid_declaration)?;
                    Ok(Self::Mixed(
                        mixed.split('|').skip(1).map(str::to_owned).collect(),
                    ))
                } else {
                    Ok(Self::Children(Matcher::parse(value)?))
                }
            }
        }
    }

    pub(super) fn start(&self) -> Vec<usize> {
        match self {
            Self::Children(matcher) => matcher.start(),
            _ => Vec::new(),
        }
    }

    pub(super) fn accepts(&self, states: &[usize]) -> bool {
        match self {
            Self::Children(matcher) => matcher.accepts(states),
            _ => true,
        }
    }

    fn description(&self, syntax: String) -> String {
        match self {
            Self::Mixed(names) if names.is_empty() => "null".into(),
            Self::Mixed(_) => format!(
                "({})",
                syntax
                    .trim_start_matches("(#PCDATA|")
                    .trim_end_matches(")*")
            ),
            _ => syntax,
        }
    }
}

impl Grammar {
    pub(super) fn parse(mut xml: &str, resolved: bool) -> io::Result<Option<Self>> {
        xml = xml.trim_start_matches('\u{feff}');
        loop {
            xml = xml.trim_start_matches(is_space);
            if let Some(pi) = xml.strip_prefix("<?") {
                xml = after(pi, "?>")?;
            } else if let Some(comment) = xml.strip_prefix("<!--") {
                xml = after(comment, "-->")?;
            } else {
                break;
            }
        }
        let Some(doctype) = xml.strip_prefix("<!DOCTYPE") else {
            return if xml.starts_with('<') {
                Ok(None)
            } else {
                Err(unsupported(
                    "SAX validation prolog exceeds the supported size",
                ))
            };
        };
        let end = doctype.find(['[', '>']).ok_or_else(prolog_limit)?;
        let header = doctype[..end].trim_matches(is_space);
        let (root, external) = word(header);
        if !external.is_empty() && !resolved {
            return Err(unsupported("External DTD validation is unavailable"));
        }
        let mut grammar = Self {
            root: root.to_owned(),
            elements: HashMap::new(),
            attributes: indexmap::IndexMap::new(),
            notations: HashSet::new(),
            unparsed: HashSet::new(),
        };
        if doctype.as_bytes()[end] == b'[' {
            grammar.declarations(&doctype[end + 1..])?;
        }
        Ok(Some(grammar))
    }

    fn declarations(&mut self, mut input: &str) -> io::Result<()> {
        let mut entities = Entities::default();
        loop {
            input = input.trim_start_matches(is_space);
            if input.starts_with(']') {
                return Ok(());
            }
            if let Some(comment) = input.strip_prefix("<!--") {
                input = after(comment, "-->")?;
                continue;
            }
            if let Some(pi) = input.strip_prefix("<?") {
                input = after(pi, "?>")?;
                continue;
            }
            let end = declaration_end(input)?;
            let declaration = &input[..end];
            input = &input[end + 1..];
            if let Some(element) = declaration.strip_prefix("<!ELEMENT") {
                let (element, model) = word(element);
                let syntax: String = model.chars().filter(|c| !is_space(*c)).collect();
                let model = Content::parse(&syntax)?;
                let syntax = model.description(syntax);
                if self
                    .elements
                    .insert(element.to_owned(), Declaration { syntax, model })
                    .is_some()
                {
                    return Err(unsupported(
                        "Duplicate ELEMENT declarations are unavailable in SAX validation",
                    ));
                }
            } else if let Some(attributes) = declaration.strip_prefix("<!ATTLIST") {
                self.attribute_list(attributes, &mut entities)?;
            } else if let Some(entity) = declaration.strip_prefix("<!ENTITY")
                && !entity.trim_start_matches(is_space).starts_with('%')
            {
                let (name, value) = word(entity);
                entities.declare(name, value)?;
                if (value.starts_with("SYSTEM") || value.starts_with("PUBLIC"))
                    && value.split_whitespace().rev().nth(1) == Some("NDATA")
                {
                    self.unparsed.insert(name.to_owned());
                }
            } else if let Some(notation) = declaration.strip_prefix("<!NOTATION") {
                self.notations.insert(word(notation).0.to_owned());
            } else {
                return Err(unsupported(
                    "This declaration is unavailable in SAX DTD validation",
                ));
            }
        }
    }

    fn attribute_list(&mut self, declaration: &str, entities: &mut Entities) -> io::Result<()> {
        let (element, mut rest) = word(declaration);
        let attributes = self.attributes.entry(element.to_owned()).or_default();
        while !rest.is_empty() {
            let (rule, mode, choices) = AttributeRule::parse(&mut rest, entities)?;
            if !attributes.iter().any(|a| a.rule.name == rule.name) {
                attributes.push(Attribute {
                    rule,
                    required: mode == "#REQUIRED",
                    fixed: mode == "#FIXED",
                    choices: choices
                        .map(|s| s.split('|').map(|t| t.trim().to_owned()).collect())
                        .unwrap_or_default(),
                });
            }
        }
        Ok(())
    }
}

fn word(value: &str) -> (&str, &str) {
    let value = value.trim_start_matches(is_space);
    value
        .split_once(is_space)
        .map_or((value, ""), |(word, rest)| {
            (word, rest.trim_start_matches(is_space))
        })
}

fn after<'a>(value: &'a str, delimiter: &str) -> io::Result<&'a str> {
    value
        .split_once(delimiter)
        .map(|(_, tail)| tail)
        .ok_or_else(prolog_limit)
}

fn declaration_end(input: &str) -> io::Result<usize> {
    if !input.starts_with("<!") {
        return Err(unsupported(
            "SAX DTD validation does not expand parameter entities",
        ));
    }
    let mut quote = None;
    for (index, byte) in input.bytes().enumerate() {
        match (quote, byte) {
            (Some(delimiter), byte) if delimiter == byte => quote = None,
            (None, b'\'' | b'"') => quote = Some(byte),
            (None, b'>') => return Ok(index),
            _ => {}
        }
    }
    Err(prolog_limit())
}

fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\r' | '\n')
}

fn unsupported(detail: &str) -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, detail)
}

fn prolog_limit() -> io::Error {
    unsupported("SAX validation prolog exceeds the supported size")
}

fn invalid_declaration() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid XML DTD declaration")
}
