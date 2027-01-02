//! Class mirrors for runtime-defined Java objects and arrays.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod hierarchy;
mod module_packages;
mod proxies;
mod reflective_methods;
pub(super) use reflective_methods::dispatch_metadata;

use std::{collections::HashMap, hash::DefaultHasher, hash::Hasher, mem};

use unjw::wasm::{
    archive_runtime::{Import, MODULE},
    dynamic_class::{
        CLASS_ID_BASE, LOADER_CALLBACKS, LOCAL_RUNNABLE, MIRROR_ID, MIRROR_KIND, OBJECT_CLASS,
        PLATFORM_LOADER_GLOBAL, PROXY_CLASS_KIND, PROXY_MIRROR_BASE, PROXY_ORIGIN,
        REGISTERED_RECEIVERS, ResourceReceiver, SHARED_MIRROR_BASE, STANDARD_STREAM_DELEGATE,
        SYNTHETIC_PROBE_MODULE, SYNTHETIC_TRANSFERS, SYSTEM_LOADER_GLOBAL, THREAD_CALLBACK,
    },
};
use wasmtime::{
    AnyRef, ArrayRef, ArrayRefPre, AsContext, AsContextMut, Caller, EqRef, Extern, ExternType,
    Func, GlobalType, Instance, Linker, Mutability, OwnedRooted, Result, RootScope, Rooted,
    StoreContextMut, StructRef, ThrownException, Val, ValType, WeakGcRef, error::Context,
};

use super::object::Payload;

struct Entry {
    object: WeakGcRef,
    mirror: OwnedRooted<StructRef>,
    origin: Option<OwnedRooted<StructRef>>,
    loader: Option<(ResourceReceiver, usize)>,
    handle_proxy: Option<(Func, Func)>,
}

#[derive(Default)]
pub(super) struct ClassMirrors {
    entries: HashMap<u64, Vec<Entry>>,
    map_views: HashMap<(u64, bool), Vec<(WeakGcRef, WeakGcRef)>>,
    array_hashes: HashMap<u64, Vec<(WeakGcRef, i32)>>,
    next_array_hash: u32,
    classifiers: HashMap<usize, Func>,
    loader_callbacks: HashMap<usize, LoaderCallbacks>,
    recovered: Vec<(wasmtime::StructType, i32)>,
    interned: HashMap<i32, OwnedRooted<StructRef>>,
    proxies: proxies::ProxyClasses,
    reflective_methods: reflective_methods::Methods,
    hierarchies: hierarchy::Hierarchies,
    module_packages: module_packages::Packages,
    epoch: u64,
    registered_receivers_active: bool,
}

impl ClassMirrors {
    fn refresh<T>(&mut self, caller: &mut Caller<'_, T>) -> Result<()> {
        let epoch = caller.as_context().gc_weak_collection_epoch();
        if epoch == self.epoch {
            return Ok(());
        }
        self.epoch = epoch;
        self.hierarchies.refresh(caller)?;
        self.proxies.refresh(caller)?;
        self.reflective_methods.refresh(caller)?;
        self.module_packages.refresh(caller)?;
        // The copying collector changes ref_hash. Rebuild the index without
        // changing the Java hash assigned before collection.
        for (weak, hash) in mem::take(&mut self.array_hashes).into_values().flatten() {
            let mut scope = RootScope::new(&mut *caller);
            if let Some(array) = weak.upgrade(&mut scope)? {
                self.array_hashes
                    .entry(key(&scope, &array)?)
                    .or_default()
                    .push((weak, hash));
            }
        }
        for ((_, values), bucket) in mem::take(&mut self.map_views) {
            for (owner, view) in bucket {
                let mut scope = RootScope::new(&mut *caller);
                if let Some(map) = owner.upgrade(&mut scope)?
                    && view.upgrade(&mut scope)?.is_some()
                {
                    self.map_views
                        .entry((key(&scope, &map)?, values))
                        .or_default()
                        .push((owner, view));
                }
            }
        }
        let old = mem::take(&mut self.entries);
        for entry in old.into_values().flatten() {
            let mut scope = RootScope::new(&mut *caller);
            if let Some(object) = entry.object.upgrade(&mut scope)? {
                let key = key(&scope, &object)?;
                self.entries.entry(key).or_default().push(entry);
            }
        }
        Ok(())
    }

    fn array_identity_hash<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        array: Rooted<AnyRef>,
    ) -> Result<i32> {
        let bucket = self.array_hashes.entry(key(&*caller, &array)?).or_default();
        for (weak, hash) in bucket.iter() {
            if let Some(candidate) = weak.upgrade(&mut *caller)?
                && Rooted::ref_eq(&*caller, &array, &candidate)?
            {
                return Ok(*hash);
            }
        }
        let weak = WeakGcRef::new(&mut *caller, array)?;
        self.next_array_hash = self.next_array_hash.wrapping_add(0x9e37_79b9);
        let hash = self.next_array_hash as i32 & i32::MAX;
        bucket.push((weak, hash));
        Ok(hash)
    }

    fn register<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        object: Rooted<AnyRef>,
        mirror: Rooted<StructRef>,
        origin: Option<Rooted<StructRef>>,
    ) -> Result<()> {
        if self.lookup(caller, object)?.is_some() {
            return Ok(());
        }
        let hash = key(&*caller, &object)?;
        let object = WeakGcRef::new(&mut *caller, object)?;
        let mirror = mirror.to_owned_rooted(&mut *caller)?;
        let origin = origin
            .map(|origin| origin.to_owned_rooted(&mut *caller))
            .transpose()?;
        self.entries.entry(hash).or_default().push(Entry {
            object,
            mirror,
            origin,
            loader: None,
            handle_proxy: None,
        });
        Ok(())
    }

    fn lookup<T>(
        &self,
        caller: &mut Caller<'_, T>,
        object: Rooted<AnyRef>,
    ) -> Result<Option<Rooted<StructRef>>> {
        Ok(self
            .entry(caller, object)?
            .map(|entry| entry.mirror.to_rooted(caller)))
    }

    fn entry<T>(
        &self,
        caller: &mut Caller<'_, T>,
        object: Rooted<AnyRef>,
    ) -> Result<Option<&Entry>> {
        let hash = key(&*caller, &object)?;
        for entry in self.entries.get(&hash).into_iter().flatten() {
            if let Some(candidate) = entry.object.upgrade(&mut *caller)?
                && Rooted::ref_eq(&*caller, &object, &candidate)?
            {
                return Ok(Some(entry));
            }
        }
        Ok(None)
    }
}

pub(super) fn key(store: impl AsContext, object: &Rooted<AnyRef>) -> Result<u64> {
    let mut hasher = DefaultHasher::new();
    object.ref_hash(store, &mut hasher)?;
    Ok(hasher.finish())
}

pub(super) fn defined_object_class<T>(
    caller: &mut Caller<'_, T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
    object: Rooted<StructRef>,
) -> Result<Option<Rooted<StructRef>>> {
    with_classes(caller, runtime, |classes, caller| {
        classes.lookup(caller, object.to_anyref())
    })
}

struct LoaderCallbacks {
    classifier: Func,
    methods: Vec<Option<Func>>,
}

// The classifier identifies a deployment within this store. Resolve the
// exports once, even if multiple defining loaders share that deployment.
// Weak receiver entries only retain the key, never the Java loader itself.
pub(super) fn register_loader<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
    classifier: Func,
    custom: bool,
) -> Result<()> {
    let image = classifier.to_raw(&mut *caller) as usize;
    let mut has_callbacks = runtime(caller.data_mut())
        .class_mirrors.get_or_insert_default()
        .loader_callbacks
        .contains_key(&image);
    if !has_callbacks {
        let methods: Vec<_> = LOADER_CALLBACKS
            .iter()
            .map(|op| caller.get_export(op.export).and_then(Extern::into_func))
            .collect();
        has_callbacks = methods.iter().any(Option::is_some);
        if has_callbacks {
            runtime(caller.data_mut())
                .class_mirrors.get_or_insert_default()
                .loader_callbacks
                .insert(
                    image,
                    LoaderCallbacks {
                        classifier,
                        methods,
                    },
                );
            // These loaders are shared via globals rather than function
            // arguments. They can differ from the receiver of defineClass.
            for name in [SYSTEM_LOADER_GLOBAL, PLATFORM_LOADER_GLOBAL] {
                let global = runtime(caller.data_mut())
                    .builtin_globals
                    .get(name)
                    .copied();
                if let Some(global) = global
                    && let Some(&shared) = global.get(&mut *caller).unwrap_anyref()
                {
                    let shared = shared.to_rooted(&mut *caller)?;
                    if !Rooted::ref_eq(&*caller, &object, &shared)? {
                        record_transfer(caller, runtime, classifier, &Val::from(shared))?;
                        attach_loader(caller, runtime, shared, ResourceReceiver::Loader, image)?;
                    }
                }
            }
        }
    }
    // A later image may see the loader only through a Class mirror. Preserve
    // custom subtypes even if no loader callbacks are exported.
    if custom || has_callbacks {
        record_transfer(caller, runtime, classifier, &Val::AnyRef(Some(object.into())))?;
    }
    // Lookup.defineClass and defineHiddenClass use the anchor's existing
    // loader, which may be the system or Spring Boot application loader.
    if has_callbacks {
        attach_loader(caller, runtime, object, ResourceReceiver::Loader, image)?;
    }
    Ok(())
}

fn attach_loader<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
    receiver: ResourceReceiver,
    image: usize,
) -> Result<()> {
    with_classes(caller, runtime, |classes, caller| {
        let hash = key(&*caller, &object)?;
        for entry in classes.entries.get_mut(&hash).into_iter().flatten() {
            if let Some(candidate) = entry.object.upgrade(&mut *caller)?
                && Rooted::ref_eq(&*caller, &object, &candidate)?
            {
                entry.loader.get_or_insert((receiver, image));
                break;
            }
        }
        Ok(())
    })
}

pub(super) fn call_loader<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
    slot: usize,
    arguments: &[Val],
    results: &mut [Val],
) -> Result<bool> {
    let target = with_classes(caller, runtime, |classes, caller| {
        Ok(classes.entry(caller, object)?.and_then(|entry| {
            let (receiver, image) = entry.loader?;
            if receiver != LOADER_CALLBACKS[slot].receiver {
                return None;
            }
            let loader = classes.loader_callbacks.get(&image)?;
            Some((image, loader.classifier, loader.methods[slot]?))
        }))
    })?;
    let Some((image, classifier, method)) = target else {
        return Ok(false);
    };
    if let Some(local) = object_classifier(caller)
        && local.to_raw(&mut *caller) as usize == image
    {
        return Ok(false);
    }
    call_classified(
        caller,
        runtime,
        Some(classifier),
        method,
        arguments,
        results,
    )?;
    if let Some(receiver) = LOADER_CALLBACKS[slot].result
        && let Some(&value) = results[0].unwrap_anyref()
    {
        let value = value.to_rooted(&mut *caller)?;
        attach_loader(caller, runtime, value, receiver, image)?;
    }
    Ok(true)
}

pub(super) fn has_synthetic_dispatch<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<StructRef>,
) -> Result<bool> {
    with_classes(caller, runtime, |classes, caller| {
        let Some(entry) = classes.entry(caller, object.to_anyref())? else {
            return Ok(false);
        };
        let origin = entry
            .origin
            .as_ref()
            .unwrap_or(&entry.mirror)
            .to_rooted(&mut *caller);
        classes.hierarchies.has_synthetic_methods(caller, origin)
    })
}

pub(super) fn proxy_interfaces<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    class: Rooted<StructRef>,
) -> Result<Vec<Val>> {
    with_classes(caller, runtime, |classes, caller| {
        classes.hierarchies.proxy_interfaces(caller, class)
    })
}

pub(super) fn runtime_proxy_image<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    loader: Option<Rooted<AnyRef>>,
    interfaces: &[Rooted<AnyRef>],
    site: Option<Rooted<AnyRef>>,
) -> Result<Option<(Instance, Func)>> {
    with_classes(caller, runtime, |classes, caller| {
        classes.proxies.runtime_image(caller, loader, interfaces, site)
    })
}

pub(super) fn remember_runtime_proxy<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    mirror: Rooted<StructRef>,
    image: (Instance, Func),
    site: Option<Rooted<AnyRef>>,
) -> Result<(Instance, Func)> {
    let id = mirror
        .payload_field(&mut *caller, MIRROR_ID as usize)?
        .unwrap_i32();
    with_classes(caller, runtime, |classes, caller| {
        let site = site
            .map(|v| wasmtime::WeakGcRef::new(&mut *caller, v))
            .transpose()?;
        classes.proxies.remember_runtime_image(id, image, site)
    })
}

pub(super) fn runtime_proxy_ordinal<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
) -> Result<usize> {
    with_classes(caller, runtime, |classes, _| {
        classes.proxies.runtime_ordinal()
    })
}

type Runtime<T> = fn(&mut T) -> &mut super::Runtime;

pub(super) fn register_hierarchy<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    mirror: Rooted<StructRef>,
    parents: Vec<WeakGcRef>,
    flags: i32,
) -> Result<()> {
    with_classes(caller, runtime, |classes, caller| {
        classes
            .hierarchies
            .register(caller, mirror, parents, flags & 1 != 0, flags & 2 != 0)
    })
}

pub(super) enum DispatchReceiver {
    Builtin(String),
    Application(Rooted<StructRef>),
}

// Resolve the receiver once. In particular, never identify a loaded class
// by its binary name alone when dispatching across application images.
pub(super) fn dispatch_receiver<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
) -> Result<Option<DispatchReceiver>> {
    with_classes(caller, runtime, |classes, caller| {
        let Some(mirror) = classes.lookup(caller, object)? else {
            return Ok(None);
        };
        Ok(Some(match classes.hierarchies.portable_builtin(caller, mirror)? {
            Some(name) => DispatchReceiver::Builtin(name.replace('.', "/")),
            None => DispatchReceiver::Application(mirror),
        }))
    })
}

pub(super) fn portable_builtin_receiver<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
    target: &str,
) -> Result<bool> {
    with_classes(caller, runtime, |classes, caller| {
        let Some(actual) = classes.lookup(caller, object)? else {
            return Ok(false);
        };
        classes
            .hierarchies
            .portable_builtin_assignable(caller, actual, target)
    })
}

pub(super) enum VirtualReceiver {
    Unknown,
    Builtin,
    Application(Rooted<StructRef>),
}

pub(super) fn virtual_receiver<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    object: Rooted<AnyRef>,
    target: &str,
) -> Result<VirtualReceiver> {
    with_classes(caller, runtime, |classes, caller| {
        let Some(actual) = classes.lookup(caller, object)? else {
            return Ok(VirtualReceiver::Unknown);
        };
        if !classes
            .hierarchies
            .builtin_assignable(caller, actual, target)?
        {
            return Ok(VirtualReceiver::Unknown);
        }
        if classes
            .hierarchies
            .portable_builtin(caller, actual)?
            .is_some()
        {
            Ok(VirtualReceiver::Builtin)
        } else {
            Ok(VirtualReceiver::Application(actual))
        }
    })
}

fn classify_object<T>(
    caller: &mut Caller<'_, T>,
    classify: Func,
    value: Rooted<AnyRef>,
) -> Result<Rooted<StructRef>> {
    let mut result = [Val::AnyRef(None)];
    classify
        .call(&mut *caller, &[Val::AnyRef(Some(value.into()))], &mut result)
        .context("resolving a transferred object's Java class")?;
    result[0]
        .unwrap_anyref()
        .context("missing transferred object's class mirror")?
        .rooted_struct(&mut *caller)?
        .context("invalid transferred object's class mirror")
}

// Each image tests only the concrete types it can allocate. A value returned
// through an erased container (e.g. Map.Entry.getValue) can therefore match
// only a superclass in that image. Nominal WasmGC structs have one supertype
// per Java superclass. Never cache an inexact superclass as the object's class.
fn classify_transfer<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    classify: Func,
    value: Rooted<AnyRef>,
) -> Result<Rooted<StructRef>> {
    let local = classify_object(caller, classify, value)?;
    let id = local
        .payload_field(&mut *caller, MIRROR_ID as usize)?
        .unwrap_i32();
    if !(SHARED_MIRROR_BASE..CLASS_ID_BASE).contains(&id) {
        return Ok(local);
    }
    // Func references and their identity keys are local to this store.
    let key = classify.to_raw(&mut *caller) as usize;
    runtime(caller.data_mut())
        .class_mirrors.get_or_insert_default()
        .classifiers
        .entry(key)
        .or_insert(classify);
    let Some(object) = value.rooted_struct(&mut *caller)? else {
        return Ok(local);
    };
    let ty = object.ty(&*caller)?;
    let depth = std::iter::successors(ty.supertype(), |parent| parent.supertype()).count();
    if hierarchy::matches_depth(caller, local, depth)? {
        return Ok(local);
    }
    let classes = runtime(caller.data_mut()).class_mirrors.get_or_insert_default();
    if let Some((_, id)) = classes
        .recovered
        .iter()
        .find(|(known, _)| wasmtime::StructType::eq(known, &ty))
        && let Some(mirror) = classes.interned.get(id).cloned()
    {
        return Ok(mirror.to_rooted(caller));
    }
    let others: Vec<_> = classes
        .classifiers
        .iter()
        .filter_map(|(&other, &function)| (other != key).then_some(function))
        .collect();
    for other in others {
        let mirror = classify_object(caller, other, value)?;
        if hierarchy::matches_depth(caller, mirror, depth)? {
            let id = mirror
                .payload_field(&mut *caller, MIRROR_ID as usize)?
                .unwrap_i32();
            if (SHARED_MIRROR_BASE..CLASS_ID_BASE).contains(&id) {
                runtime(caller.data_mut())
                    .class_mirrors.get_or_insert_default()
                    .recovered
                    .push((ty, id));
            }
            return Ok(mirror);
        }
    }
    Ok(local)
}

pub(super) fn record_transfer<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    classify: Func,
    value: &Val,
) -> Result<()> {
    let mut reference = value
        .anyref()
        .flatten()
        .map(|r| r.to_rooted(&mut *caller))
        .transpose()?;
    while let Some(value) = reference {
        if with_classes(caller, runtime, |classes, caller| {
            classes.lookup(caller, value)
        })?
        .is_some()
        {
            break;
        }
        let mirror = classify_transfer(caller, runtime, classify, value)?;
        let id = mirror
            .payload_field(&mut *caller, MIRROR_ID as usize)?
            .unwrap_i32();
        let origin = if (PROXY_MIRROR_BASE..SHARED_MIRROR_BASE).contains(&id) {
            let proxy = value
                .rooted_struct(&mut *caller)?
                .context("invalid transferred proxy")?;
            let origin = proxy.payload_field(&mut *caller, PROXY_ORIGIN as usize)?;
            Some(
                origin
                    .anyref()
                    .flatten()
                    .context("missing proxy dispatch origin")?
                    .rooted_struct(&mut *caller)?
                    .context("invalid proxy dispatch origin")?,
            )
        } else {
            None
        };
        let synthetic = with_classes(caller, runtime, |classes, caller| {
            classes.register(caller, value, mirror, origin)?;
            classes
                .hierarchies
                .has_synthetic_methods(caller, origin.unwrap_or(mirror))
        })?;
        if !synthetic {
            break;
        }
        enable_synthetic_dispatch(caller, runtime)?;
        let kind = mirror
            .payload_field(&mut *caller, MIRROR_KIND as usize)?
            .unwrap_i32();
        if kind & PROXY_CLASS_KIND == 0 {
            break;
        }
        // The receiving image can retrieve the handler through the Proxy API.
        // Record its origin while the source image can still classify it.
        let proxy = value
            .rooted_struct(&mut *caller)?
            .context("invalid transferred proxy")?;
        let handler = proxy.payload_field(&mut *caller, 0)?;
        reference = handler
            .anyref()
            .flatten()
            .map(|r| r.to_rooted(&mut *caller))
            .transpose()?;
    }
    Ok(())
}

fn enable_synthetic_dispatch<T>(caller: &mut Caller<'_, T>, runtime: Runtime<T>) -> Result<()> {
    let global = super::builtin_global(
        caller.as_context_mut(),
        runtime,
        SYNTHETIC_TRANSFERS,
        GlobalType::new(ValType::I32, Mutability::Var),
    )?;
    global.set(&mut *caller, Val::I32(1))
}

fn enable_registered_receivers<T>(caller: &mut Caller<'_, T>, runtime: Runtime<T>) -> Result<()> {
    let global = super::builtin_global(
        caller.as_context_mut(),
        runtime,
        REGISTERED_RECEIVERS,
        GlobalType::new(ValType::I32, Mutability::Var),
    )?;
    global.set(&mut *caller, Val::I32(1))
}

pub(super) fn object_classifier<T>(caller: &mut Caller<'_, T>) -> Option<Func> {
    caller.get_export(OBJECT_CLASS).and_then(Extern::into_func)
}

pub(super) fn call<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    destination: Instance,
    function: Func,
    arguments: &[Val],
    results: &mut [Val],
) -> Result<()> {
    let classify = destination.get_func(&mut *caller, OBJECT_CLASS);
    call_classified(caller, runtime, classify, function, arguments, results)
}

pub(super) fn call_registered_proxy<T>(
    caller: &mut Caller<'_, T>, runtime: Runtime<T>, receiver: Rooted<AnyRef>,
    arguments: &[Val], results: &mut [Val],
) -> Result<bool> {
    let callback = with_classes(caller, runtime, |classes, caller| {
        Ok(classes.entry(caller, receiver)?.and_then(|e| e.handle_proxy))
    })?;
    let Some((entry, classifier)) = callback else {
        return Ok(false);
    };
    call_classified(caller, runtime, Some(classifier), entry, arguments, results)?;
    Ok(true)
}

// Reentering Wasm through Func::call starts a fresh Wasmtime stack chain.
// A blocking callback cannot suspend across this Rust frame. Mark it so
// the guest can service the same runnable queue until its wait completes.
fn call_guest<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    function: Func,
    arguments: &[Val],
    results: &mut [Val],
) -> Result<()> {
    if let Some(&flag) = runtime(caller.data_mut())
        .builtin_globals
        .get(THREAD_CALLBACK)
    {
        let previous = flag.get(&mut *caller);
        flag.set(&mut *caller, Val::I32(1))?;
        let outcome = function.call(&mut *caller, arguments, results);
        let rooted = if outcome.is_ok() {
            Val::ensure_all_rooted(&mut *caller, results)
        } else {
            Ok(())
        };
        flag.set(&mut *caller, previous)?;
        outcome?;
        rooted
    } else {
        function.call(&mut *caller, arguments, results)?;
        Val::ensure_all_rooted(&mut *caller, results)
    }
}

fn call_classified<T>(
    caller: &mut Caller<'_, T>,
    runtime: Runtime<T>,
    destination: Option<Func>,
    function: Func,
    arguments: &[Val],
    results: &mut [Val],
) -> Result<()> {
    // Only images with cross-image class support export a classifier.
    let Some(classify) = object_classifier(caller) else {
        return call_guest(caller, runtime, function, arguments, results);
    };
    // Synthetic dispatch can call back into the very same Wasm instance.
    // Its arguments and results still belong to this image. Registering a
    // local Class mirror as transferred routes later reflection queries
    // through a separate built-in image without its declaration tables.
    if let Some(target) = destination
        && classify.to_raw(&mut *caller) == target.to_raw(&mut *caller)
    {
        return call_guest(caller, runtime, function, arguments, results);
    }
    for value in arguments {
        record_transfer(caller, runtime, classify, value)?;
    }
    if let Err(error) = call_guest(caller, runtime, function, arguments, results) {
        if let Some(classify) = destination
            && error.is::<ThrownException>()
        {
            let exception = caller
                .as_context_mut()
                .take_pending_exception()
                .context("missing exception from a Java call")?;
            if let Ok(mut value) = exception.field(&*caller, 0) {
                value.ensure_rooted(&mut *caller)?;
                record_transfer(caller, runtime, classify, &value)?;
            }
            return caller.as_context_mut().throw(exception);
        }
        return Err(error);
    }
    if let Some(classify) = destination {
        for value in results {
            record_transfer(caller, runtime, classify, value)?;
        }
    }
    Ok(())
}

pub(super) fn bind_synthetic_calls<'m, T: 'static>(
    mut store: StoreContextMut<'_, T>,
    runtime: Runtime<T>,
    linker: &mut Linker<T>,
    imports: impl Iterator<Item = wasmtime::ImportType<'m>>,
) -> Result<()> {
    for import in imports {
        if linker.try_get_by_import(&mut store, &import)?.is_some() {
            continue;
        }
        let ExternType::Func(ty) = import.ty() else {
            return Err(wasmtime::format_err!("invalid synthetic dispatch import"));
        };
        let key = import.name().to_owned();
        let probe = import.module() == SYNTHETIC_PROBE_MODULE;
        let function = Func::new(&mut store, ty, move |mut caller, args, results| {
            let method = if let Some(&object) = args[0].unwrap_anyref() {
                let object = object.to_rooted(&mut caller)?;
                with_classes(&mut caller, runtime, |classes, caller| {
                    let Some(entry) = classes.entry(caller, object)? else {
                        return Ok(None);
                    };
                    let mirror = entry
                        .origin
                        .as_ref()
                        .unwrap_or(&entry.mirror)
                        .to_rooted(&mut *caller);
                    classes.hierarchies.synthetic_method(caller, mirror, &key)
                })?
            } else {
                None
            };
            if probe {
                let status = if key == "run()V"
                    && let Some(target) = &method
                    && let Some(local) = object_classifier(&mut caller)
                    && local.to_raw(&mut caller) == target.classifier.to_raw(&mut caller)
                {
                    LOCAL_RUNNABLE
                } else {
                    i32::from(method.is_some())
                };
                results[0] = Val::I32(status);
                Ok(())
            } else {
                let method = method.context("missing synthetic dispatch target")?;
                call_classified(
                    &mut caller,
                    runtime,
                    Some(method.classifier),
                    method.function,
                    args,
                    results,
                )
            }
        });
        linker.define(&store, import.module(), import.name(), function)?;
    }
    Ok(())
}

pub(super) fn link_reflection<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    reflective_methods::link(linker, runtime)?;
    linker.func_wrap(
        MODULE,
        Import::RegisterReflectionObject.name(),
        move |mut caller: Caller<'_, T>, object: Rooted<StructRef>, mirror: Rooted<StructRef>| {
            let synthetic = with_classes(&mut caller, runtime, |classes, caller| {
                classes.register(caller, object.to_anyref(), mirror, None)?;
                classes.hierarchies.has_synthetic_methods(caller, mirror)
            })?;
            if synthetic {
                enable_synthetic_dispatch(&mut caller, runtime)?;
            }
            Ok(object)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterSyntheticMethod.name(),
        move |mut caller: Caller<'_, T>,
              mirror: Rooted<StructRef>,
              label: Option<Rooted<EqRef>>,
              function: Option<Func>| {
            let label = super::dynamic_classes::string_units(
                &mut caller,
                Val::AnyRef(label.map(|value| value.to_anyref()).map(Into::into)),
            )?
            .context("missing synthetic method name")?;
            let label = String::from_utf16(&label).context("invalid synthetic method name")?;
            let method = hierarchy::SyntheticMethod {
                function: function.context("missing synthetic method body")?,
                classifier: object_classifier(&mut caller)
                    .context("missing synthetic receiver classifier")?,
            };
            with_classes(&mut caller, runtime, |classes, caller| {
                classes
                    .hierarchies
                    .register_synthetic_method(caller, mirror, label, method)
            })
        },
    )?;
    Ok(())
}

pub(super) fn link_packages<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    module_packages::link(linker, runtime)?;
    Ok(())
}

pub(super) fn link_proxies<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    // Use the existing weak object identity table. Different proxies can
    // share a handler class and still belong to different Wasm images.
    linker.func_wrap(
        MODULE,
        Import::RegisterHandleProxy.name(),
        move |mut caller: Caller<'_, T>, object: Rooted<StructRef>, mirror: Rooted<StructRef>,
              entry: Option<Func>, classifier: Option<Func>| {
            let callback = (entry.context("missing proxy entry")?, classifier.context("missing proxy classifier")?);
            with_classes(&mut caller, runtime, |classes, caller| {
                let object = object.to_anyref();
                classes.register(caller, object, mirror, None)?;
                let hash = key(&*caller, &object)?;
                for entry in classes.entries.get_mut(&hash).into_iter().flatten() {
                    if let Some(candidate) = entry.object.upgrade(&mut *caller)?
                        && Rooted::ref_eq(&*caller, &object, &candidate)?
                    {
                        entry.handle_proxy.get_or_insert(callback);
                        return Ok(());
                    }
                }
                wasmtime::bail!("missing handle proxy registration")
            })
        },
    )?;
    for (import, specialized) in [(Import::InternProxyClass, false), (Import::InternLambdaProxyClass, true)] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  class: Rooted<StructRef>,
                  loader: Option<Rooted<EqRef>>,
                  local: i32| {
                with_classes(&mut caller, runtime, |classes, caller| {
                    let values = classes.hierarchies.proxy_interfaces(caller, class)?;
                    let interfaces = values
                        .iter()
                        .map(|value| {
                            value
                                .unwrap_anyref()
                                .context("missing proxy interface")?
                                .to_rooted(&mut *caller)
                        })
                        .collect::<Result<Vec<_>>>()?;
                    classes.proxies.intern(
                        caller,
                        class,
                        loader.map(|loader| loader.to_anyref()),
                        &interfaces,
                        local,
                        specialized,
                    )
                })
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::RegisterProxyExecutables.name(),
        move |mut caller: Caller<'_, T>,
              class: Rooted<StructRef>,
              methods: Option<Func>,
              constructors: Option<Func>| {
            let id = class
                .payload_field(&mut caller, MIRROR_ID as usize)?
                .unwrap_i32();
            let methods = methods.context("missing proxy method declarations")?;
            let constructors = constructors.context("missing proxy constructor declarations")?;
            with_classes(&mut caller, runtime, |classes, _| {
                classes
                    .proxies
                    .register_executables(id, methods, constructors);
                Ok(())
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterProxyFields.name(),
        move |mut caller: Caller<'_, T>, class: Rooted<StructRef>, fields: Option<Func>| {
            let id = class
                .payload_field(&mut caller, MIRROR_ID as usize)?
                .unwrap_i32();
            let fields = fields.context("missing proxy field declarations")?;
            with_classes(&mut caller, runtime, |classes, _| {
                classes.proxies.register_fields(id, fields);
                Ok(())
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadProxyExecutables.name(),
        move |mut caller: Caller<'_, T>,
              class: Rooted<StructRef>,
              kind: i32,
              public: i32| {
            let id = class
                .payload_field(&mut caller, MIRROR_ID as usize)?
                .unwrap_i32();
            let read = with_classes(&mut caller, runtime, |classes, _| {
                Ok(classes.proxies.declarations(id, kind))
            })?;
            match read {
                Some(read) => {
                    let result = read
                        .typed::<i32, Option<Rooted<EqRef>>>(&caller)?
                        .call(&mut caller, public)?
                        .context("missing proxy declarations array")?;
                    Ok(Some(
                        result
                            .rooted_array(&mut caller)?
                            .context("invalid proxy declarations array")?,
                    ))
                }
                None => Ok(None),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadProxyInterfaces.name(),
        move |mut caller: Caller<'_, T>, class: Rooted<StructRef>, template: Rooted<ArrayRef>| {
            let values = with_classes(&mut caller, runtime, |classes, caller| {
                classes.hierarchies.proxy_interfaces(caller, class)
            })?;
            let ty = template.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_fixed(&mut caller, &array, &values)
        },
    )?;
    Ok(())
}

pub(super) fn link_classes<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::PublishSharedObject.name(),
        move |mut caller: Caller<'_, T>, object: Option<Rooted<EqRef>>| {
            let Some(object) = object else {
                return Ok(());
            };
            let classify =
                object_classifier(&mut caller).context("missing shared object classifier")?;
            record_transfer(
                &mut caller,
                runtime,
                classify,
                &Val::AnyRef(Some(object.to_anyref().into())),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterArrayClass.name(),
        move |mut caller: Caller<'_, T>,
              array: Rooted<ArrayRef>,
              mirror: Rooted<StructRef>|
              -> Result<()> {
            with_classes(&mut caller, runtime, |classes, caller| {
                classes.register(caller, array.to_anyref(), mirror, None)
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ArrayIdentityHash.name(),
        move |mut caller: Caller<'_, T>, array: Rooted<ArrayRef>| {
            with_classes(&mut caller, runtime, |classes, caller| {
                classes.array_identity_hash(caller, array.to_anyref())
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadArrayClass.name(),
        move |mut caller: Caller<'_, T>, array: Rooted<ArrayRef>| {
            with_classes(&mut caller, runtime, |classes, caller| {
                classes
                    .lookup(caller, array.to_anyref())?
                    .context("missing runtime-defined array class")
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadTransferredObjectClass.name(),
        move |mut caller: Caller<'_, T>, object: Option<Rooted<EqRef>>| {
            let Some(object) = object else {
                return Ok(None);
            };
            with_classes(&mut caller, runtime, |classes, caller| {
                classes.lookup(caller, object.to_anyref())
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterClassHierarchy.name(),
        move |mut caller: Caller<'_, T>,
              class: Rooted<StructRef>,
              interfaces: Rooted<ArrayRef>,
              flags: i32| {
            let interfaces = super::object::rooted_elems(&interfaces, &mut caller)?;
            let mut parents = Vec::with_capacity(interfaces.len());
            for interface in interfaces {
                let interface = interface
                    .unwrap_anyref()
                    .context("missing class interface")?
                    .to_rooted(&mut caller)?;
                parents.push(WeakGcRef::new(&mut caller, interface)?);
            }
            register_hierarchy(&mut caller, runtime, class, parents, flags)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadLocalProxyIndex.name(),
        move |mut caller: Caller<'_, T>, id: i32| {
            with_classes(&mut caller, runtime, |classes, caller| {
                Ok(classes.proxies.local_index(caller, id))
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisteredClassAssignable.name(),
        move |mut caller: Caller<'_, T>, actual: Rooted<StructRef>, target: Rooted<StructRef>| {
            with_classes(&mut caller, runtime, |classes, caller| {
                classes.hierarchies.assignable(caller, actual, target)
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::TransferredObjectAssignable.name(),
        move |mut caller: Caller<'_, T>,
              object: Option<Rooted<EqRef>>,
              target: Rooted<StructRef>| {
            let Some(object) = object else {
                return Ok(0);
            };
            with_classes(&mut caller, runtime, |classes, caller| {
                let Some(actual) = classes.lookup(caller, object.to_anyref())? else {
                    return Ok(-1);
                };
                classes.hierarchies.assignable(caller, actual, target)
            })
        },
    )?;
    for (import, bounds) in [
        (Import::InternPrimitiveClass, -9..0),
        (
            Import::InternBuiltinClass,
            SHARED_MIRROR_BASE..CLASS_ID_BASE,
        ),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>, mirror: Rooted<StructRef>| {
                let id = mirror
                    .payload_field(&mut caller, MIRROR_ID as usize)?
                    .i32()
                    .filter(|id| bounds.contains(id))
                    .context("invalid shared class mirror identifier")?;
                with_classes(&mut caller, runtime, |classes, caller| {
                    if let Some(existing) = classes.interned.get(&id) {
                        return Ok(existing.to_rooted(caller));
                    }
                    classes.interned.insert(id, mirror.to_owned_rooted(caller)?);
                    Ok(mirror)
                })
            },
        )?;
    }
    Ok(())
}

pub(super) fn link_views<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::PublishStandardStream.name(),
        move |mut caller: Caller<'_, T>, mut stream: Option<Rooted<EqRef>>| {
            if stream.is_none() {
                return Ok(());
            }
            let classify = object_classifier(&mut caller).context("missing stream classifier")?;
            let delegate = caller
                .get_export(STANDARD_STREAM_DELEGATE)
                .and_then(Extern::into_func)
                .context("missing standard stream delegate lookup")?
                .typed::<Option<Rooted<EqRef>>, Option<Rooted<EqRef>>>(&caller)?;
            let mut seen = Vec::new();
            while let Some(current) = stream {
                for parent in &seen {
                    if Rooted::ref_eq(&caller, &current, parent)? {
                        return Ok(());
                    }
                }
                record_transfer(
                    &mut caller,
                    runtime,
                    classify,
                    &Val::AnyRef(Some(current.to_anyref().into())),
                )?;
                seen.push(current);
                stream = delegate.call(&mut caller, Some(current))?;
            }
            Ok(())
        },
    )?;
    // Built-in AbstractMap subclasses have independent Wasm layouts. Intern the
    // generic views by owner identity without rooting the owner/view cycle.
    linker.func_wrap(
        MODULE,
        Import::AbstractMapView.name(),
        move |mut caller: Caller<'_, T>,
              map: Rooted<StructRef>,
              values: i32,
              new: Option<Rooted<StructRef>>|
              -> Result<Option<Rooted<StructRef>>> {
            with_classes(&mut caller, runtime, |classes, caller| {
                let map = map.to_anyref();
                let bucket = classes
                    .map_views
                    .entry((key(&*caller, &map)?, values != 0))
                    .or_default();
                for (owner, view) in bucket.iter() {
                    if let Some(candidate) = owner.upgrade(&mut *caller)?
                        && Rooted::ref_eq(&*caller, &map, &candidate)?
                        && let Some(value) = view.upgrade(&mut *caller)?
                    {
                        return value.rooted_struct(&mut *caller);
                    }
                }
                if let Some(view) = new {
                    bucket.push((
                        WeakGcRef::new(&mut *caller, map)?,
                        WeakGcRef::new(&mut *caller, view.to_anyref())?,
                    ));
                }
                Ok(new)
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::RegisterDefinedObjectClass.name(),
        move |mut caller: Caller<'_, T>, object: Rooted<StructRef>, id: i32| {
            let mirror = runtime(caller.data_mut()).defined_classes.mirror(id)?;
            let mirror = mirror
                .upgrade(&mut caller)?
                .context("missing defining class mirror")?;
            let mirror = mirror
                .rooted_struct(&mut caller)?
                .context("invalid defining class mirror")?;
            with_classes(&mut caller, runtime, |classes, caller| {
                classes.register(caller, object.to_anyref(), mirror, None)
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadDefinedObjectClass.name(),
        move |mut caller: Caller<'_, T>, object: Rooted<StructRef>| {
            defined_object_class(&mut caller, runtime, object)
        },
    )?;
    Ok(())
}

fn with_classes<T, R>(
    caller: &mut Caller<'_, T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
    operation: impl FnOnce(&mut ClassMirrors, &mut Caller<'_, T>) -> Result<R>,
) -> Result<R> {
    // Callbacks can re-enter this helper. Leave an empty slot and build a
    // fresh table only on re-entry, avoiding many empty maps per lookup.
    let mut classes = runtime(caller.data_mut()).class_mirrors.take().unwrap_or_default();
    let result = classes
        .refresh(caller)
        .and_then(|()| operation(&mut classes, caller));
    let activate = !classes.entries.is_empty() && !classes.registered_receivers_active;
    if activate {
        classes.registered_receivers_active = true;
    }
    runtime(caller.data_mut()).class_mirrors = Some(classes);
    if activate {
        enable_registered_receivers(caller, runtime)?;
    }
    result
}
