//! Checked access through a confined, pinned filesystem descriptor.

use unjw::wasm::archive_runtime::{Import, MODULE, filesystem::path_io};
use wasmtime::{Caller, Linker, Result};

use super::{Context, GuestArray, Location, absolute, cwd, units};
use crate::platform as unix_filesystem;

pub fn link<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::NioCheckAccess.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, modes: i32| {
            let path = units(&mut caller, &path)?;
            let state = runtime(caller.data_mut());
            let Some(location) = String::from_utf16(&absolute(&path, cwd(state)))
                .ok()
                .and_then(|path| Location::absolute(state, &path))
            else {
                return Ok(path_io::DENIED);
            };
            let result = unix_filesystem::check_access(&location.dir, &location.path, modes);
            if modes == 0
                && result
                    .as_ref()
                    .is_err_and(|error| error.kind() == std::io::ErrorKind::Unsupported)
            {
                use super::ErrorCode;
                return Ok(match location.stat(true) {
                    Ok(_) => path_io::OK,
                    Err(error) => match error.downcast_ref::<ErrorCode>() {
                        Some(ErrorCode::NoEntry) => path_io::MISSING,
                        Some(ErrorCode::Access | ErrorCode::NotPermitted) => path_io::DENIED,
                        Some(ErrorCode::NotDirectory) => path_io::NOT_DIRECTORY_COMPONENT,
                        _ => path_io::FAILED,
                    },
                });
            }
            Ok(result.map_or_else(status, |()| path_io::OK))
        },
    )?;
    Ok(())
}

fn status(error: std::io::Error) -> i32 {
    use std::io::ErrorKind::*;
    #[cfg(target_os = "linux")]
    match error.raw_os_error() {
        Some(libc::EXDEV) => return path_io::DENIED,
        Some(libc::ELOOP) => return path_io::SYMLINK_LOOP,
        Some(libc::EROFS) => return path_io::READ_ONLY,
        Some(libc::ENAMETOOLONG) => return path_io::NAME_TOO_LONG,
        _ => {}
    }
    match error.kind() {
        NotFound => path_io::MISSING,
        PermissionDenied => path_io::DENIED,
        NotADirectory => path_io::NOT_DIRECTORY_COMPONENT,
        Unsupported => path_io::UNSUPPORTED_OPERATION,
        _ => path_io::FAILED,
    }
}
