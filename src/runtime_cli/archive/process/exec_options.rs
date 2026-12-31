//! Explicit subprocess working directories resolved through guest preopens.

use std::{io, process::Command};

use super::Runtime;

pub(super) fn directory(
    command: &mut Command,
    runtime: &Runtime,
    requested: Option<&str>,
) -> io::Result<()> {
    if let Some(path) = requested {
        explicit_directory(command, runtime, path)?;
    } else if let Some(path) = &runtime.processes.directory {
        command.current_dir(path);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn explicit_directory(command: &mut Command, runtime: &Runtime, path: &str) -> io::Result<()> {
    use std::os::{fd::AsRawFd, unix::process::CommandExt};

    use rustix::io::Errno;

    use crate::runtime_cli::unix_filesystem::open::{pin_path, resolve_mount_entry};

    let path = path.as_bytes();
    if path.is_empty() || path.contains(&0) {
        return Err(io::Error::from_raw_os_error(libc::ENOENT));
    }
    let (mount, relative) = if path.starts_with(b"/") {
        let (_, directory, relative) =
            resolve_mount_entry(&runtime.mounts, path).map_err(io::Error::from_raw_os_error)?;
        (directory, relative)
    } else {
        let (_, directory) = runtime
            .mounts
            .first()
            .ok_or_else(|| io::Error::from_raw_os_error(libc::EACCES))?;
        (directory, path)
    };
    let directory = pin_path(&mount.dir, relative, true).map_err(|error| {
        let error = if error == Errno::XDEV {
            Errno::ACCESS
        } else {
            error
        };
        io::Error::from_raw_os_error(error.raw_os_error())
    })?;
    // SAFETY: The descriptor pins the authorized directory through fork and exec.
    // fchdir is async-signal-safe and runs only in the child.
    unsafe {
        command.pre_exec(move || {
            if libc::fchdir(directory.as_raw_fd()) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn explicit_directory(_: &mut Command, _: &Runtime, _: &str) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "subprocess working directories are unavailable on this host",
    ))
}

pub(super) fn launch_error(error: io::Error, release: i32) -> String {
    let message = error.to_string();
    let Some(errno) = error.raw_os_error() else {
        return message;
    };
    let suffix = format!(" (os error {errno})");
    let detail = message.strip_suffix(&suffix).unwrap_or(&message);
    if release >= 25 {
        format!("Exec failed, error: {errno} ({detail}) ")
    } else {
        format!("error={errno}, {detail}")
    }
}

// Redirects are resolved in the parent, independently of the child cwd.
#[cfg(target_os = "linux")]
pub(super) fn redirect_file(runtime: &Runtime, path: &str, tag: i32) -> io::Result<std::fs::File> {
    use crate::runtime_cli::unix_filesystem::open::{open_at, resolve_mount_entry};
    use wasmtime_wasi::filesystem::Descriptor;
    let path = path.as_bytes();
    let (dir, rel) = if path.starts_with(b"/") {
        let (_, dir, rel) =
            resolve_mount_entry(&runtime.mounts, path).map_err(io::Error::from_raw_os_error)?;
        (dir, rel)
    } else {
        let (_, dir) = runtime
            .mounts
            .first()
            .ok_or_else(|| io::Error::from_raw_os_error(libc::EACCES))?;
        (dir, path)
    };
    let flags = match tag {
        2 => libc::O_RDONLY,
        3 => libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC,
        _ => libc::O_WRONLY | libc::O_CREAT | libc::O_APPEND,
    };
    let Descriptor::File(file) =
        open_at(dir.clone(), rel, flags, 0o666).map_err(io::Error::from_raw_os_error)?
    else {
        return Err(io::Error::from_raw_os_error(libc::EISDIR));
    };
    file.file.try_clone()
}
#[cfg(not(target_os = "linux"))]
pub(super) fn redirect_file(_: &Runtime, _: &str, _: i32) -> io::Result<std::fs::File> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "redirect files unavailable",
    ))
}
