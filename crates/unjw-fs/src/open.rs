//! POSIX opens relative to the filesystem capabilities granted by WASI.

use unjw::wasm::nio_file_abi as abi;

use wasmtime_wasi::filesystem::{Descriptor, Dir};

pub const PATH_MAX: usize = 4096;
const ENOENT: i32 = 2;
const EACCES: i32 = 13;
const ENOTDIR: i32 = 20;

pub fn is_mount_path(dirfd: i32, path: &[u8]) -> bool {
    dirfd == abi::AT_FDCWD || path.starts_with(b"/")
}

pub fn relative(base: Option<&Descriptor>, path: &[u8]) -> Result<(Dir, Vec<u8>), i32> {
    if path.is_empty() {
        return Err(ENOENT);
    }
    match base {
        Some(Descriptor::Dir(dir)) => Ok((dir.clone(), path.to_vec())),
        Some(_) => Err(ENOTDIR),
        None => Err(abi::EBADF),
    }
}

pub fn resolve_mount(mounts: &[(String, Dir)], path: &[u8]) -> Result<(Dir, Vec<u8>), i32> {
    resolve_mount_entry(mounts, path).map(|(_, dir, suffix)| (dir.clone(), suffix.to_vec()))
}

pub fn resolve_mount_entry<'mounts, 'path>(
    mounts: &'mounts [(String, Dir)],
    path: &'path [u8],
) -> Result<(&'mounts [u8], &'mounts Dir, &'path [u8]), i32> {
    if path.is_empty() {
        return Err(ENOENT);
    }
    let path = trim_prefix(path);
    let mut best: Option<(&[u8], &Dir, &[u8])> = None;
    for (name, dir) in mounts {
        let prefix = trim_prefix(name.as_bytes());
        let end = prefix
            .iter()
            .rposition(|&byte| byte != b'/')
            .map_or(0, |last| last + 1);
        let prefix = &prefix[..end];
        let suffix = if prefix.is_empty() {
            path
        } else {
            match path.strip_prefix(prefix) {
                Some([]) => &[],
                Some(rest) if rest.starts_with(b"/") => trim_slashes(rest),
                _ => continue,
            }
        };
        if best.is_none_or(|(previous, _, _)| prefix.len() > previous.len()) {
            best = Some((prefix, dir, suffix));
        }
    }
    let (prefix, dir, suffix) = best.ok_or(EACCES)?;
    Ok((prefix, dir, if suffix.is_empty() { b"." } else { suffix }))
}

fn trim_slashes(path: &[u8]) -> &[u8] {
    let start = path
        .iter()
        .position(|&byte| byte != b'/')
        .unwrap_or(path.len());
    &path[start..]
}

fn trim_prefix(mut path: &[u8]) -> &[u8] {
    loop {
        path = trim_slashes(path);
        match path.strip_prefix(b"./") {
            Some(suffix) => path = suffix,
            None => return if path == b"." { &[] } else { path },
        }
    }
}

#[cfg(target_os = "linux")]
pub fn pin_path(
    directory: &std::fs::File,
    path: &[u8],
    follow: bool,
) -> Result<rustix::fd::OwnedFd, rustix::io::Errno> {
    use rustix::{
        fs::{Mode, OFlags, ResolveFlags, openat2},
        io::Errno,
    };
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    let mut flags = OFlags::PATH | OFlags::CLOEXEC;
    if !follow {
        flags |= OFlags::NOFOLLOW;
    }
    loop {
        match openat2(
            directory,
            OsStr::from_bytes(path),
            flags,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_MAGICLINKS,
        ) {
            Err(Errno::INTR) => continue,
            result => return result,
        }
    }
}

#[cfg(target_os = "linux")]
pub fn open_at(dir: Dir, path: &[u8], flags: i32, mode: i32) -> Result<Descriptor, i32> {
    use rustix::{
        fs::{Mode, OFlags, ResolveFlags, openat2},
        io::Errno,
    };
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    use wasmtime_wasi::filesystem::{File, OpenMode};

    let open_mode = match flags & OFlags::ACCMODE.bits() as i32 {
        0 => OpenMode::READ,
        1 => OpenMode::WRITE,
        2 => OpenMode::READ | OpenMode::WRITE,
        _ => return Err(abi::EINVAL),
    };
    let flags = OFlags::from_bits_retain(flags as _) | OFlags::CLOEXEC;
    let creating = flags.contains(OFlags::CREATE) || flags.contains(OFlags::TMPFILE);
    if (open_mode.contains(OpenMode::WRITE) || creating || flags.contains(OFlags::TRUNC))
        && dir.perms.write_not_permitted()
    {
        return Err(30); // EROFS
    }
    let mode = if creating {
        Mode::from_raw_mode(mode as u32 & 0o7777)
    } else {
        Mode::empty()
    };
    let fd = loop {
        match openat2(
            &dir.dir,
            OsStr::from_bytes(path),
            flags,
            mode,
            ResolveFlags::BENEATH | ResolveFlags::NO_MAGICLINKS,
        ) {
            Ok(fd) => break fd,
            Err(Errno::INTR) => continue,
            Err(Errno::XDEV) => return Err(EACCES),
            Err(error) => return Err(error.raw_os_error()),
        }
    };
    let file = std::fs::File::from(fd);
    let meta = file
        .metadata()
        .map_err(|error| error.raw_os_error().unwrap_or(abi::EIO))?;
    Ok(if meta.is_dir() {
        Descriptor::Dir(Dir::new(file, dir.perms, open_mode, false))
    } else {
        Descriptor::File(File::new(file, dir.perms, open_mode, false))
    })
}

#[cfg(not(target_os = "linux"))]
pub fn open_at(_: Dir, _: &[u8], _: i32, _: i32) -> Result<Descriptor, i32> {
    Err(95) // ENOTSUP
}
