//! Declaration data for the isolated annotation processor. Each binary type
//! occupies a single line, so its members can be entered lazily in the guest.
use super::*;
use crate::java::classfile::{
    AnnotationValue as Value, ModelAnnotation, ModelAttributes, ModelOwner, TypeAnnotation,
    TypeAnnotationTarget as Target, TypePathStep as Step,
};
use std::fmt::Write;

pub fn escape(s: &str) -> String {
    s.replace('%', "%25")
        .replace('|', "%7C")
        .replace(';', "%3B")
        .replace('\n', "%0A")
        .replace('\r', "%0D")
        .replace('\t', "%09")
        .replace('\u{c}', "%0C")
}

fn name(s: &str) -> String {
    s.replace(['/', '$'], ".")
}

fn qualified(n: &str, owner: Option<&Type>) -> String {
    if let Some(outer @ Type::Class { name: prefix, .. }) = owner {
        format!("{}.{}", display(outer), &n[prefix.len() + 1..])
    } else {
        name(n)
    }
}

fn display(t: &Type) -> String {
    match t {
        Type::Primitive(c) => match c {
            'B' => "byte",
            'C' => "char",
            'D' => "double",
            'F' => "float",
            'I' => "int",
            'J' => "long",
            'S' => "short",
            'Z' => "boolean",
            _ => "void",
        }
        .into(),
        Type::Variable(v) => v.clone(),
        Type::Intersection(bounds) => types(bounds, " & "),
        Type::Array(c) => format!("{}[]", display(c)),
        Type::Class {
            name: n,
            arguments,
            owner,
        } => {
            let mut result = qualified(n, owner.as_deref());
            if !arguments.is_empty() {
                let args = arguments
                    .iter()
                    .map(|a| match a {
                        Argument::Exact(t) => display(t),
                        Argument::Any => "?".into(),
                        Argument::Extends(t) => format!("? extends {}", display(t)),
                        Argument::Super(t) => format!("? super {}", display(t)),
                    })
                    .collect::<Vec<_>>();
                write!(result, "<{}>", args.join(",")).unwrap();
            }
            result
        }
    }
}

fn types(ts: &[Type], sep: &str) -> String {
    ts.iter().map(display).collect::<Vec<_>>().join(sep)
}
fn field(desc: &str) -> String {
    signature::field(desc)
        .as_ref()
        .map(display)
        .unwrap_or_else(|| name(desc))
}
fn quoted(value: &[u16]) -> String {
    format!(
        "\"{}\"",
        String::from_utf16_lossy(value)
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}
fn literal(c: &Constant, release: JavaVersion) -> String {
    match c {
        Constant::String(v) => quoted(v),
        Constant::Char(v) => format!("'\\u{v:04x}'"),
        Constant::Long(v) => format!("{v}L"),
        Constant::Float(_) => format!("{}f", String::from_utf16_lossy(&c.text(release))),
        _ => String::from_utf16_lossy(&c.text(release)),
    }
}

pub fn constant(
    resolver: &crate::java::compiler::resolve::Resolver<'_, '_>,
    source: usize,
    owner: Option<crate::java::compiler::enter::TypeId>,
    tree: &crate::java::compiler::syntax::expression::ExpressionTree,
    release: JavaVersion,
) -> Option<String> {
    use crate::java::compiler::{
        constants::Evaluator,
        syntax::{Type as SyntaxType, expression::ExprKind},
    };
    Evaluator {
        expression: |id| tree.get(id),
        reference: |kind: &ExprKind| {
            let field = resolver
                .annotation_field_reference(source, owner, true, kind, |id| tree.get(id))?;
            resolver.field_constant(field.field, field.access, &field.descriptor)
        },
        descriptor: |ty: &SyntaxType| {
            resolver
                .descriptor_with_dimensions(source, owner, ty, 0)
                .ok()
        },
        release,
    }
    .evaluate(tree.root)
    .map(|v| literal(&v, release))
}

fn value(v: &Value) -> String {
    match v {
        Value::Integer(i) => i.to_string(),
        Value::Narrow(b'C', i) => format!("'\\u{i:04x}'"),
        Value::Narrow(_, i) => i.to_string(),
        Value::Long(i) => format!("{i}L"),
        Value::Float(i) => literal(&Constant::Float(*i), JavaVersion::Java25),
        Value::Double(i) => literal(&Constant::Double(*i), JavaVersion::Java25),
        Value::Boolean(b) => b.to_string(),
        Value::String(s) => quoted(s),
        Value::Enum {
            descriptor,
            name: n,
        } => format!("{}.{n}", field(descriptor)),
        Value::Class(s) => format!("{}.class", field(s)),
        Value::Array(a) => format!("{{{}}}", a.iter().map(value).collect::<Vec<_>>().join(",")),
        Value::Annotation(a) => format!(
            "@{}({})",
            field(&a.descriptor),
            a.elements
                .iter()
                .map(|(k, v)| format!("{k}={}", value(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}
fn flags(access: u16, kind: &str, extra: Option<&Metadata>, owner: ModelOwner) -> String {
    let mut result = Vec::new();
    for (bit, s) in [
        (1, "PUBLIC"),
        (2, "PRIVATE"),
        (4, "PROTECTED"),
        (8, "STATIC"),
        (16, "FINAL"),
        (1024, "ABSTRACT"),
    ] {
        if access & bit != 0 {
            result.push(s);
        }
    }
    if kind == "METHOD" {
        for (bit, s) in [(32, "SYNCHRONIZED"), (256, "NATIVE"), (2048, "STRICTFP")] {
            if access & bit != 0 {
                result.push(s);
            }
        }
    } else if kind == "FIELD" {
        if access & 64 != 0 {
            result.push("VOLATILE");
        }
        if access & 128 != 0 {
            result.push("TRANSIENT");
        }
    }
    if extra.is_some_and(|data| data.deprecated.contains(&owner)) {
        result.push("DEPRECATED");
    }
    result.join(",")
}
fn params(
    out: &mut String,
    depth: u8,
    params: &[signature::TypeParameter],
    extra: Option<&Metadata>,
    owner: ModelOwner,
) {
    for (i, p) in params.iter().enumerate() {
        let class = owner == ModelOwner::Class;
        let target = if class {
            Target::ClassTypeParameter(i as u8)
        } else {
            Target::MethodTypeParameter(i as u8)
        };
        let ann = Uses::new(extra, owner, target).at(&[]);
        let first = extra
            .and_then(|m| m.first_bounds.get(&owner))
            .and_then(|indices| indices.get(i))
            .copied()
            .unwrap_or(0);
        let bounds = p
            .bounds
            .iter()
            .enumerate()
            .map(|(j, t)| {
                let Ok(index) = u8::try_from(j + usize::from(first)) else {
                    return display(t);
                };
                let target = if class {
                    Target::ClassBound(i as u8, index)
                } else {
                    Target::MethodBound(i as u8, index)
                };
                Uses::new(extra, owner, target).render(t)
            })
            .collect::<Vec<_>>()
            .join(";");

        write!(
            out,
            "\x0c{depth}\tTYPE_PARAMETER\t{}\t{}\t\t{ann}\t{}",
            p.name, p.name, bounds
        )
        .unwrap();
    }
}
fn annotations(list: &[RuntimeAnnotation]) -> String {
    list.iter()
        .map(|ann| {
            let mut n = field(&ann.descriptor);
            for (key, v) in &ann.elements {
                write!(n, "|{key}={}", escape(&value(v))).unwrap();
            }
            n
        })
        .collect::<Vec<_>>()
        .join(";")
}

#[derive(Default)]
pub(super) struct Metadata {
    enclosing: HashMap<String, String>,
    deprecated: HashSet<ModelOwner>,
    first_bounds: HashMap<ModelOwner, Vec<u8>>,
    annotations: HashMap<ModelOwner, Vec<RuntimeAnnotation>>,
    types: HashMap<ModelOwner, Vec<TypeAnnotation>>,
    parameters: Vec<Vec<Vec<RuntimeAnnotation>>>,
    names: Vec<Vec<String>>,
}

impl Metadata {
    pub(super) fn read(file: &ClassFile, attributes: ModelAttributes) -> Self {
        let mut data = Self::default();
        // A documentation tag produces a Deprecated attribute without
        // creating a java.lang.Deprecated annotation mirror.
        if attributes.class.iter().any(|a| a.name == "Deprecated") {
            data.deprecated.insert(ModelOwner::Class);
        }
        for (i, attrs) in attributes.fields.iter().enumerate() {
            if attrs.iter().any(|a| a.name == "Deprecated") {
                data.deprecated.insert(ModelOwner::Field(i));
            }
        }
        for (i, attrs) in attributes.methods.iter().enumerate() {
            if attrs.iter().any(|a| a.name == "Deprecated") {
                data.deprecated.insert(ModelOwner::Method(i));
            }
        }
        // A plain descriptor has no enclosing-type segments. Preserve
        // InnerClasses links instead of assuming every '$' is a boundary.
        for entry in attributes.inner_classes {
            if entry.access & 8 == 0 && let Some(outer) = entry.outer {
                data.enclosing.insert(entry.inner, outer);
            }
        }
        data.parameters.resize_with(file.methods.len(), Vec::new);
        for (owner, attr, _) in attributes.annotations {
            match attr {
                ModelAnnotation::Declaration(_, list) => {
                    data.annotations.entry(owner).or_default().extend(list)
                }
                ModelAnnotation::Types(_, list) => {
                    if !data.first_bounds.contains_key(&owner)
                        && list.iter().any(|a| matches!(a.target, Target::ClassBound(..) | Target::MethodBound(..)))
                    {
                        let signature = match owner {
                            ModelOwner::Class => file.signature.as_deref(),
                            ModelOwner::Method(i) => file.methods[i].signature.as_deref(),
                            _ => None,
                        };
                        if let Some(indices) = signature.and_then(crate::java::classfile::signatures::first_bound_indices) {
                            data.first_bounds.insert(owner, indices);
                        }
                    }
                    data.types.entry(owner).or_default().extend(list)
                }
                ModelAnnotation::Parameters(_, list) => {
                    let ModelOwner::Method(i) = owner else {
                        continue;
                    };
                    let params = &mut data.parameters[i];
                    params.resize_with(params.len().max(list.len()), Vec::new);
                    for (p, more) in params.iter_mut().zip(list) {
                        p.extend(more);
                    }
                }
                ModelAnnotation::Default(_) => (),
            }
        }
        for m in &file.methods {
            let names = m
                .parameters
                .as_ref()
                .and_then(|params| {
                    file.method_parameters(&m.name, &m.descriptor, params.len())
                        .ok()
                        .flatten()
                })
                .unwrap_or_default();
            data.names.push(
                names
                    .into_iter()
                    .map(|p| {
                        p.name
                            .map(|n| String::from_utf16_lossy(&n))
                            .unwrap_or_default()
                    })
                    .collect(),
            );
        }
        data
    }
    fn declaration(&self, owner: ModelOwner) -> String {
        self.annotations
            .get(&owner)
            .map(|a| annotations(a))
            .unwrap_or_default()
    }
}

// Preserve the location of each type-use annotation. For example an
// annotation on List<@A String[]> belongs to argument 0, array component.
struct Uses<'a> {
    enclosing: Option<&'a HashMap<String, String>>,
    entries: &'a [TypeAnnotation],
    target: Target,
}
impl<'a> Uses<'a> {
    fn new(data: Option<&'a Metadata>, owner: ModelOwner, target: Target) -> Self {
        Self {
            enclosing: data.map(|m| &m.enclosing),
            entries: data
                .and_then(|m| m.types.get(&owner))
                .map_or(&[], Vec::as_slice),
            target,
        }
    }
    fn at(&self, path: &[Step]) -> String {
        self.entries
            .iter()
            .filter(|a| a.target == self.target && a.path == path)
            .map(|a| annotations(std::slice::from_ref(&a.annotation)))
            .collect::<Vec<_>>()
            .join(";")
    }
    fn render(&self, t: &Type) -> String {
        if self.entries.is_empty() {
            return display(t);
        }
        self.render_at(t, &mut Vec::new())
    }
    fn render_at(&self, t: &Type, path: &mut Vec<Step>) -> String {
        let raw = match t {
            Type::Array(c) => {
                path.push(Step::Array);
                let inner = self.render_at(c, path);
                path.pop();
                format!("[{inner}]")
            }
            Type::Class { .. } => {
                // Generic signatures can supply some or all owner segments.
                // Fill the missing leading segments from InnerClasses,
                // stopping at a static boundary or an invalid cycle.
                let mut segments: Vec<(&str, &[Argument])> = Vec::new();
                let mut segment = Some(t);
                while let Some(Type::Class { name, arguments, owner }) = segment {
                    segments.push((name, arguments));
                    segment = owner.as_deref();
                }
                if let Some(links) = self.enclosing {
                    while let Some(outer) = links.get(segments.last().unwrap().0) {
                        if segments.iter().any(|(n, _)| n == outer) {
                            break;
                        }
                        segments.push((outer, &[]));
                    }
                }
                let base = path.len();
                let mut rendered: Option<String> = None;
                for (n, arguments) in segments.into_iter().rev() {
                    if rendered.is_some() {
                        path.push(Step::Inner);
                    }
                    let mut raw = self.render_segment(n, arguments, path);
                    if let Some(outer) = rendered {
                        raw = member_type(&outer, raw);
                    }
                    rendered = Some(annotated_type(&self.at(path), raw));
                }
                path.truncate(base);
                return rendered.unwrap();
            }
            _ => display(t),
        };
        annotated_type(&self.at(path), raw)
    }

    fn render_segment(&self, n: &str, arguments: &[Argument], path: &mut Vec<Step>) -> String {
        let mut args = Vec::new();
        for (i, arg) in arguments.iter().enumerate() {
            path.push(Step::Argument(i as u8));
            let text = match arg {
                Argument::Exact(t) => self.render_at(t, path),
                Argument::Any => annotated_type(&self.at(path), "?".into()),
                Argument::Extends(t) | Argument::Super(t) => {
                    path.push(Step::Wildcard);
                    let bound = self.render_at(t, path);
                    path.pop();
                    let direction = if matches!(arg, Argument::Super(_)) {
                        "super"
                    } else {
                        "extends"
                    };
                    annotated_type(&self.at(path), format!("? {direction} {bound}"))
                }
            };
            path.pop();
            args.push(text);
        }
        let mut raw = name(n);
        if !args.is_empty() {
            write!(raw, "<{}>", args.join(",")).unwrap();
        }
        raw
    }
}

/// Preserve the type arguments and annotations on the enclosing instance
/// independently of annotations on the member type.
pub fn member_type(enclosing: &str, member: String) -> String {
    format!("^{{{}}}{member}", encode_type_part(enclosing))
}

pub fn annotated_type(annotations: &str, ty: String) -> String {
    if annotations.is_empty() {
        return ty;
    }
    format!("@{{{}}}{ty}", encode_type_part(annotations))
}

fn encode_type_part(text: &str) -> String {
    escape(text)
        .replace(',', "%2C")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('}', "%7D")
}

impl ClassPath {
    /// Retain declaration annotations only for the processor's compilation.
    pub fn retain_processor_metadata(&mut self) {
        self.processing = Some(HashMap::new());
    }

    // Compilation does not bind service providers like the runtime boot layer.
    // Start from unqualified exports for an unnamed compilation and follow
    // requires (including static dependencies present at compile time).
    pub fn processor_modules(&self, release: JavaVersion, mut roots: Vec<String>) -> HashSet<String> {
        if roots.is_empty() {
            if let Some(platform) = self.platform {
                for descriptor in platform.descriptors.values() {
                    let name = descriptor.name.as_str();
                    // The bundled descriptors omit ModuleResolution. Preserve
                    // DO_NOT_RESOLVE_BY_DEFAULT for the selected symbol archive.
                    if name == "jdk.unsupported.desktop"
                        || (release.release() == 11 && name == "jdk.naming.ldap")
                        || (release.release() < 25 && name.starts_with("jdk.incubator."))
                    {
                        continue;
                    }
                    if descriptor.exports.iter().any(|(_, targets)| targets.is_empty()) {
                        roots.push(name.to_owned());
                    }
                }
            }
        }
        roots.extend(self.module_roots.iter().flatten().cloned());
        let mut resolved = HashSet::new();
        let mut automatic = false;
        while let Some(name) = roots.pop() {
            if !resolved.insert(name.clone()) {
                continue;
            }
            let descriptor = self.modules.get(&name).or_else(|| {
                self.platform.and_then(|p| p.descriptors.get(name.as_str()))
            });
            if let Some(module) = descriptor {
                roots.extend(module.requires.iter().map(|(dependency, _)| dependency.clone()));
                if module.automatic && !automatic {
                    automatic = true;
                    roots.extend(self.modules.values().filter(|m| m.automatic).map(|m| m.name.clone()));
                }
            }
        }
        resolved
    }

    pub fn processor_declarations(&self, out: &mut String, resolved: Option<&HashSet<String>>) {
        for entry in &self.types {
            let t = entry.get();
            // Local and anonymous classes have binary names but cannot be
            // discovered as top-level package elements or member types.
            let namespace = if t.application_fallback {
                &self.application_fallback
            } else {
                &self.namespaces[&t.module]
            };
            if let Some(owner) = &t.owner {
                let simple = t.name.rsplit('$').next().unwrap();
                if !namespace.members.get(owner).is_some_and(|m| m.contains_key(simple)) {
                    continue;
                }
            } else if !namespace.top_level.contains_key(&t.name)
                && !t.name.ends_with(".package-info")
            {
                continue;
            }
            let kind = if t.access & ANNOTATION != 0 {
                "ANNOTATION_TYPE"
            } else if t.access & INTERFACE != 0 {
                "INTERFACE"
            } else if t.access & 0x4000 != 0 {
                "ENUM"
            } else if t.record.is_some() {
                "RECORD"
            } else {
                "CLASS"
            };
            let extra = self
                .processing
                .as_ref()
                .and_then(|m| m.get(&format!("{}/{}", t.module, t.name)));
            let parent =
                |i, t: &Type| Uses::new(extra, ModelOwner::Class, Target::Supertype(i)).render(t);
            let mut base = t
                .super_class
                .as_ref()
                .map(|n| parent(u16::MAX, &Type::class(n)))
                .unwrap_or_default();
            let mut interfaces = t
                .interfaces
                .iter()
                .enumerate()
                .map(|(i, n)| parent(i as u16, &Type::class(n)))
                .collect::<Vec<_>>()
                .join(";");
            if let Some(s) = &t.signature {
                if let Some((first, rest)) = s.parents.split_first() {
                    base = parent(u16::MAX, first);
                    interfaces = rest
                        .iter()
                        .enumerate()
                        .map(|(i, t)| parent(i as u16, t))
                        .collect::<Vec<_>>()
                        .join(";");
                }
            }
            if t.access & INTERFACE != 0 {
                base.clear();
            }

            let meta = if let Some(extra) = extra {
                extra.declaration(ModelOwner::Class)
            } else {
                t.annotation
                    .as_ref()
                    .map(|a| annotations(&a.meta))
                    .unwrap_or_default()
            };
            let mut data = format!(
                "B\t{kind}\t{}\t{base}\t{}\t{meta}\t{interfaces}\t\t\t\t{}\t{}\t{}",
                name(&t.name),
                flags(t.access, kind, extra, ModelOwner::Class),
                t.module,
                name(t.owner.as_deref().unwrap_or("")),
                name(
                    &t.permitted_subclasses
                        .as_deref()
                        .unwrap_or_default()
                        .join(";")
                )
            );
            if let Some(s) = &t.signature {
                params(&mut data, 1, &s.parameters, extra, ModelOwner::Class);
            }
            if let Some(record) = &t.record {
                for (index, c) in record.iter().enumerate() {
                    let owner = ModelOwner::Component(index);
                    let ann = extra.map(|m| m.declaration(owner)).unwrap_or_default();
                    let desc = c.signature.as_deref().unwrap_or(&c.descriptor);
                    let ty = signature::field(desc)
                        .map(|t| Uses::new(extra, owner, Target::Field).render(&t))
                        .unwrap_or_else(|| field(desc));
                    write!(data, "\x0c1\tRECORD_COMPONENT\t{}\t{ty}\t\t{ann}\t", c.name,).unwrap();
                }
            }
            for (index, f) in t.fields.iter().enumerate() {
                let owner = ModelOwner::Field(index);
                let ann = extra.map(|m| m.declaration(owner)).unwrap_or_default();
                if f.access & 0x1000 != 0 {
                    continue;
                }
                let ty = f
                    .signature
                    .clone()
                    .or_else(|| signature::field(&f.descriptor))
                    .map(|t| Uses::new(extra, owner, Target::Field).render(&t))
                    .unwrap_or_else(|| field(&f.descriptor));
                let k = if f.access & 0x4000 != 0 {
                    "ENUM_CONSTANT"
                } else {
                    "FIELD"
                };
                let val = f
                    .constant
                    .as_ref()
                    .map(|v| escape(&literal(v, JavaVersion::Java25)))
                    .unwrap_or_default();
                write!(
                    data,
                    "\x0c1\t{k}\t{}\t{ty}\t{}\t{ann}\t\t{val}",
                    f.name,
                    flags(f.access, k, extra, owner)
                )
                .unwrap();
            }
            for (index, m) in t.methods.iter().enumerate() {
                let owner = ModelOwner::Method(index);
                let ann = extra.map(|m| m.declaration(owner)).unwrap_or_default();
                if m.access & 0x1040 != 0 || m.name == "<clinit>" {
                    continue;
                }
                let sig;
                let s = if let Some(s) = &m.signature {
                    s
                } else {
                    let Some(parsed) = signature::method(&m.descriptor) else {
                        continue;
                    };
                    sig = parsed;
                    &sig
                };
                let k = if m.name == "<init>" {
                    "CONSTRUCTOR"
                } else {
                    "METHOD"
                };
                let mut mods = flags(m.access, k, extra, owner);
                if t.access & INTERFACE != 0 && m.access & (1024 | 8 | 2) == 0 {
                    mods.push_str(",DEFAULT");
                }
                let default = t
                    .annotation
                    .as_ref()
                    .and_then(|a| a.defaults.get(&m.name))
                    .map(|v| escape(&value(v)))
                    .unwrap_or_default();
                let exceptions = if s.throws.is_empty() {
                    m.exceptions.iter().map(Type::class).collect()
                } else {
                    s.throws.clone()
                };
                let throws = exceptions
                    .iter()
                    .enumerate()
                    .map(|(i, t)| Uses::new(extra, owner, Target::Throws(i as u16)).render(t))
                    .collect::<Vec<_>>()
                    .join(";");
                let varargs = if m.access & 128 != 0 { "1" } else { "" };
                write!(
                    data,
                    "\x0c1\t{k}\t{}\t{}\t{mods}\t{ann}\t{throws}\t{default}\t{varargs}",
                    m.name,
                    Uses::new(extra, owner, Target::Return).render(&s.result)
                )
                .unwrap();
                let receiver = Uses::new(extra, owner, Target::Receiver);
                if receiver
                    .entries
                    .iter()
                    .any(|a| a.target == Target::Receiver)
                {
                    let arguments = t
                        .signature
                        .iter()
                        .flat_map(|sig| &sig.parameters)
                        .map(|p| Argument::Exact(Type::Variable(p.name.clone())))
                        .collect();
                    let ty = Type::Class {
                        name: t.name.clone(),
                        arguments,
                        owner: None,
                    };
                    write!(data, "\t\t{}", receiver.render(&ty)).unwrap();
                }
                params(&mut data, 2, &s.parameters, extra, owner);
                for (i, arg) in s.formals.iter().enumerate() {
                    let ann = extra
                        .and_then(|d| d.parameters[index].get(i))
                        .map(|a| annotations(a))
                        .unwrap_or_default();
                    let fallback = format!("arg{i}");
                    let param = extra
                        .and_then(|d| d.names[index].get(i))
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&fallback);
                    write!(
                        data,
                        "\x0c2\tPARAMETER\t{param}\t{}\t\t{ann}\t",
                        Uses::new(extra, owner, Target::Parameter(i as u8)).render(arg)
                    )
                    .unwrap();
                }
            }
            if data.contains(['\r', '\n']) {
                continue;
            }
            if resolved.is_none() {
                data.replace_range(0..1, "0");
                data = data.replace('\x0c', "\n");
            }
            writeln!(out, "{data}").unwrap();
        }
        if let Some(resolved) = resolved {
            let mut modules = self
                .modules
                .values()
                .chain(
                    self.platform
                        .into_iter()
                        .flat_map(|p| p.descriptors.values()),
                )
                .collect::<Vec<_>>();
            modules.sort_by_key(|m| &m.name);
            for m in modules {
                let mut directives = Vec::new();
                for (name, transitive) in &m.requires {
                    let phase = m.static_requires.contains(name);
                    let implicit = m
                        .file
                        .requires
                        .get(name)
                        .is_some_and(|r| r.flags & 0x8000 != 0);
                    let origin = if implicit { ":MANDATED" } else { "" };
                    directives.push(format!("REQUIRES:{name}:{phase}:{transitive}{origin}"));
                }
                for (keyword, entries) in [("EXPORTS", &m.exports), ("OPENS", &m.opens)] {
                    for (pkg, targets) in entries {
                        directives.push(format!("{keyword}:{pkg}:{}", targets.join(",")));
                    }
                }
                for service in &m.uses {
                    directives.push(format!("USES:{}", name(service)));
                }
                for (service, implementations) in &m.provides {
                    directives.push(format!(
                        "PROVIDES:{}:{}",
                        name(service),
                        name(&implementations.join(","))
                    ));
                }
                writeln!(
                    out,
                    "D\t{}\t{}\t{}\t{}\t{}",
                    m.name,
                    m.open,
                    m.automatic,
                    directives.join(";"),
                    resolved.contains(&m.name)
                )
                .unwrap();
            }
        }
    }
}
