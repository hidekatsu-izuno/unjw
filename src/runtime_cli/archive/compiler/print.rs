//! javac -Xprint prints the declarations visible before method body attribution.
use super::{ClassPath, JavaVersion, SourceFile};
use std::fmt::Write;
use unjw::java::compiler::{
    Span,
    classpath::processing::constant,
    enter::{self, Declarations, Source, TypeId, TypeOrigin},
    resolve::{ResolvedType, Resolver},
    syntax::{
        self,
        expression::VariableModifier,
        members::{Member, MemberKind, MethodResult, Parameters},
        *,
    },
    tokenize,
};

pub(super) fn write_declarations(
    files: &[SourceFile<'_>],
    source: JavaVersion,
    cp: &ClassPath,
) -> anyhow::Result<()> {
    use std::io::Write as _;
    let output = declarations(files, source, cp)?;
    std::io::stdout().lock().write_all(output.as_bytes())?;
    Ok(())
}

fn declarations(
    files: &[SourceFile<'_>],
    source: JavaVersion,
    cp: &ClassPath,
) -> anyhow::Result<String> {
    let trees = files
        .iter()
        .map(|file| {
            let tokens = tokenize(file.text, source);
            if let Some(error) = tokens.diagnostics.first() {
                anyhow::bail!("{}: {:?}", file.file_name, error.kind);
            }
            syntax::parse_compilation_unit(&tokens)
                .map_err(|err| anyhow::anyhow!("{}: {err:?}", file.file_name))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let sources: Vec<_> = trees
        .iter()
        .zip(files)
        .map(|(tree, file)| Source {
            file_name: file.file_name.rsplit('/').next().unwrap(),
            module: None,
            tree,
        })
        .collect();
    let types = enter::enter(&sources, source);
    if let Some(error) = types.diagnostics().iter().find(|d| d.kind.is_error()) {
        anyhow::bail!("{}: {:?}", files[error.source].file_name, error.kind);
    }
    let resolver = Resolver::new(&sources, &types, cp);
    let mut out = String::new();
    for (index, unit) in types.sources().iter().enumerate() {
        for &owner in &unit.top_level_types {
            if let Some(pkg) = &unit.package {
                writeln!(out, "package {pkg};")?;
            }
            Printer {
                types: &types,
                resolver: &resolver,
                text: files[index].text,
                release: source,
                index,
                owner,
                indent: "",
                params: &[],
            }
            .declaration(&mut out, false);
        }
    }
    Ok(out)
}

#[derive(Clone, Copy)]
struct Printer<'a, 'b, 't> {
    types: &'a Declarations<'t>,
    resolver: &'a Resolver<'b, 't>,
    text: &'a [u16],
    release: JavaVersion,
    index: usize,
    owner: TypeId,
    indent: &'a str,
    params: &'a [TypeParameter],
}

use TypeDeclarationKind as Kind;

impl Printer<'_, '_, '_> {
    fn raw(&self, span: Span) -> String {
        String::from_utf16_lossy(&self.text[span.start..span.end])
    }

    fn name(&self, parts: &[&str]) -> String {
        if !(parts.len() == 1 && self.params.iter().any(|p| p.name.text == parts[0]))
            && let Ok(ResolvedType::Class(class)) =
                self.resolver.resolve(self.index, Some(self.owner), parts)
        {
            return self.resolver.binary_name(class).replace('$', ".");
        }
        parts.join(".")
    }

    fn annotation(&self, a: &Annotation) -> String {
        let mut text = format!(
            "@{}",
            self.name(&a.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>())
        );
        if let Some(args) = &a.arguments
            && !matches!(args.kind, AnnotationArgumentsKind::Empty)
        {
            text.push_str(&self.raw(args.span));
        }
        text
    }

    fn ty(&self, ty: &Type) -> String {
        let base = match &ty.kind {
            TypeKind::Primitive { keyword, .. } => keyword.spelling().to_owned(),
            TypeKind::Named(parts) => {
                let names: Vec<_> = parts.iter().map(|part| part.name.text.as_str()).collect();
                // Attach each argument list to the declaring segment, so a
                // qualified type argument cannot obscure the enclosing name.
                let resolved = self.name(&names);
                let mut result = resolved
                    .strip_suffix(&names.join("."))
                    .unwrap_or("")
                    .to_owned();
                for (i, part) in parts.iter().enumerate() {
                    if i > 0 {
                        result.push('.');
                    }
                    result.push_str(names[i]);
                    if part.arguments.is_empty() {
                        continue;
                    }
                    let args = part
                        .arguments
                        .iter()
                        .map(|arg| match arg {
                            TypeArgument::Reference(t) => self.ty(t),
                            TypeArgument::Wildcard { bound, .. } => match bound {
                                None => "?".into(),
                                Some(WildcardBound::Super(t)) => format!("? super {}", self.ty(t)),
                                Some(WildcardBound::Extends(t)) => {
                                    format!("? extends {}", self.ty(t))
                                }
                            },
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    write!(result, "<{args}>").unwrap();
                }
                result
            }
        };
        base + &"[]".repeat(ty.dimensions.len())
    }

    fn generics(&self, params: &[TypeParameter]) -> String {
        if params.is_empty() {
            return String::new();
        }
        let params = params
            .iter()
            .map(|param| {
                let bounds = param
                    .bounds
                    .iter()
                    .map(|ty| self.ty(ty))
                    .filter(|s| s != "java.lang.Object")
                    .collect::<Vec<_>>();
                if bounds.is_empty() {
                    param.name.text.clone()
                } else {
                    format!("{} extends {}", param.name.text, bounds.join(" & "))
                }
            })
            .collect::<Vec<_>>();
        format!("<{}>", params.join(", "))
    }

    fn prefix(&self, out: &mut String, mods: &[Modifier], extra: &[&str], skip: &[&str]) {
        let mut flags = extra.to_vec();
        for m in mods {
            match m {
                Modifier::Keyword(k, _) => flags.push(k.spelling()),
                Modifier::Sealed(_) => flags.push("sealed"),
                Modifier::NonSealed(_) => flags.push("non-sealed"),
                Modifier::Annotation(a) => {
                    writeln!(out, "{}{}", self.indent, self.annotation(a)).unwrap()
                }
            }
        }
        out.push_str(self.indent);
        for word in [
            "public",
            "protected",
            "private",
            "abstract",
            "default",
            "static",
            "sealed",
            "non-sealed",
            "final",
            "transient",
            "volatile",
            "synchronized",
            "native",
            "strictfp",
        ] {
            if flags.contains(&word) && !skip.contains(&word) {
                write!(out, "{word} ").unwrap();
            }
        }
    }

    fn header(&self, out: &mut String, ty: &TypeDeclaration, in_interface: bool) {
        let mut implicit = Vec::new();
        if in_interface {
            implicit.push("public");
        }
        if in_interface || (!self.indent.is_empty() && !matches!(ty.kind, Kind::Class { .. })) {
            implicit.push("static");
        }
        let (keyword, interfaces, skip): (_, &[Type], &[&str]) = match &ty.kind {
            Kind::Class { interfaces, .. } => ("class", interfaces, &[]),
            Kind::Interface { interfaces } => ("interface", interfaces, &["abstract"]),
            Kind::AnnotationInterface => ("@interface", &[], &["abstract"]),
            Kind::Enum { interfaces } => ("enum", interfaces, &["final", "abstract", "sealed"]),
            Kind::Record { interfaces, .. } => ("record", interfaces, &["final"]),
        };
        self.prefix(out, &ty.modifiers, &implicit, skip);
        write!(
            out,
            "{keyword} {}{}",
            ty.name.text,
            self.generics(&ty.parameters)
        )
        .unwrap();
        if let Kind::Record { components, .. } = &ty.kind {
            let fields = components
                .iter()
                .map(|c| {
                    format!(
                        "{}{} {}",
                        self.ty(&c.ty),
                        if c.varargs.is_some() { "[]" } else { "" },
                        c.name.text
                    )
                })
                .collect::<Vec<_>>();
            write!(out, "({})", fields.join(", ")).unwrap();
        }
        if let Kind::Class {
            superclass: Some(t),
            ..
        } = &ty.kind
            && self.ty(t) != "java.lang.Object"
        {
            write!(out, " extends {}", self.ty(t)).unwrap();
        }
        if !interfaces.is_empty() {
            out.push_str(if keyword == "interface" {
                " extends "
            } else {
                " implements "
            });
            out.push_str(
                &interfaces
                    .iter()
                    .map(|t| self.ty(t))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        if !ty.permits.is_empty() {
            out.push_str(" permits ");
            out.push_str(
                &ty.permits
                    .iter()
                    .map(|p| self.name(&p.iter().map(|n| n.text.as_str()).collect::<Vec<_>>()))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
    }

    fn declaration(&self, out: &mut String, in_interface: bool) {
        let owner = self.types.ty(self.owner);
        let name = &owner.simple_name;
        let qualified = &owner.canonical_name;
        let pad = self.indent;
        out.push('\n');
        let (kind, mods, constants, members) = match owner.origin {
            TypeOrigin::Explicit(ty) => {
                let body = ty.body.members.as_ref().unwrap();
                self.header(out, ty, in_interface);
                (
                    Some(&ty.kind),
                    ty.modifiers.as_slice(),
                    body.constants.as_slice(),
                    body.declarations.as_slice(),
                )
            }
            TypeOrigin::Implicit { members, .. } => {
                write!(out, "final class {name}").unwrap();
                (None, &[][..], &[][..], members)
            }
        };
        out.push_str(" {\n");
        let is_enum = matches!(kind, Some(Kind::Enum { .. }));
        let interface = matches!(
            kind,
            Some(Kind::Interface { .. } | Kind::AnnotationInterface)
        );
        let inner = format!("{pad}  ");
        let child = Printer {
            indent: &inner,
            ..*self
        };
        if !constants.is_empty() {
            for (i, c) in constants.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('\n');
                for a in &c.annotations {
                    writeln!(out, "{inner}{}", self.annotation(a)).unwrap();
                }
                write!(out, "{inner}{}", c.name.text).unwrap();
            }
            out.push_str(";\n\n");
        }
        // Member classes are entered before methods and fields.
        for member in members {
            if let MemberKind::NestedType(t) = &member.kind
                && let Some(id) = self.types.member_type(self.owner, &t.name.text)
            {
                Printer { owner: id, ..child }.declaration(out, interface);
            }
        }
        if is_enum {
            writeln!(out, "\n{inner}public static {qualified}[] values();").unwrap();
            writeln!(
                out,
                "\n{inner}public static {qualified} valueOf(java.lang.String name);"
            )
            .unwrap();
        }
        let components = match kind {
            Some(Kind::Record { components, .. }) => {
                for c in components {
                    writeln!(
                        out,
                        "{inner}private final {}{} {};",
                        self.ty(&c.ty),
                        if c.varargs.is_some() { "[]" } else { "" },
                        c.name.text
                    )
                    .unwrap();
                }
                Some(components)
            }
            _ => None,
        };
        if !interface
            && components.is_none()
            && !members
                .iter()
                .any(|m| matches!(m.kind, MemberKind::Constructor(_)))
        {
            let access = if is_enum {
                "private "
            } else if in_interface {
                "public "
            } else {
                mods.iter()
                    .find_map(|m| match m {
                        Modifier::Keyword(k, _) => match k.spelling() {
                            "public" => Some("public "),
                            "protected" => Some("protected "),
                            "private" => Some("private "),
                            _ => None,
                        },
                        _ => None,
                    })
                    .unwrap_or("")
            };
            writeln!(out, "\n{inner}{access}{name}();").unwrap();
        }
        for member in members {
            child.member(out, member, interface, is_enum);
        }
        if let Some(components) = components {
            let explicit = |n: &str, arity| {
                members.iter().any(|m| {
                    matches!(
                        &m.kind,
                        MemberKind::Method(method)
                            if method.name.text == n && method.parameters.formals.len() == arity
                    )
                })
            };
            for (n, ret, args) in [
                ("toString", "java.lang.String", ""),
                ("hashCode", "int", ""),
                ("equals", "boolean", "java.lang.Object o"),
            ] {
                if !explicit(n, usize::from(!args.is_empty())) {
                    writeln!(out, "\n{inner}public final {ret} {n}({args});").unwrap();
                }
            }
            for c in components {
                if !explicit(&c.name.text, 0) {
                    writeln!(
                        out,
                        "\n{inner}public {}{} {}();",
                        self.ty(&c.ty),
                        if c.varargs.is_some() { "[]" } else { "" },
                        c.name.text
                    )
                    .unwrap();
                }
            }
        }
        writeln!(out, "{pad}}}").unwrap();
    }

    fn member(&self, out: &mut String, member: &Member, interface: bool, is_enum: bool) {
        let skip: &[&str] = if interface {
            &["public", "abstract", "static", "final"]
        } else {
            &[]
        };
        let mods = &member.modifiers;
        let has = |word: &str| {
            mods.iter()
                .any(|m| matches!(m, Modifier::Keyword(k, _) if k.spelling() == word))
        };
        let (params, name, arguments, throws) = match &member.kind {
            MemberKind::Field(field) => {
                for d in &field.declarators {
                    self.prefix(out, mods, &[], skip);
                    let t = self.ty(&field.ty);
                    write!(
                        out,
                        "{t}{} {}",
                        "[]".repeat(d.dimensions.len()),
                        d.name.text
                    )
                    .unwrap();
                    if (interface || has("final"))
                        && d.dimensions.is_empty()
                        && field.ty.dimensions.is_empty()
                        && (matches!(field.ty.kind, TypeKind::Primitive { .. })
                            || t == "java.lang.String")
                        && let Some(init) = &d.initializer
                        && let Some(value) = constant(
                            self.resolver,
                            self.index,
                            Some(self.owner),
                            init,
                            self.release,
                        )
                    {
                        write!(out, " = {value}").unwrap();
                    }
                    out.push_str(";\n");
                }
                return;
            }
            MemberKind::Method(m) => (&m.type_parameters, &m.name, Some(&m.parameters), &m.throws),
            MemberKind::Constructor(c) => (
                &c.type_parameters,
                &c.name,
                c.parameters.as_ref(),
                &c.throws,
            ),
            _ => return,
        };
        out.push('\n');
        let implicit: &[&str] = if is_enum && matches!(member.kind, MemberKind::Constructor(_)) {
            &["private"]
        } else {
            &[]
        };
        self.prefix(out, mods, implicit, skip);
        let scope = Printer { params, ..*self };
        if !params.is_empty() {
            write!(out, "{} ", scope.generics(params)).unwrap();
        }
        if let MemberKind::Method(m) = &member.kind {
            let result = match &m.result {
                MethodResult::Type(t) => scope.ty(t),
                MethodResult::Void { .. } => "void".to_string(),
            };
            write!(out, "{result}{} ", "[]".repeat(m.dimensions.len())).unwrap();
        }
        out.push_str(&name.text);
        if let Some(Parameters { formals, .. }) = arguments {
            out.push('(');
            for (i, p) in formals.iter().enumerate() {
                if i > 0 {
                    write!(out, ",\n{}  ", self.indent).unwrap();
                }
                for m in &p.modifiers {
                    match m {
                        VariableModifier::Annotation(a) => {
                            write!(out, "{} ", scope.annotation(a)).unwrap()
                        }
                        VariableModifier::Final(_) => out.push_str("final "),
                    }
                }
                write!(
                    out,
                    "{}{}{} {}",
                    scope.ty(&p.ty),
                    "[]".repeat(p.dimensions.len()),
                    if p.varargs.is_some() { "..." } else { "" },
                    p.name.text
                )
                .unwrap();
            }
            out.push(')');
        } else {
            out.push_str(" {} /* compact constructor */ ");
        }
        if let MemberKind::Method(m) = &member.kind
            && let Some(default) = &m.default
        {
            write!(out, " default {}", self.raw(default.span)).unwrap();
        }
        if !throws.is_empty() {
            out.push_str(" throws ");
            out.push_str(
                &throws
                    .iter()
                    .map(|t| scope.ty(t))
                    .collect::<Vec<_>>()
                    .join(&format!(", \n{}  ", self.indent)),
            );
        }
        out.push_str(";\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn print(name: &str, java: &str) -> String {
        let text: Vec<_> = java.encode_utf16().collect();
        declarations(
            &[SourceFile {
                file_name: name,
                text: &text,
            }],
            JavaVersion::Java25,
            &ClassPath::with_platform(JavaVersion::Java25),
        )
        .unwrap()
    }

    #[test]
    fn empty_enum_has_mandated_methods_without_constant_separator() {
        assert_eq!(
            print("Empty.java", "public enum Empty {}"),
            "\npublic enum Empty {\n\n  public static Empty[] values();\n\n  public static Empty valueOf(java.lang.String name);\n\n  private Empty();\n}\n"
        );
    }

    #[test]
    fn constants_and_interface_defaults_follow_javac_spacing() {
        assert_eq!(
            print(
                "Kind.java",
                "package p; enum Kind { A, B; final int index = 1; private int f(String... text){return 1;} }
                 interface Value { static int foo(){return 0;} String get(); int VALUE=5; }"
            ),
            concat!(
                "package p;\n\nenum Kind {\n\n  A,\n  B;\n\n",
                "\n  public static p.Kind[] values();\n\n  public static p.Kind valueOf(java.lang.String name);\n",
                "\n  private Kind();\n  final int index = 1;\n\n  private int f(java.lang.String... text);\n}\n",
                "package p;\n\ninterface Value {\n\n  int foo();\n\n  java.lang.String get();\n  int VALUE = 5;\n}\n"
            )
        );
    }

    #[test]
    fn record_accessors_and_overrides() {
        assert_eq!(
            print(
                "Test.java",
                r#"record Test(int a) { Test { } public String toString(){return "";} }"#
            ),
            concat!(
                "\nrecord Test(int a) {\n  private final int a;\n",
                "\n  Test {} /* compact constructor */ ;\n\n  public java.lang.String toString();\n",
                "\n  public final int hashCode();\n\n  public final boolean equals(java.lang.Object o);\n",
                "\n  public int a();\n}\n"
            )
        );
    }

    #[test]
    fn nested_types_generics_constants_and_multi_parameter_methods() {
        let input = r#"package p;
            class Box<T extends Number> {
                int value;
                @Deprecated public static final int KEY = 1+2;
                private <V> V run(T v, V item) throws Exception {return item;}
                static class Nested {}
            }"#;
        assert_eq!(
            print("Box.java", input),
            concat!(
                "package p;\n\nclass Box<T extends java.lang.Number> {\n",
                "\n  static class Nested {\n\n    Nested();\n  }\n",
                "\n  Box();\n  int value;\n  @java.lang.Deprecated\n  public static final int KEY = 3;\n",
                "\n  private <V> V run(T v,\n    V item) throws java.lang.Exception;\n}\n"
            )
        );
    }
}
