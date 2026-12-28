//! Resolve REST provider and callback type arguments, including inherited bindings.
use crate::java::classfile::{
    AnnotationValue, ClassFile,
    signatures::{self, Argument, Type},
};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

pub(crate) const MAPPER: &str = "jakarta/ws/rs/ext/ExceptionMapper";

// Only the erased exception class is needed. Propagate each type variable
// by position so a superclass may reorder parameters or rename them.
fn parent_arguments(
    signature: Option<&signatures::ClassSignature>,
    parent: &str,
    actual: &[Option<String>],
) -> Vec<Option<String>> {
    let Some(sig) = signature else { return vec![] };
    let args = sig
        .parents
        .iter()
        .find_map(|ty| match ty {
            Type::Class {
                name, arguments, ..
            } if name == parent => Some(arguments.as_slice()),
            _ => None,
        })
        .unwrap_or_default();
    args.iter()
        .map(|arg| match arg {
            Argument::Exact(Type::Class { name, .. }) => Some(name.clone()),
            Argument::Exact(Type::Array(item)) if matches!(item.as_ref(), Type::Primitive('B')) => {
                Some("[B".into())
            }
            Argument::Exact(Type::Variable(var)) => sig
                .parameters
                .iter()
                .position(|p| &p.name == var)
                .and_then(|i| actual.get(i)?.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn exception<'a>(
    class: &'a ClassFile,
    ancestors: impl Iterator<Item = &'a ClassFile>,
) -> Result<String> {
    argument(class, ancestors, MAPPER)
}

pub(crate) fn argument<'a>(
    class: &'a ClassFile,
    ancestors: impl Iterator<Item = &'a ClassFile>,
    contract: &str,
) -> Result<String> {
    let classes: BTreeMap<_, _> = ancestors.map(|c| (c.name.as_str(), c)).collect();
    let mut pending = vec![(class, Vec::<Option<String>>::new())];
    let mut seen = BTreeMap::new();
    let mut mapped = None;
    while let Some((current, actual)) = pending.pop() {
        if let Some(previous) = seen.insert(&current.name, actual.clone()) {
            ensure!(
                previous == actual,
                "conflicting provider type arguments on {}",
                current.name
            );
            continue;
        }
        let signature = current.signature.as_deref().and_then(signatures::class);
        // Walk the actual class hierarchy even when a Signature attribute is
        // absent. An inherited request filter must not be skipped.
        for parent in current.super_class.iter().chain(&current.interfaces) {
            if matches!(
                parent.as_str(),
                "java/lang/Object" | "java/io/Serializable" | "java/lang/Cloneable"
            ) {
                continue;
            }
            let args = parent_arguments(signature.as_ref(), parent, &actual);
            if parent == contract {
                let [Some(error)] = args.as_slice() else {
                    bail!("unresolved REST exception mapper type: {}", class.name);
                };
                ensure!(
                    mapped.as_ref().is_none_or(|old| old == error),
                    "conflicting REST exception mapper types: {}",
                    class.name
                );
                mapped = Some(error.clone());
            } else if let Some(base) = classes.get(parent.as_str()) {
                pending.push((*base, args));
            } else if contract == MAPPER {
                bail!(
                    "REST providers require runtime integration: {}",
                    class.name.replace('/', ".")
                );
            }
        }
    }
    mapped.with_context(|| {
        format!(
            "REST providers require runtime integration: {}",
            class.name.replace('/', ".")
        )
    })
}

pub(crate) fn priority(class: &ClassFile) -> Result<i32> {
    let priority = match class
        .runtime_annotations(|d| d == "Ljakarta/annotation/Priority;")?
        .first()
    {
        None => 5000,
        Some(a) => match a.elements.get("value") {
            Some(AnnotationValue::Integer(priority)) => *priority,
            _ => bail!("invalid @Priority on {}", class.name),
        },
    };
    Ok(priority)
}
