//! Named temporary filesystem entries and their startup directory.

mod classic;

use unjw::wasm::{
    SYSTEM_PROPERTY_ENV_PREFIX,
    archive_runtime::{
        Import, MODULE,
        filesystem::{path_io, temporary as abi},
    },
};
use crate::runtime_cli::entropy::rand_bytes;
use wasmtime::{Caller, Linker, Result};

use super::{GuestArray, Location, Runtime, absolute, char_array, cwd, units};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::NioTemporaryDirectory.name(),
        move |mut caller: Caller<'_, T>, chars: GuestArray, operation: i32| {
            let property = match operation {
                abi::STARTUP => {
                    let key = format!("{SYSTEM_PROPERTY_ENV_PREFIX}{}", abi::PROPERTY);
                    let state = runtime(caller.data_mut());
                    Some(
                        state
                            .environment
                            .get(&key)
                            .map_or(abi::DEFAULT, String::as_str)
                            .encode_utf16()
                            .collect(),
                    )
                }
                abi::LEGACY_CACHED => runtime(caller.data_mut())
                    .legacy_temporary_directory
                    .clone(),
                abi::CLASSIC_CACHED => runtime(caller.data_mut())
                    .legacy_file_temporary_directory
                    .clone(),
                abi::LEGACY_INSTALL | abi::CLASSIC_INSTALL => {
                    let value = units(&mut caller, &chars)?;
                    let state = runtime(caller.data_mut());
                    let cache = if operation == abi::LEGACY_INSTALL {
                        &mut state.legacy_temporary_directory
                    } else {
                        &mut state.legacy_file_temporary_directory
                    };
                    Some(cache.get_or_insert(value).clone())
                }
                _ => wasmtime::bail!("unknown temporary directory operation"),
            };
            property
                .map(|value| char_array(&mut caller, &chars, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NioTemporaryName.name(),
        |mut caller: Caller<'_, T>, prefix: GuestArray, suffix: GuestArray| {
            let number = random_number()?.to_string();
            let mut name = units(&mut caller, &prefix)?;
            name.extend(number.encode_utf16());
            name.extend(units(&mut caller, &suffix)?);
            char_array(&mut caller, &prefix, name)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NioCreateEntry.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, directory: i32, mode: i32| {
            let path = units(&mut caller, &path)?;
            let state = runtime(caller.data_mut());
            let Some(location) = String::from_utf16(&absolute(&path, cwd(state)))
                .ok()
                .and_then(|path| Location::absolute(state, &path))
            else {
                return Ok(path_io::DENIED);
            };
            Ok(create(location, directory != 0, mode))
        },
    )?;
    classic::link(linker, runtime)
}

fn random_number() -> Result<u64> {
    let mut random = [0u8; 8];
    rand_bytes(&mut random)?;
    Ok(u64::from_ne_bytes(random))
}

#[cfg(target_os = "linux")]
fn create(location: Location, directory: bool, mode: i32) -> i32 {
    use crate::runtime_cli::unix_filesystem::open::{open_at, pin_path};
    use rustix::{
        fs::{Mode, OFlags, mkdirat},
        io::Errno,
    };

    if location.dir.perms.write_not_permitted() {
        return path_io::READ_ONLY;
    }
    let mode = mode & 0o777;
    let result = if directory {
        let (parent, name) = location
            .path
            .rsplit_once('/')
            .unwrap_or((".", &location.path));
        pin_path(&location.dir.dir, parent.as_bytes(), true)
            .and_then(|fd| mkdirat(fd, name, Mode::from_raw_mode(mode as u32)))
    } else {
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL;
        open_at(
            location.dir,
            location.path.as_bytes(),
            flags.bits() as i32,
            mode,
        )
        .map(drop)
        .map_err(Errno::from_raw_os_error)
    };
    match result {
        Ok(()) => path_io::OK,
        Err(Errno::EXIST) => path_io::ALREADY_EXISTS,
        Err(Errno::NOENT) => path_io::MISSING,
        Err(Errno::ACCESS | Errno::PERM | Errno::XDEV) => path_io::DENIED,
        Err(Errno::NOTDIR) => path_io::NOT_DIRECTORY_COMPONENT,
        Err(Errno::ROFS) => path_io::READ_ONLY,
        Err(Errno::LOOP) => path_io::UNSAFE_LINK,
        Err(Errno::NAMETOOLONG) => path_io::NAME_TOO_LONG,
        Err(_) => path_io::FAILED,
    }
}

#[cfg(not(target_os = "linux"))]
fn create(location: Location, directory: bool, mode: i32) -> i32 {
    use super::{ErrorCode, in_tokio, output::OpenedFile};
    use unjw::wasm::archive_runtime::filesystem::output;

    // Never silently weaken a requested permission mask or a private temp file.
    if directory || mode != abi::DEFAULT_FILE_MODE {
        return path_io::UNSUPPORTED_OPERATION;
    }
    if location.dir.perms.write_not_permitted() {
        return path_io::READ_ONLY;
    }
    match in_tokio(OpenedFile::open(location, output::EXCLUSIVE)) {
        Ok(_) => path_io::OK,
        Err(ErrorCode::Exist) => path_io::ALREADY_EXISTS,
        Err(ErrorCode::NoEntry) => path_io::MISSING,
        Err(ErrorCode::Access | ErrorCode::NotPermitted) => path_io::DENIED,
        Err(ErrorCode::NotDirectory) => path_io::NOT_DIRECTORY_COMPONENT,
        Err(ErrorCode::ReadOnly) => path_io::READ_ONLY,
        Err(ErrorCode::Loop) => path_io::UNSAFE_LINK,
        Err(ErrorCode::NameTooLong) => path_io::NAME_TOO_LONG,
        Err(_) => path_io::FAILED,
    }
}
