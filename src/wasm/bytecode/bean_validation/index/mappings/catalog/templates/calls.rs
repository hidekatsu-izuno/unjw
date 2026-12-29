//! Link XML names from the same invocation of a helper. The resulting
//! templates are candidates only and never replace the application's code.
use super::*;
mod builder;
pub(super) mod formatted;
mod locals;
mod replace;
use crate::java::classfile::MethodRef;
use crate::java::classfile::{Method, STATIC};
use crate::wasm::bytecode::{
    Signature,
    boxing::Primitive,
    decode::{self, Op},
};
use locals::Locals;
use replace::Edit;
use std::collections::{BTreeMap, HashMap, HashSet};

enum Argument {
    Literal(String),
    Name(usize, Name),
    SimpleName(usize, Option<Name>),
    Content(Option<usize>),
    Placeholder(&'static str),
}

struct Template {
    recipe: String,
    args: Vec<Argument>,
    arity: usize,
}

// Consume the Class accessor together with its receiver in the current
// basic block. Never rewrite the bytecode or cross a branch target.
#[derive(Clone, Copy)]
struct Operand<'a> {
    op: &'a Op,
    simple: bool,
}
impl Operand<'_> {
    fn binding(self, locals: &Locals) -> Option<Binding> {
        let value = locals.value(self.op)?;
        Some(if self.simple { value.simple() } else { value })
    }
}
fn class_accessor(method: &MethodRef) -> bool {
    method.class == "java/lang/Class"
        && matches!(method.name.as_str(), "getName" | "getSimpleName")
        && method.descriptor == "()Ljava/lang/String;"
}
fn operand<'a>(ops: &mut &'a [(usize, Op)]) -> Option<Operand<'a>> {
    let ((_, op), rest) = ops.split_last()?;
    *ops = rest;
    if let Op::Call { method, .. } = op
        && class_accessor(method)
    {
        let ((_, receiver), rest) = ops.split_last()?;
        *ops = rest;
        return Some(Operand {
            op: receiver,
            simple: method.name == "getSimpleName",
        });
    }
    Some(Operand { op, simple: false })
}

// Nested and anonymous classes need InnerClasses metadata. A '$' in a
// binary name alone is insufficient to recover the Java simple name.
fn simple_name(binary: &str) -> Option<&str> {
    if binary.starts_with('[') || binary.contains('$') {
        return None;
    }
    binary.rsplit('.').next().filter(|part| valid_name(part))
}
// Class.getName() returns binary array names such as [[I and [Ljava.lang.String;.
// Only parameter slots can carry these or the source-style names accepted by
// the XML parser. Keep the original spelling for the normal member lookup.
fn parameter_name(name: &str) -> bool {
    if name.starts_with('[') {
        let element = name.trim_start_matches('[');
        return name.len() - element.len() <= 255
            && (Primitive::VALUES
                .iter()
                .any(|ty| ty.descriptor() == element)
                || element
                    .strip_prefix('L')
                    .and_then(|s| s.strip_suffix(';'))
                    .is_some_and(valid_name));
    }
    let element = name.trim_end_matches("[]");
    element != "void" && name.len() - element.len() <= 2 * 255 && valid_name(element)
}

fn literal(op: &Op) -> Option<String> {
    match op {
        Op::String(s) => String::from_utf16(s).ok(),
        Op::ClassLiteral { name, .. } => Some(name.replace('/', ".")),
        Op::Field {
            field,
            is_static: true,
            write: false,
            ..
        } if field.name == "TYPE" && field.descriptor == "Ljava/lang/Class;" => {
            Some(Primitive::by_wrapper(&field.class)?.name().to_owned())
        }
        _ => None,
    }
}

fn template(
    file: &ClassFile,
    locals: &Locals,
    mut ops: &[(usize, Op)],
    id: u16,
    release: u16,
) -> Option<Template> {
    let recipe = super::recipe(file, id, release)?;
    if !recipe.contains("<constraint-mappings") || recipe.contains('\u{2}') {
        return None;
    }
    compile(locals, recipe, || operand(&mut ops))
}

// Both javac concat recipes and complete formatter varargs supply the
// operands in reverse order. Keep the same slot and XML checks for both.
fn compile<'a>(
    locals: &Locals,
    recipe: String,
    mut next: impl FnMut() -> Option<Operand<'a>>,
) -> Option<Template> {
    let mut args = Vec::new();
    for (at, _) in recipe.rmatch_indices('\u{1}') {
        let (prefix, tail) = (&recipe[..at], &recipe[at + 1..]);
        let op = next()?;
        if let Some(number) = placeholder(prefix, tail) {
            if !matches!(op.op, Op::Load(..) | Op::Constant(_) | Op::String(_)) {
                return None;
            }
            args.push(Argument::Placeholder(number));
        } else {
            let binding = op.binding(locals)?;
            if let Binding::SimpleName(i) = binding {
                let kind = attribute(prefix, tail);
                if kind.is_none()
                    && !(prefix.trim_end().ends_with('>') && tail.trim_start().starts_with('<'))
                {
                    return None;
                }
                args.push(Argument::SimpleName(i, kind));
                continue;
            }
            if let Binding::Literal(value) = binding {
                if let Some(kind) = attribute(prefix, tail) {
                    if !kind.accepts(&value) {
                        return None;
                    }
                } else if !prefix.trim_end().ends_with('>') || !tail.trim_start().starts_with('<') {
                    return None;
                }
                args.push(Argument::Literal(value));
                continue;
            }
            let param = match binding {
                Binding::Parameter(i) => Some(i),
                _ => None,
            };
            // Type names only come from the same invocation. Enumerating
            // all classes in a constant pool would invent overloads.
            if let Some(kind) = attribute(prefix, tail) {
                args.push(Argument::Name(param?, kind));
            } else if prefix.trim_end().ends_with('>') && tail.trim_start().starts_with('<') {
                args.push(Argument::Content(param));
            } else {
                return None;
            }
        }
    }
    args.reverse();
    Some(Template {
        recipe,
        args,
        arity: locals.arity,
    })
}

impl Name {
    fn accepts(self, name: &str) -> bool {
        match self {
            Name::Parameter => parameter_name(name),
            Name::ShortConstraint => !name.contains('.') && valid_name(name),
            _ => valid_name(name),
        }
    }
}

impl Template {
    fn instantiate(&self, values: &[Binding]) -> Option<String> {
        let mut pieces = self.recipe.split('\u{1}');
        let mut xml = pieces.next()?.to_owned();
        for arg in &self.args {
            let suffix = pieces.next()?;
            match arg {
                Argument::Literal(value) => xml.push_str(value),
                Argument::SimpleName(i, kind) => {
                    let name = simple_name(values[*i].text()?)?;
                    if kind.is_some_and(|k| !k.accepts(name)) {
                        return None;
                    }
                    xml.push_str(name);
                }
                Argument::Name(i, kind) => {
                    let name = values[*i].text()?;
                    if !kind.accepts(name) {
                        return None;
                    }
                    xml.push_str(name);
                }
                Argument::Content(param) => {
                    // A preceding slot may supply the annotation name. Resolve
                    // placeholders only after that slot is known.
                    if let Some(number) = placeholder(&xml, suffix) {
                        xml.push_str(number);
                    } else {
                        // Keep literal message and element text verbatim. As
                        // with markup fragments, parse the completed document.
                        xml.push_str(values[(*param)?].text()?);
                    }
                }
                Argument::Placeholder(n) => xml.push_str(n),
            }
            xml.push_str(suffix);
        }
        Some(xml)
    }
}

// A call binds all its arguments together. Preserve the caller's parameter
// indices across wrappers, even when parameters are reordered or repeated.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Binding {
    Literal(String),
    Parameter(usize),
    SimpleName(usize),
    Result(usize),
    Unknown,
}

impl Binding {
    fn simple(&self) -> Self {
        match self {
            Self::Parameter(i) => Self::SimpleName(*i),
            Self::Literal(name) => simple_name(name)
                .map(|v| Self::Literal(v.to_owned()))
                .unwrap_or(Self::Unknown),
            _ => Self::Unknown,
        }
    }
    fn text(&self) -> Option<&str> {
        match self {
            Self::Literal(s) => Some(s),
            _ => None,
        }
    }
}

fn bindings(mut ops: &[(usize, Op)], arity: usize, locals: &Locals) -> Option<Vec<Binding>> {
    let mut args = Vec::with_capacity(arity);
    for _ in 0..arity {
        args.push(operand(&mut ops)?.binding(locals)?);
    }
    args.reverse();
    Some(args)
}

fn method_ref(file: &ClassFile, method: &Method) -> MethodRef {
    MethodRef {
        class: file.name.clone(),
        name: method.name.clone(),
        descriptor: method.descriptor.clone(),
    }
}

struct Call {
    caller: MethodRef,
    args: Vec<Binding>,
    edits: Vec<Edit>,
}

impl Call {
    fn new(caller: MethodRef, args: Vec<Binding>) -> Self {
        Self {
            caller,
            args,
            edits: Vec::new(),
        }
    }
}

type Calls = HashMap<MethodRef, Vec<Call>>;

pub(in super::super) fn trace_calls(
    files: &BTreeMap<String, std::rc::Rc<ClassFile>>,
    sources: &BTreeMap<String, Source>,
    release: u16,
    out: &mut BTreeSet<String>,
) {
    let mut edges = Calls::new();
    let mut templates = HashMap::<MethodRef, Vec<Template>>::new();
    for (name, file) in files {
        for method in file.methods.iter().filter(|m| sources[name].includes(m)) {
            let Some(body) = &method.code else { continue };
            let Ok(ops) = decode::instructions(file, &body.bytes) else {
                continue;
            };
            let Some(mut locals) = Locals::new(method, &ops) else {
                continue;
            };
            let mut returned = HashMap::<usize, (&MethodRef, usize)>::new();
            for (i, (pc, op)) in ops.iter().enumerate() {
                let before = locals.before(&ops, i);
                if let Op::Call { method: target, .. } = op
                    && Edit::applies(target)
                    && let Some((receiver, edit)) = Edit::read(file, release, &locals, before)
                {
                    match receiver {
                        Binding::Literal(xml) => out.extend(edit.apply(&xml)),
                        Binding::Result(site) => {
                            if let Some(&(callee, index)) = returned.get(&site)
                                && let Some(call) =
                                    edges.get_mut(callee).and_then(|calls| calls.get_mut(index))
                            {
                                call.edits.push(edit);
                            }
                        }
                        _ => {}
                    }
                }
                let item = match op {
                    Op::Return(Some(_)) if method.descriptor.ends_with(")Ljava/lang/String;") => {
                        before.last().and_then(|(_, value)| {
                            let Binding::Literal(recipe) = locals.value(value)? else {
                                return None;
                            };
                            (recipe.contains("<constraint-mappings") && !recipe.contains('\u{1}'))
                                .then_some(Template {
                                    recipe,
                                    args: Vec::new(),
                                    arity: locals.arity,
                                })
                        })
                    }
                    Op::InvokeDynamic(id) => template(file, &locals, before, *id, release),
                    Op::Call { method: target, .. } if target.class == "java/lang/String" => {
                        formatted::template(&locals, before, target)
                    }
                    Op::Call { method: target, .. } if target.name == "toString" => {
                        builder::template(&locals, before, target)
                    }
                    _ => None,
                };
                if let Some(item) = item {
                    // Templates composed entirely of locals and literals
                    // also occur in entry points with no Java caller.
                    if let Some(xml) = item.instantiate(&vec![Binding::Unknown; item.arity]) {
                        out.insert(xml);
                        if !method.descriptor.ends_with(")Ljava/lang/String;") {
                            continue;
                        }
                    }
                    templates
                        .entry(method_ref(file, method))
                        .or_default()
                        .push(item);
                }
                if let Op::Call { method: callee, .. } = op
                    && files.contains_key(&callee.class)
                    && let Ok(sig) = Signature::parse(&callee.descriptor, |_| Ok(0))
                    && let Some(args) = bindings(before, sig.params.len(), &locals)
                {
                    let calls = edges.entry(callee.clone()).or_default();
                    if callee.descriptor.ends_with(")Ljava/lang/String;") {
                        returned.insert(*pc, (callee, calls.len()));
                    }
                    calls.push(Call::new(method_ref(file, method), args));
                }
            }
        }
    }
    for (target, recipes) in templates {
        propagate(target, &recipes, &edges, out);
    }
}

fn propagate(target: MethodRef, recipes: &[Template], edges: &Calls, out: &mut BTreeSet<String>) {
    let mut stack = vec![(
        target,
        (0..recipes[0].arity)
            .map(Binding::Parameter)
            .collect::<Vec<_>>(),
        Vec::new(),
    )];
    let mut seen = HashSet::new();
    while let Some((method, args, mut path)) = stack.pop() {
        let Some(callers) = edges.get(&method) else {
            continue;
        };
        if path.contains(&method) || !seen.insert((method.clone(), args.clone())) {
            continue;
        }
        path.push(method);
        for Call {
            caller,
            args: input,
            edits,
        } in callers
        {
            let bound = args
                .iter()
                .map(|a| match a {
                    Binding::Parameter(i) => input[*i].clone(),
                    Binding::SimpleName(i) => input[*i].simple(),
                    other => other.clone(),
                })
                .collect::<Vec<_>>();
            let mut unresolved = false;
            for recipe in recipes {
                if let Some(xml) = recipe.instantiate(&bound) {
                    out.extend(edits.iter().filter_map(|edit| edit.apply(&xml)));
                    out.insert(xml);
                } else {
                    unresolved = true;
                }
            }
            if unresolved
                && bound
                    .iter()
                    .any(|arg| matches!(arg, Binding::Parameter(_) | Binding::SimpleName(_)))
            {
                stack.push((caller.clone(), bound, path.clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwarded_names_stay_paired_across_a_cycle() {
        use Binding::{Literal as L, Parameter as P};
        let method = |name: &str| MethodRef {
            class: "Probe".into(),
            name: name.into(),
            descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/io/InputStream;".into(),
        };
        let calls = Calls::from([
            (
                method("stream"),
                vec![Call::new(method("wrap"), vec![P(1), P(0)])],
            ),
            (
                method("wrap"),
                vec![
                    Call::new(method("stream"), vec![P(0), P(1)]),
                    Call::new(method("root"), vec![L("first".into()), L("A".into())]),
                    Call::new(method("root"), vec![L("second".into()), L("B".into())]),
                ],
            ),
        ]);
        let recipe = Template {
            recipe: "\u{1}.\u{1}".into(),
            args: vec![
                Argument::Name(0, Name::Bean),
                Argument::Name(1, Name::Member),
            ],
            arity: 2,
        };
        let mut out = BTreeSet::new();
        propagate(method("stream"), &[recipe], &calls, &mut out);
        assert_eq!(out, BTreeSet::from(["A.first".into(), "B.second".into()]));
    }
}
