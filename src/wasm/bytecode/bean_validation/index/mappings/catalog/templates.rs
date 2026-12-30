//! Recognize mapping documents assembled by javac string concatenation
//! or String.format. Only establish dormant candidates. The actual input
//! stream must still pass the regular XML parser and declaration checks.
mod calls;
mod declarations;
mod finite;
mod parameters;
pub(super) use calls::trace_calls;
pub(super) mod resources;
use super::{
    Scalars, Linker, Read, Seek, Settings, mapping_literal, parse, property, suppliers::Source,
};
use crate::java::classfile::{ANNOTATION, ClassFile, Literal, STATIC, SYNTHETIC};
use std::cell::OnceCell;
use std::collections::BTreeSet;

pub(super) fn recipe(file: &ClassFile, id: u16, release: u16) -> Option<String> {
    use crate::wasm::bytecode::concat;
    let site = file.dynamic_call(id).ok()?;
    if !concat::is_bootstrap(&site, release) || site.bootstrap.name != "makeConcatWithConstants" {
        return None;
    }
    let [index] = site.arguments else { return None };
    let Literal::String(raw) = file.literal(*index).ok()? else {
        return None;
    };
    String::from_utf16(&raw).ok()
}

pub(super) fn collect<R: Read + Seek>(
    file: &ClassFile,
    source: &Source,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) -> bool {
    let mut trace = false;
    let names = OnceCell::new();
    let root = source
        .root
        .then(|| file.validation_strings())
        .into_iter()
        .flatten();
    for literal in root.chain(source.literals.iter().cloned()) {
        if literal.ends_with(".xml") {
            if !literal.contains('\u{1}') {
                out.insert(literal);
            }
        } else if mapping_literal(&literal) {
            // A builder can split a document across several ldc constants.
            trace |= !literal.contains("</constraint-mappings>");
            if literal.contains(['\u{1}', '%']) {
                trace = true;
                let recipe = calls::formatted::candidate_recipe(&literal);
                let xml = recipe.as_deref().unwrap_or(&literal);
                let roles = source.roles.get(&literal);
                declarations::recipes(xml, |part| {
                    expand(file, &names, part, roles, out, l, scalars)
                });
            }
            if !literal.contains('\u{1}') {
                out.insert(literal);
            }
        }
    }
    trace
}

#[derive(Clone, Copy)]
enum Name {
    Bean,
    Constraint,
    ShortConstraint,
    Group,
    Payload,
    Validator,
    IncludeValidators,
    Member,
    Element,
    Parameter,
}

fn attribute(prefix: &str, suffix: &str) -> Option<Name> {
    let quote = suffix.chars().next()?;
    if !matches!(quote, '"' | '\'') {
        return None;
    }
    let short = prefix.strip_suffix("jakarta.validation.constraints.");
    let tag = short.unwrap_or(prefix).rsplit_once('<')?.1;
    let attr = tag
        .strip_suffix(quote)?
        .trim_end()
        .strip_suffix('=')?
        .trim_end();
    let tag_name = attr.split_ascii_whitespace().next()?.rsplit(':').next()?;
    let key = attr.split_ascii_whitespace().last()?;
    if short.is_some() {
        return (matches!(tag_name, "constraint" | "constraint-definition") && key == "annotation")
            .then_some(Name::ShortConstraint);
    }
    match (tag_name, key) {
        ("validated-by", "include-existing-validators") => Some(Name::IncludeValidators),
        ("element", "name") => Some(Name::Element),
        ("parameter", "type") => Some(Name::Parameter),
        ("convert-group", "from" | "to") => Some(Name::Group),
        ("bean", "class") => Some(Name::Bean),
        ("constraint" | "constraint-definition", "annotation") => Some(Name::Constraint),
        ("field" | "getter" | "method", "name") => Some(Name::Member),
        _ => None,
    }
}

// Only for recognizing slots in incomplete XML. Never change the actual
// document, attribute values, or namespace bindings passed to the parser.
fn local_tags(fragment: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    if !fragment.contains(':') {
        return Cow::Borrowed(fragment);
    }
    let mut result = String::new();
    let mut start = 0;
    for (at, _) in fragment.match_indices('<') {
        let tail = &fragment[at + 1..];
        let name = tail.strip_prefix('/').unwrap_or(tail);
        let tag = name
            .split([' ', '\t', '\r', '\n', '>', '/', '<'])
            .next()
            .unwrap();
        if let Some((prefix, _)) = tag.split_once(':') {
            let end = fragment.len() - name.len();
            result.push_str(&fragment[start..end]);
            start = end + prefix.len() + 1;
        }
    }
    if start == 0 {
        return Cow::Borrowed(fragment);
    }
    result.push_str(&fragment[start..]);
    Cow::Owned(result)
}

// A class-valued <value> may also be a custom annotation element or
// a regex flag. Only expand values directly inside a class-valued list.
fn class_value(prefix: &str, suffix: &str) -> Option<Name> {
    if !suffix.trim_start().starts_with("</") {
        return None;
    }
    let (left, right) = (local_tags(prefix), local_tags(suffix));
    if !right.trim_start().starts_with("</value>") {
        return None;
    }
    let mut parent = left.trim_end().strip_suffix("<value>")?.trim_end();
    while let Some(previous) = parent.strip_suffix("</value>") {
        parent = previous.rsplit_once("<value>")?.0.trim_end();
    }
    if parent.ends_with("<groups>") {
        Some(Name::Group)
    } else if parent.ends_with("<payload>") {
        Some(Name::Payload)
    } else {
        let tag = parent.strip_suffix('>')?.rsplit_once('<')?.1;
        (tag.split_ascii_whitespace().next()? == "validated-by").then_some(Name::Validator)
    }
}

// Inspect only classes mentioned by a class literal in the XML supplier.
// Do not link unrelated interface hierarchies just to find Payload subtypes.
fn matches_role<R: Read + Seek>(name: &str, role: Name, l: &mut Linker<R>) -> bool {
    if matches!(role, Name::Group) {
        return name == "jakarta/validation/groups/Default"
            || l.classes.bean_file(name).is_some_and(|class| {
                class.access & (crate::java::classfile::INTERFACE | ANNOTATION)
                    == crate::java::classfile::INTERFACE
            });
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec![name.to_owned()];
    while let Some(current) = pending.pop() {
        // The built-in marker interfaces have no application classfile.
        if matches!(
            current.as_str(),
            "jakarta/validation/Payload"
                | "jakarta/validation/valueextraction/Unwrapping$Skip"
                | "jakarta/validation/valueextraction/Unwrapping$Unwrap"
        ) {
            return true;
        }
        if !current.starts_with("java/")
            && seen.insert(current.clone())
            && let Some(class) = l.classes.bean_file(&current)
        {
            pending.extend(class.interfaces.iter().chain(&class.super_class).cloned());
        }
    }
    false
}

fn placeholder(prefix: &str, suffix: &str) -> Option<&'static str> {
    if !suffix.trim_start().starts_with("</") {
        return None;
    }
    let (left, right) = (local_tags(prefix), local_tags(suffix));
    let (prefix, suffix) = (left.as_ref(), right.as_ref());
    let key = element_key(prefix, suffix)?;
    standard_elements(prefix)?
        .iter()
        .find_map(|&(name, value)| (key == name).then_some(value))
}

fn element_key<'a>(prefix: &'a str, suffix: &str) -> Option<&'a str> {
    member_key(prefix, suffix, false)
}

fn member_key<'a>(prefix: &'a str, suffix: &str, array: bool) -> Option<&'a str> {
    let nested = suffix.trim_start().starts_with("</value>");
    let (element, single) = if nested {
        let (_, child) = prefix
            .trim_end()
            .strip_suffix("<value>")?
            .rsplit_once("<element")?;
        if child.contains("</element>") {
            return None;
        }
        let (attrs, previous) = child.split_once('>')?;
        let next = suffix.trim_start().strip_prefix("</value>")?.trim_start();
        (
            attrs,
            previous.trim().is_empty() && next.starts_with("</element>"),
        )
    } else {
        if !suffix.trim_start().starts_with("</element>") {
            return None;
        }
        let attrs = prefix
            .trim_end()
            .strip_suffix('>')?
            .rsplit_once('<')?
            .1
            .strip_prefix("element")?;
        (attrs, true)
    };
    let key = element
        .trim_start()
        .strip_prefix("name")?
        .trim_start()
        .strip_prefix('=')?
        .trim()
        .trim_matches(['"', '\'']);
    // A scalar can use either text or exactly one nested value.
    // Only the flags array can have earlier or later siblings.
    if !single && !array && key != "flags" {
        return None;
    }
    Some(key)
}

fn standard_package(xml: &str) -> bool {
    xml.split_once("<default-package>")
        .and_then(|(_, rest)| rest.split_once("</default-package>"))
        .is_some_and(|(name, _)| name.trim() == "jakarta.validation.constraints")
}

fn annotation_name(prefix: &str) -> Option<&str> {
    let (_, body) = prefix.rsplit_once("<constraint")?;
    if !body.starts_with([' ', '\n', '\r', '\t']) || body.contains("</constraint>") {
        return None;
    }
    let tag = body.split_once('>')?.0;
    let value = tag
        .split_once("annotation")?
        .1
        .trim_start()
        .strip_prefix('=')?
        .trim_start();
    let quote @ ('"' | '\'') = value.chars().next()? else {
        return None;
    };
    Some(value[1..].split_once(quote)?.0)
}

// These values reserve the built-in bound slots only. Factory creation
// validates the supplied document and writes its actual values to the slots.
fn standard_elements(prefix: &str) -> Option<&'static [(&'static str, &'static str)]> {
    let name = annotation_name(prefix)?;
    let simple = if let Some(simple) = name.strip_prefix("jakarta.validation.constraints.") {
        simple
    } else {
        if !standard_package(prefix) {
            return None;
        }
        name
    };
    match simple {
        "Size" => Some(&[("min", "0"), ("max", "2147483647")]),
        "Digits" => Some(&[("integer", "0"), ("fraction", "0")]),
        "Pattern" | "Email" => Some(&[("regexp", ".*"), ("flags", "UNIX_LINES")]),
        "DecimalMin" | "DecimalMax" => Some(&[("value", "0"), ("inclusive", "true")]),
        "Min" | "Max" => Some(&[("value", "0")]),
        _ => None,
    }
}

// Bound slots belong to the entire rule. A dynamic key paired with a
// dynamic value needs one valid exemplar, not every permutation of keys.
fn element_slot(prefix: &str, tail: &str) -> Option<&'static str> {
    let (left, right) = (local_tags(prefix), local_tags(tail));
    let (prefix, tail) = (left.as_ref(), right.as_ref());
    let slots = standard_elements(prefix)?;
    let before = prefix
        .rsplit_once("<constraint")?
        .1
        .rsplit_once("<element")?
        .0;
    let (body, after) = tail.split_once("</element>")?;
    let body = body.split_once('>')?.1.trim();
    let body = body
        .strip_prefix("<value>")
        .and_then(|s| s.strip_suffix("</value>"))
        .unwrap_or(body)
        .trim();
    if !matches!(body, "%s" | "%d" | "\u{1}") {
        return None;
    }
    let after = after.split_once("</constraint>")?.0;
    let names = |part: &str, key: &str| {
        part.split("<element").skip(1).any(|tag| {
            tag.split('>').next().is_some_and(|attrs| {
                attrs
                    .trim()
                    .strip_prefix("name")
                    .and_then(|s| s.trim_start().strip_prefix('='))
                    .is_some_and(|name| name.trim().trim_matches(['"', '\'']) == key)
            })
        })
    };
    slots
        .iter()
        .find_map(|&(key, _)| (!names(before, key) && !names(after, key)).then_some(key))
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
            names.extend(
                class
                    .fields
                    .iter()
                    .filter(|f| f.access & (STATIC | SYNTHETIC) == 0)
                    .map(|f| f.name.clone()),
            );
        }
        if bean.getters.contains_key(MARKER) {
            names.extend(
                class
                    .methods
                    .iter()
                    .filter(|m| m.access & (STATIC | SYNTHETIC) == 0)
                    .filter_map(|m| property(&m.name, &m.descriptor)),
            );
        }
        for parameters in bean
            .methods
            .keys()
            .filter_map(|key| key.strip_prefix(MARKER).filter(|s| s.starts_with('(')))
        {
            names.extend(
                class
                    .methods
                    .iter()
                    .filter(|m| {
                        m.access & (STATIC | SYNTHETIC) == 0 && m.descriptor.starts_with(parameters)
                    })
                    .map(|m| m.name.clone()),
            );
        }
    }
    names
}

fn expand_member<R: Read + Seek>(
    text: &str,
    position: usize,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    // The XML fixes the owner and constraint. A member name may come
    // from outside the program, without any matching ldc instruction.
    // Restrict discovery to this declaration and its parameter types.
    for value in member_names(text, position, l) {
        if valid_name(&value) {
            let mut candidate = text.to_owned();
            candidate.insert_str(position, &value);
            out.insert(candidate);
        }
    }
}

pub(super) fn expand_declaration<R: Read + Seek>(
    xml: &str,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) {
    declarations::each(xml, |xml| {
        if let Some((prefix, suffix)) = xml.split_once('\u{1}')
            && !suffix.contains('\u{1}')
            && matches!(attribute(prefix, suffix), Some(Name::Member))
        {
            expand_member(&format!("{prefix}{suffix}"), prefix.len(), out, l);
        } else if let Some((prefix, suffix)) = xml.split_once('\u{1}')
            && member_key(&local_tags(prefix), &local_tags(suffix), true).is_some()
        {
            finite::expand_member(xml, out, l, scalars);
        } else {
            parameters::expand(xml, out, l);
        }
    });
}

fn valid_name(value: &str) -> bool {
    value.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
    })
}

enum Expansion<'a> {
    Complete,
    Declaration,
    Class(Name, &'a str),
}

// Stop at the first class name so element defaults are looked up on the
// selected annotation. Resuming only on the suffix also avoids rescanning
// text already substituted on the first pass.
fn scan<'a>(text: &mut String, mut rest: &'a str, encoded: bool) -> Option<Expansion<'a>> {
    let mut declaration = false;
    // Once a recipe has slots, percent characters are literal XML data.
    while let Some(at) = rest.find(|ch| ch == '\u{1}' || (!encoded && ch == '%')) {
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
        if let Some(value) = placeholder(text, tail) {
            text.push_str(value);
        } else if !rest.starts_with("%d")
            && let Some(kind) = attribute(text, tail).or_else(|| class_value(text, tail))
        {
            match kind {
                Name::Member | Name::Parameter => {
                    declaration = true;
                    text.push('\u{1}');
                }
                Name::Element => text.push_str(element_slot(text, tail)?),
                _ if declaration => return None,
                _ => return Some(Expansion::Class(kind, tail)),
            }
        } else {
            return None;
        }
        rest = tail;
    }
    text.push_str(rest);
    Some(if declaration {
        Expansion::Declaration
    } else {
        Expansion::Complete
    })
}

// Multiple XML declarations often draw names from the same switch or array.
// Build both name indexes in one pass, only if a class slot needs them.
#[derive(Default)]
struct Candidates {
    standard: BTreeSet<String>,
    qualified: BTreeSet<String>,
}

impl Candidates {
    fn collect(file: &ClassFile) -> Self {
        use crate::wasm::bytecode::annotation::jakarta::Class;
        let standard: BTreeSet<_> = Class::all()
            .filter(|class| matches!(class, Class::Validation(_, false)))
            .filter_map(|class| class.name().rsplit('/').next())
            .collect();
        let mut names = Self::default();
        for name in file.validation_strings().filter(|s| valid_name(s)) {
            if standard.contains(name.as_str()) {
                names.standard.insert(name.clone());
            }
            names.qualified.insert(name);
        }
        for class in file.referenced_classes() {
            if class.starts_with("java/") || class.starts_with("jdk/") {
                continue;
            }
            if let Some(simple) = class.strip_prefix("jakarta/validation/constraints/")
                && !simple.contains(['/', '$'])
                && valid_name(simple)
            {
                names.standard.insert(simple.to_owned());
            }
            let name = class.replace('/', ".");
            if valid_name(&name) {
                names.qualified.insert(name);
            }
        }
        names
    }
}

// Populate one candidate per annotation, even when several positions in
// the same method are configurable. Mapping::combine merges the candidates
// by site, so each parameter can choose a different rule at factory creation.
// Never bind another class slot (e.g. a validator definition) by analogy.
fn constraint_slot(prefix: &str, kind: Name) -> bool {
    matches!(kind, Name::Constraint | Name::ShortConstraint)
        && prefix
            .rsplit_once('<')
            .and_then(|(_, tag)| tag.split_ascii_whitespace().next())
            .and_then(|tag| tag.rsplit(':').next())
            == Some("constraint")
}

fn bind_name(
    prefix: &str,
    kind: Name,
    value: &str,
    mut tail: &str,
    encoded: bool,
) -> Option<String> {
    let mut candidate = String::with_capacity(prefix.len() + value.len() + tail.len());
    candidate.push_str(prefix);
    loop {
        candidate.push_str(value);
        match scan(&mut candidate, tail, encoded)? {
            Expansion::Complete => return Some(candidate),
            Expansion::Class(next, rest)
                if constraint_slot(prefix, kind)
                    && constraint_slot(&candidate, next)
                    && matches!(
                        (kind, next),
                        (Name::Constraint, Name::Constraint)
                            | (Name::ShortConstraint, Name::ShortConstraint)
                    ) =>
            {
                tail = rest;
            }
            _ => return None,
        }
    }
}

// A validator's generic type binds its constraint and implementation
// together. Do not try the product of all annotations and all validators.
// The normal XML parser and definition_error still check each candidate.
fn validator_candidates<R: Read + Seek>(
    prefix: &str,
    kind: Name,
    tail: &str,
    encoded: bool,
    roles: Option<&BTreeSet<String>>,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    use crate::wasm::bytecode::bean_validation::custom::generics;
    // Insert the policy once, then change only the bytes of that slot.
    // A literal percent sign elsewhere in the XML must not create a slot.
    let mut emit = |text: &str, kind: Name, tail: &str, name: Option<&str>| {
        let policy = matches!(kind, Name::IncludeValidators);
        let mut xml = text.to_owned();
        let suffix = if policy {
            xml.push_str("true");
            match scan(&mut xml, tail, encoded) {
                Some(Expansion::Complete) => None,
                Some(Expansion::Class(Name::Validator, rest)) => Some(rest),
                _ => return false,
            }
        } else {
            Some(tail)
        };
        if let Some(rest) = suffix {
            let Some(value) = name else { return false };
            xml.push_str(value);
            if !matches!(scan(&mut xml, rest, encoded), Some(Expansion::Complete)) {
                return false;
            }
        }
        if policy {
            let mut alternate = xml.clone();
            alternate.replace_range(text.len()..text.len() + 4, "false");
            out.insert(alternate);
        }
        out.insert(xml);
        true
    };
    if matches!(kind, Name::IncludeValidators) && emit(prefix, kind, tail, None) {
        return;
    }
    for name in roles.into_iter().flatten() {
        let Some(signature) = generics::resolve(name, l) else {
            continue;
        };
        let value = name.replace('/', ".");
        if matches!(kind, Name::Constraint) {
            let Some(annotation) = signature
                .annotation
                .as_deref()
                .and_then(|a| a.strip_prefix('L')?.strip_suffix(';'))
            else {
                continue;
            };
            let mut xml = format!("{prefix}{}", annotation.replace('/', "."));
            if let Some(Expansion::Class(
                next @ (Name::Validator | Name::IncludeValidators),
                rest,
            )) = scan(&mut xml, tail, encoded)
            {
                emit(&xml, next, rest, Some(&value));
            }
        } else {
            emit(prefix, kind, tail, Some(&value));
        }
    }
}

fn expand<R: Read + Seek>(
    file: &ClassFile,
    names: &OnceCell<Candidates>,
    literal: &str,
    roles: Option<&BTreeSet<String>>,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) {
    let mut text = String::with_capacity(literal.len());
    let encoded = literal.contains('\u{1}');
    let (kind, tail) = match scan(&mut text, literal, encoded) {
        Some(Expansion::Class(kind, tail)) => (kind, tail),
        Some(Expansion::Complete) if text != literal => {
            out.insert(text);
            return;
        }
        Some(Expansion::Declaration) => return expand_declaration(&text, out, l, scalars),
        None if encoded => return finite::expand(literal, out, l, scalars),
        _ => return,
    };
    if matches!(kind, Name::IncludeValidators | Name::Validator) {
        return validator_candidates(&text, kind, tail, encoded, roles, out, l);
    }
    if matches!(kind, Name::Constraint)
        && !constraint_slot(&text, kind)
        && tail.contains("validated-by")
    {
        validator_candidates(&text, kind, tail, encoded, roles, out, l);
    }
    // Never generate a cross product of possible owners and members.
    let mut emit = |value: &str| {
        if let Some(candidate) = bind_name(&text, kind, value, tail, encoded) {
            out.insert(candidate);
        }
    };
    if matches!(kind, Name::Group | Name::Payload) {
        for name in roles.into_iter().flatten() {
            if matches_role(name, kind, l) {
                emit(&name.replace('/', "."));
            }
        }
        return;
    }
    let names = names.get_or_init(|| Candidates::collect(file));
    if matches!(kind, Name::ShortConstraint)
        || (matches!(kind, Name::Constraint) && standard_package(&local_tags(&text)))
    {
        for name in &names.standard {
            emit(name);
        }
        if matches!(kind, Name::ShortConstraint) {
            return;
        }
    }
    for value in &names.qualified {
        match kind {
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
        emit(value);
    }
}

#[cfg(test)]
mod tests {
    use super::placeholder;

    #[test]
    fn class_value_slots_only_match_their_own_parent() {
        use super::{Name, class_value};
        assert!(matches!(
            class_value("<groups><value>A</value> <value>", "</value></groups>"),
            Some(Name::Group)
        ));
        assert!(matches!(
            class_value("<m:payload><m:value>", "</m:value></m:payload>"),
            Some(Name::Payload)
        ));
        assert!(
            class_value("<groups></groups><element name='flags'><value>", "</value>").is_none()
        );
        assert!(matches!(
            class_value(
                "<v:validated-by include-existing-validators='false'><v:value>A</v:value><v:value>",
                "</v:value>"
            ),
            Some(Name::Validator)
        ));
        assert!(class_value("<validated-by-other><value>", "</value>").is_none());
        assert!(class_value("<validated-by><element name='x'><value>", "</value>").is_none());
        assert!(class_value("<groups><value>", "</groups>").is_none());
    }

    #[test]
    fn prefixed_slots_keep_xml_namespace_checks() {
        use super::{Expansion, Settings, mapping_literal, parse, scan};
        let xml = r#"<v:constraint-mappings version="3.1" xmlns:v="https://jakarta.ee/xml/ns/validation/mapping">
            <v:bean class="example.Input"><v:field name="text">
            <v:constraint annotation="jakarta.validation.constraints.Size">
            <v:element name="min"><v:value>%d</v:value></v:element>
            </v:constraint></v:field></v:bean></v:constraint-mappings>"#;
        assert!(mapping_literal(xml));
        assert!(!mapping_literal("v:constraint-mappings.xml"));
        assert!(!mapping_literal("<other name='v:constraint-mappings'/>"));
        let mut candidate = String::new();
        assert!(matches!(
            scan(&mut candidate, xml, false),
            Some(Expansion::Complete)
        ));
        assert_eq!(candidate, xml.replace("%d", "0"));
        let accepted = |input: &str| {
            let mut spec = Settings::default();
            parse(input, spec.beans.as_mut().unwrap(), &mut spec.definitions).is_some()
        };
        assert!(accepted(&candidate));
        assert!(!accepted(&candidate.replace("jakarta.ee", "example.org")));
    }

    #[test]
    fn repeated_rules_do_not_bind_unrelated_class_names() {
        use super::{Name, bind_name};
        let start = "<v:constraint annotation='";
        let tail = "'/></parameter><parameter><v:constraint annotation='\x01'/>";
        let xml = bind_name(start, Name::Constraint, "NotEmpty", tail, true).unwrap();
        assert_eq!(xml.matches("annotation='NotEmpty'").count(), 2);
        for tag in [
            "constraint-definition annotation",
            "bean class",
            "method name",
        ] {
            let tail = format!("'/><{tag}='\x01'/>");
            assert!(bind_name(start, Name::Constraint, "NotEmpty", &tail, true).is_none());
        }
    }

    #[test]
    fn resolve_constraint_before_its_bound_without_expanding_other_names() {
        use super::{Expansion, Name, scan};
        for slot in ["%s", "\u{1}"] {
            let template = format!(
                "<constraint annotation='{slot}'><element name='value'>{slot}</element></constraint>"
            );
            let mut prefix = String::new();
            let Some(Expansion::Class(Name::Constraint, tail)) =
                scan(&mut prefix, &template, slot == "\u{1}")
            else {
                panic!("missing constraint slot");
            };
            let mut other = format!("{prefix}example.Min");
            assert!(scan(&mut other, tail, slot == "\u{1}").is_none());
            prefix.push_str("jakarta.validation.constraints.Min");
            assert!(matches!(
                scan(&mut prefix, tail, slot == "\u{1}"),
                Some(Expansion::Complete)
            ));
            assert!(prefix.contains("name='value'>0</element>"));
            assert!(matches!(
                scan(&mut prefix, "<constraint annotation='%s'/>", false),
                Some(Expansion::Class(..))
            ));
        }
    }

    #[test]
    fn element_slots_respect_fixed_siblings_and_annotation_owner() {
        let prefix = "<constraint annotation='jakarta.validation.constraints.Size'><element name='";
        let tail = "'>%d</element></constraint>";
        assert_eq!(super::element_slot(prefix, tail), Some("min"));
        assert_eq!(
            super::element_slot(
                prefix,
                "'><value>%d</value></element><element name='min'>0</element></constraint>"
            ),
            Some("max")
        );
        let second = format!("{prefix}min'>0</element><element name='");
        assert_eq!(super::element_slot(&second, tail), Some("max"));
        assert_eq!(
            super::element_slot(
                &prefix.replace("jakarta.validation.constraints", "example"),
                tail
            ),
            None
        );
        assert_eq!(
            super::element_slot(prefix, "'>invalid</element></constraint>"),
            None
        );
    }

    #[test]
    fn scalar_slots_require_one_value_and_the_builtin_constraint() {
        let prefix = "<constraint annotation='jakarta.validation.constraints.Size'><element name='min'> <value>";
        let end = "</value> </element>";
        assert_eq!(placeholder(prefix, end), Some("0"));
        assert_eq!(
            placeholder(
                &prefix.replace("jakarta.validation.constraints", "app"),
                end
            ),
            None
        );
        assert_eq!(
            placeholder(prefix, "</value><value>2</value></element>"),
            None
        );
        assert_eq!(placeholder(&format!("{prefix}1</value><value>"), end), None);
        let flags = prefix.replace("Size", "Pattern").replace("min", "flags");
        assert_eq!(
            placeholder(&flags, "</value><value>DOTALL</value></element>"),
            Some("UNIX_LINES")
        );
    }

    #[test]
    fn standard_slots_follow_the_mapping_package() {
        let slot = |package: &str, name: &str| {
            let prefix = format!(
                "<default-package>{package}</default-package><constraint\n annotation='{name}'><element name='regexp'>"
            );
            placeholder(&prefix, "</element>")
        };
        assert_eq!(
            slot("jakarta.validation.constraints", "Pattern"),
            Some(".*")
        );
        assert_eq!(slot("example", "Pattern"), None);
        assert_eq!(
            slot("example", "jakarta.validation.constraints.Pattern"),
            Some(".*")
        );
        assert_eq!(
            slot("jakarta.validation.constraints", "other.Pattern"),
            None
        );
    }
}
