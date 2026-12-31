use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail, ensure};

use super::{
    Class, ResolvedType, Resolver, TypeId, TypeOrigin,
    syntax::{self, TypeArgument, TypeDeclarationKind, TypeParameter, WildcardBound},
};
use crate::java::compiler::signature::{self, Argument, ClassSignature, Type};

const ITERABLE: &str = "java/lang/Iterable";

#[derive(Default)]
struct Projection {
    arguments: Vec<Argument>,
    enclosing: Option<Box<Type>>,
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn validate_intersection(
        &self,
        context: TypeId,
        bounds: &[Type],
    ) -> Result<()> {
        let source = self.declarations.ty(context).source;
        let mut roots = HashSet::new();
        let mut interfaces = HashMap::new();
        for (index, bound) in bounds.iter().enumerate() {
            let Type::Class {
                name, arguments, ..
            } = bound
            else {
                bail!(
                    "intersection casts require a class or interface as their first bound and interfaces thereafter"
                );
            };
            let class = self
                .class_from_descriptor(source, name)
                .with_context(|| format!("unknown intersection bound {name}"))?;
            ensure!(
                index == 0 || self.is_interface_class(class),
                "intersection bound {name} must be an interface"
            );
            ensure!(
                roots.insert(class),
                "duplicate erased intersection bound {name}"
            );
            let mut pending = vec![class];
            let mut visited = HashSet::new();
            while let Some(parent) = pending.pop() {
                if !visited.insert(parent) {
                    continue;
                }
                pending.extend(self.direct_supertypes(parent));
                if self.is_interface_class(parent) && self.class_type_parameter_count(parent) != 0 {
                    let projection = self
                        .project_arguments(class, arguments, parent)?
                        .context("cannot resolve intersection superinterface")?;
                    match interfaces.entry(parent) {
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            entry.insert(projection);
                        }
                        std::collections::hash_map::Entry::Occupied(entry) => {
                            ensure!(
                                entry.get() == &projection,
                                "intersection inherits incompatible parameterizations of {}",
                                self.binary_name(parent)
                            );
                        }
                    }
                }
            }
        }
        self.validate_intersection_methods(context, bounds)
    }

    // The JVM descriptor only retains the first bound. Preserve every
    // bound for member lookup, including its generic arguments.
    pub(in crate::java::compiler) fn declared_bounds(
        &self,
        owner: TypeId,
        parameters: &[TypeParameter],
        ty: Option<&Type>,
    ) -> Result<Vec<Type>> {
        let name = match ty {
            Some(Type::Intersection(bounds)) => return Ok(bounds.clone()),
            Some(Type::Variable(name)) => name,
            _ => return Ok(Vec::new()),
        };
        let declaration = self.declarations.ty(owner);
        let parameter = parameters.iter().find(|p| &p.name.text == name);
        let (parameter, scope) = if let Some(parameter) = parameter {
            (parameter, parameters)
        } else if let TypeOrigin::Explicit(tree) = declaration.origin
            && let Some(parameter) = tree.parameters.iter().find(|p| &p.name.text == name)
        {
            (parameter, &[][..])
        } else {
            return Ok(Vec::new());
        };
        parameter
            .bounds
            .iter()
            .map(|bound| self.scoped_source_type(declaration.source, owner, bound, 0, scope, false))
            .collect()
    }

    pub(in crate::java::compiler) fn intersection_widens(
        &self,
        source: usize,
        ty: Option<&Type>,
        target: &str,
    ) -> bool {
        let Some(Type::Intersection(bounds)) = ty else {
            return false;
        };
        target.starts_with(['L', '['])
            && bounds.iter().any(|bound| {
                bound.descriptor().is_some_and(|descriptor| {
                    self.assignment_conversion(source, &descriptor, target)
                        .is_some()
                })
            })
    }

    pub(in crate::java::compiler) fn intersection_member_bound<'a>(
        &self,
        source: usize,
        (receiver, ty): (Class, Option<&'a Type>),
        owner: Class,
    ) -> (Class, Option<&'a Type>) {
        let Some(Type::Intersection(bounds)) = ty else {
            return (receiver, ty);
        };
        bounds
            .iter()
            .find_map(|bound| {
                let Type::Class { name, .. } = bound else {
                    return None;
                };
                let class = self.class_from_descriptor(source, name)?;
                self.is_subclass(class, owner)
                    .then_some((class, Some(bound)))
            })
            .unwrap_or((receiver, None))
    }

    pub(in crate::java::compiler) fn generic_source_type(
        &self,
        source: usize,
        owner: TypeId,
        ty: &syntax::Type,
        trailing_dimensions: usize,
    ) -> Result<Type> {
        self.scoped_source_type(source, owner, ty, trailing_dimensions, &[], false)
    }

    pub(in crate::java::compiler) fn scoped_source_type(
        &self,
        source: usize,
        owner: TypeId,
        ty: &syntax::Type,
        trailing_dimensions: usize,
        parameters: &[TypeParameter],
        static_context: bool,
    ) -> Result<Type> {
        let method_variable = if let syntax::TypeKind::Named(segments) = &ty.kind
            && let [segment] = segments.as_slice()
            && self
                .declarations
                .local_type_at(owner, &segment.name.text, ty.span.start)
                .is_none()
        {
            parameters
                .iter()
                .find(|parameter| parameter.name.text == segment.name.text)
        } else {
            None
        };
        let mut base = if let Some(parameter) = method_variable {
            ensure!(
                matches!(&ty.kind, syntax::TypeKind::Named(segments) if segments[0].arguments.is_empty()),
                "type variables cannot have type arguments"
            );
            Type::Variable(parameter.name.text.clone())
        } else {
            self.source_base_type(source, owner, ty, parameters, static_context)?
        };
        let rank = ty.dimensions.len() + trailing_dimensions;
        ensure!(rank <= 255, "too many array dimensions");
        for _ in 0..rank {
            base = Type::Array(Box::new(base));
        }
        Ok(base)
    }

    fn source_base_type(
        &self,
        source: usize,
        owner: TypeId,
        ty: &syntax::Type,
        parameters: &[TypeParameter],
        static_context: bool,
    ) -> Result<Type> {
        let resolved = self
            .resolve_type_base(source, Some(owner), ty)
            .map_err(|error| anyhow::anyhow!("invalid type at {:?}: {error:?}", ty.span))?;
        Ok(match resolved {
            ResolvedType::Primitive(_) => {
                let descriptor = self
                    .erased_descriptor(source, Some(owner), ty)
                    .map_err(|error| anyhow::anyhow!("invalid primitive type: {error:?}"))?;
                Type::Primitive(char::from(*descriptor.as_bytes().last().unwrap()))
            }
            ResolvedType::TypeParameter { .. } | ResolvedType::EnclosingParameter { .. } => {
                ensure!(
                    !static_context,
                    "enclosing type variables are unavailable in a static context"
                );
                let syntax::TypeKind::Named(segments) = &ty.kind else {
                    unreachable!("a type parameter has a name");
                };
                ensure!(
                    segments.last().unwrap().arguments.is_empty(),
                    "type variables cannot have type arguments"
                );
                Type::Variable(segments.last().unwrap().name.text.clone())
            }
            ResolvedType::Class(class) => {
                let syntax::TypeKind::Named(segments) = &ty.kind else {
                    unreachable!("a class type has a name");
                };
                let segment = segments.last().context("missing class type")?;
                let mut result = self.named_class_type(
                    owner,
                    class,
                    &segment.arguments,
                    parameters,
                    static_context,
                )?;
                if segments.len() == 1
                    && let Some(outer) = self.constructor_outer(class)
                    && self.class_type_parameter_count(outer) != 0
                    && segment.arguments.len() == self.class_type_parameter_count(class)
                    && let Type::Class { owner: slot, .. } = &mut result
                {
                    *slot = self.inherited_enclosing_type(owner, outer, ty.span.start)?;
                }
                if let Some(first) = segments[..segments.len() - 1]
                    .iter()
                    .position(|p| !p.arguments.is_empty())
                {
                    let mut current = class;
                    let mut slot = &mut result;
                    for index in (first..segments.len() - 1).rev() {
                        let part = &segments[index];
                        ensure!(
                            self.class_type_parameter_count(current) == 0
                                || matches!(slot,Type::Class{arguments,..} if !arguments.is_empty()),
                            "missing member type arguments"
                        );
                        let Some(outer) = self.constructor_outer(current) else {
                            // javac treats Q<T>.@A M<U> as a type application
                            // over an annotated name. Attribute Q<T>, but a
                            // static M has no owner in its generic signature.
                            let selected = &segments[index + 1];
                            ensure!(
                                !selected.annotations.is_empty() && !selected.arguments.is_empty(),
                                "static member cannot have a parameterized enclosing type"
                            );
                            let qualifier = syntax::Type {
                                kind: syntax::TypeKind::Named(segments[..=index].to_vec()),
                                dimensions: Vec::new(),
                                span: ty.span,
                            };
                            self.source_base_type(
                                source,
                                owner,
                                &qualifier,
                                parameters,
                                static_context,
                            )?;
                            break;
                        };
                        current = outer;
                        let enclosing = self.named_class_type(
                            owner,
                            current,
                            &part.arguments,
                            parameters,
                            static_context,
                        )?;
                        let Type::Class { owner: outer, .. } = slot else {
                            unreachable!()
                        };
                        slot = outer.insert(Box::new(enclosing));
                    }
                }
                return Ok(result);
            }
        })
    }

    // In C extends A<String>, the inherited member type B denotes
    // A<String>.B. A nested static class in C can still name that type:
    // lookup follows lexical scopes, not the chain of enclosing instances.
    fn inherited_enclosing_type(
        &self,
        owner: TypeId,
        outer: Class,
        position: usize,
    ) -> Result<Option<Box<Type>>> {
        let mut scope = Some(owner);
        while let Some(id) = scope {
            let declaration = self.declarations.ty(id);
            scope = declaration.enclosing_type;
            let class = Class::Source(id);
            if class == outer {
                break;
            }
            // The class's inherited members are not in scope in its own
            // base clause. Projecting from there would re-enter that clause.
            if matches!(declaration.origin, TypeOrigin::Explicit(tree)
                if position < tree.body.span.start)
                || !self.is_subclass(class, outer)
            {
                continue;
            }
            let Type::Class { arguments, .. } = self.source_class_type(id) else {
                unreachable!()
            };
            if let Some(arguments) = self.project_arguments(class, &arguments, outer)?
                && !arguments.is_empty()
            {
                return Ok(Some(Box::new(Type::Class {
                    name: self.binary_name(outer).replace('.', "/"),
                    arguments,
                    owner: None,
                })));
            }
            break;
        }
        Ok(None)
    }

    pub(in crate::java::compiler) fn named_class_type(
        &self,
        owner: TypeId,
        class: Class,
        arguments: &[TypeArgument],
        parameters: &[TypeParameter],
        static_context: bool,
    ) -> Result<Type> {
        if !arguments.is_empty() {
            let arity = self.class_type_parameter_count(class);
            ensure!(
                arguments.len() == arity,
                "{} has {arity} type parameters",
                self.binary_name(class)
            );
        }
        let source = self.declarations.ty(owner).source;
        let convert =
            |ty| self.scoped_source_type(source, owner, ty, 0, parameters, static_context);
        let arguments = arguments
            .iter()
            .map(|argument| {
                Ok(match argument {
                    TypeArgument::Reference(ty) => Argument::Exact(convert(ty)?),
                    TypeArgument::Wildcard { bound, .. } => match bound {
                        Some(WildcardBound::Extends(ty)) => Argument::Extends(convert(ty)?),
                        Some(WildcardBound::Super(ty)) => Argument::Super(convert(ty)?),
                        None => Argument::Any,
                    },
                })
            })
            .collect::<Result<_>>()?;
        Ok(Type::Class {
            owner: None,
            name: self.binary_name(class).replace('.', "/"),
            arguments,
        })
    }

    pub(in crate::java::compiler) fn class_type_parameter_count(&self, class: Class) -> usize {
        match class {
            Class::Source(id) => match self.declarations.ty(id).origin {
                TypeOrigin::Explicit(tree) => tree.parameters.len(),
                TypeOrigin::Implicit { .. } => 0,
            },
            Class::Binary(id) => self
                .classpath
                .ty(id)
                .signature
                .as_ref()
                .map_or(0, |signature| signature.parameters.len()),
        }
    }

    pub(in crate::java::compiler) fn iterable_element(
        &self,
        source: usize,
        class_name: &str,
        ty: Option<&Type>,
    ) -> Result<Type> {
        let class = self
            .class_from_descriptor(source, class_name)
            .context("unknown loop source type")?;
        let iterable = self
            .class_from_descriptor(source, ITERABLE)
            .context("Iterable is unavailable")?;
        let (class, ty) = self.intersection_member_bound(source, (class, ty), iterable);
        let projection = match ty {
            Some(Type::Class { arguments, owner, .. }) => Projection {
                arguments: arguments.clone(),
                enclosing: owner.clone(),
            },
            _ => Projection::default(),
        };
        let arguments = self
            .project_class(class, projection, iterable)?
            .context("enhanced for requires an array or an Iterable")?
            .arguments;
        Ok(arguments
            .first()
            .map_or_else(|| Type::class("java/lang/Object"), Argument::upper))
    }

    pub(in crate::java::compiler) fn specialize_member_type(
        &self,
        receiver: Class,
        receiver_type: Option<&Type>,
        owner: Class,
        ty: Type,
    ) -> Result<Option<Type>> {
        if !ty.uses_type_variables() {
            return Ok(Some(ty));
        }
        let bindings = self.member_type_bindings(receiver, receiver_type, owner)?;
        let bindings: Vec<_> = bindings
            .iter()
            .map(|(name, argument)| (name.as_str(), argument))
            .collect();
        Ok(ty.substitute(&bindings))
    }

    // Reading a captured variable uses both its wildcard upper bound and
    // its declaration bounds. Do this before projecting to a supertype:
    // List.get alone cannot recover a narrower bound introduced by a subtype.
    pub(super) fn captured_result(
        &self,
        source: usize,
        receiver: Class,
        receiver_type: Option<&Type>,
        owner: Class,
        variable: &str,
    ) -> Result<Option<Type>> {
        let Some(Type::Class { arguments, .. }) = receiver_type else {
            return Ok(None);
        };
        if arguments
            .iter()
            .all(|arg| matches!(arg, Argument::Exact(_)))
        {
            return Ok(None);
        }
        let owned;
        let parameters = match receiver {
            Class::Source(id) => {
                let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
                    return Ok(None);
                };
                owned = self.source_type_parameters(id, &tree.parameters)?;
                owned.as_slice()
            }
            Class::Binary(id) => {
                let Some(signature) = &self.classpath.ty(id).signature else {
                    return Ok(None);
                };
                signature.parameters.as_slice()
            }
        };
        let bindings: Vec<_> = parameters
            .iter()
            .zip(arguments)
            .map(|(p, a)| (p.name.as_str(), a))
            .collect();
        let mut captured = arguments.clone();
        for (arg, parameter) in captured.iter_mut().zip(parameters) {
            if matches!(arg, Argument::Exact(_)) {
                continue;
            }
            let mut bounds = vec![arg.upper()];
            'bound: for bound in &parameter.bounds {
                let Some(bound) = bound.substitute(&bindings) else {
                    continue;
                };
                for old in &bounds {
                    if self.generic_bound(source, old, &bound)? {
                        continue 'bound;
                    }
                }
                for index in (0..bounds.len()).rev() {
                    if self.generic_bound(source, &bound, &bounds[index])? {
                        bounds.remove(index);
                    }
                }
                bounds.push(bound);
            }
            *arg = Argument::Exact(if bounds.len() == 1 {
                bounds.pop().unwrap()
            } else {
                Type::Intersection(bounds)
            });
        }
        let ty = Type::Class {
            name: self.binary_name(receiver).replace('.', "/"),
            arguments: captured,
            owner: None,
        };
        Ok(self
            .member_type_bindings(receiver, Some(&ty), owner)?
            .into_iter()
            .find(|(name, _)| name == variable)
            .map(|(_, arg)| arg.upper()))
    }

    pub(super) fn member_type_bindings(
        &self,
        receiver: Class,
        receiver_type: Option<&Type>,
        owner: Class,
    ) -> Result<Vec<(String, Argument)>> {
        let projection = match receiver_type {
            Some(Type::Class { arguments, owner, .. }) => Projection {
                arguments: arguments.clone(),
                enclosing: owner.clone(),
            },
            _ => Projection::default(),
        };
        let Some(Projection { arguments, enclosing }) =
            self.project_class(receiver, projection, owner)?
        else {
            return Ok(Vec::new());
        };
        let parameter_names = match owner {
            Class::Binary(id) => self
                .classpath
                .ty(id)
                .signature
                .as_ref()
                .map(|signature| {
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| parameter.name.as_str())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            Class::Source(id) => match self.declarations.ty(id).origin {
                TypeOrigin::Explicit(tree) => tree
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.text.as_str())
                    .collect(),
                TypeOrigin::Implicit { .. } => Vec::new(),
            },
        };
        let mut bindings: Vec<_> = parameter_names
            .into_iter()
            .map(str::to_owned)
            .zip(arguments)
            .collect();
        if let Some(ty) = enclosing.as_deref()
            && let Some(outer) = self.constructor_outer(owner)
        {
            // Inner parameters shadow same-named enclosing parameters.
            bindings.extend(self.member_type_bindings(outer, Some(ty), outer)?);
        }
        Ok(bindings)
    }

    pub(in crate::java::compiler) fn generic_assignment(
        &self,
        source: usize,
        actual: &Type,
        target: &Type,
    ) -> Result<bool> {
        if let Type::Intersection(bounds) = target {
            for bound in bounds {
                if !self.generic_bound(source, actual, bound)? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if let Type::Intersection(bounds) = actual {
            for bound in bounds {
                if self.generic_bound(source, bound, target)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        if matches!(target, Type::Variable(_)) {
            return Ok(actual == target);
        }
        if let (Type::Array(actual), Type::Array(target)) = (actual, target) {
            return self.generic_assignment(source, actual, target);
        }
        let Type::Class {
            name,
            arguments: required,
            owner: target_owner,
        } = target
        else {
            return Ok(true);
        };
        if required.is_empty() && target_owner.is_none() {
            return Ok(true);
        }
        let Type::Class {
            name: actual_name,
            arguments: supplied,
            owner: actual_owner,
        } = actual
        else {
            return Ok(false);
        };
        if let (Some(left), Some(right)) = (actual_owner, target_owner)
            && !self.generic_assignment(source, left, right)?
        {
            return Ok(false);
        }
        if required.is_empty() {
            return Ok(true);
        }
        let (Some(actual), Some(target)) = (
            self.class_from_descriptor(source, actual_name),
            self.class_from_descriptor(source, name),
        ) else {
            return Ok(false);
        };
        let Some(arguments) = self.project_arguments(actual, supplied, target)? else {
            return Ok(false);
        };
        if arguments.is_empty() {
            return Ok(true); // Raw-to-parameterized assignment is unchecked.
        }
        if arguments.len() != required.len() {
            return Ok(false);
        }
        for (actual, target) in arguments.iter().zip(required) {
            let contained = match target {
                Argument::Exact(_) => actual == target,
                Argument::Any => true,
                Argument::Extends(bound) => self.generic_bound(source, &actual.upper(), bound)?,
                Argument::Super(bound) => match actual {
                    Argument::Exact(lower) | Argument::Super(lower) => {
                        self.generic_bound(source, bound, lower)?
                    }
                    _ => false,
                },
            };
            if !contained {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn generic_bound(
        &self,
        source: usize,
        actual: &Type,
        target: &Type,
    ) -> Result<bool> {
        if actual == target
            || matches!(actual, Type::Variable(_)) && *target == Type::class("java/lang/Object")
        {
            return Ok(true);
        }
        let compatible =
            if matches!(actual, Type::Intersection(_)) || matches!(target, Type::Intersection(_)) {
                true // The component conversions are checked in generic_assignment.
            } else {
                match (actual.descriptor(), target.descriptor()) {
                    (Some(actual), Some(target)) => self
                        .assignment_conversion(source, &actual, &target)
                        .is_some(),
                    _ => actual == target,
                }
            };
        Ok(compatible && self.generic_assignment(source, actual, target)?)
    }

    // Assignment expressions have a lexical scope, unlike the synthetic types
    // used during overload resolution. Follow declared bounds in that scope
    // only for the variable itself (or array component), never for invariant
    // type arguments such as List<U> and List<T>.
    pub(in crate::java::compiler) fn scoped_generic_assignment(
        &self,
        owner: TypeId,
        parameters: &[TypeParameter],
        mut actual: &Type,
        mut target: &Type,
    ) -> Result<bool> {
        while let (Type::Array(left), Type::Array(right)) = (actual, target) {
            actual = left;
            target = right;
        }
        if actual == target {
            return Ok(true);
        }
        let Type::Variable(target_name) = target else {
            return self.generic_assignment(self.declarations.ty(owner).source, actual, target);
        };
        let method_target = parameters.iter().any(|p| p.name.text == *target_name);
        let mut pending = vec![(actual.clone(), parameters)];
        let mut seen = HashSet::new();
        while let Some((ty, scope)) = pending.pop() {
            if &ty == target {
                return Ok(true);
            }
            // Once a bound belongs to a class parameter, its own bounds
            // cannot refer to a same-named parameter of the current method.
            let scope = if let Type::Variable(name) = &ty
                && !scope.iter().any(|p| p.name.text == *name)
            {
                if method_target {
                    continue;
                }
                &[][..]
            } else {
                scope
            };
            if seen.insert((ty.clone(), scope.is_empty())) {
                let bounds = self.declared_bounds(owner, scope, Some(&ty))?;
                pending.extend(bounds.into_iter().map(|bound| (bound, scope)));
            }
        }
        Ok(false)
    }

    pub(in crate::java::compiler) fn unchecked_cast(
        &self,
        owner: TypeId,
        parameters: &[TypeParameter],
        actual: &Type,
        target: &Type,
    ) -> Result<bool> {
        if actual == target {
            return Ok(false);
        }
        if let Type::Array(component) = target {
            let actual = if let Type::Array(element) = actual {
                element
            } else {
                actual
            };
            return self.unchecked_cast(owner, parameters, actual, component);
        }
        if matches!(target, Type::Variable(_)) {
            return Ok(!self.scoped_generic_assignment(owner, parameters, actual, target)?);
        }
        let Type::Class {
            name, arguments, ..
        } = target
        else {
            return Ok(false);
        };
        if arguments.iter().all(|a| matches!(a, Argument::Any)) {
            return Ok(false);
        }
        let Type::Class {
            name: from,
            arguments: supplied,
            ..
        } = actual
        else {
            return Ok(true);
        };
        let source = self.declarations.ty(owner).source;
        let (Some(from), Some(to)) = (
            self.class_from_descriptor(source, from),
            self.class_from_descriptor(source, name),
        ) else {
            return Ok(true);
        };
        if let Some(projected) = self.project_arguments(from, supplied, to)? {
            return Ok(projected.is_empty() || !self.generic_assignment(source, actual, target)?);
        }
        // For a narrowing cast, the source must determine every non-wildcard
        // argument of the target. Project each parameter separately to avoid
        // mistaking two equal concrete arguments for the same constraint.
        let Some(projected) = self.project_arguments(to, arguments, from)? else {
            return Ok(true);
        };
        if &projected != supplied {
            return Ok(true);
        }
        for (index, arg) in arguments.iter().enumerate() {
            if !matches!(arg, Argument::Any) {
                let mut varied = arguments.clone();
                varied[index] = Argument::Any;
                if self.project_arguments(to, &varied, from)?.as_ref() == Some(supplied) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    // JLS 5.1.10: capture of ? super L has lower bound L and the
    // substituted declaration bound as its upper bound. If both coincide,
    // the argument is exact, including when inherited by another class.
    fn collapse_equal_bounds(&self, class: Class, arguments: &mut [Argument]) -> Result<()> {
        if !arguments.iter().any(|a| matches!(a, Argument::Super(_))) {
            return Ok(());
        }
        let owned;
        let parameters = match class {
            Class::Source(id) => {
                let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
                    return Ok(());
                };
                owned = self.source_type_parameters(id, &tree.parameters)?;
                owned.as_slice()
            }
            Class::Binary(id) => self.classpath.ty(id).signature.as_ref()
                .map_or(&[][..], |sig| sig.parameters.as_slice()),
        };
        for index in 0..arguments.len() {
            let Argument::Super(lower) = &arguments[index] else { continue };
            let bounds = parameters.get(index).map_or(&[][..], |p| p.bounds.as_slice());
            let equal = if bounds.is_empty() {
                *lower == Type::class("java/lang/Object")
            } else {
                let known = parameters.iter().zip(arguments.iter())
                    .filter(|(_, arg)| matches!(arg, Argument::Exact(_)))
                    .map(|(p, arg)| (p.name.as_str(), arg))
                    .collect::<Vec<_>>();
                bounds.iter().any(|bound| bound.substitute(&known).as_ref() == Some(lower))
            };
            if equal {
                arguments[index] = Argument::Exact(lower.clone());
            }
        }
        Ok(())
    }

    pub(super) fn project_arguments(
        &self,
        class: Class,
        arguments: &[Argument],
        target: Class,
    ) -> Result<Option<Vec<Argument>>> {
        let projection = Projection {
            arguments: arguments.to_vec(),
            enclosing: None,
        };
        Ok(self.project_class(class, projection, target)?.map(|ty| ty.arguments))
    }

    // A member class can inherit type variables from its enclosing type
    // even when it has no parameters of its own (e.g. D extends A<B>.C).
    fn project_class(
        &self,
        class: Class,
        projection: Projection,
        target: Class,
    ) -> Result<Option<Projection>> {
        if !self.is_subclass(class, target) {
            return Ok(None);
        }
        let mut pending = vec![(class, projection)];
        let mut seen = HashSet::new();
        while let Some((class, mut projection)) = pending.pop() {
            self.collapse_equal_bounds(class, &mut projection.arguments)?;
            if class == target {
                return Ok(Some(projection));
            }
            if !seen.insert(class) {
                continue;
            }
            let owned;
            let (module, signature) = match class {
                Class::Binary(id) => {
                    let ty = self.classpath.ty(id);
                    (ty.module.as_str(), ty.signature.as_ref())
                }
                Class::Source(id) => {
                    let declaration = self.declarations.ty(id);
                    owned = self.source_parent_types(id)?;
                    (self.source_module(declaration.source), owned.as_ref())
                }
            };
            if let Some(signature) = signature {
                let mut bindings: Vec<_> = signature
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.as_str())
                    .zip(&projection.arguments)
                    .collect();
                let raw = signature.parameters.len() != bindings.len();
                let enclosing_bindings;
                if let Some(ty) = projection.enclosing.as_deref()
                    && let Some(outer) = self.constructor_outer(class)
                {
                    enclosing_bindings = self.member_type_bindings(outer, Some(ty), outer)?;
                    bindings.extend(enclosing_bindings.iter().map(|(name, arg)| (name.as_str(), arg)));
                }
                for parent in &signature.parents {
                    let Type::Class { name, .. } = parent else {
                        continue;
                    };
                    let Some(id) = self.binary_parent(module, &name.replace('/', ".")) else {
                        continue;
                    };
                    if !self.is_subclass(id, target) {
                        continue;
                    }
                    let parent = if !raw
                        && let Some(Type::Class { arguments, owner, .. }) = parent.substitute(&bindings)
                    {
                        Projection { arguments, enclosing: owner }
                    } else {
                        Projection::default()
                    };
                    pending.push((id, parent));
                }
            } else {
                pending.extend(
                    self.direct_supertypes(class)
                        .into_iter()
                        .filter_map(|id| self.is_subclass(id, target).then_some((id, Projection::default()))),
                );
            }
        }
        bail!("cannot resolve the generic supertype")
    }

    fn source_parent_types(&self, owner: TypeId) -> Result<Option<ClassSignature>> {
        let declaration = self.declarations.ty(owner);
        if let Some((parent, signature)) = self.anonymous_parent(owner) {
            let parents = self
                .direct_supertypes(Class::Source(owner))
                .into_iter()
                .map(|class| {
                    let name = self.binary_name(class).replace('.', "/");
                    if parent == class {
                        signature.clone().unwrap_or_else(|| Type::class(&name))
                    } else {
                        Type::class(&name)
                    }
                })
                .collect();
            return Ok(Some(ClassSignature {
                parameters: Vec::new(),
                parents,
            }));
        }
        let TypeOrigin::Explicit(tree) = declaration.origin else {
            return Ok(None);
        };
        let (parent, interfaces) = match &tree.kind {
            TypeDeclarationKind::Class {
                superclass,
                interfaces,
            } => (superclass.as_ref(), interfaces.as_slice()),
            TypeDeclarationKind::Interface { interfaces }
            | TypeDeclarationKind::Record { interfaces, .. }
            | TypeDeclarationKind::Enum { interfaces } => (None, interfaces.as_slice()),
            TypeDeclarationKind::AnnotationInterface => (None, &[][..]),
        };
        let mut parents: Vec<_> = parent
            .into_iter()
            .chain(interfaces)
            .map(|ty| self.generic_source_type(declaration.source, owner, ty, 0))
            .collect::<Result<_>>()?;
        for parent in self.direct_supertypes(Class::Source(owner)) {
            let name = self.binary_name(parent).replace('.', "/");
            if !parents
                .iter()
                .any(|ty| matches!(ty, Type::Class { name: declared, .. } if declared == &name))
            {
                let arguments = if name == "java/lang/Enum" {
                    vec![Argument::Exact(Type::class(
                        declaration.binary_name.replace('.', "/"),
                    ))]
                } else {
                    Vec::new()
                };
                parents.push(Type::Class {
                    name,
                    arguments,
                    owner: None,
                });
            }
        }
        let parameters = self.source_type_parameters(owner, &tree.parameters)?;
        Ok(Some(ClassSignature {
            parameters,
            parents,
        }))
    }

    pub(super) fn source_type_parameters(
        &self,
        owner: TypeId,
        parameters: &[syntax::TypeParameter],
    ) -> Result<Vec<signature::TypeParameter>> {
        let source = self.declarations.ty(owner).source;
        parameters
            .iter()
            .map(|parameter| {
                let bounds = parameter
                    .bounds
                    .iter()
                    .map(|ty| self.generic_source_type(source, owner, ty, 0))
                    .collect::<Result<_>>()?;
                Ok(signature::TypeParameter {
                    name: parameter.name.text.clone(),
                    bounds,
                })
            })
            .collect()
    }
}
