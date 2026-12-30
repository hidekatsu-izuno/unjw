//! Discover the annotation graph through declared return types. XML can
//! select values and array lengths, never a new implementation class.
use super::*;
use crate::wasm::validation_xml::mappings::scalars::{Fields, nested_owner, FLAG_ARRAY};

pub(super) fn register<R: Read + Seek>(
    name: &str,
    l: &mut Linker<R>,
    types: &mut Scalars,
    stack: &mut BTreeSet<String>,
) -> Option<()> {
    let owner = format!("@{name}");
    if types.contains_key(&owner) {
        return Some(());
    }
    if stack.len() >= 128 || !stack.insert(owner.clone()) {
        return None;
    }
    let file = l.classes.bean_file(name)?;
    let mut fields = Fields::default();
    for m in &file.methods {
        if m.access & (STATIC | SYNTHETIC) != 0 {
            continue;
        }
        let key = &m.name;
        if !valid_name(key) || key.contains('.') {
            return None;
        }
        let desc = m.descriptor.strip_prefix("()")?;
        let item = desc.strip_prefix('[').unwrap_or(desc);
        if file.annotation_default(m).ok()?.is_some() {
            fields.optional.insert(key.clone());
        }
        let kind = Kind::descriptor(item);
        if kind.is_none() {
            let names = if desc == FLAG_ARRAY {
                crate::wasm::validation_xml::mappings::PATTERN_FLAGS
                    .iter()
                    .map(|name| name.to_string())
                    .collect()
            } else {
                let child = nested_owner(desc)?;
                let class = l.classes.bean_file(child)?;
                if class.access & ANNOTATION != 0 {
                    register(child, l, types, stack)?;
                    fields.nested.insert(key.clone(), desc.to_owned());
                    fields.members.insert(key.clone(), Kind::Text);
                    continue;
                }
                if class.access & ENUM == 0 {
                    return None;
                }
                class
                    .fields
                    .iter()
                    .filter(|f| f.access & ENUM != 0 && f.descriptor == item)
                    .map(|f| f.name.clone())
                    .collect::<BTreeSet<_>>()
            };
            if names.is_empty() || !names.iter().all(|n| valid_name(n)) {
                return None;
            }
            fields.enums.insert(key.clone(), names);
        }
        if desc != item {
            fields.arrays.insert(key.clone(), desc.into());
        }
        fields.members.insert(
            key.clone(),
            if desc == item {
                kind.unwrap_or(Kind::Text)
            } else {
                Kind::Text
            },
        );
    }
    stack.remove(&owner);
    types.insert(owner, fields);
    Some(())
}

// Fill a template hole with one valid example. A whole array may be empty.
// The resulting XML is used only for linking, not as the supplied values.
pub(super) fn placeholder(desc: &str, path: Option<&str>, types: &Scalars) -> Option<String> {
    let fields = types.get(&format!("@{}", nested_owner(desc)?))?;
    if let Some(path) = path {
        let (key, rest) = path
            .split_once('.')
            .map_or((path, None), |(k, r)| (k, Some(r)));
        if let Some(child) = fields.nested.get(key) {
            return placeholder(child, rest, types);
        }
        if rest.is_some() {
            return None;
        }
        return scalar(fields, key);
    }
    if desc.starts_with('[') {
        return Some(String::new());
    }
    let mut xml = String::from("<annotation>");
    for key in fields
        .members
        .keys()
        .filter(|k| !fields.optional.contains(*k))
    {
        let value = if let Some(child) = fields.nested.get(key) {
            placeholder(child, None, types)?
        } else if fields.arrays.contains_key(key) {
            String::new()
        } else {
            scalar(fields, key)?
        };
        xml.push_str(&format!("<element name='{key}'>{value}</element>"));
    }
    xml.push_str("</annotation>");
    Some(xml)
}

fn scalar(fields: &Fields, key: &str) -> Option<String> {
    if let Some(names) = fields.enums.get(key) {
        return names.first().cloned();
    }
    let kind = if let Some(array) = fields.arrays.get(key) {
        Kind::descriptor(&array[1..])?
    } else {
        *fields.members.get(key)?
    };
    Some(
        match kind {
            Kind::Text => "",
            Kind::Boolean => "false",
            Kind::Class => "java.lang.Object",
            _ => "0",
        }
        .to_owned(),
    )
}
