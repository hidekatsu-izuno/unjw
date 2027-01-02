//! Java class definitions whose bytes arrive after the archive has been linked.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod builtin_dispatch;
mod builtin_reflection;
mod class_resolution;
pub(in crate::runtime_cli) use class_resolution::link_local as link_local_classes;
mod constraints;
mod construction;
mod fields;
mod invocation;
pub(in crate::runtime_cli) mod linkage;
mod linked_archive;
mod member_classes;
mod resolution_errors;
pub(super) use linked_archive::{resolve_linked_field, resolve_linked_method};
mod nests;
mod preparation;
mod proxy;
mod proxy_default;
mod proxy_modules;
pub(in crate::runtime_cli) use linkage::bind_module;
mod overrides;
mod public_methods;

use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    ops::Range,
    sync::{Arc, Mutex},
};

use unjw::{
    java::JavaVersion,
    wasm::{
        archive_runtime::{
            Import, MODULE, management as metrics,
            method_metadata::{Owner as ReflectionOwner, Query as ReflectionQuery},
        },
        dynamic_class::{self, Class, ClassMetadata, ReflectionMetadata},
    },
};
use wasmtime::{
    AnyRef, AsContext, AsContextMut, Caller, EqRef, ExternRef, Func, Global, I31, Instance, Linker,
    OwnedRooted, Result, Rooted, StructRef, Tag, ThrownException, TypedFunc, Val, WeakGcRef,
    error::Context,
};

use super::{
    array_classes,
    http::{GuestArray, array, char_array, units},
    object::Payload,
};

type Token = Rooted<ExternRef>;
use crate::runtime_cli::archive::Object;

struct Prepared {
    id: i32,
    class: Arc<Class>,
    dependencies: Mutex<Vec<i32>>,
    supertypes: Mutex<Vec<WeakGcRef>>,
    resolver: Option<linkage::Resolver>,
}

struct ActiveDefinition {
    id: i32,
    class: Arc<Class>,
    loader: OwnedRooted<StructRef>,
    thread: i64,
}

struct ReflectionImage {
    instance: Instance,
    missing: Vec<(i32, String)>,
}

struct Definition {
    class: Arc<Class>,
    shallow_size: Option<i64>,
    mirror: WeakGcRef,
    dependencies: Vec<i32>,
    archive_key: Option<[u8; 32]>,
    loader: Option<WeakGcRef>,
    resolver: Option<linkage::Resolver>,
    globals: HashMap<String, Global>,
    class_resolutions: HashMap<u16, class_resolution::Binding>,
    constructor_resolutions: HashMap<u16, construction::Resolution>,
    field_resolutions: HashMap<u16, fields::bytecode::Binding>,
    static_field_images: HashMap<usize, Option<Instance>>,
    class_data_element: Option<Func>,
    // Classifies references from the defining image (hidden class data or
    // reference-valued static fields exported by a linked archive).
    origin_classifier: Option<Func>,
    image: Option<Instance>,
    virtual_dispatches: HashMap<String, (Instance, Func)>,
    invocations: HashMap<invocation::Key, Option<(Instance, Func)>>,
    proxy_defaults: HashMap<proxy_default::Signature, (Instance, Func)>,
    reflection_metadata: HashMap<ReflectionMetadata, Option<ReflectionImage>>,
    method_ids: Vec<i32>,
    field_ids: Vec<i32>,
    preparation: preparation::Preparation,
}

#[derive(Default)]
pub(super) struct DefinedClasses {
    interface_callbacks: Arc<std::collections::BTreeMap<String, dynamic_class::BuiltinVirtualCall>>,
    issued_classes: i32,
    active: Vec<ActiveDefinition>,
    final_methods: Vec<overrides::Metadata>,
    classes: HashMap<i32, Definition>,
    compiling: HashSet<i32>,
    total_loaded: i64,
    verbose: bool,
    methods: Vec<Option<(i32, usize)>>,
    fields: Vec<Option<(i32, usize)>>,
    nests: nests::Nests,
    epoch: u64,
    exception_tag: Option<Tag>,
    thread_pause_tag: Option<Tag>,
    builtin_dispatch_images: builtin_dispatch::Images,
    builtin_reflection_images: builtin_reflection::Images,
    builtin_proxy_defaults: proxy_default::BuiltinImages,
    resolution_constructors: resolution_errors::Constructors,
    archive_classes: linked_archive::ArchiveClasses,
    proxy_modules: proxy_modules::ProxyModules,
    constraints: constraints::LoadingConstraints,
}

impl DefinedClasses {
    #[cfg(feature = "native-access")]
    pub(super) fn native_mode(&self) -> unjw::wasm::archive_runtime::module_access::NativeMode {
        self.archive_classes.native_access.as_ref().map(|policy| policy.mode).unwrap_or_default()
    }

    pub(super) fn boot_module_bindings(
        &self,
    ) -> (
        impl Iterator<Item = &str>,
        impl Iterator<Item = &str>,
        &unjw::java::compiler::classpath::services::ParentModules,
    ) {
        let graph = &self.archive_classes;
        (
            graph.module_readability.keys().map(String::as_str),
            graph
                .module_uses
                .values()
                .flat_map(|entry| entry.services.iter().map(String::as_str)),
            &graph.service_parents,
        )
    }

    fn method_slots(&self, count: usize) -> Result<Range<usize>> {
        let first = self.methods.len();
        let end = first
            .checked_add(count)
            .filter(|&end| end <= (-dynamic_class::FIELD_ID_LIMIT) as usize)
            .context("runtime-defined Java method identifiers exhausted")?;
        Ok(first..end)
    }

    fn register_methods(&mut self, class: i32, slots: Range<usize>) -> Vec<i32> {
        debug_assert_eq!(self.methods.len(), slots.start);
        self.methods
            .extend((0..slots.len()).map(|index| Some((class, index))));
        slots.map(|slot| !(slot as i32)).collect()
    }

    // Reflection and transferred Method objects must refer to the same
    // member IDs, independent of which image discovers the class first.
    fn executable_definition(&mut self, id: i32) -> Result<&Definition> {
        let definition = self
            .classes
            .get(&id)
            .context("unknown class for reflection")?;
        if definition.archive_key.is_some() && definition.method_ids.is_empty() {
            let slots = self.method_slots(definition.class.methods().count())?;
            let ids = self.register_methods(id, slots);
            self.classes
                .get_mut(&id)
                .expect("registered archive class")
                .method_ids = ids;
        }
        Ok(&self.classes[&id])
    }

    fn shallow_size(&mut self, id: i32) -> Result<i64> {
        let mut current = self.classes.get(&id).context("missing receiver class")?;
        if let Some(size) = current.shallow_size {
            return Ok(size);
        }
        let mut chain = Vec::new();
        loop {
            wasmtime::ensure!(chain.len() < self.classes.len(), "cyclic superclass chain");
            chain.push(current.class.as_ref());
            // Dependencies are resolved identities, not binary names. There
            // is at most one superclass among the direct supertypes.
            let Some(parent) = current
                .dependencies
                .iter()
                .filter_map(|id| self.classes.get(id))
                .find(|entry| entry.class.access() & dynamic_class::INTERFACE_ACCESS == 0)
            else {
                break;
            };
            current = parent;
        }
        let size = Class::shallow_size(chain.into_iter().rev());
        self.classes
            .get_mut(&id)
            .context("missing receiver class")?
            .shallow_size = Some(size);
        Ok(size)
    }

    pub(super) fn mirror(&self, id: i32) -> Result<WeakGcRef> {
        self.classes
            .get(&id)
            .map(|definition| definition.mirror.clone())
            .context("missing runtime-defined class")
    }

    pub(super) fn register_bindings(&mut self, bytes: &[u8]) -> anyhow::Result<()> {
        self.archive_classes.read(bytes)
    }

    pub(super) fn resources(&mut self) -> &mut unjw::wasm::archive_runtime::resources::Store {
        &mut self.archive_classes.resources
    }

    fn binding(&mut self, digest: &[u8; 32]) -> anyhow::Result<Option<Vec<u8>>> {
        self.archive_classes.resources.class(digest, true)
    }

    fn prune(&mut self, epoch: u64) {
        if self.epoch == epoch {
            return;
        }
        self.epoch = epoch;
        self.constraints.prune();
        self.nests.prune();
        self.classes.retain(|_, class| {
            if class.mirror.is_cleared() {
                for &id in &class.method_ids {
                    self.methods[method_slot(id)] = None;
                }
                for &id in &class.field_ids {
                    self.fields[fields::slot(id)] = None;
                }
                false
            } else {
                true
            }
        });
        self.builtin_reflection_images.retain(|invocation, _| {
            invocation
                .caller_id()
                .is_none_or(|id| self.classes.contains_key(&id))
        });
    }

    fn active_dynamic(&self) -> i64 {
        self.classes
            .keys()
            .filter(|&&id| id >= dynamic_class::CLASS_ID_BASE)
            .count() as i64
    }
}

fn method_slot(id: i32) -> usize {
    (!id) as usize
}

fn active_definition<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    loader: &Object,
    thread: i64,
    name: &str,
) -> Result<bool> {
    let active = std::mem::take(&mut state(caller.data_mut()).defined_classes.active);
    let result = (|| {
        for definition in &active {
            if definition.thread == thread
                && !definition.class.is_hidden()
                && definition.class.name() == name
                && Rooted::ref_eq(&*caller, &definition.loader, loader)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    })();
    state(caller.data_mut()).defined_classes.active = active;
    result
}

pub(super) fn link_shared<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    // Wasm can register classes packaged in the archive without generating code.
    linked_archive::link(linker, state)?;
    // Class.forName records the initiating loader even in a closed image.
    constraints::link(linker, state)?;
    nests::link(linker, state)?;
    proxy_modules::link(linker, state)?;
    linker.func_wrap(
        MODULE,
        Import::ClassLoadingMetric.name(),
        move |mut caller: Caller<'_, T>, metric: i32, value: i32| {
            let epoch = caller.as_context().gc_weak_collection_epoch();
            let classes = &mut state(caller.data_mut()).defined_classes;
            match metric {
                metrics::CLASS_LOADING_ACTIVE => {
                    classes.prune(epoch);
                    classes.active_dynamic()
                }
                metrics::CLASS_LOADING_TOTAL => classes.total_loaded,
                metrics::CLASS_LOADING_UNLOADED => {
                    classes.prune(epoch);
                    classes.total_loaded - classes.active_dynamic()
                }
                metrics::CLASS_LOADING_VERBOSE => i64::from(classes.verbose),
                metrics::CLASS_LOADING_SET_VERBOSE => {
                    classes.verbose = value != 0;
                    0
                }
                _ => -1,
            }
        },
    )?;
    Ok(())
}

// Closed images can query receivers and names without a Wasm compiler.
pub(super) fn link_virtual_receiver<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DefinedVirtualReceiver.name(),
        move |mut caller: Caller<'_, T>, object: Object, declaration: i32| {
            let Some(actual) = linkage::receiver_id(&mut caller, state, object)? else {
                return Ok(0);
            };
            // A runtime-linked image may receive an archive instance of a
            // subtype that was outside its compilation unit.
            let open = actual >= dynamic_class::CLASS_ID_BASE
                || caller.get_export(dynamic_class::INITIALIZER).is_some();
            let definitions = &state(caller.data_mut()).defined_classes;
            Ok(
                if open && linkage::inherits(definitions, actual, declaration) {
                    actual
                } else {
                    0
                },
            )
        },
    )?;
    Ok(())
}

pub(super) fn link_simple_name<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::DefinedClassSimpleName.name(),
        move |mut caller: Caller<'_, T>, id: i32, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .context("runtime-defined class metadata is missing")?
                .class
                .clone();
            let name = if class.is_hidden() {
                let name = class.hidden_name(id);
                name.rsplit('.').next().unwrap_or(&name).to_owned()
            } else {
                class.simple_name().to_owned()
            };
            char_array(&mut caller, &chars, name.encode_utf16())
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SharedProviders.name(),
        move |mut caller: Caller<'_, T>, index: i32| -> Result<Object> {
            let load = state(caller.data_mut())
                .shared_providers
                .as_ref()
                .and_then(|providers| providers.factories.get(index as usize).copied().flatten())
                .context("missing archive shared provider factory")?;
            let mut result = [Val::AnyRef(None)];
            load.call(&mut caller, &[], &mut result)?;
            result[0]
                .anyref()
                .flatten()
                .context("missing shared provider list")?
                .rooted_struct(&mut caller)?
                .context("invalid shared provider list")
        },
    )?;
    preparation::link(linker, state)?;
    overrides::link(linker, state)?;
    builtin_reflection::link(linker, state, wasi)?;
    fields::link(linker, state, wasi)?;
    class_resolution::link(linker, state, wasi)?;
    construction::link(linker, state, wasi)?;
    proxy::link(linker, state, wasi)?;
    proxy_default::link(linker, state, wasi)?;
    member_classes::link(linker, state, wasi)?;
    linker.func_wrap(
        MODULE,
        Import::PrepareDefinedClass.name(),
        move |mut caller: Caller<'_, T>,
              requested: Option<GuestArray>,
              bytes: GuestArray,
              offset: i32,
              count: i32,
              chars: GuestArray,
              release: i32,
              preview: i32,
              flags: i32| {
            let target = release
                .to_string()
                .parse::<JavaVersion>()
                .map_err(|error| wasmtime::format_err!("{error}"))?;
            let requested = requested
                .as_ref()
                .map(|name| units(&mut caller, name).map(|text| String::from_utf16_lossy(&text)))
                .transpose()?;
            if let Some((kind, message)) = requested.as_deref().and_then(invalid_name) {
                let detail = char_array(&mut caller, &chars, message.encode_utf16())?;
                return Ok((None, kind, 0, Some(detail), None, 0));
            }
            if flags & dynamic_class::NULL_CLASS_BYTES != 0 {
                return Ok((None, dynamic_class::NULL_INPUT, 0, None, None, 0));
            }
            let length = bytes.len(&caller)?;
            let end = i64::from(offset) + i64::from(count);
            if offset < 0 || count < 0 || end > i64::from(length) {
                let detail = if count < 0 || target == JavaVersion::Java8 {
                    None
                } else {
                    let message =
                        format!("Array region {offset}..{end} out of bounds for length {length}");
                    Some(char_array(&mut caller, &chars, message.encode_utf16())?)
                };
                return Ok((None, dynamic_class::BAD_REGION, 0, detail, None, 0));
            }
            let selected = bytes
                .elems(&mut caller)?
                .skip(offset as usize)
                .take(count as usize)
                .map(|value| value.unwrap_i32() as u8)
                .collect::<Vec<_>>();
            let mut class = match prepare(
                selected,
                requested.as_deref(),
                target,
                preview != 0,
                flags & dynamic_class::REMAP_SERVLET != 0,
                &mut state(caller.data_mut()).defined_classes,
            ) {
                Ok(mut class) => {
                    if let Some(providers) = &state(caller.data_mut()).shared_providers {
                        class.set_shared_providers(providers.mask);
                    }
                    if flags & dynamic_class::INSTANCE_MEMBERS != 0 {
                        class.enable_instance_members();
                    }
                    class
                }
                Err((kind, message)) => {
                    let detail = char_array(&mut caller, &chars, message.encode_utf16())?;
                    return Ok((None, kind, 0, Some(detail), None, 0));
                }
            };
            let epoch = caller.as_context().gc_weak_collection_epoch();
            let classes = &mut state(caller.data_mut()).defined_classes;
            classes.prune(epoch);
            let id = dynamic_class::CLASS_ID_BASE
                .checked_add(classes.issued_classes)
                .filter(|&id| id < i32::MAX)
                .context("runtime-defined Java class identifiers exhausted")?;
            classes.issued_classes += 1;
            if flags & dynamic_class::HIDDEN != 0
                && let Err(error) = class.make_hidden(id)
            {
                let detail = char_array(&mut caller, &chars, error.to_string().encode_utf16())?;
                return Ok((None, dynamic_class::FORMAT, 0, Some(detail), None, 0));
            }
            let name = char_array(
                &mut caller,
                &chars,
                class.name().replace('/', ".").encode_utf16(),
            )?;
            let parent = class
                .superclass()
                .map(|parent| {
                    char_array(&mut caller, &chars, parent.replace('/', ".").encode_utf16())
                })
                .transpose()?;
            let flags = i32::from(class.access());
            let resolver = linkage::guest_resolver(&mut caller, &chars)?;
            let token = ExternRef::new(
                &mut caller,
                Prepared {
                    id,
                    class: Arc::new(class),
                    dependencies: Mutex::new(Vec::new()),
                    supertypes: Mutex::new(Vec::new()),
                    resolver,
                },
            )?;
            Ok((Some(token), 0, id, Some(name), parent, flags))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BeginDefinedClass.name(),
        move |mut caller: Caller<'_, T>,
              token: Token,
              loader: Object,
              thread: i64,
              chars: GuestArray| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let (id, class) = (prepared.id, Arc::clone(&prepared.class));
            if !class.is_hidden()
                && active_definition(&mut caller, state, &loader, thread, class.name())?
            {
                return Ok(Some(char_array(
                    &mut caller,
                    &chars,
                    class.name().encode_utf16(),
                )?));
            }
            if let Some(classify) = array_classes::object_classifier(&mut caller) {
                let scope = loader
                    .payload_field(&mut caller, dynamic_class::CLASS_LOADER_SCOPE as usize)?
                    .unwrap_i32();
                array_classes::register_loader(
                    &mut caller,
                    state,
                    loader.to_anyref(),
                    classify,
                    scope == 0,
                )?;
            }
            let loader = loader.to_owned_rooted(&mut caller)?;
            state(caller.data_mut())
                .defined_classes
                .active
                .push(ActiveDefinition {
                    id,
                    class,
                    loader,
                    thread,
                });
            Ok(None)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CheckDefinedSupertype.name(),
        move |mut caller: Caller<'_, T>,
              token: Token,
              index: i32,
              loader: Object,
              thread: i64,
              chars: GuestArray| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let class = Arc::clone(&prepared.class);
            let name = if index < 0 {
                class.superclass()
            } else {
                class.interface(index as usize)
            }
            .context("invalid class definition supertype")?;
            if class.is_hidden() && name == class.verification_name()
                || active_definition(&mut caller, state, &loader, thread, name)?
            {
                let name = if name == class.verification_name() {
                    class.name()
                } else {
                    name
                };
                return Ok(Some(char_array(&mut caller, &chars, name.encode_utf16())?));
            }
            Ok(None)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::EndDefinedClass.name(),
        move |mut caller: Caller<'_, T>, token: Token| {
            let id = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?
                .id;
            let active = &mut state(caller.data_mut()).defined_classes.active;
            let index = active
                .iter()
                .rposition(|definition| definition.id == id)
                .context("no active class definition")?;
            active.swap_remove(index);
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PreparedClassKind.name(),
        move |caller: Caller<'_, T>, token: Token| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            Ok(prepared.class.kind_flags())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PreparedHiddenClassName.name(),
        move |mut caller: Caller<'_, T>, token: Token, chars: GuestArray| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let name = prepared.class.hidden_name(prepared.id);
            char_array(&mut caller, &chars, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PreparedClassModifiers.name(),
        |caller: Caller<'_, T>, token: Token| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            Ok(i32::from(prepared.class.modifiers()))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PreparedClassInterface.name(),
        move |mut caller: Caller<'_, T>, token: Token, index: i32, chars: GuestArray| {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let class = Arc::clone(&prepared.class);
            class
                .interface(index as usize)
                .map(|name| char_array(&mut caller, &chars, name.replace('/', ".").encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PreparedClassSamePackage.name(),
        move |mut caller: Caller<'_, T>, token: Token, parent: GuestArray| {
            let binary = String::from_utf16_lossy(&units(&mut caller, &parent)?);
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let package = |name: &str, separator| {
                name.rsplit_once(separator)
                    .map_or(String::new(), |(package, _)| package.replace('/', "."))
            };
            Ok(i32::from(
                package(prepared.class.name(), '/') == package(&binary, '.'),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RecordDefinedSupertype.name(),
        move |mut caller: Caller<'_, T>, token: Token, mirror: Object| {
            let id = linkage::linkage_id(&mut caller, state, mirror)?;
            let mirror = WeakGcRef::new(&mut caller, mirror.to_anyref())?;
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            prepared
                .supertypes
                .lock()
                .map_err(|_| wasmtime::format_err!("invalid class supertype state"))?
                .push(mirror);
            if let Some(id) = id {
                prepared
                    .dependencies
                    .lock()
                    .map_err(|_| wasmtime::format_err!("invalid class dependency state"))?
                    .push(id);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedObjectSize.name(),
        move |mut caller: Caller<'_, T>, object: Object| -> Result<i64> {
            let Some(id) = linkage::receiver_id(&mut caller, state, object)? else {
                return Ok(0);
            };
            state(caller.data_mut()).defined_classes.shallow_size(id)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedClassMirror.name(),
        move |mut caller: Caller<'_, T>, id: i32| {
            let mirror = state(caller.data_mut()).defined_classes.mirror(id)?;
            mirror
                .upgrade(&mut caller)?
                .context("missing defining class mirror")?
                .rooted_struct(&mut caller)?
                .context("invalid defining class mirror")
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PublishDefinedClass.name(),
        move |mut caller: Caller<'_, T>, token: Token, mirror: Object| -> Result<()> {
            let prepared = crate::runtime_cli::archive::host_ref::<Prepared, _>(&caller, &token, "invalid class definition")?;
            let (id, class) = (prepared.id, prepared.class.clone());
            let resolver = prepared.resolver.clone();
            let mut dependencies = std::mem::take(
                &mut *prepared
                    .dependencies
                    .lock()
                    .map_err(|_| wasmtime::format_err!("invalid class dependency state"))?,
            );
            let supertypes = std::mem::take(
                &mut *prepared
                    .supertypes
                    .lock()
                    .map_err(|_| wasmtime::format_err!("invalid class supertype state"))?,
            );
            let class_data_element = if class.is_hidden() {
                caller
                    .get_export(dynamic_class::CLASS_DATA_ELEMENT)
                    .and_then(wasmtime::Extern::into_func)
            } else {
                None
            };
            let origin_classifier = if class_data_element.is_some() {
                let classifier = array_classes::object_classifier(&mut caller);
                if let Some(classify) = classifier {
                    let metadata = mirror.payload_field(
                        &mut caller,
                        dynamic_class::MIRROR_CANONICAL_NAME as usize,
                    )?;
                    if let Some(value) = metadata.unwrap_anyref()
                        && let Some(data) = value.rooted_array(&mut caller)?
                    {
                        let data = data.get(&mut caller, dynamic_class::HIDDEN_CLASS_DATA)?;
                        array_classes::record_transfer(&mut caller, state, classify, &data)?;
                    }
                }
                classifier
            } else {
                None
            };
            if let Some(parent) = mirror
                .payload_field(&mut caller, dynamic_class::MIRROR_SUPERCLASS as usize)?
                .unwrap_anyref()
            {
                let parent = parent
                    .rooted_struct(&mut caller)?
                    .context("invalid superclass mirror")?;
                let parent_id = parent
                    .payload_field(&mut caller, dynamic_class::MIRROR_ID as usize)?
                    .unwrap_i32();
                if parent_id >= dynamic_class::CLASS_ID_BASE && !dependencies.contains(&parent_id) {
                    dependencies.push(parent_id);
                }
            }
            array_classes::register_hierarchy(&mut caller, state, mirror, supertypes, 0)?;
            let mirror = WeakGcRef::new(&mut caller, mirror.to_anyref())?;
            let classes = &mut state(caller.data_mut()).defined_classes;
            let method_slots = classes.method_slots(class.methods().count())?;
            let field_ids = fields::register(&mut classes.fields, id, class.fields().len())?;
            let method_ids = classes.register_methods(id, method_slots);
            if classes.verbose {
                eprintln!(
                    "[class,load] {} (runtime definition)",
                    class.name().replace('/', ".")
                );
            }
            classes.total_loaded += 1;
            classes.classes.insert(
                id,
                Definition {
                    class,
                    shallow_size: None,
                    mirror,
                    dependencies,
                    archive_key: None,
                    loader: None,
                    resolver,
                    globals: HashMap::new(),
                    class_resolutions: HashMap::new(),
                    constructor_resolutions: HashMap::new(),
                    field_resolutions: HashMap::new(),
                    static_field_images: HashMap::new(),
                    class_data_element,
                    origin_classifier,
                    image: None,
                    virtual_dispatches: HashMap::new(),
                    invocations: HashMap::new(),
                    proxy_defaults: HashMap::new(),
                    reflection_metadata: HashMap::new(),
                    method_ids,
                    field_ids,
                    preparation: preparation::Preparation::default(),
                },
            );
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadHiddenClassDataElement.name(),
        move |mut caller: Caller<'_, T>,
              id: i32,
              data: Option<Rooted<EqRef>>,
              index: i32|
              -> Result<Option<Rooted<EqRef>>> {
            let definition = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .context("missing hidden class definition")?;
            let read = definition
                .class_data_element
                .context("missing hidden class data reader")?;
            let classify = definition.origin_classifier;
            let data = read
                .typed::<(Option<Rooted<EqRef>>, i32), Option<Rooted<EqRef>>>(&caller)?
                .call(&mut caller, (data, index))?;
            if let Some(classify) = classify {
                array_classes::record_transfer(
                    &mut caller,
                    state,
                    classify,
                    &Val::AnyRef(data.map(|data| data.to_anyref()).map(Into::into)),
                )?;
            }
            Ok(data)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedClassEnclosingName.name(),
        move |mut caller: Caller<'_, T>, id: i32, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .map(|definition| Arc::clone(&definition.class));
            class
                .as_ref()
                .and_then(|class| class.enclosing_class_name())
                .map(|name| char_array(&mut caller, &chars, name.replace('/', ".").encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedEnclosingExecutable.name(),
        move |mut caller: Caller<'_, T>, id: i32, constructor: i32, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .map(|definition| Arc::clone(&definition.class));
            let Some((name, descriptor)) = class
                .as_ref()
                .and_then(|class| class.enclosing_executable(constructor != 0))
            else {
                return Ok((None, None));
            };
            Ok((
                Some(char_array(&mut caller, &chars, name.encode_utf16())?),
                Some(char_array(&mut caller, &chars, descriptor.encode_utf16())?),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LookupDefinedExecutable.name(),
        move |mut caller: Caller<'_, T>,
              owner: i32,
              name: GuestArray,
              descriptor: GuestArray,
              integers: GuestArray| {
            let name = String::from_utf16_lossy(&units(&mut caller, &name)?);
            let descriptor = String::from_utf16_lossy(&units(&mut caller, &descriptor)?);
            let Some(definition) = state(caller.data_mut()).defined_classes.classes.get(&owner)
            else {
                return Ok((0, 0, 0, None));
            };
            let Some((index, method)) =
                definition.class.methods().enumerate().find(|(_, method)| {
                    method.is_static()
                        && method.is_scalar()
                        && method.name == name
                        && method.descriptor == descriptor
                })
            else {
                // A positive ID distinguishes an existing declaration outside
                // the runtime compiler's callable method set from a missing one.
                let exists = definition.class.declares_executable(&name, &descriptor);
                return Ok((i32::from(exists), 0, 0, None));
            };
            let id = definition.method_ids[index];
            let result = i32::from(method.result.as_bytes()[0]);
            let access = definition.class.reflected_method_flags(method.access);
            let parameters: Vec<_> = method
                .parameters
                .iter()
                .map(|ty| Val::I32(i32::from(ty.as_bytes()[0])))
                .collect();
            Ok((
                id,
                result,
                access,
                Some(array(&mut caller, &integers, &parameters)?),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedClassAnnotations.name(),
        move |mut caller: Caller<'_, T>, id: i32, name: Option<GuestArray>| {
            let name = name
                .as_ref()
                .map(|name| {
                    units(&mut caller, name)
                        .map(|text| String::from_utf16_lossy(&text).replace('.', "/"))
                })
                .transpose()?;
            let classes = &state(caller.data_mut()).defined_classes;
            Ok(classes
                .classes
                .get(&id)
                .map_or(0, |class| class.class.annotation_bits(name.as_deref())))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedClassInterface.name(),
        move |mut caller: Caller<'_, T>, id: i32, index: i32, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .map(|definition| Arc::clone(&definition.class));
            class
                .as_ref()
                .and_then(|class| class.interface(index as usize))
                .map(|name| char_array(&mut caller, &chars, name.replace('/', ".").encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedClassPermits.name(),
        move |mut caller: Caller<'_, T>, id: i32, index: i32, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .map(|definition| Arc::clone(&definition.class));
            let Some(names) = class
                .as_ref()
                .and_then(|class| class.permitted_subclasses())
            else {
                return Ok((-1, None));
            };
            let name = names
                .get(index as usize)
                .map(|name| char_array(&mut caller, &chars, name.replace('/', ".").encode_utf16()))
                .transpose()?;
            Ok((names.len() as i32, name))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedInterfaces.name(),
        move |mut caller: Caller<'_, T>, id: i32, refs: GuestArray, chars: GuestArray| {
            let class = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .map(|definition| Arc::clone(&definition.class))
                .context("unknown class for interface query")?;
            let mut names = Vec::with_capacity(class.interfaces().len());
            for name in class.interfaces() {
                let name = char_array(&mut caller, &chars, name.replace('/', ".").encode_utf16())?;
                names.push(Val::AnyRef(Some(name.into())));
            }
            array(&mut caller, &refs, &names)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DefinedClassAllowsSubtype.name(),
        move |mut caller: Caller<'_, T>, id: i32, name: GuestArray| {
            let name = String::from_utf16_lossy(&units(&mut caller, &name)?).replace('.', "/");
            let classes = &state(caller.data_mut()).defined_classes;
            let permitted = classes
                .classes
                .get(&id)
                .and_then(|definition| definition.class.permitted_subclasses())
                .is_some_and(|names| names.contains(&name));
            Ok(i32::from(permitted))
        },
    )?;
    for (operation, constructors) in [
        (Import::ReadDefinedConstructors, true),
        (Import::ReadDefinedMethods, false),
    ] {
        linker.func_wrap(
            MODULE,
            operation.name(),
            move |mut caller: Caller<'_, T>,
                  id: i32,
                  public_only: i32,
                  integers: GuestArray,
                  refs: GuestArray,
                  chars: GuestArray| {
                let class;
                let members: Vec<_> = {
                    let definition = state(caller.data_mut())
                        .defined_classes
                        .executable_definition(id)?;
                    class = Arc::clone(&definition.class);
                    class
                        .methods()
                        .zip(definition.method_ids.iter().copied())
                        .filter(|(method, _)| {
                            method.is_constructor() == constructors
                                && (public_only == 0 || method.is_public())
                        })
                        .collect()
                };
                let mut metadata = Vec::with_capacity(members.len() * 2);
                let mut signatures = Vec::with_capacity(members.len());
                for (method, id) in members {
                    metadata.push(Val::I32(id));
                    metadata.push(Val::I32(class.reflected_method_flags(method.access)));
                    let mut signature = Vec::with_capacity(
                        method.parameters.len()
                            + 2 * usize::from(!constructors)
                            + 1,
                    );
                    if !constructors {
                        let name = char_array(&mut caller, &chars, method.name.encode_utf16())?;
                        signature.push(Val::AnyRef(Some(name.into())));
                        signature.push(encoded_type(&mut caller, &chars, method.result)?);
                    }
                    {
                        let exceptions = if method.exception_indices.is_empty() {
                            None
                        } else {
                            let indices: Vec<_> = method
                                .exception_indices
                                .iter()
                                .map(|&i| Val::I32(i32::from(i)))
                                .collect();
                            Some(array(&mut caller, &integers, &indices)?.into())
                        };
                        signature.push(Val::AnyRef(exceptions));
                    }
                    for descriptor in method.parameters {
                        signature.push(encoded_type(&mut caller, &chars, descriptor)?);
                    }
                    let signature = array(&mut caller, &refs, &signature)?;
                    signatures.push(Val::AnyRef(Some(signature.into())));
                }
                Ok((
                    array(&mut caller, &integers, &metadata)?,
                    array(&mut caller, &refs, &signatures)?,
                ))
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedExecutableMetadata.name(),
        move |mut caller: Caller<'_, T>,
              id: i32,
              parameter: i32,
              query: i32,
              declaration: Option<Rooted<EqRef>>,
              operand: Option<Rooted<EqRef>>| {
            let query =
                ReflectionQuery::from_id(query).context("unknown executable reflection query")?;
            let definitions = &state(caller.data_mut()).defined_classes;
            let (owner, position) = definitions
                .methods
                .get(method_slot(id))
                .and_then(|entry| *entry)
                .context("unknown runtime-defined executable")?;
            let method = definitions
                .classes
                .get(&owner)
                .context("missing declaring class")?
                .class
                .methods()
                .nth(position)
                .context("missing executable declaration")?;
            let receiver = match parameter {
                -1 if method.is_constructor() => ReflectionOwner::Constructor,
                -1 => ReflectionOwner::Method,
                index if (index as usize) < method.parameters.len() => ReflectionOwner::Parameter,
                _ => return Err(wasmtime::format_err!("invalid executable parameter index")),
            };
            let metadata = query
                .executable_metadata(receiver)
                .context("invalid executable reflection query")?;
            let key = ReflectionMetadata::Executable { position, metadata };
            let image = reflection_image(&mut caller, state, wasi, owner, key)?;
            let function = image.get_typed_func::<
                (Option<Rooted<EqRef>>, i32, Option<Rooted<EqRef>>),
                Option<Rooted<EqRef>>,
            >(&mut caller, &dynamic_class::reflection_export(receiver, query))?;
            function.call(&mut caller, (declaration, parameter, operand))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedClassMetadata.name(),
        move |mut caller: Caller<'_, T>, id: i32, query: i32| {
            let query = ClassMetadata::from_id(query)
                .filter(|query| !query.indexed())
                .context("unknown class reflection query")?;
            if query == ClassMetadata::RecordComponents {
                let definition = state(caller.data_mut())
                    .defined_classes
                    .classes
                    .get(&id)
                    .context("missing record reflection owner")?;
                if definition.class.record_component_count().is_none() {
                    return Ok(None);
                }
            }
            let image = reflection_image(
                &mut caller,
                state,
                wasi,
                id,
                ReflectionMetadata::Class(query),
            )?;
            let function = image
                .get_typed_func::<(), Option<Rooted<EqRef>>>(&mut caller, ClassMetadata::EXPORT)?;
            function.call(&mut caller, ())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedClassAnnotation.name(),
        move |mut caller: Caller<'_, T>, id: i32, query: i32, operand: Option<Rooted<EqRef>>| {
            let query = ReflectionQuery::from_id(query)
                .filter(|query| ReflectionQuery::DECLARED_ANNOTATIONS.contains(query))
                .context("unknown class declaration annotation query")?;
            let definition = state(caller.data_mut()).defined_classes.classes.get(&id)
                .context("missing class annotation owner")?;
            if let Some(read) = definition.archive_key.and_then(|_| definition.resolver.as_ref()?.class_annotations) {
                let mirror = definition.mirror.clone();
                let mirror = mirror.upgrade(&mut caller)?.context("missing archive class mirror")?;
                let mirror = mirror.rooted_eqref(&mut caller)?;
                let function = read.typed::<(Option<Rooted<EqRef>>, i32, Option<Rooted<EqRef>>), Option<Rooted<EqRef>>>(&caller)?;
                return function.call(&mut caller, (mirror, query as i32, operand));
            }
            let image = reflection_image(
                &mut caller,
                state,
                wasi,
                id,
                ReflectionMetadata::ClassAnnotations,
            )?;
            let function = image
                .get_typed_func::<(i32, Option<Rooted<EqRef>>), Option<Rooted<EqRef>>>(
                    &mut caller,
                    &dynamic_class::class_annotation_export(query),
                )?;
            function.call(&mut caller, (0, operand))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MergeDefinedClassAnnotations.name(),
        merge_class_annotations::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedRecordComponentMetadata.name(),
        move |mut caller: Caller<'_, T>, id: i32, component: i32, query: i32| {
            let query = ClassMetadata::from_id(query)
                .filter(|query| query.indexed())
                .context("unknown record component reflection query")?;
            let definition = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .context("missing record reflection owner")?;
            wasmtime::ensure!(
                (component as usize) < definition.class.record_component_count().unwrap_or(0),
                "invalid record component index"
            );
            let image = reflection_image(
                &mut caller,
                state,
                wasi,
                id,
                ReflectionMetadata::Class(query),
            )?;
            let function = image
                .get_typed_func::<i32, Option<Rooted<EqRef>>>(&mut caller, ClassMetadata::EXPORT)?;
            function.call(&mut caller, component)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedRecordComponentAnnotations.name(),
        move |mut caller: Caller<'_, T>,
              id: i32,
              component: i32,
              query: i32,
              operand: Option<Rooted<EqRef>>| {
            let query = ReflectionQuery::from_id(query)
                .filter(|query| query.annotation())
                .context("unknown record component annotation query")?;
            let definition = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .context("missing record reflection owner")?;
            wasmtime::ensure!(
                (component as usize) < definition.class.record_component_count().unwrap_or(0),
                "invalid record component index"
            );
            let image = reflection_image(
                &mut caller,
                state,
                wasi,
                id,
                ReflectionMetadata::RecordComponentAnnotations,
            )?;
            let function = image
                .get_typed_func::<(i32, Option<Rooted<EqRef>>), Option<Rooted<EqRef>>>(
                    &mut caller,
                    &dynamic_class::component_annotation_export(query),
                )?;
            function.call(&mut caller, (component, operand))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedRecordAccessor.name(),
        move |mut caller: Caller<'_, T>, id: i32, component: i32| {
            let definition = state(caller.data_mut())
                .defined_classes
                .classes
                .get(&id)
                .context("missing record accessor owner")?;
            Ok(definition
                .class
                .record_accessor(component as usize)
                .map_or((0, 0), |(position, flags)| {
                    (definition.method_ids[position], flags)
                }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedParameters.name(),
        move |mut caller: Caller<'_, T>,
              id: i32,
              names: GuestArray,
              flags: GuestArray,
              chars: GuestArray| {
            let classes = &state(caller.data_mut()).defined_classes;
            let (class_id, index) = classes
                .methods
                .get(method_slot(id))
                .and_then(|entry| *entry)
                .context("unknown dynamically defined method")?;
            let definition = classes
                .classes
                .get(&class_id)
                .context("unknown dynamically defined class")?;
            let method = definition
                .class
                .methods()
                .nth(index)
                .context("unknown dynamically defined method")?;
            let parameters = match definition.class.method_parameters(&method) {
                Ok(parameters) => parameters,
                Err(message) => {
                    return Ok((None, None, Some(char_array(&mut caller, &chars, message)?)));
                }
            };
            let mut name_values = Vec::with_capacity(parameters.len());
            let mut flag_values = Vec::with_capacity(parameters.len());
            for parameter in parameters {
                let name = char_array(&mut caller, &chars, parameter.name)?;
                name_values.push(Val::AnyRef(Some(name.into())));
                flag_values.push(Val::I32(
                    parameter.flags
                        | (i32::from(parameter.name_present)
                            * dynamic_class::PARAMETER_NAME_PRESENT),
                ));
            }
            Ok((
                Some(array(&mut caller, &names, &name_values)?),
                Some(array(&mut caller, &flags, &flag_values)?),
                None,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CallDefinedTypedMethod.name(),
        move |mut caller: Caller<'_, T>, id: i32, args: Option<GuestArray>, chars: GuestArray| {
            invoke(
                &mut caller,
                state,
                wasi,
                id,
                None,
                args,
                chars,
                Invocation::Typed,
            )
        },
    )?;
    for (import, mode) in [
        (Import::CallDefinedInstance, Invocation::Typed),
        (Import::CallDefinedSpecial, Invocation::Special),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  id: i32,
                  receiver: Option<Rooted<EqRef>>,
                  args: Option<GuestArray>,
                  chars: GuestArray| {
                invoke(&mut caller, state, wasi, id, receiver, args, chars, mode)
            },
        )?;
    }
    public_methods::link(linker)?;
    Ok(())
}

fn reference_name(descriptor: &str) -> Option<String> {
    if let Some(name) = descriptor.strip_prefix('L') {
        return name.strip_suffix(';').map(|name| name.replace('/', "."));
    }
    descriptor
        .starts_with('[')
        .then(|| descriptor.replace('/', "."))
}

fn encoded_type<T>(
    caller: &mut Caller<'_, T>,
    chars: &GuestArray,
    descriptor: &str,
) -> Result<Val> {
    let value = match reference_name(descriptor) {
        Some(name) => char_array(caller, chars, name.encode_utf16())?.into(),
        None => AnyRef::from_i31(
            caller,
            I31::wrapping_u32(u32::from(descriptor.as_bytes()[0])),
        ),
    };
    Ok(Val::AnyRef(Some(value.into())))
}

fn signature_parameters<T>(
    caller: &mut Caller<'_, T>,
    parameters: Option<GuestArray>,
) -> Result<Option<Vec<String>>> {
    let Some(parameters) = parameters else {
        return Ok(Some(Vec::new()));
    };
    let fields: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&parameters, &mut *caller)?;
    let mut result = Vec::with_capacity(fields.len());
    for value in fields {
        let Some(descriptor) = signature_descriptor(caller, value)? else {
            return Ok(None);
        };
        result.push(descriptor);
    }
    Ok(Some(result))
}

fn signature_descriptor<T>(caller: &mut Caller<'_, T>, value: Val) -> Result<Option<String>> {
    let Some(class) = value.anyref().flatten() else {
        return Ok(None);
    };
    let Some(class) = class.rooted_struct(&mut *caller)? else {
        return Ok(None);
    };
    let id = class
        .payload_field(&mut *caller, dynamic_class::MIRROR_ID as usize)?
        .unwrap_i32();
    let index = !id as usize;
    let primitives = dynamic_class::PRIMITIVE_DESCRIPTORS;
    if let Some(primitive) = primitives
        .get(index)
        .copied()
        .or_else(|| (index == primitives.len()).then_some(b'V'))
    {
        return Ok(Some(char::from(primitive).to_string()));
    }
    let name = class.payload_field(&mut *caller, dynamic_class::MIRROR_NAME as usize)?;
    Ok(string_units(caller, name)?.map(|name| {
        let name = String::from_utf16_lossy(&name).replace('.', "/");
        if name.starts_with('[') {
            name
        } else {
            format!("L{name};")
        }
    }))
}

type Outcome = (i64, i32, i32, Option<GuestArray>, Option<Rooted<EqRef>>);

#[derive(Clone, Copy, PartialEq)]
enum Invocation {
    Typed,
    Special,
}

fn invoke<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
    id: i32,
    receiver: Option<Rooted<EqRef>>,
    args: Option<GuestArray>,
    chars: GuestArray,
    mode: Invocation,
) -> Result<Outcome> {
    let (class_id, method, class, archive, mirror) = {
        let classes = &state(caller.data_mut()).defined_classes;
        let (class_id, method) = if id < 0 {
            let &(class_id, index) = classes
                .methods
                .get(method_slot(id))
                .and_then(Option::as_ref)
                .context("unknown runtime-defined Java method")?;
            (class_id, Some(index))
        } else {
            (id, None)
        };
        let entry = classes
            .classes
            .get(&class_id)
            .context("unknown runtime-defined Java class")?;
        (
            class_id,
            method,
            Arc::clone(&entry.class),
            entry.archive_key,
            entry.mirror.clone(),
        )
    };
    // A static reflective call can be the last use of the Class and Method
    // objects in the calling Wasm. Keep the declaring class live for access
    // checks and constant resolution until this host invocation returns.
    // The caller's root scope releases it without pinning the loader globally.
    let _active_class = mirror
        .upgrade(&mut *caller)?
        .context("missing declaring class at reflective invocation")?;
    let method = method
        .map(|index| {
            class
                .methods()
                .nth(index)
                .context("missing runtime-defined method")
        })
        .transpose()?;
    if let Some(receiver) = receiver
        && let Some(classify) = array_classes::object_classifier(caller)
    {
        array_classes::record_transfer(
            caller,
            state,
            classify,
            &Val::AnyRef(Some(receiver.to_anyref().into())),
        )?;
    }
    let image_id = if let Some(method) = &method
        && !method.is_static()
        && !method.is_constructor()
        && !method.is_private()
        && let Some(receiver) = &receiver
        && let Some(receiver) = receiver.rooted_struct(&mut *caller)?
        && let Some(actual) = linkage::receiver_id(caller, state, receiver)?
    {
        actual
    } else {
        class_id
    };
    let args = if let Some(method) = &method {
        let Some(mut args) = arguments(caller, args, &method.parameters)? else {
            return Ok((0, 0, dynamic_class::BAD_ARGUMENT, None, None));
        };
        if method.is_constructor() {
            if class.is_enum() {
                return Ok((0, 0, dynamic_class::BAD_ARGUMENT, None, None));
            }
            if class.is_abstract() {
                return Ok((0, 0, dynamic_class::INSTANTIATION, None, None));
            }
        } else if !method.is_static() {
            let Some(receiver) = receiver else {
                return Ok((0, 0, dynamic_class::BAD_ARGUMENT, None, None));
            };
            args.insert(0, Val::AnyRef(Some(receiver.to_anyref().into())));
        }
        args
    } else {
        Vec::new()
    };
    let (image, has_instance_members) = match compiled_image(caller, state, wasi, image_id) {
        Ok(result) => result,
        Err(error) => return unlinked(caller, &chars, error),
    };
    let initialize = image.get_typed_func::<(), ()>(&mut *caller, dynamic_class::INITIALIZER)?;
    if let Err(error) = initialize.call(&mut *caller, ()) {
        return invocation_failure(
            caller,
            image,
            &chars,
            error,
            dynamic_class::INITIALIZATION_EXCEPTION,
        );
    }
    let Some(method) = method else {
        return Ok((0, i32::from(b'V'), 0, None, None));
    };
    // Retain the receiver image for its GC layout, but bypass virtual
    // dispatch when a method handle selects the declaring body.
    let export = if mode == Invocation::Special && !method.is_private() && archive.is_none() {
        dynamic_class::special_export(class_id, method.name, method.descriptor)
    } else if let Some(key) = archive {
        dynamic_class::archive_method_export(&key, method.name, method.descriptor)
    } else if has_instance_members {
        dynamic_class::method_export(class_id, method.name, method.descriptor)
    } else {
        format!("{}{}", method.name, method.descriptor)
    };
    let function = image
        .get_func(&mut *caller, &export)
        .ok_or_else(|| wasmtime::format_err!("invalid generated method export {export}"))?;
    let mut results = [Val::I32(0)];
    let kind = if method.is_constructor() {
        b'L'
    } else {
        method.result.as_bytes()[0]
    };
    if let Err(error) = array_classes::call(
        caller,
        state,
        image,
        function,
        &args,
        &mut results[..usize::from(kind != b'V')],
    ) {
        if error.is::<ThrownException>() {
            let throwable = pending_throwable(caller)?
                .rooted_eqref(&mut *caller)?
                .context("invalid Java throwable reference")?;
            return Ok((0, 0, dynamic_class::BODY_EXCEPTION, None, Some(throwable)));
        }
        return invocation_failure(caller, image, &chars, error, dynamic_class::BODY_EXCEPTION);
    }
    let kind = i32::from(kind);
    let bits = match results[0] {
        Val::I32(value) => i64::from(value),
        Val::I64(value) => value,
        Val::F32(value) => i64::from(value),
        Val::F64(value) => value as i64,
        Val::AnyRef(reference) => {
            let reference = reference
                .map(|value| value.rooted_eqref(&mut *caller))
                .transpose()?
                .flatten();
            return Ok((0, kind, 0, None, reference));
        }
        _ => unreachable!("runtime-defined methods return Java values"),
    };
    Ok((bits, kind, 0, None, None))
}

fn compiled_image<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
    id: i32,
) -> anyhow::Result<(Instance, bool)> {
    let definition = state(caller.data_mut())
        .defined_classes
        .classes
        .get(&id)
        .ok_or_else(|| anyhow::anyhow!("runtime receiver class is missing"))?;
    let class = Arc::clone(&definition.class);
    let image = match definition.image {
        Some(image) => image,
        None => {
            let definitions = &mut state(caller.data_mut()).defined_classes;
            anyhow::ensure!(
                definitions.compiling.insert(id),
                "recursive Wasm compilation of {}",
                class.name()
            );
            let image = instantiate(caller, state, wasi, &class, id);
            let definitions = &mut state(caller.data_mut()).defined_classes;
            definitions.compiling.remove(&id);
            let image = image?;
            definitions
                .classes
                .get_mut(&id)
                .expect("pending runtime-defined class")
                .image = Some(image);
            image
        }
    };
    Ok((image, class.has_instance_members()))
}

fn merge_class_annotations<T>(
    mut caller: Caller<'_, T>,
    class: Object,
    template: GuestArray,
    declared: Option<Func>,
    annotation_type: Option<Func>,
    policy: Option<Func>,
) -> Result<GuestArray> {
    use crate::runtime_cli::archive::GuestRef as Reference;
    let declared = declared
        .context("missing declaration annotation reader")?
        .typed::<Reference, Reference>(&caller)?;
    let annotation_type = annotation_type
        .context("missing annotation type reader")?
        .typed::<Reference, Reference>(&caller)?;
    let policy = policy
        .context("missing annotation policy reader")?
        .typed::<Reference, i32>(&caller)?;

    let mut lineage = vec![class];
    let mut current = class;
    loop {
        let parent =
            current.payload_field(&mut caller, dynamic_class::MIRROR_SUPERCLASS as usize)?;
        let Some(parent) = parent.unwrap_anyref() else {
            break;
        };
        current = parent
            .rooted_struct(&mut caller)?
            .context("invalid superclass mirror")?;
        lineage.push(current);
    }

    // OpenJDK inserts inherited entries first and retains their position when
    // the annotation type is redeclared. Mirrors distinguish defining loaders.
    let mut merged: Vec<(Rooted<EqRef>, Val)> = Vec::new();
    for owner in lineage.into_iter().rev() {
        let row = declared
            .call(&mut caller, Some(owner.to_eqref()))?
            .context("missing class declaration annotations")?;
        let row = row
            .rooted_array(&mut caller)?
            .context("invalid class declaration annotations")?;
        let items = crate::runtime_cli::archive::object::rooted_elems(&row, &mut caller)?;
        for item in items {
            let value = item
                .unwrap_anyref()
                .context("missing declaration annotation")?;
            let value = value
                .rooted_eqref(&mut caller)?
                .context("invalid declaration annotation")?;
            let ty = annotation_type
                .call(&mut caller, Some(value))?
                .context("missing declaration annotation type")?;
            if !Rooted::ref_eq(&caller, &owner, &class)? && policy.call(&mut caller, Some(ty))? == 0
            {
                continue;
            }
            let mut existing = None;
            for (previous_type, previous) in &mut merged {
                if Rooted::ref_eq(&caller, previous_type, &ty)? {
                    existing = Some(previous);
                    break;
                }
            }
            if let Some(existing) = existing {
                *existing = item;
            } else {
                merged.push((ty, item));
            }
        }
    }
    let values = merged.into_iter().map(|(_, item)| item).collect::<Vec<_>>();
    array(&mut caller, &template, &values)
}

fn reflection_image<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
    owner: i32,
    metadata: ReflectionMetadata,
) -> Result<Instance> {
    let definition = state(caller.data_mut())
        .defined_classes
        .classes
        .get_mut(&owner)
        .context("missing reflection metadata owner")?;
    let cached = match definition.reflection_metadata.entry(metadata) {
        Entry::Occupied(mut entry) => {
            let image = entry
                .get_mut()
                .as_mut()
                .context("recursive runtime-defined reflection linkage")?;
            if image.missing.is_empty() {
                return Ok(image.instance);
            }
            entry.get_mut().take()
        }
        Entry::Vacant(entry) => {
            entry.insert(None);
            None
        }
    };
    let class = Arc::clone(&definition.class);
    let entry = dynamic_class::CompileEntry::Metadata(metadata);
    let result: Result<_> = (|| {
        // A previously absent type can become available in the defining loader.
        // Keep the current image while the loader still reports the same misses.
        let attempts = if let Some(image) = cached {
            let Some(attempts) = linkage::retry_missing(caller, state, &image.missing)? else {
                return Ok(image);
            };
            attempts
        } else {
            linkage::ResolutionAttempts::new()
        };
        let (wasm, missing) =
            linkage::compile_reflection(caller, state, &class, owner, entry, attempts)
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
        let instance = instantiate_image(caller, state, wasi, &wasm)
            .map_err(|error| wasmtime::format_err!("{error:#}"))?;
        Ok(ReflectionImage { instance, missing })
    })();
    let cache = &mut state(caller.data_mut())
        .defined_classes
        .classes
        .get_mut(&owner)
        .context("missing reflection metadata owner after linking")?
        .reflection_metadata;
    match result {
        Ok(image) => {
            let instance = image.instance;
            cache.insert(metadata, Some(image));
            Ok(instance)
        }
        Err(error) => {
            cache.remove(&metadata);
            Err(error)
        }
    }
}

// A native image can still resolve prelinked methods, fields and classes.
// Only a cache miss that needs *new* Wasm must fail. Check before calling
// the Java-to-Wasm compiler so its lowering code is unreachable in AOT.
const NO_COMPILER: &str = "runtime compilation is unavailable";

#[inline]
fn require_compiler() -> Result<()> {
    wasmtime::ensure!(cfg!(feature = "compiler"), "{NO_COMPILER}");
    Ok(())
}

fn instantiate<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
    class: &Class,
    id: i32,
) -> anyhow::Result<Instance> {
    anyhow::ensure!(cfg!(feature = "compiler"), "{NO_COMPILER}");
    let wasm = if class.has_instance_members() {
        use dynamic_class::CompileEntry;
        let callbacks = Arc::clone(&state(caller.data_mut()).defined_classes.interface_callbacks);
        // Optional exports must never prevent an otherwise valid class from loading.
        linkage::compile(
            caller,
            state,
            class,
            id,
            CompileEntry::ClassCallbacks(&callbacks),
        )
        .or_else(|_| linkage::compile(caller, state, class, id, CompileEntry::Class))?
    } else {
        class.compile_registered(Some(id))?
    };
    instantiate_image(caller, state, wasi, &wasm)
}

pub(super) fn trace_loader<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    id: i32,
) -> Result<Option<(Option<String>, bool)>> {
    // A trace must not keep a loader alive after its class is unloaded.
    let Ok(loader) = linkage::loader_for(caller, state, id) else {
        return Ok(None);
    };
    let loader = loader.unwrap_rooted_struct(&mut *caller)?;
    let scope = loader
        .payload_field(&mut *caller, dynamic_class::CLASS_LOADER_SCOPE as usize)?
        .unwrap_i32();
    let name = loader.payload_field(&mut *caller, dynamic_class::CLASS_LOADER_NAME as usize)?;
    let name = string_units(caller, name)?.map(|units| String::from_utf16_lossy(&units));
    Ok(Some((name, scope == 0)))
}

// Native images contain exactly one trusted application and its precompiled
// helpers. Late Wasm previously failed the metadata identity check before
// linking. Do not let the unreachable full linker retain every host service.
#[cfg(not(feature = "compiler"))]
fn instantiate_image<T: 'static>(
    _: &mut Caller<'_, T>,
    _: fn(&mut T) -> &mut super::Runtime,
    _: super::WasiAccess<T>,
    _: &[u8],
) -> anyhow::Result<Instance> {
    anyhow::bail!("{NO_COMPILER}")
}

#[cfg(feature = "compiler")]
fn instantiate_image<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut super::Runtime,
    wasi: super::WasiAccess<T>,
    wasm: &[u8],
) -> anyhow::Result<Instance> {
    // Reuse only native code. Link against the current loader and store on every load.
    let engine = caller.engine().clone();
    let cache = state(caller.data_mut()).aot_cache.as_ref();
    let (module, compilation) = super::compile_module(&engine, wasm, cache);
    state(caller.data_mut()).record_compilation(compilation);
    let module = module.map_err(|error| anyhow::anyhow!("{error:#}"))?;
    let mut linker = Linker::new(caller.engine());
    super::link(&mut linker, state, wasi).map_err(|error| anyhow::anyhow!("{error:#}"))?;
    if module.imports().any(|import| import.module() == unjw::wasm::signals::MODULE) {
        crate::runtime_cli::signals::link_core(&mut linker, move |host| &mut state(host).signals)?;
    }
    linkage::bind_module(&mut *caller, state, wasi, &mut linker, &module)?;
    let instance = linker
        .instantiate(&mut *caller, &module)
        .map_err(|error| anyhow::anyhow!("{error:#}"))?;
    let runtime = state(caller.data_mut());
    runtime.record_native_image(&module);
    // The same Java stack can span the application and several images
    // compiled by application class loaders.
    runtime.traces.register(&module, wasm)?;
    Ok(instance)
}

fn unlinked<T>(
    caller: &mut Caller<'_, T>,
    chars: &GuestArray,
    error: impl std::fmt::Display,
) -> Result<Outcome> {
    let detail = char_array(caller, chars, format!("{error:#}").encode_utf16())?;
    Ok((0, 0, dynamic_class::UNLINKED, Some(detail), None))
}

fn invocation_failure<T>(
    caller: &mut Caller<'_, T>,
    image: Instance,
    chars: &GuestArray,
    error: wasmtime::Error,
    status: i32,
) -> Result<Outcome> {
    if !error.is::<ThrownException>() {
        return unlinked(caller, chars, error);
    }
    let value = pending_throwable(caller)?;
    let object = value
        .rooted_struct(&mut *caller)?
        .context("invalid Java throwable")?;
    let detail = object.payload_field(&mut *caller, 2)?;
    let detail = string_units(caller, detail)?
        .map(|text| char_array(&mut *caller, chars, text))
        .transpose()?;
    let classify: TypedFunc<Option<Rooted<EqRef>>, Option<Rooted<EqRef>>> =
        image.get_typed_func(&mut *caller, dynamic_class::THROWABLE_NAME)?;
    let value = value.rooted_eqref(&mut *caller)?;
    let name = classify
        .call(&mut *caller, value)?
        .context("missing throwable class")?;
    let name = name
        .rooted_struct(&mut *caller)?
        .context("invalid throwable class")?
        .payload_field(&mut *caller, 2)?;
    let name = string_units(caller, name)?.map(|name| String::from_utf16_lossy(&name));
    let kind = dynamic_class::EXCEPTION_CLASSES
        .iter()
        .position(|&candidate| name.as_deref() == Some(candidate))
        .unwrap_or(0);
    Ok((0, 0, status + kind as i32, detail, value))
}

fn pending_throwable<T>(caller: &mut Caller<'_, T>) -> Result<Rooted<AnyRef>> {
    let thrown = caller
        .as_context_mut()
        .take_pending_exception()
        .context("missing runtime-defined Java exception")?;
    thrown
        .field(&*caller, 0)?
        .anyref()
        .flatten()
        .context("missing runtime-defined Java throwable")?
        .to_rooted(&mut *caller)
}

pub(super) fn string_units<T>(caller: &mut Caller<'_, T>, value: Val) -> Result<Option<Vec<u16>>> {
    let Some(value) = value.anyref().flatten() else {
        return Ok(None);
    };
    let value = value.rooted_struct(&mut *caller)?.context("invalid Java string")?;
    let value = value.payload_field(&mut *caller, 0)?;
    let value = value
        .anyref()
        .flatten()
        .context("missing Java string contents")?;
    let value = value
        .rooted_array(&mut *caller)?
        .context("invalid Java string contents")?;
    Ok(Some(units(caller, &value)?))
}

fn arguments<T>(
    caller: &mut Caller<'_, T>,
    args: Option<GuestArray>,
    parameters: &[&str],
) -> Result<Option<Vec<Val>>> {
    let args: Vec<_> = match args {
        Some(args) => crate::runtime_cli::archive::object::rooted_elems(&args, &mut *caller)?,
        None => Vec::new(),
    };
    if args.len() != parameters.len() {
        return Ok(None);
    }
    if args.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let unbox = caller
        .get_export(dynamic_class::UNBOX_ARGUMENT)
        .and_then(wasmtime::Extern::into_func)
        .context("missing Java argument unboxer")?
        .typed::<Option<Rooted<EqRef>>, i32>(&*caller)?;
    let mut result = Vec::with_capacity(args.len());
    for (value, &target) in args.into_iter().zip(parameters) {
        if target.len() != 1 {
            result.push(value);
            continue;
        }
        let target = target.as_bytes()[0];
        let Some(value) = value.anyref().flatten() else {
            return Ok(None);
        };
        let reference = value.rooted_eqref(&mut *caller)?;
        let source = unbox.call(&mut *caller, reference)? as u8;
        let Some(value) = value.rooted_struct(&mut *caller)? else {
            return Ok(None);
        };
        if source == 0 {
            return Ok(None);
        }
        let Some(value) = widen(source, target, value.payload_field(&mut *caller, 0)?) else {
            return Ok(None);
        };
        result.push(value);
    }
    Ok(Some(result))
}

fn widen(source: u8, target: u8, value: Val) -> Option<Val> {
    if source == target {
        return Some(value);
    }
    let allowed: &[u8] = match source {
        b'B' => b"SIJFD",
        b'S' | b'C' => b"IJFD",
        b'I' => b"JFD",
        b'J' => b"FD",
        b'F' => b"D",
        _ => b"",
    };
    if !allowed.contains(&target) {
        return None;
    }
    if let Val::F32(value) = value {
        return Some(Val::F64(f64::from(f32::from_bits(value)).to_bits()));
    }
    let integer = match value {
        Val::I32(value) => i64::from(value),
        Val::I64(value) => value,
        _ => unreachable!("primitive integer argument"),
    };
    Some(match target {
        b'S' | b'I' => Val::I32(integer as i32),
        b'J' => Val::I64(integer),
        b'F' => Val::F32((integer as f32).to_bits()),
        b'D' => Val::F64((integer as f64).to_bits()),
        _ => unreachable!("primitive widening target"),
    })
}

// ClassLoader.preDefineClass checks the binary name before the VM
// reads the byte array. A slash is illegal even in a protected package.
fn invalid_name(name: &str) -> Option<(i32, String)> {
    if name.contains('/') || name.starts_with('[') {
        return Some((dynamic_class::WRONG_NAME, format!("IllegalName: {name}")));
    }
    if name.starts_with("java.") {
        let package = name.rsplit_once('.')?.0;
        return Some((
            dynamic_class::PROHIBITED,
            format!("Prohibited package name: {package}"),
        ));
    }
    None
}

fn prepare(
    bytes: Vec<u8>,
    requested: Option<&str>,
    target: JavaVersion,
    preview: bool,
    remap: bool,
    classes: &mut DefinedClasses,
) -> std::result::Result<Class, (i32, String)> {
    let class = Class::read_with_binding(bytes, target, preview, remap, |digest| {
        classes.binding(digest)
    })
    .map_err(|error| {
        let internal = requested.map(|name| name.replace('.', "/"));
        if let Some(version) =
            error.downcast_ref::<unjw::java::binary_archive::UnsupportedVersion>()
        {
            (dynamic_class::VERSION, version.message(internal.as_deref()))
        } else if let Some(format) = error.downcast_ref::<unjw::java::ClassFormatFailure>() {
            (dynamic_class::FORMAT, format.message(internal.as_deref()))
        } else {
            (dynamic_class::FORMAT, error.to_string())
        }
    })?;
    if class.name().starts_with("java/") {
        let package = class
            .name()
            .rsplit_once('/')
            .map_or("java", |(parent, _)| parent);
        return Err((
            dynamic_class::PROHIBITED,
            format!("Prohibited package name: {}", package.replace('/', ".")),
        ));
    }
    if let Some(requested) = requested
        && class.name() != requested.replace('.', "/")
    {
        return Err((
            dynamic_class::WRONG_NAME,
            dynamic_class::wrong_name_message(target, &requested.replace('.', "/"), class.name()),
        ));
    }
    Ok(class)
}
