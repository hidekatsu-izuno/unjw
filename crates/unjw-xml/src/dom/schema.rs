//! Attach XML Schema information to an already decoded, resolver-expanded DOM.
mod hints;
mod instance;
mod types;
mod values;
use super::super::validation::{Diagnostic, Grammar, locations::Span};
use super::*;
use fastxml::schema::{
    Schema,
    types::{ContentModel, DerivationMethod, ElementDef, NsName, TypeDef, WildcardConstraint},
};
pub(super) use types::Info;

const XSD: &str = "http://www.w3.org/2001/XMLSchema";

impl Xml {
    pub(in super::super) fn schema_source(&self) -> Option<Vec<u8>> {
        self.with_tree(|at, tree| {
            let root = if tree.nodes[at.id].code() == doc::ELEMENT {
                at.id
            } else {
                tree.root(at.id)?
            };
            transform::schema_input(tree, root).map(String::into_bytes)
        })
    }

    pub(in super::super) fn apply_schema(&self, schema: &Arc<Grammar>) -> Option<Vec<Diagnostic>> {
        self.with_tree(|at, tree| {
            // In-place DOM validation may start at a nested element.
            let (root, original) = if tree.nodes[at.id].code() == doc::ELEMENT {
                (at.id, Vec::new())
            } else {
                (
                    tree.root(at.id)?,
                    std::mem::take(&mut tree.schema_locations),
                )
            };
            let input = transform::schema_input(tree, root)?;
            let mut errors =
                super::super::validation::diagnostics(input.as_bytes(), schema, &original)?;
            // A recoverable validation error still leaves a usable document.
            tree.annotate(root, schema, &mut errors, &original);
            Some(errors)
        })
    }
}

fn matches_name(name: &Name, local: &str, namespace: Option<&str>) -> bool {
    name.local().unwrap_or(&name.qualified) == local
        && name.namespace.as_deref().unwrap_or("") == namespace.unwrap_or("")
}

fn children(ty: &TypeDef) -> &[ElementDef] {
    let TypeDef::Complex(ty) = ty else { return &[] };
    match &ty.content {
        ContentModel::Sequence(v)
        | ContentModel::All(v)
        | ContentModel::Choice(v)
        | ContentModel::ComplexExtension { elements: v, .. } => v,
        _ => &[],
    }
}

// Extensions inherit the base content model. A restriction replaces it.
// Prefer an explicit declaration over a wildcard anywhere in the chain.
fn child_rule<'a>(
    schema: &'a Schema,
    mut parent: Option<&'a TypeDef>,
    name: &Name,
) -> (Option<&'a ElementDef>, Option<&'a WildcardConstraint>) {
    let mut wildcard = None;
    for _ in 0..=schema.types_ns.len() {
        let Some(ty @ TypeDef::Complex(complex)) = parent else {
            break;
        };
        if let Some(child) = children(ty)
            .iter()
            .find(|child| matches_name(name, &child.name, child.namespace.as_deref()))
        {
            return (Some(child), None);
        }
        if wildcard.is_none() {
            wildcard = complex
                .wildcard
                .as_ref()
                .filter(|w| w.matches(name.namespace.as_deref()));
        }
        if complex.derivation != Some(DerivationMethod::Extension) {
            break;
        }
        parent = complex
            .base_ns
            .as_ref()
            .and_then(|n| schema.type_ns(&n.namespace_uri, &n.local_name));
    }
    (None, wildcard)
}

impl Tree {
    // Resolve against the original DOM, where "xsi" may be an application
    // prefix. The validation serializer reserves it for schema-instance.
    fn qname_value(&self, id: Id, value: &str) -> Option<NsName> {
        let (prefix, local) = split_name(value.trim());
        let uri = match prefix {
            Some("xml") => "http://www.w3.org/XML/1998/namespace".to_owned(),
            _ => match self.namespace_for(id, prefix) {
                Some(v) => String::from_utf16(&v).ok()?,
                None if prefix.is_none() => String::new(),
                None => return None,
            },
        };
        Some(NsName::new(uri, local))
    }

    fn unbound_qname<'a>(&self, id: Id, value: &'a str) -> Option<&'a str> {
        value.split_ascii_whitespace().find_map(|token| {
            let (prefix, _) = token.split_once(':')?;
            self.qname_value(id, token).is_none().then_some(prefix)
        })
    }

    fn qname_error(
        &self,
        schema: &Grammar,
        id: Id,
        ty: Option<&TypeDef>,
        inline: Option<&fastxml::schema::types::SimpleType>,
        value: &str,
    ) -> Option<Arc<str>> {
        if let Some(prefix) = self.unbound_qname(id, value) {
            return Some(Arc::from(format!("Undeclared QName prefix {prefix}")));
        }
        (!schema.accepts(ty, inline, value, |word| self.qname_value(id, word)))
            .then(|| Arc::from(format!("QName '{value}' is not in the enumeration")))
    }

    fn xsi_type(&self, id: Id) -> Option<NsName> {
        let attr = self.nodes[id].attributes().iter().copied().find(|&a| {
            matches_name(
                &self.attribute(a).name,
                "type",
                Some("http://www.w3.org/2001/XMLSchema-instance"),
            )
        })?;
        let value = String::from_utf16(&self.attribute_value(attr)).ok()?;
        self.qname_value(id, &value)
    }

    fn annotate(
        &mut self,
        root: Id,
        schema: &Grammar,
        errors: &mut Vec<Diagnostic>,
        original: &[Span],
    ) {
        let mut starts = original.iter();
        let mut pending: Vec<(Id, Option<&TypeDef>)> = vec![(root, None)];
        while let Some((id, parent)) = pending.pop() {
            if !matches!(self.nodes[id].kind, Kind::Element(..)) {
                continue;
            }
            let Some(Annotation { ty, .. }) =
                self.annotate_element(id, parent, schema, errors, starts.next(), Phase::Document)
            else {
                for child in self.descendants(id) {
                    if matches!(self.nodes[child].kind, Kind::Element(..)) {
                        starts.next();
                    }
                }
                continue;
            };
            let mut child = self.nodes[id].last;
            while let Some(at) = child {
                pending.push((at, ty));
                child = self.nodes[at].previous;
            }
        }
    }

    pub(super) fn annotate_element<'a>(
        &mut self,
        id: Id,
        parent: Option<&'a TypeDef>,
        schema: &'a Grammar,
        errors: &mut Vec<Diagnostic>,
        source: Option<&Span>,
        phase: Phase,
    ) -> Option<Annotation<'a>> {
        let Kind::Element(name, _) = &self.nodes[id].kind else {
            return None;
        };
        let position = source.map(|span| span.start).unwrap_or((-1, -1));
        let local = name.local().unwrap_or(&name.qualified).to_owned();
        let uri = name.namespace.as_deref().unwrap_or("");
        let Some(rule) = child_rule(schema, parent, name)
            .0
            .or_else(|| schema.element_ns(uri, &local))
        else {
            return None;
        };
        let rule = rule
            .ref_ns
            .as_ref()
            .and_then(|n| schema.element_ns(&n.namespace_uri, &n.local_name))
            .unwrap_or(rule);
        let target = schema.target_namespace.as_deref().unwrap_or("");
        let dynamic = self.xsi_type(id).filter(|n| {
            n.namespace_uri.as_ref() == XSD
                || schema.type_ns(&n.namespace_uri, &n.local_name).is_some()
        });
        if let Some(n) = &dynamic {
            let ty = schema.type_ns(&n.namespace_uri, &n.local_name);
            if phase != Phase::End && Info::new(schema, n.clone(), ty, None).blocked(schema, rule) {
                errors.push(Diagnostic {
                    ids: source.and_then(|span| span.ids(false)),
                    position,
                    message: Arc::from(format!(
                        "Element {local} blocks substitution by {}",
                        n.local_name
                    )),
                });
            }
        }
        let inline = dynamic.is_none() && rule.inline_type.is_some();
        let name = dynamic.or_else(|| rule.type_ns.clone()).unwrap_or_else(|| {
            if !inline {
                return NsName::new(XSD, "anyType");
            }
            let mut generated = format!("#AnonType_{local}");
            if let Some(parent) = self.nodes[id]
                .parent
                .and_then(|p| self.nodes[p].schema_type.as_ref())
                && let Some(path) = parent.name.local_name.strip_prefix("#AnonType_")
            {
                generated.push_str(path);
            }
            NsName::new(target, generated)
        });
        let ty = if inline {
            rule.inline_type.as_ref()
        } else {
            schema.type_ns(&name.namespace_uri, &name.local_name)
        };

        let nil = self.instance_nil(id, schema, rule, source, errors, phase);
        if phase != Phase::Start
            && !nil
            && self.nodes[id].first.is_none()
            && let Some(value) = rule.default.as_ref().or(rule.fixed.as_ref())
        {
            let text = self.add(Kind::Characters(
                doc::XML_TEXT_NODE,
                value.encode_utf16().collect(),
            ));
            self.insert(id, text, None);
        }
        if phase == Phase::Start {
            self.nodes[id].schema_type = Some(Info::new(schema, name, ty, None));
        } else {
            self.typed_content(schema, id, name, ty);
            if self.nodes[id]
                .schema_type
                .as_ref()
                .is_some_and(|info| info.has_qnames())
                && let Some(text) = self.text(id)
                && let Some(message) =
                    self.qname_error(schema, id, ty, None, &String::from_utf16_lossy(&text))
            {
                errors.push(Diagnostic {
                    ids: source.and_then(|span| span.ids(true)),
                    position: source.map_or(position, |span| span.end),
                    message,
                });
            }
            if phase == Phase::End {
                return Some(Annotation { ty, nil });
            }
        }
        let mut current = ty;
        let mut seen = std::collections::HashSet::new();
        let mut declared = std::collections::HashSet::new();
        while let Some(TypeDef::Complex(complex)) = current {
            if !seen.insert(std::ptr::from_ref(complex)) {
                break;
            }
            current = complex
                .base_ns
                .as_ref()
                .and_then(|n| schema.type_ns(&n.namespace_uri, &n.local_name));
            for attr in &complex.attributes {
                if !declared.insert((&attr.namespace, &attr.name)) || attr.prohibited {
                    continue;
                }
                let attr = attr
                    .ref_ns
                    .as_ref()
                    .and_then(|n| schema.attribute_ns(&n.namespace_uri, &n.local_name))
                    .unwrap_or(attr);
                let Kind::Element(_, attrs) = &self.nodes[id].kind else {
                    unreachable!()
                };
                let found = attrs.iter().copied().find(|&a| {
                    matches_name(
                        &self.attribute(a).name,
                        &attr.name,
                        attr.namespace.as_deref(),
                    )
                });
                if phase == Phase::Start && found.is_none() && attr.required {
                    errors.push(Diagnostic {
                        ids: source.and_then(|s| s.ids(false)),
                        position,
                        message: format!(
                            "cvc-complex-type.4: Attribute '{}' must appear on element '{}'.",
                            attr.name, local
                        )
                        .into(),
                    });
                }
                let a = if let Some(a) = found {
                    a
                } else if let Some(value) = attr.default.as_ref().or(attr.fixed.as_ref()) {
                    let name = Name::namespaced(
                        Arc::from(attr.name.as_str()),
                        attr.namespace.as_deref().map(Arc::from),
                    );
                    let mut data =
                        Attribute::new(name, Some(value.encode_utf16().collect()), Some(id));
                    data.specified = false;
                    let a = self.add(Kind::Attribute(data));
                    self.insert_sorted(id, a);
                    a
                } else {
                    continue;
                };
                let n = attr.type_ns.clone().unwrap_or_else(|| {
                    if attr.inline_type.is_some() {
                        NsName::new(target, "")
                    } else {
                        NsName::new(XSD, "anySimpleType")
                    }
                });
                let definition = schema.type_ns(&n.namespace_uri, &n.local_name);
                let raw = String::from_utf16_lossy(&self.attribute_value(a));
                let (info, normalized) = values::typed(
                    self,
                    id,
                    schema,
                    n,
                    definition,
                    attr.inline_type.as_deref(),
                    &raw,
                );
                if info.has_qnames()
                    && self.attribute(a).specified
                    && let Some(message) = self.qname_error(
                        schema,
                        id,
                        definition,
                        attr.inline_type.as_deref(),
                        &normalized,
                    )
                {
                    errors.push(Diagnostic {
                        ids: source.and_then(|span| span.ids(false)),
                        position,
                        message,
                    });
                }
                if raw != normalized {
                    let specified = self.attribute(a).specified;
                    self.set_attribute_value(a, Some(normalized.encode_utf16().collect()));
                    self.attribute_mut(a).specified = specified;
                }
                if info.derived(XSD, Some("ID"), 0) {
                    let data = self.attribute_mut(a);
                    data.is_id = true;
                    data.id_registered = true;
                }
                self.nodes[a].schema_type = Some(info);
            }
        }

        Some(Annotation { ty, nil })
    }

    // Inline types have no global name. Follow the declarations on the
    // open SAX path without retaining references into a guest-owned grammar.
    pub(super) fn event_parent<'a>(&self, id: Id, schema: &'a Grammar) -> Option<&'a TypeDef> {
        let mut path = Vec::new();
        let mut at = self.nodes[id].parent?;
        while at != 0 {
            path.push(at);
            at = self.nodes[at].parent?;
        }
        let mut parent = None;
        for at in path.into_iter().rev() {
            let Kind::Element(name, _) = &self.nodes[at].kind else {
                return None;
            };
            let n = &self.nodes[at].schema_type.as_ref()?.name;
            parent = schema.type_ns(&n.namespace_uri, &n.local_name).or_else(|| {
                let rule = child_rule(schema, parent, name).0.or_else(|| {
                    schema.element_ns(
                        name.namespace.as_deref().unwrap_or(""),
                        name.local().unwrap_or(&name.qualified),
                    )
                })?;
                rule.ref_ns
                    .as_ref()
                    .and_then(|r| schema.element_ns(&r.namespace_uri, &r.local_name))
                    .unwrap_or(rule)
                    .inline_type
                    .as_ref()
            });
        }
        parent
    }
    pub(super) fn missing_declaration(
        &self,
        id: Id,
        parent: Option<&TypeDef>,
        schema: &Grammar,
        java8: bool,
    ) -> Option<String> {
        let name = self.nodes[id].name()?;
        if let Some(n) = self.xsi_type(id)
            && (n.namespace_uri.as_ref() == XSD
                || schema.type_ns(&n.namespace_uri, &n.local_name).is_some())
        {
            return None;
        }
        if self.nodes[id].parent == Some(0) {
            return Some(format!(
                "cvc-elt.1{}: Cannot find the declaration of element '{}'.",
                if java8 { "" } else { ".a" },
                name.qualified
            ));
        }
        let wildcard = child_rule(schema, parent, name).1?;
        (wildcard.process_contents==fastxml::schema::types::ProcessContents::Strict).then(||format!("cvc-complex-type.2.4.c: The matching wildcard is strict, but no declaration can be found for element '{}'.",name.qualified))
    }
    pub(super) fn invalid_value(
        &self,
        id: Id,
        schema: &Grammar,
        ty: Option<&TypeDef>,
    ) -> Option<(String, String)> {
        let n = &self.nodes[id].schema_type.as_ref()?.name;
        if matches!(ty, Some(TypeDef::Complex(_))) || n.local_name.as_ref() == "anyType" {
            return None;
        }
        let raw = String::from_utf16_lossy(&self.text(id).unwrap_or_default());
        (!values::accepts(schema, n, values::simple(ty), &raw))
            .then(|| (raw, n.local_name.to_string()))
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phase {
    Document,
    Start,
    End,
}

#[derive(Clone, Copy)]
pub(super) struct Annotation<'a> {
    pub(super) ty: Option<&'a TypeDef>,
    pub(super) nil: bool,
}
