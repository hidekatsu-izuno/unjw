//! Resolve the type arguments used by the standard extractors through
//! intermediate application classes and the target SDK's generic signatures.
use super::*;

#[derive(Clone)]
pub(in crate::wasm::bytecode::bean_validation) struct Standard {
    pub key: Option<u8>,
    pub element: Option<u8>,
    pub fixed: Option<String>,
}

#[derive(Clone)]
enum ArgumentSource {
    Parameter(u8),
    Fixed(String),
    Unknown,
}

impl ArgumentSource {
    fn parameter(&self) -> Option<u8> {
        if let Self::Parameter(i) = self {
            Some(*i)
        } else {
            None
        }
    }
}

fn project<R: Read + Seek>(name: &str, base: &str, l: &mut Linker<R>) -> Option<Standard> {
    let mut signatures = Signatures::default();
    let root = signatures.get(name, l)?;
    let initial = (0..root.parameters.len())
        .map(|i| u8::try_from(i).map(ArgumentSource::Parameter).ok())
        .collect::<Option<Vec<_>>>()?;
    let mut pending = vec![(name.to_owned(), initial)];
    let mut seen = HashSet::new();
    while let Some((class, slots)) = pending.pop() {
        if class == base {
            let (key, value) = match slots.as_slice() {
                [key, value] if base == "java/util/Map" => (key.parameter(), value),
                [value] if base != "java/util/Map" => (None, value),
                _ => continue,
            };
            return Some(Standard {
                key,
                element: value.parameter(),
                fixed: match value {
                    ArgumentSource::Fixed(ty) => Some(ty.clone()),
                    _ => None,
                },
            });
        }
        if !seen.insert(class.clone()) {
            continue;
        }
        let Some(sig) = signatures.get(&class, l) else {
            continue;
        };
        // Do not manufacture a binding for a raw generic superclass.
        // An empty edge through a non-generic superclass is still useful.
        if slots.is_empty() && !sig.parameters.is_empty() {
            continue;
        }
        for parent in &sig.parents {
            let Type::Class {
                name, arguments, ..
            } = parent
            else {
                continue;
            };
            let projected = arguments
                .iter()
                .map(|arg| match arg {
                    Argument::Exact(Type::Variable(v)) => sig
                        .parameters
                        .iter()
                        .position(|p| p.name == *v)
                        .and_then(|i| slots.get(i))
                        .cloned()
                        .unwrap_or(ArgumentSource::Unknown),
                    Argument::Exact(ty) => ArgumentSource::Fixed(container::descriptor(ty)),
                    _ => ArgumentSource::Unknown,
                })
                .collect();
            pending.push((name.clone(), projected));
        }
    }
    None
}

impl Extractors {
    pub(in crate::wasm::bytecode::bean_validation) fn standard_slots<R: Read + Seek>(
        &self,
        name: &str,
        base: &'static str,
        l: &mut Linker<R>,
    ) -> Standard {
        if let Some(slots) = self.standard.borrow().get(base).and_then(|m| m.get(name)) {
            return slots.clone();
        }
        let map = base == "java/util/Map";
        let slots = project(name, base, l).unwrap_or(Standard {
            key: map.then_some(0),
            element: Some(u8::from(map)),
            fixed: None,
        });
        self.standard
            .borrow_mut()
            .entry(base)
            .or_default()
            .insert(name.to_owned(), slots.clone());
        slots
    }
}
