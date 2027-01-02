//! Index template candidates by the final step. Only path patterns need to
//! inspect ancestors, and namespace prefixes are resolved once at compile time.
use super::*;
use fastxml::xpath::{Axis, Expr, NodeTest};
use std::collections::{HashSet, hash_map::Entry as CacheEntry};

type Branch = (usize, usize);
pub(super) type Positions = HashMap<Branch, HashSet<(usize, usize)>>;

#[derive(Default)]
pub(super) struct Matches<'a> {
    local: HashMap<Branch, HashSet<usize>>,
    positions: Option<&'a mut Positions>,
    handles: Vec<usize>,
}

impl<'a> Matches<'a> {
    pub(super) fn new(positions: &'a mut Positions) -> Self {
        Self {
            local: HashMap::new(),
            positions: Some(positions),
            handles: Vec::new(),
        }
    }

    // XSLTC StepPattern caches the nth-child iterator on the translet.
    // Retain only the numeric parent/child handles from its first document.
    // DTM includes attributes inline, whereas the snapshot interns them later.
    fn handles(&mut self, doc: &fastxml::XmlDocument) -> Option<&[usize]> {
        if self.handles.is_empty() {
            let mut ordinal = 0;
            for id in 0..doc.node_count() {
                let node = doc.get_node(id)?;
                self.handles.push(ordinal);
                ordinal += 1 + node.get_attributes().len();
            }
        }
        Some(&self.handles)
    }
}

pub(super) struct Filter {
    branch: usize,
    path: Expr,
    namespaces: Values,
}

impl Filter {
    pub(super) fn compile(
        tree: &Tree,
        id: Id,
        pattern: &str,
        branch: usize,
    ) -> Option<(String, Self)> {
        // Relative patterns can begin below any parent. Let XPath count
        // same-name siblings for [1] and last(), not the apply-templates list.
        let path = if pattern.starts_with('/') {
            pattern.to_owned()
        } else {
            format!("//{pattern}")
        };
        let (path, prefixes) = xpath::Compiled::parse(&path, 100, 10)?.into_static()?;
        let Expr::Path(parsed) = &path else {
            return None;
        };
        if !parsed.steps.iter().all(|step| {
            matches!(
                step.axis,
                Axis::Child | Axis::Attribute | Axis::DescendantOrSelf
            )
        }) {
            return None;
        }
        let last = parsed.steps.last()?;
        let name = match &last.node_test {
            NodeTest::Name(name) => name.clone(),
            NodeTest::QName { prefix, local } => format!("{prefix}:{local}"),
            NodeTest::Any => "*".into(),
            NodeTest::Text => "text()".into(),
            NodeTest::Node => "node()".into(),
            NodeTest::Comment => "comment()".into(),
            NodeTest::ProcessingInstruction(_) => "processing-instruction()".into(),
        };
        let key = if matches!(last.axis, Axis::Attribute) {
            format!("@{name}")
        } else {
            name
        };
        let mut namespaces = Values::new();
        for prefix in prefixes {
            let uri = namespace(tree, id, &prefix)?;
            namespaces.insert(prefix, uri);
        }
        Some((
            step(tree, id, &key)?.0,
            Self {
                branch,
                path,
                namespaces,
            },
        ))
    }

    pub(super) fn nodes(&self, doc: &fastxml::XmlDocument) -> Option<Vec<XmlNode>> {
        let mut eval = XPathEvaluator::new(doc);
        eval.register_namespace("xml", XML_NS);
        for (prefix, uri) in &self.namespaces {
            eval.register_namespace(prefix, uri);
        }
        let XPathResult::Nodes(nodes) = eval
            .evaluate_expr_from(&self.path, &doc.document_node())
            .ok()?
        else {
            return None;
        };
        Some(nodes)
    }

    fn matches(
        &self,
        order: usize,
        node: &XmlNode,
        doc: &fastxml::XmlDocument,
        cache: &mut Matches<'_>,
    ) -> Option<bool> {
        let key = (order, self.branch);
        if cache.positions.is_some()
            && let Expr::Path(path) = &self.path
            && let Some(last) = path.steps.last()
            && matches!(last.axis, Axis::Child)
            && matches!(
                last.predicates.as_slice(),
                [fastxml::xpath::Predicate::Position(_)]
            )
        {
            cache.handles(doc)?;
            let handles = &cache.handles;
            let pair =
                |n: &XmlNode| Some((*handles.get(n.get_parent()?.id())?, *handles.get(n.id())?));
            let positions = match cache.positions.as_deref_mut()?.entry(key) {
                CacheEntry::Occupied(hit) => hit.into_mut(),
                CacheEntry::Vacant(slot) => {
                    slot.insert(self.nodes(doc)?.iter().map(pair).collect::<Option<_>>()?)
                }
            };
            return Some(pair(node).is_some_and(|p| positions.contains(&p)));
        }
        let ids = match cache.local.entry(key) {
            CacheEntry::Occupied(hit) => hit.into_mut(),
            CacheEntry::Vacant(slot) => {
                let nodes = self.nodes(doc)?;
                slot.insert(nodes.iter().map(XmlNode::id).collect())
            }
        };
        Some(ids.contains(&node.id()))
    }
}

// A vertical bar in a quoted literal or a predicate belongs to XPath.
pub(super) fn branches(pattern: &str) -> Option<Vec<&str>> {
    let mut branches = Vec::new();
    let mut start = 0;
    let mut quote = None;
    let mut depth = 0usize;
    for (i, ch) in pattern.char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '[' => depth += 1,
            ']' => depth = depth.checked_sub(1)?,
            '|' if depth == 0 => {
                branches.push(pattern[start..i].trim());
                start = i + 1;
            }
            _ => (),
        }
    }
    branches.push(pattern[start..].trim());
    (depth == 0 && quote.is_none() && branches.iter().all(|b| !b.is_empty())).then_some(branches)
}

#[derive(Default)]
pub(super) struct Rules(HashMap<String, Vec<Rule>>);

struct Rule {
    parents: Vec<String>,
    filter: Option<Box<Filter>>,
    precedence: usize,
    priority: f64,
    order: usize,
    body: Arc<[Instruction]>,
}

pub(super) fn step(tree: &Tree, id: Id, key: &str) -> Option<(String, f64)> {
    match key {
        "/" => return Some((key.into(), 0.5)),
        "*" | "@*" | "text()" | "node()" | "comment()" | "processing-instruction()" => {
            return Some((key.into(), -0.5));
        }
        _ => (),
    }
    if let Some(arg) = key
        .strip_prefix("processing-instruction(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let arg = arg.trim();
        let quote = arg.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let target = arg.strip_prefix(quote)?.strip_suffix(quote)?;
        return valid_name(target).then(|| (format!("processing-instruction({target})"), 0.0));
    }
    let (axis, name) = key.strip_prefix('@').map_or(("", key), |name| ("@", name));
    let name = expanded(tree, id, name, true)?;
    let priority = if name.ends_with('*') { -0.25 } else { 0.0 };
    Some((
        if axis.is_empty() {
            name
        } else {
            format!("@{name}")
        },
        priority,
    ))
}

pub(super) fn expanded(tree: &Tree, id: Id, name: &str, wildcard: bool) -> Option<String> {
    let (prefix, local) = split_name(name);
    if local.contains(':') || ((!wildcard || local != "*") && !valid_name(local)) {
        return None;
    }
    let Some(prefix) = prefix else {
        return Some(name.to_owned());
    };
    if !valid_name(prefix) {
        return None;
    }
    let uri = namespace(tree, id, prefix)?;
    Some(format!("{{{uri}}}{local}"))
}

pub(super) fn namespace(tree: &Tree, id: Id, prefix: &str) -> Option<String> {
    let uri = if prefix == "xml" {
        XML_NS.to_owned()
    } else {
        std::iter::successors(Some(id), |&i| tree.nodes[i].parent).find_map(|i| {
            attributes(tree, i)
                .find(|(name, _)| name.prefix() == Some("xmlns") && name.local() == Some(prefix))
                .map(|(_, v)| v)
        })?
    };
    (!uri.is_empty()).then_some(uri)
}

pub(super) fn candidates(node: &XmlNode, mut visit: impl FnMut(&str)) {
    let kind = node.get_type();
    match kind {
        NodeType::Document => return visit("/"),
        NodeType::Namespace => return,
        NodeType::Attribute => (),
        _ => visit("node()"),
    }
    match kind {
        NodeType::Attribute | NodeType::Element => {
            let attr = kind == NodeType::Attribute;
            visit(if attr { "@*" } else { "*" });
            let name = node.get_name();
            if let Some(uri) = node.get_namespace_uri().filter(|s| !s.is_empty()) {
                let axis = if attr { "@" } else { "" };
                visit(&format!("{axis}{{{uri}}}*"));
                visit(&format!("{axis}{{{uri}}}{name}"));
            } else if attr {
                visit(&format!("@{name}"))
            } else {
                visit(&name)
            }
        }
        NodeType::Text | NodeType::CData => visit("text()"),
        NodeType::Comment => visit("comment()"),
        NodeType::ProcessingInstruction => {
            visit("processing-instruction()");
            visit(&format!("processing-instruction({})", node.get_name()));
        }
        _ => (),
    }
}

impl Rule {
    fn matches(&self, node: &XmlNode) -> bool {
        if self.parents.is_empty() {
            return true;
        }
        let mut current = node.clone();
        for step in &self.parents {
            let Some(parent) = current.get_parent() else {
                return false;
            };
            let mut found = false;
            candidates(&parent, |key| found |= key == step);
            if !found {
                return false;
            }
            current = parent;
        }
        true
    }
}

impl Rules {
    pub(super) fn add(
        &mut self,
        tree: &Tree,
        id: Id,
        branch: usize,
        pattern: &str,
        priority: Option<f64>,
        order: usize,
        precedence: usize,
        body: &Arc<[Instruction]>,
    ) -> Option<()> {
        if pattern.contains('[') || pattern.contains("//") {
            let (key, filter) = Filter::compile(tree, id, pattern, branch)?;
            self.0.entry(key).or_default().push(Rule {
                parents: Vec::new(),
                filter: Some(Box::new(filter)),
                precedence,
                priority: priority.unwrap_or(0.5),
                order,
                body: body.clone(),
            });
            return Some(());
        }
        let mut parts = pattern.rsplit('/').map(str::trim);
        let (key, default) = step(tree, id, if pattern == "/" { "/" } else { parts.next()? })?;
        let mut parents = Vec::new();
        if pattern != "/" {
            let mut rest = parts.peekable();
            while let Some(part) = rest.next() {
                if part.is_empty() && rest.peek().is_none() {
                    parents.push("/".into());
                } else {
                    if part.starts_with('@') {
                        return None;
                    }
                    parents.push(step(tree, id, part)?.0);
                }
            }
        }
        let priority = priority.unwrap_or(if parents.is_empty() { default } else { 0.5 });
        let rules = self.0.entry(key).or_default();
        rules.push(Rule {
            parents,
            filter: None,
            precedence,
            priority,
            order,
            body: body.clone(),
        });
        Some(())
    }

    pub(super) fn prepare(&mut self) {
        for rules in self.0.values_mut() {
            // Priorities are finite. Ties go to the last declaration.
            rules.sort_unstable_by(|a, b| {
                (b.precedence, b.priority, b.order)
                    .partial_cmp(&(a.precedence, a.priority, a.order))
                    .unwrap()
            });
            // An unconditional rule shadows only its own import level.
            let mut hidden = None;
            rules.retain(|rule| {
                if hidden == Some(rule.precedence) {
                    return false;
                }
                if rule.parents.is_empty() && rule.filter.is_none() {
                    hidden = Some(rule.precedence);
                }
                true
            });
        }
    }

    pub(super) fn select(
        &self,
        node: &XmlNode,
        doc: &fastxml::XmlDocument,
        cache: &mut Matches<'_>,
        ranks: std::ops::Range<usize>,
    ) -> Option<Option<(&[Instruction], usize)>> {
        let mut failed = false;
        let mut best: Option<&Rule> = None;
        candidates(node, |key| {
            if let Some(rules) = self.0.get(key) {
                for rule in rules {
                    if !ranks.contains(&rule.precedence) {
                        continue;
                    }
                    if best.is_some_and(|r| {
                        (r.precedence, r.priority, r.order)
                            >= (rule.precedence, rule.priority, rule.order)
                    }) {
                        break;
                    }
                    let matched = match &rule.filter {
                        Some(filter) => match filter.matches(rule.order, node, doc, cache) {
                            Some(result) => result,
                            None => {
                                failed = true;
                                return;
                            }
                        },
                        None => rule.matches(node),
                    };
                    if matched {
                        best = Some(rule);
                        break;
                    }
                }
            }
        });
        (!failed).then(|| best.map(|rule| (rule.body.as_ref(), rule.precedence)))
    }
}
