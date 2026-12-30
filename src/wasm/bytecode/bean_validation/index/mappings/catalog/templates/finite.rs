//! Link finite annotation attributes independently. The factory selects each
//! constraint from the union of declarations on a given member.
use super::*;
mod nested;
use crate::java::classfile::ENUM;
use crate::wasm::validation_xml::mappings::{qualify, scalars::Kind};

fn slot(prefix: &str, suffix: &str) -> Option<(usize, String, String)> {
    let prefix = local_tags(prefix);
    let key = member_key(&prefix, &local_tags(suffix), true)?;
    let name = annotation_name(&prefix)?;
    let package = prefix
        .split_once("<default-package>")
        .and_then(|(_, tail)| tail.split_once("</default-package>"))
        .map_or("", |(package, _)| package.trim());
    let owner = qualify(package, name);
    // Nested annotation elements are declared by another annotation type.
    let (before, body) = prefix.rsplit_once("<constraint")?;
    if owner.starts_with("jakarta/validation/constraints/") || !valid_name(&owner.replace('/', "."))
    {
        return None;
    }
    if !body.contains("<annotation>") {
        return Some((before.len(), owner, key.to_owned()));
    }
    let mut path = Vec::new();
    let mut depth = 0usize;
    for tag in body
        .split('<')
        .skip(1)
        .filter_map(|t| t.split_once('>').map(|(head, _)| head))
    {
        if tag.split_whitespace().next() == Some("element") && !tag.ends_with('/') {
            let start = format!("<{tag}>");
            let part = member_key(&start, "</element>", true)?;
            if !valid_name(part) || part.contains('.') {
                return None;
            }
            path.push(part.to_owned());
        } else if tag == "/element" {
            path.pop()?;
        } else if tag == "annotation" {
            depth += 1;
        } else if tag == "/annotation" {
            depth = depth.checked_sub(1)?;
        }
    }
    if path.len() != depth + 1 || path.last()?.as_str() != key {
        return None;
    }
    Some((before.len(), owner, path.join(".")))
}

fn values<R: Read + Seek>(
    owner: &str,
    key: &str,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) -> Option<Vec<String>> {
    let annotation = l.classes.bean_file(owner)?;
    if annotation.access & ANNOTATION == 0 {
        return None;
    }
    let (key, path) = key
        .split_once('.')
        .map_or((key, None), |(key, rest)| (key, Some(rest)));
    let ty = annotation
        .methods
        .iter()
        .find(|m| m.name == key)?
        .descriptor
        .strip_prefix("()")?;
    let dynamic = !owner.starts_with("jakarta/validation/")
        && !matches!(key, "message" | "groups" | "payload")
        && (annotation
            .runtime_annotations(|d| {
                !d.starts_with("Ljava/lang/annotation/") && d != "Ljakarta/validation/Constraint;"
            })
            .ok()?
            .is_empty()
            || crate::wasm::bytecode::bean_validation::custom::supports_xml_overrides(
                &annotation,
                l,
            )?);
    let desc = ty;
    let ty = ty.strip_prefix('[').unwrap_or(ty);
    if desc != ty && !dynamic {
        return None;
    }
    let kind = Kind::descriptor(ty);
    if dynamic
        && kind.is_none()
        && let Some(name) = crate::wasm::validation_xml::mappings::scalars::nested_owner(desc)
        && l.classes
            .bean_file(name)
            .is_some_and(|f| f.access & ANNOTATION != 0)
    {
        let mut types = Scalars::new();
        nested::register(name, l, &mut types, &mut BTreeSet::new())?;
        let placeholder = nested::placeholder(desc, path, &types)?;
        scalars.extend(types);
        let fields = scalars.entry(owner.into()).or_default();
        fields.nested.insert(key.into(), desc.into());
        fields.members.insert(key.into(), Kind::Text);
        return Some(vec![placeholder]);
    }
    if path.is_some() {
        return None;
    }
    let constants = if desc == crate::wasm::validation_xml::mappings::scalars::FLAG_ARRAY {
        Some(
            crate::wasm::validation_xml::mappings::PATTERN_FLAGS
                .iter()
                .map(|s| s.to_string())
                .collect(),
        )
    } else if kind.is_none() {
        let class = l
            .classes
            .bean_file(ty.strip_prefix('L')?.strip_suffix(';')?)?;
        if class.access & ENUM == 0 {
            return None;
        }
        let names: Vec<_> = class
            .fields
            .iter()
            .filter(|f| f.access & ENUM != 0 && f.descriptor == ty)
            .map(|f| f.name.clone())
            .collect();
        if names.is_empty() || !names.iter().all(|n| valid_name(n)) {
            return None;
        }
        Some(names)
    } else {
        None
    };
    // Select each attribute independently when all affected validators
    // and composing descriptors can read the same slots.
    if dynamic {
        let fields = scalars.entry(owner.into()).or_default();
        if fields.members.len() == fields.nested.len() {
            let members: std::collections::BTreeMap<_, _> = annotation
                .methods
                .iter()
                .filter(|m| m.access & (STATIC | SYNTHETIC) == 0 && m.name != "message")
                .filter_map(|m| {
                    let kind = Kind::descriptor(m.descriptor.strip_prefix("()")?)?;
                    // Avoid linking dynamic class lookup just because an
                    // unrelated member has a Class-valued default.
                    (kind != Kind::Class).then(|| (m.name.clone(), kind))
                })
                .collect();
            fields.members.extend(members);
        }
        if desc != ty {
            fields.arrays.insert(key.into(), desc.into());
            fields.members.insert(key.into(), Kind::Text);
        } else if kind == Some(Kind::Class) {
            fields.members.insert(key.into(), Kind::Class);
        }
        if let Some(names) = constants {
            let first = names.first()?.clone();
            fields.members.insert(key.into(), Kind::Text);
            fields
                .enums
                .entry(key.into())
                .or_insert_with(|| names.into_iter().collect());
            return Some(vec![first]);
        }
        return Some(vec![
            match kind? {
                Kind::Boolean => "false",
                Kind::Float
                | Kind::Double
                | Kind::Int
                | Kind::Long
                | Kind::Byte
                | Kind::Short
                | Kind::Char => "0",
                Kind::Class => "java.lang.Object",
                Kind::Text => "",
            }
            .to_owned(),
        ]);
    }
    if ty == "Z" {
        return Some(vec!["true".into(), "false".into()]);
    }
    constants
}

// Fill every slot once, then vary one constraint at a time. The host merges
// matching sites by constraint identity. Retain the surrounding declarations
// so that executable signatures and container structure stay identical.
fn candidates(
    part: &str,
    mut resolve: impl FnMut(&str, &str) -> Option<Vec<String>>,
    out: &mut BTreeSet<String>,
) -> Option<()> {
    let mut base = String::with_capacity(part.len());
    let mut variants = Vec::new();
    let mut start = 0;
    let mut last_constraint = None;
    for (at, _) in part.match_indices('\u{1}') {
        base.push_str(&part[start..at]);
        start = at + 1;
        let tail = &part[start..];
        if let Some(default) = placeholder(&base, tail) {
            base.push_str(default);
            continue;
        }
        let (constraint, owner, key) = slot(&base, tail)?;
        let mut options = resolve(&owner, &key)?.into_iter();
        if options.len() > 1 {
            if last_constraint == Some(constraint) {
                // Two independent enum selections would require a product.
                return None;
            }
            last_constraint = Some(constraint);
        }
        let begin = base.len();
        base.push_str(&options.next()?);
        variants.push((begin..base.len(), options));
    }
    base.push_str(&part[start..]);
    for (range, options) in variants {
        for value in options {
            let mut xml = base.clone();
            xml.replace_range(range.clone(), &value);
            out.insert(xml);
        }
    }
    out.insert(base);
    Some(())
}

pub(super) fn expand_member<R: Read + Seek>(
    xml: &str,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) {
    candidates(xml, |owner, key| values(owner, key, l, scalars), out);
}

pub(super) fn expand<R: Read + Seek>(
    xml: &str,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
    scalars: &mut Scalars,
) {
    if xml.contains("element") {
        declarations::each(xml, |part| expand_member(part, out, l, scalars));
    }
}

#[cfg(test)]
mod tests {
    use super::slot;

    #[test]
    fn element_belongs_to_the_constraint() {
        let start =
            "<v:default-package>example</v:default-package><v:constraint annotation='Rule'>";
        let key = "<v:element name='mode'><v:value>";
        let tail = "</v:value></v:element>";
        assert_eq!(
            slot(&format!("{start}{key}"), tail),
            Some((
                "<default-package>example</default-package>".len(),
                "example/Rule".into(),
                "mode".into()
            ))
        );
        assert!(slot(&format!("{start}<v:annotation>{key}"), tail).is_none());
        let parent = format!("{start}<v:element name='parts'><v:annotation>");
        assert_eq!(
            slot(&format!("{parent}{key}"), tail).unwrap().2,
            "parts.mode"
        );
        assert!(
            slot(
                &format!("{parent}</v:annotation></v:annotation>{key}"),
                tail
            )
            .is_none()
        );
        // The annotation return type distinguishes arrays from scalars.
        assert_eq!(
            slot(
                &format!("{start}{key}"),
                "</v:value><v:value>B</v:value></v:element>"
            )
            .unwrap()
            .2,
            "mode"
        );
    }

    #[test]
    fn separate_rules_grow_by_sum_and_preserve_siblings() {
        let xml = "<v:constraint annotation='A'><v:element name='mode'>\x01</v:element></v:constraint>\
                   <v:constraint annotation='jakarta.validation.constraints.Size'><v:element name='min'>\x01</v:element></v:constraint>\
                   <v:constraint annotation='A'><v:element name='required'>\x01</v:element></v:constraint>";
        let mut out = super::BTreeSet::new();
        super::candidates(
            xml,
            |owner, key| {
                assert_eq!(owner, "A");
                match key {
                    "mode" => Some(vec!["X".into(), "LONG".into(), "短".into()]),
                    "required" => Some(vec!["true".into(), "false".into()]),
                    _ => None,
                }
            },
            &mut out,
        )
        .unwrap();
        assert_eq!(out.len(), 1 + 2 + 1);
        for (mode, flag) in [
            ("X", "true"),
            ("LONG", "true"),
            ("短", "true"),
            ("X", "false"),
        ] {
            assert!(
                out.contains(
                    &xml.replacen('\x01', mode, 1)
                        .replacen('\x01', "0", 1)
                        .replace('\x01', flag)
                )
            );
        }
    }

    #[test]
    fn unresolved_sibling_attributes_do_not_create_partial_candidates() {
        let xml = "<constraint annotation='Rule'><element name='mode'>\x01</element><element name='required'>\x01</element></constraint>";
        let mut out = super::BTreeSet::new();
        assert!(
            super::candidates(xml, |_, _| Some(vec!["A".into(), "B".into()]), &mut out).is_none()
        );
        assert!(out.is_empty());
    }
}
