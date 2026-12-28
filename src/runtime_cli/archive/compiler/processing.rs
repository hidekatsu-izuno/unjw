//! Enter declarations before attribution of method bodies. Generated symbols
//! can still be absent, so keep their source spelling until the next round.
use super::*;
use std::fmt::Write;
use unjw::java::compiler::{
    classpath::processing::{constant, escape},
    enter::{self, Source, TypeId},
    resolve::{ResolvedType, Resolver},
    syntax::{
        self,
        members::{MemberKind, MethodResult},
        *,
    },
    tokenize,
};

pub(super) fn round(runtime: &Runtime, args: &[String]) -> anyhow::Result<()> {
    let mut inputs = Vec::new();
    let mut classes = Vec::new();
    for arg in args {
        if let Some(path) = arg
            .strip_prefix("/classes/")
            .filter(|s| s.ends_with(".class"))
        {
            let bytes = read_bytes(runtime, &arg.encode_utf16().collect::<Vec<_>>(), 25)
                .map_err(|e| anyhow::anyhow!("reading {arg}: {e:?}"))?;
            classes.push((path.to_owned(), bytes));
        } else {
            inputs.push(arg.clone());
        }
    }
    let mut data = String::new();
    if !classes.is_empty() {
        let mut cp = ClassPath::default();
        cp.retain_processor_metadata();
        cp.add_class_directory(&classes, JavaVersion::Java25, false)?;
        cp.processor_declarations(&mut data, true);
    }
    if inputs.iter().any(|p| p.ends_with(".java")) {
        data.push_str(&model(runtime, &inputs, false)?);
    }
    write_compiler_output(runtime, "/generated/.unjw-round", 25, data.into_bytes())
        .map_err(|e| anyhow::anyhow!("writing processor round: {e:?}"))
}

pub(super) fn model(runtime: &Runtime, args: &[String], initial: bool) -> anyhow::Result<String> {
    let opts = Arguments::parse(JavaVersion::Java25, args, true)
        .map_err(|e| anyhow::anyhow!(e.message))?;
    let cp = load_class_path(runtime, 25, &opts, &[], &[], &[], initial)?;
    let mut trees = Vec::new();
    for path in &opts.sources {
        let bytes = read_bytes(runtime, &path.encode_utf16().collect::<Vec<_>>(), 25)
            .map_err(|e| anyhow::anyhow!("reading {path}: {e:?}"))?;
        let text = decode_source(&bytes, opts.encoding, path)?;
        let tree = parse_compilation_unit(&tokenize(&text, opts.source))
            .map_err(|e| anyhow::anyhow!("parsing {path}: {e:?}"))?;
        trees.push((file_name(path), tree, text));
    }
    let sources = trees
        .iter()
        .map(|(name, tree, _)| Source {
            file_name: name,
            module: None,
            tree,
        })
        .collect::<Vec<_>>();
    let declarations = enter::enter(&sources, opts.source);
    let resolver = Resolver::new(&sources, &declarations, &cp);
    let mut out = String::new();
    if initial {
        cp.processor_declarations(&mut out, false);
    }
    for (source, (_, tree, text)) in trees.iter().enumerate() {
        let package_name = declarations.sources()[source]
            .package
            .as_deref()
            .unwrap_or_default();
        let unit = Unit {
            resolver: &resolver,
            declarations: &declarations,
            tree,
            source,
            text,
            package: package_name,
            release: opts.source,
            file: opts.sources[source],
            breaks: text
                .iter()
                .enumerate()
                .filter_map(|(i, &ch)| {
                    (ch == 10 || (ch == 13 && text.get(i + 1) != Some(&10))).then_some(i)
                })
                .collect(),
        };
        if let UnitDeclaration::Modular(module) = &tree.declaration {
            let name = qualified(&module.name);
            let annotations = unit.annotations(None, module.annotations.iter());
            let mut directives = Vec::new();
            if name!="java.base" && !module.directives.iter().any(|d|matches!(&d.directive,Directive::Requires{module,..} if qualified(module)=="java.base")){
                directives.push("REQUIRES:java.base:false:false".into());
            }
            for d in &module.directives {
                let names = |values: &[QualifiedName]| {
                    values.iter().map(qualified).collect::<Vec<_>>().join(",")
                };
                directives.push(match &d.directive {
                    Directive::Requires {
                        module,
                        static_phase,
                        transitive,
                    } => format!("REQUIRES:{}:{static_phase}:{transitive}", qualified(module)),
                    Directive::Exports { package, targets } => {
                        format!("EXPORTS:{}:{}", qualified(package), names(targets))
                    }
                    Directive::Opens { package, targets } => {
                        format!("OPENS:{}:{}", qualified(package), names(targets))
                    }
                    Directive::Uses(service) => format!("USES:{}", qualified(service)),
                    Directive::Provides {
                        service,
                        implementations,
                    } => format!("PROVIDES:{}:{}", qualified(service), names(implementations)),
                });
            }
            row(
                &mut out,
                0,
                "MODULE",
                &name,
                if module.open { "open" } else { "" },
                "",
                &annotations,
                &directives.join(";"),
            );
            continue;
        }
        let UnitDeclaration::Ordinary { package, types } = &tree.declaration else {
            continue;
        };
        if let Some(p) = package
            && !p.annotations.is_empty()
        {
            let annotations = unit.annotations(None, p.annotations.iter());
            row(
                &mut out,
                0,
                "PACKAGE",
                package_name,
                "",
                "",
                &annotations,
                "",
            );
        }
        for ty in types {
            let name = qualify(package_name, &ty.name.text);
            unit.declaration(&mut out, 0, &name, ty);
        }
    }
    Ok(out)
}

fn qualified(parts: &QualifiedName) -> String {
    parts
        .iter()
        .map(|n| n.text.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

fn qualify(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.into()
    } else {
        format!("{prefix}.{name}")
    }
}

// Only Java identifiers, type syntax and enum names occur in the first
// seven fields. Escape arbitrary annotation expressions separately.
fn row(
    out: &mut String,
    depth: usize,
    kind: &str,
    name: &str,
    ty: &str,
    modifiers: &str,
    annotations: &str,
    interfaces: &str,
) {
    writeln!(
        out,
        "{depth}\t{kind}\t{name}\t{ty}\t{modifiers}\t{annotations}\t{interfaces}"
    )
    .unwrap();
}

struct Unit<'a, 't> {
    resolver: &'a Resolver<'a, 't>,
    declarations: &'a enter::Declarations<'t>,
    tree: &'t CompilationUnit,
    source: usize,
    text: &'a [u16],
    package: &'a str,
    release: JavaVersion,
    file: &'a str,
    breaks: Vec<usize>,
}

impl Unit<'_, '_> {
    fn value(&self, owner: Option<TypeId>, v: &AnnotationValue) -> String {
        let raw = String::from_utf16_lossy(&self.text[v.span.start..v.span.end]);
        match &v.kind {
            AnnotationValueKind::Expression(tree) => {
                if let Some(class) = raw.strip_suffix(".class") {
                    let base = class.trim_end_matches("[]");
                    if base.contains('.') || base.starts_with(char::is_uppercase) {
                        return self.resolve(owner, &base.split('.').collect::<Vec<_>>())
                            + &raw[base.len()..];
                    }
                }
                constant(tree, self.release).unwrap_or(raw)
            }
            AnnotationValueKind::Array(values) => format!(
                "{{{}}}",
                values
                    .iter()
                    .map(|v| self.value(owner, v))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            _ => raw,
        }
    }

    fn location(&self, pos: usize) -> String {
        let line = self.breaks.partition_point(|&i| i < pos);
        let start = if line == 0 {
            0
        } else {
            self.breaks[line - 1] + 1
        };
        format!("{}:{}:{}", escape(self.file), line + 1, pos - start + 1)
    }

    fn doc(&self, pos: usize) -> String {
        let mut end = pos;
        while end > 0 && matches!(self.text[end - 1], 9 | 10 | 12 | 13 | 32) {
            end -= 1;
        }
        let text = &self.text[..end];
        if !text.ends_with(&[42, 47]) {
            return String::new();
        }
        let Some(start) = text.windows(2).rposition(|w| w == [47, 42]) else {
            return String::new();
        };
        if start + 4 >= end || text[start + 2] != 42 {
            return String::new();
        }
        let body = String::from_utf16_lossy(&text[start + 3..end - 2]);
        let result = body
            .strip_prefix(' ')
            .unwrap_or(&body)
            .lines()
            .map(|line| {
                let trimmed = line.trim_start();
                trimmed.strip_prefix('*').unwrap_or(line)
            })
            .collect::<Vec<_>>()
            .join("\n");
        escape(result.trim_start_matches('\n'))
    }

    fn resolve(&self, owner: Option<TypeId>, parts: &[&str]) -> String {
        if let Ok(ResolvedType::Class(class)) = self.resolver.resolve(self.source, owner, parts) {
            return self.resolver.binary_name(class).replace('$', ".");
        }
        for import in &self.tree.imports {
            if matches!(import.kind, ImportKind::Type | ImportKind::Static)
                && import.name.last().is_some_and(|n| n.text == parts[0])
            {
                let mut name = import
                    .name
                    .iter()
                    .map(|n| n.text.as_str())
                    .collect::<Vec<_>>();
                name.extend_from_slice(&parts[1..]);
                return name.join(".");
            }
        }
        let name = parts.join(".");
        if parts[0].starts_with(char::is_uppercase) {
            qualify(self.package, &name)
        } else {
            name
        }
    }

    // Keep nested annotation arguments opaque to the generic type parser.
    fn annotated_type(
        &self,
        owner: Option<TypeId>,
        annotations: &[Annotation],
        ty: String,
    ) -> String {
        if annotations.is_empty() {
            return ty;
        }
        let encoded = escape(&self.annotations(owner, annotations.iter()))
            .replace(',', "%2C")
            .replace('<', "%3C")
            .replace('>', "%3E")
            .replace('}', "%7D");
        format!("@{{{encoded}}}{ty}")
    }

    fn ty(&self, owner: Option<TypeId>, ty: &Type) -> String {
        let mut result = match &ty.kind {
            TypeKind::Primitive { keyword, .. } => keyword.spelling().into(),
            TypeKind::Named(names) => {
                let parts = names
                    .iter()
                    .map(|n| n.name.text.as_str())
                    .collect::<Vec<_>>();
                let mut name = match self.resolver.resolve_type_base(self.source, owner, ty) {
                    Ok(ResolvedType::Class(class)) => {
                        self.resolver.binary_name(class).replace('$', ".")
                    }
                    Ok(_) => parts.join("."),
                    Err(_) => self.resolve(owner, &parts),
                };
                if let Some(last) = names.last()
                    && !last.arguments.is_empty()
                {
                    let args = last
                        .arguments
                        .iter()
                        .map(|a| match a {
                            TypeArgument::Reference(t) => self.ty(owner, t),
                            TypeArgument::Wildcard {
                                bound, annotations, ..
                            } => self.annotated_type(
                                owner,
                                annotations,
                                match bound {
                                    Some(WildcardBound::Extends(t)) => {
                                        format!("? extends {}", self.ty(owner, t))
                                    }
                                    Some(WildcardBound::Super(t)) => {
                                        format!("? super {}", self.ty(owner, t))
                                    }
                                    None => "?".into(),
                                },
                            ),
                        })
                        .collect::<Vec<_>>();
                    write!(name, "<{}>", args.join(",")).unwrap();
                }
                name
            }
        };
        let anns = match &ty.kind {
            TypeKind::Primitive { annotations, .. } => annotations,
            TypeKind::Named(names) => &names.last().unwrap().annotations,
        };
        result = self.annotated_type(owner, anns, result);
        for dim in ty.dimensions.iter().rev() {
            result = self.annotated_type(owner, &dim.annotations, format!("[{result}]"));
        }
        result
    }

    fn annotations<'b>(
        &self,
        owner: Option<TypeId>,
        annotations: impl Iterator<Item = &'b Annotation>,
    ) -> String {
        annotations
            .map(|a| {
                let mut name = self.resolve(
                    owner,
                    &a.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
                );
                write!(name, "|@={}", self.location(a.span.start)).unwrap();
                if let Some(args) = &a.arguments {
                    let mut value = |key: &str, v: &AnnotationValue| {
                        let escaped = escape(&self.value(owner, v));
                        write!(
                            name,
                            "|@value={}|{key}={escaped}",
                            self.location(v.span.start)
                        )
                        .unwrap();
                    };
                    match &args.kind {
                        AnnotationArgumentsKind::Empty => (),
                        AnnotationArgumentsKind::Single(v) => value("value", v),
                        AnnotationArgumentsKind::Pairs(pairs) => {
                            for p in pairs {
                                value(&p.name.text, &p.value);
                            }
                        }
                    }
                }
                name
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    fn modifiers(&self, owner: Option<TypeId>, mods: &[Modifier]) -> (String, String) {
        let flags = mods
            .iter()
            .filter_map(|m| match m {
                Modifier::Keyword(k, _) => Some(k.spelling().to_ascii_uppercase()),
                Modifier::Sealed(_) => Some("SEALED".into()),
                Modifier::NonSealed(_) => Some("NON_SEALED".into()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(",");
        let annotations = self.annotations(
            owner,
            mods.iter().filter_map(|m| match m {
                Modifier::Annotation(a) => Some(a),
                _ => None,
            }),
        );
        (flags, annotations)
    }

    fn method_data(
        &self,
        out: &mut String,
        owner: Option<TypeId>,
        throws: &[Type],
        params: &members::Parameters,
        default: &str,
        pos: usize,
        name: &syntax::Name,
    ) {
        let exceptions = throws
            .iter()
            .map(|t| self.ty(owner, t))
            .collect::<Vec<_>>()
            .join(";");
        let varargs = if params.formals.last().is_some_and(|p| p.varargs.is_some()) {
            "1"
        } else {
            ""
        };
        out.pop();
        writeln!(
            out,
            "{exceptions}\t{default}\t{varargs}\t{}\t\t\t\t{}",
            self.doc(pos),
            self.location(name.span.start)
        )
        .unwrap();
    }

    fn declaration(&self, out: &mut String, depth: usize, name: &str, ty: &TypeDeclaration) {
        use TypeDeclarationKind::*;
        let owner = self.declarations.canonical_type(None, name);
        let (flags, annotations) = self.modifiers(owner, &ty.modifiers);
        let (kind, parent, interfaces): (_, String, &[Type]) = match &ty.kind {
            Class {
                superclass,
                interfaces,
            } => (
                "CLASS",
                superclass
                    .as_ref()
                    .map_or_else(|| "java.lang.Object".into(), |t| self.ty(owner, t)),
                interfaces,
            ),
            Interface { interfaces } => ("INTERFACE", String::new(), interfaces),
            Enum { interfaces } => ("ENUM", format!("java.lang.Enum<{name}>"), interfaces),
            Record { interfaces, .. } => ("RECORD", "java.lang.Record".into(), interfaces),
            AnnotationInterface => ("ANNOTATION_TYPE", String::new(), &[]),
        };
        let mut interfaces = interfaces
            .iter()
            .map(|t| self.ty(owner, t))
            .collect::<Vec<_>>();
        if kind == "ANNOTATION_TYPE" {
            interfaces.push("java.lang.annotation.Annotation".into());
        }
        row(
            out,
            depth,
            kind,
            name,
            &parent,
            &flags,
            &annotations,
            &interfaces.join(";"),
        );
        out.pop();
        let permits = ty
            .permits
            .iter()
            .map(|p| {
                self.resolve(
                    owner,
                    &p.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        writeln!(
            out,
            "\t\t\t{}\t\t\t{permits}\t{}",
            self.doc(ty.span.start),
            self.location(ty.keyword_span.start)
        )
        .unwrap();
        let depth = depth + 1;
        for p in &ty.parameters {
            row(
                out,
                depth,
                "TYPE_PARAMETER",
                &p.name.text,
                &p.name.text,
                "",
                &self.annotations(owner, p.annotations.iter()),
                &p.bounds
                    .iter()
                    .map(|t| self.ty(owner, t))
                    .collect::<Vec<_>>()
                    .join(";"),
            );
        }
        if let Record { components, .. } = &ty.kind {
            for c in components {
                row(
                    out,
                    depth,
                    "RECORD_COMPONENT",
                    &c.name.text,
                    &self.ty(owner, &c.ty),
                    "",
                    &self.annotations(owner, c.annotations.iter()),
                    "",
                );
            }
        }
        let Some(body) = ty.body.members.as_ref() else {
            return;
        };
        // javac enters member types before the enclosing type's other members.
        for member in &body.declarations {
            if let MemberKind::NestedType(t) = &member.kind {
                self.declaration(out, depth, &qualify(name, &t.name.text), t);
            }
        }
        if kind == "CLASS"
            && !body
                .declarations
                .iter()
                .any(|m| matches!(m.kind, MemberKind::Constructor(_)))
        {
            let access = flags
                .split(',')
                .find(|f| matches!(*f, "PUBLIC" | "PROTECTED" | "PRIVATE"))
                .unwrap_or("");
            row(out, depth, "CONSTRUCTOR", "<init>", "void", access, "", "");
        }
        for c in &body.constants {
            row(
                out,
                depth,
                "ENUM_CONSTANT",
                &c.name.text,
                name,
                "PUBLIC,STATIC,FINAL",
                &self.annotations(owner, c.annotations.iter()),
                "",
            );
        }
        for m in &body.declarations {
            let (flags, annotations) = self.modifiers(owner, &m.modifiers);
            let interface = kind == "INTERFACE" || kind == "ANNOTATION_TYPE";
            let params = match &m.kind {
                MemberKind::Field(f) => {
                    for v in &f.declarators {
                        let t = self.ty(owner, &f.ty) + &"[]".repeat(v.dimensions.len());
                        let flags = if interface {
                            format!("PUBLIC,STATIC,FINAL,{flags}")
                        } else {
                            flags.clone()
                        };
                        row(
                            out,
                            depth,
                            "FIELD",
                            &v.name.text,
                            &t,
                            &flags,
                            &annotations,
                            "",
                        );
                        out.pop();
                        let value = v
                            .initializer
                            .as_ref()
                            .filter(|_| flags.contains("FINAL"))
                            .and_then(|t| constant(t, self.release))
                            .unwrap_or_default();
                        writeln!(
                            out,
                            "\t{}\t\t{}\t\t\t\t{}",
                            escape(&value),
                            self.doc(m.span.start),
                            self.location(v.name.span.start)
                        )
                        .unwrap();
                    }
                    continue;
                }
                MemberKind::Method(method) => {
                    let t = match &method.result {
                        MethodResult::Type(t) => {
                            self.ty(owner, t) + &"[]".repeat(method.dimensions.len())
                        }
                        MethodResult::Void { .. } => "void".into(),
                    };
                    let mut flags = flags;
                    if interface && !flags.contains("PRIVATE") {
                        if method.body.is_none() {
                            flags = format!("ABSTRACT,{flags}");
                        }
                        flags = format!("PUBLIC,{flags}");
                    }
                    row(
                        out,
                        depth,
                        "METHOD",
                        &method.name.text,
                        &t,
                        &flags,
                        &annotations,
                        "",
                    );
                    let default = method
                        .default
                        .as_ref()
                        .map(|v| escape(&self.value(owner, v)))
                        .unwrap_or_default();
                    self.method_data(
                        out,
                        owner,
                        &method.throws,
                        &method.parameters,
                        &default,
                        m.span.start,
                        &method.name,
                    );
                    for p in &method.type_parameters {
                        row(
                            out,
                            depth + 1,
                            "TYPE_PARAMETER",
                            &p.name.text,
                            &p.name.text,
                            "",
                            &self.annotations(owner, p.annotations.iter()),
                            &p.bounds
                                .iter()
                                .map(|t| self.ty(owner, t))
                                .collect::<Vec<_>>()
                                .join(";"),
                        );
                    }
                    &method.parameters
                }
                MemberKind::Constructor(c) => {
                    row(
                        out,
                        depth,
                        "CONSTRUCTOR",
                        "<init>",
                        "void",
                        &flags,
                        &annotations,
                        "",
                    );
                    let Some(p) = &c.parameters else { continue };
                    self.method_data(out, owner, &c.throws, p, "", m.span.start, &c.name);
                    p
                }
                _ => continue,
            };
            for p in &params.formals {
                let a = self.annotations(
                    owner,
                    p.modifiers.iter().filter_map(|m| match m {
                        syntax::expression::VariableModifier::Annotation(a) => Some(a),
                        _ => None,
                    }),
                );
                let t = self.ty(owner, &p.ty)
                    + &"[]".repeat(p.dimensions.len() + usize::from(p.varargs.is_some()));
                row(out, depth + 1, "PARAMETER", &p.name.text, &t, "", &a, "");
                out.pop();
                writeln!(out, "\t\t\t\t\t\t\t{}", self.location(p.name.span.start)).unwrap();
            }
        }
    }
}
