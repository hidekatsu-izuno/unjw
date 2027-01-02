//! Canonical XML over the DOM arena, including enveloped subtree exclusion.

use std::collections::BTreeMap;

use super::*;

pub(super) const INCLUSIVE: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";
const INCLUSIVE_COMMENTS: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315#WithComments";
const EXCLUSIVE: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const EXCLUSIVE_COMMENTS: &str = "http://www.w3.org/2001/10/xml-exc-c14n#WithComments";

#[derive(Clone, Copy)]
pub(super) struct Canonical {
    exclusive: bool,
    comments: bool,
}

impl Canonical {
    pub(super) fn open(uri: &str) -> Option<Self> {
        let (exclusive, comments) = match uri {
            INCLUSIVE => (false, false),
            INCLUSIVE_COMMENTS => (false, true),
            EXCLUSIVE => (true, false),
            EXCLUSIVE_COMMENTS => (true, true),
            _ => return None,
        };
        Some(Self {
            exclusive,
            comments,
        })
    }

    pub(super) fn inclusive() -> Self {
        Self {
            exclusive: false,
            comments: false,
        }
    }

    pub(super) fn write(
        self,
        tree: &Tree,
        root: Id,
        skip: Option<Id>,
        dereference_comments: bool,
    ) -> Option<Vec<u8>> {
        let mut output = String::new();
        let mut inherited = Context::default();
        let mut ancestors: Vec<_> =
            std::iter::successors(tree.entries()[root].parent, |id| tree.entries()[*id].parent).collect();
        for ancestor in ancestors.drain(..).rev() {
            inherited.read_bindings(tree, ancestor)?;
        }
        let mut depth = vec![inherited];
        let mut next = Some(root);
        let mut current = root;
        let mut descending = true;
        while let Some(id) = next {
            let node = &tree.entries()[id];
            if descending {
                if Some(id) == skip {
                    // Skip only the Signature that owns this enveloped transform.
                } else {
                    match &node.kind {
                        Kind::Document | Kind::Dtd(_) => (),
                        Kind::Element(name, _) => {
                            let mut frame = depth.last()?.clone();
                            frame.read_bindings(tree, id)?;
                            self.element(tree, id, name, id == root, &mut frame, &mut output)?;
                            depth.push(frame);
                        }
                        Kind::Characters(kind, value) => {
                            let value = String::from_utf16(value).ok()?;
                            if *kind != doc::XML_COMMENT {
                                escape(&value, false, &mut output);
                            } else if self.comments && dereference_comments {
                                outside_root(tree, id, true, &mut output);
                                output.push_str("<!--");
                                escape_markup(&value, &mut output);
                                output.push_str("-->");
                                outside_root(tree, id, false, &mut output);
                            }
                        }
                        Kind::Instruction(target, value) => {
                            outside_root(tree, id, true, &mut output);
                            output.push_str("<?");
                            output.push_str(target);
                            if !value.is_empty() {
                                output.push(' ');
                                escape_markup(&String::from_utf16(value).ok()?, &mut output);
                            }
                            output.push_str("?>");
                            outside_root(tree, id, false, &mut output);
                        }
                        _ => return None,
                    }
                    if let Some(child) = node.first {
                        next = Some(child);
                        continue;
                    }
                }
                current = id;
            }
            if let Kind::Element(name, _) = &tree.entries()[current].kind
                && Some(current) != skip
            {
                output.push_str("</");
                output.push_str(&name.qualified);
                output.push('>');
                depth.pop()?;
            }
            if current == root {
                break;
            }
            if let Some(sibling) = tree.entries()[current].next {
                next = Some(sibling);
                descending = true;
            } else {
                current = tree.entries()[current].parent?;
                next = Some(current);
                descending = false;
            }
        }
        Some(output.into_bytes())
    }

    fn element(
        self,
        tree: &Tree,
        id: Id,
        name: &Name,
        apex: bool,
        scope: &mut Context,
        output: &mut String,
    ) -> Option<()> {
        let mut attributes = BTreeMap::new();
        let mut used = BTreeMap::new();
        let own = name.prefix().unwrap_or_default();
        if name.local().is_some() {
            let namespace = name.namespace.as_deref().unwrap_or_default().to_owned();
            scope.bindings.insert(own.to_owned(), namespace);
        }
        if own != "xml" {
            if let Some(binding) = scope.bindings.get(own) {
                used.insert(own.to_owned(), binding.clone());
            }
        }
        for attr in tree.entries()[id].attributes().iter().copied() {
            let attribute = tree.attribute(attr);
            let name = &attribute.name;
            if namespace_decl(name).is_some() {
                continue;
            }
            let namespace = name.namespace.as_deref().unwrap_or_default();
            if let Some(prefix) = name.prefix().filter(|prefix| *prefix != "xml") {
                scope
                    .bindings
                    .insert(prefix.to_owned(), namespace.to_owned());
                used.insert(prefix.to_owned(), namespace.to_owned());
            }
            let key = (namespace, name.local().unwrap_or(&name.qualified));
            if attributes
                .insert(
                    key,
                    (
                        name.qualified.to_string(),
                        String::from_utf16(&tree.attribute_value(attr)).ok()?,
                    ),
                )
                .is_some()
            {
                return None;
            }
        }
        if !self.exclusive && apex {
            for (name, value) in &scope.xml_attrs {
                attributes
                    .entry((XML_NS, name))
                    .or_insert_with(|| (format!("xml:{name}"), value.clone()));
            }
        }
        output.push('<');
        output.push_str(&name.qualified);
        let declarations = if self.exclusive {
            &used
        } else {
            &scope.bindings
        };
        for (prefix, namespace) in declarations {
            if prefix == "xml"
                || scope
                    .rendered
                    .get(prefix)
                    .is_some_and(|old| old == namespace)
                || prefix.is_empty() && namespace.is_empty() && !scope.rendered.contains_key(prefix)
            {
                continue;
            }
            if !namespace.is_empty() && !namespace.contains(':') {
                return None;
            }
            output.push_str(" xmlns");
            if !prefix.is_empty() {
                output.push(':');
                output.push_str(prefix);
            }
            output.push_str("=\"");
            escape(namespace, true, output);
            output.push('"');
            scope.rendered.insert(prefix.clone(), namespace.clone());
        }
        for (name, value) in attributes.values() {
            output.push(' ');
            output.push_str(name);
            output.push_str("=\"");
            escape(value, true, output);
            output.push('"');
        }
        output.push('>');
        Some(())
    }
}

#[derive(Clone, Default)]
struct Context {
    bindings: BTreeMap<String, String>,
    rendered: BTreeMap<String, String>,
    xml_attrs: BTreeMap<String, String>,
}

impl Context {
    fn read_bindings(&mut self, tree: &Tree, element: Id) -> Option<()> {
        for &id in tree.entries()[element].attributes() {
            let name = &tree.attribute(id).name;
            if let Some(prefix) = namespace_decl(name) {
                let value = String::from_utf16(&tree.attribute_value(id)).ok()?;
                self.bindings.insert(prefix.to_owned(), value);
            } else if name.namespace.as_deref() == Some(XML_NS) {
                let local = name.local()?;
                let value = String::from_utf16(&tree.attribute_value(id)).ok()?;
                self.xml_attrs.insert(local.to_owned(), value);
            }
        }
        Some(())
    }
}

fn namespace_decl(name: &Name) -> Option<&str> {
    if name.qualified.as_ref() == "xmlns" {
        Some("")
    } else {
        name.qualified.strip_prefix("xmlns:")
    }
}

fn outside_root(tree: &Tree, id: Id, before: bool, output: &mut String) {
    if tree.entries()[id].parent == Some(0) {
        let element_before = std::iter::successors(tree.entries()[id].previous, |previous| {
            tree.entries()[*previous].previous
        })
        .any(|previous| tree.entries()[previous].code() == doc::ELEMENT);
        if before == element_before {
            output.push('\n');
        }
    }
}

fn escape(value: &str, attribute: bool, output: &mut String) {
    for ch in value.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' if !attribute => output.push_str("&gt;"),
            '"' if attribute => output.push_str("&quot;"),
            '\t' if attribute => output.push_str("&#x9;"),
            '\n' if attribute => output.push_str("&#xA;"),
            '\r' => output.push_str("&#xD;"),
            _ => output.push(ch),
        }
    }
}

fn escape_markup(value: &str, output: &mut String) {
    for ch in value.chars() {
        if ch == '\r' {
            output.push_str("&#xD;");
        } else {
            output.push(ch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_xml_orders_attributes_and_uses_the_selected_namespace_scope() {
        let input = br#"<?head start?><r:one xmlns:a="urn:a" xmlns:r="urn:r" xml:lang="jp" z="z" a:b="b"><!--hidden--><r:two n="a&amp;b">&lt;text&gt;</r:two></r:one><?tail end?>"#;
        let document = parse(input, true).unwrap();
        document.with_tree(|_, tree| {
            let entire = Canonical::inclusive().write(tree, 0, None, false).unwrap();
            assert_eq!(
                String::from_utf8(entire).unwrap(),
                "<?head start?>\n<r:one xmlns:a=\"urn:a\" xmlns:r=\"urn:r\" z=\"z\" xml:lang=\"jp\" a:b=\"b\"><r:two n=\"a&amp;b\">&lt;text&gt;</r:two></r:one>\n<?tail end?>",
            );
            let root = tree.root(0).unwrap();
            let subtree = tree.entries()[root].last.unwrap();
            let canonical = Canonical::open(EXCLUSIVE).unwrap().write(tree, subtree, None, false).unwrap();
            assert_eq!(
                String::from_utf8(canonical).unwrap(),
                "<r:two xmlns:r=\"urn:r\" n=\"a&amp;b\">&lt;text&gt;</r:two>",
            );
        });
    }
}
