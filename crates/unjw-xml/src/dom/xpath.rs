//! Evaluate a compiled expression on a snapshot of the current Java DOM.
//! Keep result nodes alive through their original locations, including after detach.
use unjw_host_wasmtime::MutexExt;
mod bindings;
use super::*;
use fastxml::xpath::lexer::{Lexer, Token};
use fastxml::{
    DocumentBuilder,
    xpath::{Expr, XPathEvaluator, XPathResult, XPathValue, parse_xpath},
};
use std::collections::HashMap;

// Resolve prefixes against the Java NamespaceContext at compile time. Once
// published, the expression no longer refers to that mutable Java object.
pub(super) struct Compiled {
    pub(super) expr: Expr,
    dynamic: bool,
    names: Vec<String>,
    bindings: Mutex<Vec<String>>,
}
impl Compiled {
    // XSLT match patterns cannot depend on run-time variable bindings.
    pub(super) fn into_static(self) -> Option<(Expr, Vec<String>)> {
        (!self.dynamic).then_some((self.expr, self.names))
    }


    pub(super) fn parse(s: &str, op_limit: i32, group_limit: i32) -> Option<Self> {
        let mut names = Vec::new();
        let (mut ops, mut groups) = (0, 0);
        let tokens = Lexer::new(s).tokenize().ok()?;
        let dynamic = tokens.iter().any(|t| matches!(t, Token::Dollar))
            || tokens
                .windows(2)
                .any(|w| matches!(w,[Token::Name(n),Token::LeftParen] if n.contains(':')));
        for token in tokens {
            use Token::*;
            match &token {
                LeftParen => groups += 1,
                Slash | DoubleSlash | At | Asterisk | LeftBracket | Pipe | Plus | Minus
                | Equals | NotEquals | LessThan | LessOrEqual | GreaterThan | GreaterOrEqual
                | And | Or | Div | Mod => ops += 1,
                _ => {}
            }
            if (op_limit > 0 && ops > op_limit) || (group_limit > 0 && groups > group_limit) {
                return None;
            }
            if let Token::Name(name) = token
                && let Some((prefix, _)) = name.split_once(':')
                && prefix != "xml"
                && !names.iter().any(|n| n == prefix)
            {
                names.push(prefix.to_string());
            }
        }
        Some(Self {
            expr: parse_xpath(s).ok()?,
            dynamic,
            names,
            bindings: Mutex::default(),
        })
    }
}

fn evaluate(root: &Xml, compiled: &Compiled, mode: i32) -> Option<(XPathValue, Vec<Xml>)> {
    root.with_tree(|at, tree| {
        let (document, mut ids, context_key, context_element) = snapshot(at, tree)?;

        let mut context = document.get_node(context_key)?;
        let mut evaluator = XPathEvaluator::new(&document);
        evaluator.register_namespace("xml", XML_NS);
        for (p, u) in compiled
            .names
            .iter()
            .zip(compiled.bindings.lock().ok()?.iter())
        {
            evaluator.register_namespace(p, u);
        }
        // Attribute nodes are interned separately by fastxml. The attribute
        // axis preserves builder order and shares IDs across evaluations.
        if at.id != context_element {
            let index = tree.nodes[context_element]
                .attributes()
                .iter()
                .position(|&i| i == at.id)?;
            context = evaluator
                .evaluate_from("@*", &context)
                .ok()?
                .into_nodes()
                .into_iter()
                .nth(index)?;
            ids.insert(context.id(), at.id);
        }
        let result = evaluator
            .evaluate_expr_from(&compiled.expr, &context)
            .ok()?;
        let mut nodes = vec![];
        let value = match result {
            XPathResult::String(s) => XPathValue::String(s),
            XPathResult::Boolean(b) => XPathValue::Boolean(b),
            XPathResult::Number(n) => XPathValue::Number(n),
            XPathResult::Nodes(list) => {
                let limit = match mode {
                    3 | 5 => list.len(),
                    4 => 1,
                    _ => 0,
                };
                if list.iter().take(limit).any(|n| !ids.contains_key(&n.id())) {
                    index_attributes(&mut ids, tree, &evaluator, &document)?;
                }
                for node in list.iter().take(limit) {
                    nodes.push(tree.handle(&at.tree, *ids.get(&node.id())?));
                }
                XPathValue::NodeSet(list)
            }
        };
        Some((value, nodes))
    })
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    bindings::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathCompile.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, ops: i32, groups: i32| {
            let s = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            Compiled::parse(&s, ops, groups)
                .map(|expr| ExternRef::new(&mut caller, expr))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathNamespace.name(),
        |mut caller: Caller<'_, T>,
         expression: Handle,
         template: GuestArray,
         uri: Option<GuestArray>| {
            let uri = uri
                .map(|u| units(&mut caller, &u).map(|v| String::from_utf16_lossy(&v)))
                .transpose()?;
            let prefix = {
                let compiled = data::<Compiled, _>(&caller, &expression)?;
                let mut bindings = compiled.bindings.lock_unpoisoned();
                if let Some(uri) = uri {
                    bindings.push(uri)
                }
                compiled.names.get(bindings.len()).cloned()
            };
            prefix
                .map(|p| char_array(&mut caller, &template, p.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathEvaluate.name(),
        |mut caller: Caller<'_, T>,
         expression: Handle,
         context: Option<Handle>,
         template: GuestArray,
         mode: i32| {
            let root = match context {
                Some(h) => xml(&caller, &h)?.clone(),
                None => Xml::document(Tree::new()),
            };
            let expr = data::<Compiled, _>(&caller, &expression)?;
            let Some((value, nodes)) = evaluate(&root, expr, mode) else {
                return Ok((None, None, 0., -1));
            };
            output(&mut caller, root, &template, mode, value, nodes)
        },
    )?;
    Ok(())
}

type Output = (Option<Handle>, Option<GuestArray>, f64, i32);
fn output<T: 'static>(
    caller: &mut Caller<'_, T>,
    root: Xml,
    template: &GuestArray,
    mode: i32,
    value: XPathValue,
    nodes: Vec<Xml>,
) -> Result<Output> {
    let infer = mode == 5;
    let mode = if infer {
        match &value {
            XPathValue::NodeSet(_) => 3,
            XPathValue::String(_) => 0,
            XPathValue::Number(_) => 1,
            XPathValue::Boolean(_) => 2,
        }
    } else {
        mode
    };
    let (list, text, number, status) = match mode {
        0 => (
            None,
            Some(char_array(
                &mut *caller,
                template,
                value.to_string_value().encode_utf16(),
            )?),
            0.,
            0,
        ),
        1 | 6 | 7 => (None, None, value.to_number(), 0),
        2 => (None, None, 0., i32::from(value.to_boolean())),
        3 | 4 if value.is_nodeset() => {
            let list = List::new(root, Selector::Snapshot(nodes));
            (
                Some(ExternRef::new(&mut *caller, unjw_host_wasmtime::document(Node::XmlChildren(list)))?),
                None,
                0.,
                0,
            )
        }
        _ => (None, None, 0., -1),
    };
    Ok((
        list,
        text,
        number,
        if infer { (mode << 1) | status } else { status },
    ))
}
pub(super) fn snapshot(
    at: &Location,
    tree: &Tree,
) -> Option<(fastxml::XmlDocument, HashMap<usize, Id>, usize, Id)> {
    snapshot_excluding(at, tree, None)
}

pub(super) fn snapshot_excluding(
    at: &Location,
    tree: &Tree,
    omitted: Option<&std::collections::HashSet<Id>>,
) -> Option<(fastxml::XmlDocument, HashMap<usize, Id>, usize, Id)> {
    snapshot_at(at.id, tree, omitted)
}

pub(super) fn snapshot_at(
    at: Id,
    tree: &Tree,
    omitted: Option<&std::collections::HashSet<Id>>,
) -> Option<(fastxml::XmlDocument, HashMap<usize, Id>, usize, Id)> {
    let context_element = tree.nodes[at]
        .attribute()
        .and_then(|attr| attr.owner)
        .unwrap_or(at);
    let mut top = context_element;
    let mut context_key = None;
    while let Some(parent) = tree.nodes[top].parent {
        top = parent;
    }
    let mut builder = DocumentBuilder::new();
    let mut ids = HashMap::new();
    let mut stack = vec![(top, false)];
    while let Some((id, close)) = stack.pop() {
        if close {
            builder.end_element();
            continue;
        }
        let entry = &tree.nodes[id];
        let key = match &entry.kind {
            Kind::Document | Kind::Fragment => 0,
            Kind::Dtd(_) => continue,
            Kind::Element(name, attrs) => {
                let values: Vec<_> = attrs
                    .iter()
                    .map(|&i| String::from_utf16_lossy(&tree.attribute_value(i)))
                    .collect();
                let attributes = attrs
                    .iter()
                    .zip(&values)
                    .map(|(&i, v)| (tree.nodes[i].node_name(), v.as_str()))
                    .collect();
                let ns = attrs
                    .iter()
                    .filter_map(|&i| {
                        let n = tree.nodes[i].name()?;
                        Some((n.local()?, n.prefix()?, n.namespace.as_deref()?))
                    })
                    .collect();
                stack.push((id, true));
                builder.start_element(
                    name.local().unwrap_or(&name.qualified),
                    name.prefix(),
                    name.namespace.as_deref(),
                    attributes,
                    ns,
                    vec![],
                    None,
                    None,
                )
            }
            Kind::Characters(kind, value) => {
                let s = String::from_utf16_lossy(value);
                match *kind {
                    doc::XML_COMMENT => builder.comment(&s),
                    doc::XML_CDATA => builder.cdata(&s),
                    _ => builder.text(&s),
                }
            }
            Kind::Instruction(target, value) => {
                builder.processing_instruction(target, Some(&String::from_utf16_lossy(value)))
            }
            _ => return None,
        };
        if id == context_element {
            context_key = Some(key)
        }
        ids.insert(key, id);
        let mut last = entry.last;
        while let Some(child) = last {
            if omitted.is_none_or(|excluded| !excluded.contains(&child)) {
                stack.push((child, false));
            }
            last = tree.nodes[child].previous;
        }
    }
    Some((builder.build(), ids, context_key?, context_element))
}

// Attribute IDs are allocated lazily by the XPath engine.
pub(super) fn index_attributes(
    ids: &mut HashMap<usize, Id>,
    tree: &Tree,
    evaluator: &XPathEvaluator<'_>,
    document: &fastxml::XmlDocument,
) -> Option<()> {
    let attrs = parse_xpath("@*").ok()?;
    let mut extra = Vec::new();
    for (&key, &id) in ids.iter() {
        let original = tree.nodes[id].attributes();
        if original.is_empty() {
            continue;
        }
        let selected = evaluator
            .evaluate_expr_from(&attrs, &document.get_node(key)?)
            .ok()?
            .into_nodes();
        extra.extend(
            selected
                .into_iter()
                .zip(original)
                .map(|(n, &i)| (n.id(), i)),
        );
    }
    ids.extend(extra);
    Some(())
}
