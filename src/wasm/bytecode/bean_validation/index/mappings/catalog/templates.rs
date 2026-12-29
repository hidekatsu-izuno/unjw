//! Recognize mapping documents assembled by javac string concatenation
//! or String.format. Only establish dormant candidates. The actual input
//! stream must still pass the regular XML parser and declaration checks.
mod calls;
use super::{Linker, Read, Seek, Settings, parse, property};
use crate::java::classfile::{ANNOTATION, ClassFile};
use std::collections::BTreeSet;

pub(super) fn collect<R: Read + Seek>(
    file: &ClassFile,
    callers: &BTreeSet<String>,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    let mut trace = false;
    for literal in file.validation_strings() {
        if literal.ends_with(".xml") {
            out.insert(literal);
        } else if literal.contains("<constraint-mappings") {
            if literal.contains(['\u{1}', '%']) {
                trace |= literal.contains('\u{1}')
                    && (!callers.is_empty() || literal.matches('\u{1}').count() > 1);
                expand(file, &literal, out, l);
            }
            if !literal.contains('\u{1}') {
                out.insert(literal);
            }
        }
    }
    if trace {
        calls::collect(file, callers, out, l);
    }
}

#[derive(Clone, Copy)]
enum Name {
    Bean,
    Constraint,
    Member,
}

fn attribute(prefix: &str, suffix: &str) -> Option<Name> {
    let quote = suffix.chars().next()?;
    if !matches!(quote, '"' | '\'') {
        return None;
    }
    let tag = prefix.rsplit_once('<')?.1;
    let attr = tag
        .strip_suffix(quote)?
        .trim_end()
        .strip_suffix('=')?
        .trim_end();
    let tag_name = attr.split_ascii_whitespace().next()?;
    let key = attr.split_ascii_whitespace().last()?;
    match (tag_name, key) {
        ("bean", "class") => Some(Name::Bean),
        ("constraint", "annotation") => Some(Name::Constraint),
        ("field" | "getter" | "method", "name") => Some(Name::Member),
        _ => None,
    }
}

fn numeric(prefix: &str, suffix: &str) -> Option<&'static str> {
    if !suffix.trim_start().starts_with("</element>") {
        return None;
    }
    let start = prefix.trim_end().strip_suffix('>')?.rsplit_once('<')?.1;
    let key = start
        .strip_prefix("element")?
        .trim_start()
        .strip_prefix("name")?
        .trim_start()
        .strip_prefix('=')?
        .trim()
        .trim_matches(['"', '\'']);
    // Legal placeholders for the linker only. Every active pair is
    // overwritten from the caller's document at factory construction.
    match key {
        "min" | "integer" | "fraction" => Some("0"),
        "max" => Some("2147483647"),
        "value"
            if prefix.rsplit_once("<constraint ").is_some_and(|(_, body)| {
                ["Min", "Max"].iter().any(|name| {
                    let qualified = format!("jakarta.validation.constraints.{name}");
                    body.contains(&format!("annotation=\"{qualified}\""))
                        || body.contains(&format!("annotation='{qualified}'"))
                })
            }) =>
        {
            Some("0")
        }
        _ => None,
    }
}

// Filter the pool before copying a potentially large XML string per name.
fn member_names<R: Read + Seek>(
    text: &str,
    position: usize,
    l: &mut Linker<R>,
) -> BTreeSet<String> {
    const MARKER: &str = "__unjw_member_slot";
    let mut xml = text.to_owned();
    xml.insert_str(position, MARKER);
    let mut spec = Settings::default();
    let mut names = BTreeSet::new();
    let beans = spec.beans.as_mut().unwrap();
    if parse(&xml, beans, &mut spec.definitions).is_none() {
        return names;
    }
    for (owner, bean) in beans {
        let Some(class) = l.classes.bean_file(owner) else {
            continue;
        };
        if bean.fields.contains_key(MARKER) {
            names.extend(class.fields.iter().map(|f| f.name.clone()));
        }
        if bean.getters.contains_key(MARKER) {
            names.extend(
                class
                    .methods
                    .iter()
                    .filter_map(|m| property(&m.name, &m.descriptor)),
            );
        }
        if bean
            .methods
            .keys()
            .any(|key| key.split_once('(').is_some_and(|(name, _)| name == MARKER))
        {
            names.extend(class.methods.iter().map(|m| m.name.clone()));
        }
    }
    names
}

fn valid_name(value: &str) -> bool {
    value.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
    })
}

fn expand<R: Read + Seek>(
    file: &ClassFile,
    literal: &str,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    let mut text = String::with_capacity(literal.len());
    let mut rest = literal;
    let mut name = None;
    while let Some(at) = rest.find(['\u{1}', '%']) {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        let marker = if rest.starts_with('\u{1}') {
            1
        } else if rest.starts_with("%d") || rest.starts_with("%s") {
            2
        } else {
            text.push('%');
            rest = &rest[1..];
            continue;
        };
        let tail = &rest[marker..];
        if let Some(number) = numeric(&text, tail) {
            text.push_str(number);
        } else if !rest.starts_with("%d")
            && let Some(kind) = attribute(&text, tail)
        {
            // Never generate a cross product of possible owners and members.
            if name.replace((kind, text.len())).is_some() {
                return;
            }
        } else if marker == 1 {
            return;
        } else {
            text.push_str(&rest[..marker]);
        }
        rest = tail;
    }
    text.push_str(rest);
    let Some((kind, position)) = name else {
        if text != literal {
            out.insert(text);
        }
        return;
    };
    let members = matches!(kind, Name::Member).then(|| member_names(&text, position, l));
    let classes = file
        .referenced_classes()
        .filter(|s| !s.starts_with("java/") && !s.starts_with("jdk/"))
        .map(|s| s.replace('/', "."));
    let values = file.validation_strings().chain(classes);
    for value in values {
        if !valid_name(&value) {
            continue;
        }
        match kind {
            Name::Member if !members.as_ref().is_some_and(|names| names.contains(&value)) => {
                continue;
            }
            Name::Bean if l.classes.bean_file(&value.replace('.', "/")).is_none() => continue,
            Name::Constraint if !value.starts_with("jakarta.validation.constraints.") => {
                let Some(annotation) = l.classes.bean_file(&value.replace('.', "/")) else {
                    continue;
                };
                if annotation.access & ANNOTATION == 0 {
                    continue;
                }
            }
            _ => {}
        }
        let mut candidate = text.clone();
        candidate.insert_str(position, &value);
        out.insert(candidate);
    }
}
