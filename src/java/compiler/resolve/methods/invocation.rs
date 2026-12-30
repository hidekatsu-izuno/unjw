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

impl Resolver<'_, '_> {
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
                        || signature.result.uses_type_variables())))
            {
                candidate.instantiation = self
                    .instantiate(source, &candidate, signature, &[], types)
                    .map_err(invalid_signature)?;
            }
            candidates.push(candidate);
        }
        Ok(())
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
        let mut bindings = method
            .parameters
            .iter()
            .zip(arguments)
            .map(|(parameter, argument)| {
                (parameter.name.clone(), Argument::Exact(argument.ty.clone()))
            })
            .collect::<Vec<_>>();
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
            .map(|ty| ty.substitute(&bindings))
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
                    .generic_assignment(source, actual, formal)
                    .map_err(invalid_signature)?
            {
                return Ok(false);
            }
        }
        Ok(true)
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
        let Some(inferred) = self.argument_bounds(source, candidate, method, arguments, types)?
        else {
            return Ok(None);
        };
        let mut solutions = inferred
            .iter()
            .map(|bounds| self.resolve_lower_bounds(source, bounds))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut resolved = Vec::with_capacity(inferred.len());
        for index in 0..method.parameters.len() {
            let Some(ty) = solutions[index]
                .clone()
                .or_else(|| default_type(index, method, &solutions))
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
    ) -> anyhow::Result<Option<Vec<Vec<Type>>>> {
        let mut inferred = vec![Vec::new(); method.parameters.len()];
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
        inherit_lower_bounds(&method.parameters, &mut inferred);
        Ok(Some(inferred))
    }

    fn infer_from(
        &self,
        source: usize,
        parameters: &[signature::TypeParameter],
        inferred: &mut [Vec<Type>],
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
                if !inferred[index].contains(actual) {
                    inferred[index].push(actual.clone());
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
                        if let (
                            Argument::Exact(formal) | Argument::Extends(formal),
                            Argument::Exact(argument),
                        ) = (formal, argument)
                            && !self.infer_from(source, parameters, inferred, formal, argument)?
                        {
                            return Ok(false);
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
                self.common_argument_type(source, &result, bound)?
            };
        }
        Ok(Some(result))
    }

    fn common_argument_type(
        &self,
        source: usize,
        left: &Type,
        right: &Type,
    ) -> anyhow::Result<Type> {
        use super::Class;

        if let (Type::Array(left), Type::Array(right)) = (left, right)
            && !matches!(
                (left.as_ref(), right.as_ref()),
                (Type::Primitive(_), _) | (_, Type::Primitive(_))
            )
        {
            return Ok(Type::Array(Box::new(
                self.common_argument_type(source, left, right)?,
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
        let common: Vec<_> = projected(left)?
            .into_iter()
            .filter(|entry| right.contains(entry))
            .collect();
        let mut minimal: Vec<_> = common
            .iter()
            .filter(|(parent, _)| {
                !common.iter().any(|(other, _)| {
                    other != parent
                        && (self.is_subclass(*other, *parent)
                            || self.binary_name(*parent) == "java.lang.Object")
                })
            })
            .collect();
        minimal.sort_by_key(|(class, _)| self.is_interface_class(*class));
        let mut bounds: Vec<_> = minimal
            .into_iter()
            .map(|(class, arguments)| Type::Class {
                owner: None,
                name: self.binary_name(*class).replace('.', "/"),
                arguments: arguments.clone(),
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

    pub(super) fn invocation_erasure(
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

fn default_type(
    mut index: usize,
    method: &MethodSignature,
    solutions: &[Option<Type>],
) -> Option<Type> {
    let parameters = &method.parameters;
    let parameter = &parameters[index];
    if method.throws.iter().any(|ty| matches!(ty, Type::Variable(name) if name == &parameter.name))
        && parameter.bounds.iter().all(|bound| {
            matches!(bound, Type::Class { name, arguments, .. } if arguments.is_empty()
                && matches!(name.as_str(), "java/lang/Object" | "java/lang/Throwable" | "java/lang/Exception"))
        })
    {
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
    match parameters[index].bounds.first() {
        Some(ty) if !ty.uses_type_variables() => Some(ty.clone()),
        Some(Type::Class { name, .. }) => Some(Type::class(name)),
        None => Some(Type::class("java/lang/Object")),
        _ => None,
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
