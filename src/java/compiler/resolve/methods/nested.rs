use super::{
    ArgumentType, Candidate, Instantiation, InvocationConversion, InvocationPhase,
    InvocationTypeArgument, InvocationTypes, InvocationValue, JvmType, MethodBinding,
    MethodLookupError, MethodQualifier, Resolver, STATIC, TypeId, VARARGS, formal_at,
    method_signature,
};
use crate::java::compiler::signature::{Argument, Type, field as signature_type};

pub(in crate::java::compiler::resolve) struct Matched<T> {
    pub(in crate::java::compiler::resolve) arguments: Vec<InvocationValue>,
    pub(in crate::java::compiler::resolve) nested: Vec<Option<T>>,
    pub(in crate::java::compiler::resolve) conversions: Vec<InvocationConversion>,
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn resolve_nested_invocation<T: super::PolyArgument>(
        &self,
        context: TypeId,
        (qualifier, name): (MethodQualifier, &str),
        (baseline, poly): (&[InvocationValue], &[bool]),
        types: InvocationTypes<'_>,
        mut attribute: impl FnMut(
            usize,
            &InvocationTypeArgument,
            InvocationPhase,
        ) -> Option<(InvocationValue, T)>,
    ) -> Result<(MethodBinding, Vec<Option<T>>), MethodLookupError> {
        let source = self.declarations.ty(context).source;
        let (candidates, static_context) =
            self.invocation_candidates(context, qualifier, name, types.receiver.map(|(_, ty)| ty))?;
        let (candidate, phase, matched, alternatives) = self.select_nested_overload(
            source,
            candidates,
            (baseline, poly),
            &types,
            &mut attribute,
        )?;
        let refined = self.refine_nested_target(
            source,
            &candidate,
            (baseline, poly),
            &types,
            phase,
            &matched.arguments,
            &mut attribute,
        )?;
        let (matched, instantiation) = match refined {
            Some((matched, instantiation)) => (matched, Some(instantiation)),
            None => (matched, None),
        };
        let refined =
            instantiation.map(|instantiation| (instantiation, matched.conversions.clone()));
        let binding = self.finish_invocation(
            (context, qualifier),
            name,
            static_context,
            (&candidate, &alternatives),
            (phase, matched.conversions),
            refined,
        )?;
        Ok((binding, matched.nested))
    }

    pub(in crate::java::compiler::resolve) fn select_nested_overload<'a, T: super::PolyArgument>(
        &self,
        source: usize,
        candidates: Vec<Candidate<'a>>,
        (baseline, poly): (&[InvocationValue], &[bool]),
        types: &InvocationTypes<'_>,
        attribute: &mut impl FnMut(
            usize,
            &InvocationTypeArgument,
            InvocationPhase,
        ) -> Option<(InvocationValue, T)>,
    ) -> Result<
        (
            Candidate<'a>,
            InvocationPhase,
            Matched<T>,
            Vec<Candidate<'a>>,
        ),
        MethodLookupError,
    > {
        let mut standalone: Vec<_> = baseline.iter().map(InvocationValue::argument).collect();
        let mut factories = Vec::new();
        // A parameterless poly call has no input constraints. Its standalone
        // default (often Object) must not widen a sibling argument's bound.
        // Re-attribute the call below against each instantiated formal.
        for (index, method) in types.argument_methods.iter().enumerate() {
            if poly[index]
                && let Some(id) = method
                && let Some(signature) = self.method_generic_signature(*id).map_err(signature_error)?
                && signature.formals.is_empty()
            {
                factories.push(index);
            }
        }
        // If every input is a factory, their return types are the only
        // information available. For id(emptyList()) the result must still
        // be a List, even before an assignment supplies its element type.
        if factories.len() < standalone.len() {
            for &index in &factories {
                standalone[index] = ArgumentType::Null;
            }
        }
        let unconstrained = omit_poly(&standalone, poly);
        // A chain of generic calls ending in an empty diamond creation
        // supplies provisional type arguments only. Keep the constraints
        // from siblings whose inputs actually fixed their result types.
        let mut siblings = standalone.clone();
        if let Some(independent) = types.input_independent {
            for (index, arg) in siblings.iter_mut().enumerate() {
                if poly[index] && independent(index) {
                    *arg = ArgumentType::Null;
                }
            }
        }
        let mut alternatives = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            // JLS 15.12.2.1: an overload of the wrong arity cannot
            // participate in applicability or prevent target inference
            // for the only remaining declaration.
            let (formals, _) =
                method_signature(candidate.invocation_descriptor()).expect("validated descriptor");
            if baseline.len() != formals.len()
                && (candidate.access & VARARGS == 0 || baseline.len() + 1 < formals.len())
            {
                continue;
            }
            let mut primary = vec![candidate.clone()];
            self.instantiate_candidates(source, &mut primary, &standalone, types)?;
            if types.explicit.is_empty() && candidate.generic {
                let partial = (siblings != standalone && siblings != unconstrained).then_some(&siblings);
                for inputs in partial.into_iter().chain([&unconstrained]) {
                    let mut fallback = vec![candidate.clone()];
                    self.instantiate_candidates(source, &mut fallback, inputs, types)?;
                    if let Some(fallback) = fallback.pop()
                        && fallback.instantiation.is_some()
                        && !primary
                            .iter()
                            .any(|candidate| candidate.instantiation == fallback.instantiation)
                    {
                        primary.push(fallback);
                    }
                }
            }
            alternatives.push(primary);
        }

        use InvocationPhase::{Loose, Strict, VariableArity};
        for phase in [Strict, Loose, VariableArity] {
            let mut candidates = Vec::new();
            let mut matches = Vec::new();
            for alternatives in &alternatives {
                for candidate in alternatives {
                    if let Some(matched) = self.match_nested_arguments(
                        source,
                        candidate,
                        (baseline, poly),
                        types,
                        phase,
                        attribute,
                    )? {
                        candidates.push(candidate.clone());
                        matches.push(matched);
                        break;
                    }
                    // A provisional Object in an invariant position can
                    // overconstrain a producer. For example, given a target
                    // Function<? super List<A>, ? extends Collection<U>>,
                    // identity() needs the input bound first. Its List<A>
                    // result then constrains U through Collection<A>.
                    // Recheck the full target after inferring those bounds.
                    if (!types.deferred_calls.is_empty() || !factories.is_empty())
                        && types.explicit.is_empty()
                        && candidate.generic
                        && let Some(sig) = self.candidate_signature(candidate).map_err(signature_error)?
                        && let Some(original) = &candidate.instantiation
                    {
                        let mut values = baseline.to_vec();
                        let mut changed = false;
                        for &i in types.deferred_calls.iter().chain(&factories) {
                            let Some(Type::Class { arguments: declared, .. }) = sig.formals.get(i) else { continue };
                            let Some(Some(mut ty)) = original.formals.get(i).cloned() else { continue };
                            let Type::Class { arguments, .. } = &mut ty else { continue };
                            let mut found = false;
                            for (arg, slot) in declared.iter().zip(arguments) {
                                match (arg, &sig.result) {
                                    (Argument::Exact(Type::Variable(name)), Type::Variable(result))
                                        if name == result && original.result.as_ref() == Some(&Type::class("java/lang/Object")) =>
                                    {
                                        *slot = Argument::Any;
                                        found = true;
                                    }
                                    (Argument::Extends(Type::Class { arguments: pattern, .. }), _) => {
                                        // Keep the enclosing bound: Collection<?> excludes
                                        // Object, while a bare ? permits identity<Object>()
                                        // and loses the only evidence for the element type.
                                        let Argument::Extends(Type::Class { arguments: actual, .. }) = slot
                                        else { continue };
                                        for (param, value) in pattern.iter().zip(actual) {
                                            let (Argument::Exact(t) | Argument::Extends(t) | Argument::Super(t)) = param
                                            else { continue };
                                            if sig.parameters.iter().any(|p| t.mentions_variable(&p.name)) {
                                                *value = Argument::Any;
                                                found = true;
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            if !found { continue; }
                            let Some(erasure) = ty.descriptor() else { continue };
                            if let Some((value, _)) = attribute(i, &InvocationTypeArgument { ty, erasure }, phase) {
                                values[i] = value;
                                changed = true;
                            }
                        }
                        if !changed { continue; }
                        let actual = values.iter().map(InvocationValue::argument).collect::<Vec<_>>();
                        let generic = values.iter().map(|v| v.generic_type.as_ref()).collect::<Vec<_>>();
                        let updated = InvocationTypes { arguments: &generic, ..*types };
                        let mut retry = vec![candidate.clone()];
                        retry[0].instantiation = None;
                        self.instantiate_candidates(source, &mut retry, &actual, &updated)?;
                        if let Some(refined) = retry.pop()
                            && refined.instantiation.is_some()
                            && let Some(matched) = self.match_nested_arguments(
                                source, &refined, (baseline, poly), types, phase, attribute,
                            )?
                        {
                            candidates.push(refined);
                            matches.push(matched);
                            break;
                        }
                    }
                }
            }
            if candidates.is_empty() {
                continue;
            }
            let applicable: Vec<_> = (0..candidates.len()).collect();
            let chosen = self.most_specific(
                source,
                &candidates,
                &applicable,
                baseline.len(),
                phase,
                |left, right, index| {
                    let argument = |candidate: usize| {
                        matches[candidate]
                            .nested
                            .get(index)
                            .and_then(Option::as_ref)
                    };
                    match (argument(left), argument(right)) {
                        (Some(a), Some(b)) => a.more_specific_than(b),
                        _ => false,
                    }
                },
            )?;
            return Ok((
                candidates.swap_remove(chosen),
                phase,
                matches.swap_remove(chosen),
                candidates,
            ));
        }
        // An implicitly typed lambda may need the invocation target to
        // type-check its body (e.g. map(x -> x.trim()) assigned to List<String>).
        // Only retry when the declaration is unique: the assignment context
        // must never select between overloads.
        if let [single] = alternatives.as_slice()
            && let Some(candidate) = single.first()
            && candidate.generic
            && types.explicit.is_empty()
            && let Some(target) = types.target
            && let Some(inferred) = self
                .target_instantiation(source, candidate, &unconstrained, types, target)
                .map_err(signature_error)?
            && !single
                .iter()
                .any(|c| c.instantiation.as_ref() == Some(&inferred))
            && self
                .result_compatible(source, &inferred, target)
                .map_err(signature_error)?
        {
            let mut refined = candidate.clone();
            refined.instantiation = Some(inferred);
            for phase in [Strict, Loose, VariableArity] {
                if let Some(matched) = self.match_nested_arguments(
                    source,
                    &refined,
                    (baseline, poly),
                    types,
                    phase,
                    attribute,
                )? {
                    return Ok((refined, phase, matched, Vec::new()));
                }
            }
        }
        Err(MethodLookupError::NoApplicableMethod)
    }

    fn match_nested_arguments<T>(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        (baseline, poly): (&[InvocationValue], &[bool]),
        types: &InvocationTypes<'_>,
        phase: InvocationPhase,
        attribute: &mut impl FnMut(
            usize,
            &InvocationTypeArgument,
            InvocationPhase,
        ) -> Option<(InvocationValue, T)>,
    ) -> Result<Option<Matched<T>>, MethodLookupError> {
        let variable = phase == InvocationPhase::VariableArity;
        let (formals, _) =
            method_signature(candidate.invocation_descriptor()).expect("validated descriptor");
        if if variable {
            candidate.access & VARARGS == 0
                || formals.is_empty()
                || baseline.len() + 1 < formals.len()
        } else {
            baseline.len() != formals.len()
        } {
            return Ok(None);
        }
        let owner = candidate.method.declaring_class;
        let method = self
            .candidate_signature(candidate)
            .map_err(signature_error)?;
        let mut arguments = Vec::new();
        let mut nested = Vec::new();
        for (index, (baseline, &is_poly)) in baseline.iter().zip(poly).enumerate() {
            let Some(formal_desc) = formal_at(&formals, index, variable) else {
                return Ok(None);
            };
            let position = if variable {
                index.min(formals.len() - 1)
            } else {
                index
            };
            let formal_type = match &candidate.instantiation {
                Some(value) => value.formals.get(position).and_then(Clone::clone),
                None => {
                    let ty = method
                        .as_ref()
                        .and_then(|method| method.formals.get(position))
                        .cloned();
                    match (ty, types.receiver) {
                        (Some(ty), Some((receiver, receiver_type)))
                            if candidate.access & STATIC == 0 =>
                        {
                            let (receiver, receiver_type) = self.intersection_member_bound(
                                source,
                                (receiver, Some(receiver_type)),
                                owner,
                            );
                            self.specialize_member_type(receiver, receiver_type, owner, ty)
                                .map_err(signature_error)?
                        }
                        (ty, _) => ty,
                    }
                }
            };
            let formal_type = if variable && position == formals.len() - 1 {
                match formal_type {
                    Some(Type::Array(component)) => Some(*component),
                    _ => None,
                }
            } else {
                formal_type
            };
            let erasure = formal_type
                .as_ref()
                .and_then(Type::descriptor)
                .unwrap_or_else(|| formal_desc.into());
            if is_poly && phase == InvocationPhase::Strict && !erasure.starts_with(['L', '[']) {
                return Ok(None);
            }
            let ty = formal_type
                .or_else(|| signature_type(&erasure))
                .expect("validated formal type");
            let target = InvocationTypeArgument { ty, erasure };
            let (value, invocation) = if is_poly {
                let Some((value, invocation)) = attribute(index, &target, phase) else {
                    return Ok(None);
                };
                (value, Some(invocation))
            } else {
                (baseline.clone(), None)
            };
            let module = self.source_module(source);
            if self
                .invocation_conversion(
                    JvmType {
                        descriptor: &value.descriptor,
                        module,
                    },
                    JvmType {
                        descriptor: &target.erasure,
                        module,
                    },
                    phase != InvocationPhase::Strict,
                )
                .is_none()
                && !self.intersection_widens(source, value.generic_type.as_ref(), &target.erasure)
            {
                return Ok(None);
            }
            let erased;
            let actual = if let Some(ty) = &value.generic_type {
                Some(ty)
            } else {
                erased = signature_type(&value.descriptor);
                erased.as_ref()
            };
            if let Some(actual) = actual
                && !self
                    .generic_invocation_assignment(source, actual, &target.ty)
                    .map_err(signature_error)?
            {
                return Ok(None);
            }
            arguments.push(value);
            nested.push(invocation);
        }
        let actual: Vec<_> = arguments.iter().map(InvocationValue::argument).collect();
        let descriptors = self.argument_jvm_types(source, &actual)?;
        let descriptors: Vec<_> = descriptors
            .iter()
            .map(|(descriptor, module)| JvmType { descriptor, module })
            .collect();
        let conversions = self.applicable_invocation(
            source,
            candidate,
            &descriptors,
            &arguments
                .iter()
                .map(|value| value.generic_type.as_ref())
                .collect::<Vec<_>>(),
            phase,
        )?;
        Ok(conversions.map(|conversions| Matched {
            arguments,
            nested,
            conversions,
        }))
    }

    pub(in crate::java::compiler::resolve) fn refine_nested_target<T>(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        (baseline, poly): (&[InvocationValue], &[bool]),
        types: &InvocationTypes<'_>,
        phase: InvocationPhase,
        arguments: &[InvocationValue],
        attribute: &mut impl FnMut(
            usize,
            &InvocationTypeArgument,
            InvocationPhase,
        ) -> Option<(InvocationValue, T)>,
    ) -> Result<Option<(Matched<T>, Instantiation)>, MethodLookupError> {
        let Some(target) = types.target else {
            return Ok(None);
        };
        let Some(original) = &candidate.instantiation else {
            return Ok(None);
        };
        if !candidate.generic
            || !types.explicit.is_empty()
            || self
                .result_compatible(source, original, target)
                .map_err(signature_error)?
        {
            return Ok(None);
        }
        let actual: Vec<_> = arguments.iter().map(InvocationValue::argument).collect();
        let mut unconstrained = omit_poly(&actual, poly);
        // For <A, B extends A> B, a value feeding A also limits B. When
        // retrying target inference, retain this upper bound even if the
        // value itself came from a poly call. Otherwise the retry can
        // invent an unrelated B by defaulting A back to Object.
        if let Some(signature) = self.candidate_signature(candidate).map_err(signature_error)?
            && let Type::Variable(result) = &signature.result
            && let Some(parameter) = signature.parameters.iter().find(|p| p.name == *result)
        {
            for bound in &parameter.bounds {
                if let Type::Variable(upper) = bound {
                    for (index, formal) in signature.formals.iter().enumerate().take(actual.len()) {
                        if formal.mentions_variable(upper) {
                            unconstrained[index] = actual[index];
                        }
                    }
                }
            }
        }
        let generic_arguments: Vec<_> = arguments
            .iter()
            .map(|value| value.generic_type.as_ref())
            .collect();
        let matched_types = InvocationTypes {
            arguments: &generic_arguments,
            ..*types
        };
        for arguments in [&actual, &unconstrained] {
            let Some(instantiation) = self
                .target_instantiation(source, candidate, arguments, &matched_types, target)
                .map_err(signature_error)?
            else {
                continue;
            };
            if !self
                .result_compatible(source, &instantiation, target)
                .map_err(signature_error)?
            {
                continue;
            }
            let mut refined = candidate.clone();
            refined.instantiation = Some(instantiation.clone());
            if let Some(matched) = self.match_nested_arguments(
                source,
                &refined,
                (baseline, poly),
                types,
                phase,
                attribute,
            )? {
                return Ok(Some((matched, instantiation)));
            }
        }
        Ok(None)
    }
}

fn omit_poly<'a>(arguments: &[ArgumentType<'a>], poly: &[bool]) -> Vec<ArgumentType<'a>> {
    arguments
        .iter()
        .zip(poly)
        .map(|(&argument, &poly)| if poly { ArgumentType::Null } else { argument })
        .collect()
}

fn signature_error(error: anyhow::Error) -> MethodLookupError {
    MethodLookupError::InvalidGenericSignature(format!("{error:#}"))
}
