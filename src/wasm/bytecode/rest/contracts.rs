//! Discover classfile type arguments without instantiating providers.
use super::*;
use crate::java::compiler::emit::rest::mapper;
use std::collections::{BTreeMap, BTreeSet};

// The archive and namespace remapping are fixed for one Linker. Keep
// only REST descendants, never a second full copy of the CDI graph.
// Contract membership is independent of Application / Client registration.
type BoundProviders = std::rc::Rc<[(String, Vec<String>)]>;
type Candidates = std::rc::Rc<[(i32, String, String)]>;
#[derive(Default)]
pub(in crate::wasm::bytecode) struct Index {
    implementations: BTreeMap<String, Vec<String>>,
    candidates: BTreeMap<String, Candidates>,
    metadata: BTreeMap<String, ProviderInfo>,
    bound: BTreeMap<String, BoundProviders>,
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

#[derive(Default, Clone, Copy)]
pub(super) struct ProviderInfo {
    concrete: bool,
    pub(super) client_only: bool,
    server_only: bool,
    pub(super) pre_matching: bool,
}

impl ProviderInfo {
    fn excludes(self, runtime: &str) -> bool {
        match runtime {
            "CLIENT" => self.client_only,
            "SERVER" => self.server_only,
            _ => unreachable!(),
        }
    }
}

fn read_provider_info(file: &crate::java::classfile::ClassFile) -> Result<ProviderInfo> {
    use crate::java::classfile::AnnotationValue;
    const LIMIT: &str = "Ljakarta/ws/rs/ConstrainedTo;";
    const EARLY: &str = "Ljakarta/ws/rs/container/PreMatching;";
    if file.access & ABSTRACT != 0 {
        return Ok(ProviderInfo::default());
    }
    let mut info = ProviderInfo {
        concrete: true,
        ..ProviderInfo::default()
    };
    for a in file.runtime_annotations(|d| d == LIMIT || d == EARLY)? {
        if a.descriptor == EARLY {
            info.pre_matching = true;
        } else if let Some(AnnotationValue::Enum { name, .. }) = a.elements.get("value") {
            info.client_only |= name == "CLIENT";
            info.server_only |= name == "SERVER";
        }
    }
    Ok(info)
}

pub(super) fn provider_info<R: Read + Seek>(name: &str, l: &mut Linker<R>) -> Result<ProviderInfo> {
    if let Some(info) = index(l).metadata.get(name) {
        return Ok(*info);
    }
    let Some(file) = l.classes.bean_file(name) else {
        return Ok(ProviderInfo::default());
    };
    let info = read_provider_info(&file)?;
    index(l).metadata.insert(name.to_owned(), info);
    Ok(info)
}

// Both generation paths must agree on the field layout, even if the
// request dispatcher is linked before the bootstrap method.
pub(super) fn bound_providers<R: Read + Seek>(
    api: &str,
    l: &mut Linker<R>,
) -> Result<BoundProviders> {
    if let Some(targets) = index(l).bound.get(api) {
        return Ok(targets.clone());
    }
    let mut targets = Vec::new();
    let providers = candidates(api, l);
    for (_, name, _) in providers.iter() {
        let info = provider_info(name, l)?;
        if info.client_only || (api == server::filters::FILTER && info.pre_matching) {
            continue;
        }
        let Some(file) = l.classes.bean_file(name) else {
            continue;
        };
        let mut bindings = Vec::new();
        for a in file.runtime_annotations(|_| true)? {
            let Some(ty) = a
                .descriptor
                .strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
            else {
                continue;
            };
            let Some(annotation) = l.classes.bean_file(ty) else {
                continue;
            };
            if !annotation
                .runtime_annotations(|d| d == "Ljakarta/ws/rs/NameBinding;")?
                .is_empty()
            {
                bindings.push(ty.to_owned());
            }
        }
        if !bindings.is_empty() {
            targets.push((name.replace('/', "."), bindings));
        }
    }
    let targets: BoundProviders = targets.into();
    index(l).bound.insert(api.to_owned(), targets.clone());
    Ok(targets)
}

// Apply @ConstrainedTo
// before resolving generic type arguments or touching provider constructors.
pub(super) fn registrations<R: Read + Seek>(
    contracts: &[&'static str],
    excluded_runtime: &str,
    l: &mut Linker<R>,
) -> Result<(BTreeMap<String, Vec<&'static str>>, Vec<u32>)> {
    let mut providers = BTreeMap::<String, Vec<&'static str>>::new();
    let mut excluded = Vec::new();
    if contracts.is_empty() {
        return Ok((providers, excluded));
    }
    let catalog = index(l);
    for &api in contracts {
        for name in catalog.names(api) {
            providers.entry(name.clone()).or_default().push(api);
        }
    }
    let mut selected = BTreeMap::new();
    for (name, roles) in providers {
        let info = provider_info(&name, l)?;
        if !info.concrete {
            continue;
        }
        if info.excludes(excluded_runtime) {
            excluded.push(l.classes.load(&name)?);
        } else {
            selected.insert(name, roles);
        }
    }
    Ok((selected, excluded))
}

pub(super) fn candidates<R: Read + Seek>(contract: &str, l: &mut Linker<R>) -> Candidates {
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
