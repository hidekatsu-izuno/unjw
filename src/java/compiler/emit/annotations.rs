mod repeatable;
mod source;
mod type_use;

pub(super) use source::SourceAnnotations;
pub(super) use type_use::{
    AnnotationPath, CodeTypeUse, LocalVariableRange, RecordAnnotations, TypeAnnotationTarget,
    TypeAnnotations, has_annotations,
};

use std::{borrow::Cow, collections::HashSet};

use anyhow::{Context, Result, anyhow, bail, ensure};

use crate::java::{
    classfile::{AnnotationValue, ENUM, FINAL, PRIVATE, RuntimeAnnotation, STATIC, VARARGS},
    compiler::{
        JavaVersion,
        constants::{Constant, Evaluator},
        enter::TypeId,
        resolve::{Resolver, WRAPPERS},
        signature::{self, Argument, Type as GenericType},
        syntax::{
            Annotation, AnnotationArgumentsKind, AnnotationValue as Value, AnnotationValueKind,
            Type, TypeKind,
            expression::{ClassLiteralType, ExprKind},
        },
    },
};

use super::{Class, ClassEmitter, Modifier, ResolvedType, check_type};
use repeatable::Uses;

const RETENTION: &str = "Ljava/lang/annotation/Retention;";
const TARGET: &str = "Ljava/lang/annotation/Target;";

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Retention {
    Source,
    Class,
    Runtime,
}

#[derive(Clone)]
struct Element<'tree> {
    name: &'tree str,
    ty: GenericType,
    has_default: bool,
}

struct Binder<'a, 'tree> {
    resolver: &'a Resolver<'a, 'tree>,
    source_annotations: &'a SourceAnnotations<'tree>,
    source: usize,
    release: JavaVersion,
    local_constant: Option<&'a LocalConstant<'a>>,
}

type LocalConstant<'a> = dyn Fn(&str) -> Option<Option<Constant>> + 'a;

#[derive(Clone, Default)]
pub(super) struct Declarations {
    pub visible: Vec<RuntimeAnnotation>,
    pub invisible: Vec<RuntimeAnnotation>,
    pub requires_override: bool,
}

impl Declarations {
    fn push(&mut self, annotation: RuntimeAnnotation, retention: Retention) {
        match retention {
            Retention::Source => {}
            Retention::Class => self.invisible.push(annotation),
            Retention::Runtime => self.visible.push(annotation),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Target {
    Package,
    Module,
    Type,
    AnnotationType,
    Field(u16),
    Method(u16),
    Constructor(u16),
    Parameter(u16),
    LocalVariable,
    RecordHeader,
    RecordComponent,
    TypeUse(u16),
    TypeParameter(u16),
}

#[derive(Clone, Copy)]
struct Scope {
    owner: Option<TypeId>,
    static_context: bool,
    field_declaration: bool,
}

impl Target {
    fn accepts(self, value: &AnnotationValue) -> bool {
        let names: &[&str] = match self {
            Self::Package => &["PACKAGE"],
            Self::Module => &["MODULE"],
            Self::Type => &["TYPE", "TYPE_USE"],
            Self::AnnotationType => &["ANNOTATION_TYPE", "TYPE", "TYPE_USE"],
            Self::Field(_) => &["FIELD"],
            Self::Method(_) => &["METHOD"],
            Self::Constructor(_) => &["CONSTRUCTOR"],
            Self::Parameter(_) => &["PARAMETER"],
            Self::LocalVariable => &["LOCAL_VARIABLE"],
            Self::RecordHeader => &[
                "RECORD_COMPONENT",
                "FIELD",
                "METHOD",
                "PARAMETER",
                "TYPE_USE",
            ],
            Self::RecordComponent => &["RECORD_COMPONENT"],
            Self::TypeUse(_) => &["TYPE_USE"],
            Self::TypeParameter(_) => &["TYPE_PARAMETER", "TYPE_USE"],
        };
        is_enum(value, "Ljava/lang/annotation/ElementType;", names)
    }

    fn description(self) -> &'static str {
        match self {
            Self::Package => "a package declaration",
            Self::Module => "a module declaration",
            Self::Type => "a type declaration",
            Self::AnnotationType => "an annotation interface",
            Self::Field(_) => "a field declaration",
            Self::Method(_) => "a method declaration",
            Self::Constructor(_) => "a constructor declaration",
            Self::Parameter(_) => "a parameter declaration",
            Self::LocalVariable => "a local variable declaration",
            Self::RecordHeader | Self::RecordComponent => "a record component",
            Self::TypeUse(_) => "a type use",
            Self::TypeParameter(_) => "a type parameter declaration",
        }
    }
}

pub(super) fn bind_package_or_module<'tree>(
    resolver: &Resolver<'_, 'tree>,
    source_annotations: &SourceAnnotations<'tree>,
    source: usize,
    release: JavaVersion,
    annotations: &[Annotation],
    target: Target,
) -> Result<Declarations> {
    let binder = Binder {
        resolver,
        source_annotations,
        source,
        release,
        local_constant: None,
    };
    let scope = Scope {
        owner: None,
        static_context: false,
        field_declaration: false,
    };
    let report =
        |error: anyhow::Error, span| super::source_error(source, span, format!("{error:#}"));
    let mut uses = Uses::default();
    for annotation in annotations {
        let (value, class) = binder
            .bind(annotation, scope)
            .map_err(|error| report(error, Some(annotation.span)))?;
        binder
            .check_target(class, target)
            .map_err(|error| report(error, Some(annotation.span)))?;
        uses.push(class, value);
    }
    let span = annotations.first().map(|annotation| annotation.span);
    let mut output = Declarations::default();
    for (class, annotation) in uses
        .pack(&binder, target, scope)
        .map_err(|error| report(error, span))?
    {
        let metadata = binder
            .metadata(class)
            .map_err(|error| report(error, span))?;
        output.push(annotation, retention(metadata));
    }
    Ok(output)
}

impl<'tree> ClassEmitter<'_, 'tree> {
    fn annotation_binder(&self) -> Binder<'_, 'tree> {
        Binder {
            resolver: self.resolver,
            source_annotations: self.source_annotations,
            source: self.source,
            release: self.release,
            local_constant: None,
        }
    }

    pub(super) fn annotation_default(&self, name: &str, value: &Value) -> Result<AnnotationValue> {
        let binder = self.annotation_binder();
        let declaration = self
            .source_annotations
            .get(self.owner)
            .context("missing annotation interface")?;
        let element = declaration
            .elements
            .iter()
            .find(|element| element.name == name)
            .with_context(|| format!("missing annotation element {name}"))?;
        binder
            .value(
                value,
                &element.ty,
                Scope {
                    owner: Some(self.owner),
                    static_context: true,
                    field_declaration: false,
                },
            )
            .with_context(|| format!("invalid default for annotation element {name}"))
    }

    pub(super) fn declaration_annotations(
        &self,
        modifiers: &[Modifier],
        target: Target,
    ) -> Result<Declarations> {
        self.annotations(
            modifiers.iter().filter_map(|modifier| match modifier {
                Modifier::Annotation(annotation) => Some(annotation),
                _ => None,
            }),
            target,
        )
    }

    pub(super) fn annotations<'a>(
        &self,
        sources: impl IntoIterator<Item = &'a Annotation>,
        target: Target,
    ) -> Result<Declarations> {
        Ok(self.partition_annotations(sources, target, None)?.0)
    }

    fn scope_for(&self, target: Target) -> Scope {
        Scope {
            owner: if matches!(target, Target::Type | Target::AnnotationType) {
                self.annotation_scope()
            } else {
                Some(self.owner)
            },
            static_context: matches!(target, Target::Field(access) | Target::Method(access) | Target::Parameter(access) | Target::TypeUse(access) | Target::TypeParameter(access) if access & STATIC != 0),
            field_declaration: matches!(target, Target::Field(_)),
        }
    }

    fn partition_annotations<'a>(
        &self,
        sources: impl IntoIterator<Item = &'a Annotation>,
        target: Target,
        // Whether the closest type is admissible, when there is a closest type.
        type_site: Option<bool>,
    ) -> Result<(Declarations, Uses)> {
        let mut output = Declarations::default();
        let binder = self.annotation_binder();
        let scope = self.scope_for(target);
        let (uses, type_uses) = binder.partition(sources, target, type_site, scope)?;
        for (class, annotation) in uses.pack(&binder, target, scope)? {
            match annotation.descriptor.as_str() {
                "Ljava/lang/Override;" => output.requires_override = true,
                "Ljava/lang/SafeVarargs;" => self.check_safe_varargs(target)?,
                _ => {}
            }
            output.push(annotation, retention(binder.metadata(class)?));
        }
        Ok((output, type_uses))
    }

    fn annotation_scope(&self) -> Option<TypeId> {
        match self.resolver.enclosing(Class::Source(self.owner)) {
            Some(Class::Source(owner)) => Some(owner),
            _ => None,
        }
    }

    fn check_safe_varargs(&self, target: Target) -> Result<()> {
        let access = match target {
            Target::Method(access) => {
                let allowed = STATIC
                    | FINAL
                    | if self.release.release() >= 9 {
                        PRIVATE
                    } else {
                        0
                    };
                ensure!(
                    access & allowed != 0,
                    "@SafeVarargs requires a static or final method, or a private method on Java 9 or later"
                );
                access
            }
            Target::Constructor(access) => access,
            _ => bail!("@SafeVarargs requires a method or constructor"),
        };
        ensure!(
            access & VARARGS != 0,
            "@SafeVarargs requires a variable-arity declaration"
        );
        Ok(())
    }
}

impl Binder<'_, '_> {
    fn partition<'a>(
        &self,
        sources: impl IntoIterator<Item = &'a Annotation>,
        target: Target,
        type_site: Option<bool>,
        scope: Scope,
    ) -> Result<(Uses, Uses)> {
        let mut uses = Uses::default();
        let mut type_uses = Uses::default();
        for source in sources {
            let (annotation, class) = self
                .bind(source, scope)
                .with_context(|| format!("annotation at {:?}", source.span))?;
            let declaration = self.allows_target(class, target)?;
            // OpenJDK also applies a dual-target modifier to the first admissible type segment.
            if type_site.is_some_and(|admissible| admissible || declaration)
                && self.allows_target(class, Target::TypeUse(0))?
            {
                type_uses.push(class, annotation.clone());
                if !declaration {
                    continue;
                }
            }
            self.check_target(class, target)?;
            uses.push(class, annotation);
        }
        Ok((uses, type_uses))
    }

    fn allows_target(&self, class: Class, target: Target) -> Result<bool> {
        Ok(match target_values(self.metadata(class)?)? {
            Some(values) => values.iter().any(|value| target.accepts(value)),
            // Since Java 14, the default declaration contexts also include
            // type parameters. Other type uses still require @Target.
            None => match target {
                Target::TypeUse(_) => false,
                Target::TypeParameter(_) => self.release.release() >= 14,
                _ => true,
            },
        })
    }

    fn check_target(&self, class: Class, target: Target) -> Result<()> {
        ensure!(
            self.allows_target(class, target)?,
            "{} cannot annotate {}",
            self.resolver.binary_name(class),
            target.description()
        );
        Ok(())
    }

    fn class(&self, source: &Annotation, scope: Scope) -> Result<Class> {
        let name: Vec<_> = source.name.iter().map(|part| part.text.as_str()).collect();
        match self
            .resolver
            .resolve_at(self.source, scope.owner, &name, source.span.start)
        {
            Ok(ResolvedType::Class(class)) => Ok(class),
            _ => bail!("cannot resolve annotation {}", name.join(".")),
        }
    }

    fn metadata(&self, class: Class) -> Result<&[RuntimeAnnotation]> {
        match class {
            Class::Source(id) => self.source_annotations.get(id).map(|ty| ty.meta.as_slice()),
            Class::Binary(id) => self
                .resolver
                .binary_type(id)
                .annotation
                .as_ref()
                .map(|ty| ty.meta.as_slice()),
        }
        .with_context(|| {
            format!(
                "{} is not an annotation type",
                self.resolver.binary_name(class)
            )
        })
    }

    fn elements(&self, class: Class) -> Result<Cow<'_, [Element<'_>]>> {
        match class {
            Class::Source(id) => self
                .source_annotations
                .get(id)
                .map(|ty| Cow::Borrowed(ty.elements.as_slice()))
                .with_context(|| {
                    format!(
                        "{} is not an annotation type",
                        self.resolver.binary_name(class)
                    )
                }),
            Class::Binary(id) => {
                let ty = self.resolver.binary_type(id);
                let metadata = ty
                    .annotation
                    .as_ref()
                    .with_context(|| format!("{} is not an annotation type", ty.name))?;
                let elements = ty
                    .methods
                    .iter()
                    .filter_map(|method| {
                        let erased = method.descriptor.strip_prefix("()")?;
                        if method.name.starts_with('<') || erased == "V" {
                            return None;
                        }
                        Some((|| {
                            let ty = method
                                .signature
                                .as_ref()
                                .map(|generic| generic.result.clone())
                                .or_else(|| signature::field(erased))
                                .context("invalid annotation element type")?;
                            Ok(Element {
                                name: &method.name,
                                ty,
                                has_default: metadata.defaults.contains_key(&method.name),
                            })
                        })())
                    })
                    .collect::<Result<_>>()?;
                Ok(Cow::Owned(elements))
            }
        }
    }

    fn bind(&self, source: &Annotation, scope: Scope) -> Result<(RuntimeAnnotation, Class)> {
        let class = self.class(source, scope)?;
        Ok((self.bind_resolved(source, class, scope)?, class))
    }

    fn bind_resolved(
        &self,
        source: &Annotation,
        class: Class,
        scope: Scope,
    ) -> Result<RuntimeAnnotation> {
        let name = self.resolver.binary_name(class);
        let declaration = self.elements(class)?;
        let descriptor = format!("L{};", name.replace('.', "/"));
        let mut elements = indexmap::IndexMap::new();
        let mut insert = |key: &str, value: &Value| -> Result<()> {
            let expected = declaration
                .iter()
                .find(|element| element.name == key)
                .with_context(|| format!("{name} has no annotation element {key}"))?;
            ensure!(
                !elements.contains_key(key),
                "duplicate annotation element {key}"
            );
            elements.insert(key.to_owned(), self.value(value, &expected.ty, scope)?);
            Ok(())
        };
        match source.arguments.as_ref().map(|args| &args.kind) {
            None | Some(AnnotationArgumentsKind::Empty) => {}
            Some(AnnotationArgumentsKind::Single(value)) => insert("value", value)?,
            Some(AnnotationArgumentsKind::Pairs(pairs)) => {
                for pair in pairs {
                    insert(&pair.name.text, &pair.value)?;
                }
            }
        }
        for element in declaration.iter() {
            ensure!(
                element.has_default || elements.contains_key(element.name),
                "missing annotation element {name}.{}",
                element.name
            );
        }
        if descriptor == TARGET
            && let Some(AnnotationValue::Array(values)) = elements.get("value")
        {
            let mut names = HashSet::new();
            for value in values {
                if let AnnotationValue::Enum { name, .. } = value {
                    ensure!(names.insert(name), "repeated @Target element {name}");
                }
            }
        }
        Ok(RuntimeAnnotation {
            descriptor,
            elements,
        })
    }

    fn validate_constant_cast(&self, ty: &Type, scope: Scope) -> Result<()> {
        let annotations = match &ty.kind {
            TypeKind::Primitive { annotations, .. } => annotations,
            TypeKind::Named(parts) => {
                // String is the only reference type allowed in a constant cast.
                let (name, qualifiers) = parts.split_last().context("missing cast type")?;
                ensure!(
                    qualifiers.iter().all(|p| p.annotations.is_empty()),
                    "cannot annotate a package in a constant cast"
                );
                &name.annotations
            }
        };
        if !annotations.is_empty() {
            let target = Target::TypeUse(if scope.static_context { STATIC } else { 0 });
            let (uses, _) = self.partition(annotations, target, None, scope)?;
            uses.pack(self, target, scope)?;
        }
        Ok(())
    }

    fn value(&self, source: &Value, ty: &GenericType, scope: Scope) -> Result<AnnotationValue> {
        if let GenericType::Array(component) = ty {
            ensure!(
                !matches!(**component, GenericType::Array(_)),
                "annotation arrays cannot be multidimensional"
            );
            let elements = match &source.kind {
                AnnotationValueKind::Array(values) => values.as_slice(),
                _ => std::slice::from_ref(source),
            };
            let values = elements
                .iter()
                .map(|value| self.value(value, component, scope))
                .collect::<Result<_>>()?;
            return Ok(AnnotationValue::Array(values));
        }
        let resolver = self.resolver;
        let expected = ty.descriptor().context("invalid annotation element type")?;
        match &source.kind {
            AnnotationValueKind::Annotation(annotation) => {
                let (value, _) = self.bind(annotation, scope)?;
                ensure!(
                    value.descriptor == expected,
                    "expected annotation element type {expected}"
                );
                Ok(AnnotationValue::Annotation(value))
            }
            AnnotationValueKind::Expression(tree) => {
                let expression = |id| tree.get(id);
                let root = &expression(tree.root).kind;
                let reference = |kind: &ExprKind| {
                    let field = resolver.annotation_field_reference(
                        self.source,
                        scope.owner,
                        scope.static_context,
                        kind,
                        expression,
                    )?;
                    if scope.field_declaration
                        && matches!(kind, ExprKind::Name(_))
                        && let Some(owner) = scope.owner
                        && field.is_forward_reference(
                            owner,
                            scope.static_context,
                            source.span.start,
                        )
                    {
                        return None;
                    }
                    Some(field)
                };
                let descriptor = |ty: &Type| {
                    resolver
                        .erased_descriptor(self.source, scope.owner, ty)
                        .ok()
                };
                match expected.as_str() {
                    "Ljava/lang/Class;" => {
                        let ExprKind::ClassLiteral(literal) = root else {
                            bail!("expected a class literal")
                        };
                        let value = match literal {
                            ClassLiteralType::Type(literal_type) => {
                                check_type(literal_type)?;
                                ensure!(
                                    !matches!(
                                        resolver.resolve_type_base(
                                            self.source,
                                            scope.owner,
                                            literal_type
                                        ),
                                        Ok(ResolvedType::TypeParameter { .. }
                                            | ResolvedType::EnclosingParameter { .. })
                                    ),
                                    "class literals cannot name type variables"
                                );
                                descriptor(literal_type)
                                    .context("unresolved annotation class literal")?
                            }
                            ClassLiteralType::Void(_) => "V".into(),
                        };
                        if ty.requires_signature() {
                            let boxed = WRAPPERS
                                .iter()
                                .find(|(primitive, _, _)| *primitive == value)
                                .map(|(_, boxed, _)| *boxed);
                            let argument = if value == "V" {
                                GenericType::class("java/lang/Void")
                            } else {
                                signature::field(boxed.unwrap_or(&value))
                                    .context("invalid class literal type")?
                            };
                            let actual = GenericType::Class {
                                owner: None,
                                name: "java/lang/Class".into(),
                                arguments: vec![Argument::Exact(argument)],
                            };
                            ensure!(
                                resolver.generic_assignment(self.source, &actual, ty)?,
                                "class literal {value} is incompatible with {}",
                                ty.signature()
                            );
                        }
                        Ok(AnnotationValue::Class(value))
                    }
                    expected if Constant::valid_descriptor(expected) => {
                        for node in tree.expressions() {
                            if let ExprKind::Cast { ty, .. } = &node.kind {
                                self.validate_constant_cast(ty, scope)?;
                            }
                        }
                        let evaluator = Evaluator {
                            expression,
                            reference: |kind: &ExprKind| {
                                if let ExprKind::Name(name) = kind
                                    && let Some(constant) =
                                        self.local_constant.and_then(|lookup| lookup(&name.text))
                                {
                                    return constant;
                                }
                                let binding = reference(kind)?;
                                resolver.field_constant(
                                    binding.field,
                                    binding.access,
                                    &binding.descriptor,
                                )
                            },
                            descriptor,
                            release: self.release,
                        };
                        let value = evaluator
                            .evaluate_annotation_element(tree.root)
                            .and_then(|value| value.assigned_to(expected))
                            .ok_or_else(|| {
                                anyhow!("expected a constant expression assignable to {expected}")
                            })?;
                        Ok(constant(value))
                    }
                    _ => {
                        let field = reference(root)
                            .filter(|field| {
                                field.access & ENUM != 0 && field.descriptor == expected
                            })
                            .with_context(|| {
                                format!("expected an enum constant of type {expected}")
                            })?;
                        Ok(AnnotationValue::Enum {
                            descriptor: field.descriptor,
                            name: field.name,
                        })
                    }
                }
            }
            AnnotationValueKind::Array(_) => {
                bail!("expected a scalar annotation element of type {expected}")
            }
        }
    }
}

fn metadata_value<'a>(
    meta: &'a [RuntimeAnnotation],
    descriptor: &str,
) -> Option<&'a AnnotationValue> {
    meta.iter()
        .find(|annotation| annotation.descriptor == descriptor)
        .and_then(|annotation| annotation.elements.get("value"))
}

fn target_values(meta: &[RuntimeAnnotation]) -> Result<Option<&[AnnotationValue]>> {
    let Some(target) = meta
        .iter()
        .find(|annotation| annotation.descriptor == TARGET)
    else {
        return Ok(None);
    };
    match target.elements.get("value") {
        Some(AnnotationValue::Array(values)) => Ok(Some(values)),
        _ => bail!("invalid @Target value"),
    }
}

fn retention(meta: &[RuntimeAnnotation]) -> Retention {
    let policy = "Ljava/lang/annotation/RetentionPolicy;";
    match metadata_value(meta, RETENTION) {
        Some(value) if is_enum(value, policy, &["SOURCE"]) => Retention::Source,
        Some(value) if is_enum(value, policy, &["RUNTIME"]) => Retention::Runtime,
        _ => Retention::Class,
    }
}

fn is_enum(value: &AnnotationValue, descriptor: &str, names: &[&str]) -> bool {
    matches!(value, AnnotationValue::Enum { descriptor: actual, name }
        if actual == descriptor && names.contains(&name.as_str()))
}

fn constant(value: Constant) -> AnnotationValue {
    match value {
        Constant::Byte(value) => AnnotationValue::Narrow(b'B', i32::from(value)),
        Constant::Short(value) => AnnotationValue::Narrow(b'S', i32::from(value)),
        Constant::Char(value) => AnnotationValue::Narrow(b'C', i32::from(value)),
        Constant::Int(value) => AnnotationValue::Integer(value),
        Constant::Long(value) => AnnotationValue::Long(value),
        Constant::Float(bits) => AnnotationValue::Float(bits),
        Constant::Double(bits) => AnnotationValue::Double(bits),
        Constant::Boolean(value) => AnnotationValue::Boolean(value),
        Constant::String(units) => AnnotationValue::String(units),
    }
}
