use anyhow::{Context, Result, ensure};

use crate::java::compiler::signature::{self, TypeParameter};

use super::{
    ABSTRACT, Argument, Class, FINAL, GenericMethod, GenericType, HashSet, PRIVATE, PROTECTED,
    PUBLIC, Resolver, STATIC, TypeId, can_inherit, method_signature,
};

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn override_bridges(
        &self,
        owner: TypeId,
        name: &str,
        (descriptor, signature): (&str, Option<&str>),
        access: u16,
        exceptions: &[String],
        requires_override: bool,
        check_deprecation: bool,
    ) -> Result<(Vec<String>, Option<usize>)> {
        let mut deprecated_override = None;
        let class = Class::Source(owner);
        let source = self.declarations.ty(owner).source;
        let receiver = self.source_class_type(owner);
        let own_signature = signature
            .map(|text| signature::method(text).context("invalid override signature"))
            .transpose()?;
        let actual = OverrideTypes::new(
            descriptor,
            own_signature.as_ref(),
            self.member_type_bindings(class, Some(&receiver), class)?,
        )?;
        let package = self.package(class);
        let module = self.module(class);
        let mut pending = vec![(class, true)];
        let mut seen = HashSet::new();
        let mut bridges = Vec::new();
        let mut found = false;
        while let Some((parent, package_chain)) = pending.pop() {
            if !seen.insert((parent, package_chain)) {
                continue;
            }
            pending.extend(self.direct_supertypes(parent).into_iter().map(|ancestor| {
                (
                    ancestor,
                    package_chain
                        && self.package(ancestor) == package
                        && self.module(ancestor) == module,
                )
            }));
            if class == parent {
                continue;
            }
            for candidate in self
                .declared_methods(parent, class, name)
                .map_err(|error| {
                    anyhow::anyhow!("cannot resolve inherited method {name}: {error:?}")
                })?
            {
                if candidate.access & (STATIC | PRIVATE) != 0
                    || !can_inherit(class, parent, candidate.access, package_chain)
                {
                    continue;
                }
                let signature = self.method_generic_signature(candidate.method)?;
                let inherited = OverrideTypes::new(
                    &candidate.descriptor,
                    signature.as_ref(),
                    self.member_type_bindings(class, Some(&receiver), parent)?,
                )?;
                if !actual.subsignature_of(&inherited, self, owner)? {
                    continue;
                }
                if check_deprecation && deprecated_override.is_none()
                    && self.deprecated_method_use(owner, candidate.method)
                    && let Some(own) = self.declared_methods(class, class, name)
                        .map_err(|error| anyhow::anyhow!("cannot resolve {name}: {error:?}"))?
                        .into_iter().find(|own| own.descriptor == descriptor)
                {
                    deprecated_override = Some(own.method.position);
                }
                found = true;
                let (_, result) =
                    method_signature(descriptor).context("invalid override descriptor")?;
                let (_, parent_result) = method_signature(&candidate.descriptor)
                    .context("invalid inherited descriptor")?;
                let expected = inherited
                    .erase(self, owner, &inherited.result)?
                    .unwrap_or_else(|| parent_result.to_owned());
                let covariant = result.starts_with(['L', '['])
                    && expected.starts_with(['L', '['])
                    && self
                        .assignment_conversion(source, result, &expected)
                        .is_some();
                ensure!(
                    actual.result == inherited.result || result == expected || covariant,
                    "incompatible result in override of {name}"
                );
                ensure!(
                    candidate.access & FINAL == 0,
                    "cannot override final method {name}"
                );
                ensure!(
                    candidate.access & PUBLIC == 0 || access & PUBLIC != 0,
                    "override of {name} must be public"
                );
                ensure!(
                    candidate.access & PROTECTED == 0 || access & (PUBLIC | PROTECTED) != 0,
                    "override of {name} must be public or protected"
                );
                if !exceptions.is_empty() {
                    let accepted = self
                        .method_exceptions(candidate.method)?
                        .into_iter()
                        .map(|exception| {
                            let resolved = match inherited.specialize(&exception.ty) {
                                Some(ty) => inherited.erase(self, owner, &ty)?,
                                None => None,
                            };
                            Ok(resolved.unwrap_or(exception.erasure))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    for exception in exceptions {
                        let descriptor = format!("L{exception};");
                        let subtype = |parent| {
                            self.assignment_conversion(source, &descriptor, parent)
                                .is_some()
                        };
                        ensure!(
                            subtype("Ljava/lang/RuntimeException;")
                                || subtype("Ljava/lang/Error;")
                                || accepted.iter().any(|parent| subtype(parent)),
                            "override of {name} cannot declare checked exception {exception}"
                        );
                    }
                }
                if descriptor != candidate.descriptor
                    && !bridges
                        .iter()
                        .any(|entry| entry == candidate.descriptor.as_ref())
                {
                    bridges.push(candidate.descriptor.into_owned());
                }
            }
        }

        if requires_override
            && self.is_interface_class(class)
            && let Some(object) = self.binary_parent(module, "java.lang.Object")
        {
            for candidate in self
                .declared_methods(object, class, name)
                .map_err(|error| {
                    anyhow::anyhow!("cannot resolve Object method {name}: {error:?}")
                })?
            {
                if candidate.access & (PUBLIC | STATIC) != PUBLIC {
                    continue;
                }
                let inherited = OverrideTypes::new(
                    &candidate.descriptor,
                    self.method_generic_signature(candidate.method)?.as_ref(),
                    Vec::new(),
                )?;
                if actual.subsignature_of(&inherited, self, owner)?
                    || inherited.subsignature_of(&actual, self, owner)?
                {
                    ensure!(
                        access & ABSTRACT != 0 && candidate.access & FINAL == 0,
                        "an interface cannot override Object.{name} with this declaration"
                    );
                    let (_, result) =
                        method_signature(descriptor).context("invalid method descriptor")?;
                    let (_, expected) = method_signature(&candidate.descriptor)
                        .context("invalid Object method descriptor")?;
                    ensure!(
                        result == expected
                            || (result.starts_with(['L', '['])
                                && expected.starts_with(['L', '['])
                                && self
                                    .assignment_conversion(source, result, expected)
                                    .is_some()),
                        "incompatible result in override of {name}"
                    );
                    found = true;
                }
            }
        }
        ensure!(
            !requires_override || found,
            "method {name} with @Override does not override a supertype method"
        );
        Ok((bridges, deprecated_override))
    }
}

struct OverrideTypes {
    parameters: Vec<TypeParameter>,
    formals: Vec<GenericType>,
    result: GenericType,
    bindings: Vec<(String, Argument)>,
}

impl OverrideTypes {
    fn new(
        descriptor: &str,
        signature: Option<&GenericMethod>,
        mut bindings: Vec<(String, Argument)>,
    ) -> Result<Self> {
        let (erased_formals, erased_result) =
            method_signature(descriptor).context("invalid method descriptor")?;
        let parameters = signature.map_or(&[][..], |signature| signature.parameters.as_slice());
        // Rename method type variables consistently before comparing signatures.
        // Method variables shadow type variables declared by their owner.
        for (index, parameter) in parameters.iter().enumerate() {
            bindings.retain(|(name, _)| *name != parameter.name);
            bindings.push((
                parameter.name.clone(),
                Argument::Exact(GenericType::Variable(format!("#{index}"))),
            ));
        }
        let substitution: Vec<_> = bindings
            .iter()
            .map(|(name, argument)| (name.as_str(), argument))
            .collect();
        let specialize = |generic: Option<&GenericType>, erased: &str| {
            generic
                .and_then(|ty| ty.substitute(&substitution))
                .or_else(|| descriptor_type(erased))
                .context("invalid erased override type")
        };
        let formals = erased_formals
            .iter()
            .enumerate()
            .map(|(index, erased)| {
                specialize(
                    signature.and_then(|signature| signature.formals.get(index)),
                    erased,
                )
            })
            .collect::<Result<_>>()?;
        let result = specialize(signature.map(|signature| &signature.result), erased_result)?;
        let parameters = parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| {
                let bounds: Vec<_> = parameter
                    .bounds
                    .iter()
                    .filter_map(|bound| bound.substitute(&substitution))
                    .collect();
                TypeParameter {
                    name: format!("#{index}"),
                    bounds: if bounds.is_empty() {
                        vec![GenericType::class("java/lang/Object")]
                    } else {
                        bounds
                    },
                }
            })
            .collect();
        Ok(Self {
            parameters,
            formals,
            result,
            bindings,
        })
    }

    fn specialize(&self, ty: &GenericType) -> Option<GenericType> {
        let bindings: Vec<_> = self
            .bindings
            .iter()
            .map(|(name, argument)| (name.as_str(), argument))
            .collect();
        ty.substitute(&bindings)
    }

    fn subsignature_of(
        &self,
        inherited: &Self,
        resolver: &Resolver<'_, '_>,
        owner: TypeId,
    ) -> Result<bool> {
        if self.formals == inherited.formals
            && self.parameters.len() == inherited.parameters.len()
            && self
                .parameters
                .iter()
                .zip(&inherited.parameters)
                .all(|(left, right)| {
                    left.bounds.len() == right.bounds.len()
                        && left.bounds.iter().all(|bound| right.bounds.contains(bound))
                })
        {
            return Ok(true);
        }
        if !self.parameters.is_empty() || self.formals.len() != inherited.formals.len() {
            return Ok(false);
        }
        for (actual, parent) in self.formals.iter().zip(&inherited.formals) {
            let erased = inherited.erase(resolver, owner, parent)?;
            if erased.as_deref().and_then(descriptor_type).as_ref() != Some(actual) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn erase(
        &self,
        resolver: &Resolver<'_, '_>,
        owner: TypeId,
        ty: &GenericType,
    ) -> Result<Option<String>> {
        let mut ty = ty;
        let mut dimensions = 0;
        let mut seen = HashSet::new();
        loop {
            match ty {
                GenericType::Array(component) => {
                    dimensions += 1;
                    ty = component;
                }
                GenericType::Variable(name) if name.starts_with('#') => {
                    ensure!(seen.insert(name), "cyclic method type variable bound");
                    let Some(bound) = self
                        .parameters
                        .iter()
                        .find(|parameter| parameter.name == *name)
                        .and_then(|parameter| parameter.bounds.first())
                    else {
                        return Ok(None);
                    };
                    ty = bound;
                }
                _ => {
                    return Ok(resolver
                        .erase_in_class(owner, ty)?
                        .map(|erased| format!("{}{erased}", "[".repeat(dimensions))));
                }
            }
        }
    }
}

fn descriptor_type(descriptor: &str) -> Option<GenericType> {
    if descriptor == "V" {
        Some(GenericType::Primitive('V'))
    } else {
        signature::field(descriptor)
    }
}
