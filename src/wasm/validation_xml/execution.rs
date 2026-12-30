//! Decide executable validation once when linking CDI and REST entry points.
use crate::java::classfile::{AnnotationValue, RuntimeAnnotation};

pub(in crate::wasm) const SELECT: &str = "Ljakarta/validation/executable/ValidateOnExecution;";

pub(in crate::wasm) fn getter_stem<'a>(name: &'a str, descriptor: &str) -> Option<&'a str> {
    let result = descriptor.strip_prefix("()")?;
    if result == "V" {
        return None;
    }
    let stem = name.strip_prefix("get").or_else(|| {
        if result == "Z" {
            name.strip_prefix("is")
        } else {
            None
        }
    })?;
    (!stem.is_empty()).then_some(stem)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::wasm) enum Execution {
    Enabled,
    Disabled,
    Invalid,
}

impl Execution {
    // Jakarta Validation 3.1 §11.1.2. IMPLICIT on a type defers to the
    // integration default. On a member it opts that member into validation.
    pub(in crate::wasm) fn resolve(
        member: &[RuntimeAnnotation],
        owner: &[RuntimeAnnotation],
        mode: &str,
        default: bool,
    ) -> Self {
        let mut enabled = default;
        for (annotations, is_member) in [(owner, false), (member, true)] {
            let Some(annotation) = annotations.iter().find(|a| a.descriptor == SELECT) else {
                continue;
            };
            let types = match annotation.elements.get("type") {
                None => {
                    enabled |= is_member;
                    continue;
                }
                Some(AnnotationValue::Array(types)) => types,
                Some(_) => return Self::Invalid,
            };
            let mut implicit = false;
            let mut explicit = false;
            let mut matches = false;
            for ty in types {
                let AnnotationValue::Enum { name, .. } = ty else {
                    return Self::Invalid;
                };
                if name == "IMPLICIT" {
                    implicit = true;
                } else {
                    explicit = true;
                    matches |= name == "ALL" || name == mode;
                }
            }
            if implicit {
                if explicit {
                    return Self::Invalid;
                }
                enabled |= is_member;
            } else {
                // An empty list and NONE both opt out. NONE alongside
                // other explicit types has no effect on those types.
                enabled = matches;
            }
        }
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}
