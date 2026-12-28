//! Deployment-only index. Reuse the executable validator's merged signatures
//! so a bridge, an inherited constraint and an XML mapping agree on the target.
use super::*;
use crate::java::classfile::{AnnotationValue, Method, PRIVATE, PROTECTED, SYNTHETIC};
use crate::wasm::bytecode::classes::package;
use std::collections::HashMap;

#[derive(Default)]
pub(in crate::wasm::bytecode) struct MethodChecks {
    methods: HashMap<String, Vec<(u32, u8)>>,
}

impl MethodChecks {
    pub(in crate::wasm::bytecode) fn is_empty(&self) -> bool {
        self.methods.is_empty()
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
            for args in m.signatures() {
                let mut key = format!("{}(", if m.ctor { "<init>" } else { &m.name });
                for arg in args {
                    key.push_str(arg);
                }
                out.methods.entry(key).or_default().push((owner, mask));
            }
        }
        Ok(out)
    }

    pub(in crate::wasm::bytecode) fn checks<R: Read + Seek>(
        &self,
        class: u32,
        method: &Method,
        annotations: &[RuntimeAnnotation],
        class_annotations: &[RuntimeAnnotation],
        l: &mut Linker<R>,
    ) -> Result<u8> {
        let args = arguments(method);
        let Some(entries) = self.methods.get(&format!("{}{args}", method.name)) else {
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
        for &(owner, checks) in entries {
            if owner == class || (!constructor && l.classes.is_assignable(class, owner)) {
                mask |= checks;
            }
        }
        if mask == 0 {
            return Ok(0);
        }
        if constructor {
            return Ok(if selected(annotations, class_annotations, mode, default) {
                mask
            } else {
                0
            });
        }

        // Constraints and execution settings need not occur on the same
        // declaration. Find the original methods even when only a subclass
        // constrains the return value. Follow javac bridges, not overloads.
        let mut signatures = vec![args.to_owned()];
        let mut declarations = Vec::new();
        let parents = std::iter::successors(Some(class), |&id| l.classes.parent(id));
        for owner in parents.chain(l.classes.superinterfaces(class).iter().copied()) {
            let Some(file) = l.classes.file(owner) else {
                continue;
            };
            let parent = l.classes.parent(owner).and_then(|id| l.classes.file(id));
            for bridge in &file.methods {
                if bridge.name == method.name
                    && let Some(reference) = file.bridge_reference(bridge)
                    && let Some(target) = file
                        .bridge_declaration(&reference)
                        .or_else(|| parent.as_ref()?.bridge_declaration(&reference))
                    && target.name == method.name
                    && signatures.iter().any(|s| s == arguments(target))
                {
                    signatures.push(arguments(bridge).to_owned());
                }
            }
            let Some(member) = file.methods.iter().find(|candidate| {
                candidate.name == method.name
                    && candidate.access & (STATIC | SYNTHETIC | PRIVATE) == 0
                    && (candidate.access & (PUBLIC | PROTECTED) != 0
                        || package(&file.name) == package(l.classes.name(class)))
                    && signatures.iter().any(|s| s == arguments(candidate))
            }) else {
                continue;
            };
            let attrs = if owner == class {
                annotations.to_vec()
            } else {
                file.runtime_member_annotations(&member.name, &member.descriptor, false)?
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
