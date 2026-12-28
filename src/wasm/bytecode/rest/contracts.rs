//! Discover classfile type arguments without instantiating providers.
use super::*;
use crate::java::compiler::emit::rest::mapper;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn candidates<R: Read + Seek>(
    contract: &str,
    l: &mut Linker<R>,
) -> Vec<(i32, String, String)> {
    let mut children = l.classes.bean_subtypes(|_| {});
    let mut pending = vec![contract.to_owned()];
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();
    while let Some(parent) = pending.pop() {
        for name in children.remove(&parent).unwrap_or_default() {
            if !seen.insert(name.clone()) {
                continue;
            }
            pending.push(name.clone());
            let Some(file) = l.classes.bean_file(&name) else {
                continue;
            };
            if file.access & ABSTRACT != 0 {
                continue;
            }
            if contract == super::server::converters::PROVIDER {
                // ParamConverterProvider has a generic method, not a type parameter.
                if let Ok(priority) = mapper::priority(&file) {
                    candidates.push((priority, name, String::new()));
                }
                continue;
            }
            let mut ancestors = BTreeMap::new();
            let mut todo = vec![file.clone()];
            while let Some(base) = todo.pop() {
                for ty in base.super_class.iter().chain(&base.interfaces) {
                    if ty.starts_with("java/")
                        || ty.starts_with("jakarta/ws/rs/")
                        || ancestors.contains_key(ty)
                    {
                        continue;
                    }
                    if let Some(parent) = l.classes.bean_file(ty) {
                        todo.push(parent.clone());
                        ancestors.insert(ty.clone(), parent);
                    }
                }
            }
            // Ignore unresolved providers unless the Application registers
            // them. Any unmatched registration below fails before bind.
            if let (Ok(priority), Ok(error)) = (
                mapper::priority(&file),
                mapper::argument(&file, ancestors.values().map(|f| f.as_ref()), contract),
            ) {
                candidates.push((priority, name, error));
            }
        }
    }
    candidates.sort_unstable();
    candidates
}
