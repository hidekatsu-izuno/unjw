//! JSP documents carry tag library bindings on XML elements. Use the same
//! tag tree and bytecode generation as classic JSP, with lexical bindings.
use super::{Library, Page};
use crate::wasm::deployment_xml::{Document, Node};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

fn ignorable(node: Node<'_>) -> bool {
    node.view().get_type() == fastxml::NodeType::Comment
        || (node.is_text()
            && node
                .view()
                .get_content()
                .unwrap_or_default()
                .trim()
                .is_empty())
}

pub(super) fn jsp_namespace(uri: &str) -> bool {
    matches!(
        uri,
        "http://java.sun.com/JSP/Page" | "jakarta.tags.jsp" | "https://jakarta.ee/xml/ns/jakartaee"
    )
}

#[derive(Default)]
pub(super) struct Output {
    implicit_declaration: bool,
    omit: Option<bool>,
    doctype: Option<String>,
}

impl Output {
    fn configure(&mut self, mut attrs: BTreeMap<&str, &str>) -> Result<()> {
        if let Some(value) = attrs.remove("omit-xml-declaration") {
            let omit = match value {
                "yes" | "true" => true,
                "no" | "false" => false,
                _ => bail!("invalid omit-xml-declaration"),
            };
            ensure!(
                self.omit.is_none_or(|old| old == omit),
                "conflicting omit-xml-declaration"
            );
            self.omit = Some(omit);
        }
        if !attrs.is_empty() {
            let root = attrs
                .remove("doctype-root-element")
                .context("missing doctype-root-element")?;
            let system = attrs
                .remove("doctype-system")
                .context("missing doctype-system")?;
            let kind = match attrs.remove("doctype-public") {
                Some(id) => format!(r#"PUBLIC "{id}""#),
                None => "SYSTEM".into(),
            };
            ensure!(attrs.is_empty(), "unsupported jsp:output attribute");
            let decl = format!("<!DOCTYPE {root} {kind} \"{system}\">\n");
            ensure!(
                self.doctype.as_ref().is_none_or(|old| *old == decl),
                "conflicting jsp:output doctype"
            );
            self.doctype = Some(decl);
        }
        Ok(())
    }

    pub(super) fn header(self, content: &str) -> Option<String> {
        if self.omit.unwrap_or(!self.implicit_declaration) {
            return self.doctype;
        }
        let encoding = content
            .split(';')
            .skip(1)
            .filter_map(|p| p.split_once('='))
            .find(|(key, _)| key.trim().eq_ignore_ascii_case("charset"))
            .map(|(_, v)| v.trim().trim_matches('"'))
            .unwrap_or("UTF-8");
        Some(format!(
            "<?xml version=\"1.0\" encoding=\"{encoding}\"?>\n{}",
            self.doctype.unwrap_or_default()
        ))
    }
}

impl Page<'_> {
    pub(super) fn xml(&mut self, text: &str, path: &str, primary: bool) -> Result<()> {
        let doc = Document::parse(text).with_context(|| format!("{path}: invalid JSP document"))?;
        let root = doc.root_element();
        let wrapped = root.has_tag_name("root")
            && jsp_namespace(&root.view().get_namespace_uri().unwrap_or_default());
        if primary {
            self.content_type.get_or_insert_with(|| "text/xml".into());
            self.xml_output.implicit_declaration = !wrapped;
        }
        if wrapped {
            for ns in root.view().get_namespace_declarations() {
                if !matches!(ns.get_prefix(), "" | "jsp") {
                    self.validation.namespace(ns.get_href());
                }
            }
        }
        self.with_namespaces(root, |page| {
            if wrapped {
                page.xml_children(root, path, 0)
            } else {
                page.xml_element(root, path, root.view().line().unwrap_or(1), 0)
            }
        })
    }

    // Only save prefixes redeclared on this element. An unrelated namespace
    // may also shadow an inherited Functions prefix.
    fn with_namespaces<T>(
        &mut self,
        node: Node<'_>,
        apply: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let mut saved = vec![];
        for ns in node.view().get_namespace_declarations() {
            let prefix = ns.get_prefix();
            let old = match self.library(ns.get_href())? {
                Some(lib) => {
                    self.validation.bind(ns.get_href(), lib);
                    self.libraries.insert(prefix.to_owned(), lib)
                }
                None => self.libraries.remove(prefix),
            };
            saved.push((prefix.to_owned(), old));
        }
        let result = apply(self);
        for (prefix, old) in saved.into_iter().rev() {
            if let Some(old) = old {
                self.libraries.insert(prefix, old);
            } else {
                self.libraries.remove(&prefix);
            }
        }
        result
    }

    fn xml_children(&mut self, parent: Node<'_>, path: &str, depth: usize) -> Result<()> {
        if let Some(explicit) = super::conditional::Open::raw_body(&self.open) {
            // jsp:attribute and jsp:body delimit the caller's arguments.
            // Only the contents of the actual body are tag-dependent.
            let wrapped = !explicit && parent.children().find(|n| !ignorable(*n)).is_some_and(|n| {
                n.is_element()
                    && jsp_namespace(&n.view().get_namespace_uri().unwrap_or_default())
                    && matches!(n.view().get_name().as_str(), "attribute" | "body")
            });
            if !wrapped {
                return self.raw_children(parent, path, depth);
            }
        }
        for node in parent.children() {
            if ignorable(node) {
                continue;
            }
            let mut line = node.view().line().unwrap_or(1);
            if node.is_text() {
                self.text(&node.view().get_content().unwrap_or_default(), &mut line, false)
                    .with_context(|| format!("{path}:{line}"))?;
                continue;
            }
            self.with_namespaces(node, |page| page.xml_element(node, path, line, depth + 1))
                .with_context(|| format!("{path}:{line}"))?;
        }
        Ok(())
    }

    // JSP 4.0 §§2.2 and 6.2.3. Keep XML parsing and whitespace rules,
    // but never dispatch actions or interpret EL inside a tag-dependent body.
    fn raw_children(&mut self, parent: Node<'_>, path: &str, depth: usize) -> Result<()> {
        for node in parent.children() {
            if node.is_text() {
                let text = node.view().get_content().unwrap_or_default();
                if !text.trim_matches([' ', '\t', '\r', '\n']).is_empty()
                    || (parent.view().get_name() == "text"
                        && jsp_namespace(&parent.view().get_namespace_uri().unwrap_or_default()))
                {
                    self.literal(&text);
                }
            } else if node.is_element() {
                ensure!(depth < 128, "too many nested JSP XML elements");
                self.markup(node, path, node.view().line().unwrap_or(1), depth + 1, true)?;
            }
        }
        Ok(())
    }

    fn xml_element(&mut self, node: Node<'_>, path: &str, line: usize, depth: usize) -> Result<()> {
        ensure!(depth <= 128, "too many nested JSP XML elements");
        ensure!(node.is_element(), "unexpected JSP XML node");
        let view = node.view();
        let uri = view.get_namespace_uri().unwrap_or_default();
        if !jsp_namespace(&uri) && self.library(&uri)?.is_none() {
            ensure!(
                !uri.starts_with("urn:jsptagdir:")
                    && !uri.starts_with("urn:jsptld:")
                    && !uri.starts_with("jakarta.tags.")
                    && !uri.starts_with("http://java.sun.com/jsp/jstl/"),
                "unsupported tag library {uri}"
            );
            return self.markup(node, path, line, depth, false);
        }
        let name = view.get_name();
        let attributes = view.get_attributes();
        self.validation.attributes(attributes.values().map(String::as_str), true, path, line);
        let attrs: BTreeMap<&str, &str> = attributes
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        if let Some(
            lib @ (Library::Core
            | Library::Formatting
            | Library::Xml
            | Library::Sql
            | Library::Custom(_)),
        ) = self.library(&uri)?
        {
            let tag = view.qname();
            // fastxml returns a local name for a unique attribute and a
            // qualified name for collisions. Keep both distinct from setters.
            let mut attributes = attributes;
            let mut namespaces = BTreeMap::new();
            if matches!(lib, Library::Custom(_)) {
                let element = node.view().into_node();
                attributes = attributes
                    .into_iter()
                    .map(|(mut key, value)| {
                        if let Some((prefix, uri)) = element.get_attribute_ns_info(&key) {
                            if !key.contains(':') {
                                key = format!("{prefix}:{key}");
                            }
                            namespaces.insert(key.clone(), uri);
                        }
                        (key, value)
                    })
                    .collect();
            }
            let ordered = attributes
                .iter()
                .rev()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            self.open_tag(lib, tag.clone(), &name, ordered, true, path, line)?;
            if let Some(bindings) = self.open.last_mut().and_then(|o| o.custom_namespaces()) {
                *bindings = namespaces;
            }
            self.xml_children(node, path, depth)?;
            return self.close_tag(&tag);
        }
        ensure!(
            jsp_namespace(&uri),
            "unsupported JSP element {}",
            view.qname()
        );
        if matches!(
            name.as_str(),
            "element"
                | "attribute"
                | "body"
                | "doBody"
                | "invoke"
                | "useBean"
                | "getProperty"
                | "setProperty"
                | "include"
                | "forward"
                | "param"
        ) {
            let tag = view.qname();
            let ordered = attributes
                .iter()
                .rev()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            if name == "attribute"
                && let Some(&key) = attrs.get("name")
                && let Some((prefix, _)) = key.split_once(':')
                && let Some(bindings) = self.open.last_mut().and_then(|o| o.custom_namespaces())
            {
                let uri = if prefix == "xml" {
                    "http://www.w3.org/XML/1998/namespace".to_owned()
                } else {
                    std::iter::successors(Some(node.view()), |n| n.get_parent())
                        .find_map(|n| {
                            n.get_namespace_declarations()
                                .into_iter()
                                .find(|ns| ns.get_prefix() == prefix)
                                .map(|ns| ns.get_href().to_owned())
                        })
                        .with_context(|| format!("unbound jsp:attribute prefix {prefix}"))?
                };
                bindings.insert(key.to_owned(), uri);
            }
            self.open_action(tag.clone(), &name, ordered, path, line, true)?;
            self.xml_children(node, path, depth)?;
            return self.close_tag(&tag);
        }
        if matches!(name.as_str(), "declaration" | "scriptlet" | "expression") {
            ensure!(
                attrs.is_empty() && node.children().all(|n| n.is_text() || ignorable(n)),
                "invalid JSP scripting element"
            );
            self.validation.script(&name, path, line);
            self.script(&name, &view.get_content().unwrap_or_default())?;
        } else if let Some(kind) = name.strip_prefix("directive.") {
            self.directive(kind, attrs)?;
        } else if name == "output" {
            ensure!(node.children().all(ignorable), "unexpected jsp:output body");
            self.xml_output.configure(attrs)?;
        } else if name == "text" {
            for child in node.children() {
                if child.view().get_type() == fastxml::NodeType::Comment {
                    continue;
                }
                ensure!(child.is_text(), "unexpected element inside jsp:text");
                let mut line = child.view().line().unwrap_or(line);
                let text = child.view().get_content().unwrap_or_default();
                if text.trim().is_empty() {
                    self.literal(&text);
                } else {
                    self.text(&text, &mut line, false)?;
                }
            }
        } else {
            bail!("unsupported JSP element {name}");
        }
        Ok(())
    }

    // Jasper emits local namespace declarations first, then ordinary
    // attributes, each in reverse source order. Only static fragments
    // are XML-quoted. EL results have the same semantics as in body text.
    fn markup(
        &mut self,
        node: Node<'_>,
        path: &str,
        mut line: usize,
        depth: usize,
        raw: bool,
    ) -> Result<()> {
        let view = node.view().into_node();
        let tag = view.qname();
        self.literal("<");
        self.literal(&tag);
        for ns in view.get_namespace_declarations().into_iter().rev() {
            if !raw && (jsp_namespace(ns.get_href()) || self.library(ns.get_href())?.is_some()) {
                continue;
            }
            self.literal(" xmlns");
            if !ns.get_prefix().is_empty() {
                self.literal(":");
                self.literal(ns.get_prefix());
            }
            self.literal("=\"");
            self.quoted_fragment(ns.get_href());
            self.literal("\"");
        }
        for (key, value) in view.get_attributes().into_iter().rev() {
            self.literal(" ");
            if !key.contains(':')
                && let Some((prefix, _)) = view.get_attribute_ns_info(&key)
            {
                self.literal(&prefix);
                self.literal(":");
            }
            self.literal(&key);
            self.literal("=\"");
            if raw {
                self.quoted_fragment(&value);
            } else {
                self.template(&value, &mut line, Self::quoted_fragment, false)?;
            }
            self.literal("\"");
        }
        let empty = if raw {
            node.children().next().is_none()
        } else {
            node.children().all(|child| child.is_text() && ignorable(child))
        };
        if empty {
            self.literal("/>");
        } else {
            self.literal(">");
            if raw {
                self.raw_children(node, path, depth)?;
            } else {
                self.xml_children(node, path, depth)?;
            }
            self.literal("</");
            self.literal(&tag);
            self.literal(">");
        }
        Ok(())
    }

    fn quoted_fragment(&mut self, text: &str) {
        let mut quoted = String::with_capacity(text.len());
        for ch in text.chars() {
            match ch {
                '&' => quoted.push_str("&amp;"),
                '<' => quoted.push_str("&lt;"),
                '>' => quoted.push_str("&gt;"),
                '"' => quoted.push_str("&quot;"),
                '\'' => quoted.push_str("&apos;"),
                _ => quoted.push(ch),
            }
        }
        self.literal(&quoted);
    }
}
