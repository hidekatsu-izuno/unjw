use std::{cell::Cell, collections::HashSet};

use crate::java::classfile::{ENUM, FINAL, PRIVATE, PUBLIC, STATIC, TRANSIENT, VOLATILE};

use super::{
    Class, DescriptorError, FieldQualifier, OnDemand, ResolvedType, Resolver, TypeId, TypeOrigin,
    hierarchy::can_inherit, modifiers, syntax,
};
use crate::java::compiler::constants::{Constant, Evaluator};
use syntax::{
    Type, TypeDeclarationKind,
    expression::{ExprId, ExprKind, Expression},
    members::{FieldDeclarator, Member, MemberKind},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FieldId {
    pub declaring_class: Class,
    position: usize,
}

impl FieldId {
    pub(in crate::java::compiler) fn source(owner: TypeId, position: usize) -> Self {
        Self {
            declaring_class: Class::Source(owner),
            position,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct FieldBinding {
    pub field: FieldId,
    /// The symbolic owner for a JVM `Fieldref` when the access emits one.
    pub qualifying_class: Class,
    pub name: String,
    pub descriptor: String,
    pub access: u16,
}

impl FieldBinding {
    pub(in crate::java::compiler) fn is_forward_reference(
        &self,
        owner: TypeId,
        static_context: bool,
        position: usize,
    ) -> bool {
        self.field.declaring_class == Class::Source(owner)
            && (self.access & STATIC != 0) == static_context
            && self.field.position >= position
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldLookupError {
    Missing,
    Ambiguous(FieldId, FieldId),
    Inaccessible(FieldId),
    InaccessibleQualifier(Class),
    NonStatic(FieldId),
    NoEnclosingInstance,
    NoSuperclass,
    InterfaceSuperField,
    Descriptor(DescriptorError),
}

#[derive(Clone, Copy)]
struct Declaration<'a> {
    id: FieldId,
    access: u16,
    ty: FieldType<'a>,
}

#[derive(Clone, Copy)]
enum FieldType<'a> {
    Binary(&'a str),
    Source(&'a Type, usize),
    EnumConstant,
}

struct ConstantRequest {
    field: FieldId,
    access: u16,
    descriptor: String,
}

fn qualifier_names<'expr>(
    mut id: ExprId,
    expression: impl Fn(ExprId) -> &'expr Expression,
) -> Option<Vec<&'expr str>> {
    let mut names = Vec::new();
    while let ExprKind::Select { receiver, field } = &expression(id).kind {
        names.push(field.text.as_str());
        id = *receiver;
    }
    let ExprKind::Name(root) = &expression(id).kind else {
        return None;
    };
    names.push(root.text.as_str());
    names.reverse();
    Some(names)
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn field_constant(
        &self,
        field: FieldId,
        access: u16,
        descriptor: &str,
    ) -> Option<Constant> {
        if let Some(value) = self.known_field_constant(field, access, descriptor) {
            return value;
        }
        let mut pending = vec![ConstantRequest {
            field,
            access,
            descriptor: descriptor.into(),
        }];
        let mut active = HashSet::from([field]);
        while let Some(request) = pending.last() {
            let next = Cell::new(None);
            let value = self.evaluate_field(request, |binding| {
                if let Some(value) =
                    self.known_field_constant(binding.field, binding.access, &binding.descriptor)
                {
                    return value;
                }
                if !active.contains(&binding.field) {
                    next.set(Some(ConstantRequest {
                        field: binding.field,
                        access: binding.access,
                        descriptor: binding.descriptor,
                    }));
                }
                None
            });
            if let Some(dependency) = next.into_inner() {
                // Resolve dependencies on an explicit stack to handle long
                // chains. Re-entering an active field is a nonconstant cycle.
                active.insert(dependency.field);
                pending.push(dependency);
            } else {
                let resolved = request.field;
                self.field_constants.borrow_mut().insert(resolved, value);
                active.remove(&resolved);
                pending.pop();
            }
        }
        self.field_constants.borrow().get(&field).cloned().flatten()
    }

    fn known_field_constant(
        &self,
        field: FieldId,
        access: u16,
        descriptor: &str,
    ) -> Option<Option<Constant>> {
        if access & FINAL == 0 || !Constant::valid_descriptor(descriptor) {
            return Some(None);
        }
        if let Class::Binary(id) = field.declaring_class {
            return Some(
                self.classpath.ty(id).fields[field.position]
                    .constant
                    .clone(),
            );
        }
        self.field_constants.borrow().get(&field).cloned()
    }

    fn evaluate_field(
        &self,
        request: &ConstantRequest,
        value_of: impl Fn(FieldBinding) -> Option<Constant>,
    ) -> Option<Constant> {
        let Class::Source(owner) = request.field.declaring_class else {
            return None;
        };
        let initializer = self.source_field(request.field)?.initializer.as_ref()?;
        let source = self.declarations.ty(owner).source;
        let is_static = request.access & STATIC != 0;
        let expression = |id| initializer.get(id);
        let reference = |kind: &ExprKind| {
            let binding =
                self.constant_field_reference(owner, is_static, kind, expression, |_| false)?;
            if matches!(kind, ExprKind::Name(_))
                && binding.is_forward_reference(owner, is_static, request.field.position)
            {
                return None;
            }
            value_of(binding)
        };
        Evaluator {
            expression,
            reference,
            descriptor: |ty: &Type| {
                self.descriptor_with_dimensions(source, Some(owner), ty, 0)
                    .ok()
            },
            release: self.declarations.release(),
        }
        .evaluate(initializer.root)
        .and_then(|value| value.assigned_to(&request.descriptor))
    }

    pub(in crate::java::compiler) fn constant_field_reference<'expr>(
        &self,
        owner: TypeId,
        static_context: bool,
        kind: &ExprKind,
        expression: impl Fn(ExprId) -> &'expr Expression,
        is_local: impl Fn(&str) -> bool,
    ) -> Option<FieldBinding> {
        let (qualifier, name) = match kind {
            ExprKind::Name(name) => (FieldQualifier::Simple { static_context }, name),
            ExprKind::Select { receiver, field } => (
                FieldQualifier::Type(self.field_type_qualifier(
                    owner,
                    static_context,
                    *receiver,
                    expression,
                    is_local,
                )?),
                field,
            ),
            _ => return None,
        };
        self.resolve_field(owner, qualifier, &name.text).ok()
    }

    pub(in crate::java::compiler) fn annotation_field_reference<'expr>(
        &self,
        source: usize,
        enclosing: Option<TypeId>,
        static_context: bool,
        kind: &ExprKind,
        expression: impl Fn(ExprId) -> &'expr Expression,
    ) -> Option<FieldBinding> {
        if let Some(enclosing) = enclosing {
            return self.constant_field_reference(
                enclosing,
                static_context,
                kind,
                expression,
                |_| false,
            );
        }
        match kind {
            ExprKind::Name(name) => {
                let (qualifier, declaration) =
                    self.imported_simple_field(source, &name.text).ok()??;
                self.bind_field(qualifier, declaration, &name.text).ok()
            }
            ExprKind::Select { receiver, field } => {
                let position = expression(*receiver).span.start;
                let names = qualifier_names(*receiver, expression)?;
                if !matches!(self.imported_simple_field(source, names[0]), Ok(None)) {
                    return None;
                }
                let qualifier = self.field_qualifier_type(source, None, &names, position)?;
                let declaration = single(
                    self.find_fields(qualifier, &field.text, source, None, None, false)
                        .ok()?,
                )
                .ok()?;
                if declaration.access & STATIC == 0 {
                    return None;
                }
                self.bind_field(qualifier, declaration, &field.text).ok()
            }
            _ => None,
        }
    }

    pub(in crate::java::compiler) fn field_type_qualifier<'expr>(
        &self,
        owner: TypeId,
        static_context: bool,
        id: ExprId,
        expression: impl Fn(ExprId) -> &'expr Expression,
        is_local: impl Fn(&str) -> bool,
    ) -> Option<Class> {
        let position = expression(id).span.start;
        let names = qualifier_names(id, expression)?;
        let root = names[0];
        if is_local(root)
            || !matches!(
                self.resolve_field(owner, FieldQualifier::Simple { static_context }, root),
                Err(FieldLookupError::Missing)
            )
        {
            return None;
        }
        let source = self.declarations.ty(owner).source;
        self.field_qualifier_type(source, Some(owner), &names, position)
    }

    fn field_qualifier_type(
        &self,
        source: usize,
        owner: Option<TypeId>,
        names: &[&str],
        position: usize,
    ) -> Option<Class> {
        let mut class = None;
        for end in 1..=names.len() {
            if let Some(receiver) = class
                && !matches!(
                    self.find_fields(receiver, names[end - 1], source, owner, None, false),
                    Err(FieldLookupError::Missing)
                )
            {
                return None;
            }
            class = match self.resolve_at(source, owner, &names[..end], position) {
                Ok(ResolvedType::Class(resolved)) => Some(resolved),
                _ => None,
            };
        }
        class
    }

    fn source_field(&self, field: FieldId) -> Option<&FieldDeclarator> {
        let Class::Source(owner) = field.declaring_class else {
            return None;
        };
        let members: &[Member] = match self.declarations.ty(owner).origin {
            TypeOrigin::Explicit(tree) => &tree.body.members.as_ref()?.declarations,
            TypeOrigin::Implicit { members, .. } => members,
        };
        members
            .iter()
            .filter_map(|member| match &member.kind {
                MemberKind::Field(field) => Some(&field.declarators),
                _ => None,
            })
            .flatten()
            .find(|declarator| declarator.name.span.start == field.position)
    }

    pub(in crate::java::compiler) fn field_generic_type(
        &self,
        field: FieldId,
        name: &str,
    ) -> anyhow::Result<Option<crate::java::compiler::signature::Type>> {
        match field.declaring_class {
            Class::Binary(id) => Ok(self.classpath.ty(id).fields[field.position]
                .signature
                .clone()),
            Class::Source(id) => {
                let declaration = self
                    .declared_fields(field.declaring_class, name)
                    .into_iter()
                    .find(|declaration| declaration.id == field);
                if let Some(Declaration {
                    ty: FieldType::Source(ty, dimensions),
                    ..
                }) = declaration
                {
                    let source = self.declarations.ty(id).source;
                    self.generic_source_type(source, id, ty, dimensions)
                        .map(Some)
                } else {
                    Ok(None)
                }
            }
        }
    }

    /// Bind a field after classifying its qualifier. For a simple name, the
    /// caller first rules out a local variable or parameter with that name.
    pub fn resolve_field(
        &self,
        context: TypeId,
        qualifier: FieldQualifier,
        name: &str,
    ) -> Result<FieldBinding, FieldLookupError> {
        let source = self.declarations.ty(context).source;
        let (qualifying_class, declaration) = match qualifier {
            FieldQualifier::Simple { static_context } => {
                self.simple_field(source, context, static_context, name)?
            }
            FieldQualifier::Type(class) | FieldQualifier::Expression(class) => {
                if !self.accessible(class, source, Some(context)) {
                    return Err(FieldLookupError::InaccessibleQualifier(class));
                }
                // Protected instance access depends on the qualifying type
                // even for Type.name. Static fields ignore it in find_fields.
                let receiver = Some(class);
                let declaration = single(self.find_fields(
                    class,
                    name,
                    source,
                    Some(context),
                    receiver,
                    false,
                )?)?;
                if matches!(qualifier, FieldQualifier::Type(_)) && declaration.access & STATIC == 0
                {
                    return Err(FieldLookupError::NonStatic(declaration.id));
                }
                (class, declaration)
            }
            FieldQualifier::Super(owner) => {
                if !self.has_enclosing_instance(context, owner) {
                    return Err(FieldLookupError::NoEnclosingInstance);
                }
                let superclass = self
                    .direct_supertypes(Class::Source(owner))
                    .into_iter()
                    .find(|&class| !self.is_interface_class(class))
                    .ok_or(FieldLookupError::NoSuperclass)?;
                let declaration = single(self.find_fields(
                    superclass,
                    name,
                    source,
                    Some(context),
                    None,
                    false,
                )?)?;
                (superclass, declaration)
            }
            FieldQualifier::InterfaceSuper(_) => return Err(FieldLookupError::InterfaceSuperField),
        };
        self.bind_field(qualifying_class, declaration, name)
    }

    pub(in crate::java::compiler) fn resolve_intersection_field(
        &self,
        context: TypeId,
        bounds: &[crate::java::compiler::signature::Type],
        name: &str,
    ) -> Result<FieldBinding, FieldLookupError> {
        use crate::java::compiler::signature::Type;

        let source = self.declarations.ty(context).source;
        let mut selected: Option<FieldBinding> = None;
        for bound in bounds {
            let Type::Class { name: class, .. } = bound else {
                continue;
            };
            let Some(class) = self.class_from_descriptor(source, class) else {
                continue;
            };
            let candidate =
                match self.resolve_field(context, FieldQualifier::Expression(class), name) {
                    Ok(candidate) if candidate.access & PRIVATE == 0 => candidate,
                    Ok(_) | Err(FieldLookupError::Missing | FieldLookupError::Inaccessible(_)) => {
                        continue;
                    }
                    Err(error) => return Err(error),
                };
            if let Some(existing) = &selected {
                if candidate.field == existing.field
                    || self.is_subclass(
                        existing.field.declaring_class,
                        candidate.field.declaring_class,
                    )
                {
                    continue;
                }
                if !self.is_subclass(
                    candidate.field.declaring_class,
                    existing.field.declaring_class,
                ) {
                    return Err(FieldLookupError::Ambiguous(existing.field, candidate.field));
                }
            }
            selected = Some(candidate);
        }
        selected.ok_or(FieldLookupError::Missing)
    }

    fn bind_field(
        &self,
        qualifying_class: Class,
        declaration: Declaration<'_>,
        name: &str,
    ) -> Result<FieldBinding, FieldLookupError> {
        let descriptor = match declaration.ty {
            FieldType::Binary(descriptor) => descriptor.to_owned(),
            FieldType::EnumConstant => self.class_descriptor(declaration.id.declaring_class, 0),
            FieldType::Source(ty, dimensions) => {
                let Class::Source(owner) = declaration.id.declaring_class else {
                    unreachable!("source field in a binary type")
                };
                let source = self.declarations.ty(owner).source;
                self.descriptor_with_dimensions(source, Some(owner), ty, dimensions)
                    .map_err(FieldLookupError::Descriptor)?
            }
        };
        Ok(FieldBinding {
            field: declaration.id,
            qualifying_class,
            name: name.into(),
            descriptor,
            access: declaration.access,
        })
    }

    pub(super) fn has_importable_field(&self, qualifier: Class, source: usize, name: &str) -> bool {
        self.find_fields(qualifier, name, source, None, None, true)
            .is_ok()
    }

    pub(super) fn has_enclosing_instance(&self, context: TypeId, owner: TypeId) -> bool {
        let mut current = Some(Class::Source(context));
        while let Some(class) = current {
            if class == Class::Source(owner) {
                return true;
            }
            if self.blocks_enclosing_instance(class) {
                break;
            }
            current = self.enclosing(class);
        }
        false
    }

    fn simple_field(
        &self,
        source: usize,
        context: TypeId,
        mut static_context: bool,
        name: &str,
    ) -> Result<(Class, Declaration<'_>), FieldLookupError> {
        let mut enclosing = Some(Class::Source(context));
        let mut fallback = FieldLookupError::Missing;
        while let Some(class) = enclosing {
            match self.find_fields(class, name, source, Some(context), None, false) {
                Ok(candidates) => {
                    let declaration = single(candidates)?;
                    if static_context && declaration.access & STATIC == 0 {
                        return Err(FieldLookupError::NonStatic(declaration.id));
                    }
                    return Ok((class, declaration));
                }
                Err(error @ FieldLookupError::Inaccessible(_)) => fallback = error,
                Err(FieldLookupError::Missing) => {}
                Err(error) => return Err(error),
            }
            static_context |= self.blocks_enclosing_instance(class);
            enclosing = self.enclosing(class);
        }

        self.imported_simple_field(source, name)?.ok_or(fallback)
    }

    pub(in crate::java::compiler) fn declares_field(&self, class: Class, name: &str) -> bool {
        !self.declared_fields(class, name).is_empty()
    }

    pub(in crate::java::compiler) fn field_in_scope(
        &self,
        context: TypeId,
        class: Class,
        name: &str,
    ) -> bool {
        let source = self.declarations.ty(context).source;
        !matches!(
            self.find_fields(class, name, source, Some(context), None, false),
            Err(FieldLookupError::Missing | FieldLookupError::Inaccessible(_))
        )
    }

    fn imported_simple_field(
        &self,
        source: usize,
        name: &str,
    ) -> Result<Option<(Class, Declaration<'_>)>, FieldLookupError> {
        let scope = &self.imports[source];
        let named = scope
            .static_imports
            .get(name)
            .into_iter()
            .flatten()
            .map(|import| import.owner);
        if let Some(field) = self.imported_field(named, source, name)? {
            return Ok(Some(field));
        }
        let on_demand = scope.on_demand.iter().filter_map(|demand| match demand {
            OnDemand::Members {
                owner,
                static_only: true,
            } => Some(*owner),
            _ => None,
        });
        self.imported_field(on_demand, source, name)
    }

    fn imported_field(
        &self,
        qualifiers: impl Iterator<Item = Class>,
        source: usize,
        name: &str,
    ) -> Result<Option<(Class, Declaration<'_>)>, FieldLookupError> {
        let mut result: Option<(Class, Declaration<'_>)> = None;
        for qualifier in qualifiers {
            if let Ok(fields) = self.find_fields(qualifier, name, source, None, None, true) {
                for field in fields {
                    if let Some((_, previous)) = result {
                        if previous.id != field.id {
                            return Err(FieldLookupError::Ambiguous(previous.id, field.id));
                        }
                    } else {
                        result = Some((qualifier, field));
                    }
                }
            }
        }
        Ok(result)
    }

    fn find_fields(
        &self,
        qualifier: Class,
        name: &str,
        source: usize,
        context: Option<TypeId>,
        receiver: Option<Class>,
        static_only: bool,
    ) -> Result<Vec<Declaration<'_>>, FieldLookupError> {
        let mut accessible: Vec<Declaration<'_>> = Vec::new();
        let mut fallback = FieldLookupError::Missing;
        self.visit_named_members(
            qualifier,
            |class| self.declared_fields(class, name),
            |class, field, package_chain| {
                let is_static = field.access & STATIC != 0;
                if !static_only || is_static {
                    let receiver = receiver.filter(|_| !is_static);
                    if can_inherit(qualifier, class, field.access, package_chain)
                        && self.declaration_visible(class, field.access, source, context, receiver)
                    {
                        if !accessible.iter().any(|item| item.id == field.id) {
                            accessible.push(field);
                        }
                    } else {
                        fallback = FieldLookupError::Inaccessible(field.id);
                    }
                }
            },
        );
        if accessible.is_empty() {
            Err(fallback)
        } else {
            Ok(accessible)
        }
    }

    fn declared_fields(&self, class: Class, name: &str) -> Vec<Declaration<'_>> {
        let mut fields = Vec::new();
        match class {
            Class::Binary(id) => {
                for (position, field) in self
                    .classpath
                    .ty(id)
                    .fields
                    .iter()
                    .enumerate()
                    .filter(|(_, field)| field.name == name)
                {
                    fields.push(Declaration {
                        id: FieldId {
                            declaring_class: class,
                            position,
                        },
                        access: field.access,
                        ty: FieldType::Binary(&field.descriptor),
                    });
                }
            }
            Class::Source(id) => {
                let declarations = match self.declarations.ty(id).origin {
                    TypeOrigin::Explicit(tree) => {
                        if let TypeDeclarationKind::Record { components, .. } = &tree.kind {
                            for component in components
                                .iter()
                                .filter(|component| component.name.text == name)
                            {
                                fields.push(Declaration {
                                    id: FieldId {
                                        declaring_class: class,
                                        position: component.name.span.start,
                                    },
                                    access: PRIVATE | FINAL,
                                    ty: FieldType::Source(
                                        &component.ty,
                                        usize::from(component.varargs.is_some()),
                                    ),
                                });
                            }
                        }
                        let Some(body) = &tree.body.members else {
                            return fields;
                        };
                        for constant in body
                            .constants
                            .iter()
                            .filter(|constant| constant.name.text == name)
                        {
                            fields.push(Declaration {
                                id: FieldId {
                                    declaring_class: class,
                                    position: constant.name.span.start,
                                },
                                access: PUBLIC | STATIC | FINAL | ENUM,
                                ty: FieldType::EnumConstant,
                            });
                        }
                        &body.declarations[..]
                    }
                    TypeOrigin::Implicit { members, .. } => members,
                };
                let implicit = if self.is_interface(id) {
                    PUBLIC | STATIC | FINAL
                } else {
                    0
                };
                for member in declarations {
                    if let MemberKind::Field(field) = &member.kind {
                        let access = member.modifiers.iter().fold(
                            modifiers(&member.modifiers) | implicit,
                            |flags, modifier| {
                                use super::{Keyword, Modifier};
                                flags
                                    | match modifier {
                                        Modifier::Keyword(Keyword::Transient, _) => TRANSIENT,
                                        Modifier::Keyword(Keyword::Volatile, _) => VOLATILE,
                                        _ => 0,
                                    }
                            },
                        );
                        for declarator in field
                            .declarators
                            .iter()
                            .filter(|field| field.name.text == name)
                        {
                            fields.push(Declaration {
                                id: FieldId {
                                    declaring_class: class,
                                    position: declarator.name.span.start,
                                },
                                access,
                                ty: FieldType::Source(&field.ty, declarator.dimensions.len()),
                            });
                        }
                    }
                }
            }
        }
        fields
    }
}

fn single(fields: Vec<Declaration<'_>>) -> Result<Declaration<'_>, FieldLookupError> {
    match fields.as_slice() {
        [first, second, ..] => Err(FieldLookupError::Ambiguous(first.id, second.id)),
        [field] => Ok(*field),
        [] => Err(FieldLookupError::Missing),
    }
}

#[cfg(test)]
mod tests;
