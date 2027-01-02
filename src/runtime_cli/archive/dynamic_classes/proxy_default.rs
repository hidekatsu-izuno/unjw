//! Resolve and cache direct calls to the default methods of proxy interfaces.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::collections::HashMap;

use unjw::{
    java::JavaVersion,
    wasm::dynamic_class::{self, BuiltinAbi, CompileEntry, MIRROR_NAME, ProxyDefault},
};
use wasmtime::{Caller, Func, Instance, Linker, Result, Val, error::Context};

use super::{
    super::{Runtime, WasiAccess, array_classes},
    GuestArray, Import, MODULE, Object, Payload, instantiate_image, linkage,
    public_methods::guest_array,
    signature_descriptor, signature_parameters, string_units, units,
};

type Adapter = (Instance, Func);
use crate::runtime_cli::archive::GuestRef as Reference;

#[derive(Eq, Hash, PartialEq)]
pub(super) struct Signature {
    name: String,
    descriptor: String,
}

#[derive(Eq, Hash, PartialEq)]
pub(super) struct BuiltinSignature {
    owner: String,
    release: u16,
    abi: BuiltinAbi,
    signature: Signature,
}

pub(super) type BuiltinImages = HashMap<BuiltinSignature, Adapter>;

impl Signature {
    fn read<T>(caller: &mut Caller<'_, T>, metadata: GuestArray) -> Result<Self> {
        let [name, parameters, result, _] =
            crate::runtime_cli::archive::object::rooted_elems(&metadata, &mut *caller)?
                .try_into()
            .ok()
            .context("invalid proxy default method metadata")?;
        let name = guest_array(caller, name)?.context("missing proxy default method name")?;
        let name = units(caller, &name)?;
        let parameters = guest_array(caller, parameters)?;
        let parameters = signature_parameters(caller, parameters)?
            .context("missing proxy default parameter type")?;
        let result =
            signature_descriptor(caller, result)?.context("missing proxy default return type")?;
        Ok(Self {
            name: String::from_utf16_lossy(&name),
            descriptor: format!("({}){result}", parameters.concat()),
        })
    }

    fn method(&self) -> ProxyDefault<'_> {
        ProxyDefault {
            name: &self.name,
            descriptor: &self.descriptor,
        }
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::InvokeProxyDefault.name(),
        move |mut caller: Caller<'_, T>,
              proxy: Object,
              class: Object,
              owner: Object,
              method: Object,
              metadata: GuestArray,
              arguments: Option<GuestArray>,
              release: i32,
              inherited: Option<Func>|
              -> Result<(Reference, i32)> {
            if !eligible(&mut caller, state, class, method, owner, inherited)? {
                return Ok((None, 0));
            }
            let signature = Signature::read(&mut caller, metadata)?;
            let (image, entry) = if let Some(id) = linkage::linkage_id(&mut caller, state, owner)? {
                linked_adapter(&mut caller, state, wasi, id, signature)?
            } else {
                let name = owner.payload_field(&mut caller, MIRROR_NAME as usize)?;
                let name =
                    string_units(&mut caller, name)?.context("missing builtin interface name")?;
                let name = String::from_utf16_lossy(&name).replace('.', "/");
                let release: JavaVersion =
                    release.to_string().parse().map_err(wasmtime::Error::msg)?;
                builtin_adapter(&mut caller, state, wasi, release, name, signature)?
            };
            let mut result = [Val::AnyRef(None)];
            array_classes::call(
                &mut caller,
                state,
                image,
                entry,
                &[
                    Val::AnyRef(Some(proxy.to_anyref().into())),
                    Val::AnyRef(arguments.map(|array| array.to_anyref()).map(Into::into)),
                ],
                &mut result,
            )?;
            let result = result[0]
                .unwrap_anyref()
                .map(|value| value.rooted_eqref(&mut caller))
                .transpose()?
                .flatten();
            Ok((result, 1))
        },
    )?;
    Ok(())
}

fn eligible<T>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    proxy: Object,
    method: Object,
    owner: Object,
    inherited: Option<Func>,
) -> Result<bool> {
    let values = array_classes::proxy_interfaces(caller, state, proxy)?;
    for value in &values {
        let interface = value.unwrap_anyref().context("missing proxy interface")?;
        if crate::runtime_cli::archive::object::ref_eq(
            &*caller,
            interface,
            &owner.to_anyref().into(),
        )? {
            return Ok(true);
        }
    }
    let inherited = inherited.context("missing inherited default method test")?;
    let mut result = [Val::I32(0)];
    for interface in values {
        inherited.call(
            &mut *caller,
            &[interface, Val::AnyRef(Some(method.to_anyref().into()))],
            &mut result,
        )?;
        if result[0].unwrap_i32() != 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

fn linked_adapter<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    id: i32,
    signature: Signature,
) -> Result<Adapter> {
    let definition = &state(caller.data_mut()).defined_classes.classes[&id];
    if let Some(&entry) = definition.proxy_defaults.get(&signature) {
        return Ok(entry);
    }
    let class = definition.class.clone();
    let wasm = linkage::compile(
        caller,
        state,
        &class,
        id,
        CompileEntry::ProxyDefault(signature.method()),
    )
    .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let entry = instantiate(caller, state, wasi, &wasm)?;
    state(caller.data_mut())
        .defined_classes
        .classes
        .get_mut(&id)
        .context("missing default method declaration")?
        .proxy_defaults
        .insert(signature, entry);
    Ok(entry)
}

fn builtin_adapter<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    target: JavaVersion,
    owner: String,
    signature: Signature,
) -> Result<Adapter> {
    let key = BuiltinSignature {
        owner,
        release: target.release(),
        abi: linkage::builtin_abi(caller),
        signature,
    };
    if let Some(&entry) = state(caller.data_mut())
        .defined_classes
        .builtin_proxy_defaults
        .get(&key)
    {
        return Ok(entry);
    }
    super::require_compiler()?;
    let wasm = dynamic_class::compile_builtin_proxy_default(
        target,
        &key.owner,
        key.signature.method(),
        key.abi,
    )
    .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let entry = instantiate(caller, state, wasi, &wasm)?;
    state(caller.data_mut())
        .defined_classes
        .builtin_proxy_defaults
        .insert(key, entry);
    Ok(entry)
}

fn instantiate<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    wasm: &[u8],
) -> Result<Adapter> {
    let image = instantiate_image(caller, state, wasi, wasm)
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let entry = image
        .get_func(caller, dynamic_class::PROXY_DEFAULT_ENTRY)
        .context("missing proxy default method entry")?;
    Ok((image, entry))
}
