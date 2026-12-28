//! Select exception handlers once per deployment. Keep other providers
//! fail-closed: a provider may enforce access controls before invocation.
use super::*;
use crate::java::compiler::emit::rest::{Mapper, VALIDATION_ERROR, VIOLATION, mapper, mapper_holder};
use std::{cmp::Reverse, sync::Arc};

const WEB: &str = "jakarta/ws/rs/WebApplicationException";

fn exception(
    class: &ClassFile,
    load: &mut impl FnMut(&str) -> Result<Option<ClassFile>>,
) -> Result<String> {
    ensure!(
        class.access & (PUBLIC | ABSTRACT) == PUBLIC
            && class
                .methods
                .iter()
                .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0),
        "REST exception mapper requires a public no-arg constructor: {}",
        class.name
    );
    let ancestors = constraints::ancestors(class, |name| {
        if name.starts_with("jakarta/ws/rs/") || name.starts_with("java/") {
            Ok(None)
        } else {
            load(name)
        }
    })?;
    mapper::exception(class, ancestors.iter())
}

pub(super) fn discover(
    providers: Vec<ClassFile>,
    release: u16,
    generated: &mut BTreeMap<String, Vec<u8>>,
    mut load: impl FnMut(&str) -> Result<Option<ClassFile>>,
) -> Result<Arc<[Mapper]>> {
    let mut chosen = BTreeMap::<String, (i32, String)>::new();
    for class in providers {
        // EntityPart discovers these providers in the guest. A class that
        // also implements a filter must still go through the strict check.
        if class.super_class.as_deref() == Some("java/lang/Object")
            && !class.interfaces.is_empty()
            && class.interfaces.iter().all(|name| matches!(
                name.as_str(),
                "jakarta/ws/rs/ext/MessageBodyReader" | "jakarta/ws/rs/ext/MessageBodyWriter"
                    | "jakarta/ws/rs/ext/ParamConverterProvider"
            ))
        {
            ensure!(
                class.access & (PUBLIC | ABSTRACT) == PUBLIC
                    && class.methods.iter().any(|m| {
                        m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0
                    }),
                "REST entity provider requires a public no-arg constructor: {}",
                class.name
            );
            for contract in &class.interfaces {
                if contract != "jakarta/ws/rs/ext/ParamConverterProvider" {
                    mapper::argument(&class, std::iter::empty(), contract)?;
                }
            }
            continue;
        }
        let error = exception(&class, &mut load)?;
        let priority = mapper::priority(&class)?;
        let candidate = (priority, class.name);
        if chosen.get(&error).is_none_or(|old| candidate < *old) {
            chosen.insert(error, candidate);
        }
    }
    let mut handlers = vec![];
    if !chosen.contains_key(WEB) {
        handlers.push(Mapper {
            error: WEB.into(),
            holder: None,
            validation_error: false,
        });
    }
    // An application ValidationException mapper replaces the default for
    // both violation and non-violation failures. A narrower mapper replaces
    // only its own type. Keep these ahead of RuntimeException and Throwable.
    if !chosen.contains_key(VALIDATION_ERROR) {
        for error in [VIOLATION, VALIDATION_ERROR] {
            if !chosen.contains_key(error) {
                handlers.push(Mapper {
                    error: error.into(),
                    holder: None,
                    validation_error: true,
                });
            }
        }
    }
    for (index, (error, (_, provider))) in chosen.into_iter().enumerate() {
        let holder = format!("unjw/rest/ExceptionMapper{index}");
        generated.insert(holder.clone(), mapper_holder(&holder, &provider, release)?);
        handlers.push(Mapper {
            error,
            holder: Some(holder),
            validation_error: false,
        });
    }
    // The JVM selects the first matching typed catch. Put subclasses first,
    // including the default WebApplicationException handler.
    if handlers.len() > 1 {
        let mut depths = BTreeMap::new();
        for handler in &mut handlers {
            let mut name = handler.error.clone();
            let mut seen = BTreeSet::new();
            while name != "java/lang/Throwable" {
                ensure!(
                    name != "java/lang/Object" && seen.insert(name.clone()),
                    "invalid REST exception mapper type {}",
                    handler.error
                );
                name = match crate::wasm::bytecode::runtime_parent(&name) {
                    Some(parent) => parent.to_owned(),
                    None => load(&name)?
                        .and_then(|class| class.super_class)
                        .with_context(|| format!("unknown REST exception type {name}"))?,
                };
            }
            handler.validation_error = seen.contains(VALIDATION_ERROR);
            depths.insert(handler.error.clone(), seen.len());
        }
        handlers.sort_by_key(|mapper| Reverse(depths[&mapper.error]));
    }
    Ok(handlers.into())
}
