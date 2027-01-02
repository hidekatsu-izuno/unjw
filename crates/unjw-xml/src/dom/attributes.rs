use super::{DomResult, Id, Kind, Name, Tree, doc, dtd};

pub(super) struct Attribute {
    pub(super) name: Name,
    pub(super) owner: Option<Id>,
    pub(super) is_id: bool,
    pub(super) specified: bool,
    pub(super) type_name: Option<&'static str>,
    // The ID type stays on adopted attributes. Registration belongs to the document.
    pub(super) id_registered: bool,
    value: Value,
}

#[derive(Clone)]
enum Value {
    Unset,
    Inline(Vec<u16>),
    Children,
}

impl Attribute {
    pub(super) fn new(name: Name, value: Option<Vec<u16>>, owner: Option<Id>) -> Self {
        Self {
            name,
            owner,
            is_id: false,
            specified: true,
            type_name: None,
            id_registered: false,
            value: value.map_or(Value::Unset, Value::Inline),
        }
    }

    pub(super) fn has_inline_value(&self) -> bool {
        matches!(self.value, Value::Inline(_))
    }

    pub(super) fn child_list_len(&self, materialized_count: usize) -> usize {
        // OpenJDK's Attr reports one NodeList slot while using string storage.
        match self.value {
            Value::Unset | Value::Inline(_) => 1,
            Value::Children => materialized_count,
        }
    }

    pub(super) fn detached_copy(&self, retain_id: bool) -> Self {
        Self {
            name: self.name.clone(),
            owner: None,
            is_id: retain_id && self.is_id,
            specified: !retain_id || self.specified,
            type_name: if retain_id { self.type_name } else { None },
            id_registered: false,
            value: self.value.clone(),
        }
    }
}

impl Tree {
    pub(super) fn attribute(&self, id: Id) -> &Attribute {
        self.nodes[id].attribute().expect("DOM attribute")
    }

    pub(super) fn attribute_mut(&mut self, id: Id) -> &mut Attribute {
        let Kind::Attribute(attribute) = &mut self.nodes[id].kind else {
            unreachable!("DOM attribute");
        };
        attribute
    }

    pub(super) fn attribute_value(&self, id: Id) -> Vec<u16> {
        match &self.attribute(id).value {
            Value::Unset => Vec::new(),
            Value::Inline(value) => value.clone(),
            Value::Children => self
                .children(id)
                .filter_map(|child| self.nodes[child].value())
                .flatten()
                .copied()
                .collect(),
        }
    }

    pub(super) fn set_attribute_value(&mut self, id: Id, value: Option<Vec<u16>>) {
        while let Some(first) = self.nodes[id].first {
            self.unlink(first);
        }
        let attribute = self.attribute_mut(id);
        attribute.specified = true;
        attribute.id_registered = attribute.is_id && attribute.owner.is_some();
        attribute.value = value.map_or(Value::Unset, Value::Inline);
    }

    pub(super) fn materialize_attribute(&mut self, id: Id) {
        let Kind::Attribute(attribute) = &mut self.nodes[id].kind else {
            return;
        };
        if attribute.has_inline_value()
            && let Value::Inline(data) = std::mem::replace(&mut attribute.value, Value::Children)
        {
            let text = self.add(Kind::Characters(doc::XML_TEXT_NODE, data));
            self.insert(id, text, None);
        }
    }

    pub(super) fn prepare_attribute_children(&mut self, id: Id) {
        self.materialize_attribute(id);
        self.attribute_mut(id).value = Value::Children;
    }

    pub(super) fn find_attribute(
        &self,
        element: Id,
        query: &str,
        namespace: Option<&str>,
        aware: bool,
    ) -> Option<Id> {
        let attributes = self.nodes[element].attributes();
        if !aware {
            let index = attributes.partition_point(|&id| {
                self.attribute(id)
                    .name
                    .qualified
                    .encode_utf16()
                    .lt(query.encode_utf16())
            });
            let id = *attributes.get(index)?;
            return (self.attribute(id).name.qualified.as_ref() == query).then_some(id);
        }
        let namespace = namespace.filter(|value| !value.is_empty());
        attributes.iter().copied().find(|&id| {
            let name = &self.attribute(id).name;
            name.namespace.as_deref() == namespace
                && name.local().unwrap_or(&name.qualified) == query
        })
    }

    pub(super) fn set_named_attribute(
        &mut self,
        element: Id,
        name: Name,
        value: Option<Vec<u16>>,
        aware: bool,
    ) {
        let old = self.find_attribute(
            element,
            name.local().unwrap_or(&name.qualified),
            name.namespace.as_deref(),
            aware,
        );
        if let Some(old) = old {
            if !aware || self.attribute(old).name.local().is_some() {
                if aware && name.qualified != self.attribute(old).name.qualified {
                    self.remove_attribute(element, old, true);
                    self.attribute_mut(old).name = name;
                    self.insert_attribute(element, old);
                }
                self.set_attribute_value(old, value);
                return;
            }
            self.remove_attribute(element, old, false);
        }
        let attribute = self.add(Kind::Attribute(Attribute::new(name, value, Some(element))));
        self.insert_sorted(element, attribute);
    }

    pub(super) fn remove_attribute(&mut self, element: Id, attribute: Id, clear_id: bool) {
        self.attributes_mut(element).retain(|&id| id != attribute);
        let attribute = self.attribute_mut(attribute);
        attribute.owner = None;
        attribute.id_registered = false;
        attribute.specified = true;
        if clear_id {
            attribute.is_id = false;
            let name = attribute.name.clone();
            self.restore_defaults(element, Some(&name));
        }
    }

    // Xerces copies default attributes from the document's element definition
    // when creating an element or removing one of its declared attributes.
    pub(super) fn restore_defaults(&mut self, element: Id, removed: Option<&Name>) {
        let Some(lists) = self.children(0).find_map(|id| match &self.nodes[id].kind {
            Kind::Dtd(info) if info.kind == doc::XML_DOCTYPE => Some(info.attributes.clone()),
            _ => None,
        }) else {
            return;
        };
        let Kind::Element(name, _) = &self.nodes[element].kind else {
            return;
        };
        let Some(rules) = lists.get(name.qualified.as_ref()) else {
            return;
        };
        let aware = name.local().is_some();
        for rule in rules {
            let Some(value) = &rule.default else { continue };
            if removed.is_some_and(|old| old.qualified != rule.name)
                || self
                    .find_attribute(element, &rule.name, None, false)
                    .is_some()
            {
                continue;
            }
            let name = if let Some(old) = removed {
                old.clone()
            } else if aware {
                Name::namespaced(rule.name.clone(), None)
            } else {
                Name::plain(rule.name.clone())
            };
            let mut attr =
                Attribute::new(name, Some(value.encode_utf16().collect()), Some(element));
            attr.specified = false;
            let id = self.add(Kind::Attribute(attr));
            self.insert_sorted(element, id);
        }
    }

    pub(super) fn apply_declarations(
        &mut self,
        element: Id,
        attrs: &mut Vec<Id>,
        rules: &[dtd::AttributeRule],
        deferred: bool,
        mut make_name: impl FnMut(std::sync::Arc<str>, bool) -> Name,
    ) {
        for rule in rules {
            let id = attrs
                .iter()
                .copied()
                .find(|&id| self.attribute(id).name.qualified == rule.name);
            let id = if let Some(id) = id {
                if rule.kind != "CDATA" {
                    let text = String::from_utf16_lossy(&self.attribute_value(id));
                    let normalized = dtd::normalize(rule.kind, text);
                    self.set_attribute_value(id, Some(normalized.encode_utf16().collect()));
                }
                id
            } else if let Some(value) = &rule.default {
                let name = make_name(rule.name.clone(), true);
                let mut attr =
                    Attribute::new(name, Some(value.encode_utf16().collect()), Some(element));
                attr.specified = false;
                let id = self.add(Kind::Attribute(attr));
                attrs.push(id);
                id
            } else {
                continue;
            };
            let attr = self.attribute_mut(id);
            attr.type_name = Some(rule.kind);
            attr.is_id = rule.kind == "ID";
            attr.id_registered = attr.is_id;
        }
        if deferred {
            // In OpenJDK's deferred builder, a reverse pass carries the most
            // recent declared type over undeclared attributes. The ID flag
            // is still determined independently for every attribute.
            let mut last = None;
            for &id in attrs.iter().rev() {
                let attr = self.attribute_mut(id);
                last = attr.type_name.or(last);
                attr.type_name = last;
            }
        }
    }

    fn attributes_mut(&mut self, element: Id) -> &mut Vec<Id> {
        let Kind::Element(_, attributes) = &mut self.nodes[element].kind else {
            unreachable!("attribute owner is an element");
        };
        attributes
    }

    pub(super) fn set_parsed_attributes(&mut self, element: Id, mut attributes: Vec<Id>) {
        attributes.sort_by(|left, right| {
            self.attribute(*left)
                .name
                .qualified
                .encode_utf16()
                .cmp(self.attribute(*right).name.qualified.encode_utf16())
        });
        *self.attributes_mut(element) = attributes;
    }

    pub(super) fn append_copied_attribute(&mut self, owner: Id, attribute: Id) {
        self.attributes_mut(owner).push(attribute);
        self.attribute_mut(attribute).owner = Some(owner);
    }

    pub(super) fn insert_sorted(&mut self, element: Id, attribute: Id) {
        let name = &self.attribute(attribute).name.qualified;
        let index = self.nodes[element].attributes().partition_point(|&id| {
            self.attribute(id)
                .name
                .qualified
                .encode_utf16()
                .lt(name.encode_utf16())
        });
        self.attributes_mut(element).insert(index, attribute);
    }

    fn insert_attribute(&mut self, element: Id, attribute: Id) {
        self.attribute_mut(attribute).owner = Some(element);
        self.insert_sorted(element, attribute);
    }

    pub(super) fn attach_attribute(&mut self, element: Id, id: Id, aware: bool) -> DomResult<Option<Id>> {
        if self.nodes[id].code() == doc::DOCUMENT {
            return Err(doc::DOM_WRONG_DOCUMENT_ERR);
        }
        let attribute = self.nodes[id].attribute().ok_or(doc::DOM_HIERARCHY_ERR)?;
        if let Some(owner) = attribute.owner {
            return if owner == element {
                Ok(Some(id))
            } else {
                Err(doc::DOM_INUSE_ATTRIBUTE_ERR)
            };
        }
        let name = &attribute.name;
        let qualified = name.qualified.clone();
        let replaced = self.find_attribute(
            element,
            if aware {
                name.local().unwrap_or(&qualified)
            } else {
                &qualified
            },
            name.namespace.as_deref(),
            aware,
        );
        if let Some(replaced) = replaced {
            self.remove_attribute(element, replaced, false);
        }
        let previous = replaced.or_else(|| {
            // DOM Level 2 insertion compares the namespace and local name first.
            // Different expanded names can share a qualified name in Xerces.
            self.find_attribute(element, &qualified, None, false)
        });
        self.insert_attribute(element, id);
        Ok(previous)
    }

    pub(super) fn edit_attributes(
        &mut self,
        element: Id,
        op: i32,
        attribute: Option<Id>,
        name: Option<&str>,
        namespace: Option<&str>,
        is_id: bool,
    ) -> DomResult<Option<Id>> {
        if matches!(op, doc::DOM_ATTACH_ATTRIBUTE | doc::DOM_ATTACH_ATTRIBUTE_NS) {
            return self.attach_attribute(
                element,
                attribute.ok_or(doc::DOM_HIERARCHY_ERR)?,
                op == doc::DOM_ATTACH_ATTRIBUTE_NS,
            );
        }
        let found = if matches!(op, doc::DOM_DETACH_ATTRIBUTE | doc::DOM_MARK_ID_NODE) {
            attribute.filter(|&id| {
                self.nodes[id]
                    .attribute()
                    .is_some_and(|attr| attr.owner == Some(element))
            })
        } else if let Some(name) = name {
            let aware = matches!(op, doc::DOM_REMOVE_NAMED_ITEM_NS | doc::DOM_MARK_ID_NS);
            self.find_attribute(element, name, namespace, aware)
        } else {
            None
        };
        let found = found.ok_or(doc::DOM_NOT_FOUND_ERR)?;
        if matches!(
            op,
            doc::DOM_MARK_ID | doc::DOM_MARK_ID_NS | doc::DOM_MARK_ID_NODE
        ) {
            let attr = self.attribute_mut(found);
            attr.is_id = is_id;
            attr.id_registered = is_id;
            Ok(None)
        } else {
            self.remove_attribute(element, found, true);
            Ok(Some(found))
        }
    }

    pub(super) fn element_by_id(&self, document: Id, value: &[u16]) -> Option<Id> {
        self.descendants(document).find(|&element| {
            self.nodes[element]
                .attributes()
                .iter()
                .any(|&id| self.attribute(id).id_registered && self.attribute_value(id) == value)
        })
    }
}
