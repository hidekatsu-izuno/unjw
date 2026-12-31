use std::rc::Rc;

use anyhow::{Context, Result, bail, ensure};

use crate::java::{
    classfile::{RuntimeAnnotation, STATIC},
    compiler::syntax::{
        Annotation, ArrayDimension, Modifier, RecordComponent, Type, TypeArgument, TypeKind,
        TypeParameter, Varargs, WildcardBound,
        expression::VariableModifier,
        members::{Member, MemberKind, MethodResult, Parameter, ReceiverParameter},
    },
};

use super::{Binder, Declarations, LocalConstant, Retention, Scope, Target, Uses, retention};
use crate::java::compiler::{
    emit::{ClassEmitter, TypeScope, classfile::MemberAnnotations},
    resolve::{Class, ResolvedType},
};

#[derive(Clone)]
pub(in crate::java::compiler::emit) enum TypeAnnotationTarget {
    TypeParameter {
        method: bool,
        index: u8,
    },
    Supertype(u16),
    Bound {
        method: bool,
        parameter: u8,
        index: u8,
    },
    Field,
    Return,
    Receiver,
    Parameter(u8),
    Throws(u16),
    LocalVariable {
        resource: bool,
        ranges: Rc<[LocalVariableRange]>,
    },
    Catch(usize),
    InstanceOf(usize),
    New(usize),
    Cast {
        offset: usize,
        index: u8,
    },
    Reference {
        constructor: bool,
        offset: usize,
    },
    InvocationArgument {
        constructor: bool,
        offset: usize,
        index: u8,
    },
    ReferenceArgument {
        constructor: bool,
        offset: usize,
        index: u8,
    },
}

pub(in crate::java::compiler::emit) struct LocalVariableRange {
    pub start: usize,
    pub end: usize,
    pub slot: u16,
}

#[derive(Clone, Copy)]
pub(in crate::java::compiler::emit) enum AnnotationPath {
    Array,
    Inner,
    Wildcard,
    Argument(u8),
}

#[derive(Clone)]
pub(in crate::java::compiler::emit) struct TypeAnnotation {
    pub target: TypeAnnotationTarget,
    pub path: Vec<AnnotationPath>,
    pub value: RuntimeAnnotation,
}

#[derive(Clone, Default)]
pub(in crate::java::compiler::emit) struct TypeAnnotations {
    pub visible: Vec<TypeAnnotation>,
    pub invisible: Vec<TypeAnnotation>,
}

impl TypeAnnotations {
    pub(in crate::java::compiler::emit) fn is_empty(&self) -> bool {
        self.visible.is_empty() && self.invisible.is_empty()
    }

    pub(in crate::java::compiler::emit) fn append_code(&mut self, mut source: Self, base: usize) {
        for entry in source.visible.iter_mut().chain(&mut source.invisible) {
            match &mut entry.target {
                TypeAnnotationTarget::InstanceOf(offset)
                | TypeAnnotationTarget::New(offset)
                | TypeAnnotationTarget::Cast { offset, .. }
                | TypeAnnotationTarget::Reference { offset, .. }
                | TypeAnnotationTarget::InvocationArgument { offset, .. }
                | TypeAnnotationTarget::ReferenceArgument { offset, .. } => *offset += base,
                _ => {}
            }
        }
        self.visible.append(&mut source.visible);
        self.invisible.append(&mut source.invisible);
    }

    pub(in crate::java::compiler::emit) fn append_at(
        &mut self,
        source: &Self,
        target: TypeAnnotationTarget,
    ) {
        let at_target = |entry: &TypeAnnotation| TypeAnnotation {
            target: target.clone(),
            ..entry.clone()
        };
        self.visible.extend(source.visible.iter().map(at_target));
        self.invisible
            .extend(source.invisible.iter().map(at_target));
    }
}

pub(in crate::java::compiler::emit) struct RecordAnnotations {
    pub component: Declarations,
    pub field: Declarations,
    pub accessor: Declarations,
    pub parameter: Declarations,
    pub ty: TypeAnnotations,
}

pub(in crate::java::compiler::emit) struct CodeTypeUse<'a> {
    pub ty: Option<&'a Type>,
    pub declaration: Option<(Target, &'a [VariableModifier])>,
    pub resolved_class: Option<Class>,
    pub target: TypeAnnotationTarget,
}

impl<'tree> ClassEmitter<'_, 'tree> {
    pub(in crate::java::compiler::emit) fn code_type_annotations<'s>(
        &self,
        site: CodeTypeUse<'s>,
        dimensions: impl Iterator<Item = &'s [Annotation]> + Clone,
        varargs: Option<&'s Varargs>,
        type_scope: TypeScope<'_>,
        local_constant: &LocalConstant<'_>,
    ) -> Result<TypeAnnotations> {
        let mut output = TypeAnnotations::default();
        let scope = self.scope_for(Target::TypeUse(if type_scope.static_context {
            STATIC
        } else {
            0
        }));
        let mut collector = self.type_collector(&mut output, scope, type_scope.parameters);
        collector.binder.local_constant = Some(local_constant);
        collector.resolved_class = site
            .ty
            .zip(site.resolved_class)
            .map(|(ty, class)| (ty.span, class));
        let mut prefix = Uses::default();
        if let Some((declaration, modifiers)) = site.declaration {
            let sources = modifiers.iter().filter_map(|modifier| match modifier {
                VariableModifier::Annotation(annotation) => Some(annotation),
                VariableModifier::Final(_) => None,
            });
            if sources.clone().next().is_some() {
                let type_site = site
                    .ty
                    .map(|ty| collector.prefix_admissible(ty))
                    .transpose()?;
                let (declared, annotations) =
                    collector
                        .binder
                        .partition(sources, declaration, type_site, scope)?;
                // Local declaration annotations have no classfile representation.
                declared.pack(&collector.binder, declaration, scope)?;
                prefix = annotations;
            }
        }
        if let Some(ty) = site.ty {
            collector.walk_dimensions(ty, dimensions, varargs, prefix, site.target)?;
        }
        Ok(output)
    }

    pub(in crate::java::compiler::emit) fn class_type_annotations(
        &self,
        superclass: Option<&Type>,
        interfaces: &[Type],
        parameters: &[TypeParameter],
    ) -> Result<TypeAnnotations> {
        let mut result = TypeAnnotations::default();
        let mut collector = self.type_collector(&mut result, self.scope_for(Target::Type), &[]);
        if let Some(superclass) = superclass {
            collector.walk(
                superclass,
                &[],
                None,
                Uses::default(),
                TypeAnnotationTarget::Supertype(u16::MAX),
            )?;
        }
        for (index, interface) in interfaces.iter().enumerate() {
            collector.walk(
                interface,
                &[],
                None,
                Uses::default(),
                TypeAnnotationTarget::Supertype(u16::try_from(index)?),
            )?;
        }
        collector.type_parameters(parameters, false)?;
        Ok(result)
    }

    pub(in crate::java::compiler::emit) fn field_annotations(
        &self,
        sources: &[Modifier],
        ty: &Type,
        dimensions: &[ArrayDimension],
        access: u16,
    ) -> Result<MemberAnnotations> {
        let target = Target::Field(access);
        let mut result = MemberAnnotations::default();
        let mut collector = self.type_collector(&mut result.type_uses, self.scope_for(target), &[]);
        let prefix = modifier_annotations(sources);
        let admissible = prefix.clone().next().is_none() || collector.prefix_admissible(ty)?;
        let (declaration, prefix) = self.partition_annotations(prefix, target, Some(admissible))?;
        result.declaration = declaration;
        collector.walk(ty, dimensions, None, prefix, TypeAnnotationTarget::Field)?;
        Ok(result)
    }

    pub(in crate::java::compiler::emit) fn enum_constant_annotations(
        &self,
        sources: &[Annotation],
    ) -> Result<MemberAnnotations> {
        let target = Target::Field(STATIC);
        let (declaration, prefix) = self.partition_annotations(sources, target, Some(true))?;
        let mut result = MemberAnnotations {
            declaration,
            ..MemberAnnotations::default()
        };
        let mut collector = self.type_collector(&mut result.type_uses, self.scope_for(target), &[]);
        collector.position(
            prefix,
            [],
            Target::TypeUse(STATIC),
            TypeAnnotationTarget::Field,
        )?;
        Ok(result)
    }

    pub(in crate::java::compiler::emit) fn record_component_annotations(
        &self,
        component: &RecordComponent,
        implicit_accessor: bool,
    ) -> Result<RecordAnnotations> {
        let target = Target::RecordHeader;
        let scope = self.scope_for(target);
        let mut ty = TypeAnnotations::default();
        let mut collector = self.type_collector(&mut ty, scope, &[]);
        let sources = collector.bind(&component.annotations, target)?;
        let mut prefix = Uses::default();
        let mut declarations = [
            (Target::RecordComponent, Declarations::default()),
            (Target::Field(0), Declarations::default()),
            (Target::Method(0), Declarations::default()),
            (Target::Parameter(0), Declarations::default()),
        ];
        for (class, annotation) in sources.pack(&collector.binder, target, scope)? {
            let binder = &collector.binder;
            ensure!(
                !implicit_accessor || annotation.descriptor != "Ljava/lang/SafeVarargs;",
                "@SafeVarargs cannot annotate a generated record accessor"
            );
            let policy = retention(binder.metadata(class)?);
            for (site, output) in &mut declarations {
                if binder.allows_target(class, *site)? {
                    match policy {
                        Retention::Runtime => output.visible.push(annotation.clone()),
                        Retention::Class => output.invisible.push(annotation.clone()),
                        Retention::Source => {}
                    }
                }
            }
            if binder.allows_target(class, Target::TypeUse(0))? {
                ensure!(
                    collector.prefix_admissible(&component.ty)?,
                    "cannot annotate a record component type qualifier"
                );
                prefix.push(class, annotation);
            }
        }
        collector.walk(
            &component.ty,
            &[],
            component.varargs.as_ref(),
            prefix,
            TypeAnnotationTarget::Field,
        )?;
        let [(_, component), (_, field), (_, accessor), (_, parameter)] = declarations;
        Ok(RecordAnnotations {
            component,
            field,
            accessor,
            parameter,
            ty,
        })
    }

    pub(in crate::java::compiler::emit) fn callable_annotations(
        &self,
        member: &Member,
        parameters: &[Parameter],
        access: u16,
    ) -> Result<MemberAnnotations> {
        let (target, type_parameters, receiver, thrown) = match &member.kind {
            MemberKind::Method(method) => (
                Target::Method(access),
                method.type_parameters.as_slice(),
                method.parameters.receiver.as_ref(),
                method.throws.as_slice(),
            ),
            MemberKind::Constructor(constructor) => (
                Target::Constructor(access),
                constructor.type_parameters.as_slice(),
                constructor
                    .parameters
                    .as_ref()
                    .and_then(|list| list.receiver.as_ref()),
                constructor.throws.as_slice(),
            ),
            _ => unreachable!("expected a method or constructor"),
        };
        let scope = self.scope_for(target);
        let mut result = MemberAnnotations::default();
        let mut collector = self.type_collector(&mut result.type_uses, scope, type_parameters);
        let prefix = modifier_annotations(&member.modifiers);
        if let MemberKind::Method(method) = &member.kind {
            match &method.result {
                MethodResult::Type(ty) => {
                    let admissible =
                        prefix.clone().next().is_none() || collector.prefix_admissible(ty)?;
                    let (declaration, prefix) =
                        self.partition_annotations(prefix, target, Some(admissible))?;
                    result.declaration = declaration;
                    collector.walk(
                        ty,
                        &method.dimensions,
                        None,
                        prefix,
                        TypeAnnotationTarget::Return,
                    )?;
                }
                MethodResult::Void { annotations, .. } => {
                    result.declaration = self.annotations(prefix.chain(annotations), target)?;
                }
            }
        } else {
            let (declaration, prefix) = self.partition_annotations(prefix, target, Some(true))?;
            result.declaration = declaration;
            if !prefix.is_empty() {
                collector.path.resize(
                    self.nesting_depth(Class::Source(self.owner)),
                    AnnotationPath::Inner,
                );
                collector.position(
                    prefix,
                    [],
                    Target::TypeUse(access),
                    TypeAnnotationTarget::Return,
                )?;
                collector.path.clear();
            }
        }
        if let Some(receiver) = receiver {
            self.validate_receiver(
                receiver,
                matches!(target, Target::Constructor(_)),
                access,
                type_parameters,
            )?;
            let prefix = collector.bind(&receiver.annotations, Target::TypeUse(access))?;
            ensure!(
                prefix.is_empty() || collector.prefix_admissible(&receiver.ty)?,
                "cannot annotate the receiver type qualifier"
            );
            collector.walk(
                &receiver.ty,
                &[],
                None,
                prefix,
                TypeAnnotationTarget::Receiver,
            )?;
        }
        for (index, parameter) in parameters.iter().enumerate() {
            let finals = parameter
                .modifiers
                .iter()
                .filter(|modifier| matches!(modifier, VariableModifier::Final(_)))
                .count();
            ensure!(
                finals <= 1,
                "duplicate final modifier on parameter {}",
                parameter.name.text
            );
            let parameter_scope = self.scope_for(Target::Parameter(access));
            let prefix = parameter
                .modifiers
                .iter()
                .filter_map(|modifier| match modifier {
                    VariableModifier::Annotation(annotation) => Some(annotation),
                    VariableModifier::Final(_) => None,
                });
            let admissible =
                prefix.clone().next().is_none() || collector.prefix_admissible(&parameter.ty)?;
            let (declaration, prefix) =
                self.partition_annotations(prefix, Target::Parameter(access), Some(admissible))?;
            result.parameters.push(declaration);
            collector.scope = parameter_scope;
            // The index describes the declared parameter, excluding hidden slots.
            collector.walk(
                &parameter.ty,
                &parameter.dimensions,
                parameter.varargs.as_ref(),
                prefix,
                TypeAnnotationTarget::Parameter(u8::try_from(index)?),
            )?;
            collector.scope = scope;
        }
        for (index, ty) in thrown.iter().enumerate() {
            collector.walk(
                ty,
                &[],
                None,
                Uses::default(),
                TypeAnnotationTarget::Throws(u16::try_from(index)?),
            )?;
        }
        collector.type_parameters(type_parameters, true)?;
        Ok(result)
    }

    fn validate_receiver(
        &self,
        receiver: &ReceiverParameter,
        constructor: bool,
        access: u16,
        parameters: &[TypeParameter],
    ) -> Result<()> {
        let owner = Class::Source(self.owner);
        let expected = if constructor {
            let Some(Class::Source(outer)) = self.resolver.constructor_outer(owner) else {
                bail!("only an inner class constructor can declare a receiver parameter");
            };
            let binary = self.resolver.binary_name(Class::Source(outer));
            let name = binary.rsplit(['.', '$']).next().unwrap();
            ensure!(
                receiver
                    .qualifier
                    .as_ref()
                    .is_some_and(|name_ref| name_ref.text == name),
                "invalid enclosing receiver name"
            );
            outer
        } else {
            ensure!(
                access & STATIC == 0 && receiver.qualifier.is_none(),
                "invalid method receiver"
            );
            self.owner
        };
        let actual = self.resolver.scoped_source_type(
            self.source,
            self.owner,
            &receiver.ty,
            0,
            parameters,
            false,
        )?;
        let mut declared = self.resolver.source_class_type(expected);
        if let TypeKind::Named(segments) = &receiver.ty.kind {
            // A simple Inner<U> has an implicit enclosing instance. For an
            // explicit Outer<T>.Inner<U>, check every written owner argument
            // against its declaration, including intermediate inner classes.
            let first = segments.iter().position(|part| !part.arguments.is_empty());
            let mut class = Class::Source(expected);
            let mut slot = &mut declared;
            for (index, part) in segments.iter().enumerate().rev().skip(1) {
                let Some(Class::Source(outer)) = self.resolver.constructor_outer(class) else {
                    break;
                };
                class = Class::Source(outer);
                ensure!(
                    part.arguments.len() == self.resolver.class_type_parameter_count(class),
                    "receiver must include the enclosing type arguments"
                );
                if first.is_some_and(|first| first <= index) {
                    let crate::java::compiler::signature::Type::Class { owner, .. } = slot else {
                        unreachable!()
                    };
                    slot = owner.insert(Box::new(self.resolver.source_class_type(outer)));
                }
            }
        }
        ensure!(
            actual == declared,
            "receiver type must be the declaring or enclosing type"
        );
        Ok(())
    }

    fn type_collector<'a>(
        &'a self,
        output: &'a mut TypeAnnotations,
        scope: Scope,
        parameters: &'a [TypeParameter],
    ) -> Collector<'a, 'tree> {
        Collector {
            binder: self.annotation_binder(),
            owner: self.owner,
            output,
            scope,
            parameters,
            resolved_class: None,
            path: Vec::new(),
        }
    }

    fn nesting_depth(&self, class: Class) -> usize {
        nesting_depth(self.resolver, class)
    }
}

fn modifier_annotations(modifiers: &[Modifier]) -> impl Iterator<Item = &Annotation> + Clone {
    modifiers.iter().filter_map(|modifier| match modifier {
        Modifier::Annotation(annotation) => Some(annotation),
        _ => None,
    })
}

struct Collector<'a, 'tree> {
    binder: Binder<'a, 'tree>,
    owner: crate::java::compiler::enter::TypeId,
    output: &'a mut TypeAnnotations,
    scope: Scope,
    parameters: &'a [TypeParameter],
    resolved_class: Option<(crate::java::compiler::Span, Class)>,
    path: Vec<AnnotationPath>,
}

impl Collector<'_, '_> {
    fn prefix_admissible(&self, ty: &Type) -> Result<bool> {
        Ok(match &ty.kind {
            TypeKind::Primitive { .. } => true,
            TypeKind::Named(segments) => segments.len() <= self.depth(ty)? + 1,
        })
    }

    fn depth(&self, ty: &Type) -> Result<usize> {
        if let Some((span, class)) = self.resolved_class
            && span == ty.span
        {
            return Ok(nesting_depth(self.binder.resolver, class));
        }
        if matches!(&ty.kind, TypeKind::Named(segments) if matches!(segments.as_slice(), [segment]
            if self.parameters.iter().any(|parameter| parameter.name.text == segment.name.text)))
        {
            return Ok(0);
        }
        let resolver = self.binder.resolver;
        match resolver.resolve_type_base(self.binder.source, Some(self.owner), ty) {
            Ok(ResolvedType::Class(class)) => Ok(nesting_depth(resolver, class)),
            Ok(
                ResolvedType::Primitive(_)
                | ResolvedType::TypeParameter { .. }
                | ResolvedType::EnclosingParameter { .. },
            ) => Ok(0),
            Err(error) => bail!("cannot resolve annotated type at {:?}: {error:?}", ty.span),
        }
    }

    fn type_parameters(&mut self, parameters: &[TypeParameter], method: bool) -> Result<()> {
        for (index, parameter) in parameters.iter().enumerate() {
            let bounds_have_annotations = parameter.bounds.iter().any(has_annotations);
            if parameter.annotations.is_empty() && !bounds_have_annotations {
                continue;
            }
            let index = u8::try_from(index)?;
            self.position(
                Uses::default(),
                &parameter.annotations,
                Target::TypeParameter(self.access()),
                TypeAnnotationTarget::TypeParameter { method, index },
            )?;
            let first_interface =
                if let Some(first) = parameter.bounds.first().filter(|_| bounds_have_annotations) {
                    self.binder
                        .resolver
                        .scoped_source_type(
                            self.binder.source,
                            self.owner,
                            first,
                            0,
                            self.parameters,
                            self.scope.static_context,
                        )?
                        .descriptor()
                        .and_then(|descriptor| {
                            let name = descriptor.strip_prefix('L')?.strip_suffix(';')?;
                            self.binder
                                .resolver
                                .class_from_descriptor(self.binder.source, name)
                        })
                        .is_some_and(|class| self.binder.resolver.is_interface_class(class))
                } else {
                    false
                };
            for (bound_index, bound) in parameter.bounds.iter().enumerate() {
                if !has_annotations(bound) {
                    continue;
                }
                let bound_index = u8::try_from(bound_index + usize::from(first_interface))?;
                self.walk(
                    bound,
                    &[],
                    None,
                    Uses::default(),
                    TypeAnnotationTarget::Bound {
                        method,
                        parameter: index,
                        index: bound_index,
                    },
                )?;
            }
        }
        Ok(())
    }

    fn walk(
        &mut self,
        ty: &Type,
        trailing: &[ArrayDimension],
        varargs: Option<&Varargs>,
        prefix: Uses,
        target: TypeAnnotationTarget,
    ) -> Result<()> {
        self.walk_dimensions(
            ty,
            trailing.iter().map(|dim| dim.annotations.as_slice()),
            varargs,
            prefix,
            target,
        )
    }

    fn walk_dimensions<'a>(
        &mut self,
        ty: &'a Type,
        trailing: impl Iterator<Item = &'a [Annotation]> + Clone,
        varargs: Option<&'a Varargs>,
        prefix: Uses,
        target: TypeAnnotationTarget,
    ) -> Result<()> {
        if prefix.is_empty()
            && trailing.clone().all(<[Annotation]>::is_empty)
            && varargs.is_none_or(|varargs| varargs.annotations.is_empty())
            && !has_annotations(ty)
        {
            return Ok(());
        }
        let start = self.path.len();
        let site = Target::TypeUse(self.access());
        for annotations in trailing
            .chain(ty.dimensions.iter().map(|dim| dim.annotations.as_slice()))
            .chain(varargs.into_iter().map(|arg| arg.annotations.as_slice()))
        {
            self.position(Uses::default(), annotations, site, target.clone())?;
            self.path.push(AnnotationPath::Array);
        }
        match &ty.kind {
            TypeKind::Primitive { annotations, .. } => {
                self.position(prefix, annotations, site, target)?
            }
            TypeKind::Named(segments) => {
                let depth = self.depth(ty)?;
                let first = segments.len().saturating_sub(depth + 1);
                ensure!(
                    segments[..first]
                        .iter()
                        .all(|segment| segment.annotations.is_empty()),
                    "cannot annotate a package or static type qualifier"
                );
                let base = self.path.len();
                let mut prefix = prefix;
                for (index, segment) in segments.iter().enumerate().skip(first) {
                    self.path.truncate(base);
                    let depth = depth + index + 1 - segments.len();
                    self.path.resize(base + depth, AnnotationPath::Inner);
                    for (argument, ty) in segment.arguments.iter().enumerate() {
                        if !argument_has_annotations(ty) {
                            continue;
                        }
                        self.path
                            .push(AnnotationPath::Argument(u8::try_from(argument)?));
                        match ty {
                            TypeArgument::Reference(ty) => {
                                self.walk(ty, &[], None, Uses::default(), target.clone())?
                            }
                            TypeArgument::Wildcard {
                                annotations, bound, ..
                            } => {
                                self.position(Uses::default(), annotations, site, target.clone())?;
                                if let Some(
                                    WildcardBound::Extends(bound) | WildcardBound::Super(bound),
                                ) = bound
                                {
                                    self.path.push(AnnotationPath::Wildcard);
                                    self.walk(bound, &[], None, Uses::default(), target.clone())?;
                                    self.path.pop();
                                }
                            }
                        }
                        self.path.pop();
                    }
                    self.position(
                        std::mem::take(&mut prefix),
                        &segment.annotations,
                        site,
                        target.clone(),
                    )?;
                }
            }
        }
        self.path.truncate(start);
        Ok(())
    }

    fn access(&self) -> u16 {
        if self.scope.static_context { STATIC } else { 0 }
    }

    fn bind(&self, sources: &[Annotation], site: Target) -> Result<Uses> {
        let mut uses = Uses::default();
        self.append(&mut uses, sources, site)?;
        Ok(uses)
    }

    fn append(&self, uses: &mut Uses, sources: &[Annotation], site: Target) -> Result<()> {
        for source in sources {
            let (annotation, class) = self
                .binder
                .bind(source, self.scope)
                .with_context(|| format!("annotation at {:?}", source.span))?;
            self.binder.check_target(class, site)?;
            uses.push(class, annotation);
        }
        Ok(())
    }

    fn position(
        &mut self,
        mut uses: Uses,
        sources: impl AsRef<[Annotation]>,
        site: Target,
        target: TypeAnnotationTarget,
    ) -> Result<()> {
        self.append(&mut uses, sources.as_ref(), site)?;
        for (class, value) in uses.pack(&self.binder, site, self.scope)? {
            let destination = match retention(self.binder.metadata(class)?) {
                Retention::Runtime => &mut self.output.visible,
                Retention::Class => &mut self.output.invisible,
                Retention::Source => continue,
            };
            destination.push(TypeAnnotation {
                target: target.clone(),
                path: self.path.clone(),
                value,
            });
        }
        Ok(())
    }
}

fn nesting_depth(
    resolver: &crate::java::compiler::resolve::Resolver<'_, '_>,
    mut class: Class,
) -> usize {
    let mut depth = 0;
    while resolver.access(class) & STATIC == 0
        && !resolver.is_interface_class(class)
        && !resolver.is_enum_class(class)
        && let Some(owner) = resolver.enclosing(class)
    {
        depth += 1;
        class = owner;
    }
    depth
}

pub(in crate::java::compiler::emit) fn has_annotations(ty: &Type) -> bool {
    ty.dimensions.iter().any(|dim| !dim.annotations.is_empty())
        || match &ty.kind {
            TypeKind::Primitive { annotations, .. } => !annotations.is_empty(),
            TypeKind::Named(segments) => segments.iter().any(|segment| {
                !segment.annotations.is_empty()
                    || segment.arguments.iter().any(argument_has_annotations)
            }),
        }
}

fn argument_has_annotations(argument: &TypeArgument) -> bool {
    match argument {
        TypeArgument::Reference(ty) => has_annotations(ty),
        TypeArgument::Wildcard {
            annotations, bound, ..
        } => {
            !annotations.is_empty()
                || bound.as_ref().is_some_and(|bound| match bound {
                    WildcardBound::Extends(ty) | WildcardBound::Super(ty) => has_annotations(ty),
                })
        }
    }
}
