//! File-name mapping and diagnostics for JNI libraries outside the archive bindings.

#[cfg(feature = "native-access")]
mod access;

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};

use unjw::wasm::{
    SYSTEM_PROPERTY_ENV_PREFIX,
    archive_runtime::{Import, MODULE, filesystem, native_library as abi},
};
use wasmtime::{Caller, Linker, Result};

use crate::runtime_cli::archive::{
    Runtime, filesystem as legacy_file,
    http::{GuestArray, char_array, units},
};

const MAX_MAPPED_NAME_UNITS: usize = 240;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    #[cfg(feature = "native-access")]
    access::link(linker, runtime)?;
    let library_path_key = format!("{SYSTEM_PROPERTY_ENV_PREFIX}java.library.path");
    linker.func_wrap(
        MODULE,
        Import::NativeLibrary.name(),
        move |mut caller: Caller<'_, T>, argument: GuestArray, operation: i32, release: i32, _loader: i32| {
            let name = units(&mut caller, &argument)?;
            #[cfg(feature = "native-access")]
            if operation != abi::MAP_NAME {
                use wasmtime::AsContext;
                let epoch = caller.as_context().gc_weak_collection_epoch();
                runtime(caller.data_mut()).prune_native_loaders(epoch);
            }
            #[cfg(feature = "native-access")]
            if matches!(operation, abi::LOAD_NAME | abi::LOAD_PATH | abi::LOAD_FROM_LOADER)
                && let Ok(text) = String::from_utf16(&name)
                && let Some(result) = access::load(runtime(caller.data_mut()), &library_path_key,
                    &text, operation, release, _loader)
            {
                let (status, message) = match result {
                    Ok(()) => (abi::MAPPED, String::new()),
                    Err(message) => (abi::UNBOUND, message),
                };
                return Ok((status, char_array(&mut caller, &argument, message.encode_utf16())?));
            }
            let (status, result) = match operation {
                abi::LOAD_PATH => (abi::UNBOUND, load_path(&name, release)),
                abi::LOAD_FROM_LOADER => {
                    let absolute = String::from_utf16(&name)
                        .is_ok_and(|p| std::path::Path::new(&p).is_absolute());
                    let prefix = if absolute {
                        "Can't load "
                    } else {
                        "ClassLoader.findLibrary failed to return an absolute path: "
                    };
                    (abi::UNBOUND, message(prefix, &name))
                }
                abi::LOAD_NAME if name.contains(&filesystem::SEPARATOR) => (
                    abi::UNBOUND,
                    message(
                        "Directory separator should not appear in library name: ",
                        &name,
                    ),
                ),
                abi::LOAD_NAME | abi::MAP_NAME if name.len() > MAX_MAPPED_NAME_UNITS => {
                    (abi::BAD_NAME, "name too long".encode_utf16().collect())
                }
                abi::LOAD_NAME => {
                    let path = runtime(caller.data_mut())
                        .environment
                        .get(&library_path_key)
                        .map_or("", String::as_str);
                    (abi::UNBOUND, load_name(&name, path, release))
                }
                abi::MAP_NAME => {
                    let mapped = DLL_PREFIX
                        .encode_utf16()
                        .chain(name)
                        .chain(DLL_SUFFIX.encode_utf16());
                    (abi::MAPPED, mapped.collect())
                }
                _ => return Err(wasmtime::format_err!("invalid native library operation")),
            };
            Ok((status, char_array(&mut caller, &argument, result)?))
        },
    )?;
    Ok(())
}

fn load_path(path: &[u16], release: i32) -> Vec<u16> {
    if path.first() != Some(&filesystem::SEPARATOR) {
        return message("Expecting an absolute path of the library: ", path);
    }
    if release >= 17 {
        return message("Can't load library: ", &legacy_file::normalize(path));
    }
    message("Can't load library: ", path)
}

fn load_name(name: &[u16], library_path: &str, release: i32) -> Vec<u16> {
    let mut result = message("no ", name);
    result.extend(" in java.library.path".encode_utf16());
    if release >= 11 {
        result.extend(": ".encode_utf16());
        if release == 11 {
            let separator = char::from_u32(filesystem::PATH_SEPARATOR.into()).unwrap();
            let paths: Vec<_> = library_path
                .split(separator)
                .map(|path| if path.is_empty() { "." } else { path })
                .collect();
            result.extend(format!("[{}]", paths.join(", ")).encode_utf16());
        } else {
            result.extend(library_path.encode_utf16());
        }
    }
    result
}

fn message(prefix: &str, value: &[u16]) -> Vec<u16> {
    prefix.encode_utf16().chain(value.iter().copied()).collect()
}
