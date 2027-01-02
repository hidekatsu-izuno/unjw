//! XML Schema value normalization and union member selection.
use super::*;
use fastxml::schema::{
    types::{SimpleType, WhiteSpace},
    xsd::{
        facets::{FacetConstraints, FacetValidator},
        primitive::PrimitiveKind,
    },
};

fn normalize(value: &str, mode: WhiteSpace) -> String {
    match mode {
        WhiteSpace::Preserve => value.to_owned(),
        WhiteSpace::Replace => value.replace(['\t', '\n', '\r'], " "),
        WhiteSpace::Collapse => value
            .split([' ', '\t', '\n', '\r'])
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn builtin(local: &str) -> WhiteSpace {
    match local {
        "string" | "anyType" | "anySimpleType" => WhiteSpace::Preserve,
        "normalizedString" => WhiteSpace::Replace,
        _ => WhiteSpace::Collapse,
    }
}

pub(super) fn simple(ty: Option<&TypeDef>) -> Option<&SimpleType> {
    match ty {
        Some(TypeDef::Simple(s)) => Some(s),
        _ => None,
    }
}

fn mode<'a>(schema: &'a Schema, n: &NsName, mut ty: Option<&'a SimpleType>) -> WhiteSpace {
    if n.namespace_uri.as_ref() == XSD {
        return builtin(&n.local_name);
    }
    for _ in 0..=schema.types_ns.len() {
        let Some(s) = ty else { break };
        if let Some(ws) = s.white_space {
            return ws;
        }
        if s.item_type.is_some() || !s.member_types.is_empty() || !s.inline_members.is_empty() {
            return WhiteSpace::Collapse;
        }
        if let Some(base) = &s.base_ns
            && base.namespace_uri.as_ref() == XSD
        {
            return builtin(&base.local_name);
        }
        ty = simple(schema.simple_base_def(s));
    }
    WhiteSpace::Preserve
}

pub(super) fn accepts(schema: &Schema, n: &NsName, ty: Option<&SimpleType>, value: &str) -> bool {
    let primitive = if n.namespace_uri.as_ref() == XSD {
        PrimitiveKind::from_type_name(&n.local_name)
    } else {
        ty.and_then(|s| PrimitiveKind::resolve(schema, s))
    };
    if primitive.is_some_and(|p| p.validate(value).is_err()) {
        return false;
    }
    if let Some(s) = ty {
        let constraints = FacetConstraints::from_simple_type(schema, s);
        return FacetValidator::new(&constraints).validate(value).is_ok();
    }
    n.namespace_uri.as_ref() == XSD
}

fn union_type<'a>(schema: &'a Schema, mut def: Option<&'a SimpleType>) -> Option<&'a SimpleType> {
    for _ in 0..=schema.types_ns.len() {
        let s = def?;
        if !s.member_ns.is_empty() || !s.inline_members.is_empty() {
            return Some(s);
        }
        def = simple(schema.simple_base_def(s));
    }
    None
}

// A nested union contributes its members in declaration order. Traverse
// iteratively so a deeply nested schema cannot exhaust the host stack.
fn select_member(
    tree: &Tree,
    element: Id,
    schema: &Schema,
    union: &SimpleType,
    value: &str,
) -> Option<(Arc<Info>, String)> {
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![(union, 0)];
    while let Some((s, index)) = stack.pop() {
        if index == 0 && !seen.insert(std::ptr::from_ref(s)) {
            continue;
        }
        let (n, ty, inline) = if index < s.member_ns.len() {
            stack.push((s, index + 1));
            let Some(member) = &s.member_ns[index] else {
                continue;
            };
            (
                member.clone(),
                schema.type_ns(&member.namespace_uri, &member.local_name),
                None,
            )
        } else {
            let Some(member) = s.inline_members.get(index - s.member_ns.len()) else {
                continue;
            };
            stack.push((s, index + 1));
            (
                NsName::new(schema.target_namespace.as_deref().unwrap_or(""), ""),
                None,
                Some(member),
            )
        };
        let def = inline.or_else(|| simple(ty));
        if let Some(nested) = union_type(schema, def) {
            if def.is_some_and(|d| std::ptr::eq(d, nested)) || accepts(schema, &n, def, value) {
                stack.push((nested, 0));
            }
            continue;
        }
        let normalized = normalize(value, mode(schema, &n, def));
        if accepts(schema, &n, def, &normalized) {
            let info = Info::new(schema, n, ty, inline);
            if info.has_qnames() && tree.unbound_qname(element, &normalized).is_some() {
                continue;
            }
            return Some((info, normalized));
        }
    }
    None
}

pub(super) fn typed(
    tree: &Tree,
    element: Id,
    schema: &Schema,
    name: NsName,
    ty: Option<&TypeDef>,
    inline: Option<&SimpleType>,
    value: &str,
) -> (Arc<Info>, String) {
    let def = inline.or_else(|| simple(ty)).or_else(|| match ty {
        Some(TypeDef::Complex(c)) => schema.simple_content_value_type(c),
        _ => None,
    });
    if let Some(union) = union_type(schema, def)
        && let Some(result) = select_member(tree, element, schema, union, value)
    {
        return result;
    }
    let normalized = normalize(value, mode(schema, &name, def));
    (Info::new(schema, name, ty, inline), normalized)
}

impl Tree {
    pub(super) fn typed_content(
        &mut self,
        schema: &Schema,
        id: Id,
        name: NsName,
        ty: Option<&TypeDef>,
    ) {
        if matches!(ty, Some(TypeDef::Complex(c)) if !matches!(c.content,ContentModel::SimpleContent{..}))
        {
            self.nodes[id].schema_type = Some(Info::new(schema, name, ty, None));
            return;
        }
        let mut parts = Vec::new();
        let union = union_type(schema, simple(ty)).is_some();
        let mut raw = Vec::new();
        for child in self.children(id) {
            if let Kind::Characters(doc::XML_TEXT_NODE | doc::XML_CDATA, text) =
                &self.nodes[child].kind
            {
                parts.push(child);
                if union {
                    raw.extend_from_slice(text);
                }
            }
        }
        if union {
            let raw = String::from_utf16_lossy(&raw);
            // Union validation buffers character data until the closing tag.
            let (info, normalized) = typed(self, id, schema, name, ty, None, &raw);
            self.nodes[id].schema_type = Some(info);
            for part in parts {
                self.discard(part);
            }
            if !normalized.is_empty() {
                let text = self.add(Kind::Characters(
                    doc::XML_TEXT_NODE,
                    normalized.encode_utf16().collect(),
                ));
                self.insert(id, text, None);
            }
            return;
        }
        let def = match ty {
            Some(TypeDef::Complex(c)) => schema.simple_content_value_type(c),
            _ => simple(ty),
        };
        let whitespace = mode(schema, &name, def);
        self.nodes[id].schema_type = Some(Info::new(schema, name, ty, None));
        // Emit collapsed whitespace at the start of the next nonempty run.
        // Empty CDATA sections remain visible. Empty text runs disappear.
        let mut started = false;
        let mut pending_space = false;
        for part in parts {
            let Kind::Characters(kind, text) = &mut self.nodes[part].kind else {
                continue;
            };
            match whitespace {
                WhiteSpace::Preserve => continue,
                WhiteSpace::Replace => {
                    for ch in text.iter_mut() {
                        if matches!(*ch, 9 | 10 | 13) {
                            *ch = 32;
                        }
                    }
                }
                WhiteSpace::Collapse => {
                    let mut out = Vec::with_capacity(text.len());
                    for &ch in text.iter() {
                        if matches!(ch, 9 | 10 | 13 | 32) {
                            pending_space = started;
                        } else {
                            if pending_space {
                                out.push(32);
                                pending_space = false;
                            }
                            started = true;
                            out.push(ch);
                        }
                    }
                    *text = out;
                }
            }
            if text.is_empty() && *kind == doc::XML_TEXT_NODE {
                self.discard(part);
            }
        }
    }
}
