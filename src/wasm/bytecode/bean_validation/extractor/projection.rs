//! Bind an extractor's parameter to the corresponding argument of each
//! declared subtype. Walk only descendants of known container types.
use super::*;
use crate::java::classfile::signatures::{self, Argument, Type};
use std::collections::{HashMap, HashSet};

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
        self.bind_ancestors(l);
        let mut signatures = HashMap::new();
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
                if let Some(names) = children.get(parent) {
                    for child in names {
                        let sig = signatures.entry(child).or_insert_with(|| {
                            let file = l.classes.bean_file(child)?;
                            signatures::class(file.signature.as_deref()?)
                        });
                        pending.push((child, binding.project(parent, sig.as_ref())));
                    }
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
    pub(super) fn bind_ancestors<R: Read + Seek>(&mut self, l: &mut Linker<R>) {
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
                // SDK classes have no application classfile. Use the same
                // release-specific signatures as java.lang.reflect.
                let Some(sig) =
                    crate::wasm::platform_class_signature(&name, l.classes.target_release())
                        .and_then(signatures::class)
                        .or_else(|| {
                            l.classes
                                .bean_file(&name)
                                .and_then(|f| signatures::class(f.signature.as_deref()?))
                        })
                else {
                    continue;
                };
                let Some(parameter) = sig.parameters.get(index as usize) else {
                    continue;
                };
                for parent in sig.parents {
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
