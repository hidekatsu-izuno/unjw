//! Declaration data for the isolated annotation processor. Each binary type
//! occupies a single line, so its members can be entered lazily in the guest.
use super::*;
use crate::java::classfile::AnnotationValue as Value;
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
        Type::Class { name: n, arguments } => {
            let mut result = name(n);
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
        Constant::Float(v) => format!("{}f", f32::from_bits(*v)),
        _ => String::from_utf16_lossy(&c.text(release)),
    }
}

pub fn constant(
    tree: &crate::java::compiler::syntax::expression::ExpressionTree,
    release: JavaVersion,
) -> Option<String> {
    use crate::java::compiler::{
        constants::Evaluator,
        syntax::{Type as SyntaxType, expression::ExprKind},
    };
    Evaluator {
        expression: |id| tree.get(id),
        reference: |_: &ExprKind| None,
        descriptor: |_: &SyntaxType| None,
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
        Value::Float(i) => format!("{}f", f32::from_bits(*i)),
        Value::Double(i) => f64::from_bits(*i).to_string(),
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
fn flags(access: u16, kind: &str) -> String {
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
    result.join(",")
}
fn params(out: &mut String, depth: u8, params: &[signature::TypeParameter]) {
    for p in params {
        write!(
            out,
            "\x0c{depth}\tTYPE_PARAMETER\t{}\t{}\t\t\t{}",
            p.name,
            p.name,
            types(&p.bounds, ";")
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
    annotations: String,
    fields: Vec<String>,
    methods: Vec<String>,
    parameters: Vec<Vec<String>>,
    names: Vec<Vec<String>>,
}
impl Metadata {
    pub(super) fn read(file: &ClassFile) -> Result<Self> {
        let mut data = Self {
            annotations: annotations(&file.runtime_annotations(|_| true)?),
            ..Self::default()
        };
        for f in &file.fields {
            data.fields
                .push(annotations(&file.runtime_member_annotations(
                    &f.name,
                    &f.descriptor,
                    true,
                )?));
        }
        for m in &file.methods {
            data.methods
                .push(annotations(&file.runtime_member_annotations(
                    &m.name,
                    &m.descriptor,
                    false,
                )?));
            let parameters = file
                .runtime_parameter_annotations(&m.name, &m.descriptor)?
                .unwrap_or_default();
            data.parameters
                .push(parameters.iter().map(|p| annotations(p)).collect());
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
        Ok(data)
    }
}

impl ClassPath {
    /// Retain declaration annotations only for the processor's compilation.
    pub fn retain_processor_metadata(&mut self) {
        self.processing = Some(HashMap::new());
    }

    pub fn processor_declarations(&self, out: &mut String, generated: bool) {
        for t in &self.types {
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
            let mut base = t.super_class.as_deref().map(name).unwrap_or_default();
            let mut interfaces = name(&t.interfaces.join(";"));
            if let Some(s) = &t.signature {
                if let Some((parent, rest)) = s.parents.split_first() {
                    base = display(parent);
                    interfaces = types(rest, ";");
                }
            }
            if t.access & INTERFACE != 0 {
                base.clear();
            }
            let extra = self.processing.as_ref().and_then(|m| m.get(&t.name));
            let meta = if let Some(extra) = extra {
                extra.annotations.clone()
            } else {
                t.annotation
                    .as_ref()
                    .map(|a| annotations(&a.meta))
                    .unwrap_or_default()
            };
            let mut data = format!(
                "B\t{kind}\t{}\t{base}\t{}\t{meta}\t{interfaces}\t\t\t\t{}\t{}\t{}",
                name(&t.name),
                flags(t.access, kind),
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
                params(&mut data, 1, &s.parameters);
            }
            if let Some(record) = &t.record {
                for c in record {
                    write!(
                        data,
                        "\x0c1\tRECORD_COMPONENT\t{}\t{}\t\t\t",
                        c.name,
                        field(c.signature.as_deref().unwrap_or(&c.descriptor))
                    )
                    .unwrap();
                }
            }
            for (index, f) in t.fields.iter().enumerate() {
                let ann = extra.map_or("", |d| d.fields[index].as_str());
                if f.access & 0x1000 != 0 {
                    continue;
                }
                let ty = f
                    .signature
                    .as_ref()
                    .map(display)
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
                    flags(f.access, k)
                )
                .unwrap();
            }
            for (index, m) in t.methods.iter().enumerate() {
                let ann = extra.map_or("", |d| d.methods[index].as_str());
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
                let mut mods = flags(m.access, k);
                if t.access & INTERFACE != 0 && m.access & (1024 | 8 | 2) == 0 {
                    mods.push_str(",DEFAULT");
                }
                let default = t
                    .annotation
                    .as_ref()
                    .and_then(|a| a.defaults.get(&m.name))
                    .map(|v| escape(&value(v)))
                    .unwrap_or_default();
                let throws = if s.throws.is_empty() {
                    name(&m.exceptions.join(";"))
                } else {
                    types(&s.throws, ";")
                };
                let varargs = if m.access & 128 != 0 { "1" } else { "" };
                write!(
                    data,
                    "\x0c1\t{k}\t{}\t{}\t{mods}\t{ann}\t{throws}\t{default}\t{varargs}",
                    m.name,
                    display(&s.result)
                )
                .unwrap();
                params(&mut data, 2, &s.parameters);
                for (i, arg) in s.formals.iter().enumerate() {
                    let ann = extra
                        .and_then(|d| d.parameters[index].get(i))
                        .map_or("", String::as_str);
                    let fallback = format!("arg{i}");
                    let param = extra
                        .and_then(|d| d.names[index].get(i))
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&fallback);
                    write!(
                        data,
                        "\x0c2\tPARAMETER\t{param}\t{}\t\t{ann}\t",
                        display(arg)
                    )
                    .unwrap();
                }
            }
            if data.contains(['\r', '\n']) {
                continue;
            }
            if generated {
                data.replace_range(0..1, "0");
                data = data.replace('\x0c', "\n");
            }
            writeln!(out, "{data}").unwrap();
        }
    }
}
