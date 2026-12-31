//! Overload resolution for already typed invocation arguments.

mod conversions;
mod functional;
mod invocation;
pub(super) mod nested;

pub(in crate::java::compiler) trait PolyArgument {
    fn more_specific_than(&self, other: &Self) -> bool;
}
mod overrides;
mod references;

use anyhow::ensure;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::java::classfile::{
    ABSTRACT, BRIDGE, FINAL, PRIVATE, PROTECTED, PUBLIC, STATIC, SYNTHETIC, VARARGS,
};
use crate::java::compiler::signature::{
    Argument, MethodSignature as GenericMethod, Type as GenericType,
};

use super::{
    Class, DescriptorError, Keyword, MethodQualifier, Modifier, OnDemand, ResolvedType, Resolver,
    TypeId, TypeOrigin, constructors::IMPLICIT_CONSTRUCTOR_POSITION, descriptor,
    hierarchy::can_inherit, modifiers, syntax,
};
pub(super) use conversions::JvmType;
pub(in crate::java::compiler) use conversions::{WRAPPERS, method_signature};
pub(in crate::java::compiler) use functional::FunctionalMethod;
use syntax::{
    TypeDeclarationKind,
    members::{Member, MemberKind, MethodResult},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MethodId {
    pub declaring_class: Class,
    pub(super) position: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArgumentType<'a> {
    Class(Class),
    /// The erased JVM descriptor of an already typed argument.
    Descriptor(&'a str),
    Null,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvocationConversion {
    Identity,
    WidenPrimitive,
    WidenReference,
    Box,
    BoxAndWidenReference,
    Unbox,
    UnboxAndWidenPrimitive,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InvocationPhase {
    Strict,
    Loose,
    VariableArity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MethodBinding {
    pub method: MethodId,
    pub qualifying_class: Class,
    pub name: String,
    pub descriptor: String,
    pub access: u16,
    pub phase: InvocationPhase,
    pub argument_conversions: Vec<InvocationConversion>,
    inherited_throws: Option<Vec<InvocationTypeArgument>>,
    pub(in crate::java::compiler) instantiation: Option<Instantiation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::java::compiler) struct Instantiation {
    pub descriptor: String,
    pub result: Option<GenericType>,
    formals: Vec<Option<GenericType>>,
    pub(in crate::java::compiler) exceptions: Vec<InvocationTypeArgument>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(in crate::java::compiler) struct InvocationTypeArgument {
    pub ty: GenericType,
    pub erasure: String,
}

#[derive(Clone)]
pub(in crate::java::compiler) struct InvocationValue {
    pub descriptor: String,
    pub generic_type: Option<GenericType>,
}

impl InvocationValue {
    pub(in crate::java::compiler) fn argument(&self) -> ArgumentType<'_> {
        if self.descriptor.is_empty() {
            ArgumentType::Null
        } else {
            ArgumentType::Descriptor(&self.descriptor)
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::java::compiler) struct InvocationScope<'a> {
    pub owner: TypeId,
    pub parameters: &'a [syntax::TypeParameter],
    pub static_context: bool,
}

type LambdaConstraints<'a> =
    dyn Fn(usize, FunctionalMethod, &[(&str, &Argument)]) -> Vec<(GenericType, GenericType)> + 'a;

#[derive(Default)]
pub(in crate::java::compiler) struct InvocationTypes<'a> {
    pub trace: Option<&'a crate::java::compiler::emit::trace::Inference>,
    pub explicit: &'a [InvocationTypeArgument],
    pub arguments: &'a [Option<&'a GenericType>],
    pub receiver: Option<(Class, &'a GenericType)>,
    pub target: Option<&'a InvocationTypeArgument>,
    pub scope: Option<InvocationScope<'a>>,
    pub functional_arguments: &'a [usize],
    pub deferred_calls: &'a [usize],
    pub input_independent: Option<&'a dyn Fn(usize) -> bool>,
    pub argument_methods: &'a [Option<MethodId>],
    pub lambda_constraints: Option<&'a LambdaConstraints<'a>>,
    pub reference_receiver: Option<&'a dyn Fn(usize) -> Option<GenericType>>,
    pub diamond: bool,
    pub infer: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub enum MethodLookupError {
    NoApplicableMethod,
    Ambiguous(MethodId, MethodId),
    InaccessibleQualifier(Class),
    NonStatic(MethodId),
    AbstractSuper(MethodId),
    StaticInterfaceSuper(MethodId),
    InvalidSuperinterface(Class),
    OverriddenInterfaceSuper(MethodId),
    NoEnclosingInstance,
    NoSuperclass,
    NeedsTypeInference(MethodId),
    InvalidDescriptor(String),
    Descriptor(DescriptorError),
    InvalidGenericSignature(String),
}

#[derive(Clone)]
pub(super) struct Candidate<'a> {
    pub method: MethodId,
    pub qualifier: Class,
    pub access: u16,
    pub generic: bool,
    pub descriptor: Cow<'a, str>,
    pub(super) instantiation: Option<Instantiation>,
    pub(super) diamond_signature: Option<std::rc::Rc<GenericMethod>>,
}

impl Candidate<'_> {
    fn invocation_descriptor(&self) -> &str {
        self.instantiation
            .as_ref()
            .map_or(self.descriptor.as_ref(), |value| &value.descriptor)
    }
    fn parameters_key(&self) -> &str {
        self.descriptor
            .split_once(')')
            .expect("validated method descriptor")
            .0
    }
}

struct ApplicableOverloads {
    phase: InvocationPhase,
    candidates: Vec<usize>,
    conversions: Vec<Vec<InvocationConversion>>,
}

impl Resolver<'_, '_> {
    fn candidate_signature(
        &self,
        candidate: &Candidate<'_>,
    ) -> anyhow::Result<Option<GenericMethod>> {
        match &candidate.diamond_signature {
            Some(signature) => Ok(Some((**signature).clone())),
            None => self.method_generic_signature(candidate.method),
        }
    }

    pub(in crate::java::compiler) fn deprecated_method_use(
        &self,
        owner: TypeId,
        method: MethodId,
    ) -> bool {
        let id = match method.declaring_class {
            Class::Binary(id) => return self.classpath.ty(id).methods[method.position].deprecated,
            Class::Source(id) => id,
        };
        if self.outermost(Class::Source(owner)) == self.outermost(method.declaring_class) {
            return false;
        }
        let members = match self.declarations.ty(id).origin {
            TypeOrigin::Explicit(tree) => tree.body.members.as_ref()
                .map_or(&[][..], |body| body.declarations.as_slice()),
            TypeOrigin::Implicit { members, .. } => members,
        };
        members.iter().any(|member| {
            matches!(&member.kind, MemberKind::Method(item) if item.name.span.start == method.position)
                && member.modifiers.iter().any(|modifier| {
                    matches!(modifier, Modifier::Annotation(a) if a.name.last().is_some_and(|n| n.text == "Deprecated"))
                })
        })
    }

    pub(in crate::java::compiler) fn method_generic_signature(
        &self,
        method: MethodId,
    ) -> anyhow::Result<Option<GenericMethod>> {
        match method.declaring_class {
            Class::Binary(id) => Ok(self.classpath.ty(id).methods[method.position]
                .signature
                .clone()),
            Class::Source(id) => {
                let declaration = self.declarations.ty(id);
                let members = match declaration.origin {
                    TypeOrigin::Explicit(tree) => tree
                        .body
                        .members
                        .as_ref()
                        .map_or(&[][..], |body| body.declarations.as_slice()),
                    TypeOrigin::Implicit { members, .. } => members,
                };
                let declaration_at = members.iter().find_map(|member| match &member.kind {
                    MemberKind::Method(item) if item.name.span.start == method.position => Some((
                        &item.type_parameters,
                        &item.parameters,
                        Some((&item.result, item.dimensions.len())),
                        &item.throws,
                    )),
                    MemberKind::Constructor(item) if item.name.span.start == method.position => {
                        item.parameters.as_ref().map(|parameters| {
                            (&item.type_parameters, parameters, None, &item.throws)
                        })
                    }
                    _ => None,
                });
                if let Some((type_parameters, parameters, output, throws)) = declaration_at {
                    let resolve = |ty, dimensions| {
                        self.scoped_source_type(
                            declaration.source,
                            id,
                            ty,
                            dimensions,
                            type_parameters,
                            false,
                        )
                    };
                    let result = match output {
                        Some((MethodResult::Type(ty), dimensions)) => resolve(ty, dimensions)?,
                        _ => GenericType::Primitive('V'),
                    };
                    let throws = throws
                        .iter()
                        .map(|ty| resolve(ty, 0))
                        .collect::<anyhow::Result<_>>()?;
                    let formals = parameters
                        .formals
                        .iter()
                        .map(|parameter| {
                            resolve(
                                &parameter.ty,
                                parameter.dimensions.len()
                                    + usize::from(parameter.varargs.is_some()),
                            )
                        })
                        .collect::<anyhow::Result<_>>()?;
                    let parameters = type_parameters
                        .iter()
                        .map(|parameter| {
                            let bounds = parameter
                                .bounds
                                .iter()
                                .map(|ty| resolve(ty, 0))
                                .collect::<anyhow::Result<_>>()?;
                            Ok(crate::java::compiler::signature::TypeParameter {
                                name: parameter.name.text.clone(),
                                bounds,
                            })
                        })
                        .collect::<anyhow::Result<_>>()?;
                    return Ok(Some(GenericMethod {
                        parameters,
                        formals,
                        result,
                        throws,
                    }));
                }
                if let TypeOrigin::Explicit(tree) = declaration.origin
                    && let TypeDeclarationKind::Record { components, .. } = &tree.kind
                {
                    let component_type = |component: &syntax::RecordComponent| {
                        self.generic_source_type(
                            declaration.source,
                            id,
                            &component.ty,
                            usize::from(component.varargs.is_some()),
                        )
                    };
                    let canonical = method.position == IMPLICIT_CONSTRUCTOR_POSITION
                        || members.iter().any(|member| {
                            matches!(&member.kind, MemberKind::Constructor(item)
                                if item.parameters.is_none() && item.name.span.start == method.position)
                        });
                    if canonical {
                        let formals = components
                            .iter()
                            .map(component_type)
                            .collect::<anyhow::Result<_>>()?;
                        return Ok(Some(GenericMethod {
                            parameters: Vec::new(),
                            formals,
                            result: GenericType::Primitive('V'),
                            throws: Vec::new(),
                        }));
                    }
                    if let Some(component) = components
                        .iter()
                        .find(|item| item.name.span.start == method.position)
                    {
                        return Ok(Some(GenericMethod {
                            parameters: Vec::new(),
                            formals: Vec::new(),
                            result: component_type(component)?,
                            throws: Vec::new(),
                        }));
                    }
                }
                Ok(None)
            }
        }
    }

    pub(in crate::java::compiler) fn source_exceptions(
        &self,
        owner: TypeId,
        throws: &[syntax::Type],
        parameters: &[syntax::TypeParameter],
    ) -> anyhow::Result<Vec<InvocationTypeArgument>> {
        let source = self.declarations.ty(owner).source;
        throws
            .iter()
            .map(|ty| {
                let erasure = self
                    .erase_type(source, Some(owner), ty, 0, parameters)
                    .map_err(|error| anyhow::anyhow!("invalid throws type: {error:?}"))?;
                ensure!(
                    erasure.starts_with('L')
                        && self
                            .assignment_conversion(source, &erasure, "Ljava/lang/Throwable;")
                            .is_some(),
                    "throws type {erasure} must extend Throwable"
                );
                let ty = self.scoped_source_type(source, owner, ty, 0, parameters, false)?;
                Ok(InvocationTypeArgument { ty, erasure })
            })
            .collect()
    }

    pub(in crate::java::compiler) fn method_exceptions(
        &self,
        method: MethodId,
    ) -> anyhow::Result<Vec<InvocationTypeArgument>> {
        match method.declaring_class {
            Class::Binary(id) => {
                let method = &self.classpath.ty(id).methods[method.position];
                let generic = method
                    .signature
                    .as_ref()
                    .filter(|signature| signature.throws.len() == method.exceptions.len());
                method
                    .exceptions
                    .iter()
                    .enumerate()
                    .map(|(index, name)| {
                        let erasure = format!("L{name};");
                        let ty = generic.map_or_else(
                            || GenericType::class(name.clone()),
                            |signature| signature.throws[index].clone(),
                        );
                        Ok(InvocationTypeArgument { ty, erasure })
                    })
                    .collect()
            }
            Class::Source(owner) => {
                let members = match self.declarations.ty(owner).origin {
                    TypeOrigin::Explicit(tree) => tree
                        .body
                        .members
                        .as_ref()
                        .map_or(&[][..], |body| body.declarations.as_slice()),
                    TypeOrigin::Implicit { members, .. } => members,
                };
                let declared = members.iter().find_map(|member| match &member.kind {
                    MemberKind::Method(item) if item.name.span.start == method.position => {
                        Some((&item.throws, &item.type_parameters))
                    }
                    MemberKind::Constructor(item) if item.name.span.start == method.position => {
                        Some((&item.throws, &item.type_parameters))
                    }
                    _ => None,
                });
                if let Some((throws, parameters)) = declared {
                    self.source_exceptions(owner, throws, parameters)
                } else {
                    Ok(Vec::new())
                }
            }
        }
    }

    pub(in crate::java::compiler) fn invocation_exceptions(
        &self,
        binding: &MethodBinding,
    ) -> anyhow::Result<Vec<InvocationTypeArgument>> {
        if let Some(exceptions) = &binding.inherited_throws {
            Ok(exceptions.clone())
        } else if let Some(instantiation) = &binding.instantiation {
            Ok(instantiation.exceptions.clone())
        } else {
            self.method_exceptions(binding.method)
        }
    }

    pub(in crate::java::compiler) fn source_class_type(&self, owner: TypeId) -> GenericType {
        let declaration = self.declarations.ty(owner);
        let arguments = match declaration.origin {
            TypeOrigin::Explicit(tree) => tree
                .parameters
                .iter()
                .map(|parameter| {
                    Argument::Exact(GenericType::Variable(parameter.name.text.clone()))
                })
                .collect(),
            TypeOrigin::Implicit { .. } => Vec::new(),
        };
        GenericType::Class {
            owner: None,
            name: declaration.binary_name.replace('.', "/"),
            arguments,
        }
    }

    fn erase_in_class(&self, owner: TypeId, ty: &GenericType) -> anyhow::Result<Option<String>> {
        let declaration = self.declarations.ty(owner);
        match ty {
            GenericType::Array(element) => Ok(self
                .erase_in_class(owner, element)?
                .map(|element| format!("[{element}"))),
            GenericType::Variable(name) => {
                let TypeOrigin::Explicit(tree) = declaration.origin else {
                    return Ok(None);
                };
                let Some(parameter) = tree
                    .parameters
                    .iter()
                    .find(|parameter| parameter.name.text == *name)
                else {
                    return Ok(None);
                };
                parameter
                    .bounds
                    .first()
                    .map_or(Ok(Some("Ljava/lang/Object;".into())), |bound| {
                        self.erased_descriptor(declaration.source, Some(owner), bound)
                            .map(Some)
                            .map_err(|error| {
                                anyhow::anyhow!("invalid type variable erasure: {error:?}")
                            })
                    })
            }
            _ => Ok(ty.descriptor()),
        }
    }

    pub(in crate::java::compiler) fn module_type(
        &self,
        source: usize,
        parts: &[&str],
    ) -> anyhow::Result<Class> {
        let ResolvedType::Class(class) = self.resolve(source, None, parts).map_err(|error| {
            anyhow::anyhow!(
                "cannot resolve type {} in service directive: {error:?}",
                parts.join(".")
            )
        })?
        else {
            anyhow::bail!("service directives require a class or interface");
        };
        Ok(class)
    }

    pub(in crate::java::compiler) fn module_provider(
        &self,
        source: usize,
        service: Class,
        provider: Class,
    ) -> anyhow::Result<()> {
        use super::ConstructorCall;

        let name = self.binary_name(provider);
        anyhow::ensure!(
            self.module(provider) == self.source_module(source),
            "provider {name} must be declared in the current module"
        );
        anyhow::ensure!(
            self.access(provider) & PUBLIC != 0,
            "provider {name} must be public"
        );
        let Class::Source(id) = provider else {
            anyhow::bail!("provider {name} is not a declaration in this compilation");
        };
        let methods = self
            .declared_methods(provider, provider, "provider")
            .map_err(|error| {
                anyhow::anyhow!("cannot resolve provider method on {name}: {error:?}")
            })?;
        let method = methods.iter().find(|method| {
            method.access & (PUBLIC | STATIC) == (PUBLIC | STATIC)
                && method.descriptor.starts_with("()")
        });
        if let Some(method) = method {
            let result = &method.descriptor[2..];
            let service = self.class_descriptor(service, 0);
            let owner = self.declarations.ty(id).source;
            anyhow::ensure!(
                result.starts_with(['L', '['])
                    && self
                        .assignment_conversion(owner, result, &service)
                        .is_some(),
                "provider method on {name} must return a subtype of the service"
            );
            return Ok(());
        }
        anyhow::ensure!(
            self.is_subclass(provider, service),
            "provider {name} must be a subtype of the service"
        );
        anyhow::ensure!(
            self.access(provider) & ABSTRACT == 0 && !self.is_interface_class(provider),
            "provider {name} must be concrete when using a constructor"
        );
        anyhow::ensure!(
            self.constructor_outer(provider).is_none(),
            "provider {name} requires an enclosing instance"
        );
        let constructor = self.resolve_constructor(
            id,
            ConstructorCall::New {
                class: provider,
                enclosing: None,
                static_context: true,
            },
            &[],
        );
        anyhow::ensure!(
            constructor
                .is_ok_and(|constructor| constructor.access & PUBLIC != 0
                    && constructor.descriptor == "()V"),
            "provider {name} must have a public no-argument constructor"
        );
        Ok(())
    }
    /// Bind a method after classifying the receiver and typing the arguments.
    /// Generic invocation inference is deferred when a generic candidate is
    /// applicable by erasure.
    pub fn resolve_method(
        &self,
        context: TypeId,
        qualifier: MethodQualifier,
        name: &str,
        arguments: &[ArgumentType<'_>],
    ) -> Result<MethodBinding, MethodLookupError> {
        self.resolve_invocation(
            context,
            qualifier,
            name,
            arguments,
            InvocationTypes::default(),
        )
    }

    pub(in crate::java::compiler) fn resolve_invocation(
        &self,
        context: TypeId,
        qualifier: MethodQualifier,
        name: &str,
        arguments: &[ArgumentType<'_>],
        types: InvocationTypes<'_>,
    ) -> Result<MethodBinding, MethodLookupError> {
        let source = self.declarations.ty(context).source;
        let (mut candidates, static_context) =
            self.invocation_candidates(context, qualifier, name, types.receiver.map(|(_, ty)| ty))?;
        self.instantiate_candidates(source, &mut candidates, arguments, &types)?;
        let (candidate, phase, argument_conversions) =
            self.select_overload(&candidates, source, arguments, types.arguments)?;
        let refined = self.refine_for_target(source, candidate, arguments, &types, phase)?;
        self.finish_invocation(
            (context, qualifier),
            name,
            static_context,
            (candidate, &candidates),
            (phase, argument_conversions),
            refined,
        )
    }

    fn invocation_candidates(
        &self,
        context: TypeId,
        qualifier: MethodQualifier,
        name: &str,
        receiver_type: Option<&GenericType>,
    ) -> Result<(Vec<Candidate<'_>>, bool), MethodLookupError> {
        let source = self.declarations.ty(context).source;
        let (candidates, static_context) = match qualifier {
            MethodQualifier::Simple { static_context } => {
                self.simple_methods(source, context, name, static_context)?
            }
            MethodQualifier::Type(class) | MethodQualifier::Expression(class) => {
                if !self.accessible(class, source, Some(context)) {
                    return Err(MethodLookupError::InaccessibleQualifier(class));
                }
                let receiver = matches!(qualifier, MethodQualifier::Expression(_)).then_some(class);
                if let (Some(_), Some(GenericType::Intersection(bounds))) =
                    (receiver, receiver_type)
                {
                    return Ok((
                        self.intersection_methods(source, context, bounds, name)?,
                        false,
                    ));
                }
                (
                    self.named_methods(
                        class,
                        source,
                        Some(context),
                        receiver.map(|class| (class, receiver_type)),
                        name,
                        false,
                    )?,
                    matches!(qualifier, MethodQualifier::Type(_)),
                )
            }
            MethodQualifier::Super(owner) => {
                if !self.has_enclosing_instance(context, owner) {
                    return Err(MethodLookupError::NoEnclosingInstance);
                }
                let superclass = self
                    .direct_supertypes(Class::Source(owner))
                    .into_iter()
                    .find(|&class| !self.is_interface_class(class))
                    .ok_or(MethodLookupError::NoSuperclass)?;
                (
                    self.named_methods(superclass, source, Some(context), None, name, false)?,
                    false,
                )
            }
            MethodQualifier::InterfaceSuper(interface) => {
                let direct = self.direct_supertypes(Class::Source(context));
                if !self.is_interface_class(interface)
                    || !direct.contains(&interface)
                    || direct
                        .iter()
                        .any(|&other| other != interface && self.is_subclass(other, interface))
                {
                    return Err(MethodLookupError::InvalidSuperinterface(interface));
                }
                (
                    self.named_methods(interface, source, Some(context), None, name, false)?,
                    false,
                )
            }
        };
        Ok((candidates, static_context))
    }

    fn intersection_methods(
        &self,
        source: usize,
        context: TypeId,
        bounds: &[GenericType],
        name: &str,
    ) -> Result<Vec<Candidate<'_>>, MethodLookupError> {
        let mut methods = Vec::new();
        for bound in bounds {
            let GenericType::Class { name: class, .. } = bound else {
                continue;
            };
            let Some(class) = self.class_from_descriptor(source, class) else {
                continue;
            };
            for candidate in self.named_methods(
                class,
                source,
                Some(context),
                Some((class, Some(bound))),
                name,
                false,
            )? {
                if candidate.access & PRIVATE == 0
                    && !(candidate.access & STATIC != 0 && self.is_interface_class(class))
                {
                    self.merge_method(&mut methods, candidate, false)
                        .map_err(|error| {
                            MethodLookupError::InvalidGenericSignature(format!("{error:#}"))
                        })?;
                }
            }
        }
        Ok(methods)
    }

    pub(super) fn validate_intersection_methods(
        &self,
        context: TypeId,
        bounds: &[GenericType],
    ) -> anyhow::Result<()> {
        let source = self.declarations.ty(context).source;
        let mut pending = bounds
            .iter()
            .filter_map(|ty| match ty {
                GenericType::Class { name, .. } => self.class_from_descriptor(source, name),
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut roots = HashSet::new();
        let mut names = BTreeSet::new();
        while let Some(class) = pending.pop() {
            if roots.insert(class) {
                names.extend(self.declared_method_names(class));
                pending.extend(self.direct_supertypes(class));
            }
        }
        let intersection = GenericType::Intersection(bounds.to_vec());
        for name in names {
            let methods = self
                .intersection_methods(source, context, bounds, &name)
                .map_err(|error| {
                    anyhow::anyhow!("invalid intersection member {name}: {error:?}")
                })?;
            let mut groups = BTreeMap::<_, Vec<_>>::new();
            for method in methods.iter().filter(|method| method.access & STATIC == 0) {
                groups
                    .entry(method.parameters_key())
                    .or_default()
                    .push(method);
            }
            for group in groups.values().filter(|group| group.len() > 1) {
                ensure!(
                    group.iter().all(|method| method.access & ABSTRACT != 0),
                    "intersection inherits conflicting defaults for {name}"
                );
                let results = group
                    .iter()
                    .map(|method| {
                        let signature = self.method_generic_signature(method.method)?;
                        let (_, erased) = method_signature(&method.descriptor)
                            .expect("validated method descriptor");
                        let Some(signature) = signature else {
                            return Ok(erased.to_owned());
                        };
                        let owner = method.method.declaring_class;
                        let (receiver, receiver_type) = self.intersection_member_bound(
                            source,
                            (method.qualifier, Some(&intersection)),
                            owner,
                        );
                        Ok::<_, anyhow::Error>(
                            self.specialize_member_type(
                                receiver,
                                receiver_type,
                                owner,
                                signature.result,
                            )?
                            .and_then(|ty| ty.descriptor())
                            .unwrap_or_else(|| erased.to_owned()),
                        )
                    })
                    .collect::<anyhow::Result<Vec<_>>>()?;
                ensure!(
                    results.iter().any(|result| {
                        results.iter().all(|other| {
                            result == other
                                || result.starts_with(['L', '['])
                                    && other.starts_with(['L', '['])
                                    && self.assignment_conversion(source, result, other).is_some()
                        })
                    }),
                    "intersection inherits incompatible return types for {name}"
                );
            }
        }
        Ok(())
    }

    fn declared_method_names(&self, class: Class) -> BTreeSet<String> {
        match class {
            Class::Binary(id) => self
                .classpath
                .ty(id)
                .methods
                .iter()
                .filter(|method| !method.name.starts_with('<'))
                .map(|method| method.name.clone())
                .collect(),
            Class::Source(id) => {
                let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
                    return BTreeSet::new();
                };
                tree.body
                    .members
                    .iter()
                    .flat_map(|body| &body.declarations)
                    .filter_map(|member| match &member.kind {
                        MemberKind::Method(method) => Some(method.name.text.clone()),
                        _ => None,
                    })
                    .collect()
            }
        }
    }

    pub(in crate::java::compiler) fn abstract_member(
        &self,
        owner: TypeId,
    ) -> anyhow::Result<Option<String>> {
        let class = Class::Source(owner);
        let source = self.declarations.ty(owner).source;
        let mut pending = vec![class];
        let mut seen = HashSet::new();
        let mut names = BTreeSet::new();
        while let Some(parent) = pending.pop() {
            if seen.insert(parent) {
                names.extend(self.declared_method_names(parent));
                pending.extend(self.direct_supertypes(parent));
            }
        }
        for name in names {
            let methods = self
                .named_methods(class, source, Some(owner), None, &name, false)
                .map_err(|error| anyhow::anyhow!("invalid inherited method {name}: {error:?}"))?;
            if methods
                .iter()
                .any(|method| method.access & (ABSTRACT | STATIC) == ABSTRACT)
            {
                return Ok(Some(name));
            }
        }
        Ok(None)
    }

    fn finish_invocation(
        &self,
        (context, qualifier): (TypeId, MethodQualifier),
        name: &str,
        static_context: bool,
        (candidate, alternatives): (&Candidate<'_>, &[Candidate<'_>]),
        (phase, argument_conversions): (InvocationPhase, Vec<InvocationConversion>),
        refined: Option<(Instantiation, Vec<InvocationConversion>)>,
    ) -> Result<MethodBinding, MethodLookupError> {
        if static_context && candidate.access & STATIC == 0 {
            return Err(MethodLookupError::NonStatic(candidate.method));
        }
        if matches!(
            qualifier,
            MethodQualifier::Super(_) | MethodQualifier::InterfaceSuper(_)
        ) && candidate.access & ABSTRACT != 0
        {
            return Err(MethodLookupError::AbstractSuper(candidate.method));
        }
        if let MethodQualifier::InterfaceSuper(interface) = qualifier {
            if candidate.access & STATIC != 0 {
                return Err(MethodLookupError::StaticInterfaceSuper(candidate.method));
            }
            self.check_interface_super(context, interface, name, candidate)?;
        }
        let declaring = candidate.method.declaring_class;
        let qualifying_class = if self.binary_name(declaring) == "java.lang.Object"
            && !self.is_interface_class(candidate.qualifier)
        {
            declaring
        } else {
            candidate.qualifier
        };
        let (instantiation, argument_conversions) = refined.map_or_else(
            || (candidate.instantiation.clone(), argument_conversions),
            |(instantiation, conversions)| (Some(instantiation), conversions),
        );
        // The most specific return type selects the JVM entry point, but
        // each override-equivalent abstract declaration constrains throws.
        let mut inherited_throws = None;
        if candidate.access & ABSTRACT != 0 {
            let peers = alternatives.iter().filter(|other| {
                other.method != candidate.method
                    && other.access & ABSTRACT != 0
                    && other.parameters_key() == candidate.parameters_key()
            });
            let mut clauses = Vec::new();
            for peer in peers {
                clauses.push(self.exception_clause(peer.method, peer.instantiation.as_ref())?);
            }
            if !clauses.is_empty() {
                clauses.push(self.exception_clause(candidate.method, instantiation.as_ref())?);
                inherited_throws = Some(self.intersect_throws(
                    self.declarations.ty(context).source,
                    clauses.iter().map(Vec::as_slice),
                ));
            }
        }
        Ok(MethodBinding {
            inherited_throws,
            method: candidate.method,
            qualifying_class,
            name: name.into(),
            descriptor: candidate.descriptor.to_string(),
            access: candidate.access,
            phase,
            argument_conversions,
            instantiation,
        })
    }

    fn exception_clause(
        &self,
        method: MethodId,
        instantiation: Option<&Instantiation>,
    ) -> Result<Vec<InvocationTypeArgument>, MethodLookupError> {
        if let Some(value) = instantiation {
            return Ok(value.exceptions.clone());
        }
        self.method_exceptions(method)
            .map_err(|error| MethodLookupError::InvalidGenericSignature(format!("{error:#}")))
    }

    fn intersect_throws<'a>(
        &self,
        source: usize,
        clauses: impl Iterator<Item = &'a [InvocationTypeArgument]> + Clone,
    ) -> Vec<InvocationTypeArgument> {
        let mut seen = HashSet::new();
        clauses
            .clone()
            .flatten()
            .filter(|exception| {
                clauses.clone().all(|clause| {
                    clause.iter().any(|allowed| {
                        self.assignment_conversion(source, &exception.erasure, &allowed.erasure)
                            .is_some()
                            && (!matches!(allowed.ty, GenericType::Variable(_))
                                || exception.ty == allowed.ty)
                    })
                })
            })
            .filter(|exception| seen.insert(*exception))
            .cloned()
            .collect()
    }

    fn check_interface_super(
        &self,
        context: TypeId,
        interface: Class,
        name: &str,
        selected: &Candidate<'_>,
    ) -> Result<(), MethodLookupError> {
        let owner = selected.method.declaring_class;
        // Java 21 and later exclude the Object fallback from this override
        // check. Older javac releases also check superclass overrides of it.
        if selected.access & PRIVATE != 0
            || self.declarations.release().release() >= 21 && !self.is_interface_class(owner)
        {
            return Ok(());
        }
        let class = Class::Source(context);
        let source = self.declarations.ty(context).source;
        let receiver = self.source_class_type(context);
        let parameters = self.inherited_formals(context, &receiver, selected)?;
        for other in self
            .direct_supertypes(class)
            .into_iter()
            .filter(|&other| other != interface)
        {
            for candidate in self.named_methods(other, source, Some(context), None, name, false)? {
                if candidate.method != selected.method
                    && candidate.access & (STATIC | PRIVATE) == 0
                    && self.is_subclass(candidate.method.declaring_class, owner)
                    && self.inherited_formals(context, &receiver, &candidate)? == parameters
                {
                    return Err(MethodLookupError::OverriddenInterfaceSuper(
                        candidate.method,
                    ));
                }
            }
        }
        Ok(())
    }

    fn inherited_formals(
        &self,
        context: TypeId,
        receiver: &GenericType,
        method: &Candidate<'_>,
    ) -> Result<Vec<String>, MethodLookupError> {
        let (erased, _) =
            method_signature(&method.descriptor).expect("validated method descriptor");
        let signature = self
            .method_generic_signature(method.method)
            .map_err(|error| MethodLookupError::InvalidGenericSignature(format!("{error:#}")))?;
        let Some(signature) = signature else {
            return Ok(erased.into_iter().map(str::to_owned).collect());
        };
        erased
            .into_iter()
            .enumerate()
            .map(|(index, erased)| {
                let Some(ty) = signature.formals.get(index) else {
                    return Ok(erased.to_owned());
                };
                self.specialize_member_type(
                    Class::Source(context),
                    Some(receiver),
                    method.method.declaring_class,
                    ty.clone(),
                )
                .and_then(|ty| match ty {
                    Some(ty) => self.erase_in_class(context, &ty),
                    None => Ok(None),
                })
                .map(|ty| ty.unwrap_or_else(|| erased.to_owned()))
                .map_err(|error| MethodLookupError::InvalidGenericSignature(format!("{error:#}")))
            })
            .collect()
    }

    fn simple_methods(
        &self,
        source: usize,
        context: TypeId,
        name: &str,
        mut static_context: bool,
    ) -> Result<(Vec<Candidate<'_>>, bool), MethodLookupError> {
        let mut current = Some(Class::Source(context));
        while let Some(class) = current {
            let candidates = self.named_methods(class, source, Some(context), None, name, false)?;
            if !candidates.is_empty() {
                return Ok((candidates, static_context));
            }
            static_context |= self.blocks_enclosing_instance(class);
            current = self.enclosing(class);
        }
        let scope = &self.imports[source];
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();
        for import in scope.static_imports.get(name).into_iter().flatten() {
            candidates.extend(
                self.named_methods(import.owner, source, None, None, name, true)?
                    .into_iter()
                    .filter(|candidate| seen.insert(candidate.method)),
            );
        }
        let named = candidates.len();
        for demand in &scope.on_demand {
            if let OnDemand::Members {
                owner,
                static_only: true,
            } = *demand
            {
                for candidate in self.named_methods(owner, source, None, None, name, true)? {
                    if !candidates[..named]
                        .iter()
                        .any(|named| named.parameters_key() == candidate.parameters_key())
                        && seen.insert(candidate.method)
                    {
                        candidates.push(candidate);
                    }
                }
            }
        }
        Ok((candidates, true))
    }

    pub(super) fn has_static_method(&self, owner: Class, source: usize, name: &str) -> bool {
        self.named_methods(owner, source, None, None, name, true)
            .is_ok_and(|methods| !methods.is_empty())
    }

    fn named_methods(
        &self,
        qualifier: Class,
        source: usize,
        context: Option<TypeId>,
        receiver: Option<(Class, Option<&GenericType>)>,
        name: &str,
        static_only: bool,
    ) -> Result<Vec<Candidate<'_>>, MethodLookupError> {
        let raw = receiver.is_some_and(|(class, ty)| {
            ty.is_none_or(|ty| !ty.requires_signature())
                && self.class_type_parameter_count(class) != 0
        });
        let receiver = receiver.map(|(class, _)| class);
        let mut candidates = Vec::new();
        for &(class, same_package_path) in self.method_owners(qualifier).iter() {
            for candidate in self.declared_methods(class, qualifier, name)? {
                let is_static = candidate.access & STATIC != 0;
                let interface_static =
                    is_static && qualifier != class && self.is_interface_class(class);
                if !interface_static
                    && (!static_only || is_static)
                    && can_inherit(qualifier, class, candidate.access, same_package_path)
                    && self.declaration_visible(
                        class,
                        candidate.access,
                        source,
                        context,
                        receiver.filter(|_| !is_static),
                    )
                {
                    self.merge_method(&mut candidates, candidate, raw)
                        .map_err(|error| {
                            MethodLookupError::InvalidGenericSignature(format!("{error:#}"))
                        })?;
                }
            }
        }
        if !static_only
            && self.is_interface_class(qualifier)
            && let Some(object) = self.binary_parent(self.module(qualifier), "java.lang.Object")
        {
            for candidate in self.declared_methods(object, qualifier, name)? {
                if candidate.access & (PUBLIC | STATIC) == PUBLIC
                    && candidates
                        .iter()
                        .all(|other| other.parameters_key() != candidate.parameters_key())
                {
                    candidates.push(candidate);
                }
            }
        }
        Ok(candidates)
    }

    fn merge_method<'a>(
        &self,
        methods: &mut Vec<Candidate<'a>>,
        method: Candidate<'a>,
        raw: bool,
    ) -> anyhow::Result<()> {
        let mut overridden = Vec::new();
        for (index, old) in methods.iter().enumerate() {
            // Raw supertypes are erased (JLS 4.8). A more narrowly bounded
            // type variable can make the two erasures distinct overloads,
            // even when substitution would make the declarations override.
            if raw && old.parameters_key() != method.parameters_key() {
                continue;
            }
            if old.method == method.method || self.supersedes_method(old, &method)? {
                return Ok(());
            }
            if self.supersedes_method(&method, old)? {
                overridden.push(index);
            }
        }
        for index in overridden.into_iter().rev() {
            methods.remove(index);
        }
        methods.push(method);
        Ok(())
    }

    fn supersedes_method(
        &self,
        left: &Candidate<'_>,
        right: &Candidate<'_>,
    ) -> anyhow::Result<bool> {
        let owner = left.method.declaring_class;
        let inherited = right.method.declaring_class;
        let subclass = self.is_subclass(owner, inherited);
        if left.parameters_key() == right.parameters_key() {
            return Ok(subclass
                || left.access & ABSTRACT == 0
                    && !self.is_interface_class(owner)
                    && self.is_interface_class(inherited));
        }
        if !subclass
            || owner == inherited
            || left.generic
            || right.generic
            || (left.access | right.access) & (STATIC | PRIVATE) != 0
        {
            return Ok(false);
        }
        let Some(right_signature) = self.method_generic_signature(right.method)? else {
            return Ok(false);
        };
        let (left_erasure, _) =
            method_signature(&left.descriptor).expect("validated method descriptor");
        if left_erasure.len() != right_signature.formals.len() {
            return Ok(false);
        }
        let receiver = match owner {
            Class::Source(id) => self.source_class_type(id),
            Class::Binary(id) => GenericType::Class {
                owner: None,
                name: self.binary_name(owner).replace('.', "/"),
                arguments: self
                    .classpath
                    .ty(id)
                    .signature
                    .iter()
                    .flat_map(|signature| &signature.parameters)
                    .map(|parameter| Argument::Exact(GenericType::Variable(parameter.name.clone())))
                    .collect(),
            },
        };
        let left_signature = self.method_generic_signature(left.method)?;
        for (index, right) in right_signature.formals.into_iter().enumerate() {
            let right = self.specialize_member_type(owner, Some(&receiver), inherited, right)?;
            let left = left_signature
                .as_ref()
                .and_then(|signature| signature.formals.get(index))
                .cloned()
                .or_else(|| crate::java::compiler::signature::field(left_erasure[index]));
            if right.is_none() || right != left {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn declared_methods(
        &self,
        owner: Class,
        qualifier: Class,
        name: &str,
    ) -> Result<Vec<Candidate<'_>>, MethodLookupError> {
        let mut candidates = Vec::new();
        if let Class::Binary(id) = owner {
            for (position, method) in
                self.classpath
                    .ty(id)
                    .methods
                    .iter()
                    .enumerate()
                    .filter(|(_, method)| {
                        method.name == name
                            && method.access & (BRIDGE | SYNTHETIC) == 0
                            && !name.starts_with('<')
                    })
            {
                if method_signature(&method.descriptor).is_none() {
                    return Err(MethodLookupError::InvalidDescriptor(
                        method.descriptor.clone(),
                    ));
                }
                candidates.push(Candidate {
                    diamond_signature: None,
                    instantiation: None,
                    method: MethodId {
                        declaring_class: owner,
                        position,
                    },
                    qualifier,
                    access: method.access,
                    generic: method.generic,
                    descriptor: Cow::Borrowed(&method.descriptor),
                });
            }
            return Ok(candidates);
        }
        let Class::Source(id) = owner else {
            unreachable!()
        };
        let declaration = self.declarations.ty(id);
        let (tree, members) = match declaration.origin {
            TypeOrigin::Explicit(tree) => (
                Some(tree),
                tree.body
                    .members
                    .as_ref()
                    .map_or(&[][..], |body| body.declarations.as_slice()),
            ),
            TypeOrigin::Implicit { members, .. } => (None, members),
        };
        for member in members {
            if let MemberKind::Method(method) = &member.kind
                && method.name.text == name
            {
                let mut access = modifiers(&member.modifiers);
                if self.is_interface(id) && access & PRIVATE == 0 {
                    access |= PUBLIC;
                }
                if self.is_interface(id) && method.body.is_none()
                    || has_modifier(member, Keyword::Abstract)
                {
                    access |= ABSTRACT;
                }
                if method
                    .parameters
                    .formals
                    .last()
                    .is_some_and(|parameter| parameter.varargs.is_some())
                {
                    access |= VARARGS;
                }
                let desc = self
                    .source_method_descriptor(id, method)
                    .map_err(MethodLookupError::Descriptor)?;
                candidates.push(Candidate {
                    diamond_signature: None,
                    instantiation: None,
                    method: MethodId {
                        declaring_class: owner,
                        position: method.name.span.start,
                    },
                    qualifier,
                    access,
                    generic: !method.type_parameters.is_empty(),
                    descriptor: Cow::Owned(desc),
                });
            }
        }
        if matches!(
            tree.map(|tree| &tree.kind),
            Some(TypeDeclarationKind::Record { .. })
        ) && let Some((position, descriptor)) = match name {
            "equals" => Some((usize::MAX, "(Ljava/lang/Object;)Z")),
            "hashCode" => Some((usize::MAX - 1, "()I")),
            "toString" => Some((usize::MAX - 2, "()Ljava/lang/String;")),
            _ => None,
        } && !candidates.iter().any(|candidate| {
            candidate
                .descriptor
                .split_once(')')
                .map(|(parameters, _)| parameters)
                == descriptor.split_once(')').map(|(parameters, _)| parameters)
        }) {
            candidates.push(Candidate {
                diamond_signature: None,
                instantiation: None,
                method: MethodId {
                    declaring_class: owner,
                    position,
                },
                qualifier,
                access: PUBLIC | FINAL,
                generic: false,
                descriptor: Cow::Borrowed(descriptor),
            });
        }
        if let Some(tree) = tree {
            let implicit = match &tree.kind {
                TypeDeclarationKind::Enum { .. } if name == "values" => Some((
                    usize::MAX,
                    PUBLIC | STATIC,
                    format!("(){}", self.class_descriptor(owner, 1)),
                )),
                TypeDeclarationKind::Enum { .. } if name == "valueOf" => Some((
                    usize::MAX - 1,
                    PUBLIC | STATIC,
                    format!("(Ljava/lang/String;){}", self.class_descriptor(owner, 0)),
                )),
                TypeDeclarationKind::Record { components, .. }
                    if !candidates
                        .iter()
                        .any(|candidate| candidate.descriptor.starts_with("()")) =>
                {
                    components
                        .iter()
                        .find(|component| component.name.text == name)
                        .map(|component| {
                            self.descriptor_with_dimensions(
                                declaration.source,
                                Some(id),
                                &component.ty,
                                usize::from(component.varargs.is_some()),
                            )
                            .map(|ret| (component.name.span.start, PUBLIC, format!("(){ret}")))
                            .map_err(MethodLookupError::Descriptor)
                        })
                        .transpose()?
                }
                _ => None,
            };
            if let Some((position, access, descriptor)) = implicit {
                candidates.push(Candidate {
                    diamond_signature: None,
                    instantiation: None,
                    method: MethodId {
                        declaring_class: owner,
                        position,
                    },
                    qualifier,
                    access,
                    generic: false,
                    descriptor: Cow::Owned(descriptor),
                });
            }
        }
        Ok(candidates)
    }

    pub(super) fn select_overload<'a>(
        &self,
        candidates: &'a [Candidate<'a>],
        source: usize,
        arguments: &[ArgumentType<'_>],
        generic_arguments: &[Option<&GenericType>],
    ) -> Result<
        (
            &'a Candidate<'a>,
            InvocationPhase,
            Vec<InvocationConversion>,
        ),
        MethodLookupError,
    > {
        let ApplicableOverloads {
            phase,
            candidates: applicable,
            mut conversions,
        } = self
            .applicable_overloads(candidates, source, arguments, generic_arguments)?
            .ok_or(MethodLookupError::NoApplicableMethod)?;
        let winner = self.most_specific(
            source,
            candidates,
            &applicable,
            arguments.len(),
            phase,
            |_, _, _| false,
        )?;
        let position = applicable
            .iter()
            .position(|&index| index == winner)
            .unwrap();
        Ok((
            &candidates[winner],
            phase,
            conversions.swap_remove(position),
        ))
    }

    fn applicable_overloads(
        &self,
        candidates: &[Candidate<'_>],
        source: usize,
        arguments: &[ArgumentType<'_>],
        generic_arguments: &[Option<&GenericType>],
    ) -> Result<Option<ApplicableOverloads>, MethodLookupError> {
        let types = self.argument_jvm_types(source, arguments)?;
        let arguments: Vec<_> = types
            .iter()
            .map(|(descriptor, module)| JvmType { descriptor, module })
            .collect();
        for phase in [
            InvocationPhase::Strict,
            InvocationPhase::Loose,
            InvocationPhase::VariableArity,
        ] {
            let mut applicable = Vec::new();
            let mut conversions = Vec::new();
            for (index, candidate) in candidates.iter().enumerate() {
                if let Some(value) = self.applicable_invocation(
                    source,
                    candidate,
                    &arguments,
                    generic_arguments,
                    phase,
                )? {
                    applicable.push(index);
                    conversions.push(value);
                }
            }
            if !applicable.is_empty() {
                return Ok(Some(ApplicableOverloads {
                    phase,
                    candidates: applicable,
                    conversions,
                }));
            }
        }
        Ok(None)
    }

    fn applicable_invocation(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        arguments: &[JvmType<'_>],
        generic_arguments: &[Option<&GenericType>],
        phase: InvocationPhase,
    ) -> Result<Option<Vec<InvocationConversion>>, MethodLookupError> {
        let (parameters, _) = self.invocation_signature(source, candidate);
        let variable = phase == InvocationPhase::VariableArity;
        if if variable {
            candidate.access & VARARGS == 0
                || parameters.is_empty()
                || arguments.len() + 1 < parameters.len()
        } else {
            arguments.len() != parameters.len()
        } {
            return Ok(None);
        }
        let conversions: Option<Vec<_>> = arguments
            .iter()
            .enumerate()
            .map(|(position, &argument)| {
                let formal = invocation_formal_at(&parameters, position, variable)?;
                self.invocation_conversion(argument, formal, phase != InvocationPhase::Strict)
                    .or_else(|| {
                        self.intersection_widens(
                            source,
                            generic_arguments.get(position).copied().flatten(),
                            formal.descriptor,
                        )
                        .then_some(InvocationConversion::WidenReference)
                    })
            })
            .collect();
        if conversions.is_none()
            || !self.generic_arguments_compatible(
                source,
                candidate,
                arguments,
                generic_arguments,
                variable,
            )?
        {
            return Ok(None);
        }
        Ok(conversions)
    }

    fn invocation_signature<'a>(
        &'a self,
        source: usize,
        candidate: &'a Candidate<'_>,
    ) -> (Vec<JvmType<'a>>, JvmType<'a>) {
        let (parameters, result) = method_signature(candidate.invocation_descriptor())
            .expect("validated method descriptor");
        let declaring_module = self.module(candidate.method.declaring_class);
        let erased = if candidate.instantiation.is_some()
            && self.source_module(source) != declaring_module
        {
            Some(
                method_signature(&candidate.descriptor)
                    .expect("validated erased method descriptor"),
            )
        } else {
            None
        };
        let typed = |descriptor: &'a str, erased: Option<&str>| {
            // A substituted type can come from the caller's module.
            let module = if erased.is_some_and(|erased| erased != descriptor) {
                descriptor
                    .trim_start_matches('[')
                    .strip_prefix('L')
                    .and_then(|class| class.strip_suffix(';'))
                    .and_then(|class| self.class_from_descriptor(source, class))
                    .map_or(declaring_module, |class| self.module(class))
            } else {
                declaring_module
            };
            JvmType { descriptor, module }
        };
        let params = parameters
            .into_iter()
            .enumerate()
            .map(|(index, descriptor)| {
                typed(
                    descriptor,
                    erased
                        .as_ref()
                        .and_then(|(params, _)| params.get(index).copied()),
                )
            })
            .collect();
        (params, typed(result, erased.map(|(_, result)| result)))
    }

    fn argument_jvm_types<'a>(
        &'a self,
        source: usize,
        arguments: &[ArgumentType<'a>],
    ) -> Result<Vec<(Cow<'a, str>, &'a str)>, MethodLookupError> {
        let module = self.source_module(source);
        arguments
            .iter()
            .map(|argument| match *argument {
                ArgumentType::Class(class) => Ok((
                    Cow::Owned(self.class_descriptor(class, 0)),
                    self.module(class),
                )),
                ArgumentType::Null => Ok((Cow::Borrowed(""), module)),
                ArgumentType::Descriptor(descriptor) => {
                    if descriptor::split_type(descriptor).is_some_and(|(_, rest)| rest.is_empty()) {
                        Ok((Cow::Borrowed(descriptor), module))
                    } else {
                        Err(MethodLookupError::InvalidDescriptor(descriptor.into()))
                    }
                }
            })
            .collect()
    }

    fn most_specific(
        &self,
        source: usize,
        candidates: &[Candidate<'_>],
        applicable: &[usize],
        count_arguments: usize,
        phase: InvocationPhase,
        poly_specific: impl Fn(usize, usize, usize) -> bool,
    ) -> Result<usize, MethodLookupError> {
        if let [winner] = applicable {
            return resolved_candidate(candidates, *winner);
        }
        let signatures: Vec<_> = candidates
            .iter()
            .map(|candidate| self.invocation_signature(source, candidate))
            .collect();
        let mut generic_formals = vec![Vec::new(); candidates.len()];
        let mut generic_results = vec![None; candidates.len()];
        for &index in applicable {
            let candidate = &candidates[index];
            generic_formals[index] = if let Some(value) = &candidate.instantiation {
                generic_results[index] = value.result.clone();
                value.formals.clone()
            } else {
                self.method_generic_signature(candidate.method)
                    .map_err(|error| {
                        MethodLookupError::InvalidGenericSignature(format!("{error:#}"))
                    })?
                    .map_or_else(Vec::new, |signature| {
                        generic_results[index] = Some(signature.result);
                        signature.formals.into_iter().map(Some).collect()
                    })
            };
        }
        let more_specific = |left: usize, right: usize| {
            let (left_parameters, _) = &signatures[left];
            let (right_parameters, _) = &signatures[right];
            let count = left_parameters
                .len()
                .max(right_parameters.len())
                .max(count_arguments);
            let adapted = (0..count).all(|index| {
                let variable = phase == InvocationPhase::VariableArity;
                if let Some(from) = invocation_formal_at(left_parameters, index, variable)
                    && let Some(to) = invocation_formal_at(right_parameters, index, variable)
                {
                    let convertible = self.invocation_conversion(from, to, false).is_some();
                    if !convertible {
                        return poly_specific(left, right, index);
                    }
                    let left_type = generic_formal_at(&generic_formals[left], index, variable);
                    let right_type = generic_formal_at(&generic_formals[right], index, variable);
                    // A raw argument can be converted to a parameterized type
                    // by unchecked conversion, but the raw formal is not its
                    // subtype (JLS 15.12.2.5). Decide this before comparing
                    // covariant returns of inherited abstract methods.
                    if candidates[left].access & candidates[right].access & ABSTRACT != 0
                        && candidates[left].parameters_key() == candidates[right].parameters_key()
                        && from.descriptor == to.descriptor
                        && left_type.is_none_or(|ty| !ty.requires_signature())
                        && right_type.is_some_and(parameterized_formal)
                    {
                        return false;
                    }
                    if let (Some(from), Some(to)) = (left_type, right_type)
                        && !from.uses_type_variables()
                        && !to.uses_type_variables()
                    {
                        return self.generic_assignment(source, from, to).unwrap_or(false);
                    }
                    true
                } else {
                    false
                }
            });
            if candidates[right].generic && candidates[right].instantiation.is_some() {
                self.more_specific_than_generic(
                    source,
                    &candidates[left],
                    &candidates[right],
                    count,
                    phase,
                )
                .unwrap_or(adapted)
            } else {
                adapted
            }
        };
        let maximal: Vec<_> = applicable
            .iter()
            .filter(|index| {
                !applicable.iter().any(|other| {
                    other != *index
                        && more_specific(*other, **index)
                        && (!more_specific(**index, *other)
                            || self.erased_formals_more_specific(
                                &candidates[*other],
                                &candidates[**index],
                                count_arguments,
                                phase,
                            ))
                })
            })
            .collect();
        let Some(&index) = maximal.first().copied() else {
            return Err(MethodLookupError::NoApplicableMethod);
        };
        if maximal.len() == 1 {
            return resolved_candidate(candidates, index);
        }
        // An inherited abstract class declaration permits an override-equivalent
        // interface default (JLS 8.4.8.4). Both declarations participate in
        // selecting the most specific return type (JLS 15.12.2.5).
        let abstract_class_method = maximal.iter().any(|&&i| {
            candidates[i].access & ABSTRACT != 0
                && !self.is_interface_class(candidates[i].method.declaring_class)
        });
        if maximal.iter().all(|&&other| {
            let method = &candidates[other];
            let default = abstract_class_method
                && method.access & (PRIVATE | STATIC) == 0
                && self.is_interface_class(method.method.declaring_class);
            (method.access & ABSTRACT != 0 || default)
                && method.parameters_key() == candidates[index].parameters_key()
        }) {
            if let Some(&chosen) = maximal.iter().copied().find(|&&left| {
                maximal.iter().all(|&&right| {
                    let a = signatures[left].1;
                    let b = signatures[right].1;
                    if a.descriptor != b.descriptor {
                        return a.descriptor.starts_with(['L', '['])
                            && self.invocation_conversion(a, b, false).is_some();
                    }
                    // With identical erasures a raw return can be converted
                    // to a parameterized one only by unchecked conversion.
                    // Prefer the subtype, using receiver substitutions.
                    let Some(target) = generic_results[right].as_ref().filter(|t| parameterized_formal(t))
                    else {
                        return true;
                    };
                    generic_results[left].as_ref().is_some_and(|ty| {
                        parameterized_formal(ty)
                            && self.generic_assignment(source, ty, target).unwrap_or(false)
                    })
                })
            }) {
                return resolved_candidate(candidates, chosen);
            }
        }
        return Err(MethodLookupError::Ambiguous(
            candidates[index].method,
            candidates[*maximal[1]].method,
        ));
    }
}

fn resolved_candidate(
    candidates: &[Candidate<'_>],
    index: usize,
) -> Result<usize, MethodLookupError> {
    if candidates[index].generic && candidates[index].instantiation.is_none() {
        return Err(MethodLookupError::NeedsTypeInference(
            candidates[index].method,
        ));
    }
    Ok(index)
}

fn parameterized_formal(ty: &GenericType) -> bool {
    match ty {
        GenericType::Array(component) => parameterized_formal(component),
        GenericType::Class { arguments, .. } => !arguments.is_empty(),
        _ => false,
    }
}

fn generic_formal_at(
    parameters: &[Option<GenericType>],
    index: usize,
    variable: bool,
) -> Option<&GenericType> {
    if variable && index >= parameters.len().checked_sub(1)? {
        match parameters.last()?.as_ref()? {
            GenericType::Array(component) => Some(component),
            _ => None,
        }
    } else {
        parameters.get(index)?.as_ref()
    }
}

fn formal_at<'a>(parameters: &[&'a str], index: usize, variable: bool) -> Option<&'a str> {
    if variable && index >= parameters.len().checked_sub(1)? {
        parameters.last()?.strip_prefix('[')
    } else {
        parameters.get(index).copied()
    }
}

fn invocation_formal_at<'a>(
    parameters: &[JvmType<'a>],
    index: usize,
    variable: bool,
) -> Option<JvmType<'a>> {
    if variable && index >= parameters.len().checked_sub(1)? {
        parameters.last()?.component()
    } else {
        parameters.get(index).copied()
    }
}

fn has_modifier(member: &Member, keyword: Keyword) -> bool {
    member
        .modifiers
        .iter()
        .any(|modifier| matches!(modifier, Modifier::Keyword(value, _) if *value == keyword))
}

#[cfg(test)]
mod tests;
