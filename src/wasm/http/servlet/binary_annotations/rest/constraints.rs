//! Index only the need for validation. The executable validator resolves
//! declarations and groups, so a repeated interface does not run checks twice.
use super::*;
use crate::java::classfile::{Method, PRIVATE, PROTECTED, TypeAnnotationTarget as Target};
use std::collections::BTreeSet;

pub(super) fn ancestors(
    class: &ClassFile,
    mut resolve: impl FnMut(&str) -> Result<Option<ClassFile>>,
) -> Result<Vec<ClassFile>> {
    let parents = |file: &ClassFile| {
        file.super_class
            .iter()
            .chain(&file.interfaces)
            .cloned()
            .collect::<Vec<_>>()
    };
    let mut pending = std::collections::VecDeque::from(parents(class));
    let mut seen = BTreeSet::from([class.name.clone()]);
    let mut result = Vec::new();
    while let Some(name) = pending.pop_front() {
        if name == "java/lang/Object" || !seen.insert(name.clone()) {
            continue;
        }
        if let Some(parent) = resolve(&name)? {
            pending.extend(parents(&parent));
            result.push(parent);
        }
    }
    // REST method lookup prefers superclass declarations over interfaces.
    // Keep breadth-first order within each group.
    result.sort_by_key(|owner| owner.access & INTERFACE != 0);
    Ok(result)
}

pub(super) fn bean(
    owner: &ClassFile,
    mut constraint: impl FnMut(&RuntimeAnnotation) -> Result<bool>,
) -> Result<bool> {
    for ann in owner.runtime_annotations(|_| true)? {
        if constraint(&ann)? {
            return Ok(true);
        }
    }
    for field in &owner.fields {
        if field.access & (STATIC | SYNTHETIC) != 0 {
            continue;
        }
        for ann in owner.runtime_member_annotations(&field.name, &field.descriptor, true)? {
            if constraint(&ann)? {
                return Ok(true);
            }
        }
        for ann in owner.type_annotations(field.visible_type_annotations.as_deref())? {
            if constraint(&ann.annotation)? {
                return Ok(true);
            }
        }
    }
    for m in &owner.methods {
        if m.access & (STATIC | SYNTHETIC) != 0
            || !m.descriptor.starts_with("()")
            || !(m.name.starts_with("get") || m.name.starts_with("is"))
        {
            continue;
        }
        for ann in owner.runtime_member_annotations(&m.name, &m.descriptor, false)? {
            if constraint(&ann)? {
                return Ok(true);
            }
        }
        for ann in owner.type_annotations(m.visible_type_annotations.as_deref())? {
            if matches!(ann.target, Target::Return) && constraint(&ann.annotation)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn arguments(method: &Method) -> &str {
    method
        .descriptor
        .split_once(')')
        .map_or(&method.descriptor, |(args, _)| args)
}

const SELECT: &str = "Ljakarta/validation/executable/ValidateOnExecution;";

pub(super) fn method(
    class: &ClassFile,
    bridges: &[&Method],
    endpoint: &Method,
    ancestors: &[ClassFile],
    result: bool,
    settings: &crate::wasm::validation_xml::Settings,
    validation: &mut Validation,
    mut constraint: impl FnMut(&RuntimeAnnotation) -> Result<bool>,
) -> Result<bool> {
    // An erased generic interface and a covariant return can have a
    // different descriptor from the method called by the generated servlet.
    let mut signatures = BTreeSet::from([arguments(endpoint)]);
    signatures.extend(bridges.iter().copied().map(arguments));
    let mut declarations = Vec::new();
    for owner in std::iter::once(class).chain(ancestors) {
        for m in &owner.methods {
            if m.name != endpoint.name
                || m.access & (STATIC | SYNTHETIC | PRIVATE) != 0
                || !signatures.contains(arguments(m))
            {
                continue;
            }
            if m.access & (PUBLIC | PROTECTED) == 0
                && owner.name.rsplit_once('/').map(|p| p.0)
                    != class.name.rsplit_once('/').map(|p| p.0)
            {
                continue;
            }
            if let Some(bean) = settings
                .beans
                .as_ref()
                .and_then(|beans| beans.get(&owner.name))
                && !bean.methods.is_empty()
                && let Some(mapped) = bean.methods.get(&format!("{}{})", m.name, arguments(m)))
            {
                validation.parameters |= mapped
                    .parameters
                    .iter()
                    .any(|p| !p.rules.is_empty() || !p.containers.is_empty())
                    || mapped.cross.is_some();
                validation.result |= result && mapped.result.is_some();
            }
            let annotations = owner.runtime_member_annotations(&m.name, &m.descriptor, false)?;
            for ann in &annotations {
                if constraint(ann)? {
                    validation.parameters |= !ann.descriptor.starts_with("Ljakarta/validation/");
                    validation.result |= result;
                }
            }
            declarations.push((owner, annotations));
            for ann in owner.type_annotations(m.visible_type_annotations.as_deref())? {
                if constraint(&ann.annotation)? {
                    match ann.target {
                        Target::Parameter(_) => validation.parameters = true,
                        Target::Return => validation.result |= result,
                        _ => {}
                    }
                }
            }
            if owner.name != class.name
                && let Some(params) = owner.runtime_parameter_annotations(&m.name, &m.descriptor)?
            {
                for ann in params.into_iter().flatten() {
                    validation.parameters |= constraint(&ann)?;
                }
            }
        }
    }
    if !settings.enabled {
        return Ok(false);
    }
    // Validation follows the original declaration even if the overriding
    // method replaced all REST annotations. Do not mistake an unrelated
    // overload or a parallel interface for an overridden method.
    let mut original = None;
    for (owner, annotations) in &declarations {
        if declarations.len() > 1 && overrides(owner, &declarations, ancestors) {
            if annotations.iter().any(|a| a.descriptor == SELECT) {
                validation.invalid_override = true;
                return Ok(false);
            }
        } else if original.is_none() {
            original = Some((owner, annotations));
        }
    }
    let Some((owner, annotations)) = original else {
        return Ok(false);
    };
    let class_annotations = owner.runtime_annotations(|d| d == SELECT)?;
    Ok(enabled(endpoint, annotations, &class_annotations, settings))
}

fn overrides(
    owner: &ClassFile,
    declarations: &[(&ClassFile, Vec<RuntimeAnnotation>)],
    ancestors: &[ClassFile],
) -> bool {
    let mut pending = owner.super_class.iter().chain(&owner.interfaces).collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if !seen.insert(name) {
            continue;
        }
        if declarations.iter().any(|(parent, _)| parent.name == *name) {
            return true;
        }
        if let Some(parent) = ancestors.iter().find(|p| p.name == *name) {
            pending.extend(parent.super_class.iter().chain(&parent.interfaces));
        }
    }
    false
}

// Resolve the mode before emitting the servlet. Parameter binding and
// validation of the resource bean are independent of executable checks.
fn enabled(
    method: &Method,
    attrs: &[RuntimeAnnotation],
    class: &[RuntimeAnnotation],
    settings: &crate::wasm::validation_xml::Settings,
) -> bool {
    let getter = method.descriptor.starts_with("()")
        && ((method.name.starts_with("get")
            && method.name.len() > 3
            && method.descriptor != "()V")
            || (method.name.starts_with("is")
                && method.name.len() > 2
                && method.descriptor == "()Z"));
    let required = if getter {
        "GETTER_METHODS"
    } else {
        "NON_GETTER_METHODS"
    };
    for (scope, method_level) in [(attrs, true), (class, false)] {
        let Some(annotation) = scope.iter().find(|a| a.descriptor == SELECT) else {
            continue;
        };
        let Some(AnnotationValue::Array(values)) = annotation.elements.get("type") else {
            if method_level {
                return true;
            }
            continue;
        };
        let has = |mode: &str| {
            values
                .iter()
                .any(|v| matches!(v,AnnotationValue::Enum{name,..} if name==mode))
        };
        if values.is_empty() {
            continue;
        }
        if has("IMPLICIT") {
            if method_level {
                return true;
            }
            if values.len() == 1 {
                continue;
            }
        }
        return has("ALL") || has(required);
    }
    getter || settings.types.contains(required)
}
