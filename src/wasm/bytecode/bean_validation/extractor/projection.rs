//! Bind an extractor's parameter to the corresponding argument of each
//! declared subtype. Walk only descendants of known container types.
use super::*;
mod standard;
use crate::java::classfile::signatures::{self, Argument, Type};
pub(super) use standard::Standard;
use std::collections::{HashMap, HashSet};

// Both directions must use the same release's type parameters. Cache
// absent signatures too, especially for raw application subclasses.
#[derive(Default)]
struct Signatures(HashMap<String, Option<signatures::ClassSignature>>);

impl Signatures {
    fn get<R: Read + Seek>(
        &mut self,
        name: &str,
        l: &mut Linker<R>,
    ) -> Option<&signatures::ClassSignature> {
        if !self.0.contains_key(name) {
            let sig = crate::wasm::platform_class_signature(name, l.classes.target_release())
                .and_then(signatures::class)
                .or_else(|| {
                    let file = l.classes.bean_file(name)?;
                    if let Some(raw) = &file.signature {
                        return signatures::class(raw);
                    }
                    // A non-generic intermediate class need not carry a
                    // Signature attribute. Its own parent can still bind
                    // an element type, e.g. Strings extends List<String>.
                    Some(signatures::ClassSignature {
                        parameters: Vec::new(),
                        parents: file
                            .super_class
                            .iter()
                            .chain(&file.interfaces)
                            .filter(|parent| parent.as_str() != "java/lang/Object")
                            .map(|name| Type::Class {
                                name: name.clone(),
                                arguments: Vec::new(),
                                owner: None,
                            })
                            .collect(),
                    })
                });
            self.0.insert(name.to_owned(), sig);
        }
        self.0.get(name)?.as_ref()
    }

    // Application class files stop at the first SDK superclass. Connect
    // e.g. ArrayList<E> to List<E> without changing executable inheritance.
    fn platform_edges(&mut self, release: u16) -> HashMap<String, Vec<String>> {
        let mut edges = HashMap::<String, Vec<String>>::new();
        for (child, raw) in crate::wasm::bytecode::declarations::generic_platform_classes(release) {
            let Some(sig) = signatures::class(raw) else {
                continue;
            };
            for parent in &sig.parents {
                if let Type::Class {
                    name, arguments, ..
                } = parent
                    && !arguments.is_empty()
                {
                    edges
                        .entry(name.clone())
                        .or_default()
                        .push(child.to_owned());
                }
            }
            self.0.insert(child.to_owned(), Some(sig));
        }
        edges
    }
}

#[derive(Clone)]
pub(super) struct Binding {
    pub(super) slot: usize,
    pub(super) argument: Option<u8>,
    pub(super) extracted: String,
}

impl Binding {
    fn project(&self, parent: &str, signature: Option<&signatures::ClassSignature>) -> Self {
        let mut child = self.clone();
        let Some(index) = child.argument.take() else {
            return child;
        };
        let Some(sig) = signature else { return child };
        let Some(Argument::Exact(ty)) = sig.parents.iter().find_map(|ty| match ty {
            Type::Class {
                name, arguments, ..
            } if name == parent => arguments.get(index as usize),
            _ => None,
        }) else {
            return child;
        };
        if let Type::Variable(name) = ty {
            child.argument = sig
                .parameters
                .iter()
                .position(|p| &p.name == name)
                .and_then(|n| u8::try_from(n).ok());
        } else {
            child.extracted = container::descriptor(ty);
        }
        child
    }
}

impl Extractors {
    pub(in crate::wasm::bytecode::bean_validation) fn bind_subtypes<R: Read + Seek>(
        &mut self,
        children: &HashMap<String, Vec<String>>,
        l: &mut Linker<R>,
    ) {
        let mut signatures = Signatures::default();
        let release = l.classes.target_release();
        let platform = if self.providers.iter().any(|p| {
            p.argument.is_some()
                && crate::wasm::platform_class_signature(&p.container, release).is_some()
        }) {
            signatures.platform_edges(release)
        } else {
            HashMap::new()
        };
        self.bind_ancestors(&mut signatures, l);
        for (slot, provider) in self.providers.iter().enumerate() {
            let root = Binding {
                slot,
                argument: provider.argument,
                extracted: provider.extracted.clone(),
            };
            let mut pending = vec![(&provider.container, root)];
            let mut seen = HashSet::new();
            while let Some((parent, binding)) = pending.pop() {
                if !seen.insert(parent) {
                    continue;
                }
                for child in children
                    .get(parent)
                    .into_iter()
                    .chain(platform.get(parent))
                    .flatten()
                {
                    let sig = signatures.get(child, l);
                    pending.push((child, binding.project(parent, sig)));
                }
                self.bindings
                    .entry(parent.clone())
                    .or_default()
                    .push(binding);
            }
        }
    }
}

// Follow the extracted parameter upward as well. A constraint on Box<T>
// may encounter Special<A,B> extends Box<B> at runtime. Only an extractor
// for B may then replace the one for T.
impl Extractors {
    fn bind_ancestors<R: Read + Seek>(&mut self, signatures: &mut Signatures, l: &mut Linker<R>) {
        for (slot, provider) in self.providers.iter().enumerate() {
            let Some(argument) = provider.argument else {
                continue;
            };
            let mut pending = vec![(provider.container.clone(), argument)];
            let mut seen = HashSet::new();
            while let Some((name, index)) = pending.pop() {
                if !seen.insert((name.clone(), index)) {
                    continue;
                }
                if name != provider.container {
                    self.subtypes
                        .entry(name.clone())
                        .or_default()
                        .push((slot, Some(index)));
                }
                let Some(sig) = signatures.get(&name, l) else {
                    continue;
                };
                let Some(parameter) = sig.parameters.get(index as usize) else {
                    continue;
                };
                for parent in &sig.parents {
                    let Type::Class {
                        name, arguments, ..
                    } = parent
                    else {
                        continue;
                    };
                    for (n, arg) in arguments.iter().enumerate() {
                        if matches!(arg, Argument::Exact(Type::Variable(v)) if v == &parameter.name)
                            && let Ok(n) = u8::try_from(n)
                        {
                            pending.push((name.clone(), n));
                        }
                    }
                }
            }
        }
    }
}
