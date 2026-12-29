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
use replace::{Edit, Edits};
use std::collections::{BTreeMap, HashMap, HashSet};

enum Argument {
    Literal(String),
    Name(usize, Name),
    ClassName(usize, Accessor, Option<Name>),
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
    accessor: Option<Accessor>,
}
impl Operand<'_> {
    fn binding(self, locals: &Locals) -> Option<Binding> {
        let value = locals.value(self.op)?;
        Some(match self.accessor {
            Some(accessor) => value.class_name(accessor),
            None => value,
        })
    }
}
fn class_accessor(method: &MethodRef) -> bool {
    method.class == "java/lang/Class"
        && matches!(
            method.name.as_str(),
            "getName" | "getSimpleName" | "getTypeName"
        )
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
            accessor: match method.name.as_str() {
                "getSimpleName" => Some(Accessor::Simple),
                "getTypeName" => Some(Accessor::Type),
                _ => None,
            },
        });
    }
    Some(Operand { op, accessor: None })
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Accessor {
    Simple,
    Type,
}

fn binary_type(binary: &str) -> Option<(&str, usize)> {
    let element = binary.trim_start_matches('[');
    let dimensions = binary.len() - element.len();
    let name = if dimensions == 0 {
        element
    } else if dimensions > 255 {
        return None;
    } else if let Some(reference) = element.strip_prefix('L').and_then(|s| s.strip_suffix(';')) {
        reference
    } else {
        Primitive::VALUES
            .iter()
            .find(|ty| ty.descriptor() == element)?
            .name()
    };
    valid_name(name).then_some((name, dimensions))
}

impl Accessor {
    fn resolve(self, binary: &str) -> Option<String> {
        let (name, dimensions) = binary_type(binary)?;
        let base = match self {
            Self::Simple => simple_name(name)?,
            Self::Type => name,
        };
        Some(format!("{base}{}", "[]".repeat(dimensions)))
    }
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
        return binary_type(name).is_some();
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
            if let Binding::ClassName(i, accessor) = binding {
                let kind = attribute(prefix, tail);
                if kind.is_none()
                    && !(prefix.trim_end().ends_with('>') && tail.trim_start().starts_with('<'))
                {
                    return None;
                }
                args.push(Argument::ClassName(i, accessor, kind));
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
            Name::Element | Name::ShortConstraint => !name.contains('.') && valid_name(name),
            _ => valid_name(name),
        }
    }
}

impl Template {
    fn instantiate(&self, values: &[Binding], from_call: bool) -> Option<String> {
        let mut pieces = self.recipe.split('\u{1}');
        let mut xml = pieces.next()?.to_owned();
        for arg in &self.args {
            let suffix = pieces.next()?;
            match arg {
                Argument::Literal(value) => xml.push_str(value),
                Argument::ClassName(i, accessor, kind) => {
                    let name = accessor.resolve(values[*i].text()?)?;
                    if kind.is_some_and(|k| !k.accepts(&name)) {
                        return None;
                    }
                    xml.push_str(&name);
                }
                Argument::Name(i, Name::Member)
                    if from_call && matches!(values[*i], Binding::Unknown | Binding::Result(_)) =>
                {
                    // Keep an unresolved member only after binding its owner
                    // and annotation at an actual invocation. Parameters of
                    // forwarding methods must still be traced to the caller.
                    xml.push('\u{1}');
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
    ClassName(usize, Accessor),
    Result(usize),
    Unknown,
}

impl Binding {
    fn class_name(&self, accessor: Accessor) -> Self {
        match self {
            Self::Parameter(i) => Self::ClassName(*i, accessor),
            Self::Literal(name) => accessor
                .resolve(name)
                .map(Self::Literal)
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

#[derive(Clone, Copy)]
enum Origin<'a> {
    Helper(&'a MethodRef, usize),
    Literal(usize),
}

struct Call {
    caller: MethodRef,
    args: Vec<Binding>,
    edits: Edits,
}

impl Call {
    fn new(caller: MethodRef, args: Vec<Binding>) -> Self {
        Self {
            caller,
            args,
            edits: Edits::default(),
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
            let mut returned = HashMap::<usize, (Origin, Option<usize>)>::new();
            let mut literals = Vec::new();
            for (i, (pc, op)) in ops.iter().enumerate() {
                let before = locals.before(&ops, i);
                if let Op::Call { method: target, .. } = op
                    && Edit::applies(target)
                    && let Some((receiver, edit)) = Edit::read(file, release, &locals, before)
                {
                    let source = match receiver {
                        Binding::Literal(xml) if xml.contains("<constraint-mappings") => {
                            literals.push((xml, Edits::default(), false));
                            Some((Origin::Literal(literals.len() - 1), None))
                        }
                        Binding::Result(site) => returned.get(&site).copied(),
                        _ => None,
                    };
                    if let Some((origin, parent)) = source {
                        let edits = match origin {
                            Origin::Literal(index) => &mut literals[index].1,
                            Origin::Helper(callee, index) => {
                                &mut edges.get_mut(callee).unwrap()[index].edits
                            }
                        };
                        returned.insert(*pc, (origin, Some(edits.push(parent, edit))));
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
                    if let Some(xml) = item.instantiate(&vec![Binding::Unknown; item.arity], false)
                    {
                        if matches!(op, Op::Call { .. } | Op::InvokeDynamic(_)) {
                            returned.insert(*pc, (Origin::Literal(literals.len()), None));
                            literals.push((xml, Edits::default(), true));
                        } else {
                            out.insert(xml);
                        }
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
                        returned.insert(*pc, (Origin::Helper(callee, calls.len()), None));
                    }
                    calls.push(Call::new(method_ref(file, method), args));
                }
            }
            for (xml, edits, include_original) in literals {
                edits.collect(&xml, out);
                if include_original {
                    out.insert(xml);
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
                    Binding::ClassName(i, accessor) => input[*i].class_name(*accessor),
                    other => other.clone(),
                })
                .collect::<Vec<_>>();
            let mut unresolved = false;
            for recipe in recipes {
                if let Some(xml) = recipe.instantiate(&bound, true) {
                    edits.collect(&xml, out);
                    out.insert(xml);
                } else {
                    unresolved = true;
                }
            }
            if unresolved
                && bound
                    .iter()
                    .any(|arg| matches!(arg, Binding::Parameter(_) | Binding::ClassName(..)))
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
    fn class_names_preserve_dimensions_through_helpers() {
        let array = Binding::Literal("[[Ljava.lang.String;".into());
        assert_eq!(
            array.class_name(Accessor::Type).text(),
            Some("java.lang.String[][]")
        );
        assert_eq!(
            array.class_name(Accessor::Simple).text(),
            Some("String[][]")
        );
        assert_eq!(Accessor::Type.resolve("[[I").as_deref(), Some("int[][]"));
        assert_eq!(
            Accessor::Type.resolve("a.Outer$Inner").as_deref(),
            Some("a.Outer$Inner")
        );
        assert_eq!(Accessor::Simple.resolve("a.Outer$Inner"), None);
        assert_eq!(Accessor::Type.resolve("[V"), None);
        assert_eq!(Accessor::Type.resolve("[Linvalid"), None);
    }

    #[test]
    fn only_an_actual_call_can_leave_a_member_slot_open() {
        let recipe = Template {
            recipe: "<bean class='\u{1}'><field name='\u{1}'/></bean>".into(),
            args: vec![
                Argument::Name(0, Name::Bean),
                Argument::Name(1, Name::Member),
            ],
            arity: 2,
        };
        let owner = Binding::Literal("example.Row".into());
        let values = [owner.clone(), Binding::Unknown];
        assert_eq!(recipe.instantiate(&values, false), None);
        assert_eq!(
            recipe.instantiate(&values, true).as_deref(),
            Some("<bean class='example.Row'><field name='\u{1}'/></bean>")
        );
        assert_eq!(
            recipe.instantiate(&[owner, Binding::Parameter(0)], true),
            None
        );
        assert_eq!(
            recipe.instantiate(&[Binding::Unknown, Binding::Unknown], true),
            None
        );
    }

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
