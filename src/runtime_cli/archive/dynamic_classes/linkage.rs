//! Class identities and static storage shared by runtime-compiled Wasm modules.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use unjw::wasm::dynamic_class::{
    self, BuiltinAbi, Class, ClassBindings, CompileEntry, LinkedClass, TypeIdentity,
};
use wasmtime::{
    AnyRef, ArrayRef, ArrayRefPre, ArrayType, AsContextMut, Caller, ExnRef, Extern, ExternType,
    Func, Global, GlobalType, Linker, Module, Mutability, OwnedRooted, Result, RootScope, Rooted,
    StoreContextMut, Tag, ThrownException, Val, ValType, error::Context,
};

use super::{
    super::{Runtime, WasiAccess, array_classes},
    DefinedClasses, GuestArray, Object, Payload, builtin_dispatch, compiled_image, linked_archive,
    pending_throwable,
    preparation::Failure,
};

pub(super) fn receiver_id<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    object: Object,
) -> Result<Option<i32>> {
    array_classes::defined_object_class(caller, state, object)?
        .map(|mirror| linkage_id(caller, state, mirror))
        .transpose()
        .map(Option::flatten)
}

pub(super) fn linkage_id<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    mirror: Object,
) -> Result<Option<i32>> {
    let local = mirror
        .payload_field(&mut *caller, dynamic_class::MIRROR_ID as usize)?
        .unwrap_i32();
    if (dynamic_class::CLASS_ID_BASE..i32::MAX).contains(&local) {
        return Ok(Some(local));
    }
    linked_archive::mirror_id(caller, state, mirror, local)
}

pub(super) fn inherits(classes: &DefinedClasses, actual: i32, declaration: i32) -> bool {
    let mut pending = vec![actual];
    let mut visited = HashSet::new();
    while let Some(id) = pending.pop() {
        if id == declaration {
            return true;
        }
        if visited.insert(id)
            && let Some(class) = classes.classes.get(&id)
        {
            pending.extend(&class.dependencies);
        }
    }
    false
}

pub(super) fn bind_virtual_calls<'m, T: 'static>(
    mut caller: StoreContextMut<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    linker: &mut Linker<T>,
    imports: impl Iterator<Item = wasmtime::ImportType<'m>>,
) -> Result<()> {
    for import in imports {
        if linker.try_get_by_import(&mut caller, &import)?.is_some() {
            continue;
        }
        let ExternType::Func(ty) = import.ty() else {
            return Err(wasmtime::format_err!("invalid class dispatch import"));
        };
        let name = import.name().to_owned();
        let body = Func::new(&mut caller, ty, move |mut caller, args, results| {
            let receiver = args[0]
                .unwrap_anyref()
                .context("missing virtual receiver")?
                .rooted_struct(&mut caller)?
                .context("invalid virtual receiver")?;
            let id = receiver_id(&mut caller, state, receiver)?
                .context("unknown virtual receiver class")?;
            let (image, _) = compiled_image(&mut caller, state, wasi, id)
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
            let method = image
                .get_func(&mut caller, &name)
                .context("missing resolved virtual method")?;
            super::array_classes::call(&mut caller, state, image, method, args, results)
        });
        linker.define(&caller, import.module(), import.name(), body)?;
    }
    Ok(())
}

pub(super) fn compile<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    root: &Class,
    id: i32,
    entry: CompileEntry<'_>,
) -> anyhow::Result<Vec<u8>> {
    compile_reflection(caller, state, root, id, entry, ResolutionAttempts::new())
        .map(|(wasm, _)| wasm)
}

type SymbolicClass = (i32, String);
pub(super) type ResolutionAttempts = HashMap<SymbolicClass, Resolution>;

pub(super) fn compile_reflection<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    root: &Class,
    id: i32,
    entry: CompileEntry<'_>,
    mut retried: ResolutionAttempts,
) -> anyhow::Result<(Vec<u8>, Vec<SymbolicClass>)> {
    anyhow::ensure!(cfg!(feature = "compiler"), "{}", super::NO_COMPILER);
    let mut attempts = HashSet::new();
    let mut dependencies: Vec<_> = match entry {
        CompileEntry::Invocation(call) => std::iter::once(call.symbolic)
            .chain(call.actual)
            .filter(|&dependency| dependency != id)
            .collect(),
        CompileEntry::Proxy(proxy) | CompileEntry::CheckedProxy(proxy) => proxy
            .interfaces
            .iter()
            .filter_map(|interface| match interface {
                dynamic_class::ProxyInterface::Linked(dependency) if *dependency != id => {
                    Some(*dependency)
                }
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut dispatch = HashSet::new();
    let mut bindings = ClassBindings::new();
    let mut failures = HashMap::<i32, HashSet<String>>::new();
    let mut missing = Vec::new();
    let builtin_abi = state(caller.data_mut()).defined_classes.classes[&id]
        .resolver
        .as_ref()
        .map_or(BuiltinAbi::Legacy, |resolver| resolver.builtin_abi);
    loop {
        let classes = hierarchy(caller, state, id, &dependencies)
            .map_err(|error| anyhow::anyhow!("{error:#}"))?;
        if dispatch.is_empty() {
            dispatch.extend(classes.iter().map(|entry| entry.identity.id));
        }
        let input: Vec<_> = classes
            .iter()
            .map(|entry| LinkedClass {
                class: &entry.class,
                identity: entry.identity,
                dispatch: dispatch.contains(&entry.identity.id),
                supertypes: &entry.supertypes,
            })
            .collect();
        let (compiled, unresolved) =
            root.compile_linked_entry(id, &input, &bindings, &failures, builtin_abi, entry);
        let mut changed = false;
        for (owner, name) in unresolved {
            let key = (owner, name.clone());
            if !attempts.insert(key.clone()) {
                continue;
            }
            let resolved = match retried.remove(&key) {
                Some(resolved) => resolved,
                None => resolve(caller, state, owner, &name)
                    .map_err(|error| anyhow::anyhow!("{error:#}"))?,
            };
            match resolved {
                Resolution::Linked(resolved) => {
                    bindings
                        .entry(owner)
                        .or_default()
                        .insert(name, Some(resolved));
                    if !classes.iter().any(|entry| entry.identity.id == resolved)
                        && !dependencies.contains(&resolved)
                    {
                        dependencies.push(resolved);
                    }
                    changed = true;
                }
                Resolution::Failed => {
                    bindings
                        .entry(owner)
                        .or_default()
                        .insert(name.clone(), None);
                    changed |= failures.entry(owner).or_default().insert(name);
                }
                Resolution::Missing => {
                    changed |= classes
                        .iter()
                        .any(|entry| !entry.class.is_hidden() && entry.class.name() == name);
                    bindings.entry(owner).or_default().insert(name, None);
                    missing.push(key);
                }
            }
        }
        if !changed {
            return compiled.map(|wasm| (wasm, missing));
        }
    }
}

pub(super) fn retry_missing<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    missing: &[SymbolicClass],
) -> Result<Option<ResolutionAttempts>> {
    let mut resolved = ResolutionAttempts::new();
    let mut changed = false;
    for (owner, name) in missing {
        let resolution = resolve(caller, state, *owner, name)?;
        changed |= !matches!(resolution, Resolution::Missing);
        resolved.insert((*owner, name.clone()), resolution);
    }
    Ok(changed.then_some(resolved))
}

#[derive(Clone)]
pub(super) struct Resolver {
    function: Option<Func>,
    pub(super) class_annotations: Option<Func>,
    verify_handler: Option<Func>,
    load_verification_class: Option<Func>,
    load_symbolic_class: Option<Func>,
    chars: ArrayType,
    builtin_abi: BuiltinAbi,
}

pub(super) fn builtin_abi<T>(caller: &mut Caller<'_, T>) -> BuiltinAbi {
    if caller
        .get_export(dynamic_class::SHARED_BUILTIN_STATE)
        .is_some()
    {
        if caller.get_export(unjw::wasm::BUNDLED_OTEL_MARKER).is_some() {
            BuiltinAbi::SharedStateWithTelemetry
        } else {
            BuiltinAbi::SharedState
        }
    } else if caller
        .get_export(dynamic_class::SHARED_CLASS_MIRRORS)
        .is_some()
    {
        BuiltinAbi::SharedMirrors
    } else if caller
        .get_export(dynamic_class::PORTABLE_BUILTINS)
        .is_some()
    {
        BuiltinAbi::Portable
    } else {
        BuiltinAbi::Legacy
    }
}

pub(super) fn reflection_loader<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
) -> Result<(Object, Option<Func>)> {
    let load = state(caller.data_mut()).defined_classes.classes[&id]
        .resolver
        .as_ref()
        .and_then(|resolver| resolver.load_verification_class);
    let loader = loader_for(caller, state, id)?
        .rooted_struct(&mut *caller)?
        .context("invalid defining loader for class reflection")?;
    Ok((loader, load))
}

pub(super) fn symbolic_loader<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
    is_array: bool,
) -> Result<(Object, Option<Func>)> {
    let (loader, verification) = reflection_loader(caller, state, id)?;
    let resolver = &state(caller.data_mut()).defined_classes.classes[&id].resolver;
    let symbolic = resolver
        .as_ref()
        .and_then(|resolver| resolver.load_symbolic_class);
    Ok((
        loader,
        if is_array {
            symbolic
        } else {
            symbolic.or(verification)
        },
    ))
}

pub(super) fn guest_resolver<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
) -> Result<Option<Resolver>> {
    let function = caller
        .get_export(dynamic_class::RESOLVE_LINKAGE_CLASS)
        .and_then(Extern::into_func);
    let load_verification_class = caller
        .get_export(dynamic_class::LOAD_VERIFICATION_CLASS)
        .and_then(Extern::into_func);
    let load_symbolic_class = caller
        .get_export(dynamic_class::LOAD_SYMBOLIC_CLASS)
        .and_then(Extern::into_func);
    let class_annotations = caller
        .get_export(dynamic_class::ARCHIVE_CLASS_ANNOTATIONS)
        .and_then(Extern::into_func);
    // A small archive can export the portable builtin layout without any
    // class-loading callbacks. Its linked methods still need the same ABI.
    let builtin_abi = builtin_abi(caller);
    if builtin_abi == BuiltinAbi::Legacy
        && function.is_none()
        && load_verification_class.is_none()
        && load_symbolic_class.is_none()
        && class_annotations.is_none()
    {
        return Ok(None);
    }
    Ok(Some(Resolver {
        function,
        class_annotations,
        verify_handler: caller
            .get_export(dynamic_class::VERIFY_HANDLER_TYPE)
            .and_then(Extern::into_func),
        load_verification_class,
        load_symbolic_class,
        chars: template.ty(&*caller)?,
        builtin_abi,
    }))
}

pub(super) fn verify_handlers<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
    class: &Class,
) -> Result<Option<OwnedRooted<ExnRef>>> {
    let mut handlers = class.handler_types().peekable();
    if handlers.peek().is_none() {
        return Ok(None);
    }
    let resolver = state(caller.data_mut()).defined_classes.classes[&id]
        .resolver
        .clone();
    let Some(Resolver {
        verify_handler: Some(verify),
        chars,
        ..
    }) = resolver
    else {
        return Ok(None);
    };
    let loader = loader_for(caller, state, id)?;
    let constructor = ArrayRefPre::new(&mut *caller, chars);
    let mut checked = HashSet::new();
    for name in handlers.filter(|name| checked.insert(*name)) {
        let mut scope = RootScope::new(&mut *caller);
        let catch = if class.is_hidden() && name == class.verification_name() {
            class.superclass().unwrap_or(name)
        } else {
            name
        };
        let binary = name_array(&mut scope, &constructor, &catch.replace('/', "."))?;
        let internal = name_array(&mut scope, &constructor, name)?;
        let args = [
            Val::AnyRef(Some(loader.into())),
            Val::AnyRef(Some(binary.to_anyref().into())),
            Val::AnyRef(Some(internal.to_anyref().into())),
        ];
        if let Err(error) = verify.call(&mut scope, &args, &mut []) {
            if !error.is::<ThrownException>() {
                return Err(error);
            }
            let exception = scope
                .as_context_mut()
                .take_pending_exception()
                .context("missing Java verification exception")?;
            return Ok(Some(exception.to_owned_rooted(&mut scope)?));
        }
    }
    Ok(None)
}

fn name_array(
    store: &mut impl AsContextMut,
    constructor: &ArrayRefPre,
    name: &str,
) -> Result<GuestArray> {
    let units: Vec<_> = name
        .encode_utf16()
        .map(|unit| Val::I32(i32::from(unit)))
        .collect();
    ArrayRef::new_fixed(store, constructor, &units)
}

pub(super) fn verify_code<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
    class: &Class,
) -> Result<Option<Failure>> {
    let (resolver, mirror) = {
        let definition = &state(caller.data_mut()).defined_classes.classes[&id];
        (definition.resolver.clone(), definition.mirror.clone())
    };
    let Some(Resolver {
        load_verification_class: Some(load),
        chars,
        ..
    }) = resolver
    else {
        return Ok(class
            .verify_code(|_, _| Ok(true))
            .err()
            .map(|error| Failure::InvalidBytecode(format!("{error:#}"))));
    };
    let owner = mirror
        .upgrade(&mut *caller)?
        .context("unloaded class under verification")?;
    let owner = owner
        .rooted_struct(&mut *caller)?
        .context("invalid class under verification")?;
    let loader = loader_for(caller, state, id)?;
    let resolver = VerificationClasses {
        name: class.verification_name(),
        owner,
        loader,
        load,
        chars: ArrayRefPre::new(&mut *caller, chars),
    };
    let mut resolution_failure = None;
    let result = class.verify_code(|actual, expected| {
        let mut scope = RootScope::new(&mut *caller);
        resolver
            .assignable(&mut scope, actual, expected)
            .map_err(|error| {
                let message = error.to_string();
                resolution_failure = Some(error);
                anyhow::anyhow!(message)
            })
    });
    if let Some(error) = resolution_failure {
        if !error.is::<ThrownException>() {
            return Err(error);
        }
        let exception = caller
            .as_context_mut()
            .take_pending_exception()
            .context("missing Java verification exception")?;
        return Ok(Some(Failure::Verification(
            exception.to_owned_rooted(&mut *caller)?,
        )));
    }
    Ok(result
        .err()
        .map(|error| Failure::InvalidBytecode(format!("{error:#}"))))
}

struct VerificationClasses<'a> {
    name: &'a str,
    owner: Object,
    loader: Rooted<AnyRef>,
    load: Func,
    chars: ArrayRefPre,
}

impl VerificationClasses<'_> {
    fn mirror(&self, store: &mut impl AsContextMut, name: &str) -> Result<Object> {
        if self.name == name {
            return Ok(self.owner);
        }
        let chars = name_array(&mut *store, &self.chars, name)?;
        let args = [
            Val::AnyRef(Some(self.loader.into())),
            Val::AnyRef(Some(chars.to_anyref().into())),
        ];
        let mut result = [Val::AnyRef(None)];
        self.load.call(&mut *store, &args, &mut result)?;
        result[0]
            .unwrap_anyref()
            .context("missing verification class")?
            .rooted_struct(&mut *store)?
            .context("invalid verification class")
    }

    fn assignable(
        &self,
        store: &mut impl AsContextMut,
        actual: &str,
        expected: &str,
    ) -> Result<bool> {
        let target = self.mirror(store, expected)?;
        let flags = target
            .payload_field(&mut *store, dynamic_class::MIRROR_FLAGS as usize)?
            .unwrap_i32();
        if actual.starts_with('[') {
            return Ok(
                matches!(expected, "java/lang/Cloneable" | "java/io/Serializable")
                    && target
                        .payload_field(&mut *store, dynamic_class::MIRROR_LOADER as usize)?
                        .unwrap_anyref()
                        .is_none(),
            );
        }
        // Verification treats interface-typed values as references. The
        // invocation instruction still checks the receiver's actual type.
        if flags & i32::from(dynamic_class::INTERFACE_ACCESS) != 0 {
            return Ok(true);
        }
        let mut source = self.mirror(store, actual)?;
        loop {
            if Rooted::ref_eq(&*store, &source, &target)? {
                return Ok(true);
            }
            let parent =
                source.payload_field(&mut *store, dynamic_class::MIRROR_SUPERCLASS as usize)?;
            let Some(parent) = parent.unwrap_anyref() else {
                return Ok(false);
            };
            source = parent
                .rooted_struct(&mut *store)?
                .context("invalid verification superclass")?;
        }
    }
}

pub(super) enum Resolution {
    Linked(i32),
    Missing,
    Failed,
}

fn resolve<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    owner: i32,
    name: &str,
) -> Result<Resolution> {
    let error_key = dynamic_class::resolution_error_key(name);
    let (mirror, loader, resolver) = {
        let definition = state(caller.data_mut())
            .defined_classes
            .classes
            .get(&owner)
            .context("missing symbolic class owner")?;
        if definition.globals.contains_key(&error_key) {
            return Ok(Resolution::Failed);
        }
        (
            definition.mirror.clone(),
            definition.loader.clone(),
            definition.resolver.clone(),
        )
    };
    let Some(Resolver {
        function: Some(resolve),
        chars,
        ..
    }) = resolver
    else {
        return Ok(Resolution::Missing);
    };
    let loader = defining_loader(caller, mirror, loader)?;
    let constructor = ArrayRefPre::new(&mut *caller, chars);
    let name = name_array(caller, &constructor, &name.replace('/', "."))?;
    let mut result = [Val::AnyRef(None)];
    let resolved = resolve.call(
        &mut *caller,
        &[
            Val::AnyRef(Some(loader.into())),
            Val::AnyRef(Some(name.to_anyref().into())),
        ],
        &mut result,
    );
    if let Err(error) = resolved {
        if !error.is::<ThrownException>() {
            return Err(error);
        }
        let throwable = pending_throwable(caller)?;
        let storage = Global::new(
            &mut *caller,
            GlobalType::new(ValType::EQREF, Mutability::Var),
            Val::AnyRef(Some(throwable.into())),
        )?;
        state(caller.data_mut())
            .defined_classes
            .classes
            .get_mut(&owner)
            .context("missing symbolic class owner")?
            .globals
            .insert(error_key, storage);
        return Ok(Resolution::Failed);
    }
    let Some(class) = result[0].unwrap_anyref() else {
        return Ok(Resolution::Missing);
    };
    let class = class
        .rooted_struct(&mut *caller)?
        .context("invalid resolved symbolic class")?;
    Ok(linkage_id(caller, state, class)?.map_or(Resolution::Missing, Resolution::Linked))
}

fn defining_loader<T>(
    caller: &mut Caller<'_, T>,
    mirror: wasmtime::WeakGcRef,
    loader: Option<wasmtime::WeakGcRef>,
) -> Result<Rooted<AnyRef>> {
    if let Some(loader) = loader {
        return loader
            .upgrade(caller)?
            .context("unloaded application class loader");
    }
    let mirror = mirror
        .upgrade(&mut *caller)?
        .context("unloaded class dependency")?
        .rooted_struct(&mut *caller)?
        .context("invalid defining class mirror")?;
    mirror
        .payload_field(&mut *caller, dynamic_class::MIRROR_LOADER as usize)?
        .unwrap_anyref()
        .context("missing defining class loader")?
        .to_rooted(&mut *caller)
}

pub(super) fn loader_for<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
) -> Result<Rooted<AnyRef>> {
    let class = state(caller.data_mut())
        .defined_classes
        .classes
        .get(&id)
        .context("missing class for loader constraint")?;
    let (mirror, loader) = (class.mirror.clone(), class.loader.clone());
    defining_loader(caller, mirror, loader)
}

struct HierarchyClass {
    class: Arc<Class>,
    identity: TypeIdentity,
    supertypes: Vec<i32>,
}

fn hierarchy<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    id: i32,
    dependencies: &[i32],
) -> Result<Vec<HierarchyClass>> {
    let mut pending: Vec<_> = dependencies.iter().rev().copied().collect();
    pending.push(id);
    let mut visited = HashSet::new();
    let mut loaders = Vec::<Rooted<AnyRef>>::new();
    let mut classes = Vec::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let (class, mirror, archive, loader, supertypes) = {
            let definitions = &state(caller.data_mut()).defined_classes.classes;
            let definition = definitions
                .get(&id)
                .context("missing resolved class dependency")?;
            pending.extend(definition.dependencies.iter().rev().copied());
            (
                Arc::clone(&definition.class),
                definition.mirror.clone(),
                definition.archive_key,
                definition.loader.clone(),
                definition.dependencies.clone(),
            )
        };
        let hidden_nest_host = if class.is_hidden() {
            let mirror = mirror
                .upgrade(&mut *caller)?
                .context("hidden class mirror has been collected")?
                .rooted_struct(&mut *caller)?
                .context("invalid hidden class mirror")?;
            match super::nests::hidden_nest_host(caller, mirror)? {
                Some(host) => linkage_id(caller, state, host)?,
                None => None,
            }
        } else {
            None
        };
        pending.extend(hidden_nest_host);
        let loader = defining_loader(caller, mirror, loader)?;
        let mut index = loaders.len();
        for (candidate, other) in loaders.iter().enumerate() {
            if Rooted::<AnyRef>::ref_eq(&*caller, &loader, other)? {
                index = candidate;
                break;
            }
        }
        if index == loaders.len() {
            loaders.push(loader);
        }
        classes.push(HierarchyClass {
            class,
            identity: TypeIdentity {
                id,
                loader: index,
                archive,
                hidden_nest_host,
            },
            supertypes,
        });
    }
    Ok(classes)
}

// Each binding phase must retain its position relative to the other phases.
// Record only the span occupied by each kind, not a copy of the imports.
// Interleaved imports are filtered in module order within that span.
#[derive(Clone, Copy, PartialEq)]
enum Group {
    Storage,
    Virtual,
    Constructor,
    Field,
    Invocation,
    Builtin,
    Synthetic,
}

impl Group {
    fn of(module: &str) -> Option<Self> {
        use dynamic_class::*;
        Some(match module {
            STATE_MODULE | BUILTIN_STATE_MODULE => Self::Storage,
            DISPATCH_MODULE => Self::Virtual,
            CONSTRUCTOR_MODULE => Self::Constructor,
            FIELD_MODULE => Self::Field,
            INVOCATION_MODULE => Self::Invocation,
            BUILTIN_RECEIVER_MODULE
            | VIRTUAL_RECEIVER_MODULE
            | BUILTIN_DISPATCH_MODULE
            | VIRTUAL_DISPATCH_MODULE
            | APPLICATION_BUILTIN_DISPATCH_MODULE => Self::Builtin,
            SYNTHETIC_PROBE_MODULE | SYNTHETIC_INVOKE_MODULE => Self::Synthetic,
            _ => return None,
        })
    }
}

const GROUPS: usize = Group::Synthetic as usize + 1;

#[derive(Default, Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
    count: usize,
}

impl Span {
    fn imports(
        self,
        module: &Module,
        group: Group,
    ) -> impl Iterator<Item = wasmtime::ImportType<'_>> {
        let length = self.end - self.start;
        module
            .imports()
            .skip(self.start)
            .take(length)
            .filter(move |i| self.count == length || Group::of(i.module()) == Some(group))
    }
}

type Binder<T> = fn(
    StoreContextMut<'_, T>,
    fn(&mut T) -> &mut Runtime,
    WasiAccess<T>,
    &mut Linker<T>,
    &Module,
    Span,
) -> Result<()>;

pub(in crate::runtime_cli) struct Binders<T: 'static>([Option<Binder<T>>; GROUPS]);

#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn mask(module: &str) -> u8 {
    Group::of(module).map_or(0, |group| 1 << group as usize)
}

impl<T: 'static> Binders<T> {
    pub(in crate::runtime_cli) const fn select(mask: u8) -> Self {
        let mut entries: [Option<Binder<T>>; GROUPS] = [None; GROUPS];
        macro_rules! register {
            ($group:ident, $bind:expr) => {
                if mask & (1 << Group::$group as usize) != 0 {
                    entries[Group::$group as usize] = Some($bind);
                }
            };
        }
        register!(Storage, |s, r, _, l, m, span| bind(
            s,
            r,
            l,
            span.imports(m, Group::Storage)
        ));
        register!(Virtual, |s, r, w, l, m, span| bind_virtual_calls(
            s,
            r,
            w,
            l,
            span.imports(m, Group::Virtual)
        ));
        register!(
            Constructor,
            |s, r, w, l, m, span| super::construction::bind(
                s,
                r,
                w,
                l,
                span.imports(m, Group::Constructor)
            )
        );
        register!(Field, |s, r, w, l, m, span| super::fields::bytecode::bind(
            s,
            r,
            w,
            l,
            span.imports(m, Group::Field)
        ));
        register!(Invocation, |s, r, w, l, m, span| super::invocation::bind(
            s,
            r,
            w,
            l,
            span.imports(m, Group::Invocation)
        ));
        register!(Builtin, |s, r, w, l, m, span| builtin_dispatch::bind(
            s,
            r,
            w,
            l,
            span.imports(m, Group::Builtin)
        ));
        register!(Synthetic, |s, r, _, l, m, span| {
            array_classes::bind_synthetic_calls(s, r, l, span.imports(m, Group::Synthetic))
        });
        Self(entries)
    }

    pub(in crate::runtime_cli) fn install(
        &self,
        mut store: impl AsContextMut<Data = T>,
        state: fn(&mut T) -> &mut Runtime,
        wasi: WasiAccess<T>,
        linker: &mut Linker<T>,
        module: &Module,
    ) -> anyhow::Result<()> {
        #[cfg(not(feature = "compiler"))]
        if self.0.iter().all(Option::is_none) {
            return Ok(());
        }
        use unjw::wasm::archive_runtime::MODULE;
        let mut spans = [Span::default(); GROUPS];
        for (index, import) in module.imports().enumerate() {
            if import.module() != MODULE {
                if let Some(group) = Group::of(import.module()) {
                    let Span { start, end, count } = &mut spans[group as usize];
                    if *end == 0 {
                        *start = index;
                    }
                    *end = index + 1;
                    *count += 1;
                }
                continue;
            }
            // For native images the packager has already verified the helper
            // signatures and the launcher has installed the AOT functions.
            #[cfg(feature = "compiler")]
            {
                use unjw::wasm::archive_runtime::Import;
                let Some((name, release)) = import.name().split_once('/') else {
                    continue;
                };
                if name != Import::ArrayListStep.name() && name != Import::CharacterLoop.name() {
                    continue;
                }
                if linker
                    .get(store.as_context_mut(), MODULE, import.name())
                    .is_ok()
                {
                    continue;
                }
                let target = release.parse().map_err(anyhow::Error::msg)?;
                let (bytes, export) = if name == Import::ArrayListStep.name() {
                    (unjw::wasm::compile_array_list_step(target)?, "step")
                } else {
                    (
                        unjw::java::identifier::compile_loop_table(target)?,
                        "property",
                    )
                };
                let mut context = store.as_context_mut();
                let cache = state(context.data_mut()).aot_cache.as_ref();
                let (compiled, _) =
                    super::super::compilation::compile_module(linker.engine(), &bytes, cache);
                let compiled = compiled.map_err(|e| anyhow::anyhow!("{e:#}"))?;
                let instance = wasmtime::Instance::new(store.as_context_mut(), &compiled, &[])
                    .map_err(|e| anyhow::anyhow!("{e:#}"))?;
                let function = instance
                    .get_func(store.as_context_mut(), export)
                    .ok_or_else(|| anyhow::anyhow!("missing runtime export {export}"))?;
                linker
                    .define(store.as_context_mut(), MODULE, import.name(), function)
                    .map_err(|e| anyhow::anyhow!("{e:#}"))?;
            }
        }

        for (binder, span) in self.0.iter().zip(spans) {
            if span.count != 0 {
                let binder =
                    binder.ok_or_else(|| anyhow::anyhow!("missing class linkage group"))?;
                binder(store.as_context_mut(), state, wasi, linker, module, span)
                    .map_err(|error| anyhow::anyhow!("{error:#}"))?;
            }
        }
        Ok(())
    }
}

pub(in crate::runtime_cli) fn bind_module<T: 'static>(
    store: impl AsContextMut<Data = T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    linker: &mut Linker<T>,
    module: &Module,
) -> anyhow::Result<()> {
    Binders::select(u8::MAX).install(store, state, wasi, linker, module)
}

fn bind<'m, T: 'static>(
    mut caller: StoreContextMut<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    linker: &mut Linker<T>,
    imports: impl Iterator<Item = wasmtime::ImportType<'m>>,
) -> Result<()> {
    for import in imports {
        if linker.try_get_by_import(&mut caller, &import)?.is_some() {
            continue;
        }
        if let ExternType::Tag(ty) = import.ty()
            && import.module() == dynamic_class::STATE_MODULE
        {
            let classes = &state(caller.data_mut()).defined_classes;
            let existing = match import.name() {
                dynamic_class::EXCEPTION_TAG => classes.exception_tag,
                dynamic_class::THREAD_PAUSE_TAG => classes.thread_pause_tag,
                _ => return Err(wasmtime::format_err!("unknown class state tag")),
            };
            let tag = if let Some(tag) = existing {
                tag
            } else {
                let tag = Tag::new(&mut caller, &ty)?;
                let classes = &mut state(caller.data_mut()).defined_classes;
                if import.name() == dynamic_class::EXCEPTION_TAG {
                    classes.exception_tag = Some(tag);
                } else {
                    classes.thread_pause_tag = Some(tag);
                }
                tag
            };
            linker.define(&caller, import.module(), import.name(), tag)?;
            continue;
        }
        let ExternType::Global(ty) = import.ty() else {
            return Err(wasmtime::format_err!("invalid Wasm class storage import"));
        };
        if import.module() == dynamic_class::BUILTIN_STATE_MODULE {
            let name = import.name();
            let global = super::super::builtin_global(caller.as_context_mut(), state, name, ty)?;
            linker.define(&caller, import.module(), name, global)?;
            continue;
        }
        let (id, field) = import
            .name()
            .split_once('/')
            .context("invalid Wasm class storage name")?;
        let id = id
            .parse::<i32>()
            .context("invalid Wasm class storage owner")?;
        let definition = state(caller.data_mut())
            .defined_classes
            .classes
            .get(&id)
            .context("missing Wasm class storage owner")?;
        let global = match definition.globals.get(field).copied() {
            Some(global) => global,
            None => {
                let initial =
                    Val::default_for_ty(ty.content()).context("invalid Java field type")?;
                let global = Global::new(&mut caller, ty, initial)?;
                let definition = state(caller.data_mut())
                    .defined_classes
                    .classes
                    .get_mut(&id)
                    .context("missing Wasm class storage owner")?;
                definition.globals.insert(field.into(), global);
                global
            }
        };
        linker.define(&caller, import.module(), import.name(), global)?;
    }
    Ok(())
}
