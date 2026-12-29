//! Additional XML named by application code remains dormant until addMapping.
use super::*;
mod templates;
use crate::wasm::validation_xml::{MappingCatalog, mappings::parse};
use std::{collections::BTreeSet, rc::Rc};

pub(in crate::wasm::bytecode::bean_validation) fn catalog<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<Rc<MappingCatalog>> {
    if let Some(value) = &l.classes.validation_catalog {
        return Ok(value.clone());
    }
    let mut result = MappingCatalog::default();
    if let Some(spec) = l.classes.validation_xml()? {
        if let Some(beans) = &spec.beans {
            result
                .positions
                .extend(beans.keys().cloned().map(|k| (k, (0, true))));
        }
        let mut programmatic = false;
        let mut references = BTreeSet::new();
        let mut suppliers = BTreeMap::<String, BTreeSet<String>>::new();
        for name in l.classes.classpath_class_names() {
            if let Some(file) = l.classes.bean_file(&name)
                && file.registers_validation_mapping()
            {
                programmatic = true;
                suppliers.entry(name.clone()).or_default();
                for owner in file.validation_stream_suppliers() {
                    suppliers.entry(owner).or_default().insert(name.clone());
                }
            }
        }
        for (name, callers) in suppliers {
            if let Some(file) = l.classes.bean_file(&name) {
                templates::collect(&file, &callers, &mut references, l);
            }
        }
        let mut resources = if references.is_empty() {
            Default::default()
        } else {
            l.classes.resource_names()
        };
        // Keep candidate numbering identical to the host: packaged
        // resources sorted by path, followed by XML literals.
        let mut references: Vec<_> = references.into_iter().collect();
        references.sort_by_key(|v| {
            (
                v.contains("<constraint-mappings"),
                v.trim_start_matches('/').to_owned(),
            )
        });
        for value in references {
            let literal = value.contains("<constraint-mappings");
            let path = value.trim_start_matches('/');
            if !literal
                && spec
                    .mappings
                    .iter()
                    .any(|p| p.trim_start_matches('/') == path)
            {
                continue;
            }
            let xml = if literal {
                value.clone()
            } else {
                let key: Vec<_> = path.encode_utf16().collect();
                let Some(resource) = resources.remove(&key) else {
                    continue;
                };
                let [entry] = resource.entries.as_slice() else {
                    continue;
                };
                let Ok((data, ..)) = l.classes.read_resource(*entry) else {
                    continue;
                };
                let Ok(text) = String::from_utf8(data) else {
                    continue;
                };
                text
            };
            let mut candidate = Settings::default();
            let beans = candidate.beans.as_mut().unwrap();
            if parse(&xml, beans, &mut candidate.definitions).is_none()
                || beans.is_empty()
                || !candidate.definitions.is_empty()
            {
                continue;
            }
            // Resolve the full union before committing a document. Two valid
            // documents can refer to the same getter as a method and property.
            let mut conflict = false;
            for (name, bean) in beans {
                if let Some(base) = result
                    .additional
                    .beans
                    .as_ref()
                    .and_then(|b| b.get(name))
                    .or_else(|| spec.beans.as_ref().and_then(|b| b.get(name)))
                {
                    if !base.compatible(bean) {
                        conflict = true;
                        break;
                    }
                    let extra = std::mem::replace(bean, base.clone());
                    bean.extend_members(extra);
                }
            }
            if conflict || resolve(&candidate, l).is_none() {
                continue;
            }
            for (name, bean) in candidate.beans.unwrap() {
                result.positions.entry(name.clone()).or_insert((0, false));
                result.additional.beans.as_mut().unwrap().insert(name, bean);
            }
            if literal {
                result.literals.push(value);
            } else {
                result.additional.mappings.insert(path.to_owned());
            }
        }
        let mut next = result.positions.len() as i32;
        for (i, (name, pos)) in result.positions.iter_mut().enumerate() {
            pos.0 = i as i32;
            let default = spec.beans.as_ref().and_then(|beans| beans.get(name));
            if let Some(bean) = result
                .additional
                .beans
                .as_ref()
                .and_then(|beans| beans.get(name))
                .or(default)
            {
                if bean.ignore {
                    result.annotation_suppressed.insert(name.clone());
                }
                // Match MappingSet::select's order within each bean. A field and
                // a getter with the same property name have independent entries.
                let mut add = |entries: &mut BTreeMap<String, BTreeMap<String, (i32, bool)>>,
                               key: &String,
                               active| {
                    entries
                        .entry(name.clone())
                        .or_default()
                        .insert(key.clone(), (next, active));
                    result.member_defaults.push(active);
                    next += 1;
                };
                if programmatic {
                    bean.visit_slots(
                        BoundKinds::new(&spec.definitions),
                        |target, key, _, count, flags| {
                            result.bound_offsets.entry(name.clone()).or_default().push((
                                target,
                                key.to_owned(),
                                result.bound_bytes as i32,
                                result.rule_bytes as i32,
                            ));
                            result.bound_bytes += 8 * count;
                            result.rule_bytes += flags;
                        },
                    );
                }
                for key in bean.fields.keys() {
                    add(
                        &mut result.fields,
                        key,
                        default.is_some_and(|b| b.fields.contains_key(key)),
                    );
                }
                for key in bean.getters.keys() {
                    add(
                        &mut result.getters,
                        key,
                        default.is_some_and(|b| b.getters.contains_key(key)),
                    );
                }
                for key in bean.methods.keys() {
                    add(
                        &mut result.methods,
                        key,
                        default.is_some_and(|b| b.methods.contains_key(key)),
                    );
                }
            }
        }
        let base = next + spec.definitions.len() as i32;
        for (_, _, offset, flag) in result.bound_offsets.values_mut().flatten() {
            *offset += base;
            *flag += base + result.bound_bytes as i32;
        }
    }
    let catalog = Rc::new(result);
    l.classes.validation_catalog = Some(catalog.clone());
    Ok(catalog)
}
