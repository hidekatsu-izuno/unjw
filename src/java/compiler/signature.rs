//! Generic types shared by source attribution and JVM Signature attributes.

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) enum Type {
    Primitive(char),
    Array(Box<Self>),
    Variable(String),
    Intersection(Vec<Self>),
    Class {
        name: String,
        arguments: Vec<Argument>,
        owner: Option<Box<Self>>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) enum Argument {
    Exact(Type),
    Extends(Type),
    Super(Type),
    Any,
}

pub(super) struct ClassSignature {
    pub parameters: Vec<TypeParameter>,
    pub parents: Vec<Type>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct MethodSignature {
    pub parameters: Vec<TypeParameter>,
    pub formals: Vec<Type>,
    pub result: Type,
    pub throws: Vec<Type>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct TypeParameter {
    pub name: String,
    pub bounds: Vec<Type>,
}

impl Type {
    pub fn class(name: impl Into<String>) -> Self {
        Self::Class {
            owner: None,
            name: name.into(),
            arguments: Vec::new(),
        }
    }

    pub fn descriptor(&self) -> Option<String> {
        Some(match self {
            Self::Primitive(code) => code.to_string(),
            Self::Array(component) => format!("[{}", component.descriptor()?),
            Self::Class { name, .. } => format!("L{name};"),
            Self::Variable(_) => return None,
            Self::Intersection(bounds) => return bounds.first()?.descriptor(),
        })
    }

    pub fn requires_signature(&self) -> bool {
        match self {
            Self::Variable(_) | Self::Intersection(_) => true,
            Self::Array(component) => component.requires_signature(),
            Self::Class {
                arguments, owner, ..
            } => owner.is_some() || !arguments.is_empty(),
            Self::Primitive(_) => false,
        }
    }

    /// A local inferred with `var` can contain intersections even inside
    /// type arguments. Such a type has no JVM field signature.
    pub fn is_denotable(&self) -> bool {
        match self {
            Self::Intersection(_) => false,
            Self::Array(component) => component.is_denotable(),
            Self::Class { arguments, owner, .. } => {
                owner.as_deref().is_none_or(Self::is_denotable)
                    && arguments.iter().all(|argument| match argument {
                        Argument::Exact(ty) | Argument::Extends(ty) | Argument::Super(ty) => {
                            ty.is_denotable()
                        }
                        Argument::Any => true,
                    })
            }
            Self::Primitive(_) | Self::Variable(_) => true,
        }
    }

    pub fn uses_type_variables(&self) -> bool {
        match self {
            Self::Variable(_) => true,
            Self::Intersection(bounds) => bounds.iter().any(Self::uses_type_variables),
            Self::Array(component) => component.uses_type_variables(),
            Self::Class {
                arguments, owner, ..
            } => {
                owner.as_deref().is_some_and(Self::uses_type_variables)
                    || arguments.iter().any(|argument| match argument {
                        Argument::Exact(ty) | Argument::Extends(ty) | Argument::Super(ty) => {
                            ty.uses_type_variables()
                        }
                        Argument::Any => false,
                    })
            }
            Self::Primitive(_) => false,
        }
    }

    pub fn mentions_variable(&self, variable: &str) -> bool {
        match self {
            Self::Variable(name) => name == variable,
            Self::Intersection(bounds) => {
                bounds.iter().any(|bound| bound.mentions_variable(variable))
            }
            Self::Array(component) => component.mentions_variable(variable),
            Self::Class {
                arguments, owner, ..
            } => {
                owner
                    .as_deref()
                    .is_some_and(|t| t.mentions_variable(variable))
                    || arguments.iter().any(|argument| match argument {
                        Argument::Exact(ty) | Argument::Extends(ty) | Argument::Super(ty) => {
                            ty.mentions_variable(variable)
                        }
                        Argument::Any => false,
                    })
            }
            Self::Primitive(_) => false,
        }
    }

    pub fn is_reifiable(&self) -> bool {
        match self {
            Self::Variable(_) => false,
            Self::Intersection(_) => false,
            Self::Array(component) => component.is_reifiable(),
            Self::Class {
                arguments, owner, ..
            } => {
                owner.as_deref().is_none_or(Self::is_reifiable)
                    && arguments.iter().all(|arg| matches!(arg, Argument::Any))
            }
            Self::Primitive(_) => true,
        }
    }

    pub fn write(&self, out: &mut String) {
        match self {
            Self::Primitive(code) => out.push(*code),
            Self::Array(component) => {
                out.push('[');
                component.write(out);
            }
            Self::Variable(name) => {
                out.push('T');
                out.push_str(name);
                out.push(';');
            }
            // The signature format has no field type for an inferred intersection.
            Self::Intersection(bounds) => bounds[0].write(out),
            Self::Class {
                name,
                arguments,
                owner,
            } => {
                if let Some(outer) = owner {
                    outer.write(out);
                    out.pop(); // replace the owner's terminating ';' by a member suffix
                    out.push('.');
                    let Self::Class { name: prefix, .. } = outer.as_ref() else {
                        unreachable!()
                    };
                    out.push_str(&name[prefix.len() + 1..]);
                } else {
                    out.push('L');
                    out.push_str(name);
                }
                if !arguments.is_empty() {
                    out.push('<');
                    for argument in arguments {
                        let ty = match argument {
                            Argument::Exact(ty) => ty,
                            Argument::Extends(ty) => {
                                out.push('+');
                                ty
                            }
                            Argument::Super(ty) => {
                                out.push('-');
                                ty
                            }
                            Argument::Any => {
                                out.push('*');
                                continue;
                            }
                        };
                        ty.write(out);
                    }
                    out.push('>');
                }
                out.push(';');
            }
        }
    }

    pub fn signature(&self) -> String {
        let mut signature = String::new();
        self.write(&mut signature);
        signature
    }

    pub fn substitute(&self, bindings: &[(&str, &Argument)]) -> Option<Self> {
        Some(match self {
            Self::Primitive(_) => self.clone(),
            Self::Array(component) => Self::Array(Box::new(component.substitute(bindings)?)),
            Self::Variable(name) => bindings
                .iter()
                .find_map(|(parameter, argument)| (*parameter == name).then(|| argument.upper()))?,
            Self::Intersection(bounds) => Self::Intersection(
                bounds
                    .iter()
                    .map(|bound| bound.substitute(bindings))
                    .collect::<Option<_>>()?,
            ),
            Self::Class {
                name,
                arguments,
                owner,
            } => Self::Class {
                owner: match owner {
                    Some(t) => Some(Box::new(t.substitute(bindings)?)),
                    None => None,
                },
                name: name.clone(),
                arguments: arguments
                    .iter()
                    .map(|arg| arg.substitute(bindings))
                    .collect::<Option<_>>()?,
            },
        })
    }
}

impl Argument {
    pub fn upper(&self) -> Type {
        match self {
            Self::Exact(ty) | Self::Extends(ty) => ty.clone(),
            Self::Super(_) | Self::Any => Type::class("java/lang/Object"),
        }
    }

    fn substitute(&self, bindings: &[(&str, &Argument)]) -> Option<Self> {
        Some(match self {
            Self::Exact(Type::Variable(name)) => {
                bindings.iter().find_map(|(parameter, argument)| {
                    (*parameter == name).then(|| (*argument).clone())
                })?
            }
            Self::Exact(ty) => Self::Exact(ty.substitute(bindings)?),
            Self::Extends(ty) => Self::Extends(ty.substitute(bindings)?),
            Self::Super(ty) => Self::Super(ty.substitute(bindings)?),
            Self::Any => Self::Any,
        })
    }
}

use crate::java::classfile::signatures as jvm;

pub(super) fn class(signature: &str) -> Option<ClassSignature> {
    let signature = jvm::class(signature)?;
    Some(ClassSignature {
        parameters: signature.parameters.into_iter().map(Into::into).collect(),
        parents: signature.parents.into_iter().map(Into::into).collect(),
    })
}

pub(super) fn field(signature: &str) -> Option<Type> {
    jvm::field(signature).map(Into::into)
}

pub(super) fn method(signature: &str) -> Option<MethodSignature> {
    let signature = jvm::method(signature)?;
    Some(MethodSignature {
        parameters: signature.parameters.into_iter().map(Into::into).collect(),
        formals: signature.formals.into_iter().map(Into::into).collect(),
        result: signature.result.into(),
        throws: signature.throws.into_iter().map(Into::into).collect(),
    })
}

impl From<jvm::Type> for Type {
    fn from(ty: jvm::Type) -> Self {
        match ty {
            jvm::Type::Primitive(code) => Self::Primitive(code),
            jvm::Type::Variable(name) => Self::Variable(name),
            jvm::Type::Array(component) => Self::Array(Box::new((*component).into())),
            jvm::Type::Class {
                name,
                arguments,
                owner,
            } => Self::Class {
                owner: owner.map(|t| Box::new((*t).into())),
                name,
                arguments: arguments.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<jvm::Argument> for Argument {
    fn from(argument: jvm::Argument) -> Self {
        match argument {
            jvm::Argument::Exact(ty) => Self::Exact(ty.into()),
            jvm::Argument::Extends(ty) => Self::Extends(ty.into()),
            jvm::Argument::Super(ty) => Self::Super(ty.into()),
            jvm::Argument::Any => Self::Any,
        }
    }
}

impl From<jvm::TypeParameter> for TypeParameter {
    fn from(parameter: jvm::TypeParameter) -> Self {
        Self {
            name: parameter.name,
            bounds: parameter.bounds.into_iter().map(Into::into).collect(),
        }
    }
}
