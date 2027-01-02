//! Indexes are local to a single input snapshot, even for a reused Transformer.
use super::*;
use fastxml::xpath::{
    Expr,
    lexer::{Lexer, Token},
};
use std::{borrow::Cow, cell::OnceCell};

type Index = HashMap<String, Vec<XmlNode>>;
pub(super) struct Keys(HashMap<String, OnceCell<Index>>);

pub(super) struct Declaration {
    paths: Vec<pattern::Filter>,
    value: Expr,
    namespaces: Values,
}

fn independent(s: &str) -> Option<()> {
    // XSLT 1.0 forbids key() and variable references in both attributes.
    let tokens = Lexer::new(s).tokenize().ok()?;
    (!tokens
        .windows(2)
        .any(|w| matches!(w,[Token::Name(n),Token::LeftParen] if n=="key"))
        && !tokens.contains(&Token::Dollar))
    .then_some(())
}

impl Declaration {
    pub(super) fn compile(tree: &Tree, id: Id) -> Option<(String, Self)> {
        if children(tree, id).next().is_some() {
            return None;
        }
        let name = pattern::expanded(tree, id, &attr(tree, id, "name")?, false)?;
        let pattern = attr(tree, id, "match")?;
        let value = attr(tree, id, "use")?;
        independent(&pattern)?;
        independent(&value)?;
        let (value, prefixes) = xpath::Compiled::parse(&value, 100, 10)?.into_static()?;
        let mut namespaces = Values::new();
        for prefix in prefixes {
            let uri = pattern::namespace(tree, id, &prefix)?;
            namespaces.insert(prefix, uri);
        }
        let mut paths = vec![];
        for (i, branch) in pattern::branches(&pattern)?.into_iter().enumerate() {
            let (kind, filter) = pattern::Filter::compile(tree, id, branch, i)?;
            // XSLTC builds a key over the descendant axis. Attribute
            // patterns are valid but do not contribute any entries.
            if !kind.starts_with('@') {
                paths.push(filter);
            }
        }
        Some((
            name,
            Self {
                paths,
                value,
                namespaces,
            },
        ))
    }

    fn populate(&self, doc: &fastxml::XmlDocument, index: &mut Index) -> Option<()> {
        let mut eval = XPathEvaluator::new(doc);
        eval.register_namespace("xml", XML_NS);
        for (prefix, uri) in &self.namespaces {
            eval.register_namespace(prefix, uri);
        }
        for path in &self.paths {
            for node in path.nodes(doc)? {
                let value = eval.evaluate_expr_from(&self.value, &node).ok()?;
                each_value(value, |key| {
                    index.entry(key).or_default().push(node.clone())
                });
            }
        }
        Some(())
    }
}

fn each_value(value: XPathResult, mut visit: impl FnMut(String)) {
    if let XPathResult::Nodes(nodes) = value {
        for node in nodes {
            visit(node.get_content().unwrap_or_default());
        }
    } else {
        visit(value.to_string_value());
    }
}

fn unique(nodes: &mut Vec<XmlNode>) {
    nodes.sort_unstable_by_key(XmlNode::id);
    nodes.dedup_by_key(|n| n.id());
}

impl Keys {
    pub(super) fn new(sheet: &Sheet) -> Self {
        Self(
            sheet
                .keys
                .keys()
                .map(|k| (k.clone(), OnceCell::new()))
                .collect(),
        )
    }

    pub(super) fn find(
        &self,
        run: &Run,
        doc: &fastxml::XmlDocument,
        name: String,
        value: XPathResult,
    ) -> Option<(Cow<'_, [XmlNode]>, bool)> {
        let name = match split_name(&name) {
            (Some(p), local) => format!("{{{}}}{local}", run.sheet.namespaces.get(p)?),
            _ => name,
        };
        let slot = self.0.get(&name)?;
        if slot.get().is_none() {
            let mut index = Index::new();
            for declaration in run.sheet.keys.get(&name)? {
                declaration.populate(doc, &mut index)?;
            }
            for nodes in index.values_mut() {
                unique(nodes);
            }
            slot.set(index).ok()?;
        }
        let index = slot.get()?;
        // key('group', @k)[1] is common in grouping. Borrow the bucket
        // until the positional filter selects one node, even for a large group.
        if !matches!(&value,XPathResult::Nodes(nodes) if nodes.len()!=1) {
            return Some((
                Cow::Borrowed(
                    index
                        .get(&value.to_string_value())
                        .map(Vec::as_slice)
                        .unwrap_or_default(),
                ),
                false,
            ));
        }
        let mut hits = 0;
        let mut found = Vec::new();
        let mut seen = std::collections::HashSet::new();
        each_value(value, |key| {
            if let Some(nodes) = index.get(&key) {
                hits += 1;
                if seen.insert(key) {
                    found.extend_from_slice(nodes);
                }
            }
        });
        if seen.len() > 1 {
            unique(&mut found);
        }
        Some((Cow::Owned(found), hits > 1))
    }
}
