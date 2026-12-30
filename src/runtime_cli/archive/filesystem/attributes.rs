//! POSIX modes and DOS attributes on a confined open descriptor.

mod user;

use unjw::wasm::archive_runtime::{
    Import, MODULE,
    filesystem::{path_attributes as abi, path_io},
};
use wasmtime::{Caller, Linker, Result};

use super::{GuestArray, Location, Runtime, absolute, cwd, units};

pub(super) fn set_mode(location: Location, mode: i32) -> bool {
    platform::apply(location, abi::SET_MODE, false, mode).is_ok()
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::FileAttributeValue.name(),
        move |mut caller: Caller<'_, T>,
              path: GuestArray,
              operation: i32,
              follow: i32,
              value: i32| {
            let path = units(&mut caller, &path)?;
            let runtime = runtime(caller.data_mut());
            let location = String::from_utf16(&absolute(&path, cwd(runtime)))
                .ok()
                .and_then(|path| Location::absolute(runtime, &path));
            let Some(location) = location else {
                return Ok(-path_io::DENIED);
            };
            Ok(platform::apply(location, operation, follow != 0, value)
                .unwrap_or_else(|status| -status))
        },
    )?;
    user::link(linker, runtime)
}

#[cfg(target_os = "linux")]
pub(super) fn dos_snapshot(
    location: Location,
    follow: bool,
) -> std::result::Result<(std::os::fd::OwnedFd, i32), i32> {
    use rustix::fs::OFlags;
    let fd = platform::open(location, OFlags::RDONLY | OFlags::NONBLOCK, follow)?;
    let flags = platform::dos_value(&fd)?;
    Ok((fd, flags))
}

#[cfg(target_os = "linux")]
mod platform {
    use std::os::fd::OwnedFd;

    use rustix::{
        fs::{Mode, OFlags, ResolveFlags, XattrFlags, fgetxattr, fsetxattr, fstat, openat2},
        io::Errno,
    };

    use super::{Location, abi, path_io};
    use crate::runtime_cli::unix_filesystem::chmod_descriptor;

    const DOS: &std::ffi::CStr = c"user.DOSATTRIB";

    pub(super) fn apply(location: Location, op: i32, follow: bool, value: i32) -> Result<i32, i32> {
        if matches!(op, abi::SET_MODE | abi::SET_DOS | abi::UPDATE_MODE)
            && location.dir.perms.write_not_permitted()
        {
            return Err(path_io::DENIED);
        }
        let access = match op {
            abi::GET_MODE | abi::SET_MODE | abi::UPDATE_MODE => OFlags::PATH,
            abi::GET_DOS | abi::SET_DOS => OFlags::RDONLY | OFlags::NONBLOCK,
            _ => return Err(path_io::FAILED),
        };
        let fd = open(location, access, follow)?;
        match op {
            abi::GET_MODE => Ok(fstat(&fd).map_err(status)?.st_mode as i32),
            abi::SET_MODE => {
                chmod_descriptor(&fd, value as libc::mode_t).map_err(status)?;
                Ok(0)
            }
            abi::UPDATE_MODE => {
                let old = fstat(&fd).map_err(status)?.st_mode as i32 & 0o7777;
                let mask = (value.unsigned_abs() & 0o777) as i32;
                let mode = if value < 0 { old & !mask } else { old | mask };
                chmod_descriptor(&fd, mode as libc::mode_t).map_err(status)?;
                Ok(0)
            }
            abi::GET_DOS => dos_value(&fd),
            abi::SET_DOS => {
                let old = dos_value(&fd)?;
                let mask = value >> 1;
                let new = if value & 1 == 0 {
                    old & !mask
                } else {
                    old | mask
                };
                if new != old {
                    let encoded = format!("0x{new:x}\0");
                    fsetxattr(&fd, DOS, encoded.as_bytes(), XattrFlags::empty()).map_err(status)?;
                }
                Ok(0)
            }
            _ => unreachable!("validated file attribute operation"),
        }
    }

    pub(super) fn open(location: Location, access: OFlags, follow: bool) -> Result<OwnedFd, i32> {
        let links = if follow {
            OFlags::empty()
        } else {
            OFlags::NOFOLLOW
        };
        openat2(
            &location.dir.dir,
            location.path.as_str(),
            access | links | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_MAGICLINKS,
        )
        .map_err(status)
    }

    pub(super) fn dos_value(fd: &OwnedFd) -> Result<i32, i32> {
        let mut buffer = [0u8; 24];
        let count = match fgetxattr(fd, DOS, &mut buffer[..]) {
            Ok(count) => count,
            Err(Errno::NODATA) => return Ok(0),
            Err(error) => return Err(status(error)),
        };
        let text = &buffer[..count];
        let text = text.strip_suffix(&[0]).unwrap_or(text);
        std::str::from_utf8(text)
            .ok()
            .and_then(|text| text.strip_prefix("0x"))
            .and_then(|hex| i32::from_str_radix(hex, 16).ok())
            .filter(|&value| value >= 0)
            .ok_or(path_io::INVALID_DOS)
    }

    pub(super) fn status(error: Errno) -> i32 {
        match error {
            Errno::NOENT => path_io::MISSING,
            Errno::NOTDIR => path_io::NOT_DIRECTORY_COMPONENT,
            Errno::ACCESS | Errno::PERM | Errno::XDEV => path_io::DENIED,
            Errno::LOOP => path_io::UNSAFE_LINK,
            Errno::ROFS => path_io::READ_ONLY,
            Errno::NOTSUP => path_io::UNSUPPORTED_OPERATION,
            _ => path_io::FAILED,
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use super::{Location, path_io};

    pub(super) fn apply(_: Location, _: i32, _: bool, _: i32) -> Result<i32, i32> {
        Err(path_io::UNSUPPORTED_OPERATION)
    }
}
