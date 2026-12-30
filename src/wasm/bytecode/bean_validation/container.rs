//! Compile type-use constraints to extractor loops. No generic signatures or
//! annotations have to be parsed by the guest validation code.
use super::index::{CONVERT, CONVERT_LIST, CURRENT, PREFIX, VALID, flatten};
use super::*;
use crate::java::classfile::{
    ClassFile, TypeAnnotation, TypeAnnotationTarget as Target, TypePathStep as Step,
    signatures::{self, Argument, Type},
};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct TargetRules<T = index::Rule> {
    pub steps: Vec<(String, u8)>,
    pub ty: String,
    // Erasure determines metadata. All bounds participate in validator selection.
    pub additional_bounds: Box<[String]>,
    pub arguments: Vec<String>,
    pub constraints: Vec<T>,
}

pub(super) fn descriptor(t: &Type) -> String {
    match t {
        Type::Class { name, .. } => format!("L{name};"),
        Type::Array(t) => format!("[{}", descriptor(t)),
        Type::Primitive(p) => p.to_string(),
        Type::Variable(_) => "Ljava/lang/Object;".into(),
    }
}

// Innermost declaration first. An enclosing method's signature belongs
// between its local class and its declaring class, not to every overload.
pub(super) struct Scope<'a> {
    pub(super) file: &'a ClassFile,
    parameters: Vec<Vec<signatures::TypeParameter>>,
}

impl<'a> Scope<'a> {
    pub(super) fn new<R: Read + Seek>(file: &'a std::rc::Rc<ClassFile>, l: &mut Linker<R>) -> Self {
        let mut parameters = Vec::new();
        // Only a generic member signature can name an enclosing type
        // variable inside a container. Avoid opening outer classes otherwise.
        if !file
            .fields
            .iter()
            .filter_map(|f| f.signature.as_deref())
            .chain(file.methods.iter().filter_map(|m| m.signature.as_deref()))
            .any(|s| s.contains('<') && s.contains('T'))
        {
            return Self { file, parameters };
        }
        let mut current = file.clone();
        let mut seen = std::collections::BTreeSet::new();
        loop {
            if let Some(sig) = current
                .signature
                .as_deref()
                .filter(|s| s.starts_with('<'))
                .and_then(signatures::class)
            {
                parameters.push(sig.parameters);
            }
            if current.reflected_class_modifiers() & STATIC != 0 {
                break;
            }
            let Some(name) = current.enclosing_class_name() else {
                break;
            };
            if !seen.insert(name.to_owned()) {
                break;
            }
            let Some(owner) = l.classes.bean_file(name) else {
                break;
            };
            if let Some((method, desc)) = current
                .enclosing_method
                .as_ref()
                .and_then(|info| info.method.as_ref())
            {
                let Some(m) = owner
                    .methods
                    .iter()
                    .find(|m| m.name == *method && m.descriptor == *desc)
                else {
                    break;
                };
                if let Some(sig) = m.signature.as_deref().and_then(signatures::method) {
                    parameters.push(sig.parameters);
                }
                if m.access & STATIC != 0 {
                    break;
                }
            }
            current = owner;
        }
        Self { file, parameters }
    }
}

// A constraint on a wildcard validates values read from the container.
// A lower bound only constrains writes, so it cannot narrow that type.
pub(super) fn read_type(argument: &Argument) -> &Type {
    static OBJECT: std::sync::LazyLock<Type> = std::sync::LazyLock::new(|| Type::Class {
        name: "java/lang/Object".into(),
        arguments: Vec::new(),
        owner: None,
    });
    match argument {
        Argument::Exact(t) | Argument::Extends(t) => t,
        Argument::Any | Argument::Super(_) => &OBJECT,
    }
}

fn variable_bounds<'a>(
    variable: &str,
    scope: &'a Scope<'_>,
    method: &'a [signatures::TypeParameter],
) -> &'a [Type] {
    let mut name = variable;
    // Once a declaration is found, resolve its own bound in that scope
    // or farther out. Inner names must not shadow an outer bound.
    for declarations in std::iter::once(method).chain(scope.parameters.iter().map(Vec::as_slice)) {
        let mut remaining = declarations.len();
        while let Some(parameter) = declarations.iter().find(|p| p.name == name) {
            if remaining == 0 {
                return &[];
            }
            remaining -= 1;
            match parameter.bounds.first() {
                Some(Type::Variable(next)) => name = next,
                _ => return &parameter.bounds,
            }
        }
    }
    &[]
}

pub(super) fn element_type(
    ty: &Type,
    scope: &Scope<'_>,
    method: &[signatures::TypeParameter],
) -> (String, Box<[String]>) {
    if let Type::Variable(name) = ty
        && let Some((first, rest)) = variable_bounds(name, scope, method).split_first()
    {
        return (descriptor(first), rest.iter().map(descriptor).collect());
    }
    (element_descriptor(ty, scope, method), Box::default())
}

fn element_descriptor(
    ty: &Type,
    scope: &Scope<'_>,
    method: &[signatures::TypeParameter],
) -> String {
    let mut element = ty;
    let mut arrays = 0;
    while let Type::Array(component) = element {
        arrays += 1;
        element = component;
    }
    if let Type::Variable(name) = element
        && let Some(first) = variable_bounds(name, scope, method).first()
    {
        return "[".repeat(arrays) + &descriptor(first);
    }
    descriptor(ty)
}

// Resolve the declared element type at link time, including empty containers
// where there is no runtime value from which to infer a validator.
pub(super) fn arguments(
    ty: &Type,
    scope: &Scope<'_>,
    method: &[signatures::TypeParameter],
) -> Vec<String> {
    match ty {
        Type::Class { arguments, .. } => arguments
            .iter()
            .map(|arg| element_descriptor(read_type(arg), scope, method))
            .collect(),
        Type::Array(inner) => vec![element_descriptor(inner, scope, method)],
        _ => Vec::new(),
    }
}

pub(super) fn extract(
    custom: &custom::Registry,
    scope: &Scope<'_>,
    bytes: Option<&[u8]>,
    signature: Option<&str>,
    getter: bool,
) -> Result<Vec<TargetRules>> {
    let mut targets = Vec::new();
    let (Some(signature), Some(bytes)) = (signature, bytes) else {
        return Ok(targets);
    };
    let target = if getter {
        Target::Return
    } else {
        Target::Field
    };
    let mut parsed = None;
    for a in scope.file.type_annotations(Some(bytes))? {
        if a.target != target || !relevant(custom, &a) {
            continue;
        }
        let pair = parsed.get_or_insert_with(|| {
            if getter {
                let method = signatures::method(signature)?;
                Some((method.result, method.parameters))
            } else {
                Some((signatures::field(signature)?, Vec::new()))
            }
        });
        if let Some((ty, parameters)) = pair {
            add_target(&mut targets, custom, scope, ty, parameters, a);
        }
    }
    Ok(targets)
}

// Parse the attribute once per method. Keep annotation order within each
// parameter, and leave ignored XML sites untouched until they are requested.
#[derive(Default)]
pub(super) struct MethodTargets {
    parameters: std::collections::BTreeMap<u8, Vec<TargetRules>>,
    result: Vec<TargetRules>,
}

impl MethodTargets {
    pub(super) fn read(
        custom: &custom::Registry,
        scope: &Scope<'_>,
        bytes: &[u8],
        signature: &signatures::MethodSignature,
    ) -> Result<Self> {
        let mut out = Self::default();
        for a in scope.file.type_annotations(Some(bytes))? {
            if !relevant(custom, &a) {
                continue;
            }
            let (targets, ty) = match a.target {
                Target::Parameter(n) => {
                    let Some(ty) = signature.formals.get(n as usize) else {
                        continue;
                    };
                    (out.parameters.entry(n).or_default(), ty)
                }
                Target::Return => (&mut out.result, &signature.result),
                _ => continue,
            };
            add_target(targets, custom, scope, ty, &signature.parameters, a);
        }
        Ok(out)
    }

    pub(super) fn take(&mut self, target: Target, last: bool) -> Vec<TargetRules> {
        let rules = match target {
            Target::Parameter(n) => self.parameters.get_mut(&n),
            Target::Return => Some(&mut self.result),
            _ => None,
        };
        let Some(rules) = rules else {
            return Vec::new();
        };
        if last {
            std::mem::take(rules)
        } else {
            rules.clone()
        }
    }
}

fn relevant(custom: &custom::Registry, a: &TypeAnnotation) -> bool {
    let d = a.annotation.descriptor.as_str();
    !a.path.is_empty()
        && (custom.contains(d)
            || d.starts_with(PREFIX)
            || matches!(d, VALID | CONVERT | CONVERT_LIST))
}

fn add_target(
    targets: &mut Vec<TargetRules>,
    custom: &custom::Registry,
    scope: &Scope<'_>,
    mut ty: &Type,
    parameters: &[signatures::TypeParameter],
    a: TypeAnnotation,
) {
    let mut steps = Vec::new();
    for step in a.path {
        match step {
            // An annotation on the bound is not on the wildcard itself.
            Step::Wildcard => return,
            Step::Inner => continue,
            _ => {}
        }
        let (
            Step::Argument(n),
            Type::Class {
                name, arguments, ..
            },
        ) = (step, ty)
        else {
            return;
        };
        let Some(argument) = arguments.get(n as usize) else {
            return;
        };
        steps.push((name.clone(), n));
        ty = read_type(argument);
    }
    if steps.is_empty() {
        return;
    }
    let constraints = flatten(custom, vec![a.annotation]);
    if let Some(existing) = targets.iter_mut().find(|x| x.steps == steps) {
        existing.constraints.extend(constraints);
    } else {
        let (erased, additional_bounds) = element_type(ty, scope, parameters);
        targets.push(TargetRules {
            steps,
            ty: erased,
            additional_bounds,
            arguments: arguments(ty, scope, parameters),
            constraints,
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    List,
    Array,
    Iterable,
    Key,
    Value,
    Optional,
    Custom(Option<u8>, u32),
}
use Kind::*;
const OPT: Builtin = Builtin::Http(super::super::http::Class::Optional);
impl Kind {
    pub(super) fn resolve<R: Read + Seek>(
        name: &str,
        index: u8,
        extractors: Option<&extractor::Extractors>,
        l: &mut Linker<R>,
    ) -> Result<Option<Self>> {
        if name.starts_with("[L") {
            return Ok(Some(Array));
        }
        let owner = l.classes.load(name)?;
        for (base, kind) in [
            (OPT, Optional),
            (J(C::Map), if index == 0 { Key } else { Value }),
            (J(C::List), List),
            (J(C::Iterable), Iterable),
        ] {
            let target = l.classes.load_builtin(base);
            if l.classes.is_assignable(owner, target) {
                if matches!(kind, Key | Value | List | Iterable)
                    && l.classes.builtin(owner).is_none()
                    && let Some(extractors) = extractors
                {
                    let slots = extractors.standard_slots(name, base.name(), l);
                    return Ok(
                        match (slots.key == Some(index), slots.element == Some(index)) {
                            (true, false) => Some(Key),
                            (false, true) if matches!(kind, Key | Value) => Some(Value),
                            (false, true) => Some(kind),
                            _ => None,
                        },
                    );
                }
                return Ok(Some(kind));
            }
        }
        Ok(None)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Layer {
    pub kind: Kind,
    // Position on the declared class, independent of the extractor's
    // position on List<E> or Map<K,V>.
    argument: Option<u8>,
    pub source: u32,
    pub class: u32,
    pub key: u32,
    pub index: u32,
}
const FIRST: u32 = visits::SCRATCH + 1;
impl Layer {
    fn open<R: Read + Seek>(
        kind: Kind,
        depth: usize,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Self> {
        let source = FIRST + 4 * depth as u32;
        let iter = source + 1;
        let key = source + 2;
        let index = source + 3;
        c.extend([
            W::LocalGet(CURRENT),
            W::LocalTee(source),
            W::RefIsNull,
            W::I32Eqz,
            W::If(EMPTY),
            W::LocalGet(source),
        ]);
        if kind == Array {
            // The actual array can have a narrower component than the
            // declared type. Keep the declared class for path metadata.
            let heap = l.classes.reference_array().unwrap();
            c.extend([
                W::Drop,
                W::I32Const(0),
                W::LocalSet(index),
                W::Block(EMPTY),
                W::Loop(EMPTY),
                W::LocalGet(index),
                W::LocalGet(source),
                cast(heap),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(source),
                cast(heap),
                W::LocalGet(index),
                W::ArrayGet(heap),
                W::LocalSet(CURRENT),
            ]);
        } else if kind == Optional {
            c.extend([
                W::RefNull(NULL_REF),
                W::Call(virtual_call(
                    OPT,
                    "orElse",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::LocalSet(CURRENT),
            ]);
        } else {
            if matches!(kind, Key | Value) {
                c.push(W::Call(virtual_call(
                    J(C::Map),
                    "entrySet",
                    "()Ljava/util/Set;",
                    l,
                )?));
            }
            c.extend([
                W::Call(virtual_call(
                    J(C::Iterable),
                    "iterator",
                    "()Ljava/util/Iterator;",
                    l,
                )?),
                W::LocalSet(iter),
                W::I32Const(0),
                W::LocalSet(index),
                W::Block(EMPTY),
                W::Loop(EMPTY),
                W::LocalGet(iter),
                W::Call(virtual_call(J(C::Iterator), "hasNext", "()Z", l)?),
                W::I32Eqz,
                W::BrIf(1),
                W::LocalGet(iter),
                W::Call(virtual_call(J(C::Iterator), "next", OBJECT, l)?),
                W::LocalSet(CURRENT),
            ]);
            if matches!(kind, Key | Value) {
                c.extend([
                    W::LocalGet(CURRENT),
                    W::Call(virtual_call(J(C::MapEntry), "getKey", OBJECT, l)?),
                    W::LocalSet(key),
                ]);
                if kind == Value {
                    c.extend([
                        W::LocalGet(CURRENT),
                        W::Call(virtual_call(J(C::MapEntry), "getValue", OBJECT, l)?),
                    ]);
                } else {
                    c.push(W::LocalGet(key));
                }
                c.push(W::LocalSet(CURRENT));
            }
        }
        Ok(Self {
            kind,
            argument: (kind != Array).then_some(u8::from(kind == Value)),
            source,
            key,
            index,
            class,
        })
    }
    fn close(self, c: &mut Code) {
        if self.kind != Optional {
            if matches!(self.kind, List | Array | Iterable) {
                c.extend([
                    W::LocalGet(self.index),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(self.index),
                ]);
            }
            c.extend([W::Br(0), W::End, W::End]);
        }
        c.extend([W::End, W::LocalGet(self.source), W::LocalSet(CURRENT)]);
    }
}

struct StandardElement<'a> {
    owner: &'a str,
    kind: Kind,
    position: Option<u8>,
    fixed: Option<String>,
}

fn standard_element<'a, R: Read + Seek>(
    ty: &'a str,
    extractors: &extractor::Extractors,
    l: &mut Linker<R>,
) -> Result<Option<StandardElement<'a>>> {
    let name = if ty.starts_with("[L") {
        ty
    } else if let Some(name) = ty.strip_prefix('L').and_then(|n| n.strip_suffix(';')) {
        name
    } else {
        return Ok(None);
    };
    // Whole-container @Valid selects values, never keys.
    let Some(kind) = Kind::resolve(name, 1, None, l)? else {
        return Ok(None);
    };
    let base = match kind {
        Value => Some("java/util/Map"),
        List => Some("java/util/List"),
        Iterable => Some("java/lang/Iterable"),
        _ => None,
    };
    if let Some(base) = base {
        let owner = l.classes.load(name)?;
        if l.classes.builtin(owner).is_none() {
            let slots = extractors.standard_slots(name, base, l);
            return Ok(Some(StandardElement {
                owner: name,
                kind,
                position: slots.element.filter(|i| Some(*i) != slots.key),
                fixed: slots.fixed,
            }));
        }
    }
    Ok(Some(StandardElement {
        owner: name,
        kind,
        position: Some(u8::from(kind == Value)),
        fixed: None,
    }))
}

pub(super) fn legacy<R: Read + Seek>(
    ty: &str,
    extractors: &extractor::Extractors,
    l: &mut Linker<R>,
) -> Result<Option<(String, u8)>> {
    let Some(element) = standard_element(ty, extractors, l)? else {
        return Ok(None);
    };
    // A fixed element type has no parameter on the declared class.
    // Address its standard extractor using the declaring interface.
    Ok(Some(match element.position {
        Some(i) => (element.owner.to_owned(), i),
        None if element.kind == Value => ("java/util/Map".to_owned(), 1),
        None if element.kind == List => ("java/util/List".to_owned(), 0),
        None => ("java/lang/Iterable".to_owned(), 0),
    }))
}

// Reuse the standard loop when an application extractor can override it.
// Deliver its values to the same callback so nested constraints are emitted
// once, even if several consecutive layers can each be overridden.
pub(super) fn forward_standard<R: Read + Seek>(
    kind: Kind,
    depth: usize,
    receiver: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let class = l.classes.load_builtin(match kind {
        Optional => OPT,
        List => J(C::List),
        Key | Value => J(C::Map),
        Iterable => J(C::Iterable),
        Array | Custom(..) => unreachable!(),
    });
    let layer = Layer::open(kind, depth, class, l, c)?;
    c.push(W::LocalGet(receiver));
    let (method, desc) = match kind {
        Optional => {
            c.push(W::RefNull(NULL_REF));
            ("value", "(Ljava/lang/String;Ljava/lang/Object;)V")
        }
        List => {
            c.extend([
                W::Call(concat::word("<list element>", l)),
                W::LocalGet(layer.index),
            ]);
            ("indexedValue", "(Ljava/lang/String;ILjava/lang/Object;)V")
        }
        Iterable => {
            c.push(W::Call(concat::word("<iterable element>", l)));
            ("iterableValue", "(Ljava/lang/String;Ljava/lang/Object;)V")
        }
        Key | Value => {
            let label = if kind == Key {
                "<map key>"
            } else {
                "<map value>"
            };
            c.extend([W::Call(concat::word(label, l)), W::LocalGet(layer.key)]);
            (
                "keyedValue",
                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
            )
        }
        Array | Custom(..) => unreachable!(),
    };
    c.extend([
        W::LocalGet(CURRENT),
        W::Call(virtual_call(extractor::interface(), method, desc, l)?),
    ]);
    layer.close(c);
    Ok(())
}

pub(super) fn enter_custom<R: Read + Seek>(
    choice: extractor::Choice,
    name: &str,
    fallback: Option<Code>,
    layers: &[Layer],
    custom: &custom::Registry,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<(Layer, extractor::Resume)> {
    let source = FIRST + 4 * layers.len() as u32;
    let receiver = l.builtin_instance(B(extractor::receiver(custom.executable)));
    let arg = choice.argument;
    let resume = custom.extractors.start(
        name,
        &choice,
        fallback,
        custom.executable,
        layers,
        source,
        l,
        c,
    )?;
    let layer = Layer {
        kind: Custom(arg, receiver),
        argument: arg,
        source,
        class: l.classes.load(name)?,
        key: source + 2,
        index: source + 3,
    };
    Ok((layer, resume))
}

pub(super) fn enter<R: Read + Seek>(
    rules: &TargetRules,
    cascading: bool,
    optional_first: bool,
    custom: &custom::Registry,
    depth: &mut usize,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<(Vec<Layer>, Vec<extractor::Resume>)> {
    let mut layers = Vec::new();
    let mut resumes = Vec::new();
    for (name, arg) in &rules.steps {
        if let Some(mut provider) = custom.extractors.choices(name, Some(*arg), cascading) {
            provider.standard = Kind::resolve(name, *arg, Some(&custom.extractors), l)?
                .filter(|kind| *kind != Array);
            if provider.standard.is_some() {
                // Reserve the next layer for the built-in iterator. The callback
                // uses a separate frame and can reuse that layer for nested values.
                *depth = (*depth).max(layers.len() + 2);
            }
            let fallback = (optional_first && layers.is_empty()).then(Vec::new);
            let (layer, resume) = enter_custom(provider, name, fallback, &layers, custom, l, c)?;
            resumes.push(resume);
            layers.push(layer);
            continue;
        }
        let Some(kind) = Kind::resolve(name, *arg, Some(&custom.extractors), l)? else {
            throw(B(DeclarationException), l, c);
            break;
        };
        let class = l.classes.load(name)?;
        let mut layer = Layer::open(kind, layers.len(), class, l, c)?;
        layer.argument = (kind != Array).then_some(*arg);
        if kind == Array {
            layer.class = l.classes.load("[Ljava/lang/Object;")?;
        }
        layers.push(layer);
    }
    *depth = (*depth).max(layers.len());
    Ok((layers, resumes))
}

pub(super) fn leave(
    layers: Vec<Layer>,
    mut resumes: Vec<extractor::Resume>,
    custom: &custom::Registry,
    c: &mut Code,
) {
    for layer in layers.into_iter().rev() {
        if matches!(layer.kind, Custom(..)) {
            custom
                .extractors
                .finish(resumes.pop().expect("custom receiver"), c);
        } else {
            layer.close(c);
        }
    }
}

pub(super) fn locals(depth: usize) -> impl Iterator<Item = ValType> {
    (0..depth).flat_map(|_| [PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn path<R: Read + Seek>(
    key: PathName,
    layers: &[Layer],
    cascade: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let path = l.builtin_instance(B(BeanPath));
    // Executable validation keeps provider names on the method node.
    // Preserve them through a container or cascade without calling the provider again.
    let mut parameter = Code::new();
    if let PathName::Parameter(index) = key {
        field(l.builtin_instance(B(Frame)), 2, 6, &mut parameter);
        parameter.extend([
            cast(path),
            W::StructGet {
                struct_type_index: path,
                field_index: 5,
            },
            W::I32Const(index),
            W::Call(virtual_call(J(C::List), "get", "(I)Ljava/lang/Object;", l)?),
        ]);
    }
    let mut name = key;
    let mut element = false;
    let mut dynamic = None;
    let emit_name = |name, dynamic: Option<(u32, u32)>, c: &mut Code| {
        if let Some((ty, source)) = dynamic {
            field(ty, extractor::NAME, source, c);
        } else {
            match name {
                PathName::Literal(id) => c.push(W::Call(id)),
                PathName::Parameter(_) => c.extend(parameter.iter().cloned()),
            }
        }
    };
    for layer in layers.iter().filter(|step| step.kind != Optional) {
        let concat = virtual_call(
            Builtin::String,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?;
        let boxed = static_call(
            0,
            Builtin::Wrapper(Primitive::Int),
            "valueOf",
            "(I)Ljava/lang/Integer;",
            l,
        )?;
        // A transparent outer extractor contributes no path segment. If
        // there is another layer, that layer supplies the previous suffix.
        let inherited_kind = if let Some((receiver, source)) = dynamic {
            use super::index::{INDEX, TEMP};
            let next_name = source + 1;
            c.push(W::LocalSet(TEMP));
            field(receiver, extractor::NAME, source, c);
            c.extend([
                W::LocalTee(next_name),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            field(path, 1, TEMP, c);
            c.push(W::LocalSet(next_name));
            field(path, 7, TEMP, c);
            c.push(W::LocalSet(INDEX));
            field(path, 0, TEMP, c);
            c.extend([
                W::Else,
                W::I32Const(1),
                W::LocalSet(INDEX),
                W::LocalGet(TEMP),
                W::End,
                W::LocalGet(next_name),
                W::LocalGet(next_name),
            ]);
            true
        } else {
            emit_name(name, None, c);
            emit_name(name, None, c);
            false
        };
        if let Custom(arg, receiver) = layer.kind {
            extractor::location(
                receiver,
                layer.source,
                layer.class,
                arg,
                concat,
                boxed,
                l,
                c,
            )?;
            if inherited_kind {
                c.push(W::LocalGet(super::index::INDEX));
            } else if element {
                c.push(W::I32Const(1));
            } else {
                cascade::kind(l, c);
            }
            field(receiver, extractor::MODE, layer.source, c);
            c.extend([W::I32Eqz, W::I32Eqz, W::StructNew(path)]);
            dynamic = Some((receiver, layer.source));
            element = true;
            continue;
        }
        dynamic = None;
        let prefix = layer
            .argument
            .and_then(|arg| extractor::type_marker(layer.class, arg, l));
        let prefix = prefix.map(|mut text| {
            text.push('[');
            text
        });
        c.extend([
            W::Call(concat::word(prefix.as_deref().unwrap_or("["), l)),
            W::Call(concat),
        ]);
        match layer.kind {
            List | Array => c.extend([
                W::LocalGet(layer.index),
                W::Call(static_call(
                    0,
                    Builtin::String,
                    "valueOf",
                    "(I)Ljava/lang/String;",
                    l,
                )?),
                W::Call(concat),
            ]),
            Key | Value => c.extend([
                W::LocalGet(layer.key),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::Call(concat::word("", l)),
                W::Else,
                W::LocalGet(layer.key),
                W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
                W::End,
                W::Call(concat),
            ]),
            _ => {}
        }
        c.extend([W::Call(concat::word("]", l)), W::Call(concat)]);
        if matches!(layer.kind, List | Array) {
            c.extend([W::LocalGet(layer.index), W::Call(boxed)])
        } else {
            c.push(W::RefNull(NULL_REF))
        }
        c.push(if matches!(layer.kind, Key | Value) {
            W::LocalGet(layer.key)
        } else {
            W::RefNull(NULL_REF)
        });
        c.push(W::Call(l.class_mirror(layer.class).1));
        if let Some(arg) = layer.argument {
            c.extend([W::I32Const(i32::from(arg)), W::Call(boxed)]);
        } else {
            c.push(W::RefNull(NULL_REF));
        }
        if inherited_kind {
            c.push(W::LocalGet(super::index::INDEX));
        } else if element {
            c.push(W::I32Const(1));
        } else {
            cascade::kind(l, c);
        }
        c.extend([W::I32Const(1), W::StructNew(path)]);
        name = PathName::Literal(concat::word(
            match layer.kind {
                List => "<list element>",
                Array => "<array element>",
                Key => "<map key>",
                Value => "<map value>",
                Iterable => "<iterable element>",
                Optional | Custom(..) => unreachable!(),
            },
            l,
        ));
        element = true;
    }
    // Cascading replaces the final synthetic element with the child's property.
    if !cascade || !element {
        // A null node name denotes a transparent, single-value container.
        if dynamic.is_some() {
            emit_name(name, dynamic, c);
            // The path currently on the stack must survive both branches.
            c.extend([
                W::RefIsNull,
                W::LocalSet(super::index::INDEX),
                W::LocalSet(super::index::TEMP),
                W::LocalGet(super::index::INDEX),
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(super::index::TEMP),
                W::Else,
                W::LocalGet(super::index::TEMP),
            ]);
        }
        emit_name(name, dynamic, c);
        emit_name(name, dynamic, c);
        c.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
        if cascade && layers.last().is_some_and(|step| step.kind == Optional) {
            let ty = l.classes.load_builtin(OPT);
            c.extend([
                W::Call(l.class_mirror(ty).1),
                W::I32Const(0),
                W::Call(static_call(
                    0,
                    Builtin::Wrapper(Primitive::Int),
                    "valueOf",
                    "(I)Ljava/lang/Integer;",
                    l,
                )?),
            ]);
        } else {
            c.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
        }
        if element {
            c.push(W::I32Const(1));
        } else {
            cascade::kind(l, c);
        }
        c.extend([W::I32Const(0), W::StructNew(path)]);
        if dynamic.is_some() {
            c.push(W::End);
        }
    }
    Ok(())
}

pub(super) fn emit_constraint<'a, R: Read + Seek>(
    ty: &'a str,
    additional_bounds: &[String],
    arguments: &'a [String],
    a: &index::Rule,
    layers: &mut Vec<Layer>,
    key: PathName,
    custom: &'a custom::Registry,
    depth: &mut usize,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use crate::java::classfile::AnnotationValue as A;
    let has = |marker: &str| match a.elements.get("payload") {
        Some(A::Array(values)) => values
            .iter()
            .any(|value| matches!(value,A::Class(d) if d==marker)),
        _ => false,
    };
    let unwrap = has("Ljakarta/validation/valueextraction/Unwrapping$Unwrap;");
    if has("Ljakarta/validation/valueextraction/Unwrapping$Skip;") {
        if unwrap {
            throw(B(DeclarationException), l, c);
        }
        return custom.emit(a, ty, additional_bounds, Some(key), layers, l, c);
    }
    let selected = ty
        .strip_prefix('L')
        .and_then(|name| name.strip_suffix(';'))
        .and_then(|name| {
            custom
                .extractors
                .unwrapping(name, unwrap)
                .map(|choice| (name, choice))
        });
    if let Some((name, choice)) = &selected {
        c.push(W::Block(EMPTY));
        if custom.extractors.emit_unwrapped(
            choice,
            name,
            unwrap,
            arguments,
            a,
            key,
            layers,
            custom,
            depth,
            FIRST + 4 * layers.len() as u32 + 3,
            l,
            c,
        )? {
            c.push(W::End);
            return Ok(());
        }
    }
    let before = layers.len();
    let value = unwrap_standard(
        ty,
        arguments,
        unwrap,
        &custom.extractors,
        layers,
        depth,
        l,
        c,
    )?;
    // After unwrapping, the declared bounds of the container no longer apply.
    let bounds = if layers.len() == before {
        additional_bounds
    } else {
        &[]
    };
    custom.emit(a, &value, bounds, Some(key), layers, l, c)?;
    if layers.len() > before {
        layers.pop().unwrap().close(c);
    }
    if selected.is_some() {
        c.push(W::End);
    }
    Ok(())
}

// Empty primitive optionals contribute null, distinct from an absent container.
fn unwrap_standard<'a, R: Read + Seek>(
    ty: &'a str,
    arguments: &'a [String],
    unwrap: bool,
    extractors: &extractor::Extractors,
    layers: &mut Vec<Layer>,
    depth: &mut usize,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<std::borrow::Cow<'a, str>> {
    use super::super::streams::Class as S;
    let (kind, get, desc, p, result) = match ty {
        "Ljava/util/OptionalInt;" => (S::OptionalInt, "getAsInt", "()I", Primitive::Int, "I"),
        "Ljava/util/OptionalLong;" => (S::OptionalLong, "getAsLong", "()J", Primitive::Long, "J"),
        "Ljava/util/OptionalDouble;" => (
            S::OptionalDouble,
            "getAsDouble",
            "()D",
            Primitive::Double,
            "D",
        ),
        _ if unwrap => {
            if let Some(element) = standard_element(ty, extractors, l)?
                && element.kind != Value
            {
                let class = l.classes.load(element.owner)?;
                let mut layer = Layer::open(element.kind, layers.len(), class, l, c)?;
                // An inherited extractor can project onto a different type
                // parameter. A fixed element has no parameter to display.
                if element.kind != Array {
                    layer.argument = element.position;
                }
                layers.push(layer);
                *depth = (*depth).max(layers.len());
                if let Some(fixed) = element.fixed {
                    return Ok(fixed.into());
                }
                return Ok(element
                    .position
                    .and_then(|i| arguments.get(usize::from(i)))
                    .map_or("Ljava/lang/Object;", String::as_str)
                    .into());
            }
            throw(B(DeclarationException), l, c);
            return Ok(ty.into());
        }
        _ => return Ok(ty.into()),
    };
    let source = FIRST + 4 * layers.len() as u32;
    let b = Builtin::Streams(kind);
    c.extend([
        W::LocalGet(CURRENT),
        W::LocalTee(source),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(source),
        W::Call(virtual_call(b, "isPresent", "()Z", l)?),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(source),
        W::Call(virtual_call(b, get, desc, l)?),
        W::Call(static_call(
            0,
            Builtin::Wrapper(p),
            "valueOf",
            &p.factory_descriptor(),
            l,
        )?),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::LocalSet(CURRENT),
    ]);
    layers.push(Layer {
        source,
        class: l.classes.load_builtin(b),
        kind: Optional,
        argument: None,
        key: source + 2,
        index: source + 3,
    });
    *depth = (*depth).max(layers.len());
    Ok(result.into())
}
