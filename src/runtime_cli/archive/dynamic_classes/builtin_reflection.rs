//! On-demand invocation adapters for standard-library Method objects.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{collections::HashMap, sync::Arc};

use unjw::{
    java::JavaVersion,
    wasm::{
        archive_runtime::MODULE,
        dynamic_class::{self, BuiltinAbi, BuiltinReflectiveMethod, CompileEntry},
    },
};
use wasmtime::{Caller, EqRef, Func, Instance, Linker, Rooted, Val, error::Context};

use super::{
    super::{Runtime, WasiAccess},
    GuestArray, Import, Object, Payload, Result, array_classes, instantiate_image, linkage,
    linked_archive, signature_descriptor, signature_parameters, string_units,
};

#[derive(Eq, Hash, PartialEq)]
pub(super) struct Invocation {
    method: BuiltinReflectiveMethod,
    release: JavaVersion,
    abi: BuiltinAbi,
    caller: Option<DeclaringClass>,
}

impl Invocation {
    pub(super) fn caller_id(&self) -> Option<i32> {
        match self.caller {
            Some(DeclaringClass::Defined(id)) => Some(id),
            _ => None,
        }
    }
}

#[derive(Eq, Hash, PartialEq)]
enum DeclaringClass {
    Defined(i32),
    Builtin(String),
}

pub(super) type Images = HashMap<Invocation, (Instance, Func)>;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ElDeclaredStatic.name(),
        move |mut caller: Caller<'_, T>, owner: Object, name: GuestArray, release: i32|
              -> Result<i32> {
            let Ok(name) = String::from_utf16(&super::units(&mut caller, &name)?) else {
                return Ok(0);
            };
            if let Some(id) = linkage::linkage_id(&mut caller, state, owner)? {
                let classes = &state(caller.data_mut()).defined_classes;
                if let Some(definition) = classes.classes.get(&id) {
                    let ty = &definition.class;
                    let mask = dynamic_class::PUBLIC_ACCESS | dynamic_class::STATIC_ACCESS;
                    let field = ty.fields().any(|(n, _, flags)| n == name && flags & mask == mask);
                    let method = ty.access() & dynamic_class::INTERFACE_ACCESS == 0
                        && ty.methods().any(|m| m.name == name && m.access & mask == mask);
                    return Ok(i32::from(field || method));
                }
                return Ok(0);
            }
            let owner = mirror_name(&mut caller, owner)?;
            Ok(i32::from(unjw::wasm::declares_importable_static(
                &owner, &name, release as u16,
            )))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InvokeLinkedBuiltinMethod.name(),
        move |mut caller: Caller<'_, T>,
              method: Object,
              calling_class: Object,
              receiver: Option<Rooted<EqRef>>,
              arguments: Option<GuestArray>,
              release: i32| {
            let release = release
                .to_string()
                .parse::<JavaVersion>()
                .map_err(|error| wasmtime::format_err!("{error}"))?;
            let method = declaration(&mut caller, method)?;
            let declaring = if method.uses_caller(release) {
                if let Some(id) = linkage::linkage_id(&mut caller, state, calling_class)? {
                    Some(DeclaringClass::Defined(id))
                } else if linked_archive::is_builtin_mirror(&mut caller, calling_class)? {
                    Some(DeclaringClass::Builtin(mirror_name(
                        &mut caller,
                        calling_class,
                    )?))
                } else {
                    return Err(wasmtime::format_err!(
                        "unknown caller of caller-sensitive Method"
                    ));
                }
            } else {
                None
            };
            let invocation = Invocation {
                method,
                release,
                abi: linkage::builtin_abi(&mut caller),
                caller: declaring,
            };
            let (image, adapter) = compile(&mut caller, state, wasi, invocation)?;
            if let Some(arguments) = arguments
                && let Some(classify) = array_classes::object_classifier(&mut caller)
            {
                let values: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&arguments, &mut caller)?;
                for value in values {
                    array_classes::record_transfer(&mut caller, state, classify, &value)?;
                }
            }
            let mut result = [Val::AnyRef(None)];
            array_classes::call(
                &mut caller,
                state,
                image,
                adapter,
                &[
                    Val::AnyRef(receiver.map(|value| value.to_anyref()).map(Into::into)),
                    Val::AnyRef(arguments.map(|value| value.to_anyref()).map(Into::into)),
                    Val::I32(0),
                ],
                &mut result,
            )?;
            match result[0].anyref().flatten() {
                Some(value) => value.rooted_eqref(&mut caller),
                None => Ok(None),
            }
        },
    )?;
    Ok(())
}

fn compile<T: 'static>(
    caller: &mut Caller<'_, T>,
    state: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    invocation: Invocation,
) -> Result<(Instance, Func)> {
    let classes = &mut state(caller.data_mut()).defined_classes;
    if let Some(&cached) = classes.builtin_reflection_images.get(&invocation) {
        return Ok(cached);
    }
    super::require_compiler()?;
    let method = &invocation.method;
    let wasm = match invocation.caller {
        Some(DeclaringClass::Defined(id)) => {
            let class = Arc::clone(
                &classes
                    .classes
                    .get(&id)
                    .context("missing reflective caller class")?
                    .class,
            );
            linkage::compile(
                caller,
                state,
                &class,
                id,
                CompileEntry::BuiltinReflection(method),
            )
        }
        Some(DeclaringClass::Builtin(ref caller)) => {
            method.compile(invocation.release, Some(caller), invocation.abi)
        }
        None => method.compile(invocation.release, None, invocation.abi),
    }
    .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let image = instantiate_image(caller, state, wasi, &wasm)
        .map_err(|error| wasmtime::format_err!("{error:#}"))?;
    let function = image
        .get_func(&mut *caller, dynamic_class::BUILTIN_DISPATCH_ENTRY)
        .context("missing built-in reflection adapter")?;
    let entry = (image, function);
    state(caller.data_mut())
        .defined_classes
        .builtin_reflection_images
        .insert(invocation, entry);
    Ok(entry)
}

fn declaration<T>(caller: &mut Caller<'_, T>, method: Object) -> Result<BuiltinReflectiveMethod> {
    let owner = method.payload_field(&mut *caller, dynamic_class::METHOD_OWNER as usize)?;
    let owner = owner
        .anyref()
        .flatten()
        .context("missing declaring class")?
        .rooted_struct(&mut *caller)?
        .context("invalid declaring class")?;
    let owner = mirror_name(caller, owner)?;
    let name = method.payload_field(&mut *caller, dynamic_class::METHOD_NAME as usize)?;
    let name = string_units(caller, name)?;
    let parameters =
        method.payload_field(&mut *caller, dynamic_class::METHOD_PARAMETERS as usize)?;
    let parameters = parameters
        .anyref()
        .flatten()
        .context("missing reflected method parameters")?
        .rooted_array(&mut *caller)?
        .context("invalid reflected method parameters")?;
    let parameters = signature_parameters(caller, Some(parameters))?
        .context("invalid reflected method parameter types")?;
    let (name, result) = if let Some(name) = name {
        let result = method.payload_field(&mut *caller, dynamic_class::METHOD_RETURN as usize)?;
        (
            String::from_utf16(&name).context("invalid reflected method name")?,
            signature_descriptor(caller, result)?
                .context("invalid reflected method return type")?,
        )
    } else {
        ("<init>".to_owned(), "V".to_owned())
    };
    Ok(BuiltinReflectiveMethod {
        owner,
        name,
        descriptor: format!("({}){result}", parameters.concat()),
    })
}

fn mirror_name<T>(caller: &mut Caller<'_, T>, mirror: Object) -> Result<String> {
    let name = mirror.payload_field(&mut *caller, dynamic_class::MIRROR_NAME as usize)?;
    let name = string_units(caller, name)?.context("missing Java class name")?;
    Ok(String::from_utf16(&name)
        .context("invalid Java class name")?
        .replace('.', "/"))
}
