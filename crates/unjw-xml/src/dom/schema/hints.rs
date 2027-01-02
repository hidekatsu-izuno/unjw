//! Walk the instance in document order. A location is only a hint, not a
//! request to load an arbitrary schema mentioned in an attribute.
use super::*;
use fastxml::schema::types::ProcessContents;
use std::collections::{HashMap, HashSet};

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
type Hint = (Option<String>, Option<String>);

impl Tree {
    pub(in super::super) fn event_hint(
        &self,
        id: Id,
        grammar: &Grammar,
        known: &HashSet<String>,
        hints: &mut HashMap<String, String>,
        java8: bool,
    ) -> Option<Hint> {
        self.collect_hints(id, hints);
        let name = self.nodes[id].name()?;
        let ns = name.namespace.as_deref().unwrap_or("");
        if known.contains(ns) {
            return None;
        }
        let (declared, wildcard) = child_rule(grammar, self.event_parent(id, grammar), name);
        let mode = wildcard.map(|w| w.process_contents);
        if (!java8 && mode == Some(ProcessContents::Skip))
            || (mode.is_none() && !(java8 && declared.is_some()))
        {
            return None;
        }
        Some((
            (!ns.is_empty()).then(|| ns.to_owned()),
            hints.get(ns).cloned(),
        ))
    }

    pub(in super::super) fn collect_hints(&self, id: Id, hints: &mut HashMap<String, String>) {
        for &attr in self.nodes[id].attributes() {
            let name = &self.attribute(attr).name;
            if name.namespace.as_deref() != Some(XSI) {
                continue;
            }
            match name.local() {
                Some("schemaLocation") => {
                    let list = String::from_utf16_lossy(&self.attribute_value(attr));
                    let mut words = list.split_ascii_whitespace();
                    while let (Some(ns), Some(uri)) = (words.next(), words.next()) {
                        hints.entry(ns.to_owned()).or_insert_with(|| uri.to_owned());
                    }
                }
                Some("noNamespaceSchemaLocation") => {
                    hints.entry(String::new()).or_insert_with(|| {
                        String::from_utf16_lossy(&self.attribute_value(attr))
                            .trim()
                            .to_owned()
                    });
                }
                _ => {}
            }
        }
    }
}

impl Xml {
    pub(in super::super::super) fn schema_hint(&self) -> Option<Hint> {
        self.with_tree(|at, tree| {
            let root = if tree.nodes[at.id].code() == doc::ELEMENT {
                at.id
            } else {
                tree.root(at.id)?
            };
            let ns = tree.nodes[root].name()?.namespace.as_deref().unwrap_or("");
            let mut hints = HashMap::new();
            tree.collect_hints(root, &mut hints);
            Some(((!ns.is_empty()).then(|| ns.to_owned()), hints.remove(ns)))
        })
    }

    pub(in super::super::super) fn child_hint(
        &self,
        schema: &Schema,
        known: &HashSet<String>,
        ignored: &HashSet<Id>,
        java8: bool,
    ) -> Option<(Id, Hint, bool)> {
        self.with_tree(|at, tree| {
            let root = if tree.nodes[at.id].code() == doc::ELEMENT {
                at.id
            } else {
                tree.root(at.id)?
            };
            let mut hints = HashMap::new();
            let mut stack: Vec<(Id, Option<&TypeDef>)> = vec![(root, None)];
            while let Some((id, parent)) = stack.pop() {
                let Kind::Element(name, _) = &tree.nodes[id].kind else {
                    continue;
                };
                tree.collect_hints(id, &mut hints);
                let ns = name.namespace.as_deref().unwrap_or("");
                let local = name.local().unwrap_or(&name.qualified);
                let (declared, wildcard) = child_rule(schema, parent, name);
                // Java 8 consults the grammar pool before matching even
                // a local declaration in a different namespace.
                let mode = wildcard.map(|w| w.process_contents);
                if !java8 && mode == Some(ProcessContents::Skip) {
                    continue;
                }
                if (mode.is_some() || (java8 && declared.is_some()))
                    && !known.contains(ns)
                    && !ignored.contains(&id)
                {
                    let hint = ((!ns.is_empty()).then(|| ns.to_owned()), hints.remove(ns));
                    return Some((id, hint, mode != Some(ProcessContents::Strict)));
                }
                let Some(rule) = declared.or_else(|| schema.element_ns(ns, local)) else {
                    continue;
                };
                let rule = rule
                    .ref_ns
                    .as_ref()
                    .and_then(|n| schema.element_ns(&n.namespace_uri, &n.local_name))
                    .unwrap_or(rule);
                let ty = tree
                    .xsi_type(id)
                    .and_then(|n| schema.type_ns(&n.namespace_uri, &n.local_name))
                    .or(rule.inline_type.as_ref())
                    .or_else(|| {
                        rule.type_ns
                            .as_ref()
                            .and_then(|n| schema.type_ns(&n.namespace_uri, &n.local_name))
                    });
                let start = stack.len();
                stack.extend(tree.children(id).map(|child| (child, ty)));
                stack[start..].reverse();
            }
            None
        })
    }
}
