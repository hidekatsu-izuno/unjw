//! Host bindings for the opt-in, trusted-code native runtime.
use super::*;
use crate::runtime_cli::archive::http::string;
use std::path::Path;

pub(super) fn load(
    rt: &mut Runtime,
    key: &str,
    name: &str,
    op: i32,
    release: i32,
    loader: i32,
) -> Option<Result<(), String>> {
    let file = if matches!(op, abi::LOAD_PATH | abi::LOAD_FROM_LOADER) {
        if !Path::new(name).is_absolute() {
            return None;
        }
        Path::new(name).to_owned()
    } else {
        if name.contains(std::path::MAIN_SEPARATOR)
            || name.contains('/')
            || name.encode_utf16().count() > MAX_MAPPED_NAME_UNITS
        {
            return None;
        }
        let mapped = format!("{DLL_PREFIX}{name}{DLL_SUFFIX}");
        if let Some(path) = rt.environment.get(key) {
            std::env::split_paths(path)
                .map(|dir| {
                    if dir.as_os_str().is_empty() {
                        Path::new(".").join(&mapped)
                    } else {
                        dir.join(&mapped)
                    }
                })
                .find(|p| p.is_file())?
        } else {
            mapped.into()
        }
    };
    // Preserve bare names for the platform loader. Resolving them against
    // the working directory would silently prepend it to the search path.
    let path = if op == abi::LOAD_NAME && !rt.environment.contains_key(key) {
        file
    } else {
        file.canonicalize().ok()?
    };
    // SAFETY: This binary explicitly enables in-process native code. As in
    // Java, the program must trust its library path and the JNI implementation.
    let loaded = unsafe { rt.native_libraries.open_for(&path, Some(release), loader) };
    if loaded.is_err() && !path.is_absolute() {
        return None;
    }
    Some(loaded.map(|_| ()))
}

fn words<T>(caller: &mut Caller<'_, T>, array: &GuestArray) -> Result<Vec<i64>> {
    let len = array.len(&*caller)? as usize;
    wasmtime::ensure!(len <= 255, "invalid native argument count");
    let mut slots = vec![0; len];
    array.copy_i64_range_to_slice(caller, 0, &mut slots)?;
    Ok(slots)
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::NativeWarning.name(),
        move |mut caller: Caller<'_, T>, module: GuestArray, owner: GuestArray, method: GuestArray| -> Result<i32> {
            use unjw::wasm::archive_runtime::module_access::NativeMode;
            match runtime(caller.data_mut()).defined_classes.native_mode() {
                NativeMode::Allow => return Ok(0),
                NativeMode::Deny => return Ok(1),
                NativeMode::Warn => {}
            }
            let module = string(&mut caller, &module)?;
            if runtime(caller.data_mut()).native_warnings.insert(module.clone()) {
                let owner = string(&mut caller, &owner)?;
                let method = string(&mut caller, &method)?;
                let label = if module == "ALL-UNNAMED" {
                    "an unnamed module".to_string()
                } else {
                    format!("module {module}")
                };
                eprintln!("WARNING: A restricted method in {} has been called", method.split("::").next().unwrap_or(&method));
                eprintln!("WARNING: {method} has been called by {owner} in {label}");
                eprintln!("WARNING: Use --enable-native-access={module} to avoid a warning for callers in this module");
                eprintln!("WARNING: Restricted methods will be blocked in a future release unless native access is enabled\n");
            }
            Ok(0)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeOpen.name(),
        move |mut caller: Caller<'_, T>, name: GuestArray| -> Result<i32> {
            let name = string(&mut caller, &name)?;
            // SAFETY: libraryLookup is a restricted Java operation in a trusted-code build.
            Ok(unsafe {
                runtime(caller.data_mut())
                    .native_libraries
                    .open(Path::new(&name), None)
            }
            .unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeLoader.name(),
        move |mut caller: Caller<'_, T>, loader: wasmtime::Rooted<wasmtime::StructRef>| -> Result<i32> {
            let weak = wasmtime::WeakGcRef::new_phantom(&mut caller, loader.to_anyref())?;
            let rt = runtime(caller.data_mut());
            let Some(count) = rt.native_loader_count.checked_add(1) else { return Ok(0); };
            rt.native_loader_count = count;
            let id = unjw_native_access::LOADER - count;
            rt.native_loaders.insert(id, weak);
            Ok(id)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeClose.name(),
        move |mut caller: Caller<'_, T>, id: i32| {
            runtime(caller.data_mut()).native_libraries.close_lookup(id);
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeFind.name(),
        move |mut caller: Caller<'_, T>, id: i32, name: GuestArray| -> Result<i64> {
            let name = string(&mut caller, &name)?;
            Ok(runtime(caller.data_mut())
                .native_libraries
                .find(id, &name)
                .unwrap_or(0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeDowncall.name(),
        move |mut caller: Caller<'_, T>,
              id: i64,
              descriptor: GuestArray,
              args: GuestArray,
              fixed: i32,
              capture: i32|
              -> Result<(i64, i32, i32)> {
            let fixed = match fixed {
                -1 => None,
                n if n > 0 => Some(n as usize),
                _ => return Ok((0, 0, 0)),
            };
            let descriptor = string(&mut caller, &descriptor)?;
            let args = words(&mut caller, &args)?;
            let libs = &mut runtime(caller.data_mut()).native_libraries;
            let mut errno = 0;
            let state = (capture != 0).then_some(&mut errno);
            // SAFETY: the Java FFM caller is responsible for matching the C ABI.
            let value = unsafe { libs.downcall(id, &descriptor, &args, fixed, state) };
            Ok(value.map_or((0, 0, 0), |v| {
                (v, descriptor.as_bytes().last().copied().unwrap_or(0) as i32, errno)
            }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NativeInvoke.name(),
        move |mut caller: Caller<'_, T>,
              id: i64,
              descriptor: GuestArray,
              args: GuestArray,
              release: i32,
              is_static: i32|
              -> Result<(i64, i32)> {
            let descriptor = string(&mut caller, &descriptor)?;
            let args = words(&mut caller, &args)?;
            let libs = &mut runtime(caller.data_mut()).native_libraries;
            // SAFETY: matching JNI declarations and conforming native libraries
            // are required by this trusted-code build.
            let value = unsafe { libs.invoke(id, &descriptor, &args, release, is_static != 0) };
            Ok((value.unwrap_or_default(), i32::from(value.is_some())))
        },
    )?;
    Ok(())
}
