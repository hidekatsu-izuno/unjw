//! Attribution of a target's single abstract method and its JVM entry points.

use std::collections::{BTreeSet, HashSet};

use anyhow::{Context, Result, ensure};

use crate::java::compiler::signature;

use super::{
    ABSTRACT, Argument, Class, GenericType, InvocationScope, InvocationTypeArgument, PRIVATE,
    Resolver, STATIC, TypeId, method_signature,
};

pub(in crate::java::compiler) struct FunctionalMethod {
    pub generic_method: bool,
    pub factory_type: String,
    pub additional_interfaces: Vec<String>,
    pub name: String,
    pub erased: String,
    pub instantiated: String,
    pub bridges: Vec<String>,
    pub formals: Vec<InvocationTypeArgument>,
    pub result: InvocationTypeArgument,
    pub exceptions: Vec<InvocationTypeArgument>,
}

struct Declaration {
    owner: Class,
    abstract_method: bool,
    generic_method: bool,
    name: String,
    erased: String,
    formals: Vec<InvocationTypeArgument>,
    result: InvocationTypeArgument,
    exceptions: Vec<InvocationTypeArgument>,
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn functional_method(
        &self,
        context: TypeId,
        target: &InvocationTypeArgument,
        scope: InvocationScope<'_>,
        explicit: &[Option<InvocationTypeArgument>],
    ) -> Result<FunctionalMethod> {
        let source = self.declarations.ty(context).source;
        let bounds = match &target.ty {
            GenericType::Intersection(bounds) => bounds.as_slice(),
            ty => std::slice::from_ref(ty),
        };
        let mut interfaces = Vec::new();
        for bound in bounds {
            let GenericType::Class {
                name, arguments, ..
            } = bound
            else {
                anyhow::bail!("functional expression target requires an interface type");
            };
            if bounds.len() > 1 && name == "java/lang/Object" {
                continue;
            }
            let class = self
                .class_from_descriptor(source, name)
                .context("cannot resolve functional expression target")?;
            ensure!(
                self.is_interface_class(class),
                "functional expression target must be an interface"
            );
            let ground = GenericType::Class {
                owner: None,
                name: name.clone(),
                arguments: arguments
                    .iter()
                    .map(|argument| {
                        Argument::Exact(match argument {
                            Argument::Super(lower) => lower.clone(),
                            _ => argument.upper(),
                        })
                    })
                    .collect(),
            };
            interfaces.push((class, ground, bound));
        }
        // A superinterface of another bound is already implemented through that bound.
        let implemented = |class| {
            interfaces
                .iter()
                .any(|&(other, _, _)| other != class && self.is_subclass(other, class))
        };
        for &(class, _, _) in interfaces
            .iter()
            .filter(|(class, _, _)| !implemented(*class))
        {
            let sealed = match class {
                Class::Source(id) => self
                    .source_permitted_subclasses(id)
                    .map_err(|error| anyhow::anyhow!("invalid functional interface: {error:?}"))?
                    .is_some(),
                Class::Binary(id) => self.classpath.ty(id).permitted_subclasses.is_some(),
            };
            ensure!(!sealed, "sealed interfaces cannot be functional interfaces");
        }
        let mut declarations = Vec::new();
        for (interface, ground, original) in &interfaces {
            let interface = *interface;
            for (declaring, names) in self.interface_method_names(interface) {
                for name in names {
                    for method in
                        self.declared_methods(declaring, interface, &name)
                            .map_err(|error| {
                                anyhow::anyhow!(
                                    "invalid functional interface method {name}: {error:?}"
                                )
                            })?
                    {
                        let owner = method.method.declaring_class;
                        if !self.is_interface_class(owner)
                            || method.access & (STATIC | PRIVATE) != 0
                            || matches!(
                                (name.as_str(), method.descriptor.as_ref()),
                                ("equals", "(Ljava/lang/Object;)Z")
                                    | ("hashCode", "()I")
                                    | ("toString", "()Ljava/lang/String;")
                            )
                        {
                            continue;
                        }
                        let (erased, result) = method_signature(&method.descriptor)
                            .expect("validated method descriptor");
                        let signature = self.method_generic_signature(method.method)?;
                        let inferred;
                        let ground = if method.access & ABSTRACT != 0
                            && explicit.iter().any(Option::is_some)
                            && let Some(signature) = &signature
                            && let GenericType::Class { arguments, .. } = original
                            && arguments
                                .iter()
                                .any(|arg| !matches!(arg, Argument::Exact(_)))
                        {
                            inferred = self.lambda_ground_type(
                                source,
                                interface,
                                owner,
                                original,
                                ground,
                                &signature.formals,
                                explicit,
                            )?;
                            &inferred
                        } else {
                            ground
                        };
                        let specialize = |ty: Option<&GenericType>, erased: &str| {
                            let specialized = ty
                                .map(|ty| {
                                    self.specialize_member_type(
                                        interface,
                                        Some(ground),
                                        owner,
                                        ty.clone(),
                                    )
                                })
                                .transpose()?
                                .flatten();
                            let ty = specialized.unwrap_or_else(|| {
                                signature::field(erased).expect("validated type descriptor")
                            });
                            let erasure = self
                                .invocation_erasure(&ty, &[], Some(scope))?
                                .unwrap_or_else(|| erased.to_owned());
                            Ok::<_, anyhow::Error>(InvocationTypeArgument { ty, erasure })
                        };
                        let formals = erased
                            .iter()
                            .enumerate()
                            .map(|(index, erased)| {
                                specialize(
                                    signature
                                        .as_ref()
                                        .and_then(|signature| {
                                            let formal = signature.formals.get(index)?;
                                            // Method type variables shadow interface parameters.
                                            // An adapter must accept their full declared bounds.
                                            let mut element = formal;
                                            while let GenericType::Array(component) = element {
                                                element = component;
                                            }
                                            if let GenericType::Variable(name) = element
                                                && signature.parameters.iter().any(|p| &p.name == name)
                                            {
                                                return None;
                                            }
                                            Some(formal)
                                        }),
                                    erased,
                                )
                            })
                            .collect::<Result<_>>()?;
                        let result = specialize(
                            signature.as_ref().map(|signature| &signature.result),
                            result,
                        )?;
                        let exceptions = self
                            .method_exceptions(method.method)?
                            .into_iter()
                            .map(|exception| specialize(Some(&exception.ty), &exception.erasure))
                            .collect::<Result<_>>()?;
                        declarations.push(Declaration {
                            owner,
                            abstract_method: method.access & ABSTRACT != 0,
                            generic_method: method.generic,
                            name: name.clone(),
                            erased: method.descriptor.into_owned(),
                            formals,
                            result,
                            exceptions,
                        });
                    }
                }
            }
        }
        let remaining: Vec<_> = declarations
            .iter()
            .filter(|method| {
                method.abstract_method
                    && !declarations.iter().any(|other| {
                        !other.abstract_method
                            && self.is_subclass(other.owner, method.owner)
                            && other.name == method.name
                            && other.formals == method.formals
                    })
            })
            .collect();
        let first = remaining
            .first()
            .context("target has no abstract interface method")?;
        ensure!(
            remaining
                .iter()
                .all(|method| method.name == first.name && method.formals == first.formals),
            "target must have a single abstract method"
        );
        let generic_method = remaining.iter().all(|method| method.generic_method);
        // A method reference can implement a generic function descriptor
        // when its invocation signature is independent of the type variables.
        if generic_method {
            ensure!(remaining.iter().all(|method| {
                !method.result.ty.uses_type_variables()
                    && method.formals.iter().chain(&method.exceptions)
                        .all(|arg| !arg.ty.uses_type_variables())
            }), "generic function descriptor requires type variable adaptation");
        }
        let method = remaining
            .iter()
            .copied()
            .find(|method| {
                remaining.iter().all(|other| {
                    let actual = &method.result.erasure;
                    let target = &other.result.erasure;
                    actual == target
                        || actual.starts_with(['L', '['])
                            && target.starts_with(['L', '['])
                            && self.assignment_conversion(source, actual, target).is_some()
                })
            })
            .context("functional interface has incompatible return types")?;
        let bridges = remaining
            .iter()
            .map(|other| &other.erased)
            .filter(|&erased| erased != &method.erased)
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut instantiated = String::from("(");
        for formal in &method.formals {
            instantiated.push_str(&formal.erasure);
        }
        instantiated.push(')');
        instantiated.push_str(&method.result.erasure);
        let exceptions = self.intersect_throws(
            source,
            remaining.iter().map(|method| method.exceptions.as_slice()),
        );
        let primary = interfaces
            .iter()
            .map(|(class, _, _)| *class)
            .find(|&class| !implemented(class) && self.is_subclass(class, method.owner))
            .context(
                "functional expression requires an interface that declares its abstract method",
            )?;
        let additional_interfaces = interfaces
            .iter()
            .map(|(class, _, _)| *class)
            .filter(|&class| class != primary && !implemented(class))
            .map(|class| self.binary_name(class).replace('.', "/"))
            .collect();
        Ok(FunctionalMethod {
            generic_method,
            factory_type: self.class_descriptor(primary, 0),
            additional_interfaces,
            name: method.name.clone(),
            erased: method.erased.clone(),
            instantiated,
            bridges,
            formals: method.formals.clone(),
            result: method.result.clone(),
            exceptions,
        })
    }

    // JLS 18.5.3: an explicit parameter can constrain an otherwise
    // wildcard argument of the target functional interface.
    fn lambda_ground_type(
        &self,
        source: usize,
        interface: Class,
        declaring: Class,
        original: &GenericType,
        ground: &GenericType,
        formals: &[GenericType],
        explicit: &[Option<InvocationTypeArgument>],
    ) -> Result<GenericType> {
        let GenericType::Class { arguments, .. } = original else {
            unreachable!()
        };
        let mut symbolic = original.clone();
        let GenericType::Class {
            arguments: slots, ..
        } = &mut symbolic
        else {
            unreachable!()
        };
        for (index, slot) in slots.iter_mut().enumerate() {
            if !matches!(slot, Argument::Exact(_)) {
                *slot = Argument::Exact(GenericType::Variable(format!("#wildcard{index}")));
            }
        }
        let mut inferred = ground.clone();
        let GenericType::Class {
            arguments: results, ..
        } = &mut inferred
        else {
            unreachable!()
        };
        let mut bindings = vec![None; arguments.len()];
        for (formal, parameter) in formals.iter().zip(explicit) {
            let Some(parameter) = parameter else { continue };
            let Some(pattern) =
                self.specialize_member_type(interface, Some(&symbolic), declaring, formal.clone())?
            else {
                continue;
            };
            // Explicit lambda parameters impose equality, including within
            // arrays and corresponding arguments of parameterized types.
            let mut pending = vec![(&pattern, &parameter.ty)];
            while let Some((formal, actual)) = pending.pop() {
                match (formal, actual) {
                    (GenericType::Variable(name), _) => {
                        if let Some(index) = name.strip_prefix("#wildcard")
                            .and_then(|n| n.parse::<usize>().ok())
                        {
                            ensure!(bindings[index].is_none_or(|old| old == actual),
                                "inconsistent explicit lambda parameter types");
                            bindings[index] = Some(actual);
                        }
                    }
                    (GenericType::Array(a), GenericType::Array(b)) => pending.push((a, b)),
                    (
                        GenericType::Class { name: a, arguments: left, .. },
                        GenericType::Class { name: b, arguments: right, .. },
                    ) if a == b => {
                        for pair in left.iter().zip(right) {
                            match pair {
                                (Argument::Exact(a), Argument::Exact(b))
                                | (Argument::Extends(a), Argument::Extends(b))
                                | (Argument::Super(a), Argument::Super(b)) => pending.push((a, b)),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        for (index, actual) in bindings.into_iter().enumerate() {
            let Some(actual) = actual else { continue };
            ensure!(
                !matches!(actual, GenericType::Primitive(_)),
                "lambda type argument must be a reference"
            );
            let compatible = match &arguments[index] {
                Argument::Extends(upper) => self.generic_bound(source, actual, upper)?,
                Argument::Super(lower) => self.generic_bound(source, lower, actual)?,
                Argument::Any => true,
                Argument::Exact(_) => false,
            };
            ensure!(
                compatible,
                "explicit lambda parameter outside wildcard bounds"
            );
            results[index] = Argument::Exact(actual.clone());
        }
        Ok(inferred)
    }

    fn interface_method_names(&self, interface: Class) -> Vec<(Class, BTreeSet<String>)> {
        let mut pending = vec![interface];
        let mut seen = HashSet::new();
        let mut interfaces = Vec::new();
        while let Some(class) = pending.pop() {
            if !seen.insert(class) || !self.is_interface_class(class) {
                continue;
            }
            pending.extend(self.direct_supertypes(class));
            interfaces.push((class, self.declared_method_names(class)));
        }
        interfaces
    }
}
