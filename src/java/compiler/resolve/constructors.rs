//! Constructor selection and the implicit parameters in a JVM constructor.

use std::borrow::Cow;
use std::rc::Rc;

use crate::java::{
    classfile::{ABSTRACT, ENUM, FINAL, PRIVATE, PROTECTED, PUBLIC, SYNTHETIC, VARARGS},
    compiler::signature::{self, Argument, MethodSignature, Type, TypeParameter},
};

use super::{
    ArgumentType, Class, InvocationConversion, InvocationPhase, MethodId, MethodLookupError,
    Resolver, TypeId, TypeOrigin,
    methods::{
        Candidate, InvocationTypeArgument, InvocationTypes, InvocationValue, method_signature,
    },
    modifiers,
    syntax::{TypeDeclarationKind, members::MemberKind},
};

const VISIBILITY: u16 = PUBLIC | PROTECTED | PRIVATE;
pub(super) const IMPLICIT_CONSTRUCTOR_POSITION: usize = usize::MAX - 3;
pub(in crate::java::compiler) const ENUM_PARAMETERS: &str = "Ljava/lang/String;I";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstructorCall {
    New {
        class: Class,
        enclosing: Option<Class>,
        static_context: bool,
    },
    Anonymous {
        class: Class,
        enclosing: Option<Class>,
        static_context: bool,
    },
    This,
    Super {
        enclosing: Option<Class>,
    },
    EnumConstant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnclosingInstance {
    Explicit(Class),
    Lexical(TypeId),
    /// The indicated outer instance is the current constructor's first
    /// parameter or an enclosing instance reached from it.
    ConstructorParameter(TypeId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstructorBinding {
    pub constructor: MethodId,
    /// The complete JVM descriptor, including any implicit parameters.
    pub descriptor: String,
    pub access: u16,
    pub enclosing_instance: Option<EnclosingInstance>,
    /// The call supplies the enum name and ordinal before the source arguments.
    pub enum_parameters: bool,
    pub phase: InvocationPhase,
    pub argument_conversions: Vec<InvocationConversion>,
    /// The effective invocation descriptor omits enclosing and enum parameters.
    pub(in crate::java::compiler) invocation_descriptor: String,
    pub(in crate::java::compiler) inferred_type: Option<Type>,
    pub(in crate::java::compiler) exceptions: Option<Vec<InvocationTypeArgument>>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ConstructorLookupError {
    InaccessibleClass(Class),
    NoAccessibleConstructor(Class),
    NotInstantiable(Class),
    NoSuperclass,
    ExplicitEnumSuper,
    NotAnEnum(Class),
    MissingEnclosingInstance { required: Class },
    WrongEnclosingInstance { required: Class, actual: Class },
    UnexpectedEnclosingInstance,
    InvalidBinaryDescriptor(String),
    DiamondOnNonGenericClass(Class),
    Overload(MethodLookupError),
}

struct ConstructorCandidates<'a> {
    candidates: Vec<Candidate<'a>>,
    prefix: String,
    enclosing_instance: Option<EnclosingInstance>,
    enum_parameters: bool,
}

impl ConstructorCandidates<'_> {
    fn bind(
        &self,
        candidate: &Candidate<'_>,
        phase: InvocationPhase,
        argument_conversions: Vec<InvocationConversion>,
    ) -> ConstructorBinding {
        ConstructorBinding {
            constructor: candidate.method,
            descriptor: format!("({}{}", self.prefix, &candidate.descriptor[1..]),
            access: candidate.access,
            enclosing_instance: self.enclosing_instance,
            enum_parameters: self.enum_parameters,
            phase,
            argument_conversions,
            invocation_descriptor: candidate.instantiation.as_ref().map_or_else(
                || candidate.descriptor.to_string(),
                |method| method.descriptor.clone(),
            ),
            inferred_type: candidate.diamond_signature.as_ref().and_then(|_| {
                candidate
                    .instantiation
                    .as_ref()
                    .and_then(|method| method.result.clone())
            }),
            exceptions: candidate
                .instantiation
                .as_ref()
                .map(|instantiation| instantiation.exceptions.clone()),
        }
    }
}

fn diamond_signature(
    parameters: &[TypeParameter],
    declared: Option<MethodSignature>,
    name: String,
    descriptor: &str,
) -> anyhow::Result<MethodSignature> {
    use anyhow::Context;

    let constructor = match declared {
        Some(signature) => signature,
        None => {
            let (formals, _) = method_signature(descriptor).context("invalid constructor")?;
            MethodSignature {
                parameters: Vec::new(),
                formals: formals
                    .iter()
                    .map(|formal| signature::field(formal).context("invalid constructor formal"))
                    .collect::<anyhow::Result<_>>()?,
                result: Type::Primitive('V'),
                throws: Vec::new(),
            }
        }
    };
    // Reserve names outside the classfile signature grammar for inference
    // variables, so constructor type parameters can shadow class parameters.
    let class_arguments: Vec<_> = parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            (
                parameter.name.as_str(),
                Argument::Exact(Type::Variable(format!(":{index}"))),
            )
        })
        .collect();
    let method_arguments: Vec<_> = constructor
        .parameters
        .iter()
        .map(|parameter| {
            (
                parameter.name.as_str(),
                Argument::Exact(Type::Variable(parameter.name.clone())),
            )
        })
        .collect();
    let class_bindings: Vec<_> = class_arguments
        .iter()
        .map(|(name, arg)| (*name, arg))
        .collect();
    let constructor_bindings: Vec<_> = method_arguments
        .iter()
        .map(|(name, arg)| (*name, arg))
        .chain(class_bindings.iter().copied())
        .collect();
    let substitute = |ty: &Type, bindings: &[(&str, &Argument)]| {
        ty.substitute(bindings)
            .context("invalid type variable in diamond constructor")
    };
    let specialize = |parameter: &TypeParameter, name, bindings: &[(&str, &Argument)]| {
        let bounds = parameter
            .bounds
            .iter()
            .map(|bound| substitute(bound, bindings))
            .collect::<anyhow::Result<_>>()?;
        Ok::<_, anyhow::Error>(TypeParameter { name, bounds })
    };
    let parameters =
        parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| specialize(parameter, format!(":{index}"), &class_bindings))
            .chain(constructor.parameters.iter().map(|parameter| {
                specialize(parameter, parameter.name.clone(), &constructor_bindings)
            }))
            .collect::<anyhow::Result<_>>()?;
    let formals = constructor
        .formals
        .iter()
        .map(|formal| substitute(formal, &constructor_bindings))
        .collect::<anyhow::Result<_>>()?;
    let throws = constructor
        .throws
        .iter()
        .map(|ty| substitute(ty, &constructor_bindings))
        .collect::<anyhow::Result<_>>()?;
    Ok(MethodSignature {
        parameters,
        formals,
        throws,
        result: Type::Class {
            owner: None,
            name,
            arguments: class_arguments.into_iter().map(|(_, arg)| arg).collect(),
        },
    })
}

fn diamond_signature_error(error: anyhow::Error) -> ConstructorLookupError {
    ConstructorLookupError::Overload(MethodLookupError::InvalidGenericSignature(format!(
        "{error:#}"
    )))
}

impl Resolver<'_, '_> {
    pub(in crate::java::compiler) fn constructor_exceptions(
        &self,
        binding: &ConstructorBinding,
    ) -> anyhow::Result<Vec<InvocationTypeArgument>> {
        if let Some(exceptions) = &binding.exceptions {
            Ok(exceptions.clone())
        } else {
            self.method_exceptions(binding.constructor)
        }
    }
    /// Select from the target's own constructors using the typed source
    /// arguments. Enclosing instances and enum parameters do not participate
    /// in overload resolution.
    pub fn resolve_constructor(
        &self,
        context: TypeId,
        call: ConstructorCall,
        arguments: &[ArgumentType<'_>],
    ) -> Result<ConstructorBinding, ConstructorLookupError> {
        self.resolve_constructor_invocation(context, call, arguments, InvocationTypes::default())
    }

    pub(in crate::java::compiler) fn resolve_constructor_invocation(
        &self,
        context: TypeId,
        call: ConstructorCall,
        arguments: &[ArgumentType<'_>],
        types: InvocationTypes<'_>,
    ) -> Result<ConstructorBinding, ConstructorLookupError> {
        let source = self.declarations.ty(context).source;
        let mut constructors = self.constructor_candidates(context, call)?;
        self.prepare_diamond(call, &types, &mut constructors.candidates)?;
        self.instantiate_candidates(source, &mut constructors.candidates, arguments, &types)
            .map_err(ConstructorLookupError::Overload)?;
        let (candidate, phase, conversions) = self
            .select_overload(&constructors.candidates, source, arguments, types.arguments)
            .map_err(ConstructorLookupError::Overload)?;
        let mut candidate = candidate.clone();
        if types.diamond
            && let Some((signature, conversions)) = self
                .refine_for_target(source, &candidate, arguments, &types, phase)
                .map_err(ConstructorLookupError::Overload)?
        {
            candidate.instantiation = Some(signature);
            return Ok(constructors.bind(&candidate, phase, conversions));
        }
        self.check_diamond_target(source, &candidate, &types)?;
        Ok(constructors.bind(&candidate, phase, conversions))
    }

    pub(in crate::java::compiler) fn resolve_nested_constructor<T: super::PolyArgument>(
        &self,
        context: TypeId,
        call: ConstructorCall,
        arguments: (&[InvocationValue], &[bool]),
        types: InvocationTypes<'_>,
        mut attribute: impl FnMut(
            usize,
            &InvocationTypeArgument,
            InvocationPhase,
        ) -> Option<(InvocationValue, T)>,
    ) -> Result<(ConstructorBinding, Vec<Option<T>>), ConstructorLookupError> {
        let source = self.declarations.ty(context).source;
        let mut constructors = self.constructor_candidates(context, call)?;
        self.prepare_diamond(call, &types, &mut constructors.candidates)?;
        let candidates = std::mem::take(&mut constructors.candidates);
        let (mut candidate, phase, mut matched, _) = self
            .select_nested_overload(source, candidates, arguments, &types, &mut attribute)
            .map_err(ConstructorLookupError::Overload)?;
        if types.diamond
            && let Some((refined, signature)) = self
                .refine_nested_target(
                    source,
                    &candidate,
                    arguments,
                    &types,
                    phase,
                    &matched.arguments,
                    &mut attribute,
                )
                .map_err(ConstructorLookupError::Overload)?
        {
            candidate.instantiation = Some(signature);
            matched = refined;
        }
        self.check_diamond_target(source, &candidate, &types)?;
        Ok((
            constructors.bind(&candidate, phase, matched.conversions),
            matched.nested,
        ))
    }

    fn check_diamond_target(
        &self,
        source: usize,
        candidate: &Candidate<'_>,
        types: &InvocationTypes<'_>,
    ) -> Result<(), ConstructorLookupError> {
        if types.diamond
            && let Some(target) = types.target
            && !self
                .result_compatible(source, candidate.instantiation.as_ref().unwrap(), target)
                .map_err(diamond_signature_error)?
        {
            return Err(ConstructorLookupError::Overload(
                MethodLookupError::NoApplicableMethod,
            ));
        }
        Ok(())
    }

    fn prepare_diamond(
        &self,
        call: ConstructorCall,
        types: &InvocationTypes<'_>,
        candidates: &mut [Candidate<'_>],
    ) -> Result<(), ConstructorLookupError> {
        if !types.diamond {
            return Ok(());
        }
        let class = match call {
            ConstructorCall::New { class, .. } | ConstructorCall::Anonymous { class, .. } => class,
            _ => unreachable!("diamond is only available in a class instance creation expression"),
        };
        let parameters = match class {
            Class::Binary(id) => self
                .classpath
                .ty(id)
                .signature
                .as_ref()
                .map(|signature| signature.parameters.clone())
                .unwrap_or_default(),
            Class::Source(id) => match self.declarations.ty(id).origin {
                TypeOrigin::Explicit(tree) => self
                    .source_type_parameters(id, &tree.parameters)
                    .map_err(diamond_signature_error)?,
                TypeOrigin::Implicit { .. } => Vec::new(),
            },
        };
        if parameters.is_empty() {
            return Err(ConstructorLookupError::DiamondOnNonGenericClass(class));
        }
        for candidate in candidates {
            let declared = self
                .method_generic_signature(candidate.method)
                .map_err(diamond_signature_error)?;
            let signature = diamond_signature(
                &parameters,
                declared,
                self.binary_name(class).replace('.', "/"),
                &candidate.descriptor,
            )
            .map_err(diamond_signature_error)?;
            candidate.generic = true;
            candidate.diamond_signature = Some(Rc::new(signature));
        }
        Ok(())
    }

    fn constructor_candidates(
        &self,
        context: TypeId,
        call: ConstructorCall,
    ) -> Result<ConstructorCandidates<'_>, ConstructorLookupError> {
        let current = Class::Source(context);
        let source = self.declarations.ty(context).source;
        let class = match call {
            ConstructorCall::New { class, .. } => class,
            ConstructorCall::Anonymous { class, .. } => {
                if !self.accessible(class, source, Some(context)) {
                    return Err(ConstructorLookupError::InaccessibleClass(class));
                }
                if self.is_enum_class(class) || self.access(class) & FINAL != 0 {
                    return Err(ConstructorLookupError::NotInstantiable(class));
                }
                if self.is_interface_class(class) {
                    self.binary_parent(self.source_module(source), "java.lang.Object")
                        .ok_or(ConstructorLookupError::NoSuperclass)?
                } else {
                    class
                }
            }
            ConstructorCall::This | ConstructorCall::EnumConstant => current,
            ConstructorCall::Super { .. } => {
                if self.is_enum_class(current) {
                    return Err(ConstructorLookupError::ExplicitEnumSuper);
                }
                self.direct_supertypes(current)
                    .into_iter()
                    .find(|&parent| !self.is_interface_class(parent))
                    .ok_or(ConstructorLookupError::NoSuperclass)?
            }
        };
        let enum_parameters = self.is_enum_class(class);
        if matches!(call, ConstructorCall::EnumConstant) && !enum_parameters {
            return Err(ConstructorLookupError::NotAnEnum(class));
        }
        if self.is_interface_class(class)
            || matches!(call, ConstructorCall::New { .. })
                && (enum_parameters || self.access(class) & ABSTRACT != 0)
        {
            return Err(ConstructorLookupError::NotInstantiable(class));
        }
        if matches!(call, ConstructorCall::New { .. })
            && !self.accessible(class, source, Some(context))
        {
            return Err(ConstructorLookupError::InaccessibleClass(class));
        }

        let enclosing_instance = self.constructor_enclosing_instance(context, call, class)?;
        let prefix = self.constructor_prefix(class);
        let mut candidates = self.declared_constructors(class, &prefix)?;
        candidates.retain(|candidate| {
            if matches!(call, ConstructorCall::Anonymous { .. })
                && candidate.access & PROTECTED != 0
            {
                return true;
            }
            if matches!(call, ConstructorCall::New { .. })
                && candidate.access & PROTECTED != 0
                && (self.module(class) != self.source_module(source)
                    || self.package(class) != self.source_package(source))
            {
                return false;
            }
            self.declaration_visible(class, candidate.access, source, Some(context), None)
        });
        if candidates.is_empty() {
            return Err(ConstructorLookupError::NoAccessibleConstructor(class));
        }
        Ok(ConstructorCandidates {
            candidates,
            prefix,
            enclosing_instance,
            enum_parameters,
        })
    }

    pub(in crate::java::compiler) fn enum_constants(&self, class: Class) -> Option<Vec<&str>> {
        if !self.is_enum_class(class) {
            return None;
        }
        Some(match class {
            Class::Binary(id) => self
                .classpath
                .ty(id)
                .fields
                .iter()
                .filter(|field| field.access & ENUM != 0)
                .map(|field| field.name.as_str())
                .collect(),
            Class::Source(id) => {
                let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
                    unreachable!("enum without an explicit declaration");
                };
                tree.body
                    .members
                    .iter()
                    .flat_map(|body| &body.constants)
                    .map(|constant| constant.name.text.as_str())
                    .collect()
            }
        })
    }

    pub(in crate::java::compiler) fn is_enum_class(&self, class: Class) -> bool {
        match class {
            Class::Binary(_) => self.access(class) & ENUM != 0,
            Class::Source(id) => matches!(self.declarations.ty(id).origin,
                TypeOrigin::Explicit(tree) if matches!(tree.kind, TypeDeclarationKind::Enum { .. })),
        }
    }

    pub(in crate::java::compiler) fn constructor_outer(&self, class: Class) -> Option<Class> {
        // Before constructor delegation the immediate receiver is uninitialized,
        // but its own enclosing instance is already a constructor argument.
        if let Class::Source(id) = class
            && self.early_anonymous_classes.borrow().contains(&id)
        {
            return self.constructor_outer(self.enclosing(class)?);
        }
        (!self.blocks_enclosing_instance(class)
            && !self.is_enum_class(class)
            && !self.is_interface_class(class))
        .then(|| self.enclosing(class))
        .flatten()
    }

    fn constructor_prefix(&self, class: Class) -> String {
        if self.is_enum_class(class) {
            ENUM_PARAMETERS.into()
        } else {
            self.constructor_outer(class)
                .map(|outer| self.class_descriptor(outer, 0))
                .unwrap_or_default()
        }
    }

    pub(in crate::java::compiler) fn outer_instance_field(&self, id: TypeId) -> Option<String> {
        self.constructor_outer(Class::Source(id))?;
        let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin else {
            return None;
        };
        let members = &tree.body.members.as_ref()?.declarations;
        (0..).map(|index| format!("this${index}")).find(|name| {
            !members.iter().any(|member| {
                matches!(&member.kind, MemberKind::Field(field)
                    if field.declarators.iter().any(|field| &field.name.text == name))
            })
        })
    }

    fn constructor_enclosing_instance(
        &self,
        context: TypeId,
        call: ConstructorCall,
        constructed: Class,
    ) -> Result<Option<EnclosingInstance>, ConstructorLookupError> {
        let explicit = match call {
            ConstructorCall::New { enclosing, .. }
            | ConstructorCall::Anonymous { enclosing, .. }
            | ConstructorCall::Super { enclosing } => enclosing,
            ConstructorCall::This | ConstructorCall::EnumConstant => None,
        };
        let Some(required) = self.constructor_outer(constructed) else {
            return if explicit.is_some() {
                Err(ConstructorLookupError::UnexpectedEnclosingInstance)
            } else {
                Ok(None)
            };
        };
        if let Some(actual) = explicit {
            return if self.is_subclass(actual, required) {
                Ok(Some(EnclosingInstance::Explicit(actual)))
            } else {
                Err(ConstructorLookupError::WrongEnclosingInstance { required, actual })
            };
        }
        let (mut candidate, implicit): (Option<Class>, fn(TypeId) -> EnclosingInstance) = match call
        {
            ConstructorCall::New {
                static_context: false,
                ..
            }
            | ConstructorCall::Anonymous {
                static_context: false,
                ..
            } => (Some(Class::Source(context)), EnclosingInstance::Lexical),
            ConstructorCall::This | ConstructorCall::Super { .. } => (
                self.constructor_outer(Class::Source(context)),
                EnclosingInstance::ConstructorParameter,
            ),
            _ => return Err(ConstructorLookupError::MissingEnclosingInstance { required }),
        };
        // A local class belongs to its lexical declaration scope. Unlike
        // a member class it cannot be inherited by an intervening subclass,
        // whose own receiver may still be uninitialized during super(...).
        let local = matches!(constructed, Class::Source(id) if self.declarations.ty(id).local.is_some());
        while let Some(class @ Class::Source(id)) = candidate {
            if class == required || (!local && self.is_subclass(class, required)) {
                return Ok(Some(implicit(id)));
            }
            candidate = self.constructor_outer(class);
        }
        Err(ConstructorLookupError::MissingEnclosingInstance { required })
    }

    fn declared_constructors<'a>(
        &'a self,
        class: Class,
        prefix: &str,
    ) -> Result<Vec<Candidate<'a>>, ConstructorLookupError> {
        if let Class::Binary(id) = class {
            return self
                .classpath
                .ty(id)
                .methods
                .iter()
                .enumerate()
                .filter(|(_, method)| method.name == "<init>" && method.access & SYNTHETIC == 0)
                .map(|(position, method)| {
                    let Some((_, "V")) = method_signature(&method.descriptor) else {
                        return Err(ConstructorLookupError::InvalidBinaryDescriptor(
                            method.descriptor.clone(),
                        ));
                    };
                    let Some(source_formals) = method.descriptor[1..].strip_prefix(prefix) else {
                        return Err(ConstructorLookupError::InvalidBinaryDescriptor(
                            method.descriptor.clone(),
                        ));
                    };
                    Ok(Candidate {
                        diamond_signature: None,
                        instantiation: None,
                        method: MethodId {
                            declaring_class: class,
                            position,
                        },
                        qualifier: class,
                        access: method.access,
                        generic: method.generic,
                        descriptor: Cow::Owned(format!("({source_formals}")),
                    })
                })
                .collect();
        }
        let Class::Source(id) = class else {
            unreachable!()
        };
        let declaration = self.declarations.ty(id);
        let mut record = None;
        let members = match declaration.origin {
            TypeOrigin::Explicit(tree) => {
                if let TypeDeclarationKind::Record { components, .. } = &tree.kind {
                    let mut descriptor = String::from("(");
                    for component in components {
                        descriptor.push_str(
                            &self
                                .descriptor_with_dimensions(
                                    declaration.source,
                                    Some(id),
                                    &component.ty,
                                    usize::from(component.varargs.is_some()),
                                )
                                .map_err(MethodLookupError::Descriptor)
                                .map_err(ConstructorLookupError::Overload)?,
                        );
                    }
                    descriptor.push_str(")V");
                    let access = if components
                        .last()
                        .is_some_and(|component| component.varargs.is_some())
                    {
                        VARARGS
                    } else {
                        0
                    };
                    record = Some((descriptor, access));
                }
                tree.body
                    .members
                    .as_ref()
                    .map_or(&[][..], |body| body.declarations.as_slice())
            }
            TypeOrigin::Implicit { members, .. } => members,
        };

        let mut candidates = Vec::new();
        for member in members {
            let MemberKind::Constructor(constructor) = &member.kind else {
                continue;
            };
            let (descriptor, varargs) = if let Some(parameters) = &constructor.parameters {
                let mut descriptor = self
                    .formal_descriptor(id, &parameters.formals, &constructor.type_parameters)
                    .map_err(MethodLookupError::Descriptor)
                    .map_err(ConstructorLookupError::Overload)?;
                descriptor.push('V');
                let varargs = parameters
                    .formals
                    .last()
                    .is_some_and(|parameter| parameter.varargs.is_some());
                (descriptor, if varargs { VARARGS } else { 0 })
            } else if let Some((descriptor, varargs)) = &record {
                (descriptor.clone(), *varargs)
            } else {
                return Err(ConstructorLookupError::NotInstantiable(class));
            };
            let mut access = modifiers(&member.modifiers) & VISIBILITY;
            if self.is_enum_class(class) {
                access = PRIVATE;
            }
            candidates.push(Candidate {
                diamond_signature: None,
                instantiation: None,
                method: MethodId {
                    declaring_class: class,
                    position: constructor.name.span.start,
                },
                qualifier: class,
                access: access | varargs,
                generic: !constructor.type_parameters.is_empty(),
                descriptor: Cow::Owned(descriptor),
            });
        }

        let access = if self.is_enum_class(class) {
            PRIVATE
        } else {
            self.access(class) & VISIBILITY
        };
        let implicit = match record {
            Some((descriptor, varargs))
                if candidates
                    .iter()
                    .all(|candidate| candidate.descriptor != descriptor) =>
            {
                Some((descriptor, access | varargs))
            }
            None if candidates.is_empty() => Some(("()V".into(), access)),
            _ => None,
        };
        if let Some((descriptor, access)) = implicit {
            candidates.push(Candidate {
                diamond_signature: None,
                instantiation: None,
                method: MethodId {
                    declaring_class: class,
                    position: IMPLICIT_CONSTRUCTOR_POSITION,
                },
                qualifier: class,
                access,
                generic: false,
                descriptor: Cow::Owned(descriptor),
            });
        }
        Ok(candidates)
    }

    pub(in crate::java::compiler) fn constructor_descriptors(
        &self,
        class: Class,
    ) -> Result<Vec<String>, ConstructorLookupError> {
        let prefix = self.constructor_prefix(class);
        Ok(self
            .declared_constructors(class, &prefix)?
            .into_iter()
            .map(|candidate| format!("({prefix}{}", &candidate.descriptor[1..]))
            .collect())
    }

    pub(in crate::java::compiler) fn source_constructor_descriptor(
        &self,
        owner: TypeId,
        position: usize,
    ) -> Result<Option<String>, ConstructorLookupError> {
        let class = Class::Source(owner);
        let prefix = self.constructor_prefix(class);
        Ok(self
            .declared_constructors(class, &prefix)?
            .into_iter()
            .find(|candidate| candidate.method.position == position)
            .map(|candidate| format!("({prefix}{}", &candidate.descriptor[1..])))
    }
}

#[cfg(test)]
mod tests;
