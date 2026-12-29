//! Deployment-only index. Reuse the executable validator's merged signatures
//! so a bridge, an inherited constraint and an XML mapping agree on the target.
use super::*;
use crate::java::classfile::{AnnotationValue, Method, PRIVATE, SYNTHETIC};
use std::collections::{HashMap, HashSet};

struct Declaration {
    owner: u32,
    access: u16,
    mask: u8,
}

#[derive(Default)]
pub(in crate::wasm::bytecode) struct MethodChecks {
    owners: HashSet<u32>,
    // Borrow both parts directly from Method at each CDI lookup.
    methods: HashMap<String, HashMap<String, Vec<Declaration>>>,
}

impl MethodChecks {
    pub(in crate::wasm::bytecode) fn applies_to<R: Read + Seek>(
        &self,
        class: u32,
        l: &Linker<R>,
    ) -> bool {
        !self.owners.is_empty()
            && l.classes
                .ancestors(class)
                .chain(l.classes.superinterfaces(class).iter().copied())
                .any(|owner| self.owners.contains(&owner))
    }

    pub(in crate::wasm::bytecode) fn contains(&self, method: &Method) -> bool {
        self.methods
            .get(&method.name)
            .is_some_and(|s| s.contains_key(arguments(method)))
    }

    pub(in crate::wasm::bytecode) fn collect<R: Read + Seek>(l: &mut Linker<R>) -> Result<Self> {
        let mut out = Self::default();
        // CDI uses the deployment factory. Additional mappings registered by
        // application code must not replace that factory's annotation rules.
        let catalog = mappings::catalog(l)?;
        for m in plan(l)?.1 {
            if !m.ctor && m.access & PRIVATE != 0 {
                continue;
            }
            if let Some(mapped) = m.mapped {
                let mut active = catalog
                    .positions
                    .get(&m.owner)
                    .is_none_or(|&(_, default)| default);
                if (mapped || !catalog.annotation_suppressed.contains(&m.owner))
                    && let Some((_, default)) = m.xml_slot(&catalog)
                {
                    active &= default && m.xml_choice == 1;
                }
                if active != mapped {
                    continue;
                }
            }
            let params = m.cross.deployed() || m.params.iter().any(Part::deployed);
            let mask = u8::from(params) | (u8::from(m.result.deployed()) << 1);
            if mask == 0 {
                continue;
            }
            let owner = l.classes.load(&m.owner)?;
            out.owners.insert(owner);
            let name = if m.ctor {
                "<init>".to_owned()
            } else {
                m.name.clone()
            };
            let signatures = out.methods.entry(name).or_default();
            for args in m.signatures() {
                let mut key = String::from("(");
                for arg in args {
                    key.push_str(arg);
                }
                signatures.entry(key).or_default().push(Declaration {
                    owner,
                    access: m.access,
                    mask,
                });
            }
        }
        Ok(out)
    }

    // A virtual bridge enters the ordinary intercepted implementation.
    // An invokespecial bridge calls its superclass directly, so only the
    // erased entry point can perform validation for that invocation.
    pub(in crate::wasm::bytecode) fn inherited_checks<R: Read + Seek>(
        &self,
        class: u32,
        file: &crate::java::classfile::ClassFile,
        bridge: &Method,
        class_annotations: &[RuntimeAnnotation],
        l: &mut Linker<R>,
    ) -> Result<u8> {
        let Some((declaration, index)) = file.resolve_bridge(bridge, |name| {
            l.classes.loaded(name).and_then(|id| l.classes.file(id))
        }) else {
            return Ok(0);
        };
        if declaration.name == file.name {
            return Ok(0);
        }
        let method = &declaration.methods[index];
        // The target is inherited, so checks reads its annotations from
        // the CDI view for this bean, not from the forwarding method.
        self.checks(class, method, None, class_annotations, l)
    }

    pub(in crate::wasm::bytecode) fn checks<R: Read + Seek>(
        &self,
        class: u32,
        method: &Method,
        annotations: Option<&[RuntimeAnnotation]>,
        class_annotations: &[RuntimeAnnotation],
        l: &mut Linker<R>,
    ) -> Result<u8> {
        let args = arguments(method);
        let Some(entries) = self.methods.get(&method.name).and_then(|s| s.get(args)) else {
            return Ok(0);
        };
        let constructor = method.name == "<init>";
        let Some(settings) = l.classes.validation_xml()? else {
            return Ok(0);
        };
        if !settings.enabled {
            return Ok(0);
        }
        let mode = if constructor {
            "CONSTRUCTORS"
        } else if property(&method.name, &method.descriptor).is_some() {
            "GETTER_METHODS"
        } else {
            "NON_GETTER_METHODS"
        };
        let default = settings.types.contains(mode);
        let mut mask = 0;
        for entry in entries {
            if entry.owner == class
                || (!constructor
                    && l.classes.is_assignable(class, entry.owner)
                    && inheritance::accessible(
                        entry.access,
                        l.classes.name(entry.owner),
                        l.classes.name(class),
                    ))
            {
                mask |= entry.mask;
            }
        }
        if mask == 0 {
            return Ok(0);
        }
        if constructor {
            let annotations = annotations.unwrap_or_default();
            return Ok(if selected(annotations, class_annotations, mode, default) {
                mask
            } else {
                0
            });
        }

        // Constraints and execution settings need not occur on the same
        // declaration. Find the original methods even when only a subclass
        // constrains the return value. Follow javac bridges, not overloads.
        let parents = std::iter::successors(Some(class), |&id| l.classes.parent(id));
        let files: Vec<_> = parents
            .chain(l.classes.superinterfaces(class).iter().copied())
            .filter_map(|owner| Some((owner, l.classes.file(owner)?)))
            .collect();
        // Interface IDs reflect load order. Resolve all forwarding edges
        // before looking for the policy on an erased parent declaration.
        let mut edges = Vec::new();
        for (_, file) in &files {
            for bridge in &file.methods {
                if bridge.name == method.name
                    && let Some((declaration, index)) = file.resolve_bridge(bridge, |name| {
                        l.classes.loaded(name).and_then(|id| l.classes.file(id))
                    })
                {
                    let actual = arguments(&declaration.methods[index]);
                    let erased = arguments(bridge);
                    if actual != erased {
                        edges.push((actual.to_owned(), erased));
                    }
                }
            }
        }
        let mut signatures = vec![args];
        let mut cursor = 0;
        while cursor < signatures.len() {
            for (actual, erased) in &edges {
                if actual == signatures[cursor] && !signatures.contains(erased) {
                    signatures.push(*erased);
                }
            }
            cursor += 1;
        }
        let mut declarations = Vec::new();
        for &(owner, ref file) in &files {
            let Some(member) = file.methods.iter().find(|candidate| {
                candidate.name == method.name
                    && candidate.access & (STATIC | SYNTHETIC | PRIVATE) == 0
                    && inheritance::accessible(candidate.access, &file.name, l.classes.name(class))
                    && signatures.contains(&arguments(candidate))
            }) else {
                continue;
            };
            let attrs = if let Some(known) = annotations
                && std::ptr::eq(member, method)
            {
                // Class layouts share their ClassFile. Only reuse the exact
                // member already read while assembling this interceptor.
                std::borrow::Cow::Borrowed(known)
            } else {
                // A build compatible extension can enhance an inherited
                // declaration for just one of the beans that inherit it.
                std::borrow::Cow::Owned(l.bean_discovery.member_annotations(
                    class,
                    file,
                    &member.name,
                    &member.descriptor,
                )?)
            };
            declarations.push((owner, attrs));
        }
        let mut enabled = false;
        for (owner, attrs) in &declarations {
            if declarations
                .iter()
                .any(|(other, _)| owner != other && l.classes.is_assignable(*owner, *other))
            {
                if attrs.iter().any(|a| a.descriptor == SELECT) {
                    // The fourth method interceptor rejects an invalid
                    // override before invoking application code.
                    return Ok(4);
                }
                continue;
            }
            enabled |= if *owner == class {
                selected(attrs, class_annotations, mode, default)
            } else {
                let file = l.classes.file(*owner).unwrap();
                let policy = file.runtime_annotations(|d| d == SELECT)?;
                selected(attrs, &policy, mode, default)
            };
        }
        Ok(if enabled { mask } else { 0 })
    }
}

fn arguments(method: &Method) -> &str {
    method.descriptor.split_once(')').unwrap().0
}

const SELECT: &str = "Ljakarta/validation/executable/ValidateOnExecution;";

fn selected(
    annotations: &[RuntimeAnnotation],
    class_annotations: &[RuntimeAnnotation],
    mode: &str,
    default: bool,
) -> bool {
    for (scope, member) in [(annotations, true), (class_annotations, false)] {
        let Some(a) = scope.iter().find(|a| a.descriptor == SELECT) else {
            continue;
        };
        if let Some(AnnotationValue::Array(types)) = a.elements.get("type") {
            let has = |key: &str| {
                types
                    .iter()
                    .any(|v| matches!(v,AnnotationValue::Enum{name,..} if name==key))
            };
            if !has("IMPLICIT") {
                return has("ALL") || has(mode);
            }
        }
        if member {
            return true;
        }
    }
    default
}
