//! Tree navigation over live DOM nodes. Namespace bindings are resolved after mutations.
use unjw_host_wasmtime::MutexExt;
use super::*;

impl Tree {
    pub(super) fn element_from(&self, start: Option<Id>, backwards: bool) -> Option<Id> {
        std::iter::successors(start, |&id| {
            if backwards {
                self.nodes[id].previous
            } else {
                self.nodes[id].next
            }
        })
        .find(|&id| self.nodes[id].code() == doc::ELEMENT)
    }

    pub(super) fn text_run(&self, id: Id) -> Vec<Id> {
        let is_text =
            |id: &Id| matches!(self.nodes[*id].code(), doc::XML_TEXT_NODE | doc::XML_CDATA);
        let mut first = id;
        while let Some(previous) = self.nodes[first].previous.filter(is_text) {
            first = previous;
        }
        std::iter::successors(Some(first), |&at| self.nodes[at].next.filter(is_text)).collect()
    }

    pub(super) fn replace_whole(
        &mut self,
        id: Id,
        value: Option<Vec<u16>>,
        mut edits: Option<&mut Vec<range::Edit>>,
    ) -> i32 {
        let keep = value.as_ref().is_some_and(|value| !value.is_empty());
        // Xerces removes only the receiver for null or empty content.
        let run = if keep { self.text_run(id) } else { vec![id] };
        let mut index = if edits.is_some() {
            self.child_number(run[0])
        } else {
            0
        };
        for adjacent in run {
            if adjacent != id || !keep {
                if let Some(log) = &mut edits
                    && let Some(parent) = self.nodes[adjacent].parent
                {
                    log.push(range::Edit::Remove {
                        parent,
                        child: adjacent,
                        index,
                    });
                }
                self.unlink(adjacent);
            } else {
                if let Some(log) = &mut edits
                    && self.nodes[id].code() == doc::XML_TEXT_NODE
                {
                    log.push(range::Edit::Reset(id));
                }
                index += 1;
            }
        }
        if keep {
            self.set_text(id, value, false);
        }
        i32::from(keep)
    }

    fn namespace_context(&self, id: Id) -> Option<Id> {
        let entry = &self.nodes[id];
        match entry.code() {
            doc::ELEMENT => Some(id),
            doc::DOCUMENT => self.root(id),
            doc::XML_ATTRIBUTE => entry.attribute()?.owner,
            _ => entry
                .parent
                .filter(|&p| self.nodes[p].code() == doc::ELEMENT),
        }
    }

    pub(super) fn namespace_for(&self, id: Id, prefix: Option<&str>) -> Option<Vec<u16>> {
        let mut cursor = self.namespace_context(id);
        while let Some(element) = cursor {
            let entry = &self.nodes[element];
            let name = entry.name()?;
            if name.prefix() == prefix
                && let Some(ns) = &name.namespace
            {
                return Some(ns.encode_utf16().collect());
            }
            for &attr in entry.attributes() {
                let declaration = &self.attribute(attr).name;
                if declaration.namespace.as_deref() == Some(XMLNS_NS)
                    && (prefix.is_none() && declaration.qualified.as_ref() == "xmlns"
                        || declaration.prefix() == Some("xmlns") && declaration.local() == prefix)
                {
                    let value = self.attribute_value(attr);
                    return (!value.is_empty()).then_some(value);
                }
            }
            cursor = entry
                .parent
                .filter(|&p| self.nodes[p].code() == doc::ELEMENT);
        }
        None
    }

    pub(super) fn prefix_for(&self, id: Id, namespace: &str) -> Option<Vec<u16>> {
        let mut cursor = self.namespace_context(id);
        let ns: Vec<u16> = namespace.encode_utf16().collect();
        while let Some(element) = cursor {
            let entry = &self.nodes[element];
            let name = entry.name()?;
            let candidates = name
                .prefix()
                .filter(|_| name.namespace.as_deref() == Some(namespace))
                .into_iter()
                .chain(entry.attributes().iter().filter_map(|&attr| {
                    let declaration = &self.attribute(attr).name;
                    (declaration.namespace.as_deref() == Some(XMLNS_NS)
                        && declaration.prefix() == Some("xmlns")
                        && self.attribute_value(attr) == ns)
                        .then(|| declaration.local())
                        .flatten()
                }));
            // An ancestor declaration may have been shadowed by a nearer element.
            for prefix in candidates {
                if self.namespace_for(id, Some(prefix)).as_ref() == Some(&ns) {
                    return Some(prefix.encode_utf16().collect());
                }
            }
            cursor = entry
                .parent
                .filter(|&p| self.nodes[p].code() == doc::ELEMENT);
        }
        None
    }

    pub(super) fn set_prefix(&mut self, id: Id, prefix: Option<&str>) -> DomResult<()> {
        let name = match &mut self.nodes[id].kind {
            Kind::Element(name, _) => name,
            Kind::Attribute(attr) => &mut attr.name,
            _ => return Ok(()),
        };
        let local = name.local().ok_or(doc::DOM_NAMESPACE_ERR)?;
        let qualified = match prefix.filter(|p| !p.is_empty()) {
            Some(prefix) => format!("{prefix}:{local}"),
            None => local.to_owned(),
        };
        *name = Name::checked(qualified, name.namespace.as_deref(), true)?;
        self.revision += 1;
        Ok(())
    }
}

impl Tree {
    fn lineage(&self, id: Id) -> Vec<Id> {
        let mut path: Vec<_> = std::iter::successors(Some(id), |&id| {
            let entry = &self.nodes[id];
            entry.parent.or_else(|| entry.attribute()?.owner)
        })
        .collect();
        path.reverse();
        path
    }

    fn position(&self, a: Id, b: Id) -> i32 {
        let left = self.lineage(a);
        let right = self.lineage(b);
        let depth = left.iter().zip(&right).take_while(|(l, r)| l == r).count();
        if depth == 0 {
            return 33 | if a < b { 4 } else { 2 };
        }
        if depth == left.len() {
            return 20;
        }
        if depth == right.len() {
            return 10;
        }
        let parent = left[depth - 1];
        let x = left[depth];
        let y = right[depth];
        let attributes = self.nodes[parent].attributes();
        let flag = if attributes.contains(&x) && attributes.contains(&y) {
            32
        } else {
            0
        };
        let first = attributes
            .iter()
            .copied()
            .chain(self.children(parent))
            .find(|&id| id == x || id == y);
        flag | if first == Some(x) { 4 } else { 2 }
    }

    fn equal_nodes(&self, a: Id, other: &Tree, b: Id) -> bool {
        let mut pending = vec![(a, b)];
        while let Some((x, y)) = pending.pop() {
            let l = &self.nodes[x];
            let r = &other.nodes[y];
            if l.code() != r.code()
                || l.node_name() != r.node_name()
                || l.value() != r.value()
                || l.name().and_then(Name::local) != r.name().and_then(Name::local)
                || l.name().and_then(|n| n.namespace.as_ref())
                    != r.name().and_then(|n| n.namespace.as_ref())
                || l.attributes().len() != r.attributes().len()
            {
                return false;
            }
            if l.attribute().is_some() {
                if self.attribute_value(x) != other.attribute_value(y) {
                    return false;
                }
                continue;
            }
            if l.count != r.count {
                return false;
            }
            for &attr in l.attributes() {
                let Some(&matching) = r
                    .attributes()
                    .iter()
                    .find(|&&id| other.nodes[id].node_name() == self.nodes[attr].node_name())
                else {
                    return false;
                };
                pending.push((attr, matching));
            }
            pending.extend(self.children(x).zip(other.children(y)));
        }
        true
    }
}

impl Xml {
    pub(super) fn compare(&self, other: &Xml, position: bool) -> i32 {
        if Arc::ptr_eq(&self.location, &other.location) {
            return i32::from(!position);
        }
        loop {
            let left = self.location();
            let right = other.location();
            let l = Arc::as_ptr(&left.tree);
            let r = Arc::as_ptr(&right.tree);
            // Lock separate document arenas in address order, then recheck adoption.
            if l == r {
                let tree = left.tree.lock_unpoisoned();
                if !self.at_location(&left, &tree) || !other.at_location(&right, &tree) {
                    continue;
                }
                return if position {
                    tree.position(left.id, right.id)
                } else {
                    i32::from(tree.equal_nodes(left.id, &tree, right.id))
                };
            }
            if position {
                return 33 | if l < r { 4 } else { 2 };
            }
            let (first, second) = if l < r {
                (&left, &right)
            } else {
                (&right, &left)
            };
            let first_tree = first.tree.lock_unpoisoned();
            let second_tree = second.tree.lock_unpoisoned();
            let (a, b) = if l < r {
                (&first_tree, &second_tree)
            } else {
                (&second_tree, &first_tree)
            };
            if self.at_location(&left, a) && other.at_location(&right, b) {
                return i32::from(a.equal_nodes(left.id, b, right.id));
            }
        }
    }
}
