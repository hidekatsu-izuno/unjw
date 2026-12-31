use super::{
    Argument, ArgumentType, Candidate, Instantiation, InvocationConversion, InvocationPhase,
    InvocationTypeArgument, InvocationTypes, MethodLookupError, Resolver, Type, boxed,
    invalid_signature, method_signature, signature,
};

#[derive(Clone, Copy)]
enum Relation {
    Equal,
    Below,
    Above,
}

#[derive(Default)]
struct TargetBounds {
    equal: Vec<Type>,
    upper: Vec<Type>,
    lower: Vec<Type>,
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler::resolve) fn refine_for_target(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        arguments: &[ArgumentType<'_>],
        types: &InvocationTypes<'_>,
        phase: InvocationPhase,
    ) -> Result<Option<(Instantiation, Vec<InvocationConversion>)>, MethodLookupError> {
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
                .map_err(invalid_signature)?
        {
            return Ok(None);
        }
        let Some(instantiation) = self
            .target_instantiation(source, candidate, arguments, types, target)
            .map_err(invalid_signature)?
        else {
            return Ok(None);
        };
        if !self
            .result_compatible(source, &instantiation, target)
            .map_err(invalid_signature)?
        {
            return Ok(None);
        }
        // Only the selected method is considered here. Target constraints
        // participate in invocation type inference, after applicability.
        let mut refined = candidate.clone();
        refined.instantiation = Some(instantiation.clone());
        match self.select_overload(&[refined], source, arguments, types.arguments) {
            Ok((_, selected_phase, conversions)) if phase == selected_phase => {
                Ok(Some((instantiation, conversions)))
            }
            Ok(_) | Err(MethodLookupError::NoApplicableMethod) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(in crate::java::compiler::resolve) fn result_compatible(
        &self,
        source: usize,
        instantiation: &Instantiation,
        target: &InvocationTypeArgument,
    ) -> anyhow::Result<bool> {
        let (_, result) =
            method_signature(&instantiation.descriptor).expect("validated invocation descriptor");
        if self
            .assignment_conversion(source, result, &target.erasure)
            .is_none()
            && !self.intersection_widens(source, instantiation.result.as_ref(), &target.erasure)
        {
            return Ok(false);
        }
        if let Some(result) = &instantiation.result {
            self.generic_assignment(source, result, &target.ty)
        } else {
            Ok(true)
        }
    }

    pub(in crate::java::compiler::resolve::methods) fn target_instantiation(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        arguments: &[ArgumentType<'_>],
        types: &InvocationTypes<'_>,
        target: &InvocationTypeArgument,
    ) -> anyhow::Result<Option<Instantiation>> {
        let Some(method) = self.candidate_signature(candidate)? else {
            return Ok(None);
        };
        let mut hints = method
            .parameters
            .iter()
            .map(|_| TargetBounds::default())
            .collect::<Vec<_>>();
        let target_type = match target.ty {
            Type::Primitive(code) => {
                let Some(boxed) = boxed(code) else {
                    return Ok(None);
                };
                boxed
            }
            _ => target.ty.clone(),
        };
        self.result_bounds(
            source,
            &method.parameters,
            &mut hints,
            &method.result,
            &target_type,
            Relation::Below,
        )?;
        let equalities = self.upper_equalities(
            source,
            &method.parameters,
            hints.iter().map(|hint| hint.upper.iter().chain(&hint.equal)),
        )?;
        for (hint, equal) in hints.iter_mut().zip(equalities) {
            hint.equal.extend(equal);
        }

        // Only after overload selection can the target type provide the
        // input types needed to attribute a lambda's checked exceptions.
        let contextual: Vec<_> = hints.iter().map(|hint| {
            hint.equal.first().or_else(|| hint.lower.first())
                .filter(|ty| !ty.uses_type_variables()).cloned()
        }).collect();
        let Some(known) = self.argument_bounds(source, candidate, &method, arguments, types, &contextual)?
        else {
            return Ok(None);
        };
        for (hint, limits) in hints.iter_mut().zip(known.upper) {
            hint.upper.extend(limits);
        }

        if let Some(trace) = types.trace {
            let lower: Vec<Vec<_>> = hints.iter().zip(&known.lower)
                .map(|(bounds, input)| input.iter().chain(&bounds.lower).cloned().collect())
                .collect();
            trace.record(candidate.method, true, &method.parameters, |index| {
                let bounds = &hints[index];
                (&bounds.upper, &lower[index], &bounds.equal)
            });
        }
        let mut solutions: Vec<_> = hints
            .iter()
            .map(|bounds| bounds.equal.first().cloned())
            .collect();
        let mut inferred = Vec::new();
        for (index, (known, bounds)) in known.lower.into_iter().zip(hints).enumerate() {
            let default = self.default_type(index, &method, &solutions, types);
            let only_upper = known.is_empty() && bounds.lower.is_empty() && bounds.equal.is_empty();
            let Some(mut ty) = self.choose_target_type(source, default, known, bounds)? else {
                return Ok(None);
            };
            // A generic result with no input constraints can satisfy both
            // its declared interface bound and an unrelated target interface.
            // Preserve the declaration's first bound for JVM erasure.
            if only_upper
                && let [declared] = method.parameters[index].bounds.as_slice()
                && let Some(scope) = types.scope
                && let (Type::Class { name: a, .. }, Type::Class { name: b, .. }) = (declared, &ty)
                && a != b
                && !declared.uses_type_variables()
                && [a, b].iter().all(|name| {
                    self.class_from_descriptor(source, name)
                        .is_some_and(|c| self.is_interface_class(c))
                })
                && !self.generic_bound(source, &ty, declared)?
            {
                if self.generic_bound(source, declared, &ty)? {
                    ty = declared.clone();
                } else {
                    let components = vec![declared.clone(), ty];
                    if self
                        .validate_intersection(scope.owner, &components)
                        .is_err()
                    {
                        return Ok(None);
                    }
                    ty = Type::Intersection(components);
                }
            }
            let erasure = if ty == target.ty {
                target.erasure.clone()
            } else if let Some(erasure) = self.invocation_erasure(&ty, &[], types.scope)? {
                erasure
            } else {
                return Ok(None);
            };
            solutions[index] = Some(ty.clone());
            inferred.push(InvocationTypeArgument { ty, erasure });
        }
        self.instantiate(source, candidate, method, &inferred, types)
    }

    // JLS 18.3.1. For X <: List<T> and X <: ArrayList<String>, the two
    // List supertypes must agree on T. An upper bound can come from either
    // a contravariant parameter or the target of a poly invocation.
    pub(super) fn upper_equalities<'a>(
        &self,
        source: usize,
        parameters: &[signature::TypeParameter],
        limits: impl Iterator<Item = impl Iterator<Item = &'a Type>>,
    ) -> anyhow::Result<Vec<Vec<Type>>> {
        let mut projected = parameters.iter().map(|_| TargetBounds::default()).collect::<Vec<_>>();
        for (parameter, limits) in parameters.iter().zip(limits) {
            for limit in limits {
                if !matches!(limit, Type::Class { .. }) || limit.uses_type_variables() {
                    continue;
                }
                for declared in &parameter.bounds {
                    if matches!(declared, Type::Class { .. }) && declared.uses_type_variables() {
                        self.result_bounds(
                            source, parameters, &mut projected, declared, limit, Relation::Above,
                        )?;
                    }
                }
            }
        }
        Ok(projected.into_iter().map(|bounds| bounds.equal).collect())
    }

    fn result_bounds(
        &self,
        source: usize,
        parameters: &[signature::TypeParameter],
        hints: &mut [TargetBounds],
        result: &Type,
        target: &Type,
        relation: Relation,
    ) -> anyhow::Result<()> {
        match (result, target) {
            (Type::Variable(name), ty) => {
                if let Some(index) = parameters
                    .iter()
                    .position(|parameter| &parameter.name == name)
                {
                    let bounds = &mut hints[index];
                    let entries = match relation {
                        Relation::Equal => &mut bounds.equal,
                        Relation::Below => &mut bounds.upper,
                        Relation::Above => &mut bounds.lower,
                    };
                    entries.push(ty.clone());
                }
            }
            (Type::Array(result), Type::Array(target)) => {
                self.result_bounds(source, parameters, hints, result, target, relation)?;
            }
            (
                Type::Class {
                    name: result_name,
                    arguments: result,
                    ..
                },
                Type::Class {
                    name: target_name,
                    arguments: target,
                    ..
                },
            ) => {
                let projected_result;
                let projected_target;
                let (result, target) = if result_name == target_name {
                    (result.as_slice(), target.as_slice())
                } else {
                    let (Some(result_class), Some(target_class)) = (
                        self.class_from_descriptor(source, result_name),
                        self.class_from_descriptor(source, target_name),
                    ) else {
                        return Ok(());
                    };
                    match relation {
                        Relation::Equal => return Ok(()),
                        Relation::Below => {
                            projected_result =
                                self.project_arguments(result_class, result, target_class)?;
                            (
                                projected_result.as_deref().unwrap_or(&[]),
                                target.as_slice(),
                            )
                        }
                        Relation::Above => {
                            projected_target =
                                self.project_arguments(target_class, target, result_class)?;
                            (
                                result.as_slice(),
                                projected_target.as_deref().unwrap_or(&[]),
                            )
                        }
                    }
                };
                for (result, target) in result.iter().zip(target) {
                    if let Some((result, target, relation)) =
                        constrain_arguments(result, target, relation)
                    {
                        self.result_bounds(source, parameters, hints, result, target, relation)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn choose_target_type(
        &self,
        source: usize,
        default: Option<Type>,
        known: Vec<Type>,
        hints: TargetBounds,
    ) -> anyhow::Result<Option<Type>> {
        if let Some(ty) = hints.equal.first() {
            return Ok(hints
                .equal
                .iter()
                .all(|other| other == ty)
                .then(|| ty.clone()));
        }
        let common = self.resolve_lower_bounds(source, &known)?;
        for candidate in common
            .iter()
            .chain(&known)
            .chain(hints.lower.iter())
            .chain(&hints.upper)
            .cloned()
            .chain(default)
        {
            if matches!(candidate, Type::Primitive(_)) {
                continue;
            }
            let mut fits = true;
            for lower in known.iter().chain(&hints.lower) {
                fits &= self.generic_bound(source, lower, &candidate)?;
            }
            for upper in &hints.upper {
                fits &= self.generic_bound(source, &candidate, upper)?;
            }
            if fits {
                return Ok(Some(candidate));
            }
        }
        Ok(None)
    }
}

fn constrain_arguments<'a>(
    result: &'a Argument,
    target: &'a Argument,
    relation: Relation,
) -> Option<(&'a Type, &'a Type, Relation)> {
    use Argument::{Exact, Extends, Super};
    use Relation::{Above, Below, Equal};

    match (relation, result, target) {
        (Equal, Exact(result), Exact(target))
        | (Equal, Extends(result), Extends(target))
        | (Equal, Super(result), Super(target))
        | (_, Exact(result), Exact(target)) => Some((result, target, Equal)),
        (Below, Exact(result) | Extends(result), Extends(target))
        | (Above, Super(result), Exact(target) | Super(target)) => Some((result, target, Below)),
        (Below, Exact(result) | Super(result), Super(target))
        | (Above, Extends(result), Exact(target) | Extends(target)) => {
            Some((result, target, Above))
        }
        _ => None,
    }
}
