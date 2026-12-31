use crate::java::{
    classfile::{STATIC, VARARGS},
    compiler::signature::{self, Argument, MethodSignature, Type},
};

use super::{
    ArgumentType, Candidate, Instantiation, InvocationConversion, InvocationPhase, InvocationScope,
    InvocationTypeArgument, InvocationTypes, JvmType, MethodLookupError, Resolver, WRAPPERS,
    formal_at, method_signature,
};

mod target;
mod upper;

// For a receiver Q<? super L>, a value passed to a parameter T or
// Box<? extends T> must fit the lower bound L of the capture. Reading
// T still uses its upper bound. Invariant arguments retain their capture.
fn input_type(formal: &Type, bindings: &[(&str, &Argument)]) -> Option<Type> {
    let lower = |ty: &Type| {
        let Type::Variable(name) = ty else {
            return None;
        };
        match bindings.iter().find(|(key, _)| *key == name)?.1 {
            Argument::Super(bound) => Some(bound.clone()),
            _ => None,
        }
    };
    if let Some(bound) = lower(formal) {
        return Some(bound);
    }
    let mut result = formal.substitute(bindings)?;
    if let (
        Type::Class { arguments, .. },
        Type::Class {
            arguments: actual, ..
        },
    ) = (formal, &mut result)
    {
        for (original, substituted) in arguments.iter().zip(actual) {
            if let Argument::Extends(variable) = original
                && let Some(bound) = lower(variable)
            {
                *substituted = Argument::Extends(bound);
            }
        }
    }
    Some(result)
}

// A type variable local to one invariant argument of a deferred invocation
// is solved by capture of that invocation's result. Defaulting it to Object
// too early rejects e.g. Collector<T, ?, R> as Collector<T, Object, R>.
fn deferred_capture(variable: &str, method: &MethodSignature, deferred: &[usize]) -> bool {
    if deferred.is_empty()
        || method.result.mentions_variable(variable)
        || method.parameters.iter().flat_map(|p| &p.bounds).any(|b| b.mentions_variable(variable))
    {
        return false;
    }
    let mut found = false;
    for (index, formal) in method.formals.iter().enumerate() {
        if !formal.mentions_variable(variable) {
            continue;
        }
        let Type::Class { owner: None, arguments, .. } = formal else { return false };
        if !deferred.contains(&index) {
            return false;
        }
        for arg in arguments {
            match arg {
                Argument::Exact(Type::Variable(name)) if name == variable && !found => found = true,
                Argument::Exact(t) | Argument::Extends(t) | Argument::Super(t)
                    if t.mentions_variable(variable) => return false,
                _ => {}
            }
        }
    }
    found
}

struct ArgumentBounds {
    lower: Vec<Vec<Type>>,
    upper: Vec<Vec<Type>>,
}

// An invariant parameter such as List<T> fixes T to the capture of
// List<? super E>, not to E. Retain that capture during substitution.
// Distinct invariant positions cannot share a fresh capture. Other input
// positions must be safe for its variance, even when their erasures agree.
fn argument_capture<'a>(
    variable: &str,
    formals: &[Type],
    actuals: &'a [Option<&Type>],
) -> Option<(usize, usize, &'a Argument)> {
    let mut capture = None;
    let mut needs_lower = false;
    for (index, formal) in formals.iter().enumerate() {
        if !formal.mentions_variable(variable) {
            continue;
        }
        let Type::Class {
            name,
            arguments,
            owner: None,
        } = formal
        else {
            return None;
        };
        for (position, arg) in arguments.iter().enumerate() {
            match arg {
                Argument::Exact(Type::Variable(v)) if v == variable => {
                    let Type::Class {
                        name: from,
                        arguments,
                        ..
                    } = actuals.get(index).copied().flatten()?
                    else {
                        return None;
                    };
                    if name != from || capture.is_some() {
                        return None;
                    }
                    capture = Some((index, position, arguments.get(position)?));
                }
                Argument::Extends(Type::Variable(v)) if v == variable => needs_lower = true,
                Argument::Super(Type::Variable(v)) if v == variable => {}
                Argument::Exact(t) | Argument::Extends(t) | Argument::Super(t)
                    if t.mentions_variable(variable) =>
                {
                    return None;
                }
                _ => {}
            }
        }
    }
    let (index, position, arg) = capture?;
    match arg {
        Argument::Exact(_) => None,
        Argument::Any | Argument::Extends(_) if needs_lower => None,
        other => Some((index, position, other)),
    }
}

impl Resolver<'_, '_> {
    // Capture occurs before projection (JLS 5.1.10). C<?> viewed through
    // C<T> implements Pair<T,T> has one capture in both positions, while
    // Pair<?,?> has two. Project symbolic arguments so that identically
    // spelled wildcards in different positions never compare as identical.
    fn projected_capture(
        &self,
        source: usize,
        variable: &str,
        formals: &[Type],
        actuals: &[Option<&Type>],
    ) -> anyhow::Result<Option<Argument>> {
        let mut occurrences = formals.iter().enumerate()
            .filter(|(_, ty)| ty.mentions_variable(variable));
        let Some((index, Type::Class { name, arguments, owner: None })) = occurrences.next()
        else {
            return Ok(None);
        };
        if occurrences.next().is_some() || !arguments.iter().any(|arg| {
            matches!(arg, Argument::Exact(Type::Variable(v)) if v == variable)
        }) {
            return Ok(None);
        }
        let Some(Type::Class { name: from, arguments: supplied, .. }) =
            actuals.get(index).copied().flatten()
        else {
            return Ok(None);
        };
        if name == from || supplied.iter().all(|a| matches!(a, Argument::Exact(_))) {
            return Ok(None);
        }
        let (Some(from), Some(to)) = (
            self.class_from_descriptor(source, from),
            self.class_from_descriptor(source, name),
        ) else {
            return Ok(None);
        };
        let symbolic = (0..supplied.len())
            .map(|i| Argument::Exact(Type::Variable(format!("#capture{i}"))))
            .collect::<Vec<_>>();
        let Some(projected) = self.project_arguments(from, &symbolic, to)? else {
            return Ok(None);
        };
        if projected.len() != arguments.len() {
            return Ok(None);
        }
        let mut capture = None;
        for (formal, actual) in arguments.iter().zip(&projected) {
            match formal {
                Argument::Exact(Type::Variable(v)) | Argument::Extends(Type::Variable(v))
                    if v == variable =>
                {
                    let Some(slot) = symbolic.iter().position(|arg| arg == actual) else {
                        return Ok(None);
                    };
                    if capture.replace(slot).is_some_and(|old| old != slot) {
                        return Ok(None);
                    }
                }
                Argument::Exact(t) | Argument::Extends(t) | Argument::Super(t)
                    if t.mentions_variable(variable) => return Ok(None),
                _ => {}
            }
        }
        Ok(capture.and_then(|slot| match &supplied[slot] {
            Argument::Exact(_) => None,
            capture => Some(capture.clone()),
        }))
    }

    // JLS 15.12.2.6: an unchecked raw argument erases the invocation's
    // return type. A non-generic subclass can still fix all type arguments,
    // so inspect the projected supertype before treating a value as raw.
    pub(in crate::java::compiler) fn unchecked_invocation(
        &self,
        source: usize,
        invocation: &Instantiation,
        values: &[super::InvocationValue],
    ) -> anyhow::Result<bool> {
        for (value, formal) in values.iter().zip(&invocation.formals) {
            let Some(Type::Class {
                name, arguments, ..
            }) = formal
            else {
                continue;
            };
            if arguments.iter().all(|arg| {
                matches!(arg, Argument::Any)
                    || matches!(arg, Argument::Extends(upper) if *upper == Type::class("java/lang/Object"))
            }) {
                continue;
            }
            let erased;
            let actual = if let Some(actual) = &value.generic_type {
                actual
            } else {
                erased = signature::field(&value.descriptor);
                let Some(actual) = &erased else { continue };
                actual
            };
            if let Type::Class {
                name: from,
                arguments: supplied,
                ..
            } = actual
                && supplied.is_empty()
                && let Some(from) = self.class_from_descriptor(source, from)
                && let Some(to) = self.class_from_descriptor(source, name)
                && self
                    .project_arguments(from, supplied, to)?
                    .is_some_and(|args| args.is_empty())
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::java::compiler::resolve) fn instantiate_candidates(
        &self,
        source: usize,
        candidates: &mut Vec<Candidate<'_>>,
        arguments: &[ArgumentType<'_>],
        types: &InvocationTypes<'_>,
    ) -> Result<(), MethodLookupError> {
        if types.explicit.is_empty() && !types.infer {
            return Ok(());
        }
        for mut candidate in std::mem::take(candidates) {
            if candidate.generic {
                let signature = self
                    .candidate_signature(&candidate)
                    .map_err(invalid_signature)?
                    .ok_or_else(|| {
                        MethodLookupError::InvalidGenericSignature(candidate.descriptor.to_string())
                    })?;
                let inferred;
                let explicit = if types.explicit.is_empty() {
                    inferred = self
                        .infer_arguments(source, &candidate, &signature, arguments, types)
                        .map_err(invalid_signature)?;
                    inferred.as_deref()
                } else {
                    Some(types.explicit)
                };
                if let Some(explicit) = explicit {
                    let Some(instantiation) = self
                        .instantiate(source, &candidate, signature, explicit, types)
                        .map_err(invalid_signature)?
                    else {
                        continue;
                    };
                    candidate.instantiation = Some(instantiation);
                } else if candidate.diamond_signature.is_some() {
                    continue;
                }
            } else if let Some(signature) = self
                .candidate_signature(&candidate)
                .map_err(invalid_signature)?
                // Even a non-generic method can require a concrete parameterized
                // type. Its erased descriptor alone cannot distinguish overloads.
                && (signature.formals.iter().any(|ty| {
                    ty.requires_signature() && !ty.uses_type_variables()
                }) || (types.receiver.is_some()
                    && candidate.access & STATIC == 0
                    && (signature.formals.iter().any(Type::uses_type_variables)
                        || signature.result.uses_type_variables()
                        // A class parameter may occur only in the throws clause.
                        || signature.throws.iter().any(Type::uses_type_variables))))
            {
                candidate.instantiation = self
                    .instantiate(source, &candidate, signature, &[], types)
                    .map_err(invalid_signature)?;
            }
            candidates.push(candidate);
        }
        Ok(())
    }

    // A call on I<?> returning Box<X> preserves the declaration bounds
    // of X. Compare both bounds with the same symbolic capture, so that
    // recursive bounds such as Comparable<X> retain the identity of X.
    fn capture_satisfies_bounds(
        &self,
        source: usize,
        producer: super::MethodId,
        position: usize,
        required: &signature::TypeParameter,
    ) -> anyhow::Result<bool> {
        let Some(producer_type) = self.method_generic_signature(producer)? else {
            return Ok(false);
        };
        let Type::Class { arguments, .. } = &producer_type.result else {
            return Ok(false);
        };
        let Some(Argument::Exact(Type::Variable(name))) = arguments.get(position) else {
            return Ok(false);
        };
        let owned;
        let parameters = match producer.declaring_class {
            super::Class::Source(id) => {
                let super::TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
                    return Ok(false);
                };
                owned = self.source_type_parameters(id, &tree.parameters)?;
                owned.as_slice()
            }
            super::Class::Binary(id) => {
                let Some(signature) = &self.classpath.ty(id).signature else { return Ok(false) };
                signature.parameters.as_slice()
            }
        };
        let Some(declared) = producer_type.parameters.iter().chain(parameters).find(|p| p.name == *name)
        else { return Ok(false) };
        let capture = Argument::Exact(Type::Variable(name.clone()));
        'bounds: for bound in &required.bounds {
            let Some(target) = bound.substitute(&[(&required.name, &capture)]) else {
                return Ok(false);
            };
            for actual in &declared.bounds {
                if self.generic_bound(source, actual, &target)? {
                    continue 'bounds;
                }
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn instantiate(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        method: MethodSignature,
        arguments: &[InvocationTypeArgument],
        types: &InvocationTypes<'_>,
    ) -> anyhow::Result<Option<Instantiation>> {
        if method.parameters.len() != arguments.len()
            || arguments
                .iter()
                .any(|argument| !argument.erasure.starts_with(['L', '[']))
        {
            return Ok(None);
        }
        let mut bindings = Vec::new();
        let mut proven_captures = Vec::new();
        for (parameter, argument) in method.parameters.iter().zip(arguments) {
            let mut binding = Argument::Exact(argument.ty.clone());
            if types.explicit.is_empty() {
                let unbounded = parameter.bounds.iter().all(|t| *t == Type::class("java/lang/Object"));
                // An omitted varargs tail contributes no values that the
                // captured type must accept. A supplied tail still does.
                let inputs = if candidate.access & VARARGS != 0
                    && types.arguments.len() + 1 == method.formals.len()
                {
                    &method.formals[..types.arguments.len()]
                } else {
                    method.formals.as_slice()
                };
                if let Some((index, position, capture)) =
                    argument_capture(&parameter.name, inputs, types.arguments)
                {
                    if unbounded || matches!(capture, Argument::Extends(upper) if upper == &argument.ty) {
                        binding = capture.clone();
                    } else if let Some(Some(producer)) = types.argument_methods.get(index)
                        && self.capture_satisfies_bounds(source, *producer, position, parameter)?
                    {
                        binding = capture.clone();
                        proven_captures.push(parameter.name.as_str());
                    }
                } else if unbounded && let Some(capture) = self.projected_capture(
                    source, &parameter.name, inputs, types.arguments,
                )? {
                    binding = capture;
                } else if unbounded && deferred_capture(&parameter.name, &method, types.deferred_calls) {
                    binding = Argument::Any;
                }
            }
            bindings.push((parameter.name.clone(), binding));
        }
        let mut captured_result = None;
        if candidate.access & STATIC == 0
            && let Some((receiver, ty)) = types.receiver
        {
            let owner = candidate.method.declaring_class;
            let (receiver, receiver_type) =
                self.intersection_member_bound(source, (receiver, Some(ty)), owner);
            if let Type::Variable(name) = &method.result
                && !method.parameters.iter().any(|p| &p.name == name)
            {
                captured_result =
                    self.captured_result(source, receiver, receiver_type, owner, name)?;
            }
            let owner_bindings = self.member_type_bindings(receiver, receiver_type, owner)?;
            // Method type variables shadow identically named class type variables.
            bindings.extend(owner_bindings);
        }
        let bindings = bindings
            .iter()
            .map(|(name, argument)| (name.as_str(), argument))
            .collect::<Vec<_>>();

        for (parameter, argument) in method.parameters.iter().zip(arguments) {
            if proven_captures.contains(&parameter.name.as_str()) {
                continue;
            }
            for bound in &parameter.bounds {
                let Some(bound) = bound.substitute(&bindings) else {
                    return Ok(None);
                };
                let erased = self
                    .invocation_erasure(&bound, arguments, types.scope)?
                    .unwrap_or_default();
                let module = self.source_module(source);
                if self
                    .invocation_conversion(
                        JvmType {
                            descriptor: &argument.erasure,
                            module,
                        },
                        JvmType {
                            descriptor: &erased,
                            module,
                        },
                        false,
                    )
                    .is_none()
                    && !self.intersection_widens(source, Some(&argument.ty), &erased)
                {
                    return Ok(None);
                }
                let actual = if matches!(argument.ty, Type::Variable(_)) {
                    signature::field(&argument.erasure).unwrap_or_else(|| argument.ty.clone())
                } else {
                    argument.ty.clone()
                };
                if !matches!(bound, Type::Variable(_))
                    && !self.generic_assignment(source, &actual, &bound)?
                {
                    return Ok(None);
                }
            }
        }

        let (erased_formals, erased_result) =
            method_signature(&candidate.descriptor).expect("validated method descriptor");
        if method.formals.len() != erased_formals.len() {
            anyhow::bail!(
                "signature and descriptor arity differ for {}",
                candidate.descriptor
            )
        }
        let formals = method
            .formals
            .iter()
            .map(|ty| input_type(ty, &bindings))
            .collect::<Vec<_>>();
        let result = captured_result.or_else(|| method.result.substitute(&bindings));
        let mut descriptor = String::from("(");
        for (ty, erased) in formals.iter().zip(erased_formals) {
            if let Some(ty) = ty {
                let effective = self
                    .intersection_formal_erasure(source, ty, erased)
                    .map_or_else(
                        || self.invocation_erasure(ty, arguments, types.scope),
                        |ty| Ok(Some(ty)),
                    )?;
                descriptor.push_str(effective.as_deref().unwrap_or(erased));
            } else {
                descriptor.push_str(erased);
            }
        }
        descriptor.push(')');
        if let Some(ty) = result
            .as_ref()
            .map(|ty| self.invocation_erasure(ty, arguments, types.scope))
            .transpose()?
            .flatten()
        {
            descriptor.push_str(&ty);
        } else {
            descriptor.push_str(erased_result);
        }
        let mut exceptions = self.method_exceptions(candidate.method)?;
        let use_signature = method.throws.len() == exceptions.len();
        for (index, exception) in exceptions.iter_mut().enumerate() {
            let original = if use_signature {
                &method.throws[index]
            } else {
                &exception.ty
            };
            if let Some(ty) = original.substitute(&bindings) {
                if let Some(erasure) = self.invocation_erasure(&ty, arguments, types.scope)? {
                    exception.erasure = erasure;
                }
                exception.ty = ty;
            }
        }
        Ok(Some(Instantiation {
            descriptor,
            result,
            formals,
            exceptions,
        }))
    }

    pub(super) fn generic_arguments_compatible(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        arguments: &[JvmType<'_>],
        generic_arguments: &[Option<&Type>],
        variable_arity: bool,
    ) -> Result<bool, MethodLookupError> {
        let Some(instantiation) = &candidate.instantiation else {
            return Ok(true);
        };
        for (index, argument) in arguments.iter().enumerate() {
            let formal = if variable_arity && index + 1 >= instantiation.formals.len() {
                match instantiation.formals.last() {
                    Some(Some(Type::Array(component))) => Some(component.as_ref()),
                    _ => None,
                }
            } else {
                instantiation.formals.get(index).and_then(Option::as_ref)
            };
            let Some(formal) = formal else {
                continue;
            };
            if !formal.requires_signature() {
                continue;
            }
            let erased;
            let actual = if let Some(Some(ty)) = generic_arguments.get(index) {
                Some(*ty)
            } else {
                erased = signature::field(argument.descriptor);
                erased.as_ref()
            };
            if let Some(actual) = actual
                && !self
                    .generic_invocation_assignment(source, actual, formal)
                    .map_err(invalid_signature)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // Invocation conversion already established whether boxing is permitted.
    // Check every generic bound against the wrapper, including when a poly
    // argument caused a sibling's formal type to be an intersection.
    pub(super) fn generic_invocation_assignment(
        &self,
        source: usize,
        actual: &Type,
        formal: &Type,
    ) -> anyhow::Result<bool> {
        let wrapper = match actual {
            Type::Primitive(code) if !matches!(formal, Type::Primitive(_)) => boxed(*code),
            _ => None,
        };
        self.generic_assignment(source, wrapper.as_ref().unwrap_or(actual), formal)
    }

    pub(super) fn erased_formals_more_specific(
        &self,
        left: &Candidate<'_>,
        right: &Candidate<'_>,
        count: usize,
        phase: InvocationPhase,
    ) -> bool {
        if !left.generic && !right.generic
            || left.instantiation.is_none() && right.instantiation.is_none()
        {
            return false;
        }
        let (left_formals, _) = method_signature(&left.descriptor).unwrap();
        let (right_formals, _) = method_signature(&right.descriptor).unwrap();
        let variable = phase == InvocationPhase::VariableArity;
        let left_module = self.module(left.method.declaring_class);
        let right_module = self.module(right.method.declaring_class);
        let mut found_stricter = false;
        for index in 0..count.max(left_formals.len()).max(right_formals.len()) {
            let (Some(left), Some(right)) = (
                formal_at(&left_formals, index, variable),
                formal_at(&right_formals, index, variable),
            ) else {
                return false;
            };
            let left = JvmType {
                descriptor: left,
                module: left_module,
            };
            let right = JvmType {
                descriptor: right,
                module: right_module,
            };
            if self.invocation_conversion(left, right, false).is_none() {
                return false;
            }
            found_stricter |= self.invocation_conversion(right, left, false).is_none();
        }
        found_stricter
    }

    pub(super) fn more_specific_than_generic(
        &self,
        source: usize,
        left: &Candidate<'_>,
        right: &Candidate<'_>,
        count: usize,
        phase: InvocationPhase,
    ) -> Option<bool> {
        let (left_formals, _) = method_signature(left.invocation_descriptor())?;
        let variable = phase == InvocationPhase::VariableArity;
        let arguments = (0..count)
            .map(|position| {
                formal_at(&left_formals, position, variable).map(ArgumentType::Descriptor)
            })
            .collect::<Option<Vec<_>>>()?;
        let left_signature = self.candidate_signature(left).ok().flatten();
        let generic_arguments = (0..count)
            .map(|position| {
                let formals = left
                    .instantiation
                    .as_ref()
                    .map(|signature| signature.formals.as_slice());
                let parameter = |index| {
                    if let Some(formals) = formals {
                        formals.get(index).and_then(Option::as_ref)
                    } else {
                        left_signature.as_ref()?.formals.get(index)
                    }
                };
                if variable && position + 1 >= left_formals.len() {
                    match parameter(left_formals.len().checked_sub(1)?) {
                        Some(Type::Array(component)) => Some(component.as_ref()),
                        _ => None,
                    }
                } else {
                    parameter(position)
                }
            })
            .collect::<Vec<_>>();
        let types = InvocationTypes {
            arguments: &generic_arguments,
            ..InvocationTypes::default()
        };
        let right_signature = self.candidate_signature(right).ok().flatten()?;
        let inferred = self
            .infer_arguments(source, right, &right_signature, &arguments, &types)
            .ok()??;
        let signature = self
            .instantiate(source, right, right_signature, &inferred, &types)
            .ok()??;
        let (right_formals, _) = method_signature(&signature.descriptor)?;
        let left_module = self.module(left.method.declaring_class);
        let right_module = self.module(right.method.declaring_class);
        Some((0..count).all(|index| {
            let left = formal_at(&left_formals, index, variable).unwrap();
            let Some(right) = formal_at(&right_formals, index, variable) else {
                return false;
            };
            self.invocation_conversion(
                JvmType {
                    descriptor: left,
                    module: left_module,
                },
                JvmType {
                    descriptor: right,
                    module: right_module,
                },
                false,
            )
            .is_some()
        }))
    }

    fn infer_arguments(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        method: &MethodSignature,
        arguments: &[ArgumentType<'_>],
        types: &InvocationTypes<'_>,
    ) -> anyhow::Result<Option<Vec<InvocationTypeArgument>>> {
        let Some(inferred) = self.argument_bounds(source, candidate, method, arguments, types, &[])?
        else {
            return Ok(None);
        };
        if let Some(trace) = types.trace {
            trace.record(candidate.method, false, &method.parameters, |index| {
                (&inferred.upper[index], &inferred.lower[index], &[])
            });
        }
        let mut solutions = inferred
            .lower
            .iter()
            .map(|bounds| self.resolve_lower_bounds(source, bounds))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut resolved = Vec::with_capacity(solutions.len());
        for index in 0..method.parameters.len() {
            let mut solution = solutions[index].clone();
            if solution.is_none() && !inferred.upper[index].is_empty() {
                solution = self.resolve_upper_bounds(
                    source, &inferred.upper[index], &method.parameters[index].bounds, types.scope,
                )?;
                if solution.is_none() {
                    return Ok(None);
                }
            }
            let Some(ty) = solution.or_else(|| self.default_type(index, method, &solutions, types))
            else {
                return Ok(None);
            };
            let Some(erasure) = self.invocation_erasure(&ty, &[], types.scope)? else {
                return Ok(None);
            };
            solutions[index] = Some(ty.clone());
            resolved.push(InvocationTypeArgument { ty, erasure });
        }
        Ok(Some(resolved))
    }

    fn argument_bounds(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        method: &MethodSignature,
        arguments: &[ArgumentType<'_>],
        types: &InvocationTypes<'_>,
        contextual: &[Option<Type>],
    ) -> anyhow::Result<Option<ArgumentBounds>> {
        let mut inferred = ArgumentBounds {
            lower: vec![Vec::new(); method.parameters.len()],
            upper: vec![Vec::new(); method.parameters.len()],
        };
        for (index, argument) in arguments.iter().enumerate() {
            let erased = match argument {
                ArgumentType::Null => continue,
                ArgumentType::Class(class) => self.class_descriptor(*class, 0),
                ArgumentType::Descriptor(descriptor) => (*descriptor).to_owned(),
            };
            let actual = types
                .arguments
                .get(index)
                .copied()
                .flatten()
                .cloned()
                .or_else(|| signature::field(&erased));
            let Some(mut actual) = actual else {
                return Ok(None);
            };
            if let Type::Primitive(code) = actual {
                let Some(wrapper) = boxed(code) else {
                    return Ok(None);
                };
                actual = wrapper;
            }
            let formal = if candidate.access & VARARGS != 0 && index + 1 >= method.formals.len() {
                match method.formals.last() {
                    Some(Type::Array(component))
                        if arguments.len() != method.formals.len()
                            || !matches!(&actual, Type::Array(component) if !matches!(component.as_ref(), Type::Primitive(_))) =>
                    {
                        component.as_ref()
                    }
                    Some(formal) => formal,
                    None => return Ok(None),
                }
            } else if let Some(formal) = method.formals.get(index) {
                formal
            } else {
                return Ok(None);
            };
            if !self.infer_from(source, &method.parameters, &mut inferred, formal, &actual)? {
                return Ok(None);
            }
        }
        if let (Some(scope), Some(constraints)) = (types.scope, types.lambda_constraints) {
            let mut pending = Vec::new();
            for &index in types.functional_arguments {
                let Some(formal) = method.formals.get(index) else { continue };
                if !formal.uses_type_variables() {
                    continue;
                }
                let Some(erasure) = formal.descriptor() else { continue };
                let mut ty = formal.clone();
                if !contextual.is_empty() || (candidate.access & STATIC == 0 && types.receiver.is_some()) {
                    let mut bindings = method.parameters.iter().enumerate()
                        .map(|(position, p)| {
                            let ty = contextual.get(position).cloned().flatten()
                                .unwrap_or_else(|| Type::Variable(p.name.clone()));
                            (p.name.clone(), Argument::Exact(ty))
                        })
                        .collect::<Vec<_>>();
                    if candidate.access & STATIC == 0 && let Some((receiver, receiver_type)) = types.receiver {
                        bindings.extend(self.member_type_bindings(
                            receiver, Some(receiver_type), candidate.method.declaring_class,
                        )?);
                    }
                    let refs = bindings.iter().map(|(name, arg)| (name.as_str(), arg)).collect::<Vec<_>>();
                    if let Some(specialized) = input_type(formal, &refs) {
                        ty = specialized;
                    }
                }
                let target = InvocationTypeArgument { ty, erasure };
                let Ok(function) = self.functional_method(scope.owner, &target, scope, &[]) else {
                    continue;
                };
                // For an unbound C::method the first functional parameter
                // supplies the receiver. It must be assignable to C, even
                // when C is itself a caller's type variable.
                if let Some(receiver) = types.reference_receiver.and_then(|site| site(index))
                    && let Some(InvocationTypeArgument { ty: Type::Variable(name), .. }) =
                        function.formals.first()
                    && let Some(position) = method.parameters.iter().position(|p| &p.name == name)
                    && !inferred.upper[position].contains(&receiver)
                {
                    inferred.upper[position].push(receiver);
                }
                pending.push((index, function));
            }
            // A lambda result can constrain another lambda's input. Reduce
            // those with known inputs first, independently of source order.
            // For a cycle with no inputs, make progress with the usual
            // explicit parameter constraints and erased trial types.
            while !pending.is_empty() {
                let ready = pending.iter().position(|(_, function)| {
                    function.formals.iter().all(|formal| {
                        method.parameters.iter().enumerate().all(|(i, p)| {
                            !inferred.lower[i].is_empty() || !formal.ty.mentions_variable(&p.name)
                        })
                    })
                }).unwrap_or(0);
                let (index, function) = pending.remove(ready);
                let mut inputs = Vec::new();
                for (parameter, bounds) in method.parameters.iter().zip(&inferred.lower) {
                    if function.formals.iter().any(|arg| arg.ty.mentions_variable(&parameter.name))
                        && let Some(ty) = self.resolve_lower_bounds(source, bounds)?
                    {
                        inputs.push((parameter.name.as_str(), Argument::Exact(ty)));
                    }
                }
                let bindings = inputs.iter().map(|(name, arg)| (*name, arg)).collect::<Vec<_>>();
                let constrained = inferred.lower.iter().map(|bounds| !bounds.is_empty()).collect::<Vec<_>>();
                let throws = function.exceptions.iter().map(|t| t.ty.clone()).collect::<Vec<_>>();
                for (expected, actual) in constraints(index, function, &bindings) {
                    // A nested explicit lambda parameter may supply a further
                    // lower bound even if a sibling argument already supplied one.
                    if matches!(expected, Type::Class { .. } | Type::Array(_))
                        && expected.uses_type_variables() && !actual.uses_type_variables()
                        && !self.infer_from(source, &method.parameters, &mut inferred, &expected, &actual)?
                    {
                        return Ok(None);
                    }
                    let exception = throws.contains(&expected);
                    let Type::Variable(name) = expected else { continue };
                    let Some(position) = method.parameters.iter().position(|p| p.name == name) else {
                        continue;
                    };
                    if (!exception && constrained[position]) || actual.uses_type_variables() {
                        continue;
                    }
                    let actual = match actual {
                        Type::Primitive(code) => {
                            let Some(wrapper) = boxed(code) else { continue };
                            wrapper
                        }
                        other => other,
                    };
                    inferred.lower[position].push(actual);
                }
            }
        }
        if inferred.upper.iter().any(|bounds| !bounds.is_empty()) {
            let equalities = self.upper_equalities(
                source,
                &method.parameters,
                inferred.upper.iter().map(|bounds| bounds.iter()),
            )?;
            for (index, equal) in equalities.into_iter().enumerate() {
                for ty in equal {
                    if !inferred.lower[index].contains(&ty) {
                        inferred.lower[index].push(ty.clone());
                    }
                    if !inferred.upper[index].contains(&ty) {
                        inferred.upper[index].push(ty);
                    }
                }
            }
        }
        inherit_lower_bounds(&method.parameters, &mut inferred.lower);
        // Incorporate dependent bounds before defaulting an unconstrained
        // variable. For G <: X <: F<X, Y>, the F supertype of G supplies Y.
        // Process each parameter once, including those first constrained by a
        // later parameter. Recursively projecting the results can diverge.
        let mut incorporated = vec![false; method.parameters.len()];
        loop {
            let mut changed = false;
            for (position, parameter) in method.parameters.iter().enumerate() {
                if incorporated[position] || inferred.lower[position].is_empty() {
                    continue;
                }
                incorporated[position] = true;
                for bound in &parameter.bounds {
                    let Type::Class { arguments, .. } = bound else { continue };
                    // C <: T <: A<T> and C extends B implements A<B> forces
                    // T to B even though we already have C as a lower bound.
                    let invariant_self = arguments.iter().any(|arg| {
                        matches!(arg, Argument::Exact(Type::Variable(name)) if *name == parameter.name)
                    });
                    if !invariant_self && !method.parameters.iter().enumerate().any(|(i, p)| {
                        inferred.lower[i].is_empty() && bound.mentions_variable(&p.name)
                    }) {
                        continue;
                    }
                    let mut projected = ArgumentBounds {
                        lower: vec![Vec::new(); method.parameters.len()],
                        upper: vec![Vec::new(); method.parameters.len()],
                    };
                    for actual in &inferred.lower[position] {
                        self.infer_from(source, &method.parameters, &mut projected, bound, actual)?;
                    }
                    for (i, values) in projected.lower.into_iter().enumerate() {
                        let slot = &mut inferred.lower[i];
                        if slot.is_empty() || (i == position && invariant_self) {
                            for value in values {
                                if !slot.contains(&value) {
                                    slot.push(value);
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
            inherit_lower_bounds(&method.parameters, &mut inferred.lower);
        }
        Ok(Some(inferred))
    }

    fn infer_from(
        &self,
        source: usize,
        parameters: &[signature::TypeParameter],
        inferred: &mut ArgumentBounds,
        formal: &Type,
        actual: &Type,
    ) -> anyhow::Result<bool> {
        match (formal, actual) {
            (Type::Variable(name), actual) => {
                let Some(index) = parameters
                    .iter()
                    .position(|parameter| &parameter.name == name)
                else {
                    return Ok(true);
                };
                if matches!(actual, Type::Primitive(_)) {
                    return Ok(false);
                }
                if !inferred.lower[index].contains(actual) {
                    inferred.lower[index].push(actual.clone());
                }
            }
            (Type::Array(formal), Type::Array(actual)) => {
                return self.infer_from(source, parameters, inferred, formal, actual);
            }
            (
                Type::Class {
                    name,
                    arguments: formals,
                    ..
                },
                Type::Class {
                    name: actual,
                    arguments,
                    ..
                },
            ) if !formals.is_empty() => {
                if let (Some(actual), Some(formal)) = (
                    self.class_from_descriptor(source, actual),
                    self.class_from_descriptor(source, name),
                ) && let Some(arguments) = self.project_arguments(actual, arguments, formal)?
                {
                    for (formal, argument) in formals.iter().zip(&arguments) {
                        match (formal, argument) {
                            (Argument::Exact(Type::Variable(name)), Argument::Extends(upper)) => {
                                if let Some(position) = parameters.iter().position(|p| &p.name == name)
                                    && !inferred.upper[position].contains(upper)
                                {
                                    inferred.upper[position].push(upper.clone());
                                }
                            }
                            (Argument::Exact(formal), Argument::Exact(argument))
                            | (
                                Argument::Extends(formal),
                                Argument::Exact(argument) | Argument::Extends(argument),
                            ) => {
                                if !self
                                    .infer_from(source, parameters, inferred, formal, argument)?
                                {
                                    return Ok(false);
                                }
                            }
                            (
                                Argument::Super(Type::Variable(name)),
                                Argument::Exact(limit) | Argument::Super(limit),
                            ) => {
                                if let Some(index) = parameters.iter().position(|p| &p.name == name)
                                    && !inferred.upper[index].contains(limit)
                                {
                                    inferred.upper[index].push(limit.clone());
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(true)
    }

    fn resolve_lower_bounds(&self, source: usize, bounds: &[Type]) -> anyhow::Result<Option<Type>> {
        let Some((first, rest)) = bounds.split_first() else {
            return Ok(None);
        };
        let mut result = first.clone();
        for bound in rest {
            if self.generic_bound(source, bound, &result)? {
                continue;
            }
            result = if self.generic_bound(source, &result, bound)? {
                bound.clone()
            } else {
                self.common_argument_type(source, &result, bound, &mut Vec::new())?
            };
        }
        Ok(Some(result))
    }

    fn common_argument_type(
        &self,
        source: usize,
        left: &Type,
        right: &Type,
        expanding: &mut Vec<(super::Class, Type, Type)>,
    ) -> anyhow::Result<Type> {
        use super::Class;

        if let (Type::Array(left), Type::Array(right)) = (left, right)
            && !matches!(
                (left.as_ref(), right.as_ref()),
                (Type::Primitive(_), _) | (_, Type::Primitive(_))
            )
        {
            return Ok(Type::Array(Box::new(
                self.common_argument_type(source, left, right, expanding)?,
            )));
        }

        // JLS 4.10.4: retain minimal common supertypes, including
        // unrelated interfaces. A previous pair may already be an intersection.
        let projected = |ty: &Type| -> anyhow::Result<Vec<(Class, Vec<Argument>)>> {
            let bounds = match ty {
                Type::Intersection(bounds) => bounds.as_slice(),
                other => std::slice::from_ref(other),
            };
            let mut seen = std::collections::HashSet::new();
            let mut types = Vec::new();
            for bound in bounds {
                let Type::Class {
                    name, arguments, ..
                } = bound
                else {
                    continue;
                };
                let Some(class) = self.class_from_descriptor(source, name) else {
                    continue;
                };
                for &(parent, _) in self.method_owners(class).iter() {
                    if seen.insert(parent)
                        && let Some(args) = self.project_arguments(class, arguments, parent)?
                    {
                        types.push((parent, args));
                    }
                }
            }
            Ok(types)
        };
        let right = projected(right)?;
        // JLS 4.10.4 intersects erased supertypes first. Different type
        // arguments on a common parent require a containing parameterization.
        // Eliminate non-minimal erased candidates *before* descending
        // into arguments. For A<T> extends I<A<A<T>>> projecting the
        // redundant I on every descent otherwise grows the type forever.
        let mut common = projected(left)?;
        common.retain(|(parent, _)| right.iter().any(|(other, _)| other == parent));
        let candidates = common.iter().map(|(class, _)| *class).collect::<Vec<_>>();
        common.retain(|(parent, _)| !candidates.iter().any(|other| {
            other != parent && (self.is_subclass(*other, *parent)
                || self.binary_name(*parent) == "java.lang.Object")
        }));
        for (parent, args) in &mut common {
            let parent = *parent;
            let (_, others) = right.iter().find(|(class, _)| *class == parent)
                .expect("common erased supertype");
            if args.len() != others.len() {
                args.clear();
            }
            for (arg, other) in args.iter_mut().zip(others) {
                if arg == other {
                    continue;
                }
                *arg = match (&*arg, other) {
                    (Argument::Super(a), Argument::Super(b) | Argument::Exact(b))
                    | (Argument::Exact(a), Argument::Super(b)) => {
                        if self.generic_bound(source, a, b)? {
                            Argument::Super(a.clone())
                        } else if self.generic_bound(source, b, a)? {
                            Argument::Super(b.clone())
                        } else {
                            Argument::Any
                        }
                    }
                    (Argument::Exact(a) | Argument::Extends(a),
                     Argument::Exact(b) | Argument::Extends(b))
                        if !expanding.iter().any(|(class, x, y)| *class == parent && x == a && y == b) => {
                        // Recursive projections such as Integer and Long
                        // both implementing Comparable<Self> end in <?>.
                        expanding.push((parent, a.clone(), b.clone()));
                        let upper = if self.generic_bound(source, a, b)? {
                            b.clone()
                        } else if self.generic_bound(source, b, a)? {
                            a.clone()
                        } else {
                            self.common_argument_type(source, a, b, expanding)?
                        };
                        expanding.pop();
                        if upper == Type::class("java/lang/Object") {
                            Argument::Any
                        } else {
                            Argument::Extends(upper)
                        }
                    }
                    _ => Argument::Any,
                };
            }
        }
        common.sort_by_key(|(class, _)| self.is_interface_class(*class));
        let mut bounds: Vec<_> = common
            .into_iter()
            .map(|(class, arguments)| Type::Class {
                owner: None,
                name: self.binary_name(class).replace('.', "/"),
                arguments,
            })
            .collect();
        if bounds.len() > 1 {
            return Ok(Type::Intersection(bounds));
        }
        if let Some(bound) = bounds.pop() {
            return Ok(bound);
        }
        Ok(Type::class("java/lang/Object"))
    }

    pub(in crate::java::compiler) fn invocation_erasure(
        &self,
        ty: &Type,
        arguments: &[InvocationTypeArgument],
        scope: Option<InvocationScope<'_>>,
    ) -> anyhow::Result<Option<String>> {
        match ty {
            Type::Variable(name) => {
                if let Some(argument) = arguments.iter().find(|argument| &argument.ty == ty) {
                    return Ok(Some(argument.erasure.clone()));
                }
                let Some(scope) = scope else {
                    return Ok(None);
                };
                if let Some(parameter) = scope
                    .parameters
                    .iter()
                    .find(|parameter| &parameter.name.text == name)
                {
                    let Some(bound) = parameter.bounds.first() else {
                        return Ok(Some("Ljava/lang/Object;".into()));
                    };
                    let source = self.declarations.ty(scope.owner).source;
                    return self
                        .erase_type(source, Some(scope.owner), bound, 0, scope.parameters)
                        .map(Some)
                        .map_err(|error| {
                            anyhow::anyhow!("invalid caller type variable erasure: {error:?}")
                        });
                }
                if scope.static_context {
                    return Ok(None);
                }
                self.erase_in_class(scope.owner, ty)
            }
            Type::Array(element) => Ok(self
                .invocation_erasure(element, arguments, scope)?
                .map(|element| format!("[{element}"))),
            _ => Ok(ty.descriptor()),
        }
    }

    // The instantiated descriptor must leave an argument assignable to the
    // declaration's JVM erasure, including when inference selected an intersection.
    fn intersection_formal_erasure(
        &self,
        source: usize,
        ty: &Type,
        erased: &str,
    ) -> Option<String> {
        match ty {
            Type::Intersection(bounds) => bounds
                .iter()
                .filter_map(Type::descriptor)
                .find(|bound| self.assignment_conversion(source, bound, erased).is_some()),
            Type::Array(element) => self
                .intersection_formal_erasure(source, element, erased.strip_prefix('[')?)
                .map(|component| format!("[{component}")),
            _ => None,
        }
    }
}

fn inherit_lower_bounds(parameters: &[signature::TypeParameter], lower: &mut [Vec<Type>]) {
    let mut dependencies = Vec::new();
    for (source, parameter) in parameters.iter().enumerate() {
        for bound in &parameter.bounds {
            if let Type::Variable(name) = bound
                && let Some(target) = parameters
                    .iter()
                    .position(|parameter| &parameter.name == name)
                && source != target
            {
                dependencies.push((source, target));
            }
        }
    }
    loop {
        let mut changed = false;
        for &(source, target) in &dependencies {
            let inherited: Vec<_> = lower[source]
                .iter()
                .filter(|ty| !lower[target].contains(ty))
                .cloned()
                .collect();
            changed |= !inherited.is_empty();
            lower[target].extend(inherited);
        }
        if !changed {
            break;
        }
    }
}

impl Resolver<'_, '_> {
    // JLS 18.2.5: the throws bound also arises from the function
    // type of a lambda or method reference passed to this invocation.
    fn has_throws_bound(
        &self,
        variable: &str,
        method: &MethodSignature,
        types: &InvocationTypes<'_>,
    ) -> bool {
        let is_parameter = |ty: &Type| matches!(ty, Type::Variable(name) if name == variable);
        if method.throws.iter().any(is_parameter) {
            return true;
        }
        let Some(scope) = types.scope else {
            return false;
        };
        types.functional_arguments.iter().any(|&index| {
            let Some(formal) = method.formals.get(index) else {
                return false;
            };
            let Some(erasure) = formal.descriptor() else {
                return false;
            };
            let target = InvocationTypeArgument {
                ty: formal.clone(),
                erasure,
            };
            self.functional_method(scope.owner, &target, scope, &[])
                .is_ok_and(|sam| {
                    sam.exceptions
                        .iter()
                        .any(|exception| is_parameter(&exception.ty))
                })
        })
    }

    fn default_type(
        &self,
        mut index: usize,
        method: &MethodSignature,
        solutions: &[Option<Type>],
        types: &InvocationTypes<'_>,
    ) -> Option<Type> {
        let parameters = &method.parameters;
        let parameter = &parameters[index];
        let exception_bound = parameter.bounds.iter().all(|bound| {
            matches!(bound, Type::Class { name, arguments, .. } if arguments.is_empty()
                && matches!(name.as_str(), "java/lang/Object" | "java/lang/Throwable" | "java/lang/Exception"))
        });
        if exception_bound && self.has_throws_bound(&parameter.name, method, types) {
            return Some(Type::class("java/lang/RuntimeException"));
        }
        // Follow direct variable bounds until we reach a solved or concrete type.
        // The limit also rejects a cycle in an invalid binary signature.
        for _ in 0..parameters.len() {
            let Some(Type::Variable(name)) = parameters[index].bounds.first() else {
                break;
            };
            index = parameters
                .iter()
                .position(|parameter| &parameter.name == name)?;
            if let Some(ty) = &solutions[index] {
                return Some(ty.clone());
            }
        }
        let bounds = &parameters[index].bounds;
        if bounds.is_empty() {
            return Some(Type::class("java/lang/Object"));
        }
        if let [bound] = bounds.as_slice()
            && !bound.uses_type_variables()
        {
            return Some(bound.clone());
        }
        // Retain every bound even if a recursive component cannot yet be
        // substituted. In Object & Comparable<? super T>, Object alone does
        // not satisfy the Comparable bound when null supplies no lower bound.
        let known = parameters.iter().zip(solutions)
            .filter_map(|(p, ty)| Some((p.name.as_str(), Argument::Exact(ty.clone()?))))
            .collect::<Vec<_>>();
        let bindings = known.iter().map(|(name, ty)| (*name, ty)).collect::<Vec<_>>();
        let mut resolved = bounds.iter().map(|bound| {
            bound.substitute(&bindings).or_else(|| match bound {
                Type::Class { name, .. } => Some(Type::class(name)),
                _ => None,
            })
        }).collect::<Option<Vec<_>>>()?;
        if resolved.len() == 1 {
            resolved.pop()
        } else {
            Some(Type::Intersection(resolved))
        }
    }
}

fn boxed(code: char) -> Option<Type> {
    WRAPPERS
        .iter()
        .find(|(primitive, _, _)| primitive.starts_with(code))
        .and_then(|(_, wrapper, _)| signature::field(wrapper))
}

fn invalid_signature(error: anyhow::Error) -> MethodLookupError {
    MethodLookupError::InvalidGenericSignature(format!("{error:#}"))
}
