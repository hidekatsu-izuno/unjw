//! Enumeration is a value-space constraint. Keep lexical facets in fastxml,
//! but compare QNames in the distinct scopes of the schema and instance.
use fastxml::{
    XmlRoNode,
    schema::{
        Schema,
        types::{ContentModel, ElementDef, NsName, Particle, SimpleType, TypeDef},
    },
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

const XSD: &str = "http://www.w3.org/2001/XMLSchema";
type Choices = HashSet<Vec<NsName>>;
#[derive(Clone, Default)]
pub(super) struct Facets(HashMap<(String, String), Vec<Option<Vec<NsName>>>>);

fn expand(node: &XmlRoNode, word: &str) -> Option<NsName> {
    let (prefix, local) = word.split_once(':').unwrap_or(("", word));
    if prefix == "xml" {
        return Some(NsName::new("http://www.w3.org/XML/1998/namespace", local));
    }
    let mut current = Some(node.clone());
    while let Some(n) = current {
        for ns in n.get_namespace_declarations() {
            if ns.get_prefix() == prefix {
                return Some(NsName::new(ns.get_href(), local));
            }
        }
        current = n.get_parent();
    }
    prefix.is_empty().then(|| NsName::new("", local))
}

impl Facets {
    pub(super) fn collect(&mut self, root: &XmlRoNode, ns: &str) {
        let mut todo = vec![(root.clone(), String::new())];
        while let Some((node, mut path)) = todo.pop() {
            if node.get_namespace_uri().as_deref() != Some(XSD) {
                continue;
            }
            let name = node.get_name();
            match name.as_str() {
                "annotation" => continue,
                "simpleType" | "complexType" | "element" | "attribute" => {
                    if let Some(n) = node.get_attribute("name") {
                        path.push_str(match name.as_str() {
                            "element" => "/",
                            "attribute" => "/@",
                            _ => "#",
                        });
                        path.push_str(&n);
                    }
                }
                "enumeration" => {
                    if let Some(v) = node.get_attribute("value") {
                        self.0.entry((ns.to_owned(), path)).or_default().push(
                            v.split_ascii_whitespace()
                                .map(|token| expand(&node, token))
                                .collect(),
                        );
                    }
                    continue;
                }
                _ => {}
            }
            for child in node.get_child_nodes() {
                if child.is_element() {
                    todo.push((child, path.clone()))
                }
            }
        }
    }

    pub(super) fn finish(self, mut schema: Schema) -> Option<Grammar> {
        let mut checks = HashMap::new();
        if !self.0.is_empty() {
            let mut names = HashSet::from([NsName::new(XSD, "QName")]);
            loop {
                let before = names.len();
                for (key, ty) in &schema.types_ns {
                    if let TypeDef::Simple(s) = ty
                        && is_qname(s, &names)
                    {
                        names.insert(key.clone());
                    }
                }
                if names.len() == before {
                    break;
                }
            }
            for ((ns, path), values) in self.0 {
                if path.is_empty() {
                    continue;
                }
                let mut found = Vec::new();
                let mut parts = path.split('/');
                let first = parts.next()?;
                let mut ty = if let Some(name) = first.strip_prefix('#') {
                    schema.types_ns.get_mut(&NsName::new(ns.as_str(), name))
                } else {
                    let part = parts.next()?;
                    if let Some(name) = part.strip_prefix('@') {
                        found.extend(
                            schema
                                .attributes_ns
                                .get_mut(&NsName::new(ns.as_str(), name))
                                .and_then(|a| a.inline_type.as_deref_mut()),
                        );
                        None
                    } else {
                        schema
                            .elements_ns
                            .get_mut(&NsName::new(ns.as_str(), part))
                            .and_then(|e| e.inline_type.as_mut())
                    }
                };
                let mut types = Vec::new();
                if let Some(t) = ty.take() {
                    types.push(t)
                }
                for part in parts {
                    let mut next = Vec::new();
                    for t in types {
                        let TypeDef::Complex(c) = t else { continue };
                        if let Some(a) = part.strip_prefix('@') {
                            found.extend(
                                c.attributes
                                    .iter_mut()
                                    .filter(|attr| attr.name == a)
                                    .filter_map(|a| a.inline_type.as_deref_mut()),
                            );
                        } else {
                            match &mut c.content {
                                ContentModel::All(v)
                                | ContentModel::Choice(v)
                                | ContentModel::Sequence(v)
                                | ContentModel::ComplexExtension { elements: v, .. } => {
                                    elements(v, part, &mut next)
                                }
                                _ => {}
                            }
                            if let Some(p) = c.particle.as_mut() {
                                particle(Arc::make_mut(p), part, &mut next);
                            }
                        }
                    }
                    types = next;
                }
                for t in types {
                    if let TypeDef::Simple(s) = t {
                        found.push(s)
                    }
                }
                for s in found {
                    if !s.enumeration.is_empty() && is_qname(s, &names) {
                        let allowed = values.iter().cloned().collect::<Option<Choices>>()?;
                        s.enumeration.clear();
                        // Definitions live in the schema's frozen maps or boxed
                        // children. No keys are inserted or removed after this point.
                        checks.insert(std::ptr::from_ref(s).addr(), allowed);
                    }
                }
            }
        }
        Some(Grammar {
            schema: Arc::new(schema),
            checks,
        })
    }
}

fn is_qname(s: &SimpleType, names: &HashSet<NsName>) -> bool {
    s.base_ns
        .as_ref()
        .or(s.item_ns.as_ref())
        .is_some_and(|n| names.contains(n))
}
fn elements<'a>(v: &'a mut [ElementDef], name: &str, out: &mut Vec<&'a mut TypeDef>) {
    out.extend(
        v.iter_mut()
            .filter(|e| e.name == name)
            .filter_map(|e| e.inline_type.as_mut()),
    );
}
fn particle<'a>(p: &'a mut Particle, name: &str, out: &mut Vec<&'a mut TypeDef>) {
    match p {
        Particle::Element(e) if e.name == name => out.extend(e.inline_type.as_mut()),
        Particle::Sequence { items, .. } | Particle::Choice { items, .. } => {
            for item in items {
                particle(item, name, out)
            }
        }
        Particle::All { elements: v, .. } => elements(v, name, out),
        _ => {}
    }
}

pub(in super::super) struct Grammar {
    pub(super) schema: Arc<Schema>,
    checks: HashMap<usize, Choices>,
}

impl std::ops::Deref for Grammar {
    type Target = Schema;
    fn deref(&self) -> &Schema {
        &self.schema
    }
}
impl Grammar {
    pub(super) fn builtin() -> Self {
        Self {
            schema: Arc::new(Schema::builtin()),
            checks: HashMap::new(),
        }
    }
    pub(super) fn has_checks(&self) -> bool {
        !self.checks.is_empty()
    }
    pub(in super::super) fn accepts(
        &self,
        ty: Option<&TypeDef>,
        inline: Option<&SimpleType>,
        value: &str,
        resolve: impl Fn(&str) -> Option<NsName>,
    ) -> bool {
        if self.checks.is_empty() {
            return true;
        }
        let mut current = ty;
        let mut simple = inline;
        let mut list = false;
        for _ in 0..=self.types_ns.len() + 1 {
            let s = match (simple.take(), current) {
                (Some(s), _) | (_, Some(TypeDef::Simple(s))) => s,
                (_, Some(TypeDef::Complex(c))) => {
                    current = c.base_ns.as_ref().and_then(|n| self.types_ns.get(n));
                    continue;
                }
                _ => break,
            };
            if let Some(choices) = self.checks.get(&std::ptr::from_ref(s).addr()) {
                let Some(tokens) = value
                    .split_ascii_whitespace()
                    .map(&resolve)
                    .collect::<Option<Vec<_>>>()
                else {
                    return false;
                };
                if list {
                    if !tokens
                        .iter()
                        .all(|t| choices.contains(std::slice::from_ref(t)))
                    {
                        return false;
                    }
                } else if !choices.contains(&tokens) {
                    return false;
                }
            }
            list |= s.item_ns.is_some();
            current = s
                .item_ns
                .as_ref()
                .or(s.base_ns.as_ref())
                .and_then(|n| self.types_ns.get(n));
        }
        true
    }
}
