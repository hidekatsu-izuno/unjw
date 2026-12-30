//! OpenJDK metadata and permission operations on preopened filesystem capabilities.

pub(super) mod open;

use std::fs::File;

use wasmtime::component::{Linker, Resource};
use wasmtime_wasi::{
    filesystem::{Descriptor, Dir, WasiFilesystemView},
    p2::bindings::filesystem::preopens,
};

use super::http_host::HostState;

pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/unix-filesystem@0.1.0";
pub(super) const CORE_MODULE: &str = "unjw:runtime/unix-filesystem";

pub(super) fn mounts(wasi: &mut impl WasiFilesystemView) -> wasmtime::Result<Vec<(String, Dir)>> {
    let mut view = wasi.filesystem();
    let preopens = preopens::Host::get_directories(&mut view)?;
    let mut mounts = Vec::with_capacity(preopens.len());
    for (resource, name) in preopens {
        if let Descriptor::Dir(directory) = view.table.delete(resource)? {
            mounts.push((name, directory));
        }
    }
    Ok(mounts)
}

pub(super) fn link(linker: &mut Linker<HostState>) -> anyhow::Result<()> {
    let mut interface = linker.instance(COMPONENT_INTERFACE)?;
    interface.func_wrap_async(
        "query-at",
        |store,
         (directory, path, argument, operation): (Resource<Descriptor>, String, i32, i32)| {
            Box::new(async move {
                let descriptor = store.data().table.get(&directory)?;
                let Descriptor::Dir(dir) = descriptor else {
                    return Ok((0_i64,));
                };
                let directory = dir.clone();
                let result = tokio::task::spawn_blocking(move || {
                    query_at(&directory, &path, argument, operation)
                })
                .await?;
                Ok((result,))
            })
        },
    )?;
    interface.func_wrap_async(
        "open",
        |mut store,
         (directory, dirfd, address, flags, mode): (
            Option<Resource<Descriptor>>,
            i32,
            i64,
            i32,
            i32,
        )| {
            Box::new(async move {
                Ok((
                    open::component(store.data_mut(), directory, dirfd, address, flags, mode)
                        .await?,
                ))
            })
        },
    )?;
    Ok(())
}

enum Query {
    Access(i32),
    Change {
        access: i32,
        enable: bool,
        owner_only: bool,
    },
    Space(i32),
    NameLimit,
}

pub(super) fn query_at(dir: &Dir, path: &str, argument: i32, operation: i32) -> i64 {
    let query = match (operation, argument) {
        (0, 1 | 2 | 4) => Query::Access(argument),
        (4..=7, 1 | 2 | 4) => Query::Change {
            access: argument,
            enable: operation & 1 != 0,
            owner_only: operation & 2 != 0,
        },
        (8, 0..=2) => Query::Space(argument),
        (9, _) => Query::NameLimit,
        _ => return 0,
    };
    if dir.perms.write_not_permitted() && matches!(query, Query::Access(2) | Query::Change { .. }) {
        return 0;
    }
    platform_query(&dir.dir, path, query)
}

pub(super) fn check_access(dir: &Dir, path: &str, access: i32) -> std::io::Result<()> {
    if access & 2 != 0 && dir.perms.write_not_permitted() {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    platform_access(&dir.dir, path, access)
}

#[cfg(target_os = "linux")]
fn platform_access(dir: &File, path: &str, access: i32) -> std::io::Result<()> {
    let target = open_target(dir, path).map_err(std::io::Error::from)?;
    access_descriptor(&target, access)
}

#[cfg(target_os = "linux")]
fn open_target(dir: &File, path: &str) -> rustix::io::Result<std::os::fd::OwnedFd> {
    open::pin_path(dir, path.as_bytes(), true)
}

#[cfg(target_os = "linux")]
fn access_descriptor(target: &std::os::fd::OwnedFd, access: i32) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: The live O_PATH descriptor pins the target after the confined lookup.
        let status = unsafe {
            libc::syscall(
                libc::SYS_faccessat2,
                target.as_raw_fd(),
                c"".as_ptr(),
                access,
                libc::AT_EMPTY_PATH,
            )
        };
        if status == 0 {
            return Ok(());
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn platform_access(_: &File, _: &str, _: i32) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(target_os = "linux")]
fn platform_query(dir: &File, path: &str, query: Query) -> i64 {
    use nix::unistd::{PathconfVar, fpathconf};
    use rustix::fs::fstatvfs;

    let Ok(target) = open_target(dir, path) else {
        return 0;
    };
    match query {
        Query::Access(access) => i64::from(access_descriptor(&target, access).is_ok()),
        Query::Change {
            access,
            enable,
            owner_only,
        } => i64::from(set_mode(&target, access, enable, owner_only)),
        Query::Space(kind) => {
            let Ok(stat) = fstatvfs(&target) else {
                return 0;
            };
            let blocks = match kind {
                0 => stat.f_blocks,
                1 => stat.f_bfree,
                _ => stat.f_bavail,
            };
            stat.f_frsize.wrapping_mul(blocks) as i64
        }
        Query::NameLimit => {
            // Both an indeterminate limit and a failed query used to return -1.
            let limit = fpathconf(&target, PathconfVar::NAME_MAX)
                .ok()
                .flatten()
                .unwrap_or(-1);
            i64::from(i32::try_from(limit).unwrap_or(i32::MAX))
        }
    }
}

#[cfg(target_os = "linux")]
fn set_mode(target: &std::os::fd::OwnedFd, access: i32, enable: bool, owner_only: bool) -> bool {
    use rustix::fs::{Mode, fstat};

    let Ok(stat) = fstat(target) else {
        return false;
    };
    let current = Mode::from_raw_mode(stat.st_mode).as_raw_mode();
    let access = access as libc::mode_t;
    let mask = if owner_only {
        access << 6
    } else {
        (access << 6) | (access << 3) | access
    };
    let mode = if enable {
        current | mask
    } else {
        current & !mask
    };
    chmod_descriptor(target, mode).is_ok()
}

// rustix 1.1 chmodat rejects AT_EMPTY_PATH. Reopening by name could target
// a replacement file, so keep both java.io and NIO on the pinned descriptor.
#[cfg(target_os = "linux")]
pub(super) fn chmod_descriptor(
    target: &std::os::fd::OwnedFd,
    mode: libc::mode_t,
) -> rustix::io::Result<()> {
    use std::os::fd::AsRawFd;

    rustix::io::retry_on_intr(|| {
        // SAFETY: The borrowed descriptor pins the inode and the empty C path is static.
        let result = unsafe {
            libc::syscall(
                libc::SYS_fchmodat2,
                target.as_raw_fd(),
                c"".as_ptr(),
                mode,
                libc::AT_EMPTY_PATH,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(rustix::io::Errno::from_raw_os_error(
                nix::errno::Errno::last_raw(),
            ))
        }
    })
}

#[cfg(not(target_os = "linux"))]
fn platform_query(_dir: &File, _path: &str, _operation: Query) -> i64 {
    0
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn name_limit_matches_the_opened_filesystem() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let root = File::open(directory.path())?;
    let child = File::create(directory.path().join("child"))?;
    let limit = rustix::fs::fstatvfs(&child)?.f_namemax;
    assert_eq!(
        platform_query(&root, "child", Query::NameLimit),
        limit as i64
    );
    assert_eq!(platform_query(&root, "missing", Query::NameLimit), 0);
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn chmod_targets_original_inode_after_replacement() -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir()?;
    let root = File::open(directory.path())?;
    let path = directory.path().join("entry");
    let original = File::create(&path)?;
    let target = open_target(&root, "entry")?;
    std::fs::rename(&path, directory.path().join("moved"))?;
    let replacement = File::create(&path)?;
    let before = replacement.metadata()?.permissions().mode();
    match chmod_descriptor(&target, 0o400) {
        Err(rustix::io::Errno::NOSYS) => return Ok(()),
        result => result?,
    }
    assert_eq!(original.metadata()?.permissions().mode() & 0o777, 0o400);
    assert_eq!(replacement.metadata()?.permissions().mode(), before);
    Ok(())
}
