use super::*;
use fastxml::xpath::{Expr, PathExpr, Predicate, Step, XPathValue, operators};
use std::borrow::Cow;

pub(super) struct Select {
    expr: Expr,
    dynamic: bool,
    current: bool,
    module: Id,
}

impl Select {
    pub(super) fn parse(tree: &Tree, id: Id, source: &str) -> Option<Self> {
        let expr = xpath::Compiled::parse(source, 100, 10)?.expr;
        // Each included/imported module is copied as a detached subtree.
        // Remember the root for document() even in global variables and AVTs.
        let mut module = id;
        if source.contains("document") {
            while let Some(parent) = tree.nodes[module].parent {
                module = parent;
            }
        }
        Some(Self {
            module,
            expr,
            current: source.contains("current"),
            dynamic: source.contains('$')
                || source.contains("position")
                || source.contains("last")
                || source.contains("key")
                || source.contains("document")
                || source.contains("generate-id"),
        })
    }
    pub(super) fn literal(value: String) -> Self {
        Self {
            expr: Expr::String(value),
            dynamic: false,
            current: false,
            module: 0,
        }
    }
    pub(super) fn test(&self, run: &Run, c: Context) -> Option<bool> {
        // A statically typed result tree is true. XSLTC passes parameters
        // as references and tests the string value of the underlying DOM.
        if let Expr::Variable(name) = &self.expr
            && let Binding::Fragment(_) = lookup(run, name)?
        {
            return Some(true);
        }
        Some(self.evaluate(run, c)?.to_boolean())
    }

    pub(super) fn fragment(&self, run: &Run) -> Option<Arc<Fragment>> {
        if let Expr::Variable(name) = &self.expr
            && let Binding::Fragment(fragment) | Binding::FragmentParameter(fragment) =
                lookup(run, name)?
        {
            Some(fragment.clone())
        } else {
            None
        }
    }
    pub(super) fn binding(&self, run: &Run, c: Context) -> Option<Binding> {
        // Passing a selection through with-param keeps its original snapshot.
        if let Expr::Variable(name) = &self.expr {
            return lookup(run, name).cloned();
        }
        Some(Binding::from(self.evaluate(run, c)?))
    }

    pub(super) fn evaluate(&self, run: &Run, c: Context) -> Option<XPathResult> {
        if !self.dynamic && !self.current {
            return run.xpath(&self.expr, c.node);
        }
        let previous_module = run.module.replace(self.module);
        let result = if self.current {
            // Nested predicates change the context node, but current() is
            // fixed at the node where this outer expression started.
            let previous = run.current.replace(Some(c.node.clone()));
            let result = dynamic(&self.expr, run, c);
            run.current.replace(previous);
            result
        } else {
            dynamic(&self.expr, run, c)
        };
        run.module.set(previous_module);
        result
    }
}

fn operand(result: XPathResult) -> XPathValue {
    match result {
        XPathResult::Nodes(nodes) => XPathValue::NodeSet(nodes),
        XPathResult::String(value) => XPathValue::String(value),
        XPathResult::Number(value) => XPathValue::Number(value),
        XPathResult::Boolean(value) => XPathValue::Boolean(value),
    }
}

// Keep the selected nodes for XPath comparisons. Comparing just the first
// string value loses matches on later nodes, including for inequality.
fn dynamic(expr: &Expr, run: &Run, c: Context) -> Option<XPathResult> {
    use XPathResult::Boolean;
    match expr {
        Expr::And(a, b) => {
            return Some(Boolean(
                dynamic(a, run, c)?.to_boolean() && dynamic(b, run, c)?.to_boolean(),
            ));
        }
        Expr::Or(a, b) => {
            return Some(Boolean(
                dynamic(a, run, c)?.to_boolean() || dynamic(b, run, c)?.to_boolean(),
            ));
        }
        Expr::Comparison { left, op, right } => {
            let a = operand(dynamic(left, run, c)?);
            let b = operand(dynamic(right, run, c)?);
            return Some(Boolean(operators::compare(&a, op, &b)));
        }
        _ => (),
    }
    if let Expr::Path(path) = expr {
        if path.steps.iter().all(|step| step.predicates.is_empty()) {
            return run.xpath(expr, c.node);
        }
        let mut bound = expr.clone();
        if bind(&mut bound, run, Some(c)).is_some() {
            return run.xpath(&bound, c.node);
        }
        let start = if path.absolute {
            run.doc.document_node()
        } else {
            c.node.clone()
        };
        return Some(XPathResult::Nodes(filtered_path(
            &[start],
            &path.steps,
            run,
        )?));
    }
    if let Some(nodes) = variable_nodes(expr, run, Some(c))? {
        return Some(XPathResult::Nodes(nodes.into_owned()));
    }
    let mut target = expr.clone();
    bind(&mut target, run, Some(c))?;
    run.xpath(&target, c.node)
}

fn lookup<'a>(values: &'a Run, key: &str) -> Option<&'a Binding> {
    values.locals.get(key).or_else(|| values.globals.get(key))
}

// The public XPath evaluator cannot combine a compiled expression, a
// non-root context and variable bindings. Run relative steps from each
// selected node and merge the results in source order. Attribute and
// namespace pseudo-nodes follow their owner, not their allocation ID.
fn variable_nodes<'a>(
    expr: &Expr,
    run: &'a Run,
    c: Option<Context>,
) -> Option<Option<Cow<'a, [XmlNode]>>> {
    let (nodes, tail) = match expr {
        Expr::Function { name, args } if name == "current" && args.is_empty() => {
            return Some(Some(Cow::Owned(vec![run.current.borrow().clone()?])));
        }
        Expr::Function { name, args } if name == "document" => {
            let Some((uri, tail)) = args.split_first() else {
                return None;
            };
            let value = dynamic(uri, run, c?)?;
            let base = match tail {
                [] => match &value {
                    XPathResult::Nodes(nodes) => nodes.first().and_then(|n| run.documents.base(n)),
                    _ => run
                        .sheet
                        .module_bases
                        .get(&run.module.get())
                        .or(run.sheet.base.as_ref())
                        .cloned(),
                },
                [source] => {
                    let XPathResult::Nodes(nodes) = dynamic(source, run, c?)? else {
                        return None;
                    };
                    let Some(node) = nodes.first() else {
                        return Some(Some(Cow::Owned(vec![])));
                    };
                    run.documents.base(node)
                }
                _ => return None,
            };
            let roots = if let XPathResult::Nodes(uris) = value {
                run.documents.load(
                    uris.into_iter()
                        .map(|uri| uri.get_content().unwrap_or_default()),
                    base,
                )?
            } else {
                run.documents
                    .load(std::iter::once(value.to_string_value()), base)?
            };
            return Some(Some(Cow::Owned(roots)));
        }
        Expr::Function { name, args } if name == "key" => {
            let [key, value] = args.as_slice() else {
                return None;
            };
            let name = dynamic(key, run, c?)?.to_string_value();
            let value = dynamic(value, run, c?)?;
            return Some(Some(run.find_key(c?.node, name, value)?.0));
        }
        Expr::Variable(key) => {
            return Some(match lookup(run, key)? {
                Binding::Nodes(nodes) => Some(Cow::Borrowed(nodes)),
                Binding::Scalar(_) | Binding::Fragment(_) | Binding::FragmentParameter(_) => None,
            });
        }
        Expr::Filter {
            expr: base,
            predicates,
        } => {
            let Some(nodes) = variable_nodes(base, run, c)? else {
                return Some(None);
            };
            return Some(Some(filter(nodes, predicates, run)?));
        }
        Expr::Path(path) if c.is_some() && path.steps.iter().any(|s| !s.predicates.is_empty()) => {
            // Scalar bindings can still use the native evaluator in one pass.
            // A node-set predicate needs a separate position context for
            // each parent, even when a subsequent filter uses [1] or last().
            if steps(&mut path.steps.clone(), run).is_some() {
                return Some(None);
            }
            let start = if path.absolute {
                run.doc.document_node()
            } else {
                c?.node.clone()
            };
            return Some(Some(Cow::Owned(filtered_path(&[start], &path.steps, run)?)));
        }
        Expr::PathFrom { base, steps } => match variable_nodes(base, run, c)? {
            Some(nodes) => (nodes, steps),
            None => return Some(None),
        },
        _ => return Some(None),
    };
    let mut path = tail.clone();
    if steps(&mut path, run).is_none() {
        return Some(Some(Cow::Owned(filtered_path(&nodes, tail, run)?)));
    }
    // fastxml interns attribute and namespace nodes on demand. Their IDs
    // reflect prior queries and get_parent() is empty. Sort the owners
    // before taking this last step, retaining the order within each owner.
    if path.last().is_some_and(|step| {
        matches!(
            step.axis,
            fastxml::xpath::Axis::Attribute | fastxml::xpath::Axis::Namespace
        )
    }) {
        let last = path.pop()?;
        let owners = if path.is_empty() {
            nodes
        } else {
            Cow::Owned(relative_nodes(&nodes, path, run)?)
        };
        let expr = Expr::Path(PathExpr {
            absolute: false,
            steps: vec![last],
        });
        let mut output = Vec::new();
        for owner in owners.iter() {
            output.extend(run.xpath(&expr, owner)?.into_nodes());
        }
        return Some(Some(Cow::Owned(output)));
    }
    Some(Some(Cow::Owned(relative_nodes(&nodes, path, run)?)))
}

fn filter<'a>(
    mut nodes: Cow<'a, [XmlNode]>,
    predicates: &[Predicate],
    run: &Run,
) -> Option<Cow<'a, [XmlNode]>> {
    for test in predicates {
        if let Predicate::Position(n) = test {
            let selected = n.checked_sub(1).and_then(|i| nodes.get(i)).cloned();
            nodes = Cow::Owned(selected.into_iter().collect());
            continue;
        }
        let size = nodes.len();
        let mut output = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            if keep(
                test,
                run,
                Context {
                    node,
                    position: i + 1,
                    size,
                },
                true,
            )? {
                output.push(node.clone());
            }
        }
        nodes = Cow::Owned(output);
    }
    Some(nodes)
}

fn filtered_path(start: &[XmlNode], steps: &[Step], run: &Run) -> Option<Vec<XmlNode>> {
    use fastxml::xpath::Axis;
    let mut current = start.to_vec();
    for step in steps {
        let mut bare = step.clone();
        bare.predicates.clear();
        let select = Expr::Path(PathExpr {
            absolute: false,
            steps: vec![bare],
        });
        let mut output = Vec::new();
        for parent in &current {
            let mut nodes = run.xpath(&select, parent)?.into_nodes();
            // A complete path result is in document order. Reverse axes
            // apply their position predicates in the opposite direction.
            if matches!(
                step.axis,
                Axis::Ancestor | Axis::AncestorOrSelf | Axis::Preceding | Axis::PrecedingSibling
            ) {
                nodes.reverse();
            }
            output.extend(filter(Cow::Owned(nodes), &step.predicates, run)?.into_owned());
        }
        if !matches!(step.axis, Axis::Attribute | Axis::Namespace) {
            run.documents.unique(&mut output);
        }
        current = output;
    }
    Some(current)
}

fn relative_nodes(nodes: &[XmlNode], steps: Vec<Step>, run: &Run) -> Option<Vec<XmlNode>> {
    let relative = Expr::Path(PathExpr {
        absolute: false,
        steps,
    });
    let mut output = Vec::new();
    for node in nodes {
        output.extend(run.xpath(&relative, node)?.into_nodes());
    }
    run.documents.unique(&mut output);
    Some(output)
}

// The position context of each filter is the result of the previous
// filter. A top-level number selects a position, but within and/or/not
// the very same number is converted to a boolean.
fn keep(test: &Predicate, run: &Run, c: Context, positional: bool) -> Option<bool> {
    use Predicate::*;
    Some(match test {
        Comparison { left, op, right } => operators::compare(
            &operand(dynamic(left, run, c)?),
            op,
            &operand(dynamic(right, run, c)?),
        ),
        And(a, b) => keep(a, run, c, false)? && keep(b, run, c, false)?,
        Or(a, b) => keep(a, run, c, false)? || keep(b, run, c, false)?,
        Not(a) => !keep(a, run, c, false)?,
        Position(n) => {
            if positional {
                c.position == *n
            } else {
                *n != 0
            }
        }
        Expr(expr) => match dynamic(expr, run, c)? {
            XPathResult::Number(n) if positional => n == c.position as f64,
            result => result.to_boolean(),
        },
    })
}

// Bind AST literals, never interpolate request data into XPath syntax.
// Inside a predicate the XPath evaluator owns position() and last().
fn bind(expr: &mut Expr, values: &Run, c: Option<Context>) -> Option<()> {
    use Expr::*;
    match expr {
        Variable(name) => match lookup(values, name)? {
            Binding::Scalar(value) => *expr = value.clone(),
            Binding::Fragment(fragment) | Binding::FragmentParameter(fragment) => {
                *expr = String(fragment.text().to_owned())
            }
            Binding::Nodes(_) => return None,
        },
        Function { name, .. } if matches!(name.as_str(), "key" | "current") => return None,
        Function { name, args } if name == "generate-id" => {
            let [arg] = args.as_slice() else { return None };
            let XPathResult::Nodes(nodes) = dynamic(arg, values, c?)? else {
                return None;
            };
            *expr = String(
                nodes
                    .first()
                    .map(|node| match values.documents.order(node) {
                        0 => format!("N{}", node.id()),
                        order => format!("N{order}_{}", node.id()),
                    })
                    .unwrap_or_default(),
            );
        }
        Function { name, args } if args.len() == 1 => {
            if name == "count"
                && let Function {
                    name: function,
                    args: lookup_args,
                } = &args[0]
                && function == "key"
            {
                let [key, value] = lookup_args.as_slice() else {
                    return None;
                };
                let key = dynamic(key, values, c?)?.to_string_value();
                let value = dynamic(value, values, c?)?;
                let (nodes, heap) = values.find_key(c?.node, key, value)?;
                // XSLTC KeyIndexIterator.getLast resets the merge heap without
                // priming its heads. The initial zero handle counts once, even
                // for repeated identical lookup values. Iteration stays unique.
                *expr = Number((nodes.len() + usize::from(heap)) as f64);
            } else if matches!(name.as_str(), "boolean" | "not")
                && let Variable(key) = &args[0]
                && matches!(lookup(values, key)?, Binding::Fragment(_))
            {
                *expr = Function {
                    name: (name.as_str() == "boolean").to_string(),
                    args: vec![],
                };
            } else if let Some(nodes) = variable_nodes(&args[0], values, c)? {
                *expr = match name.as_str() {
                    "count" => Number(nodes.len() as f64),
                    "boolean" | "not" => Function {
                        name: (nodes.is_empty() == (name.as_str() == "not")).to_string(),
                        args: vec![],
                    },
                    "string" => String(
                        nodes
                            .first()
                            .map(|n| XPathResult::Nodes(vec![n.clone()]).to_string_value())
                            .unwrap_or_default(),
                    ),
                    _ => return None,
                };
            } else {
                bind(&mut args[0], values, c)?;
            }
        }
        Function { name, args }
            if args.is_empty() && c.is_some() && matches!(name.as_str(), "position" | "last") =>
        {
            let ctx = c?;
            *expr = Number(if name == "position" {
                ctx.position
            } else {
                ctx.size
            } as f64)
        }
        Function { args, .. } | Union(args) => {
            for arg in args {
                bind(arg, values, c)?
            }
        }
        Comparison {
            left: a, right: b, ..
        }
        | And(a, b)
        | Or(a, b)
        | Add(a, b)
        | Subtract(a, b)
        | Multiply(a, b)
        | Divide(a, b)
        | Modulo(a, b) => {
            bind(a, values, c)?;
            bind(b, values, c)?;
        }
        Negate(a) => bind(a, values, c)?,
        Path(p) => steps(&mut p.steps, values)?,
        PathFrom { base, steps: s } => {
            bind(base, values, c)?;
            steps(s, values)?;
        }
        Filter { expr, predicates } => {
            bind(expr, values, c)?;
            for p in predicates {
                predicate(p, values)?
            }
        }
        Number(_) | String(_) => (),
    }
    Some(())
}
fn steps(s: &mut [Step], values: &Run) -> Option<()> {
    for step in s {
        for p in &mut step.predicates {
            predicate(p, values)?
        }
    }
    Some(())
}
fn predicate(p: &mut Predicate, values: &Run) -> Option<()> {
    use Predicate::*;
    match p {
        Comparison { left, right, .. } => {
            bind(left, values, None)?;
            bind(right, values, None)?;
        }
        And(a, b) | Or(a, b) => {
            predicate(a, values)?;
            predicate(b, values)?;
        }
        Not(a) => predicate(a, values)?,
        Expr(e) => bind(e, values, None)?,
        Position(_) => (),
    }
    Some(())
}

// Literal result attributes may mix escaped braces and XPath expressions.
// A closing brace inside an XPath string literal does not end the expression.
pub(super) struct AttributeValue(Vec<Select>);
impl AttributeValue {
    pub(super) fn parse(tree: &Tree, id: Id, source: &str) -> Option<Self> {
        let mut parts = vec![];
        let mut literal = String::new();
        let mut chars = source.char_indices().peekable();
        while let Some((i, ch)) = chars.next() {
            match ch {
                '{' | '}' if chars.next_if(|(_, c)| *c == ch).is_some() => literal.push(ch),
                '}' => return None,
                '{' => {
                    if !literal.is_empty() {
                        parts.push(Select::literal(std::mem::take(&mut literal)))
                    }
                    let mut quote = None;
                    let end = loop {
                        let (j, c) = chars.next()?;
                        if let Some(q) = quote {
                            if c == q {
                                quote = None
                            }
                        } else if matches!(c, '\'' | '"') {
                            quote = Some(c)
                        } else if c == '}' {
                            break j;
                        } else if c == '{' {
                            return None;
                        }
                    };
                    parts.push(Select::parse(tree, id, &source[i + 1..end])?);
                }
                _ => literal.push(ch),
            }
        }
        if !literal.is_empty() {
            parts.push(Select::literal(literal))
        }
        Some(Self(parts))
    }
    pub(super) fn render(&self, run: &Run, c: Context) -> Option<Vec<u16>> {
        let mut value = vec![];
        for part in &self.0 {
            if let Expr::String(text) = &part.expr {
                value.extend(text.encode_utf16())
            } else {
                value.extend(part.evaluate(run, c)?.to_string_value().encode_utf16())
            }
        }
        Some(value)
    }
}

impl Run<'_> {
    fn find_key(
        &self,
        node: &XmlNode,
        name: String,
        value: XPathResult,
    ) -> Option<(Cow<'_, [XmlNode]>, bool)> {
        if let Some(other) = self.documents.owner(node) {
            self.external
                .get(&other.order)?
                .keys
                .find(self, &other.doc, name, value)
        } else {
            self.keys.find(self, self.doc, name, value)
        }
    }

    fn xpath(&self, expr: &Expr, node: &XmlNode) -> Option<XPathResult> {
        // XSLTC anchors absolute paths at the primary input, even while
        // iterating document() results. Relative steps use their owner.
        if matches!(expr,Expr::Path(p) if p.absolute) {
            return self
                .eval
                .evaluate_expr_from(expr, &self.doc.document_node())
                .ok();
        }
        let eval = match self.documents.owner(node) {
            Some(s) => &self.external.get(&s.order)?.eval,
            None => &self.eval,
        };
        eval.evaluate_expr_from(expr, node).ok()
    }
}
