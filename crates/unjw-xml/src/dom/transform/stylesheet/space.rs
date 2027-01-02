//! XSLT 1.0 §3.4. A strip rule changes the transformation's view of
//! the input, never the DOM shared with Java or a subsequent transform.
use super::*;
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct Space {
    names: HashMap<String, (usize, bool)>,
}

impl Space {
    pub(super) fn declare(&mut self, tree: &Tree, id: Id, precedence: usize, strip: bool) -> Option<()> {
        let elements = attr(tree, id, "elements")?;
        let mut names = elements.split_ascii_whitespace().peekable();
        names.peek()?;
        for token in names {
            let key = pattern::expanded(tree, id, token, true)?;
            // Declarations arrive in ascending import precedence.
            self.names.insert(key, (precedence, strip));
        }
        Some(())
    }

    fn strip(&self, name: &Name) -> bool {
        let local = name.local().unwrap_or(&name.qualified);
        let (namespace, exact) = match name.namespace.as_deref() {
            Some(uri) if !uri.is_empty() => (
                self.names.get(&format!("{{{uri}}}*")),
                self.names.get(&format!("{{{uri}}}{local}")),
            ),
            _ => (None, self.names.get(local)),
        };
        // At equal precedence max_by_key takes the last (most specific) rule.
        [self.names.get("*"), namespace, exact]
            .into_iter()
            .flatten()
            .max_by_key(|rule| rule.0)
            .is_some_and(|rule| rule.1)
    }

    pub(super) fn omitted(&self, tree: &Tree, mut root: Id) -> HashSet<Id> {
        let mut omitted = HashSet::new();
        if !self.names.values().any(|&(_, strip)| strip) {
            return omitted;
        }
        while let Some(parent) = tree.nodes[root].parent {
            root = parent;
        }
        let mut stack = vec![(root, false)];
        while let Some((id, mut preserve)) = stack.pop() {
            let strip = if let Kind::Element(name, attrs) = &tree.nodes[id].kind {
                if let Some(&attr) = attrs
                    .iter()
                    .find(|&&a| tree.nodes[a].node_name() == "xml:space")
                {
                    match String::from_utf16_lossy(&tree.attribute_value(attr)).as_str() {
                        "preserve" => preserve = true,
                        "default" => preserve = false,
                        _ => (),
                    }
                }
                !preserve && self.strip(name)
            } else {
                false
            };
            // Adjacent text and CDATA are one XPath text node. If any
            // part has non-whitespace data, preserve the entire run.
            let mut next = tree.nodes[id].first;
            while let Some(child) = next {
                next = tree.nodes[child].next;
                if matches!(tree.nodes[child].kind, Kind::Element(..)) {
                    stack.push((child, preserve));
                } else if strip && is_text(tree, child) {
                    let mut blank = whitespace(tree, child);
                    while let Some(i) = next.filter(|&i| is_text(tree, i)) {
                        blank &= whitespace(tree, i);
                        next = tree.nodes[i].next;
                    }
                    if blank {
                        let mut current = Some(child);
                        while current != next {
                            let i = current.expect("text run");
                            omitted.insert(i);
                            current = tree.nodes[i].next;
                        }
                    }
                }
            }
        }
        omitted
    }
}

fn is_text(tree: &Tree, id: Id) -> bool {
    matches!(
        tree.nodes[id].kind,
        Kind::Characters(doc::XML_TEXT_NODE | doc::XML_CDATA, _)
    )
}
fn whitespace(tree: &Tree, id: Id) -> bool {
    matches!(&tree.nodes[id].kind,Kind::Characters(_,data) if data.iter().all(|v|matches!(v,9|10|13|32)))
}
