//! Source warnings collected while the parser still has the comment spans.

use super::super::{
    CommentKind, Span, Tokenization,
    syntax::{
        CompilationUnit, Modifier, TypeDeclaration, UnitDeclaration,
        members::{Member, MemberKind},
    },
};

pub(super) fn missing_deprecated(
    text: &[u16],
    tokens: &Tokenization,
    tree: &CompilationUnit,
) -> Vec<Span> {
    let mut check = Check {
        tagged: Vec::new(),
        warnings: Vec::new(),
    };
    for comment in &tokens.comments {
        let prefix = match comment.kind {
            CommentKind::Documentation => "*",
            CommentKind::MarkdownDocumentation => "///",
            _ => continue,
        };
        let mut raw = &text[comment.span.start..comment.span.end];
        if comment.kind == CommentKind::Documentation && raw.len() >= 5 {
            raw = &raw[3..raw.len() - 2];
        }
        let doc = String::from_utf16_lossy(raw);
        let deprecated = doc.lines().any(|line| {
            let line = line.trim_start().trim_start_matches(prefix).trim_start();
            line.split_whitespace().next() == Some("@deprecated")
        });
        let next = tokens
            .tokens
            .partition_point(|t| t.span.start < comment.span.end);
        if let Some(token) = tokens.tokens.get(next) {
            // Only the last doc comment on a declaration applies.
            if check.tagged.last() == Some(&token.span.start) {
                check.tagged.pop();
            }
            if deprecated {
                check.tagged.push(token.span.start);
            }
        }
    }
    if !check.tagged.is_empty() {
        match &tree.declaration {
            UnitDeclaration::Ordinary { types, .. } => {
                for ty in types {
                    check.ty(ty);
                }
            }
            UnitDeclaration::Compact { members, .. } => check.members(members),
            _ => {}
        }
    }
    check.warnings
}

struct Check {
    tagged: Vec<usize>,
    warnings: Vec<Span>,
}

impl Check {
    fn declaration(&mut self, span: Span, modifiers: &[Modifier]) -> bool {
        let mut annotated = false;
        for modifier in modifiers {
            let Modifier::Annotation(annotation) = modifier else {
                continue;
            };
            let Some(name) = annotation.name.last() else {
                continue;
            };
            if name.text == "Deprecated" {
                annotated = true;
            }
            if suppresses(annotation, "dep-ann") {
                return false;
            }
        }
        if !annotated && self.tagged.binary_search(&span.start).is_ok() {
            self.warnings.push(span);
        }
        true
    }

    fn ty(&mut self, ty: &TypeDeclaration) {
        if self.declaration(ty.span, &ty.modifiers)
            && let Some(body) = &ty.body.members
        {
            self.members(&body.declarations);
        }
    }

    fn members(&mut self, members: &[Member]) {
        for member in members {
            match &member.kind {
                MemberKind::NestedType(ty) => self.ty(ty),
                MemberKind::Method(_) | MemberKind::Constructor(_) | MemberKind::Field(_) => {
                    self.declaration(member.span, &member.modifiers);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
#[test]
fn warns_only_for_unsuppressed_deprecation_tags_on_declarations() {
    use crate::java::{
        JavaVersion,
        compiler::{syntax, tokenize},
    };
    let source = r#"
        /** @deprecated old type */
        public class Example {
            /** @deprecated */ int value;
            /** @deprecated */ @Deprecated void marked() {}
            /** @deprecated */ @SuppressWarnings("dep-ann") void hidden() {}
            /** See @deprecated in the documentation. */ int other;
            /// @deprecated use another method
            void old() {}
            @SuppressWarnings({"dep-ann", "cast"}) class Inner {
                /** @deprecated */ int ignored;
            }
        }
    "#;
    let text: Vec<_> = source.encode_utf16().collect();
    let tokens = tokenize(&text, JavaVersion::Java25);
    let tree = syntax::parse_compilation_unit(&tokens).unwrap();
    let warnings = missing_deprecated(&text, &tokens, &tree);
    let starts: Vec<_> = warnings.iter().map(|s| s.start).collect();
    assert_eq!(
        starts,
        ["public class", "int value", "void old"].map(|s| source.find(s).unwrap())
    );
}

use super::{
    ResolvedType, Resolver, TypeOrigin, enter,
    syntax::{
        self, Type, TypeArgument, TypeDeclarationKind, TypeKind, WildcardBound,
        expression::{BindingType, ExprKind, Expression, Literal, VariableModifier},
        members::MethodResult,
        statement::{ForInitializer, Resource, StmtKind},
    },
};

fn suppresses(annotation: &syntax::Annotation, key: &str) -> bool {
    fn contains(value: &syntax::AnnotationValue, key: &str) -> bool {
        match &value.kind {
            syntax::AnnotationValueKind::Array(values) => values.iter().any(|v| contains(v, key)),
            syntax::AnnotationValueKind::Expression(tree) => matches!(&tree.get(tree.root).kind,
                ExprKind::Literal(Literal::String(s)) if s.iter().copied().eq(key.encode_utf16())),
            _ => false,
        }
    }
    if !annotation
        .name
        .last()
        .is_some_and(|n| n.text == "SuppressWarnings")
    {
        return false;
    }
    match annotation.arguments.as_ref().map(|args| &args.kind) {
        Some(syntax::AnnotationArgumentsKind::Single(value)) => contains(value, key),
        Some(syntax::AnnotationArgumentsKind::Pairs(pairs)) => pairs
            .iter()
            .any(|p| p.name.text == "value" && contains(&p.value, key)),
        _ => false,
    }
}

pub(super) fn collect(
    declarations: &enter::Declarations<'_>,
    resolver: &Resolver<'_, '_>,
    key: &str,
    warnings: &mut Vec<(usize, Span)>,
) {
    let suppressed = |modifiers: &[Modifier]| {
        modifiers
            .iter()
            .any(|m| matches!(m, Modifier::Annotation(a) if suppresses(a,key)
                || (key == "deprecation" && a.name.last().is_some_and(|n| n.text == "Deprecated"))))
    };
    let hidden = |modifiers: &[VariableModifier]| {
        modifiers
            .iter()
            .any(|m| matches!(m,VariableModifier::Annotation(a) if suppresses(a,key)))
    };
    let mut excluded = Vec::new();
    for id in declarations.type_ids() {
        let declaration = declarations.ty(id);
        let source = declaration.source;
        let mut uses = Vec::new();
        let members = match declaration.origin {
            TypeOrigin::Implicit { members, .. } => members,
            TypeOrigin::Explicit(ty) => {
                if suppressed(&ty.modifiers) {
                    excluded.push((source, ty.span));
                    continue;
                }
                match &ty.kind {
                    TypeDeclarationKind::Class {
                        superclass,
                        interfaces,
                    } => {
                        uses.extend(superclass);
                        uses.extend(interfaces);
                    }
                    TypeDeclarationKind::Record {
                        components,
                        interfaces,
                    } => {
                        uses.extend(components.iter().map(|c| &c.ty));
                        uses.extend(interfaces);
                    }
                    TypeDeclarationKind::Interface { interfaces }
                    | TypeDeclarationKind::Enum { interfaces } => uses.extend(interfaces),
                    _ => {}
                }
                let Some(body) = &ty.body.members else {
                    continue;
                };
                &body.declarations
            }
        };
        for member in members {
            if suppressed(&member.modifiers) {
                excluded.push((source, member.span));
                continue;
            }
            let (parameters, body) = match &member.kind {
                MemberKind::Field(field) => {
                    uses.push(&field.ty);
                    for item in &field.declarators {
                        if let Some(tree) = &item.initializer {
                            uses.extend(created_types(tree.expressions()));
                        }
                    }
                    continue;
                }
                MemberKind::Method(method) => {
                    if let MethodResult::Type(ty) = &method.result {
                        uses.push(ty);
                    }
                    (Some(&method.parameters), method.body.as_ref())
                }
                MemberKind::Constructor(c) => (c.parameters.as_ref(), Some(&c.body)),
                MemberKind::Initializer { body, .. } => (None, Some(body)),
                _ => continue,
            };
            if let Some(params) = parameters {
                uses.extend(
                    params
                        .formals
                        .iter()
                        .filter(|p| !hidden(&p.modifiers))
                        .map(|p| &p.ty),
                );
            }
            if let Some(body) = body {
                uses.extend(created_types(body.expressions()));
                for stmt in body.statements() {
                    let local = match &stmt.kind {
                        StmtKind::Local(local)
                        | StmtKind::ForEach {
                            variable: local, ..
                        }
                        | StmtKind::For {
                            initializer: ForInitializer::Declaration(local),
                            ..
                        } => local,
                        StmtKind::Try { resources, .. } => {
                            for resource in resources {
                                if let Resource::Declaration(local) = resource
                                    && !hidden(&local.modifiers)
                                    && let BindingType::Explicit(ty) = &local.ty
                                {
                                    uses.push(ty);
                                }
                            }
                            continue;
                        }
                        _ => continue,
                    };
                    if hidden(&local.modifiers) {
                        excluded.push((source, local.span));
                    } else if let BindingType::Explicit(ty) = &local.ty {
                        uses.push(ty);
                    }
                }
            }
        }
        if key != "rawtypes" {
            continue;
        }
        while let Some(ty) = uses.pop() {
            let TypeKind::Named(segments) = &ty.kind else {
                continue;
            };
            for segment in segments {
                for arg in &segment.arguments {
                    match arg {
                        TypeArgument::Reference(t)
                        | TypeArgument::Wildcard {
                            bound: Some(WildcardBound::Extends(t) | WildcardBound::Super(t)),
                            ..
                        } => uses.push(t),
                        _ => {}
                    }
                }
            }
            if let Some(last) = segments.last()
                && !last.diamond
                && last.arguments.is_empty()
                && let Ok(ResolvedType::Class(class)) =
                    resolver.resolve_type_base(source, Some(id), ty)
                && resolver.class_type_parameter_count(class) > 0
            {
                warnings.push((source, ty.span));
            }
        }
    }
    warnings.retain(|(i, ty)| {
        !excluded
            .iter()
            .any(|(j, scope)| i == j && scope.start <= ty.start && ty.end <= scope.end)
    });
    warnings.sort_by_key(|(i, span)| (*i, span.start));
    warnings.dedup();
}

fn created_types(expressions: &[Expression]) -> impl Iterator<Item = &Type> {
    expressions.iter().filter_map(|expr| match &expr.kind {
        ExprKind::NewObject { ty, .. } => Some(ty),
        _ => None,
    })
}

#[test]
fn raw_type_warnings_distinguish_diamond_and_annotated_declarations() {
    use super::{ClassPath, JavaVersion, Options, ParsedSources, SourceFile};
    let release = JavaVersion::Java25;
    let mut parsed = ParsedSources::new(
        release,
        release,
        Options {
            compiler_release: release,
            source_file: true,
            parameter_names: false,
        },
    )
    .unwrap();
    parsed.enable_raw_type_warnings();
    let source = r#"import java.util.List;
        class Box<X> {
            Box<String> typed = new Box<>();
            List field;
            @SuppressWarnings("rawtypes") List ignored;
            void m(@SuppressWarnings("rawtypes") List parameter) {
                List local;
                @SuppressWarnings("rawtypes") List hidden;
            }
        }"#;
    parsed
        .compile(
            &[SourceFile {
                file_name: "Box.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            &ClassPath::with_platform(release),
            &[],
        )
        .unwrap();
    let starts: Vec<_> = parsed
        .raw_types()
        .iter()
        .map(|(_, span)| span.start)
        .collect();
    assert_eq!(
        starts,
        ["List field", "List local"].map(|s| source.find(s).unwrap())
    );
}

#[test]
fn cast_warnings_exclude_unboxing_and_suppressed_casts() {
    use super::{ClassPath, JavaVersion, Options, ParsedSources, SourceFile};
    let release = JavaVersion::Java25;
    let mut parsed = ParsedSources::new(
        release,
        release,
        Options {
            compiler_release: release,
            source_file: true,
            parameter_names: false,
        },
    )
    .unwrap();
    parsed.enable_cast_warnings();
    parsed.enable_unchecked_warnings();
    let source = r#"class Example {
        static class A<T> {}
        static class B<S,T> extends A<T> {}
        A<Integer> convert(Class<String> type) { return null; }
        void accept(A<String> value) {}
        void rawInvocation(Class raw) { accept(convert(raw)); }
        Object safe(A<String> a) { return (B<?, String>) a; }
        Object raw(A a) { return (A<String>) a; }
        Object unsafe(A<String> a) { return (B<String, String>) a; }
        @SuppressWarnings("unchecked") Object ignoredCast(Object x) { return (A<String>) x; }
        <T,U extends T> T[] array(U[] a) { return (T[]) a; }
        int narrow(Object x) { return (int)x; }
        long widen(Integer y) { return (long)y; }
        boolean flag(Object x) { return (boolean)x; }
        @SuppressWarnings("cast") int ignored(int x) { return (int)x; }
        int redundant(int x) { return (int)x; }
    }"#;
    parsed
        .compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            &ClassPath::with_platform(release),
            &[],
        )
        .unwrap();
    let starts: Vec<_> = parsed
        .redundant_casts()
        .iter()
        .map(|(_, span)| span.start)
        .collect();
    assert_eq!(starts, [source.rfind("(int)x").unwrap() + 1]);
    let unchecked: Vec<_> = parsed
        .unchecked_conversions()
        .iter()
        .map(|(_, span)| span.start)
        .collect();
    assert_eq!(
        unchecked,
        [
            // Erasure of convert's result makes the outer invocation unchecked too.
            source.find("accept(convert(raw))").unwrap(),
            source.find("convert(raw)").unwrap(),
            source.find("(A<String>) a").unwrap() + 1,
            source.find("(B<String, String>) a").unwrap() + 1
        ]
    );
}

#[test]
fn deprecated_methods_warn_on_overrides_and_calls_outside_suppressed_scopes() {
    use super::{ClassPath, JavaVersion, Options, ParsedSources, SourceFile};
    let release = JavaVersion::Java25;
    let mut parsed = ParsedSources::new(
        release,
        release,
        Options {
            compiler_release: release,
            source_file: true,
            parameter_names: false,
        },
    )
    .unwrap();
    parsed.enable_deprecation_warnings();
    let source = r#"interface Base { @Deprecated void old(); }
        class Example implements Base {
            public void old() {}
            void test(Base x) { x.old(); }
            @SuppressWarnings("deprecation") void hidden(Base x) { x.old(); }
        }
        class Other implements Base {
            @SuppressWarnings("deprecation") public void old() {}
        }"#;
    parsed
        .compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            &ClassPath::with_platform(release),
            &[],
        )
        .unwrap();
    let starts: Vec<_> = parsed.deprecated_uses().iter().map(|(_, span)| span.start).collect();
    assert_eq!(starts, [source.find("old() {}").unwrap(), source.find("x.old()").unwrap()]);
}
