//! Additional XML named by application code remains dormant until addMapping.
use super::*;
use crate::wasm::validation_xml::mappings::scalars::Scalars;
mod suppliers;
mod templates;
use crate::wasm::validation_xml::{MappingCatalog, decode_descriptor, mappings::parse};
use std::{collections::BTreeSet, rc::Rc};

// The parser verifies namespace URI and version. At discovery time we
// also need to recognize an opening tag split across string literals.
fn mapping_literal(text: &str) -> bool {
    text.contains("<constraint-mappings")
        || (text.contains(":constraint-mappings")
            && text.split('<').skip(1).any(|tail| {
                tail.split([' ', '\t', '\r', '\n', '>', '/'])
                    .next()
                    .is_some_and(|tag| tag.ends_with(":constraint-mappings"))
            }))
}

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
        // One sorted definition table drives dispatch and host mask offsets.
        // Only deployment definitions are active before addMapping.
        result.additional.definitions.clone_from(&spec.definitions);
        let mut references = BTreeSet::new();
        let programmatic = suppliers::collect(l, &mut references, &mut result.scalars);
        // Both path recipes and XML declarations use javac's argument marker.
        // Only expand member names in actual documents. Resource patterns
        // need their markers intact for the archive lookup below.
        let mut literals = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for value in references {
            if !mapping_literal(&value) {
                paths.insert(value);
            } else if value.contains('\u{1}') {
                templates::expand_declaration(&value, &mut literals, l, &mut result.scalars);
            } else {
                literals.insert(value);
            }
        }
        let mut resources = if paths.is_empty() {
            Default::default()
        } else {
            l.classes.resource_names()
        };
        templates::resources::expand(&mut paths, &resources);
        // Keep candidate numbering identical to the host: packaged
        // resources sorted by normalized path, followed by XML literals.
        let mut paths: Vec<_> = paths.into_iter().collect();
        paths.sort_by(|a, b| a.trim_start_matches('/').cmp(b.trim_start_matches('/')));
        let documents = paths
            .into_iter()
            .map(|path| (path, false))
            .chain(literals.into_iter().map(|xml| (xml, true)));
        for (value, literal) in documents {
            let path = value.trim_start_matches('/');
            if !literal
                && spec
                    .mappings
                    .iter()
                    .any(|p| p.trim_start_matches('/') == path)
            {
                continue;
            }
            let resource_data;
            let resource_xml;
            let xml = if literal {
                value.as_str()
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
                resource_data = data;
                let Some(text) = decode_descriptor(&resource_data, l.classes.target_release())
                else {
                    continue;
                };
                resource_xml = text;
                resource_xml.as_ref()
            };
            let mut candidate = Settings::default();
            let beans = candidate.beans.as_mut().unwrap();
            if parse(xml, beans, &mut candidate.definitions).is_none()
                || (beans.is_empty() && candidate.definitions.is_empty())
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
                    if !base.compatible_candidate(bean) {
                        conflict = true;
                        break;
                    }
                    let extra = std::mem::replace(bean, base.clone());
                    bean.extend_members(extra);
                }
            }
            if conflict
                || definition_error(&candidate, l).is_some()
                || resolve(&candidate, l).is_none()
            {
                continue;
            }
            if !result
                .definition_choices
                .merge(&mut result.additional.definitions, candidate.definitions)
            {
                continue;
            }
            for (name, bean) in candidate.beans.unwrap() {
                result.positions.entry(name.clone()).or_insert((0, false));
                result.additional.beans.as_mut().unwrap().insert(name, bean);
            }
            if literal {
                // Linked literals are re-encoded as UTF-8, irrespective of
                // the encoding of the original addMapping stream.
                let mut value = value;
                if value.starts_with("<?xml")
                    && value.as_bytes().get(5).is_some_and(u8::is_ascii_whitespace)
                    && let Some(end) = value.find("?>")
                {
                    value.drain(..end + 2);
                }
                result.literals.push(value);
            } else {
                result.additional.mappings.insert(path.to_owned());
            }
        }
        result.definition_defaults = result
            .additional
            .definitions
            .keys()
            .map(|name| spec.definitions.contains_key(name))
            .collect();
        let kinds = BoundKinds::new().with_scalars(&result.scalars);
        if let Some(beans) = &mut result.additional.beans {
            for bean in beans.values_mut() {
                bean.combine(kinds, !spec.mappings.is_empty());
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
                    bean.visit_slots(kinds, |target, key, _, count, flags| {
                        result.bound_offsets.entry(name.clone()).or_default().push((
                            target,
                            key.to_owned(),
                            result.bound_bytes as i32,
                            result.rule_bytes as i32,
                        ));
                        result.bound_bytes += 8 * count;
                        result.rule_bytes += flags;
                    });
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
        let base = next + result.definition_defaults.len() as i32;
        for (name, slots) in &mut result.bound_offsets {
            for (target, _, offset, flag) in slots {
                *offset += base;
                *flag += base + result.bound_bytes as i32;
                if matches!(target, BoundTarget::Class)
                    && let Some(bean) = result.additional.beans.as_ref().and_then(|b| b.get(name))
                    && let (Some(primary), Some(site)) = (bean.class_primary, &bean.class)
                {
                    result
                        .additional_class_flags
                        .extend((*flag + primary as i32)..(*flag + site.rules.len() as i32));
                }
            }
        }
    }
    let catalog = Rc::new(result);
    l.classes.validation_catalog = Some(catalog.clone());
    Ok(catalog)
}
