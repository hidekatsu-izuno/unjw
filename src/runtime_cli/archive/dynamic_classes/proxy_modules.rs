//! Module membership and qualified access for generated Java proxies.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod updates;

use std::{collections::HashMap, mem};

use unjw::{
    java::module_descriptor::ParsedModule,
    wasm::{
        archive_runtime::module_access::{Catalogue, MODULE_ID, MODULE_LOADER, MODULE_NAME},
        dynamic_class::{
            MIRROR_ID, MIRROR_LOADER, MIRROR_MODULE, MIRROR_NAME, MIRROR_PACKAGE,
            MIRROR_PACKAGE_PREFIX, MIRROR_SIMPLE_NAME, PROXY_MIRROR_BASE,
        },
    },
};
use wasmtime::{
    AnyRef, Caller, ExternRef, Linker, OwnedRooted, Result, Rooted, StructRef, Val, WeakGcRef,
    error::Context,
};

use super::{
    super::{Runtime, array_classes, object::PayloadAllocator},
    GuestArray, Import, MODULE, Object, Payload,
    public_methods::structure,
    string_units,
};

type Reference = Option<Rooted<AnyRef>>;

#[derive(Default)]
pub(super) struct ProxyModules {
    modules: HashMap<i32, ProxyModule>,
    bootstrap_unnamed: Option<OwnedRooted<StructRef>>,
    private_opens: Vec<(ModuleKey, String)>,
    grants: Vec<updates::Grant>,
    services: Vec<updates::Service>,
    issued: i32,
}

struct ProxyModule {
    loader: Option<WeakGcRef>,
    mirror: WeakGcRef,
    legacy: bool,
    descriptor: Option<OwnedRooted<StructRef>>,
    access: Vec<(ModuleKey, String)>,
}

struct ModuleKey {
    name: Option<String>,
    loader: Option<WeakGcRef>,
}

struct Module {
    id: i32,
    name: Option<String>,
    loader: Reference,
}

impl Module {
    fn read<T>(caller: &mut Caller<'_, T>, object: Object) -> Result<Self> {
        Ok(Self {
            id: module_id(caller, object)?,
            name: text(caller, object, MODULE_NAME)?,
            loader: reference(caller, object, MODULE_LOADER)?,
        })
    }

    fn is_base(&self) -> bool {
        self.loader.is_none() && self.name.as_deref() == Some("java.base")
    }

    fn same<T>(&self, caller: &Caller<'_, T>, other: &Self) -> Result<bool> {
        Ok(self.name == other.name
            && match (self.loader, other.loader) {
                (None, None) => true,
                (Some(left), Some(right)) => Rooted::ref_eq(caller, &left, &right)?,
                _ => false,
            })
    }
}

impl ModuleKey {
    fn new<T>(caller: &mut Caller<'_, T>, module: Module) -> Result<Self> {
        Ok(Self {
            name: module.name,
            loader: weak(caller, module.loader)?,
        })
    }

    fn matches<T>(&self, caller: &mut Caller<'_, T>, module: &Module) -> Result<bool> {
        Ok(self.name == module.name && same_loader(caller, &self.loader, module.loader)?)
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    updates::link(linker, state)?;
    linker.func_wrap(
        MODULE,
        Import::CheckModulePackageAccess.name(),
        move |mut caller: Caller<'_, T>,
              owner: Object,
              accessor: Object,
              package: Object,
              open: i32| {
            let allowed = package_access(
                &mut caller,
                state,
                owner,
                Some(accessor),
                package,
                open != 0,
            )?;
            Ok(i32::from(allowed.unwrap_or(false)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ConfigureProxyModule.name(),
        move |mut caller: Caller<'_, T>,
              origin: Object,
              class: Object,
              types: GuestArray,
              base: Object,
              unnamed: Option<Object>,
              legacy: i32| {
            let original = text(&mut caller, origin, MIRROR_NAME as usize)?;
            configure(
                &mut caller,
                state,
                origin,
                class,
                types,
                base,
                unnamed,
                legacy != 0,
            )?;
            // The linker knows candidate proxy shapes, but the loader assigns
            // actual names in order of first use. Resolve once per definition.
            if let Some(original) = original
                && let Some(actual) = text(&mut caller, class, MIRROR_NAME as usize)?
                && let Some(frame) = wasmtime::WasmBacktrace::force_capture(&caller)
                    .frames()
                    .first()
            {
                let module = class_module(&mut caller, class)?.and_then(|m| m.name);
                state(caller.data_mut()).traces.register_proxy(
                    frame.module(),
                    original,
                    actual,
                    module,
                );
            }
            Ok::<_, wasmtime::Error>(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ModuleCanUse.name(),
        move |mut caller: Caller<'_, T>, owner: Object, service: Object| -> Result<i32> {
            let Some(name) = text(&mut caller, owner, MODULE_NAME)? else {
                return Ok(1);
            };
            let service = string_units(&mut caller, Val::AnyRef(Some(service.to_anyref().into())))?
                .context("missing service name")?;
            let service = String::from_utf16_lossy(&service);
            let classes = &state(caller.data_mut()).defined_classes.archive_classes;
            Ok(i32::from(classes.module_uses.get(&name).is_some_and(
                |uses| uses.automatic || uses.services.contains(&service),
            )))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadModuleNativeAccess.name(),
        move |mut caller: Caller<'_, T>, module: Object| -> Result<i32> {
            let name = text(&mut caller, module, MODULE_NAME)?;
            let archives = &state(caller.data_mut()).defined_classes.archive_classes;
            Ok(archives
                .native_access
                .as_ref()
                .map_or(-1, |access| i32::from(access.grants.allows(name.as_deref()))))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadProxyModule.name(),
        move |mut caller: Caller<'_, T>, owner: Object, target: Object| {
            let owner = Module::read(&mut caller, owner)?;
            let target = Module::read(&mut caller, target)?;
            if owner.same(&caller, &target)? || owner.name.is_none() {
                return Ok(1);
            }
            if with_modules(&mut caller, state, |modules, caller| {
                modules.permits(caller, &owner, &target, None, false)
            })? {
                return Ok(1);
            }
            if owner.id < 0 {
                let readable = target.is_base()
                    || with_modules(&mut caller, state, |modules, caller| {
                        modules.has_access(caller, owner.id, &target, None)
                    })?;
                return Ok(i32::from(readable));
            }
            let archives = &state(caller.data_mut()).defined_classes.archive_classes;
            let readability = owner
                .name
                .as_deref()
                .and_then(|name| archives.module_readability.get(name));
            Ok(readability.map_or(-1, |reads| i32::from(reads.allows(target.name.as_deref()))))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadProxyModuleDescriptor.name(),
        move |mut caller: Caller<'_, T>, owner: Object, template: Object| {
            let id = module_id(&mut caller, owner)?;
            with_modules(&mut caller, state, |modules, caller| {
                let entry = modules
                    .modules
                    .get_mut(&id)
                    .context("missing dynamic proxy module")?;
                if let Some(descriptor) = &entry.descriptor {
                    return Ok(descriptor.to_rooted(caller));
                }
                let name = module_name(id);
                let parsed =
                    ParsedModule::proxy(name.clone(), closed_package(&name), !entry.legacy);
                let flags = parsed.file_flags();
                let parsed = ExternRef::new(&mut *caller, parsed)?;
                let name = owner.payload_field(&mut *caller, MODULE_NAME)?;
                let ty = template.ty(&*caller)?;
                let allocate = PayloadAllocator::new(&mut *caller, ty);
                let descriptor = PayloadAllocator::allocate(
                    &mut *caller,
                    &allocate,
                    &[
                        name,
                        Val::I32(id),
                        Val::I32(i32::from(flags)),
                        Val::AnyRef(None), // packages
                        Val::AnyRef(None), // uses
                        Val::ExternRef(Some(parsed.into())),
                        Val::AnyRef(None), // raw version
                        Val::AnyRef(None), // main class
                        Val::AnyRef(None), // requires
                        Val::AnyRef(None), // exports
                        Val::AnyRef(None), // opens
                        Val::AnyRef(None), // provides
                    ],
                )?;
                entry.descriptor = Some(descriptor.to_owned_rooted(caller)?);
                Ok(descriptor)
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CheckProxyModulePackage.name(),
        move |mut caller: Caller<'_, T>,
              owner: Object,
              accessor: Option<Object>,
              package: Object,
              open: i32| {
            Ok(
                package_access(&mut caller, state, owner, accessor, package, open != 0)?
                    .map_or(-1, i32::from),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CheckProxyInterfacesAccess.name(),
        move |mut caller: Caller<'_, T>, owner: Object, interfaces: GuestArray, release: i32| {
            let mirrors = crate::runtime_cli::archive::object::rooted_elems(&interfaces, &mut caller)?;
            let denied = denied_interface(&mut caller, state, owner, mirrors, release)?;
            Ok(denied.map_or(-1, |index| index as i32))
        },
    )?;
    Ok(())
}

pub(super) fn same_class_module<T>(
    caller: &mut Caller<'_, T>,
    left: Object,
    right: Object,
) -> Result<bool> {
    let left = class_module(caller, left)?;
    let right = class_module(caller, right)?;
    match (left, right) {
        (None, None) => Ok(true),
        (Some(left), Some(right)) => left.same(caller, &right),
        _ => Ok(false),
    }
}

pub(super) fn denied_interface<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    owner: Object,
    mirrors: Vec<Val>,
    release: i32,
) -> Result<Option<usize>> {
    if release < 9 {
        return Ok(None);
    }
    let owner_module =
        class_module(caller, owner)?.context("missing module of non-public proxy interface")?;
    for (index, (module, package)) in members(caller, mirrors)?.into_iter().enumerate() {
        if owner_module.same(caller, &module)? {
            continue;
        }
        let archives = &state(caller.data_mut()).defined_classes.archive_classes;
        let readable = owner_module.name.as_deref().is_none_or(|owner| {
            archives
                .module_readability
                .get(owner)
                .is_some_and(|reads| reads.allows(module.name.as_deref()))
        });
        if !readable {
            return Ok(Some(index));
        }
        let exported = module.name.as_deref().is_none_or(|name| {
            archives
                .module_access
                .get(name)
                .and_then(|packages| packages.get(&package))
                .is_some_and(|access| access.exports.allows(owner_module.name.as_deref()))
        });
        if !exported
            && !(owner_module.is_base()
                && with_modules(caller, state, |modules, caller| {
                    modules.is_private_open(caller, &module, &package)
                })?)
        {
            return Ok(Some(index));
        }
    }
    if release >= 17 && owner_module.name.is_some() {
        let package = text(caller, owner, MIRROR_PACKAGE as usize)?
            .context("missing non-public proxy package")?;
        with_modules(caller, state, |modules, caller| {
            modules.open_private(caller, owner_module, package)
        })?;
    }
    Ok(None)
}

pub(super) fn package_access<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    owner: Object,
    accessor: Option<Object>,
    package: Object,
    open: bool,
) -> Result<Option<bool>> {
    let owner_id = module_id(caller, owner)?;
    if owner_id == 0 {
        return Ok(Some(true));
    }
    let accessor = accessor
        .map(|module| Module::read(caller, module))
        .transpose()?;
    let Some(package) = string_units(caller, Val::AnyRef(Some(package.to_anyref().into())))? else {
        return Ok(Some(false));
    };
    let package = String::from_utf16_lossy(&package);
    if owner_id == i32::MIN {
        // A child layer from a different image has no host-side export catalogue.
        return Ok(None);
    }
    if owner_id < 0 {
        let legacy = state(caller.data_mut())
            .defined_classes
            .proxy_modules
            .modules
            .get(&owner_id)
            .context("missing dynamic proxy module")?
            .legacy;
        let exported = module_name(owner_id);
        let unconditional = !legacy && package == exported;
        let contained = unconditional || package == closed_package(&exported);
        let qualified = accessor
            .is_some_and(|module| module.id == owner_id || module.is_base() && (!legacy || !open));
        return Ok(Some(contained && (qualified || !open && unconditional)));
    }
    let owner = Module::read(caller, owner)?;
    if let Some(target) = &accessor {
        if with_modules(caller, state, |modules, caller| {
            modules.permits(caller, &owner, target, Some(&package), open)
        })? {
            return Ok(Some(true));
        }
        if target.is_base()
            && with_modules(caller, state, |modules, caller| {
                modules.is_private_open(caller, &owner, &package)
            })?
        {
            return Ok(Some(true));
        }
        if target.id < 0
            && !open
            && with_modules(caller, state, |modules, caller| {
                modules.has_access(caller, target.id, &owner, Some(&package))
            })?
        {
            return Ok(Some(true));
        }
    }
    // Module IDs are local to a compiled image. Resolve grants against
    // the command's catalogue by name, after dynamic proxy adjustments.
    let same = match &accessor {
        Some(target) => owner.same(caller, target)?,
        None => false,
    };
    let Some(name) = owner.name.as_deref() else {
        return Ok(Some(true));
    };
    let archives = &state(caller.data_mut()).defined_classes.archive_classes;
    let Some(packages) = archives.module_access.get(name) else {
        return Ok(None);
    };
    let Some(access) = packages.get(&package) else {
        return Ok(Some(false));
    };
    let targets = if open { &access.opens } else { &access.exports };
    // An unqualified query differs from one targeting an unnamed module.
    Ok(Some(
        same || accessor
            .as_ref()
            .map_or(targets.all, |target| targets.allows(target.name.as_deref())),
    ))
}

fn configure<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    origin: Object,
    class: Object,
    types: GuestArray,
    base: Object,
    unnamed: Option<Object>,
    legacy: bool,
) -> Result<()> {
    let current = class.payload_field(&mut *caller, MIRROR_MODULE as usize)?;
    if let Some(module) = structure(caller, current)?
        && module_id(caller, module)? < 0
    {
        return copy_membership(caller, class, origin);
    }

    let values = array_classes::proxy_interfaces(caller, state, origin)?;
    let interfaces = members(caller, values)?;
    let loader = reference(caller, class, MIRROR_LOADER as usize)?;
    let closed = {
        let catalogue = &state(caller.data_mut())
            .defined_classes
            .archive_classes
            .module_access;
        interfaces
            .iter()
            .any(|(module, package)| !exports(catalogue, module, package))
    };
    let template = class.payload_field(&mut *caller, MIRROR_NAME as usize)?;
    let template = structure(caller, template)?.context("missing proxy class name")?;
    let (module, package) = if legacy && !closed {
        let module = if let Some(unnamed) = unnamed {
            unnamed
        } else {
            with_modules(caller, state, |modules, caller| {
                if let Some(module) = &modules.bootstrap_unnamed {
                    return Ok(module.to_rooted(caller));
                }
                let module = new_module(caller, 0, None, template, base)?;
                modules.bootstrap_unnamed = Some(module.to_owned_rooted(caller)?);
                Ok(module)
            })?
        };
        (module, "com.sun.proxy".to_owned())
    } else {
        let values = crate::runtime_cli::archive::object::rooted_elems(&types, &mut *caller)?;
        let signatures = members(caller, values)?;
        with_modules(caller, state, |modules, caller| {
            let (id, module) = modules.module(caller, loader, template, base, legacy)?;
            for (owner, package) in interfaces.into_iter().chain(signatures) {
                modules.add_access(caller, id, owner, package)?;
            }
            let name = module_name(id);
            let package = if closed { closed_package(&name) } else { name };
            Ok((module, package))
        })?
    };
    let serial = class
        .payload_field(&mut *caller, MIRROR_ID as usize)?
        .unwrap_i32()
        - PROXY_MIRROR_BASE;
    let simple = format!("$Proxy{serial}");
    let binary = format!("{package}.{simple}");
    let prefix = format!("{}/", package.replace('.', "/"));
    for (field, value) in [
        (MIRROR_NAME, binary.as_str()),
        (MIRROR_SIMPLE_NAME, simple.as_str()),
        (MIRROR_PACKAGE, package.as_str()),
        (MIRROR_PACKAGE_PREFIX, prefix.as_str()),
    ] {
        let value = new_string(caller, template, value)?;
        class.set_payload_field(
            &mut *caller,
            field as usize,
            Val::AnyRef(Some(value.to_anyref().into())),
        )?;
    }
    class.set_payload_field(
        &mut *caller,
        MIRROR_MODULE as usize,
        Val::AnyRef(Some(module.to_anyref().into())),
    )?;
    copy_membership(caller, class, origin)
}

fn copy_membership<T>(caller: &mut Caller<'_, T>, class: Object, origin: Object) -> Result<()> {
    if !Rooted::ref_eq(&*caller, &class, &origin)? {
        for field in [
            MIRROR_NAME,
            MIRROR_SIMPLE_NAME,
            MIRROR_PACKAGE,
            MIRROR_PACKAGE_PREFIX,
            MIRROR_MODULE,
        ] {
            let value = class.payload_field(&mut *caller, field as usize)?;
            origin.set_payload_field(&mut *caller, field as usize, value)?;
        }
    }
    Ok(())
}

impl ProxyModules {
    fn open_private<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        module: Module,
        package: String,
    ) -> Result<()> {
        if !self.is_private_open(caller, &module, &package)? {
            self.private_opens
                .retain(|(module, _)| !module.loader.as_ref().is_some_and(WeakGcRef::is_cleared));
            self.private_opens
                .push((ModuleKey::new(caller, module)?, package));
        }
        Ok(())
    }

    fn is_private_open<T>(
        &self,
        caller: &mut Caller<'_, T>,
        module: &Module,
        package: &str,
    ) -> Result<bool> {
        for (known, known_package) in &self.private_opens {
            if known_package == package && known.matches(caller, module)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn module<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        loader: Reference,
        template: Object,
        base: Object,
        legacy: bool,
    ) -> Result<(i32, Object)> {
        self.modules
            .retain(|_, module| !module.loader.as_ref().is_some_and(WeakGcRef::is_cleared));
        for (&id, module) in &mut self.modules {
            if same_loader(caller, &module.loader, loader)? {
                let mirror = match module.mirror.upgrade(&mut *caller)? {
                    Some(mirror) => mirror
                        .rooted_struct(&mut *caller)?
                        .context("invalid proxy module")?,
                    None => {
                        let mirror = new_module(caller, id, loader, template, base)?;
                        module.mirror = WeakGcRef::new(&mut *caller, mirror.to_anyref())?;
                        mirror
                    }
                };
                return Ok((id, mirror));
            }
        }
        let id = self
            .issued
            .checked_sub(1)
            .context("proxy module identifiers exhausted")?;
        let mirror = new_module(caller, id, loader, template, base)?;
        self.modules.insert(
            id,
            ProxyModule {
                loader: weak(caller, loader)?,
                mirror: WeakGcRef::new(&mut *caller, mirror.to_anyref())?,
                legacy,
                descriptor: None,
                access: Vec::new(),
            },
        );
        self.issued = id;
        Ok((id, mirror))
    }

    fn has_access<T>(
        &self,
        caller: &mut Caller<'_, T>,
        id: i32,
        target: &Module,
        package: Option<&str>,
    ) -> Result<bool> {
        if let Some(proxy) = self.modules.get(&id) {
            for (known, known_package) in &proxy.access {
                if package.is_none_or(|package| package == known_package)
                    && known.matches(caller, target)?
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn add_access<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        id: i32,
        target: Module,
        package: String,
    ) -> Result<()> {
        if !self.has_access(caller, id, &target, Some(&package))? {
            let key = ModuleKey::new(caller, target)?;
            self.modules
                .get_mut(&id)
                .context("missing dynamic proxy module")?
                .access
                .push((key, package));
        }
        Ok(())
    }
}

fn exports(catalogue: &Catalogue, module: &Module, package: &str) -> bool {
    module.name.as_deref().is_none_or(|name| {
        catalogue
            .get(name)
            .and_then(|packages| packages.get(package))
            .is_some_and(|access| access.exports.all)
    })
}

fn members<T>(caller: &mut Caller<'_, T>, values: Vec<Val>) -> Result<Vec<(Module, String)>> {
    let mut result = Vec::with_capacity(values.len());
    for value in values {
        let class =
            structure(caller, value)?.context("invalid proxy interface or signature type")?;
        let module = class_module(caller, class)?.context("missing module of proxy member")?;
        let package = text(caller, class, MIRROR_PACKAGE as usize)?
            .context("missing proxy member package")?;
        result.push((module, package));
    }
    Ok(result)
}

fn class_module<T>(caller: &mut Caller<'_, T>, class: Object) -> Result<Option<Module>> {
    let value = class.payload_field(&mut *caller, MIRROR_MODULE as usize)?;
    structure(caller, value)?
        .map(|module| Module::read(caller, module))
        .transpose()
}

fn new_module<T>(
    caller: &mut Caller<'_, T>,
    id: i32,
    loader: Reference,
    template: Object,
    base: Object,
) -> Result<Object> {
    let name = (id != 0)
        .then(|| new_string(caller, template, &module_name(id)))
        .transpose()?;
    let ty = base.ty(&*caller)?;
    let allocate = PayloadAllocator::new(&mut *caller, ty);
    let fields = [
        Val::AnyRef(name.map(|name| name.to_anyref()).map(Into::into)),
        Val::AnyRef(loader.map(Into::into)),
        Val::I32(id),
        Val::AnyRef(None),
        Val::AnyRef(None),
        Val::AnyRef(None),
        Val::AnyRef(None),
        Val::AnyRef(None),
        Val::I32(0),
    ];
    PayloadAllocator::allocate(caller, &allocate, &fields)
}

pub(super) fn new_string<T>(caller: &mut Caller<'_, T>, template: Object, value: &str) -> Result<Object> {
    let text = reference(caller, template, 0)?.context("missing string contents template")?;
    let text = text
        .rooted_array(&mut *caller)?
        .context("invalid string contents template")?;
    let chars = super::super::http::string_storage(&mut *caller, &text, value.encode_utf16())?;
    let ty = template.ty(&*caller)?;
    let allocate = PayloadAllocator::new(&mut *caller, ty);
    PayloadAllocator::allocate(caller, &allocate, &[Val::AnyRef(Some(chars.into()))])
}

fn module_name(id: i32) -> String {
    format!("jdk.proxy{}", -i64::from(id))
}

fn closed_package(module: &str) -> String {
    format!("com.sun.proxy.{module}")
}

fn module_id<T>(caller: &mut Caller<'_, T>, module: Object) -> Result<i32> {
    Ok(module.payload_field(caller, MODULE_ID)?.unwrap_i32())
}

fn reference<T>(caller: &mut Caller<'_, T>, object: Object, field: usize) -> Result<Reference> {
    object
        .payload_field(&mut *caller, field)?
        .unwrap_anyref()
        .map(|r| r.to_rooted(&mut *caller))
        .transpose()
}

fn text<T>(caller: &mut Caller<'_, T>, object: Object, field: usize) -> Result<Option<String>> {
    let value = object.payload_field(&mut *caller, field)?;
    Ok(string_units(caller, value)?.map(|units| String::from_utf16_lossy(&units)))
}

fn same_loader<T>(
    caller: &mut Caller<'_, T>,
    saved: &Option<WeakGcRef>,
    loader: Reference,
) -> Result<bool> {
    match (saved, loader) {
        (None, None) => Ok(true),
        (Some(saved), Some(loader)) => match saved.upgrade(&mut *caller)? {
            Some(saved) => Rooted::ref_eq(&*caller, &saved, &loader),
            None => Ok(false),
        },
        _ => Ok(false),
    }
}

fn weak<T>(caller: &mut Caller<'_, T>, loader: Reference) -> Result<Option<WeakGcRef>> {
    loader
        .map(|loader| WeakGcRef::new(caller, loader))
        .transpose()
}

fn with_modules<T, R>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    action: impl FnOnce(&mut ProxyModules, &mut Caller<'_, T>) -> Result<R>,
) -> Result<R> {
    let mut modules = mem::take(&mut state(caller.data_mut()).defined_classes.proxy_modules);
    let result = action(&mut modules, caller);
    state(caller.data_mut()).defined_classes.proxy_modules = modules;
    result
}
