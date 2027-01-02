//! Compile a restricted XSLT 1.0 instruction tree. The compiled sheet owns no
//! references to the source DOM or to a particular transformation's result.
use unjw_host_wasmtime::MutexExt;
mod expression;
mod fragment;
mod keys;
mod modules;
mod sort;
use super::*;
use expression::{AttributeValue, Select};
use fastxml::{
    NodeType, XmlNode,
    xpath::{XPathEvaluator, XPathResult},
};
use fragment::{Fragment, Initializer};
use sort::Selection;

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";
type Values = HashMap<String, String>;
type Parameters = HashMap<String, Binding>;

// Nodes belong to the input snapshot for this run. Externally supplied
// parameters on a reusable Transformer are always scalars.
#[derive(Clone)]
enum Binding {
    Scalar(fastxml::xpath::Expr),
    Nodes(Arc<[XmlNode]>),
    Fragment(Arc<Fragment>),
    FragmentParameter(Arc<Fragment>),
}

impl Binding {
    fn parameter(self) -> Self {
        match self {
            Self::Fragment(tree) => Self::FragmentParameter(tree),
            value => value,
        }
    }
}

impl From<XPathResult> for Binding {
    fn from(value: XPathResult) -> Self {
        use fastxml::xpath::Expr;
        Self::Scalar(match value {
            XPathResult::Nodes(nodes) => return Self::Nodes(nodes.into()),
            XPathResult::Number(n) => Expr::Number(n),
            XPathResult::String(s) => Expr::String(s),
            XPathResult::Boolean(b) => Expr::Function {
                name: b.to_string(),
                args: vec![],
            },
        })
    }
}

#[derive(Default)]
struct Sheet {
    base: Option<String>,
    module_bases: HashMap<Id, String>,
    policy: String,
    import_starts: Vec<usize>,
    output: Values,
    needs_source: bool,
    space: space::Space,
    sets: Vec<Vec<Instruction>>,
    declarations: Vec<(String, Initializer, bool)>,
    named: HashMap<String, Arc<[Instruction]>>,
    keys: HashMap<String, Vec<keys::Declaration>>,
    templates: HashMap<String, Rules>,
    namespaces: Values,
}

// Templates share immutable instructions. Mutable bindings belong to a
// single Transformer, even when multiple instances share one Templates.
#[derive(Default)]
struct Translet {
    documents: modules::Documents,
    positions: pattern::Positions,
    counters: [Option<f64>; 3],
}

struct Instance {
    state: Mutex<Translet>,
    sheet: Arc<Sheet>,
    parameters: Mutex<Parameters>,
}
impl Instance {
    fn new(sheet: Arc<Sheet>) -> Self {
        Self {
            sheet,
            parameters: Mutex::default(),
            state: Mutex::default(),
        }
    }
}

mod numbering;
mod pattern;
mod sets;
mod space;
use pattern::Rules;

type Arguments = Vec<(String, Initializer)>;

enum ConstructedName {
    Fixed(Name),
    Dynamic(AttributeValue, Option<AttributeValue>, Values),
}

impl ConstructedName {
    fn compile(tree: &Tree, id: Id, attribute: bool) -> Option<Self> {
        let name = attr(tree, id, "name")?;
        let namespace = attr(tree, id, "namespace");
        let mut bindings = Values::new();
        if namespace.is_none() {
            // Capture the innermost binding, including a local xmlns="" reset.
            for ancestor in std::iter::successors(Some(id), |&i| tree.nodes[i].parent) {
                for (n, value) in attributes(tree, ancestor) {
                    if n.namespace.as_deref() == Some(XMLNS_NS) {
                        let key = if n.prefix().is_none() { "" } else { n.local()? };
                        bindings.entry(key.to_owned()).or_insert(value);
                    }
                }
            }
        }
        if !name.contains(['{', '}'])
            && !namespace.as_deref().is_some_and(|s| s.contains(['{', '}']))
        {
            return Some(Self::Fixed(Self::resolve(
                name,
                namespace.as_deref(),
                &bindings,
                attribute,
            )?));
        }
        Some(Self::Dynamic(
            AttributeValue::parse(tree, id, &name)?,
            match namespace {
                Some(s) => Some(AttributeValue::parse(tree, id, &s)?),
                None => None,
            },
            bindings,
        ))
    }

    fn resolve(
        qualified: String,
        namespace: Option<&str>,
        bindings: &Values,
        attribute: bool,
    ) -> Option<Name> {
        let uri = match (namespace, split_name(&qualified).0) {
            (Some(uri), _) => Some(uri),
            (None, Some("xml")) => Some(XML_NS),
            (None, Some(prefix)) => Some(bindings.get(prefix)?.as_str()),
            (None, None) if !attribute => bindings.get("").map(String::as_str),
            _ => None,
        };
        let name = Name::checked(qualified, uri, true).ok()?;
        (name.namespace.as_deref() != Some(XMLNS_NS)).then_some(name)
    }

    fn render(&self, run: &Run, c: Context, attribute: bool) -> Option<Name> {
        match self {
            Self::Fixed(name) => Some(name.clone()),
            Self::Dynamic(name, namespace, bindings) => {
                let qualified = String::from_utf16(&name.render(run, c)?).ok()?;
                let ns = match namespace {
                    Some(expr) => Some(String::from_utf16(&expr.render(run, c)?).ok()?),
                    None => None,
                };
                Self::resolve(qualified, ns.as_deref(), bindings, attribute)
            }
        }
    }
}

enum Instruction {
    Text(String),
    Sets(Vec<usize>),
    LiteralAttrs(Vec<(Name, AttributeValue)>),
    Value(Select),
    Number(Box<numbering::Number>),
    CopyOf(Select),
    Copy(Vec<Instruction>),
    Comment(Vec<Instruction>),
    ProcessingInstruction(AttributeValue, Vec<Instruction>),
    Construct {
        attribute: bool,
        name: Box<ConstructedName>,
        body: Vec<Instruction>,
    },
    Element(Name, Vec<(Name, AttributeValue)>, Vec<Instruction>),
    Each(Selection, Vec<Instruction>),
    Choose(Vec<(Option<Select>, Vec<Instruction>)>),
    Apply(Selection, String, Arguments),
    ApplyImports,
    Bind(String, Initializer, bool),
    Call(String, Arguments),
}

fn children(tree: &Tree, id: Id) -> impl Iterator<Item = Id> + '_ {
    // XSLTC checks the immediate literal parent of whitespace-only text.
    // This is separate from strip-space on the source document.
    let preserve = matches!(&tree.nodes[id].kind, Kind::Element(n, _) if n.namespace.as_deref() != Some(XSL))
        && tree.nodes[id].attributes().iter().any(|&a| {
            tree.nodes[a].node_name() == "xml:space"
                && tree
                    .attribute_value(a)
                    .iter()
                    .copied()
                    .eq("preserve".encode_utf16())
        });
    std::iter::successors(tree.nodes[id].first, move |&i| tree.nodes[i].next).filter(move |&i| {
        match &tree.nodes[i].kind {
            Kind::Characters(doc::XML_COMMENT, _) | Kind::Instruction(..) | Kind::Dtd(_) => false,
            Kind::Characters(_, s) => preserve || !s.iter().all(|v| matches!(v, 9 | 10 | 13 | 32)),
            _ => true,
        }
    })
}

fn instruction(tree: &Tree, id: Id) -> Option<&str> {
    let name = tree.nodes[id].name()?;
    if name.namespace.as_deref() != Some(XSL) {
        return None;
    }
    name.local()
}

fn attributes(tree: &Tree, id: Id) -> impl Iterator<Item = (&Name, String)> {
    tree.nodes[id].attributes().iter().map(move |&i| {
        (
            tree.nodes[i].name().expect("attribute"),
            String::from_utf16_lossy(&tree.attribute_value(i)),
        )
    })
}

fn attr(tree: &Tree, id: Id, key: &str) -> Option<String> {
    attributes(tree, id)
        .find(|(n, _)| &*n.qualified == key)
        .map(|(_, v)| v)
}

fn binding(
    tree: &Tree,
    id: Id,
    depth: usize,
    index: &sets::Index,
) -> Option<(String, Initializer)> {
    let name = attr(tree, id, "name")?;
    if !valid_name(&name) || name.contains(':') {
        return None;
    }
    let value = match attr(tree, id, "select") {
        Some(s) if children(tree, id).next().is_none() => {
            Initializer::Value(Select::parse(tree, id, &s)?)
        }
        Some(_) => return None,
        None => {
            let mut ops = body(tree, id, depth + 1, index)?;
            match ops.as_slice() {
                [] => Initializer::Value(Select::literal(String::new())),
                [Instruction::Text(_)] => {
                    let Instruction::Text(text) = ops.pop()? else {
                        unreachable!()
                    };
                    Initializer::Value(Select::literal(text))
                }
                _ => Initializer::Content(ops),
            }
        }
    };
    Some((name, value))
}

// Unprefixed template and mode names always have an empty namespace.
fn mode(tree: &Tree, id: Id) -> Option<String> {
    match attr(tree, id, "mode") {
        None => Some(String::new()),
        Some(name) => pattern::expanded(tree, id, &name, false),
    }
}

fn arguments(tree: &Tree, id: Id, depth: usize, index: &sets::Index) -> Option<Arguments> {
    let mut args = vec![];
    for child in children(tree, id) {
        if args.is_empty()
            && instruction(tree, id) == Some("apply-templates")
            && instruction(tree, child) == Some("sort")
        {
            continue;
        }
        if instruction(tree, child)? != "with-param" {
            return None;
        }
        let (key, value) = binding(tree, child, depth, index)?;
        if args.iter().any(|(k, _)| k == &key) {
            return None;
        }
        args.push((key, value));
    }
    Some(args)
}

fn copies_nodes(ops: &[Instruction]) -> bool {
    use Instruction::*;
    ops.iter().any(|op| match op {
        CopyOf(_) | Copy(_) => true,
        Bind(_, value, _) => value.needs_source(),
        Apply(_, _, args) | Call(_, args) => args.iter().any(|(_, value)| value.needs_source()),
        Comment(body)
        | ProcessingInstruction(_, body)
        | Construct { body, .. }
        | Element(_, _, body)
        | Each(_, body) => copies_nodes(body),
        Choose(branches) => branches.iter().any(|(_, body)| copies_nodes(body)),
        _ => false,
    })
}

// The document element of a simplified stylesheet is the literal
// result element of an implicit template matching the document root.
fn literal_element(tree: &Tree, id: Id, depth: usize, index: &sets::Index) -> Option<Instruction> {
    let Kind::Element(n, _) = &tree.nodes[id].kind else {
        return None;
    };
    let mut attrs = vec![];
    let mut uses = None;
    for (name, v) in attributes(tree, id) {
        if name.namespace.as_deref() == Some(XMLNS_NS) && v == XSL {
            continue;
        }
        if name.namespace.as_deref() == Some(XSL) {
            match name.local()? {
                "use-attribute-sets" => uses = Some(sets::uses(tree, id, &v, index)?),
                "version" if v == "1.0" => (),
                _ => return None,
            }
        } else {
            attrs.push((name.clone(), AttributeValue::parse(tree, id, &v)?));
        }
    }
    let nested = body(tree, id, depth + 1, index)?;
    if let Some(uses) = uses {
        let mut ops = vec![uses, Instruction::LiteralAttrs(attrs)];
        ops.extend(nested);
        Some(Instruction::Element(n.clone(), vec![], ops))
    } else {
        Some(Instruction::Element(n.clone(), attrs, nested))
    }
}

fn body(tree: &Tree, parent: Id, depth: usize, index: &sets::Index) -> Option<Vec<Instruction>> {
    if depth > 64 {
        return None;
    }
    let mut result = vec![];
    if matches!(
        instruction(tree, parent),
        Some("element" | "copy" | "attribute-set")
    ) && let Some(names) = attr(tree, parent, "use-attribute-sets")
    {
        result.push(sets::uses(tree, parent, &names, index)?);
    }
    for id in children(tree, parent) {
        if instruction(tree, parent) == Some("for-each")
            && result.is_empty()
            && instruction(tree, id) == Some("sort")
        {
            continue;
        }
        let select = |key| Select::parse(tree, id, &attr(tree, id, key)?);
        let nested = || body(tree, id, depth + 1, index);
        let text = || Some(Instruction::Text(String::from_utf16(&tree.text(id)?).ok()?));
        let op = match instruction(tree, id) {
            Some(kind @ ("param" | "variable")) => {
                let parameter = kind == "param";
                if parameter
                    && (instruction(tree, parent) != Some("template")
                        || !result
                            .iter()
                            .all(|op| matches!(op, Instruction::Bind(_, _, true))))
                {
                    return None;
                }
                let (name, value) = binding(tree, id, depth, index)?;
                Instruction::Bind(name, value, parameter)
            }
            Some("apply-imports") if children(tree, id).next().is_none() => {
                Instruction::ApplyImports
            }
            Some("call-template") => Instruction::Call(
                pattern::expanded(tree, id, &attr(tree, id, "name")?, false)?,
                arguments(tree, id, depth, index)?,
            ),
            Some("text") => text()?,
            Some("comment") => Instruction::Comment(nested()?),
            Some("processing-instruction") => Instruction::ProcessingInstruction(
                AttributeValue::parse(tree, id, &attr(tree, id, "name")?)?,
                nested()?,
            ),

            Some(kind @ ("attribute" | "element"))
                if kind == "element" || attr(tree, id, "use-attribute-sets").is_none() =>
            {
                Instruction::Construct {
                    attribute: kind == "attribute",
                    name: Box::new(ConstructedName::compile(tree, id, kind == "attribute")?),
                    body: nested()?,
                }
            }
            Some("copy") => Instruction::Copy(nested()?),
            Some("copy-of") if children(tree, id).next().is_none() => {
                Instruction::CopyOf(select("select")?)
            }
            Some("number") => Instruction::Number(Box::new(numbering::Number::compile(tree, id)?)),
            Some("value-of") => Instruction::Value(select("select")?),
            Some("for-each") => {
                Instruction::Each(Selection::compile(tree, id, select("select")?)?, nested()?)
            }
            Some("if") => Instruction::Choose(vec![(Some(select("test")?), nested()?)]),
            Some("choose") => {
                let mut alternatives = vec![];
                let mut done = false;
                for branch in children(tree, id) {
                    if done {
                        return None;
                    }
                    let test = match instruction(tree, branch)? {
                        "when" => Some(Select::parse(tree, id, &attr(tree, branch, "test")?)?),
                        "otherwise" if !alternatives.is_empty() => {
                            done = true;
                            None
                        }
                        _ => return None,
                    };
                    alternatives.push((test, body(tree, branch, depth + 1, index)?));
                }
                if alternatives.is_empty() {
                    return None;
                }
                Instruction::Choose(alternatives)
            }
            Some("apply-templates") => Instruction::Apply(
                Selection::compile(
                    tree,
                    id,
                    Select::parse(
                        tree,
                        id,
                        &attr(tree, id, "select").unwrap_or_else(|| "node()".into()),
                    )?,
                )?,
                mode(tree, id)?,
                arguments(tree, id, depth, index)?,
            ),
            Some(_) => return None,
            None => match &tree.nodes[id].kind {
                Kind::Characters(..) => text()?,
                Kind::Element(..) => literal_element(tree, id, depth, index)?,
                _ => return None,
            },
        };
        result.push(op);
    }
    Some(result)
}

// Resolve exclusions in the declaring module, before namespace bindings
// from other stylesheets can mask an undeclared prefix.
fn valid_exclusions(tree: &Tree, root: Id) -> bool {
    attr(tree, root, "exclude-result-prefixes").is_none_or(|list| {
        list.split_ascii_whitespace()
            .all(|prefix| prefix == "#default" || pattern::namespace(tree, root, prefix).is_some())
    })
}

impl Sheet {
    fn compile(xml: &Xml) -> Option<Self> {
        xml.with_tree(|at, tree| {
            let root = if matches!(tree.nodes[at.id].kind, Kind::Document) {
                children(tree, at.id).next()?
            } else {
                at.id
            };
            let declarations: Vec<_> = children(tree, root).map(|id| (id, 0)).collect();
            Self::compile_tree(tree, root, &declarations)
        })
    }

    fn compile_tree(tree: &Tree, root: Id, declarations: &[(Id, usize)]) -> Option<Self> {
        let mut sheet = Self::default();
        for (name, value) in attributes(tree, root) {
            if name.prefix() == Some("xmlns") {
                sheet.namespaces.insert(name.local()?.into(), value);
            }
        }
        if instruction(tree, root).is_none() {
            if !attributes(tree, root).any(|(name, value)| {
                name.namespace.as_deref() == Some(XSL)
                    && name.local() == Some("version")
                    && value == "1.0"
            }) {
                return None;
            }
            let ops: Arc<[Instruction]> =
                vec![literal_element(tree, root, 0, &sets::Index::new())?].into();
            sheet.needs_source = copies_nodes(&ops);
            let rules = sheet.templates.entry(String::new()).or_default();
            rules.add(tree, root, 0, "/", None, 0, 0, &ops)?;
            rules.prepare();
            return Some(sheet);
        }
        if !matches!(instruction(tree, root)?, "stylesheet" | "transform")
            || attr(tree, root, "version")? != "1.0"
            || !valid_exclusions(tree, root)
        {
            return None;
        }
        let index = sets::index(tree, declarations)?;
        sheet.sets.resize_with(index.len(), Vec::new);
        let mut named_precedence = HashMap::new();
        for (order, &(id, precedence)) in declarations.iter().enumerate() {
            if let Some(module) = tree.nodes[id].parent
                && module != root
            {
                for (name, value) in attributes(tree, module) {
                    if name.prefix() == Some("xmlns") {
                        sheet
                            .namespaces
                            .entry(name.local()?.into())
                            .or_insert(value);
                    }
                }
            }
            match instruction(tree, id)? {
                kind @ ("strip-space" | "preserve-space") => {
                    sheet
                        .space
                        .declare(tree, id, precedence, kind == "strip-space")?
                }
                "key" => {
                    let (name, declaration) = keys::Declaration::compile(tree, id)?;
                    sheet.keys.entry(name).or_default().push(declaration);
                }
                "attribute-set" => {
                    let slot = *index.get(&sets::name(tree, id)?)?;
                    let ops = body(tree, id, 0, &index)?;
                    sheet.needs_source |= copies_nodes(&ops);
                    sheet.sets[slot].extend(ops);
                }
                "output" => {
                    for (name, v) in attributes(tree, id) {
                        let key = &*name.qualified;
                        Options::standard(key)?;
                        if key == "method" && !matches!(v.as_str(), "xml" | "text") {
                            return None;
                        }
                        sheet.output.insert(key.into(), v);
                    }
                }
                kind @ ("param" | "variable") => {
                    let (name, value) = binding(tree, id, 0, &index)?;
                    sheet.needs_source |= value.needs_source();
                    sheet.declarations.push((name, value, kind == "param"));
                }
                "template" => {
                    let mode = mode(tree, id)?;
                    let priority = match attr(tree, id, "priority") {
                        Some(value) => {
                            Some(value.trim().parse::<f64>().ok().filter(|p| p.is_finite())?)
                        }
                        None => None,
                    };
                    let ops: Arc<[Instruction]> = body(tree, id, 0, &index)?.into();
                    sheet.needs_source |= copies_nodes(&ops);
                    let name = attr(tree, id, "name");
                    let pattern = attr(tree, id, "match");
                    if pattern.is_none()
                        && (name.is_none() || !mode.is_empty() || priority.is_some())
                    {
                        return None;
                    }
                    if let Some(name) = name {
                        let name = pattern::expanded(tree, id, &name, false)?;
                        if named_precedence.insert(name.clone(), precedence) == Some(precedence) {
                            return None;
                        }
                        sheet.named.insert(name, ops.clone());
                    }
                    if let Some(pattern) = pattern {
                        let rules = sheet.templates.entry(mode).or_default();
                        for (branch, key) in pattern::branches(&pattern)?.into_iter().enumerate() {
                            rules.add(tree, id, branch, key, priority, order, precedence, &ops)?;
                        }
                    }
                }
                _ => return None,
            }
        }
        sets::validate(&sheet.sets)?;
        for rules in sheet.templates.values_mut() {
            rules.prepare();
        }
        // A stylesheet with no explicit match still uses the built-in
        // document, element and text rules.
        Some(sheet)
    }
    #[cfg(test)]
    fn apply(&self, xml: &Xml, supplied: &Parameters) -> Option<Xml> {
        self.apply_localized(
            xml,
            supplied,
            &sort::Locale {
                collator: |r| {
                    Ok(unjw::java::collation::for_release(
                        unjw::java::JavaVersion::from_release_i32(r).unwrap(),
                    ))
                },
                release: 25,
                parts: Default::default(),
            },
            &mut Translet::default(),
        )
    }
    fn apply_localized(
        &self,
        xml: &Xml,
        supplied: &Parameters,
        locale: &sort::Locale,
        state: &mut Translet,
    ) -> Option<Xml> {
        // Only copy operations need the original DOM to remain stable during evaluation.
        if self.needs_source {
            return xml.with_tree(|at, tree| {
                state.documents.input_uri.clone_from(&tree.metadata.uri);
                let omitted = self.space.omitted(tree, at.id);
                let (doc, ids, key, _) =
                    xpath::snapshot_excluding(at, tree, (!omitted.is_empty()).then_some(&omitted))?;
                self.render(
                    &doc,
                    key,
                    supplied,
                    locale,
                    state,
                    Some((tree, ids)),
                    omitted,
                )
            });
        }
        let (doc, _, key, _) = xml.with_tree(|at, tree| {
            state.documents.input_uri.clone_from(&tree.metadata.uri);
            let omitted = self.space.omitted(tree, at.id);
            xpath::snapshot_excluding(at, tree, (!omitted.is_empty()).then_some(&omitted))
        })?;
        self.render(&doc, key, supplied, locale, state, None, Default::default())
    }

    fn render(
        &self,
        doc: &fastxml::XmlDocument,
        key: usize,
        supplied: &Parameters,
        locale: &sort::Locale,
        state: &mut Translet,
        source: Option<(&Tree, HashMap<usize, Id>)>,
        omitted: std::collections::HashSet<Id>,
    ) -> Option<Xml> {
        let mut eval = XPathEvaluator::new(doc);
        eval.register_namespace("xml", XML_NS);
        for (p, u) in &self.namespaces {
            eval.register_namespace(p, u);
        }
        let mut run = Run {
            locale,
            doc,
            source,
            omitted,
            eval,
            globals: Parameters::new(),
            locals: Parameters::new(),
            sheet: self,
            module: Default::default(),
            current: Default::default(),
            active_rule: None,
            keys: keys::Keys::new(self),
            external: state
                .documents
                .snapshots()
                .map(|s| {
                    let mut eval = XPathEvaluator::new(&s.doc);
                    eval.register_namespace("xml", XML_NS);
                    for (prefix, uri) in &self.namespaces {
                        eval.register_namespace(prefix, uri);
                    }
                    (
                        s.order,
                        External {
                            matches: Default::default(),
                            numbers: Default::default(),
                            eval,
                            keys: keys::Keys::new(self),
                        },
                    )
                })
                .collect(),
            documents: &state.documents,
            matches: pattern::Matches::new(&mut state.positions),
            counters: &mut state.counters,
            numbers: numbering::Index::default(),
            output: Tree::new(),
        };
        let root = doc.get_node(key)?;
        let ctx = Context {
            node: &root,
            position: 1,
            size: 1,
        };

        for (name, default, parameter) in &self.declarations {
            let value = match supplied.get(name).filter(|_| *parameter) {
                Some(v) => v.clone(),
                None => default.binding(&mut run, ctx, 0)?,
            };
            run.globals.insert(
                name.clone(),
                if *parameter { value.parameter() } else { value },
            );
        }

        run.template(ctx, 0, 0, "", &Parameters::new())?;
        Some(Xml::document(run.output))
    }
}

#[derive(Clone, Copy)]
struct Context<'a> {
    node: &'a XmlNode,
    position: usize,
    size: usize,
}
struct External<'a> {
    matches: pattern::Matches<'a>,
    numbers: numbering::Index,
    eval: XPathEvaluator<'a>,
    keys: keys::Keys,
}
struct Run<'a> {
    external: HashMap<usize, External<'a>>,
    active_rule: Option<(&'a str, usize)>,
    documents: &'a modules::Documents,
    locale: &'a sort::Locale,
    doc: &'a fastxml::XmlDocument,
    source: Option<(&'a Tree, HashMap<usize, Id>)>,
    eval: XPathEvaluator<'a>,
    globals: Parameters,
    locals: Parameters,
    sheet: &'a Sheet,
    module: std::cell::Cell<Id>,
    current: std::cell::RefCell<Option<XmlNode>>,
    keys: keys::Keys,
    matches: pattern::Matches<'a>,
    counters: &'a mut [Option<f64>; 3],
    numbers: numbering::Index,
    omitted: std::collections::HashSet<Id>,
    output: Tree,
}

impl Run<'_> {
    fn text_content(&mut self, body: &[Instruction], c: Context, depth: usize) -> Option<Vec<u16>> {
        match body {
            [] => Some(vec![]),
            [Instruction::Text(value)] => Some(value.encode_utf16().collect()),
            [Instruction::Value(expr)] => Some(
                expr.evaluate(self, c)?
                    .to_string_value()
                    .encode_utf16()
                    .collect(),
            ),
            _ => {
                let fragment = self.output.add(Kind::Fragment);
                self.execute(body, c, fragment, depth + 1)?;
                if self.output.children(fragment).any(|i| {
                    !matches!(
                        self.output.nodes[i].kind,
                        Kind::Characters(doc::XML_TEXT_NODE, _)
                    )
                }) {
                    return None;
                }
                let value = self.output.text(fragment);
                self.output.discard(fragment);
                value
            }
        }
    }

    fn copy(&mut self, body: &[Instruction], c: Context, parent: Id, depth: usize) -> Option<()> {
        match c.node.get_type() {
            NodeType::Document => self.execute(body, c, parent, depth + 1),
            NodeType::Element => {
                let (tree, source) = if let Some(other) = self.documents.owner(c.node) {
                    (&other.tree, *other.ids.get(&c.node.id())?)
                } else {
                    let (tree, ids) = self.source.as_ref()?;
                    (*tree, *ids.get(&c.node.id())?)
                };
                let Kind::Element(name, attrs) = &tree.nodes[source].kind else {
                    return None;
                };
                let id = self.output.add(Kind::Element(name.clone(), vec![]));
                self.output.insert(parent, id, None);
                // Namespace declarations follow their element even if no
                // attribute templates are applied.
                for &attr in attrs {
                    if tree.nodes[attr].name()?.namespace.as_deref() == Some(XMLNS_NS) {
                        let copy = self.output.copy_subtree_from(tree, attr);
                        self.output.attach_attribute(id, copy, true).ok()?;
                    }
                }
                self.execute(body, c, id, depth + 1)
            }
            _ => self.copy_of(parent, XPathResult::Nodes(vec![c.node.clone()])),
        }
    }

    fn copy_of(&mut self, parent: Id, value: XPathResult) -> Option<()> {
        let XPathResult::Nodes(nodes) = value else {
            self.text(parent, &value.to_string_value());
            return Some(());
        };
        let empty = std::collections::HashSet::new();
        for node in nodes {
            let (tree, id, omitted) = if let Some(other) = self.documents.owner(&node) {
                (&other.tree, *other.ids.get(&node.id())?, &empty)
            } else {
                let (tree, ids) = self.source.as_mut()?;
                if !ids.contains_key(&node.id()) {
                    xpath::index_attributes(ids, tree, &self.eval, self.doc)?;
                }
                (*tree, *ids.get(&node.id())?, &self.omitted)
            };
            match &tree.nodes[id].kind {
                Kind::Document | Kind::Fragment => {
                    for child in tree.children(id) {
                        if !matches!(tree.nodes[child].kind, Kind::Dtd(_)) {
                            let copy = self.output.copy_subtree_excluding(tree, child, omitted);
                            self.output.insert(parent, copy, None);
                        }
                    }
                }
                Kind::Attribute(_) => {
                    if !matches!(self.output.nodes[parent].kind, Kind::Element(..))
                        || self.output.nodes[parent].first.is_some()
                    {
                        return None;
                    }
                    let copy = self.output.copy_subtree_excluding(tree, id, omitted);
                    self.output.attach_attribute(parent, copy, true).ok()?;
                }
                _ => {
                    let copy = self.output.copy_subtree_excluding(tree, id, omitted);
                    self.output.insert(parent, copy, None);
                }
            }
        }
        Some(())
    }

    fn text(&mut self, parent: Id, value: &str) {
        if value.is_empty() {
            return;
        }
        let t = &mut self.output;
        if let Some(last) = t.nodes[parent].last
            && let Kind::Characters(doc::XML_TEXT_NODE, v) = &mut t.nodes[last].kind
        {
            v.extend(value.encode_utf16());
        } else {
            let id = t.add(Kind::Characters(
                doc::XML_TEXT_NODE,
                value.encode_utf16().collect(),
            ));
            t.insert(parent, id, None);
        }
    }
    fn template(
        &mut self,
        c: Context,
        parent: Id,
        depth: usize,
        mode: &str,
        args: &Parameters,
    ) -> Option<()> {
        self.match_template(c, parent, depth, mode, args, 0..usize::MAX)
    }

    fn match_template(
        &mut self,
        c: Context,
        parent: Id,
        depth: usize,
        mode: &str,
        args: &Parameters,
        ranks: std::ops::Range<usize>,
    ) -> Option<()> {
        if depth > 64 {
            return None;
        }
        let (doc, cache) = if let Some(other) = self.documents.owner(c.node) {
            (
                &other.doc,
                &mut self.external.get_mut(&other.order)?.matches,
            )
        } else {
            (self.doc, &mut self.matches)
        };
        if let Some((mode_name, rules)) = self.sheet.templates.get_key_value(mode)
            && let Some((rule, rank)) = rules.select(c.node, doc, cache, ranks)?
        {
            let saved = self.active_rule.replace((mode_name, rank));
            let result = self.invoke(rule, args, c, parent, depth + 1);
            self.active_rule = saved;
            return result;
        }
        match c.node.get_type() {
            NodeType::Document | NodeType::Element => {
                // The snapshot already excludes stripped text. The built-in
                // rule visits all children in order, with no XPath parsing.
                let nodes = c.node.get_child_nodes();
                for (i, node) in nodes.iter().enumerate() {
                    self.template(
                        Context {
                            node,
                            position: i + 1,
                            size: nodes.len(),
                        },
                        parent,
                        depth + 1,
                        mode,
                        &Parameters::new(),
                    )?;
                }
            }
            NodeType::Text | NodeType::CData | NodeType::Attribute => {
                self.text(parent, &c.node.get_content().unwrap_or_default())
            }
            _ => (),
        }
        Some(())
    }
    // Parameters are evaluated in the caller's context. A called template
    // sees its own declared arguments and global bindings only.
    fn invoke(
        &mut self,
        ops: &[Instruction],
        args: &Parameters,
        c: Context,
        parent: Id,
        depth: usize,
    ) -> Option<()> {
        let outer = std::mem::take(&mut self.locals);
        for op in ops {
            let Instruction::Bind(key, default, true) = op else {
                break;
            };
            let value = match args.get(key) {
                Some(v) => v.clone(),
                None => default.binding(self, c, depth)?,
            };
            self.locals.insert(key.clone(), value.parameter());
        }
        let result = self.execute(ops, c, parent, depth);
        self.locals = outer;
        result
    }

    fn arguments(&mut self, bindings: &Arguments, c: Context, depth: usize) -> Option<Parameters> {
        bindings
            .iter()
            .map(|(key, select)| Some((key.clone(), select.binding(self, c, depth)?)))
            .collect()
    }

    fn execute(&mut self, ops: &[Instruction], c: Context, parent: Id, depth: usize) -> Option<()> {
        if depth > 64 {
            return None;
        }
        use Instruction::*;
        let mut shadowed = Vec::new();
        for op in ops {
            match op {
                Bind(_, _, true) => (),
                Bind(key, expr, false) => {
                    let value = expr.binding(self, c, depth)?;
                    shadowed.push((key, self.locals.insert(key.clone(), value)));
                }
                ApplyImports => {
                    let (mode, rank) = self.active_rule?;
                    let first = self.sheet.import_starts.get(rank).copied().unwrap_or(0);
                    self.match_template(
                        c,
                        parent,
                        depth + 1,
                        mode,
                        &Parameters::new(),
                        first..rank,
                    )?;
                }
                Call(name, bindings) => {
                    let template = self.sheet.named.get(name)?;
                    let args = self.arguments(bindings, c, depth)?;
                    self.invoke(template, &args, c, parent, depth + 1)?;
                }
                Sets(slots) => {
                    if matches!(self.output.nodes[parent].kind, Kind::Element(..)) {
                        // The definition sees global variables and the current
                        // source node, never locals of the using template.
                        let outer = std::mem::take(&mut self.locals);
                        for &slot in slots {
                            self.execute(&self.sheet.sets[slot], c, parent, depth + 1)?;
                        }
                        self.locals = outer;
                    }
                }
                LiteralAttrs(attrs) => {
                    for (name, value) in attrs {
                        let text = value.render(self, c)?;
                        let id = self.output.add(Kind::Attribute(Attribute::new(
                            name.clone(),
                            Some(text),
                            None,
                        )));
                        self.output.attach_attribute(parent, id, true).ok()?;
                    }
                }
                Text(value) => self.text(parent, value),
                Copy(body) => self.copy(body, c, parent, depth)?,
                Comment(body) => {
                    let text = self.text_content(body, c, depth)?;
                    if text.ends_with(&[45]) || text.windows(2).any(|pair| pair == [45, 45]) {
                        return None;
                    }
                    let id = self.output.add(Kind::Characters(doc::XML_COMMENT, text));
                    self.output.insert(parent, id, None);
                }
                ProcessingInstruction(target, body) => {
                    let target = String::from_utf16(&target.render(self, c)?).ok()?;
                    if !valid_name(&target)
                        || target.contains(':')
                        || target.eq_ignore_ascii_case("xml")
                    {
                        return None;
                    }
                    let text = self.text_content(body, c, depth)?;
                    if text.windows(2).any(|pair| pair == [63, 62]) {
                        return None;
                    }
                    let id = self.output.add(Kind::Instruction(target.into(), text));
                    self.output.insert(parent, id, None);
                }
                CopyOf(expr) => {
                    if let Some(fragment) = expr.fragment(self) {
                        fragment.append(&mut self.output, parent);
                    } else {
                        self.copy_of(parent, expr.evaluate(self, c)?)?;
                    }
                }
                Number(number) => {
                    let value = number.render(self, c)?;
                    self.text(parent, &value);
                }
                Value(expr) => self.text(parent, &expr.evaluate(self, c)?.to_string_value()),
                Construct {
                    attribute,
                    name,
                    body,
                } => {
                    let name = name.render(self, c, *attribute)?;
                    if *attribute {
                        if !matches!(self.output.nodes[parent].kind, Kind::Element(..))
                            || self.output.nodes[parent].first.is_some()
                        {
                            return None;
                        }
                        let value = self.text_content(body, c, depth)?;
                        let id = self.output.add(Kind::Attribute(Attribute::new(
                            name,
                            Some(value),
                            None,
                        )));
                        self.output.attach_attribute(parent, id, true).ok()?;
                    } else {
                        let id = self.output.add(Kind::Element(name, vec![]));
                        self.output.insert(parent, id, None);
                        self.execute(body, c, id, depth + 1)?;
                    }
                }
                Element(name, attrs, body) => {
                    let id = self.output.add(Kind::Element(name.clone(), vec![]));
                    self.output.insert(parent, id, None);
                    let mut ids = Vec::with_capacity(attrs.len());
                    for (n, v) in attrs {
                        let value = v.render(self, c)?;
                        ids.push(self.output.add(Kind::Attribute(Attribute::new(
                            n.clone(),
                            Some(value),
                            Some(id),
                        ))));
                    }
                    self.output.set_parsed_attributes(id, ids);
                    self.execute(body, c, id, depth + 1)?;
                }
                Choose(branches) => {
                    for (test, body) in branches {
                        if let Some(test) = test
                            && !test.test(self, c)?
                        {
                            continue;
                        }
                        self.execute(body, c, parent, depth + 1)?;
                        break;
                    }
                }
                Each(expr, _) | Apply(expr, ..) => {
                    // Evaluate once in the caller's context, before changing position.
                    let args = if let Apply(_, _, bindings) = op {
                        self.arguments(bindings, c, depth)?
                    } else {
                        Parameters::new()
                    };
                    let nodes = expr.nodes(self, c)?;
                    for (i, node) in nodes.iter().enumerate() {
                        let next = Context {
                            node,
                            position: i + 1,
                            size: nodes.len(),
                        };
                        if let Each(_, body) = op {
                            self.execute(body, next, parent, depth + 1)?
                        } else if let Apply(_, mode, _) = op {
                            self.template(next, parent, depth + 1, mode, &args)?
                        }
                    }
                }
            }
        }
        for (key, old) in shadowed.into_iter().rev() {
            if let Some(value) = old {
                self.locals.insert(key.clone(), value.parameter());
            } else {
                self.locals.remove(key);
            }
        }
        Some(())
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    services: crate::DomServices<T>,
) -> Result<()> {
    modules::link(linker, services)?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetInstance.name(),
        |mut caller: Caller<'_, T>, source: Handle| {
            let sheet = data::<Instance, _>(&caller, &source)?.sheet.clone();
            ExternRef::new(&mut caller, Instance::new(sheet))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetOutputMask.name(),
        |caller: Caller<'_, T>, sheet: Option<Handle>| -> Result<i32> {
            let Some(handle) = sheet else { return Ok(0) };
            let output = &data::<Instance, _>(&caller, &handle)?.sheet.output;
            let mut mask = 0;
            for (i, key) in tr::OUTPUT_KEYS.iter().enumerate() {
                if output.contains_key(*key) {
                    mask |= 1 << i;
                }
            }
            if output.get("method").is_some_and(|method| method == "text") {
                mask |= tr::TEXT_DEFAULTS;
            }
            Ok(mask)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetOptions.name(),
        |mut caller: Caller<'_, T>, sheet: Option<Handle>, reset: i32| {
            let mut options = Options::default();
            if let Some(handle) = sheet {
                let sheet = data::<Instance, _>(&caller, &handle)?;
                options.properties.clone_from(&sheet.sheet.output);
                options.text_defaults = options.explicit("method") == Some("text");
                if reset != 0 {
                    sheet.parameters.lock_unpoisoned().clear()
                }
            }
            ExternRef::new(&mut caller, Arc::new(Mutex::new(options)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetParameter.name(),
        |mut caller: Caller<'_, T>,
         sheet: Handle,
         key: GuestArray,
         kind: i32,
         value: Option<GuestArray>,
         number: f64|
         -> Result<()> {
            let key = string(&mut caller, &key)?;
            let value = Binding::from(match kind {
                1 => XPathResult::Number(number),
                2 => XPathResult::Boolean(number != 0.0),
                _ => XPathResult::String(string(
                    &mut caller,
                    &value.ok_or_else(|| wasmtime::Error::msg("missing XSLT string parameter"))?,
                )?),
            });
            data::<Instance, _>(&caller, &sheet)?
                .parameters
                .lock_unpoisoned()
                .insert(key, value);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStylesheetClear.name(),
        |caller: Caller<'_, T>, sheet: Option<Handle>| -> Result<()> {
            if let Some(handle) = sheet {
                data::<Instance, _>(&caller, &handle)?
                    .parameters
                    .lock_unpoisoned()
                    .clear()
            }
            Ok(())
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(content: &str) -> Option<Sheet> {
        let style = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="{XSL}">{content}</xsl:stylesheet>"#
        );
        Sheet::compile(&parse_characters(&style, true)?)
    }

    #[test]
    fn attribute_templates_keep_data_separate_from_xpath() {
        let sheet=compile(r#"<xsl:param name="key"/><xsl:template match="/"><out value="{{{concat($key,'}', /r/@id)}}}"/></xsl:template>"#).unwrap();
        let xml = parse_characters("<r id='ok'/>", true).unwrap();
        for value in ["x", "' or true() or '", "{a}"] {
            let mut supplied = Parameters::new();
            supplied.insert(
                "key".into(),
                Binding::from(XPathResult::String(value.into())),
            );
            sheet.apply(&xml, &supplied).unwrap().with_tree(|_, tree| {
                let id = tree.root(0).unwrap();
                let attr = tree.nodes[id].attributes()[0];
                assert_eq!(
                    String::from_utf16(&tree.attribute_value(attr)).unwrap(),
                    format!("{{{value}}}ok}}")
                );
            });
        }
    }

    #[test]
    fn copy_attribute_subtree_and_scalar() {
        let sheet = compile(
            r#"<xsl:template match="/"><out>
            <xsl:copy-of select="r/@id"/><xsl:copy-of select="r/item"/>
            <xsl:copy-of select="count(r/item)"/>
        </out></xsl:template>"#,
        )
        .unwrap();
        let source = parse_characters("<r id='a'><item><b>ok</b></item></r>", true).unwrap();
        let result = sheet.apply(&source, &Parameters::new()).unwrap();
        result.with_tree(|_, tree| {
            let root = tree.root(0).unwrap();
            assert_eq!(
                tree.nodes[tree.nodes[root].first.unwrap()].node_name(),
                "item"
            );
            assert_eq!(
                String::from_utf16(&tree.attribute_value(tree.nodes[root].attributes()[0]))
                    .unwrap(),
                "a"
            );
            assert_eq!(
                String::from_utf16(&tree.text(root).unwrap()).unwrap(),
                "ok1"
            );
        });
    }

    #[test]
    fn node_parameters_keep_the_callers_selection() {
        let sheet = compile(r#"
            <xsl:variable name="all" select="/r/i"/>
            <xsl:template match="/">
                <out><xsl:call-template name="emit"><xsl:with-param name="items" select="$all"/></xsl:call-template></out>
            </xsl:template>
            <xsl:template name="emit"><xsl:param name="items"/>
                <xsl:value-of select="count($items)"/>
                <xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>
                <xsl:copy-of select="$items"/>
            </xsl:template>"#).unwrap();
        for (source, expected) in [("<r><i>a</i><i>b</i></r>", "2abab"), ("<r/>", "0")] {
            let xml = parse_characters(source, true).unwrap();
            sheet
                .apply(&xml, &Parameters::new())
                .unwrap()
                .with_tree(|_, tree| {
                    assert_eq!(
                        String::from_utf16(&tree.text(tree.root(0).unwrap()).unwrap()).unwrap(),
                        expected
                    );
                });
        }
    }

    #[test]
    fn node_set_predicates_keep_positions_local_to_the_parent() {
        let sheet = compile(r#"<xsl:template match="/"><out>
            <xsl:variable name="keys" select="r/key"/>
            <xsl:variable name="groups" select="r/g"/>
            <xsl:for-each select="r/g/i[@k=$keys][1]"><xsl:value-of select="."/></xsl:for-each>
            <xsl:for-each select="$groups/i[$keys=@k][last()]"><xsl:value-of select="."/></xsl:for-each>
            <xsl:value-of select="count(/r/g/i[@k=$keys])"/>
            <xsl:value-of select="count(r/g/i[@k!=$keys])"/>
            </out></xsl:template>"#).unwrap();
        for (xml, expected) in [
            (
                "<r><key>a</key><key>b</key><g><i k='x'>X</i><i k='b'>B</i><i k='a'>A</i></g><g><i k='a'>C</i><i k='b'>D</i></g></r>",
                "BCAD45",
            ),
            ("<r><g><i k='x'>X</i></g></r>", "00"),
        ] {
            let input = parse_characters(xml, true).unwrap();
            sheet
                .apply(&input, &Parameters::new())
                .unwrap()
                .with_tree(|_, tree| {
                    let value = tree.text(tree.root(0).unwrap()).unwrap();
                    assert_eq!(String::from_utf16(&value).unwrap(), expected);
                });
        }
    }

    #[test]
    fn default_sort_locale_belongs_to_each_transformation() {
        let sheet = compile(
            r#"<xsl:template match="/"><out><xsl:for-each select="r/i">
        <xsl:sort select="@k"/><xsl:sort select="@v" data-type="number" order="descending"/>
        <xsl:value-of select="."/></xsl:for-each></out></xsl:template>"#,
        )
        .unwrap();
        let xml=parse_characters("<r><i k='z'>Z</i><i k='ä'>A</i><i k='a' v='2'>X</i><i k='a' v='10'>Y</i><i k='a' v='2'>W</i></r>",true).unwrap();
        for (language, expected) in [("en", "YXWAZ"), ("sv", "YXWZA")] {
            let mut parts: [String; 4] = Default::default();
            parts[0] = language.into();
            sheet
                .apply_localized(
                    &xml,
                    &Parameters::new(),
                    &sort::Locale {
                        collator: |r| {
                            Ok(unjw::java::collation::for_release(
                                unjw::java::JavaVersion::from_release_i32(r).unwrap(),
                            ))
                        },
                        parts,
                        release: 25,
                    },
                    &mut Translet::default(),
                )
                .unwrap()
                .with_tree(|_, tree| {
                    let value = tree.text(tree.root(0).unwrap()).unwrap();
                    assert_eq!(String::from_utf16(&value).unwrap(), expected);
                });
        }
    }

    #[test]
    fn current_keeps_the_outer_node_when_a_predicate_changes_context() {
        let sheet = compile(
            r#"<xsl:template match="/"><out>
        <xsl:for-each select="r/q">
        <xsl:for-each select="/r/i[@v=current()/@k]"><xsl:value-of select="."/></xsl:for-each>
        </xsl:for-each></out></xsl:template>"#,
        )
        .unwrap();
        let xml = parse_characters(
            "<r><q k='b'/><q k='a'/><i v='a'>1</i><i v='b'>2</i><i v='a'>3</i></r>",
            true,
        )
        .unwrap();
        sheet
            .apply(&xml, &Parameters::new())
            .unwrap()
            .with_tree(|_, tree| {
                let value = tree.text(tree.root(0).unwrap()).unwrap();
                assert_eq!(String::from_utf16(&value).unwrap(), "213");
            });
    }

    #[test]
    fn grouping_reuses_indexes_only_within_one_input() {
        let sheet = compile(
            r#"<xsl:key name="g" match="i" use="@k"/>
        <xsl:key name="g" match="j" use="@k"/>
        <xsl:template match="/"><out>
        <xsl:for-each select="r/i[generate-id(.)=generate-id(key('g',@k)[1])]">
        <xsl:for-each select="key('g',@k)"><xsl:value-of select="."/></xsl:for-each>
        </xsl:for-each></out></xsl:template>"#,
        )
        .unwrap();
        for (xml, expected) in [
            (
                "<r><i k='a'>1</i><i k='b'>2</i><j k='a'>3</j><i k='a'>4</i></r>",
                "1342",
            ),
            ("<r><i k='a'>5</i></r>", "5"),
        ] {
            let input = parse_characters(xml, true).unwrap();
            sheet
                .apply(&input, &Parameters::new())
                .unwrap()
                .with_tree(|_, tree| {
                    let value = tree.text(tree.root(0).unwrap()).unwrap();
                    assert_eq!(String::from_utf16(&value).unwrap(), expected);
                });
        }
    }

    #[test]
    fn numbers_use_source_siblings_and_reset_between_documents() {
        let sheet = compile(
            r#"<xsl:template match="/"><out><xsl:for-each select="r/i/i">
            <xsl:sort select="position()" data-type="number" order="descending"/>
            <xsl:number level="multiple" count="i" from="r" format="(A.01)"/>
            </xsl:for-each></out></xsl:template>"#,
        )
        .unwrap();
        for (xml, expected) in [
            (
                "<r><i><i/><x/><i/></i><i><i/></i></r>",
                "(B.01)(A.02)(A.01)",
            ),
            ("<r><i><i/></i></r>", "(A.01)"),
        ] {
            let input = parse_characters(xml, true).unwrap();
            sheet
                .apply(&input, &Parameters::new())
                .unwrap()
                .with_tree(|_, tree| {
                    let value = tree.text(tree.root(0).unwrap()).unwrap();
                    assert_eq!(String::from_utf16(&value).unwrap(), expected);
                });
        }
    }

    #[test]
    fn reject_unsupported_and_malformed_stylesheets() {
        for content in [
            r#"<xsl:key name="k" match="i" use="$v"/><xsl:template match="/"/>"#,
            r#"<xsl:key name="k" match="i" use="key('k',@v)"/><xsl:template match="/"/>"#,
            r#"<xsl:attribute-set name="a" use-attribute-sets="b"/><xsl:attribute-set name="b" use-attribute-sets="a"/><xsl:template match="/"/>"#,
            r#"<xsl:template match="/"><out xsl:use-attribute-sets="missing"/></xsl:template>"#,
            r#"<xsl:template match="a///b"/>"#,
            r#"<xsl:template match="a[@id=$v]"/>"#,
            r#"<xsl:template match="a[@id=]"/>"#,
            r#"<xsl:template match="a|"/>"#,
            r#"<xsl:template match="unbound:b"/>"#,
            r#"<xsl:template match="/"><xsl:unknown/></xsl:template>"#,
            r#"<xsl:template match="/"><a x="{missing"/></xsl:template>"#,
            r#"<xsl:template match="/"><a x="}"/></xsl:template>"#,
            r#"<xsl:include href="external.xsl"/><xsl:template match="/"/>"#,
            r#"<xsl:template match="/"><xsl:choose><xsl:otherwise/></xsl:choose></xsl:template>"#,
        ] {
            assert!(compile(content).is_none(), "{content}");
        }
    }
}
