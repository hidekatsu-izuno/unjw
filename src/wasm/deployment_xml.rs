//! Read-only views of fastxml nodes used by the deployment descriptor merger.
use anyhow::{Result, ensure};
use fastxml::{NodeId, NodeType, Parser, XmlDocument, XmlRoNode};

pub fn declaration_label(declaration: &[u8]) -> std::io::Result<Option<String>> {
    use fastxml::event::XmlEvent;
    use std::io;

    let mut label = None;
    let mut scanned = false;
    let result = Parser::from_reader(declaration).for_each_event(|event| {
        if let XmlEvent::Declaration { encoding, .. } = event {
            label.clone_from(encoding);
            scanned = true;
            // End lookahead after fastxml has validated the declaration.
            return Err(io::Error::other("XML declaration scanned").into());
        }
        Ok(())
    });
    if !scanned {
        result.map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    }
    Ok(label)
}

pub(super) struct Document {
    tree: XmlDocument,
    root: NodeId,
    legacy_version: Option<(u8, u8)>,
}

// The merger retains handles to several documents at once while ordering fragments.
#[derive(Clone, Copy)]
pub(super) struct Node<'a> {
    doc: &'a Document,
    id: NodeId,
}

pub(super) fn after_prolog(xml: &str) -> Option<&str> {
    let mut rest = xml.trim_start_matches('\u{feff}').trim_start();
    loop {
        let end = if rest.starts_with("<?") {
            "?>"
        } else if rest.starts_with("<!--") {
            "-->"
        } else {
            return Some(rest);
        };
        rest = rest.split_once(end)?.1.trim_start();
    }
}

impl Document {
    pub fn parse(xml: &str) -> Result<Self> {
        Self::parse_web(xml, None)
    }

    pub fn parse_web(xml: &str, legacy_version: Option<(u8, u8)>) -> Result<Self> {
        // Only web.xml with a recognized Servlet 2.2/2.3 public identifier permits a DTD.
        ensure!(
            legacy_version.is_some()
                || !after_prolog(xml).is_some_and(|s| s.starts_with("<!DOCTYPE")),
            "DTD is not allowed in this descriptor"
        );
        // JSP and descriptor inputs have already been converted to Rust strings.
        // Do not apply the original XML encoding declaration a second time.
        let tree = Parser::from_reader(xml.as_bytes()).parse()?;
        let root = tree.get_root_element_ro()?.id();
        Ok(Self {
            tree,
            root,
            legacy_version,
        })
    }

    pub fn root_element(&self) -> Node<'_> {
        Node {
            doc: self,
            id: self.root,
        }
    }
}

impl<'a> Node<'a> {
    pub fn legacy_version(self) -> Option<(u8, u8)> {
        self.doc.legacy_version
    }

    pub fn view(self) -> XmlRoNode {
        self.doc
            .tree
            .get_node_ro(self.id)
            .expect("immutable descriptor node")
    }

    pub fn children(self) -> impl Iterator<Item = Self> {
        self.view()
            .get_child_nodes()
            .into_iter()
            .map(move |n| Self {
                doc: self.doc,
                id: n.id(),
            })
    }

    pub fn is_element(&self) -> bool {
        self.view().is_element()
    }
    pub fn has_tag_name(self, name: &str) -> bool {
        let view = self.view();
        view.is_element() && view.get_name() == name
    }
    pub fn is_text(&self) -> bool {
        matches!(self.view().get_type(), NodeType::Text | NodeType::CData)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoded_descriptors_keep_java_characters() {
        let xml = "<?xml version='1.0' encoding='Shift_JIS'?><page>〜雪</page>";
        let document = Document::parse(xml).unwrap();
        assert_eq!(
            document.root_element().view().get_content().as_deref(),
            Some("〜雪")
        );
    }
}
