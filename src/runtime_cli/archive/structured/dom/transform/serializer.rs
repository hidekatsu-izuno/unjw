//! JAXP serialization with namespace fixup and lexical XML preservation.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::{super::*, Options};
use crate::runtime_cli::archive::structured::output::Encoding;

type Namespaces = BTreeMap<String, String>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Xml,
    Html,
    Text,
}

struct Output<'a> {
    validator_output: bool,
    validation_alias: Option<String>,
    text: String,
    method: Method,
    encoding: Encoding,
    version11: bool,
    indent: usize,
    doctype: Option<(&'a str, Option<&'a str>)>,
    cdata_elements: Vec<&'a str>,
    next_prefix: u32,
}

struct Frame {
    name: String,
    namespaces: Namespaces,
    indent_children: bool,
    preserve: bool,
    cdata: bool,
    raw: bool,
}

pub(super) fn serialize(
    tree: &Tree,
    root: Id,
    dom_source: bool,
    options: &Options,
) -> Option<(String, Encoding)> {
    render(tree, root, dom_source, options, false)
}

pub(super) fn schema_input(tree: &Tree, root: Id) -> Option<String> {
    let mut options = Options::default();
    options.properties.insert("method".into(), "xml".into());
    render(tree, root, true, &options, true).map(|(text, _)| text)
}

fn render(
    tree: &Tree,
    root: Id,
    dom_source: bool,
    options: &Options,
    validating: bool,
) -> Option<(String, Encoding)> {
    let document = tree.nodes[root].code() == doc::DOCUMENT;
    let kind = match options.explicit("method") {
        Some("xml") => Method::Xml,
        Some("html") => Method::Html,
        Some("text") => Method::Text,
        Some(_) => return None,
        None => {
            let first = if document {
                tree.root(root)
            } else {
                Some(root)
            };
            if first.is_some_and(|node| {
                matches!(&tree.nodes[node].kind, Kind::Element(name, _) if name.namespace.is_none() && name.qualified.eq_ignore_ascii_case("html"))
            }) {
                Method::Html
            } else {
                Method::Xml
            }
        }
    };
    let version = if document && (dom_source || tree.metadata.declared_version) {
        &tree.metadata.version
    } else {
        options
            .explicit("version")
            .unwrap_or(if kind == Method::Html { "4.0" } else { "1.0" })
    };
    if kind == Method::Xml && !matches!(version, "1.0" | "1.1") {
        return None;
    }
    // JDK-8230359: identical inputs should not acquire different declarations
    // depending on whether they came through DOMSource or StreamSource.
    let label = options.explicit("encoding").unwrap_or("UTF-8");
    let (label, encoding) =
        Encoding::open(label).map_or(("UTF-8", Encoding::Utf8), |encoding| (label, encoding));
    let standalone = options
        .explicit("standalone")
        .filter(|value| matches!(*value, "yes" | "no"))
        .or_else(|| match (document, tree.metadata.standalone) {
            (true, Some(true)) => Some("yes"),
            (true, Some(false)) => Some("no"),
            _ => None,
        });
    let indent = options
        .explicit("indent")
        .unwrap_or(if kind == Method::Html { "yes" } else { "no" })
        == "yes";
    let indent_size = options
        .explicit("{http://xml.apache.org/xslt}indent-amount")
        .and_then(|amount| amount.parse::<usize>().ok())
        .unwrap_or(4);
    let mut output = Output {
        validator_output: options.validator_output,
        validation_alias: validating.then(|| {
            let prefixes: std::collections::HashSet<_> = tree
                .nodes
                .iter()
                .filter_map(|node| {
                    if let Kind::Attribute(a) = &node.kind {
                        declaration_prefix(&a.name)
                    } else {
                        None
                    }
                })
                .collect();
            let mut alias = String::from("unjwXsi");
            while prefixes.contains(alias.as_str()) {
                alias.push('_');
            }
            alias
        }),
        text: String::new(),
        method: kind,
        encoding,
        version11: version == "1.1",
        indent: if indent && kind != Method::Text {
            indent_size
        } else {
            0
        },
        doctype: options
            .explicit("doctype-system")
            .map(|system| (system, options.explicit("doctype-public"))),
        cdata_elements: options
            .explicit("cdata-section-elements")
            .unwrap_or_default()
            .split_whitespace()
            .collect(),
        next_prefix: 0,
    };
    if kind == Method::Xml && options.explicit("omit-xml-declaration") != Some("yes") {
        write!(
            output.text,
            "<?xml version=\"{version}\" encoding=\"{label}\""
        )
        .ok()?;
        if let Some(standalone) = standalone {
            write!(output.text, " standalone=\"{standalone}\"").ok()?;
        }
        output.text.push_str("?>");
    }
    if kind == Method::Text {
        for id in std::iter::once(root).chain(tree.descendants(root)) {
            if let Kind::Characters(doc::XML_TEXT_NODE | doc::XML_CDATA, value) =
                &tree.nodes[id].kind
            {
                output.text.push_str(&String::from_utf16_lossy(value));
            }
        }
    } else {
        output.walk(tree, root, options)?;
    }
    if output.indent != 0 && !output.text.is_empty() && !output.text.ends_with('\n') {
        output.text.push('\n');
    }
    Some((output.text, encoding))
}

impl Output<'_> {
    fn walk(&mut self, tree: &Tree, root: Id, options: &Options) -> Option<()> {
        let mut inherited = Namespaces::new();
        let mut inherited_preserve = false;
        let ancestors: Vec<_> =
            std::iter::successors(tree.nodes[root].parent, |id| tree.nodes[*id].parent).collect();
        for ancestor in ancestors.into_iter().rev() {
            read_namespaces(tree, ancestor, &mut inherited)?;
            inherited_preserve = whitespace(tree, ancestor, inherited_preserve);
        }
        let mut available = vec![inherited];
        let mut frames: Vec<Frame> = Vec::new();
        let mut cursor = root;
        let mut entering = true;
        loop {
            let node = &tree.nodes[cursor];
            // LS skips the wrapper for both FILTER_SKIP and FILTER_REJECT.
            // Descendants still participate in the output and namespace fixup.
            if options.omitted.contains(&cursor) {
                if entering && let Some(child) = node.first {
                    cursor = child;
                    continue;
                }
            } else if entering {
                let parent = frames.last();
                let parent_indent = parent.is_some_and(|parent| parent.indent_children);
                if parent_indent
                    || (self.indent != 0
                        && frames.is_empty()
                        && self.text.ends_with('>')
                        && self.method == Method::Html)
                {
                    self.line(frames.len());
                }
                match &node.kind {
                    Kind::Element(name, _) => {
                        let mut scope = available.last()?.clone();
                        let mut visible =
                            parent.map_or_else(Namespaces::new, |frame| frame.namespaces.clone());
                        let preserve = whitespace(
                            tree,
                            cursor,
                            parent.map_or(inherited_preserve, |frame| frame.preserve),
                        );
                        let frame = self.start_element(
                            tree,
                            cursor,
                            name,
                            &mut scope,
                            &mut visible,
                            preserve,
                        )?;
                        let empty = node.first.is_none();
                        let void = self.method == Method::Html
                            && name.namespace.is_none()
                            && html_void(&frame.name);
                        if empty && self.method == Method::Xml {
                            self.text.push_str("/>");
                        } else {
                            self.text.push('>');
                            if empty && !void {
                                self.close(&frame.name);
                            }
                        }
                        if !empty {
                            available.push(scope);
                            frames.push(frame);
                        }
                    }
                    Kind::Characters(format, value) => {
                        let value = String::from_utf16(value).ok()?;
                        let cdata =
                            *format == doc::XML_CDATA || parent.is_some_and(|frame| frame.cdata);
                        if *format == doc::XML_COMMENT {
                            if value.contains("--") || value.ends_with('-') {
                                return None;
                            }
                            self.text.push_str("<!--");
                            self.verbatim(&value)?;
                            self.text.push_str("-->");
                        } else if parent.is_some_and(|frame| frame.raw) {
                            self.verbatim(&value)?;
                        } else if cdata && self.method == Method::Xml && !value.is_empty() {
                            self.cdata(&value)?;
                        } else {
                            self.escape(&value, false)?;
                        }
                    }
                    Kind::Instruction(target, value) => {
                        let value = String::from_utf16(value).ok()?;
                        if !valid_name(target)
                            || target.eq_ignore_ascii_case("xml")
                            || value.contains("?>")
                        {
                            return None;
                        }
                        self.text.push_str("<?");
                        self.verbatim(target)?;
                        if !value.is_empty() {
                            self.text.push(' ');
                            self.verbatim(&value)?;
                        }
                        self.text.push_str("?>");
                    }
                    Kind::Dtd(info) if info.kind == doc::XML_ENTITY_REFERENCE => {
                        self.text.push('&');
                        self.verbatim(&info.name)?;
                        self.text.push(';');
                    }
                    Kind::Dtd(_) | Kind::Document | Kind::Fragment => (),
                    Kind::Attribute(_) | Kind::Vacant => return None,
                }
                if let Some(child) = node.first {
                    cursor = child;
                    continue;
                }
            } else if matches!(node.kind, Kind::Element(..)) {
                let frame = frames.pop()?;
                if frame.indent_children {
                    self.line(frames.len());
                }
                if self.method != Method::Html
                    || node.name()?.namespace.is_some()
                    || !html_void(&frame.name)
                {
                    self.close(&frame.name);
                }
                available.pop();
            }
            if cursor == root {
                return Some(());
            }
            if let Some(next) = node.next {
                cursor = next;
                entering = true;
            } else {
                cursor = node.parent?;
                entering = false;
            }
        }
    }

    fn start_element(
        &mut self,
        tree: &Tree,
        id: Id,
        name: &Name,
        scope: &mut Namespaces,
        rendered: &mut Namespaces,
        preserve: bool,
    ) -> Option<Frame> {
        let mut declarations = declarations(tree, id)?;
        scope.extend(
            declarations
                .iter()
                .map(|(prefix, namespace)| (prefix.clone(), namespace.clone())),
        );
        // The fastxml validator looks for the literal attribute xsi:type.
        // Reserve that prefix in the validation copy, including when the
        // document uses it for application names or the type QName itself.
        const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
        let alias = self
            .validation_alias
            .as_ref()
            .filter(|_| scope.get("xsi").is_some_and(|ns| ns != XSI))
            .cloned();
        let alias = alias.as_deref();
        if let Some(alias) = alias
            && let Some(uri) = declarations.remove("xsi")
        {
            declarations.insert(alias.to_owned(), uri);
        }
        let mut used = Namespaces::new();
        let (prefix, local) = split_name(&name.qualified);
        let prefix = prefix.unwrap_or_default();
        let namespace = name.namespace.as_deref().or_else(|| {
            (name.local().is_none() || prefix == "xml")
                .then(|| scope.get(prefix).map(String::as_str))
                .flatten()
        });
        let namespace = namespace.unwrap_or_default().to_owned();
        let prefix = if prefix == "xsi" {
            alias.unwrap_or(prefix)
        } else {
            prefix
        };
        self.bind(prefix, &namespace, rendered, &mut declarations, &mut used)?;
        let qualified = if Some(prefix) == alias {
            format!("{prefix}:{local}")
        } else {
            name.qualified.to_string()
        };

        let mut attributes = Vec::new();
        for &attribute in tree.nodes[id].attributes() {
            let name = &tree.attribute(attribute).name;
            // The OpenJDK StreamValidatorHelper forwards element names but
            // reports no ordinary attributes to its TransformerHandler.
            // Keep the original attributes until after schema validation.
            if self.validator_output || declaration_prefix(name).is_some() {
                continue;
            }
            let (existing, local) = split_name(&name.qualified);
            let namespace = name
                .namespace
                .as_deref()
                .or_else(|| existing.and_then(|prefix| scope.get(prefix).map(String::as_str)));
            let attribute_name =
                if let Some(namespace) = namespace.filter(|value| !value.is_empty()) {
                    let existing = if self.validation_alias.is_some() && namespace == XSI {
                        Some("xsi")
                    } else if existing == Some("xsi") {
                        alias.or(existing)
                    } else {
                        existing
                    };
                    let prefix = match existing
                        .filter(|prefix| used.get(*prefix).is_none_or(|value| value == namespace))
                    {
                        Some(prefix) => prefix.to_owned(),
                        None if namespace == XML_NS => "xml".to_owned(),
                        None => self.attribute_prefix(namespace, scope, &declarations, &used),
                    };
                    self.bind(&prefix, namespace, rendered, &mut declarations, &mut used)?;
                    format!("{prefix}:{local}")
                } else if existing == Some("xml") {
                    name.qualified.to_string()
                } else if existing.is_some() {
                    return None;
                } else {
                    name.qualified.to_string()
                };
            let mut value = String::from_utf16(&tree.attribute_value(attribute)).ok()?;
            if attribute_name == "xsi:type"
                && let Some(alias) = alias
                && let Some(local) = value.trim().strip_prefix("xsi:")
            {
                value = format!("{alias}:{local}");
            }
            attributes.push((attribute_name, value));
        }
        if self.validation_alias.is_none() {
            scope.extend(
                declarations
                    .iter()
                    .map(|(prefix, namespace)| (prefix.clone(), namespace.clone())),
            );
        }
        if let Some((system, public)) = self.doctype.take() {
            self.text.push_str("<!DOCTYPE ");
            self.verbatim(&qualified)?;
            if let Some(public) = public {
                self.text.push_str(" PUBLIC ");
                self.literal(public)?;
                self.text.push(' ');
            } else {
                self.text.push_str(" SYSTEM ");
            }
            self.literal(system)?;
            self.text.push('>');
            if self.indent != 0 {
                self.text.push('\n');
            }
        }
        self.text.push('<');
        self.verbatim(&qualified)?;
        for (prefix, namespace) in declarations {
            if prefix == "xml" {
                continue;
            }
            self.text.push_str(" xmlns");
            if !prefix.is_empty() {
                self.text.push(':');
                self.verbatim(&prefix)?;
            }
            self.text.push_str("=\"");
            self.escape(&namespace, true)?;
            self.text.push('"');
            rendered.insert(prefix, namespace);
        }
        for (name, value) in attributes {
            self.text.push(' ');
            self.verbatim(&name)?;
            self.text.push_str("=\"");
            self.escape(&value, true)?;
            self.text.push('"');
        }
        let indent_children = self.indent != 0
            && !preserve
            && tree.nodes[id].first.is_some()
            && !tree.children(id).any(|child| {
                matches!(
                    tree.nodes[child].kind,
                    Kind::Characters(doc::XML_TEXT_NODE | doc::XML_CDATA, _)
                )
            });
        let cdata = self.cdata_elements.iter().any(|entry| {
            let element_namespace = (!namespace.is_empty()).then_some(namespace.as_str());
            match (
                entry
                    .strip_prefix('{')
                    .and_then(|name| name.split_once('}')),
                element_namespace,
            ) {
                (Some((uri, name)), Some(namespace)) => uri == namespace && name == local,
                (None, None) => *entry == local,
                _ => false,
            }
        });
        let raw = self.method == Method::Html
            && name.namespace.is_none()
            && ["script", "style"]
                .iter()
                .any(|value| qualified.eq_ignore_ascii_case(value));
        Some(Frame {
            name: qualified,
            namespaces: std::mem::take(rendered),
            indent_children,
            preserve,
            cdata,
            raw,
        })
    }

    fn bind(
        &self,
        prefix: &str,
        namespace: &str,
        rendered: &Namespaces,
        declarations: &mut Namespaces,
        used: &mut Namespaces,
    ) -> Option<()> {
        if prefix == "xml" && !matches!(namespace, XML_NS | "")
            || prefix != "xml" && !prefix.is_empty() && namespace.is_empty()
            || prefix == "xmlns"
        {
            return None;
        }
        if prefix != "xml" {
            let effective = declarations
                .get(prefix)
                .or_else(|| rendered.get(prefix))
                .map(String::as_str)
                .unwrap_or_default();
            if effective != namespace {
                declarations.insert(prefix.to_owned(), namespace.to_owned());
            }
            used.insert(prefix.to_owned(), namespace.to_owned());
        }
        Some(())
    }

    fn attribute_prefix(
        &mut self,
        namespace: &str,
        scope: &Namespaces,
        declarations: &Namespaces,
        used: &Namespaces,
    ) -> String {
        if let Some((prefix, _)) = declarations.iter().chain(scope).find(|(prefix, value)| {
            !prefix.is_empty()
                && *value == namespace
                && used
                    .get(*prefix)
                    .is_none_or(|previous| previous == namespace)
                && declarations
                    .get(*prefix)
                    .is_none_or(|declared| declared == namespace)
        }) {
            return prefix.clone();
        }
        loop {
            let prefix = format!("ns{}", self.next_prefix);
            self.next_prefix += 1;
            if !scope.contains_key(&prefix)
                && !declarations.contains_key(&prefix)
                && !used.contains_key(&prefix)
            {
                return prefix;
            }
        }
    }

    fn close(&mut self, name: &str) {
        self.text.push_str("</");
        self.text.push_str(name);
        self.text.push('>');
    }

    fn line(&mut self, depth: usize) {
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
        self.text
            .extend(std::iter::repeat_n(' ', depth.saturating_mul(self.indent)));
    }

    fn escape(&mut self, text: &str, attribute: bool) -> Option<()> {
        for ch in text.chars() {
            match ch {
                '&' => self.text.push_str("&amp;"),
                '<' => self.text.push_str("&lt;"),
                '>' if !attribute => self.text.push_str("&gt;"),
                '"' if attribute => self.text.push_str("&quot;"),
                '\r' => self.text.push_str("&#13;"),
                '\n' if attribute => self.text.push_str("&#10;"),
                '\t' if attribute => self.text.push_str("&#9;"),
                ch => {
                    if !valid_character(ch, self.version11) {
                        return None;
                    }
                    if (self.version11 && restricted(ch)) || !self.encoding.can_encode(ch) {
                        write!(self.text, "&#{};", ch as u32).ok()?;
                    } else {
                        self.text.push(ch);
                    }
                }
            }
        }
        Some(())
    }

    fn verbatim(&mut self, text: &str) -> Option<()> {
        if !text.chars().all(|ch| {
            valid_character(ch, self.version11)
                && !(self.version11 && restricted(ch))
                && self.encoding.can_encode(ch)
        }) {
            return None;
        }
        self.text.push_str(text);
        Some(())
    }

    fn literal(&mut self, text: &str) -> Option<()> {
        let quote = if !text.contains('"') {
            '"'
        } else if !text.contains('\'') {
            '\''
        } else {
            return None;
        };
        self.text.push(quote);
        self.verbatim(text)?;
        self.text.push(quote);
        Some(())
    }

    fn cdata(&mut self, text: &str) -> Option<()> {
        let mut run_start = 0;
        for (index, ch) in text.char_indices() {
            if !valid_character(ch, self.version11) {
                return None;
            }
            if ch == '\r' || self.version11 && restricted(ch) || !self.encoding.can_encode(ch) {
                self.cdata_run(&text[run_start..index]);
                write!(self.text, "&#{};", ch as u32).ok()?;
                run_start = index + ch.len_utf8();
            }
        }
        self.cdata_run(&text[run_start..]);
        Some(())
    }

    fn cdata_run(&mut self, text: &str) {
        if !text.is_empty() {
            self.text.push_str("<![CDATA[");
            self.text.push_str(&text.replace("]]>", "]]]]><![CDATA[>"));
            self.text.push_str("]]>");
        }
    }
}

fn read_namespaces(tree: &Tree, node: Id, into: &mut Namespaces) -> Option<()> {
    into.extend(declarations(tree, node)?);
    Some(())
}

fn declarations(tree: &Tree, id: Id) -> Option<Namespaces> {
    let mut scope = Namespaces::new();
    for &attribute in tree.nodes[id].attributes() {
        let name = &tree.attribute(attribute).name;
        if let Some(prefix) = declaration_prefix(name) {
            scope.insert(
                prefix.to_owned(),
                String::from_utf16(&tree.attribute_value(attribute)).ok()?,
            );
        }
    }
    Some(scope)
}

fn declaration_prefix(name: &Name) -> Option<&str> {
    if name.qualified.as_ref() == "xmlns" {
        Some("")
    } else {
        name.qualified.strip_prefix("xmlns:")
    }
}

fn whitespace(tree: &Tree, id: Id, inherited: bool) -> bool {
    let value = tree
        .find_attribute(id, "space", Some(XML_NS), true)
        .or_else(|| tree.find_attribute(id, "xml:space", None, false));
    match value
        .map(|id| tree.attribute_value(id))
        .and_then(|value| String::from_utf16(&value).ok())
        .as_deref()
    {
        Some("preserve") => true,
        Some("default") => false,
        _ => inherited,
    }
}

fn valid_character(ch: char, xml11: bool) -> bool {
    matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
        || xml11 && matches!(ch, '\u{1}'..='\u{1f}')
}

fn restricted(ch: char) -> bool {
    matches!(ch, '\u{1}'..='\u{8}' | '\u{b}'..='\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'..='\u{84}' | '\u{86}'..='\u{9f}')
}

fn html_void(name: &str) -> bool {
    [
        "area", "base", "basefont", "br", "col", "frame", "hr", "img", "input", "isindex", "link",
        "meta", "param",
    ]
    .iter()
    .any(|candidate| name.eq_ignore_ascii_case(candidate))
}
