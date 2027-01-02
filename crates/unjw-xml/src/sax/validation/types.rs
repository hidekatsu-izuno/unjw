//! Per-document checks for tokenized DTD attributes and forward references.
use super::super::super::dom::{dtd::normalize, valid_name, valid_token};
use super::{
    SendEvent, abi,
    grammar::{Attribute, Grammar},
};
use indexmap::IndexMap;
use std::{collections::HashSet, io};

#[derive(Default)]
pub(super) struct State {
    // One entry per distinct name, regardless of how often it is referenced.
    ids: IndexMap<String, bool>,
}

impl State {
    fn reference(&mut self, name: &str) {
        if !self.ids.contains_key(name) {
            self.ids.insert(name.to_owned(), false);
        }
    }

    pub(super) fn check(
        &mut self,
        attribute: &Attribute,
        value: &str,
        grammar: &Grammar,
        flags: i32,
        error: &mut impl FnMut(String) -> io::Result<()>,
    ) -> io::Result<()> {
        let rule = &attribute.rule;
        let key = &rule.name;
        let kind = rule.kind;
        let normalized;
        let value = if kind != "CDATA" && value.contains(' ') {
            normalized = normalize(kind, value.to_owned());
            normalized.as_str()
        } else {
            value
        };
        if attribute.fixed
            && let Some(expected) = &rule.default
            && expected.as_ref() != value
        {
            error(format!(
                "Attribute \"{key}\" with value \"{value}\" must have a value of \"{expected}\"."
            ))?;
        }
        if !attribute.choices.is_empty() {
            if !attribute.choices.iter().any(|choice| choice == value) {
                error(format!(
                    "Attribute \"{key}\" with value \"{value}\" must have a value from the list \"{} \".",
                    attribute.choices.join(" ")
                ))?;
            }
            return Ok(());
        }
        let namespaces = flags & abi::NAMESPACES != 0;
        let name = |s: &str| valid_name(s) && (!namespaces || !s.contains(':'));
        let invalid =
            |what: &str| format!("Attribute value \"{value}\" of type {kind} must be {what}.");
        match kind {
            "ID" | "IDREF" if !name(value) => error(invalid(if namespaces {
                "an NCName when namespaces are enabled"
            } else {
                "a name"
            }))?,
            "ID" => {
                if self.ids.insert(value.to_owned(), true) == Some(true) {
                    error(format!(
                        "Attribute value \"{value}\" of type ID must be unique within the document."
                    ))?;
                }
            }
            "IDREF" => self.reference(value),
            "IDREFS" => {
                for reference in value.split(' ') {
                    if !name(reference) {
                        error(invalid("one or more names"))?;
                        break;
                    }
                    self.reference(reference);
                }
            }
            "NMTOKEN" if !valid_token(value) => error(invalid("a name token"))?,
            "NMTOKENS" if !value.split(' ').all(valid_token) => {
                error(invalid("one or more name tokens"))?
            }
            "ENTITIES" if value.is_empty() => {
                error("Value of type ENTITIES, IDREFS, and NMTOKENS cannot be empty list.".into())?
            }
            "ENTITY" | "ENTITIES" => {
                let mut values = value.split(' ');
                let absent = if kind == "ENTITY" {
                    (!grammar.unparsed.contains(value)).then_some(value)
                } else {
                    values.find(|&v| !grammar.unparsed.contains(v))
                };
                if let Some(v) = absent {
                    error(format!("ENTITY \"{v}\" is not unparsed."))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn finish(&mut self, flags: i32, send: &mut SendEvent<'_>) -> io::Result<()> {
        let mut missing = self
            .ids
            .iter()
            .filter_map(|(name, &defined)| (!defined).then_some(name))
            .collect::<Vec<_>>();
        if flags & abi::LEGACY_DTD_ERRORS != 0 {
            missing.truncate(1);
        } else {
            super::super::namespace::bucket_order(&mut missing);
        }
        for reference in missing {
            send(
                abi::VALIDITY_ERROR,
                &[format!(
                    "An element with the identifier \"{reference}\" must appear in the document."
                )],
                0,
                0,
            )?;
        }
        Ok(())
    }
}

pub(super) fn declarations(
    grammar: &Grammar,
    legacy: bool,
    error: &mut impl FnMut(String) -> io::Result<()>,
) -> io::Result<()> {
    let mut unresolved = indexmap::IndexMap::new();
    for (element, attributes) in &grammar.attributes {
        let mut id = None;
        let mut notation = None;
        for attr in attributes {
            let name = &attr.rule.name;
            let kind = attr.rule.kind;
            if kind == "ID" && attr.rule.default.is_some() {
                let allowed = if legacy {
                    "#"
                } else {
                    "#IMPLIED\" or \"#REQUIRED\"."
                };
                error(format!(
                    "The ID attribute \"{name}\" must have a declared default of \"{allowed}"
                ))?;
            }
            let previous = match kind {
                "ID" => id.replace(name),
                "NOTATION" => notation.replace(name),
                _ => None,
            };
            if let Some(previous) = previous {
                error(format!(
                    "Element type \"{element}\" already has attribute \"{previous}\" of type {kind}, a second attribute \"{name}\" of type {kind} is not permitted."
                ))?;
            }
            let mut seen = HashSet::new();
            for value in &attr.choices {
                if !seen.insert(value) {
                    let label = if kind == "NOTATION" {
                        "NOTATION names in a single NotationType"
                    } else {
                        "NMTOKENS in a single Enumeration"
                    };
                    error(format!(
                        "The enumeration value \"{value}\" was specified more than once in the declaration of attribute \"{name}\" for element \"{element}\". The {label} attribute declaration must all be distinct."
                    ))?;
                }
                if kind == "NOTATION" && !grammar.notations.contains(value) {
                    unresolved.insert(value, name);
                }
            }
            if let Some(value) = attr.rule.default.as_deref() {
                let valid = match kind {
                    _ if !attr.choices.is_empty() => attr.choices.iter().any(|v| v == value),
                    "IDREF" | "ENTITY" => valid_name(value),
                    "IDREFS" | "ENTITIES" => value.split(' ').all(valid_name),
                    "NMTOKEN" => valid_token(value),
                    "NMTOKENS" => value.split(' ').all(valid_token),
                    _ => true,
                };
                if !valid {
                    error(format!(
                        "The defaultValue \"{value}\" of attribute \"{name}\" is not legal as for the lexical constraints of this attribute type."
                    ))?;
                }
            }
        }
    }
    for (value, name) in unresolved {
        error(format!(
            "The notation \"{value}\" must be declared when referenced in the notation type list for attribute \"{name}\"."
        ))?;
    }
    Ok(())
}
