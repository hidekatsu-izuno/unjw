//! Class files, mirrors, and storage retained by a compiled application archive.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{collections::HashMap, sync::Arc};

use unjw::{
    java::JavaVersion,
    wasm::{
        archive_runtime::{MODULE, module_access},
        dynamic_class::{self, Class},
    },
};
use wasmtime::{Caller, Extern, Linker, Result, Rooted, Val, WeakGcRef, error::Context};

use super::{
    super::{Runtime, object::PayloadAllocator},
    Definition, GuestArray, Import, Object, Payload, linkage, signature_descriptor,
    signature_parameters, string_units, units,
};

#[derive(Default)]
pub(super) struct ArchiveClasses {
    pub(super) resources: unjw::wasm::archive_runtime::resources::Store,
    mirrors: HashMap<i32, Vec<i32>>,
    issued: i32,
    pub(super) module_access: module_access::Catalogue,
    pub(super) service_parents: unjw::java::compiler::classpath::services::ParentModules,
    pub(super) module_uses: std::collections::BTreeMap<String, module_access::ServiceUses>,
    pub(super) native_access: Option<module_access::NativePolicy>,
    pub(super) module_readability: module_access::Readability,
}

impl ArchiveClasses {
    fn next_id(&mut self) -> Result<i32> {
        // The virtual receiver ABI reserves zero for unknown objects and -1
        // for builtins. Compiled application classes must start below both.
        self.issued = self
            .issued
            .min(dynamic_class::BUILTIN_RECEIVER_ID)
            .checked_sub(1)
            .context("archive class identifiers exhausted")?;
        Ok(self.issued)
    }

    pub(super) fn read(&mut self, wasm: &[u8]) -> anyhow::Result<()> {
        for payload in wasmparser::Parser::new(0).parse_all(wasm) {
            if let wasmparser::Payload::CustomSection(section) = payload? {
                match section.name() {
                    unjw::wasm::archive_runtime::resources::SECTION => {
                        self.resources.register(section.data())?
                    }
                    module_access::GRAPH_SECTION => {
                        let graph = module_access::Graph::decode(section.data())?;
                        self.module_access.extend(graph.packages);
                        self.module_readability.extend(graph.reads);
                        self.module_uses.extend(graph.uses);
                        self.service_parents.extend(graph.service_parents);
                    }
                    module_access::NATIVE_SECTION => {
                        self.native_access = Some(serde_json::from_slice(section.data())?);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn class_file(&mut self, key: &[u8; 32]) -> anyhow::Result<Vec<u8>> {
        Ok(self.resources.class(key, false)?.with_context(|| {
            format!(
                "missing compiled archive class file {}",
                dynamic_class::binding_member(key)
            )
        })?)
    }
}

pub(super) fn mirror_id<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    mirror: Object,
    local: i32,
) -> Result<Option<i32>> {
    let records: Vec<_> = {
        let classes = &state(caller.data_mut()).defined_classes;
        classes
            .archive_classes
            .mirrors
            .get(&local)
            .into_iter()
            .flatten()
            .filter_map(|&id| {
                classes
                    .classes
                    .get(&id)
                    .map(|entry| (id, entry.mirror.clone()))
            })
            .collect()
    };
    for (id, candidate) in records {
        if let Some(candidate) = candidate.upgrade(&mut *caller)?
            && Rooted::ref_eq(&*caller, &candidate, &mirror.to_anyref())?
        {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

pub(in crate::runtime_cli::archive) fn resolve_linked_method<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    method: Object,
    details: [Val; 4],
    builtin_modifiers: impl FnOnce(&mut Caller<'_, T>) -> Result<Option<i32>>,
) -> Result<Option<Object>> {
    let [name, parameters, result, owner] = details;
    let owner_mirror = owner
        .anyref()
        .flatten()
        .context("missing method's declaring class")?
        .rooted_struct(&mut *caller)?
        .context("invalid method's declaring class")?;
    let (id, flags) = if let Some(class_id) = linkage::linkage_id(caller, state, owner_mirror)? {
        let Some(member) =
            resolve_archive_method(caller, state, class_id, name, parameters, result)?
        else {
            return Ok(None);
        };
        member
    } else {
        if !is_builtin_mirror(caller, owner_mirror)? {
            return Ok(None);
        }
        let Some(modifiers) = builtin_modifiers(caller)? else {
            return Ok(None);
        };
        (
            dynamic_class::BUILTIN_METHOD_ID,
            modifiers | declaring_class_flags(caller, owner_mirror)?,
        )
    };
    let access = method.payload_field(&mut *caller, 0)?;
    let ty = method.ty(&*caller)?;
    let allocator = PayloadAllocator::new(&mut *caller, ty);
    // The original Method keeps the index into its image's reflection table.
    PayloadAllocator::allocate(
        &mut *caller,
        &allocator,
        &[
            access,
            Val::I32(id),
            Val::AnyRef(None),
            owner,
            name,
            parameters,
            result,
            Val::I32(flags),
            Val::I32(0),
        ],
    )
    .map(Some)
}

fn resolve_archive_method<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    class_id: i32,
    name: Val,
    parameters: Val,
    result: Val,
) -> Result<Option<(i32, i32)>> {
    let class = {
        let classes = &state(caller.data_mut()).defined_classes;
        let Some(definition) = classes
            .classes
            .get(&class_id)
            .filter(|entry| entry.archive_key.is_some())
        else {
            return Ok(None);
        };
        Arc::clone(&definition.class)
    };
    let (method_name, result_descriptor) = if let Some(name) = string_units(caller, name)? {
        (
            String::from_utf16(&name).context("invalid linked method name")?,
            signature_descriptor(caller, result)?.context("invalid return descriptor")?,
        )
    } else {
        ("<init>".to_owned(), "V".to_owned())
    };
    let params = parameters
        .anyref()
        .flatten()
        .context("missing linked method parameters")?
        .rooted_array(&mut *caller)?
        .context("invalid linked method parameters")?;
    let params =
        signature_parameters(caller, Some(params))?.context("invalid parameter descriptor")?;
    let (index, member) = class
        .methods()
        .enumerate()
        .find(|(_, method)| {
            method.name == method_name
                && method.result == result_descriptor
                && method
                    .parameters
                    .iter()
                    .copied()
                    .eq(params.iter().map(String::as_str))
        })
        .context("linked method missing from its declaring class")?;
    let classes = &mut state(caller.data_mut()).defined_classes;
    Ok(Some((
        classes.executable_definition(class_id)?.method_ids[index],
        class.reflected_method_flags(member.access),
    )))
}

pub(in crate::runtime_cli::archive) fn resolve_linked_field<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    field: Object,
    details: GuestArray,
    allow_builtin: bool,
) -> Result<Option<Object>> {
    let details: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&details, &mut *caller)?;
    let &[owner, name, ty, ref rest @ ..] = details.as_slice() else {
        return Err(wasmtime::format_err!("invalid linked field details"));
    };
    let mirror = owner
        .anyref()
        .flatten()
        .context("missing field's declaring class")?
        .rooted_struct(&mut *caller)?
        .context("invalid field's declaring class")?;
    let (id, flags) = if let Some(class_id) = linkage::linkage_id(caller, state, mirror)? {
        resolve_archive_field(caller, state, class_id, name, ty)?
    } else {
        if !allow_builtin || !is_builtin_mirror(caller, mirror)? {
            return Ok(None);
        }
        let [modifiers] = rest else {
            return Err(wasmtime::format_err!(
                "missing linked built-in field modifiers"
            ));
        };
        let modifiers = modifiers
            .anyref()
            .flatten()
            .context("missing built-in field modifiers")?
            .to_unrooted(&*caller)?
            .as_i31(&*caller)?
            .context("invalid built-in field modifiers")?
            .get_u32() as i32;
        (
            dynamic_class::BUILTIN_FIELD_ID,
            modifiers | declaring_class_flags(caller, mirror)?,
        )
    };
    let accessible = field.payload_field(&mut *caller, 0)?;
    let field_type = field.ty(&*caller)?;
    let allocator = PayloadAllocator::new(&mut *caller, field_type);
    // Preserve the original Field and its image-local metadata table index.
    PayloadAllocator::allocate(
        caller,
        &allocator,
        &[
            accessible,
            Val::I32(id),
            owner,
            name,
            ty,
            Val::I32(flags),
            Val::I32(0),
        ],
    )
    .map(Some)
}

pub(super) fn is_builtin_mirror<T>(caller: &mut Caller<'_, T>, mirror: Object) -> Result<bool> {
    let local = mirror
        .payload_field(caller, dynamic_class::MIRROR_ID as usize)?
        .unwrap_i32();
    Ok((dynamic_class::SHARED_MIRROR_BASE..dynamic_class::CLASS_ID_BASE).contains(&local))
}

fn declaring_class_flags<T>(caller: &mut Caller<'_, T>, mirror: Object) -> Result<i32> {
    let access = mirror
        .payload_field(caller, dynamic_class::MIRROR_FLAGS as usize)?
        .unwrap_i32();
    Ok((access & i32::from(dynamic_class::PUBLIC_ACCESS)) * dynamic_class::PUBLIC_DECLARING_CLASS)
}

fn resolve_archive_field<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    class_id: i32,
    name: Val,
    ty: Val,
) -> Result<(i32, i32)> {
    let class = Arc::clone(
        &state(caller.data_mut())
            .defined_classes
            .classes
            .get(&class_id)
            .context("missing linked field declaring class")?
            .class,
    );
    let field_name = string_units(caller, name)?.context("missing linked field name")?;
    let field_name = String::from_utf16(&field_name).context("invalid linked field name")?;
    let descriptor = signature_descriptor(caller, ty)?.context("invalid field type")?;
    let (index, (_, _, flags)) = class
        .fields()
        .enumerate()
        .find(|(_, (name, ty, _))| *name == field_name && *ty == descriptor)
        .context("linked field missing from its declaring class")?;
    let classes = &mut state(caller.data_mut()).defined_classes;
    if classes.classes[&class_id].field_ids.is_empty() {
        let ids = super::fields::register(&mut classes.fields, class_id, class.fields().count())?;
        classes
            .classes
            .get_mut(&class_id)
            .expect("registered class")
            .field_ids = ids;
    }
    Ok((
        classes.classes[&class_id].field_ids[index],
        class.reflected_method_flags(flags),
    ))
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ReadArchiveClassId.name(),
        move |mut caller: Caller<'_, T>, mirror: Object| {
            let local = mirror
                .payload_field(&mut caller, dynamic_class::MIRROR_ID as usize)?
                .unwrap_i32();
            Ok(mirror_id(&mut caller, state, mirror, local)?.unwrap_or(0))
        },
    )?;
    // A global imported by a callback image bypasses call_classified.
    // The image that exported it knows the concrete classes allocated there.
    linker.func_wrap(
        MODULE,
        Import::TransferArchiveStaticReference.name(),
        move |mut caller: Caller<'_, T>, value: Option<Rooted<wasmtime::EqRef>>, id: i32| {
            let Some(object) = value else { return Ok(None) };
            // Zero denotes a store by the calling image. A load carries
            // the (negative) identity of the archive that owns the field.
            let source = if id == 0 {
                super::array_classes::object_classifier(&mut caller)
            } else {
                state(caller.data_mut())
                    .defined_classes
                    .classes
                    .get(&id)
                    .and_then(|definition| definition.origin_classifier)
            };
            if let Some(classifier) = source {
                super::array_classes::record_transfer(
                    &mut caller,
                    state,
                    classifier,
                    &Val::AnyRef(Some(object.to_anyref().into())),
                )?;
            }
            Ok(value)
        },
    )?;
    // Only the compiled linkage store contains executable class bodies.
    // ClassLoader resource requests continue to receive interface stubs.
    linker.func_wrap(
        MODULE,
        Import::ReadArchiveDefinition.name(),
        move |mut caller: Caller<'_, T>, key: GuestArray, template: GuestArray| {
            let key = parse_key(&units(&mut caller, &key)?)?;
            let bytes = state(caller.data_mut())
                .defined_classes
                .archive_classes
                .class_file(&key)
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
            crate::runtime_cli::http_io::bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterArchiveClass.name(),
        move |mut caller: Caller<'_, T>,
              mirror: Object,
              loader: Object,
              key: GuestArray,
              parents: GuestArray,
              release: i32,
              preview: i32,
              remap: i32|
              -> Result<()> {
            let resolver = linkage::guest_resolver(&mut caller, &key)?;
            let key = parse_key(&units(&mut caller, &key)?)?;
            let local = mirror
                .payload_field(&mut caller, dynamic_class::MIRROR_ID as usize)?
                .unwrap_i32();
            if mirror_id(&mut caller, state, mirror, local)?.is_some() {
                return Ok(());
            }
            let bytes = state(caller.data_mut())
                .defined_classes
                .archive_classes
                .class_file(&key)
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
            let target = release
                .to_string()
                .parse::<JavaVersion>()
                .map_err(|error| wasmtime::format_err!("{error}"))?;
            let mut class = Class::read(bytes, target, preview != 0, remap != 0)
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
            class.enable_instance_members();
            let mut dependencies = Vec::new();
            let parents: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&parents, &mut caller)?;
            for parent in parents {
                let parent = parent
                    .unwrap_anyref()
                    .context("missing archive superclass or interface")?
                    .rooted_struct(&mut caller)?
                    .context("invalid archive superclass or interface")?;
                let id = linkage::linkage_id(&mut caller, state, parent)?
                    .context("unregistered archive superclass or interface")?;
                dependencies.push(id);
            }
            let mut globals = HashMap::new();
            let mut origin_classifier = None;
            for (field, reference) in class
                .static_fields()
                .map(|(name, ty)| (format!("field/{name}/{ty}"), ty.starts_with(['L', '['])))
                .chain([
                    ("initialization".into(), false),
                    ("initialization-error".into(), false),
                ])
            {
                if let Some(global) = caller
                    .get_export(&dynamic_class::archive_global_export(&key, &field))
                    .and_then(Extern::into_global)
                {
                    if reference && origin_classifier.is_none() {
                        origin_classifier = super::array_classes::object_classifier(&mut caller);
                    }
                    globals.insert(field, global);
                }
            }
            let mirror = WeakGcRef::new(&mut caller, mirror.to_anyref())?;
            let loader = WeakGcRef::new(&mut caller, loader.to_anyref())?;
            let classes = &mut state(caller.data_mut()).defined_classes;
            let archive = &mut classes.archive_classes;
            let id = archive.next_id()?;
            archive.mirrors.entry(local).or_default().push(id);
            classes.classes.insert(
                id,
                Definition {
                    class: Arc::new(class),
                    shallow_size: None,
                    mirror,
                    dependencies,
                    archive_key: Some(key),
                    loader: Some(loader),
                    resolver,
                    globals,
                    class_resolutions: HashMap::new(),
                    constructor_resolutions: HashMap::new(),
                    field_resolutions: HashMap::new(),
                    static_field_images: HashMap::new(),
                    class_data_element: None,
                    origin_classifier,
                    image: None,
                    virtual_dispatches: HashMap::new(),
                    invocations: HashMap::new(),
                    proxy_defaults: HashMap::new(),
                    reflection_metadata: HashMap::new(),
                    method_ids: Vec::new(),
                    field_ids: Vec::new(),
                    preparation: super::preparation::Preparation::default(),
                },
            );
            Ok(())
        },
    )?;
    Ok(())
}

fn parse_key(units: &[u16]) -> Result<[u8; 32]> {
    let mut hash = [0; 32];
    if units.len() != 2 * hash.len() {
        return Err(wasmtime::format_err!("invalid archive class key"));
    }
    for (byte, pair) in hash.iter_mut().zip(units.chunks_exact(2)) {
        let high = char::from_u32(u32::from(pair[0]))
            .and_then(|ch| ch.to_digit(16))
            .context("invalid archive class key")?;
        let low = char::from_u32(u32::from(pair[1]))
            .and_then(|ch| ch.to_digit(16))
            .context("invalid archive class key")?;
        *byte = ((high << 4) | low) as u8;
    }
    Ok(hash)
}

#[cfg(test)]
#[test]
fn archive_ids_do_not_alias_virtual_receiver_tags() {
    let mut archive = ArchiveClasses::default();
    let first = archive.next_id().unwrap();
    assert!(first < dynamic_class::BUILTIN_RECEIVER_ID);
    assert_eq!(archive.next_id().unwrap(), first - 1);
    archive.issued = i32::MIN;
    assert!(archive.next_id().is_err());
}
