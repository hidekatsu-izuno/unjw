//! Resolve calls to builtin declarations for receivers crossing Wasm images.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{collections::HashMap, sync::Arc};

use unjw::{
    java::JavaVersion,
    wasm::{
        archive_runtime::method_metadata::Owner,
        dynamic_class::{self, BuiltinAbi, BuiltinVirtualCall},
    },
};
use wasmtime::{
    Caller, ExternType, Func, Instance, Linker, Result, StoreContextMut, Val,
    error::Context,
};

use super::{
    super::{Runtime, WasiAccess, array_classes},
    instantiate_image, linkage,
};

type Dispatches = HashMap<String, HashMap<String, (Instance, Func)>>;
pub(super) type Images = HashMap<BuiltinAbi, Dispatches>;

struct Call {
    release: JavaVersion,
    dispatch: BuiltinVirtualCall,
}

impl Call {
    fn parse(key: &str) -> Option<Self> {
        let (release, suffix) = key.split_once('/')?;
        let (interface, suffix) = suffix.split_once('/')?;
        let (owner, signature) = suffix.split_once('.')?;
        let descriptor = signature.find('(')?;
        let (name, descriptor) = signature.split_at(descriptor);
        Some(Self {
            release: release.parse().ok()?,
            dispatch: BuiltinVirtualCall {
                interface: match interface {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                },
                owner: owner.into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
        })
    }

    fn compile<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        state: fn(&mut T) -> &mut Runtime,
        wasi: WasiAccess<T>,
        actual: &str,
        abi: BuiltinAbi,
    ) -> Result<(Instance, Func)> {
        super::require_compiler()?;
        let wasm = dynamic_class::compile_builtin_dispatch(
            self.release,
            actual,
            &self.dispatch.owner,
            &self.dispatch.name,
            &self.dispatch.descriptor,
            self.dispatch.interface,
            abi,
        )
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
        instantiate_entry(caller, state, wasi, &wasm)
    }

    fn application<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        state: fn(&mut T) -> &mut Runtime,
        wasi: WasiAccess<T>,
        id: i32,
        key: &str,
    ) -> Result<(Instance, Func)> {
        let runtime = state(caller.data_mut());
        let classes = &mut runtime.defined_classes;
        let definition = classes
            .classes
            .get(&id)
            .context("missing virtual receiver class")?;
        if let Some(&entry) = definition.virtual_dispatches.get(key) {
            return Ok(entry);
        }
        let class = Arc::clone(&definition.class);
        // Keep callbacks in the defining archive when that exact receiver
        // and dispatch signature already have a linked method body. A class
        // from a child loader has no archive key, even with the same name.
        let provider = definition
            .archive_key
            .zip(runtime.shared_providers.as_ref())
            .filter(|_| {
                self.dispatch.owner.starts_with("java/text/spi/")
                    || self.dispatch.owner.starts_with("java/util/spi/")
            })
            .map(|(identity, providers)| {
                (
                    providers.image,
                    dynamic_class::provider_callback_export(&identity, key),
                )
            });
        let entry = if let Some((image, export)) = provider
            && let Some(method) = image.get_func(&mut *caller, &export)
        {
            (image, method)
        } else if let Some((image, export)) = self.application_export(
            &state(caller.data_mut()).defined_classes,
            id,
            key,
        ) && let Some(method) = image.get_func(&mut *caller, &export)
        {
            (image, method)
        } else {
            let classes = &mut state(caller.data_mut()).defined_classes;
            if !classes.compiling.insert(id) {
                return Err(wasmtime::format_err!(
                    "recursive Wasm compilation of {}",
                    class.name()
                ));
            }
            let result = linkage::compile(
                caller,
                state,
                &class,
                id,
                dynamic_class::CompileEntry::Virtual(&self.dispatch),
            )
            .map_err(|error| wasmtime::format_err!("{error:#}"))
            .and_then(|wasm| instantiate_entry(caller, state, wasi, &wasm));
            let classes = &mut state(caller.data_mut()).defined_classes;
            classes.compiling.remove(&id);
            result?
        };
        let classes = &mut state(caller.data_mut()).defined_classes;
        classes
            .classes
            .get_mut(&id)
            .context("missing linked virtual receiver class")?
            .virtual_dispatches
            .insert(key.into(), entry);
        Ok(entry)
    }

    fn application_export(
        &self,
        classes: &super::DefinedClasses,
        mut id: i32,
        key: &str,
    ) -> Option<(Instance, String)> {
        // Always invoke within the actual receiver's image. Its exports use
        // the declaring class identity, including for inherited methods.
        let image = classes.classes.get(&id)?.image?;
        let call = &self.dispatch;
        let export = loop {
            let definition = classes.classes.get(&id)?;
            if let Some(method) = definition
                .class
                .methods()
                .find(|method| method.name == call.name && method.descriptor == call.descriptor)
            {
                if !method.is_public() || method.is_static() {
                    return None;
                }
                break match definition.archive_key {
                    Some(key) => {
                        dynamic_class::archive_method_export(&key, &call.name, &call.descriptor)
                    }
                    None => dynamic_class::method_export(id, &call.name, &call.descriptor),
                };
            }
            // Follow resolved dependencies only. The same name under another
            // loader must not supply an export. The compiler resolves defaults
            // against the receiver's full interface hierarchy.
            let parent = definition.class.superclass()?;
            let Some(&parent_id) = definition.dependencies.iter().find(|dependency| {
                classes
                    .classes
                    .get(dependency)
                    .is_some_and(|d| d.class.name() == parent)
            }) else {
                return call
                    .interface
                    .then(|| (image, dynamic_class::callback_export(key)));
            };
            id = parent_id;
        };
        Some((image, export))
    }
}

fn instantiate_entry<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    wasm: &[u8],
) -> Result<(Instance, Func)> {
    let image = instantiate_image(caller, state, wasi, wasm)
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let entry = image
        .get_func(&mut *caller, dynamic_class::BUILTIN_DISPATCH_ENTRY)
        .context("missing builtin dispatch entry")?;
    Ok((image, entry))
}

pub(super) fn bind<'m, T: 'static>(
    mut store: StoreContextMut<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    linker: &mut Linker<T>,
    imports: impl Iterator<Item = wasmtime::ImportType<'m>>,
) -> Result<()> {
    for import in imports {
        if linker.try_get_by_import(&mut store, &import)?.is_some() {
            continue;
        }
        let ExternType::Func(ty) = import.ty() else {
            return Err(wasmtime::format_err!("invalid builtin dispatch import"));
        };
        let key = import.name().to_owned();
        let open = import.module() == dynamic_class::VIRTUAL_RECEIVER_MODULE;
        if open || import.module() == dynamic_class::BUILTIN_RECEIVER_MODULE {
            let guard = Func::new(&mut store, ty, move |mut caller, args, results| {
                let mut receiver = 0;
                if let Some(&object) = args[0].unwrap_anyref() {
                    let object = object.to_rooted(&mut caller)?;
                    receiver = if open {
                        match array_classes::virtual_receiver(&mut caller, state, object, &key)? {
                            array_classes::VirtualReceiver::Unknown => 0,
                            array_classes::VirtualReceiver::Builtin => {
                                dynamic_class::BUILTIN_RECEIVER_ID
                            }
                            array_classes::VirtualReceiver::Application(mirror) => {
                                linkage::linkage_id(&mut caller, state, mirror)?.unwrap_or(0)
                            }
                        }
                    } else {
                        i32::from(array_classes::portable_builtin_receiver(
                            &mut caller,
                            state,
                            object,
                            &key,
                        )?)
                    };
                }
                results[0] = Val::I32(receiver);
                Ok(())
            });
            linker.define(&store, import.module(), import.name(), guard)?;
            continue;
        }
        let call = Call::parse(&key).context("invalid builtin dispatch name")?;
        let application = import.module() == dynamic_class::APPLICATION_BUILTIN_DISPATCH_MODULE;
        let shared = import.module() == dynamic_class::VIRTUAL_DISPATCH_MODULE;
        if (application || shared) && call.dispatch.interface {
            let classes = &mut state(store.data_mut()).defined_classes;
            Arc::make_mut(&mut classes.interface_callbacks)
                .entry(key.clone())
                .or_insert_with(|| call.dispatch.clone());
        }
        let loader_slot = dynamic_class::LOADER_CALLBACKS.iter().position(|op| {
            call.dispatch.name == op.name && call.dispatch.descriptor == op.descriptor
        });
        let func = Func::new(&mut store, ty, move |mut caller, args, results| {
            let object = args[0]
                .unwrap_anyref()
                .context("missing builtin receiver")?
                .to_rooted(&mut caller)?;
            if let Some(slot) = loader_slot
                && array_classes::call_loader(&mut caller, state, object, slot, args, results)?
            {
                return Ok(());
            }
            // Runtime proxies must call application handlers in their
            // original image, including when the receiver is shared.
            if call.dispatch.name == "invoke"
                && call.dispatch.descriptor == "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;"
                && array_classes::call_registered_proxy(&mut caller, state, object, args, results)?
            {
                return Ok(());
            }
            if application {
                let receiver = object
                    .rooted_struct(&mut caller)?
                    .context("invalid application receiver")?;
                let id = linkage::receiver_id(&mut caller, state, receiver)?
                    .context("missing application receiver class")?;
                let (image, entry) = call.application(&mut caller, state, wasi, id, &key)?;
                return array_classes::call(&mut caller, state, image, entry, args, results);
            }
            let class = match array_classes::dispatch_receiver(&mut caller, state, object)? {
                Some(array_classes::DispatchReceiver::Builtin(class)) => class,
                Some(array_classes::DispatchReceiver::Application(mirror)) if shared => {
                    let id = linkage::linkage_id(&mut caller, state, mirror)?
                        .context("missing application receiver class")?;
                    let (image, entry) = call.application(&mut caller, state, wasi, id, &key)?;
                    return array_classes::call(&mut caller, state, image, entry, args, results);
                }
                _ => return Err(wasmtime::format_err!("unknown builtin receiver class")),
            };
            // A default method can call back into a proxy in another image.
            // Keep method handles and JavaBeans target reflection in the
            // handler's creating image, including calls from runtime proxies.
            let event_handler = class == "java/beans/EventHandler";
            if (event_handler || class == dynamic_class::HANDLE_PROXY_HANDLER || class == dynamic_class::LAMBDA_PROXY_HANDLER)
                && call.dispatch.name == "invoke"
                && call.dispatch.descriptor == "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;"
            {
                wasmtime::bail!("missing proxy origin");
            }
            if let Some(owner) = Owner::of(&class)
                && let Some(query) = owner.find(
                    call.release.release(),
                    &call.dispatch.name,
                    &call.dispatch.descriptor,
                )
                && array_classes::dispatch_metadata(
                    &mut caller,
                    state,
                    object,
                    query,
                    args,
                    results,
                )?
            {
                return Ok(());
            }
            let abi = linkage::builtin_abi(&mut caller);
            let cached = state(caller.data_mut())
                .defined_classes
                .builtin_dispatch_images
                .get(&abi)
                .and_then(|dispatches| dispatches.get(&key))
                .and_then(|images| images.get(&class))
                .copied();
            let (image, entry) = if let Some(cached) = cached {
                cached
            } else {
                let linked = call.compile(&mut caller, state, wasi, &class, abi)?;
                state(caller.data_mut())
                    .defined_classes
                    .builtin_dispatch_images
                    .entry(abi)
                    .or_default()
                    .entry(key.clone())
                    .or_default()
                    .insert(class, linked);
                linked
            };
            array_classes::call(&mut caller, state, image, entry, args, results)
        });
        linker.define(&store, import.module(), import.name(), func)?;
    }
    Ok(())
}
