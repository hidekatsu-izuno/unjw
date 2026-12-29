//! Discover classfile type arguments without instantiating providers.
use super::*;
use crate::java::compiler::emit::rest::mapper;
use std::collections::{BTreeMap, BTreeSet};

// The archive and namespace remapping are fixed for one Linker. Keep
// only REST descendants, never a second full copy of the CDI graph.
// Contract membership is independent of Application / Client registration.
type Candidates = std::rc::Rc<[(i32, String, String)]>;
#[derive(Default)]
pub(in crate::wasm::bytecode) struct Index {
    implementations: BTreeMap<String, Vec<String>>,
    candidates: BTreeMap<String, Candidates>,
}

impl Index {
    fn from_graph(graph: &std::collections::HashMap<String, Vec<String>>) -> Self {
        let mut index = Self::default();
        for api in graph
            .keys()
            .filter(|name| name.starts_with("jakarta/ws/rs/"))
        {
            let mut seen = BTreeSet::new();
            let mut pending = vec![api.as_str()];
            while let Some(parent) = pending.pop() {
                for name in graph.get(parent).into_iter().flatten() {
                    if name != api && seen.insert(name.as_str()) {
                        pending.push(name);
                    }
                }
            }
            index
                .implementations
                .insert(api.clone(), seen.into_iter().map(str::to_owned).collect());
        }
        index
    }

    fn names(&self, contract: &str) -> &[String] {
        self.implementations
            .get(contract)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

fn index<R: Read + Seek>(l: &mut Linker<R>) -> &mut Index {
    if l.rest_contracts.is_none() {
        let index = match &l.bean_subtypes {
            Some(graph) => Index::from_graph(graph),
            None => Index::from_graph(&l.classes.bean_subtypes(|_| {})),
        };
        l.rest_contracts = Some(index);
    }
    l.rest_contracts.as_mut().unwrap()
}

// Apply @ConstrainedTo
// before resolving generic type arguments or touching provider constructors.
pub(super) fn registrations<R: Read + Seek>(
    contracts: &[&'static str],
    excluded_runtime: &str,
    l: &mut Linker<R>,
) -> Result<(BTreeMap<String, Vec<&'static str>>, Vec<u32>)> {
    use crate::java::classfile::AnnotationValue;
    let mut providers = BTreeMap::<String, Vec<&'static str>>::new();
    let mut excluded = Vec::new();
    if contracts.is_empty() {
        return Ok((providers, excluded));
    }
    let index = index(l);
    for &api in contracts {
        for name in index.names(api) {
            providers.entry(name.clone()).or_default().push(api);
        }
    }
    let mut selected = BTreeMap::new();
    for (name, roles) in providers {
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        if file.access & ABSTRACT != 0 {
            continue;
        }
        let annotations = file.runtime_annotations(|a| a == "Ljakarta/ws/rs/ConstrainedTo;")?;
        if annotations.iter().any(|a|matches!(a.elements.get("value"),Some(AnnotationValue::Enum{name,..}) if name==excluded_runtime)){
            excluded.push(l.classes.load(&name)?);
        } else {
            selected.insert(name,roles);
        }
    }
    Ok((selected, excluded))
}

pub(super) fn candidates<R: Read + Seek>(
    contract: &str,
    l: &mut Linker<R>,
) -> Candidates {
    let index = index(l);
    if let Some(candidates) = index.candidates.get(contract) {
        return candidates.clone();
    }
    let mut candidates = Vec::new();
    for name in index.names(contract).to_vec() {
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        if file.access & ABSTRACT != 0 {
            continue;
        }
        if matches!(
            contract,
            super::server::converters::PROVIDER
                | super::server::filters::FILTER
                | super::server::outgoing::FILTER
                | client::provider::interceptors::READ
                | client::provider::interceptors::WRITE
        ) {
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
    candidates.sort_unstable();
    if contract == super::server::outgoing::FILTER {
        candidates.reverse();
    }
    let candidates: Candidates = candidates.into();
    l.rest_contracts
        .as_mut()
        .unwrap()
        .candidates
        .insert(contract.to_owned(), candidates.clone());
    candidates
}

#[cfg(test)]
mod tests {
    use super::Index;
    #[test]
    fn contracts_share_descendants_but_not_registration_state() {
        let reader = "jakarta/ws/rs/ext/MessageBodyReader";
        let writer = "jakarta/ws/rs/ext/MessageBodyWriter";
        let graph = std::collections::HashMap::from([
            (reader.to_owned(), vec!["Left".into(), "Right".into()]),
            (writer.to_owned(), vec!["Right".into()]),
            ("Left".into(), vec!["Both".into()]),
            ("Right".into(), vec!["Both".into()]),
            ("Both".into(), vec!["Right".into()]),
            ("other/Service".into(), vec!["Unrelated".into()]),
        ]);
        let index = Index::from_graph(&graph);
        assert_eq!(index.names(reader), ["Both", "Left", "Right"]);
        assert_eq!(index.names(writer), ["Both", "Right"]);
        assert_eq!(index.implementations.len(), 2);
        assert!(index.candidates.is_empty());
    }
}
