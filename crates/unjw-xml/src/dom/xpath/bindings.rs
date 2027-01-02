//! Callback state belongs to one evaluation, never to the cached expression.
//! Neither the DOM nor the frame is locked while running guest code.
use unjw_host_wasmtime::MutexExt;
use super::*;
use fastxml::{
    NamespaceResolver, XmlNode,
    xpath::{EvaluationContext, PathExpr, Predicate, Step, axes, functions, operators},
};
use std::collections::HashSet;
use wasmtime::{EqRef, Func, Rooted, StructRef};

#[derive(Clone)]
enum Value {
    Text(String),
    Java(Box<Value>, wasmtime::OwnedRooted<EqRef>),
    Number(f64),
    Boolean(bool),
    Nodes(Vec<Xml>),
}

#[derive(Default)]
struct Frame {
    args: Vec<Value>,
    response: Option<Value>,
}
type Argument = (
    Option<Handle>,
    Option<GuestArray>,
    f64,
    i32,
    Option<Rooted<EqRef>>,
);
type Shared = Arc<Mutex<Frame>>;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XPathFrame.name(),
        |mut caller: Caller<'_, T>, expr: Handle| {
            if data::<Compiled, _>(&caller, &expr)?.dynamic {
                Ok(Some(ExternRef::new(&mut caller, Shared::default())?))
            } else {
                Ok(None)
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathArgument.name(),
        |mut caller: Caller<'_, T>,
         frame: Handle,
         template: GuestArray,
         index: i32|
         -> Result<Argument> {
            let arg = data::<Shared, _>(&caller, &frame)?
                .lock_unpoisoned()
                .args
                .get(index as usize)
                .cloned();
            let (list, text, number, kind) = match arg {
                Some(Value::Java(_, object)) => {
                    return Ok((None, None, 0., 0, Some(object.to_rooted(&mut caller))));
                }
                Some(Value::Text(text)) => (
                    None,
                    Some(char_array(&mut caller, &template, text.encode_utf16())?),
                    0.,
                    0,
                ),
                Some(Value::Number(number)) => (None, None, number, 1),
                Some(Value::Boolean(flag)) => (None, None, if flag { 1. } else { 0. }, 2),
                Some(Value::Nodes(nodes)) => {
                    let root = nodes
                        .first()
                        .cloned()
                        .unwrap_or_else(|| Xml::document(Tree::new()));
                    let list = List::new(root, Selector::Snapshot(nodes));
                    (
                        Some(ExternRef::new(&mut caller, unjw_host_wasmtime::document(Node::XmlChildren(list)))?),
                        None,
                        0.,
                        3,
                    )
                }
                None => (None, None, 0., -1),
            };
            Ok((list, text, number, kind, None))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathReturn.name(),
        |mut caller: Caller<'_, T>,
         frame: Handle,
         kind: i32,
         text: Option<GuestArray>,
         number: f64,
         node: Option<Handle>,
         original: Option<Rooted<EqRef>>|
         -> Result<()> {
            let state = data::<Shared, _>(&caller, &frame)?.clone();
            let value = match (kind, text, node) {
                (0, Some(s), _) => Value::Text(String::from_utf16_lossy(&units(&mut caller, &s)?)),
                (1, _, _) => Value::Number(number),
                (2, _, _) => Value::Boolean(number != 0.),
                (3, _, None) => Value::Nodes(vec![]),
                (3, _, Some(handle)) => {
                    let item = xml(&caller, &handle)?.clone();
                    if let Some(Value::Nodes(nodes)) = &mut state.lock_unpoisoned().response {
                        nodes.push(item);
                    }
                    return Ok(());
                }
                _ => return Ok(()),
            };
            let value = if let Some(object) = original {
                Value::Java(Box::new(value), object.to_owned_rooted(&mut caller)?)
            } else {
                value
            };
            state.lock_unpoisoned().response = Some(value);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XPathBound.name(),
        |mut caller: Caller<'_, T>,
         expression: Handle,
         context: Option<Handle>,
         template: GuestArray,
         mode: i32,
         frame: Handle,
         receiver: Rooted<StructRef>,
         callback: Option<Func>|
         -> Result<Output> {
            let fail = (None, None, 0., -1);
            let root = match context {
                Some(h) => xml(&caller, &h)?.clone(),
                None => Xml::document(Tree::new()),
            };
            let state = data::<Shared, _>(&caller, &frame)?.clone();
            let compiled = data::<Compiled, _>(&caller, &expression)?;
            let expr = compiled.expr.clone();
            let mut ns = NamespaceResolver::new();
            ns.register("xml", XML_NS);
            for (prefix, uri) in compiled
                .names
                .iter()
                .zip(compiled.bindings.lock_unpoisoned().iter())
            {
                ns.register(prefix, uri);
            }
            let Some(callback) = callback else {
                return Ok(fail);
            };
            let invoke = callback.typed::<(Option<Rooted<EqRef>>, i32), ()>(&caller)?;
            let mut nodes = Snapshots::default();
            let Some(context) = nodes.lookup(&root) else {
                return Ok(fail);
            };
            let document = nodes.documents[0].clone();
            let ctx = EvaluationContext::new(context, &document, ns);
            let mut trap = None;
            let mut call = |args: Vec<Value>, arity: i32| {
                *state.lock_unpoisoned() = Frame {
                    args,
                    response: None,
                };
                if let Err(err) = invoke.call(&mut caller, (Some(receiver.to_eqref()), arity)) {
                    trap = Some(err);
                    return None;
                }
                let mut frame = state.lock_unpoisoned();
                frame.args.clear();
                frame.response.take()
            };
            let mut eval = Bound {
                nodes,
                call: &mut call,
            };
            let Some(value) = eval.expr(&expr, &ctx) else {
                if let Some(err) = trap {
                    return Err(err);
                }
                return Ok(fail);
            };
            let selected = if let XPathValue::NodeSet(list) = &value {
                let Some(nodes) = eval.originals(list) else {
                    return Ok(fail);
                };
                nodes
            } else {
                vec![]
            };
            output(&mut caller, root, &template, mode, value, selected)
        },
    )?;
    Ok(())
}

// Preserve the identity of every node exposed to Java, including attributes
// interned by fastxml separately from the document builder.
#[derive(Default)]
struct Snapshots {
    documents: Vec<fastxml::XmlDocument>,
    // XmlNode identity includes its document. IDs alone collide when a Java
    // variable supplies nodes from outside the current context document.
    originals: HashMap<XmlNode, (Xml, (usize, usize, usize))>,
    // The originals above keep each location alive for the entire evaluation.
    by_location: HashMap<usize, XmlNode>,
}
impl Snapshots {
    fn lookup(&mut self, root: &Xml) -> Option<XmlNode> {
        let location = Arc::as_ptr(&root.location) as usize;
        if let Some(node) = self.by_location.get(&location) {
            return Some(node.clone());
        }
        root.with_tree(|at, tree| {
            let (document, ids, _, _) = snapshot(at, tree)?;
            let eval = XPathEvaluator::new(&document);
            let attrs = parse_xpath("@*").ok()?;
            let index = self.documents.len();
            for (key, id) in ids {
                let node = document.get_node(key)?;
                let original = tree.nodes[id].attributes().to_vec();
                let mut add = |n: XmlNode, i, position| {
                    let xml = tree.handle(&at.tree, i);
                    self.by_location
                        .insert(Arc::as_ptr(&xml.location) as usize, n.clone());
                    self.originals.insert(n, (xml, (index, key, position)));
                };
                add(node.clone(), id, 0);
                if !original.is_empty() {
                    let found = eval.evaluate_expr_from(&attrs, &node).ok()?.into_nodes();
                    for (position, (n, i)) in found.into_iter().zip(original).enumerate() {
                        add(n, i, position + 1);
                    }
                }
            }
            self.documents.push(document);
            self.by_location.get(&location).cloned()
        })
    }
    fn order(&self, node: &XmlNode) -> (usize, usize, usize) {
        self.originals
            .get(node)
            .map_or((usize::MAX, node.id(), 0), |entry| entry.1)
    }
}

struct Bound<'a> {
    nodes: Snapshots,
    call: &'a mut dyn FnMut(Vec<Value>, i32) -> Option<Value>,
}
impl Bound<'_> {
    fn originals(&self, nodes: &[XmlNode]) -> Option<Vec<Xml>> {
        nodes
            .iter()
            .map(|n| Some(self.nodes.originals.get(n)?.0.clone()))
            .collect()
    }

    // Direct resolver results retain their Java type and identity when
    // supplied to an extension. XPath operators consume the converted value.
    fn argument(&mut self, e: &Expr, ctx: &EvaluationContext<'_>) -> Option<Value> {
        let (name, params) = match e {
            Expr::Variable(name) => (name, None),
            Expr::Function { name, args } if name.contains(':') => (name, Some(args)),
            _ => {
                return Some(match self.expr(e, ctx)? {
                    XPathValue::String(s) => Value::Text(s),
                    XPathValue::Number(n) => Value::Number(n),
                    XPathValue::Boolean(b) => Value::Boolean(b),
                    XPathValue::NodeSet(nodes) => Value::Nodes(self.originals(&nodes)?),
                });
            }
        };
        let (uri, local) = if let Some((prefix, local)) = name.split_once(':') {
            (ctx.resolve_prefix(prefix)?, local)
        } else {
            ("", name.as_str())
        };
        let arity = params.map_or(-1, |args| args.len() as i32);
        let mut args = vec![Value::Text(uri.to_owned()), Value::Text(local.to_owned())];
        for arg in params.into_iter().flatten() {
            args.push(self.argument(arg, ctx)?);
        }
        (self.call)(args, arity)
    }

    fn convert(&mut self, value: Value) -> Option<XPathValue> {
        Some(match value {
            Value::Java(value, _) => return self.convert(*value),
            Value::Text(s) => XPathValue::String(s),
            Value::Number(n) => XPathValue::Number(n),
            Value::Boolean(b) => XPathValue::Boolean(b),
            Value::Nodes(nodes) => {
                let mut result = Vec::new();
                for xml in nodes {
                    result.push(self.nodes.lookup(&xml)?);
                }
                XPathValue::NodeSet(result)
            }
        })
    }

    fn test(&mut self, p: &Predicate, ctx: &EvaluationContext<'_>) -> Option<bool> {
        Some(match p {
            Predicate::Position(i) => *i == ctx.position,
            Predicate::Expr(e) => match self.expr(e, ctx)? {
                XPathValue::Number(n) => n == ctx.position as f64,
                value => value.to_boolean(),
            },
            Predicate::Not(inner) => !self.test(inner, ctx)?,
            Predicate::And(a, b) => self.test(a, ctx)? && self.test(b, ctx)?,
            Predicate::Or(a, b) => self.test(a, ctx)? || self.test(b, ctx)?,
            Predicate::Comparison { left, op, right } => {
                operators::compare(&self.expr(left, ctx)?, op, &self.expr(right, ctx)?)
            }
        })
    }

    fn filter(
        &mut self,
        mut nodes: Vec<XmlNode>,
        predicates: &[Predicate],
        ctx: &EvaluationContext<'_>,
    ) -> Option<Vec<XmlNode>> {
        for p in predicates {
            let size = nodes.len();
            let mut keep = vec![];
            for (index, node) in nodes.into_iter().enumerate() {
                if self.test(p, &ctx.for_predicate(node.clone(), index + 1, size))? {
                    keep.push(node);
                }
            }
            nodes = keep;
        }
        Some(nodes)
    }

    fn steps(
        &mut self,
        mut nodes: Vec<XmlNode>,
        steps: &[Step],
        ctx: &EvaluationContext<'_>,
    ) -> Option<XPathValue> {
        for step in steps {
            let mut selection = step.clone();
            selection.predicates.clear();
            let path = Expr::Path(PathExpr {
                absolute: false,
                steps: vec![selection],
            });
            let mut seen = HashSet::new();
            let mut next = vec![];
            for node in nodes {
                let index = self.nodes.order(&node).0;
                let evaluator = XPathEvaluator::with_resolver(
                    self.nodes.documents.get(index)?,
                    ctx.resolver.clone(),
                );
                let mut items = evaluator
                    .evaluate_expr_from(&path, &node)
                    .ok()?
                    .into_nodes();
                if axes::is_reverse_axis(&step.axis) {
                    items.reverse();
                }
                let selected = self.filter(items, &step.predicates, ctx)?;
                next.extend(selected.into_iter().filter(|n| seen.insert(n.clone())));
            }
            next.sort_by_key(|node| self.nodes.order(node));
            nodes = next;
        }
        Some(XPathValue::NodeSet(nodes))
    }

    fn expr(&mut self, e: &Expr, ctx: &EvaluationContext<'_>) -> Option<XPathValue> {
        use Expr::*;
        use XPathValue as V;
        Some(match e {
            Variable(_) => {
                let value = self.argument(e, ctx)?;
                return self.convert(value);
            }
            Function { name, .. } if name.contains(':') => {
                let value = self.argument(e, ctx)?;
                return self.convert(value);
            }
            Function { name, args } => {
                let values = args
                    .iter()
                    .map(|a| self.expr(a, ctx))
                    .collect::<Option<Vec<_>>>()?;
                functions::evaluate_function(name, values, ctx).ok()?
            }
            String(s) => V::String(s.clone()),
            Number(n) => V::Number(*n),
            Negate(a) => V::Number(-self.expr(a, ctx)?.to_number()),
            And(a, b) => {
                V::Boolean(self.expr(a, ctx)?.to_boolean() && self.expr(b, ctx)?.to_boolean())
            }
            Or(a, b) => {
                V::Boolean(self.expr(a, ctx)?.to_boolean() || self.expr(b, ctx)?.to_boolean())
            }
            Comparison { left, op, right } => V::Boolean(operators::compare(
                &self.expr(left, ctx)?,
                op,
                &self.expr(right, ctx)?,
            )),
            Add(a, b) | Subtract(a, b) | Multiply(a, b) | Divide(a, b) | Modulo(a, b) => {
                let a = self.expr(a, ctx)?.to_number();
                let b = self.expr(b, ctx)?.to_number();
                V::Number(match e {
                    Add(..) => a + b,
                    Subtract(..) => a - b,
                    Multiply(..) => a * b,
                    Divide(..) => a / b,
                    _ => a % b,
                })
            }
            Path(path) => {
                let start = if path.absolute {
                    ctx.doc.document_node()
                } else {
                    ctx.node.clone()
                };
                return self.steps(vec![start], &path.steps, ctx);
            }
            PathFrom { base, steps } => {
                let V::NodeSet(nodes) = self.expr(base, ctx)? else {
                    return None;
                };
                return self.steps(nodes, steps, ctx);
            }
            Filter { expr, predicates } => {
                let V::NodeSet(nodes) = self.expr(expr, ctx)? else {
                    return None;
                };
                V::NodeSet(self.filter(nodes, predicates, ctx)?)
            }
            Union(parts) => {
                let mut nodes = vec![];
                for part in parts {
                    let V::NodeSet(mut list) = self.expr(part, ctx)? else {
                        return None;
                    };
                    nodes.append(&mut list);
                }
                nodes.sort_by_key(|node| self.nodes.order(node));
                nodes.dedup();
                V::NodeSet(nodes)
            }
        })
    }
}
