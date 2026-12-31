//! Serialization checks on named source classes after type resolution.

use super::super::{Class, FINAL, FieldId, Keyword, STATIC};
use super::{
    MemberKind, Modifier, ResolvedType, Resolver, Span, TypeDeclarationKind, TypeOrigin, enter,
    suppresses,
};

fn suppressed(modifiers: &[Modifier]) -> bool {
    modifiers.iter().any(|modifier| {
        matches!(modifier, Modifier::Annotation(annotation) if suppresses(annotation, "serial"))
    })
}

fn excluded(declarations: &enter::Declarations<'_>, id: enter::TypeId) -> bool {
    let mut current = Some(id);
    while let Some(owner) = current {
        let declaration = declarations.ty(owner);
        if matches!(declaration.origin, TypeOrigin::Explicit(ty) if suppressed(&ty.modifiers))
            || declaration
                .local
                .as_ref()
                .and_then(|local| local.enclosing_member)
                .is_some_and(|member| suppressed(&member.modifiers))
        {
            return true;
        }
        current = declaration.enclosing_type;
    }
    false
}

pub(in crate::java::compiler::emit) fn collect(
    declarations: &enter::Declarations<'_>,
    resolver: &Resolver<'_, '_>,
) -> Vec<(usize, Span)> {
    let mut warnings = Vec::new();
    for id in declarations.type_ids() {
        let declaration = declarations.ty(id);
        let TypeOrigin::Explicit(ty) = declaration.origin else {
            continue;
        };
        // Interfaces can mark lambdas as serializable without declaring a UID.
        // Records and enums have their own serialization protocols.
        if !matches!(ty.kind, TypeDeclarationKind::Class { .. })
            || declaration.is_anonymous()
            || excluded(declarations, id)
        {
            continue;
        }
        let source = declaration.source;
        let Some(serializable) = resolver.class_from_descriptor(source, "java/io/Serializable")
        else {
            continue;
        };
        if !resolver.is_subclass(Class::Source(id), serializable) {
            continue;
        }
        let Some(body) = &ty.body.members else {
            continue;
        };
        let mut uid = false;
        let mut custom_fields = resolver
            .class_from_descriptor(source, "java/io/Externalizable")
            .is_some_and(|external| resolver.is_subclass(Class::Source(id), external));
        let mut instance_fields = Vec::new();
        for member in &body.declarations {
            let MemberKind::Field(field) = &member.kind else {
                continue;
            };
            let has = |key| {
                member
                    .modifiers
                    .iter()
                    .any(|m| matches!(m, Modifier::Keyword(k, _) if *k == key))
            };
            let hidden = suppressed(&member.modifiers);
            let base = resolver.resolve_type_base(source, Some(id), &field.ty);
            for item in &field.declarators {
                let dimensions = field.ty.dimensions.len() + item.dimensions.len();
                if item.name.text == "serialVersionUID" {
                    uid = true;
                    if !hidden
                        && !(has(Keyword::Static)
                            && has(Keyword::Final)
                            && dimensions == 0
                            && base == Ok(ResolvedType::Primitive(Keyword::Long))
                            && resolver
                                .field_constant(
                                    FieldId::source(id, item.name.span.start),
                                    STATIC | FINAL,
                                    "J",
                                )
                                .is_some())
                    {
                        warnings.push((source, item.name.span));
                    }
                } else if item.name.text == "serialPersistentFields" {
                    let valid = has(Keyword::Private)
                        && has(Keyword::Static)
                        && has(Keyword::Final)
                        && dimensions == 1
                        && matches!(base, Ok(ResolvedType::Class(class))
                            if resolver.binary_name(class) == "java.io.ObjectStreamField");
                    custom_fields |= valid;
                    if !hidden && !valid {
                        warnings.push((source, item.name.span));
                    }
                } else if !hidden
                    && !has(Keyword::Static)
                    && !has(Keyword::Transient)
                    && let Ok(ResolvedType::Class(class)) = base
                    && !resolver.is_subclass(class, serializable)
                {
                    // Arrays are checked against their innermost component type.
                    instance_fields.push((source, item.name.span));
                }
            }
        }
        if !uid {
            warnings.push((source, ty.keyword_span));
        }
        if !custom_fields {
            warnings.extend(instance_fields);
        }
    }
    warnings.sort_unstable_by_key(|(source, span)| (*source, span.start));
    warnings
}

#[test]
fn serial_warnings_follow_inheritance_and_only_check_default_serialized_fields() {
    use super::super::{ClassPath, JavaVersion, Options, ParsedSources, SourceFile};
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
    parsed.enable_serial_warnings();
    let source = r#"
        interface Marker extends java.io.Serializable {}
        abstract class Base implements Marker {
            Object[] data;
            transient Object omitted;
            static Object shared;
        }
        class Child extends Base {
            static final int serialVersionUID = 42;
        }
        @SuppressWarnings("serial") class Outer {
            static class Inner extends Base {}
        }
        class Valid extends Base {
            private static final long serialVersionUID = 1L;
            private static final java.io.ObjectStreamField[] serialPersistentFields = {};
            Object data;
        }
    "#;
    parsed
        .compile(
            &[SourceFile {
                file_name: "Base.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            &ClassPath::with_platform(release),
            &[],
        )
        .unwrap();
    let starts: Vec<_> = parsed
        .serial_warnings()
        .iter()
        .map(|(_, span)| span.start)
        .collect();
    assert_eq!(
        starts,
        ["class Base", "data;", "serialVersionUID"].map(|s| source.find(s).unwrap())
    );
}
