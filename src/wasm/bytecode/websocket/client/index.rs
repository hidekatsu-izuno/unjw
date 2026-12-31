//! Scan the class path once per linker. Only WebSocket candidates survive
//! the scan. Keep no second copy of unrelated classfiles or hierarchy edges.
use super::*;
use crate::java::classfile::{INTERFACE, PUBLIC};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

pub(in crate::wasm::bytecode) struct Index {
    pub(super) annotated: Vec<String>,
    pub(in crate::wasm::bytecode::websocket) server: Vec<String>,
    pub(super) endpoints: Vec<String>,
    pub(super) handlers: BTreeMap<String, Vec<(Builtin, bool)>>,
    pub(super) encoders: Vec<Plan>,
    pub(super) decoders: Vec<Plan>,
}

pub(super) struct Plan {
    pub(super) name: String,
    pub(super) bindings: Vec<(Class, String)>,
}

pub(in crate::wasm::bytecode::websocket) fn plans<R: Read + Seek>(l: &mut Linker<R>) -> Rc<Index> {
    if let Some(entries) = &l.websocket_index {
        return entries.clone();
    }
    let mut annotated = Vec::new();
    let mut server = Vec::new();
    let graph = l.classes.bean_subtypes(|file| {
        // Preserve parse errors for the annotated path. Programmatic
        // connections should not fail on unrelated endpoint annotations.
        const CLIENT: &str = "Ljakarta/websocket/ClientEndpoint;";
        const SERVER: &str = "Ljakarta/websocket/server/ServerEndpoint;";
        match file.runtime_annotations(|s| matches!(s, CLIENT | SERVER)) {
            Ok(values) => {
                for a in values {
                    if a.descriptor == CLIENT {
                        annotated.push(file.name.clone());
                    } else {
                        server.push(file.name.clone());
                    }
                }
            }
            Err(_) => annotated.push(file.name.clone()),
        }
    });
    let endpoints = descendants(&graph, Endpoint)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut handlers = BTreeMap::<String, Vec<_>>::new();
    for (contract, partial) in [(MessageHandlerWhole, false), (MessageHandlerPartial, true)] {
        for name in descendants(&graph, contract) {
            handlers
                .entry(name.to_owned())
                .or_default()
                .push((B(contract), partial));
        }
    }
    let plans = Rc::new(Index {
        server,
        annotated,
        endpoints,
        handlers,
        encoders: discover(
            &graph,
            &[
                EncoderText,
                EncoderBinary,
                EncoderTextStream,
                EncoderBinaryStream,
            ],
            l,
        ),
        decoders: discover(
            &graph,
            &[
                DecoderText,
                DecoderBinary,
                DecoderTextStream,
                DecoderBinaryStream,
            ],
            l,
        ),
    });
    l.websocket_index = Some(plans.clone());
    plans
}

fn descendants(
    graph: &std::collections::HashMap<String, Vec<String>>,
    contract: Class,
) -> BTreeSet<&str> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![contract.name()];
    while let Some(parent) = pending.pop() {
        for child in graph.get(parent).into_iter().flatten() {
            if seen.insert(child.as_str()) {
                pending.push(child.as_str());
            }
        }
    }
    seen
}

fn discover<R: Read + Seek>(
    graph: &std::collections::HashMap<String, Vec<String>>,
    contracts: &[Class],
    l: &mut Linker<R>,
) -> Vec<Plan> {
    let mut entries = BTreeMap::<String, Vec<_>>::new();
    for &contract in contracts {
        for name in descendants(graph, contract) {
            let Some(file) = l.classes.bean_file(name) else {
                continue;
            };
            if file.access & (PUBLIC | ABSTRACT | INTERFACE) != PUBLIC
                || !file
                    .methods
                    .iter()
                    .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0)
            {
                continue;
            }
            if let Ok(arg) =
                l.classes
                    .contract_argument(&file, contract.name(), "jakarta/websocket/")
            {
                entries
                    .entry(name.to_owned())
                    .or_default()
                    .push((contract, arg));
            }
        }
    }
    entries
        .into_iter()
        .map(|(name, bindings)| Plan { name, bindings })
        .collect()
}
