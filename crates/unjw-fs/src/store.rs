//! File-store metadata for a path resolved through a WASI preopen.

use unjw::wasm::archive_runtime::{
    Import, MODULE,
    filesystem::{path_io, store as abi},
};
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{Context, GuestArray, Location, absolute, char_array, cwd, units};

use unjw_host_wasmtime::Handle;

pub fn link<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::FileStoreOpen.name(),
        move |mut caller: Caller<'_, T>, chars: GuestArray, release: i32| {
            let path = units(&mut caller, &chars)?;
            let runtime = runtime(caller.data_mut());
            let location = String::from_utf16(&absolute(&path, cwd(runtime)))
                .ok()
                .and_then(|path| Location::absolute(runtime, &path));
            let Some(location) = location else {
                return Ok((None, path_io::DENIED));
            };
            match platform::Store::open(location, release) {
                Ok(store) => Ok((Some(ExternRef::new(&mut caller, store)?), path_io::OK)),
                Err(status) => Ok((None, status)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileStoreNext.name(),
        move |mut caller: Caller<'_, T>, template: GuestArray, index: i32, release: i32| {
            let rt = runtime(caller.data_mut());
            // Resolve guest names exactly as Files.getFileStore does. Never
            // enumerate host mounts or expose a shadowed preopen.
            for (i, (name, _)) in rt.mounts().iter().enumerate().skip(index as usize) {
                let Some(location) = Location::absolute(rt, name) else {
                    continue;
                };
                let Ok(store) = platform::Store::open(location, release) else {
                    continue;
                };
                let path = name.clone();
                let chars = char_array(&mut caller, &template, path.encode_utf16())?;
                let handle = ExternRef::new(&mut caller, store)?;
                return Ok((Some(handle), Some(chars), (i + 1) as i32));
            }
            Ok((None, None, 0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileStoreText.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray, key: i32| {
            let value = store(&caller, &handle)?.text(key).to_owned();
            char_array(&mut caller, &template, value.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileStoreValue.name(),
        |caller: Caller<'_, T>, handle: Handle, key: i32| Ok(store(&caller, &handle)?.value(key)),
    )?;
    linker.func_wrap(
        MODULE,
        Import::FileStoreSpace.name(),
        |caller: Caller<'_, T>, handle: Handle, key: i32| {
            Ok(match store(&caller, &handle)?.space(key) {
                Ok(value) => (value, path_io::OK),
                Err(status) => (0, status),
            })
        },
    )?;
    Ok(())
}

fn store<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a platform::Store> {
    unjw_host_wasmtime::host_ref(caller, &handle, "invalid file store handle")
}

#[cfg(target_os = "linux")]
mod platform {
    use indexmap::IndexMap;
    use rustix::{
        fs::{
            AtFlags, Mode, OFlags, ResolveFlags, StatxFlags, fgetxattr, fstat, fstatvfs, openat2,
            statx,
        },
        io::Errno,
    };

    use super::{Location, abi, path_io};
    use crate::open::pin_path;

    pub(super) struct Store {
        location: Location,
        release: i32,
        mount_id: u64,
        display: String,
        name: String,
        kind: String,
        readonly: bool,
        posix: bool,
        owner: bool,
        xattrs: bool,
        hash: i32,
    }

    impl Store {
        pub(super) fn open(location: Location, release: i32) -> Result<Self, i32> {
            let allow = ResolveFlags::BENEATH | ResolveFlags::NO_MAGICLINKS;
            let descriptor = pin(&location, release)?;
            let mount_id = statx(&descriptor, "", AtFlags::EMPTY_PATH, StatxFlags::MNT_ID)
                .map_err(|error| status(error, release))?
                .stx_mnt_id;
            let device = fstat(&descriptor)
                .map_err(|error| status(error, release))?
                .st_dev;
            let mount = mount_info(mount_id).ok_or(path_io::FAILED)?;
            let readonly = mount.readonly || location.dir.perms.write_not_permitted();
            let owner = !matches!(mount.kind.as_str(), "msdos" | "vfat" | "fuseblk");
            let posix = owner;
            let xattrs = if mount
                .options
                .split(',')
                .any(|option| option == "user_xattr")
            {
                true
            } else if (release == 8 && matches!(mount.kind.as_str(), "ext3" | "ext4"))
                || mount
                    .options
                    .split(',')
                    .any(|option| option == "nouser_xattr")
            {
                false
            } else if mount.kind == "ext4" {
                true
            } else {
                openat2(
                    &location.dir.dir,
                    location.path.as_str(),
                    OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
                    Mode::empty(),
                    allow,
                )
                .is_ok_and(|fd| {
                    matches!(
                        fgetxattr(fd, c"user.java", &mut [0u8; 1][..]),
                        Ok(_) | Err(Errno::NODATA | Errno::RANGE)
                    )
                })
            };
            let hash = mount.point.bytes().fold(1_i32, |hash, byte| {
                hash.wrapping_mul(31).wrapping_add(i32::from(byte as i8))
            }) ^ (device ^ (device >> 32)) as i32;
            let display = format!("{} ({})", mount.point, mount.name);
            Ok(Self {
                location,
                release,
                mount_id: mount.id,
                display,
                name: mount.name,
                kind: mount.kind,
                readonly,
                posix,
                owner,
                xattrs,
                hash,
            })
        }

        pub(super) fn text(&self, key: i32) -> &str {
            match key {
                abi::NAME => &self.name,
                abi::TYPE => &self.kind,
                _ => &self.display,
            }
        }

        pub(super) fn value(&self, key: i32) -> i64 {
            match key {
                abi::READ_ONLY => i64::from(self.readonly),
                abi::POSIX => i64::from(self.posix),
                abi::OWNER => i64::from(self.owner),
                abi::XATTR => i64::from(self.xattrs),
                abi::IDENTITY => self.mount_id as i64,
                abi::HASH => i64::from(self.hash),
                _ => self.space(key).unwrap_or(-1),
            }
        }

        pub(super) fn space(&self, key: i32) -> Result<i64, i32> {
            let descriptor = pin(&self.location, self.release)?;
            let stat = fstatvfs(&descriptor).map_err(|error| status(error, self.release))?;
            let blocks = match key {
                abi::TOTAL => stat.f_blocks,
                abi::FREE => stat.f_bfree,
                abi::USABLE => stat.f_bavail,
                abi::BLOCK => 1,
                _ => return Err(path_io::FAILED),
            };
            Ok(i64::try_from(stat.f_frsize.saturating_mul(blocks)).unwrap_or(i64::MAX))
        }
    }

    fn pin(location: &Location, release: i32) -> Result<rustix::fd::OwnedFd, i32> {
        pin_path(&location.dir.dir, location.path.as_bytes(), true)
            .map_err(|error| status(error, release))
    }

    #[derive(Clone)]
    struct Mount {
        id: u64,
        parent: u64,
        device: String,
        point: String,
        name: String,
        kind: String,
        options: String,
        readonly: bool,
    }

    fn mount_info(id: u64) -> Option<Mount> {
        let info = std::fs::read("/proc/self/mountinfo").ok()?;
        let info = String::from_utf8_lossy(&info);
        let entries: IndexMap<_, _> = info
            .lines()
            .filter_map(|line| {
                let (before, after) = line.split_once(" - ")?;
                let mut before = before.split_ascii_whitespace();
                let id = before.next()?.parse::<u64>().ok()?;
                let parent = before.next()?.parse::<u64>().ok()?;
                let device = before.next()?.to_owned();
                let point = mount_text(before.nth(1)?);
                let local_options = before.next()?;
                let mut after = after.split_ascii_whitespace();
                let kind = after.next()?.to_owned();
                let name = mount_text(after.next()?);
                let options = format!("{local_options},{}", after.next()?);
                Some((
                    id,
                    Mount {
                        id,
                        parent,
                        device,
                        point,
                        name,
                        kind,
                        options,
                        readonly: local_options.split(',').any(|option| option == "ro"),
                    },
                ))
            })
            .collect();
        let mut mount = entries.get(&id)?;
        // A bind mount on the same device does not add a Java file store.
        while let Some(parent) = entries.get(&mount.parent)
            && parent.id != mount.id
            && parent.device == mount.device
        {
            mount = parent;
        }
        // OpenJDK reads the first entry for this mount point, even when covered by
        // another mount. Retain the visible mount identity for capability lookups.
        let metadata = entries
            .values()
            .find(|entry| entry.point == mount.point)
            .unwrap_or(mount);
        Some(Mount {
            id: mount.id,
            readonly: mount.readonly || metadata.readonly,
            ..metadata.clone()
        })
    }

    fn mount_text(text: &str) -> String {
        text.replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\012", "\n")
            .replace("\\134", "\\")
    }

    fn status(error: Errno, release: i32) -> i32 {
        match error {
            Errno::NOENT => path_io::MISSING,
            Errno::NOTDIR => path_io::NOT_DIRECTORY_COMPONENT,
            Errno::ACCESS | Errno::PERM | Errno::XDEV => path_io::DENIED,
            Errno::LOOP if release == 8 => path_io::SYMLINK_LOOP,
            Errno::LOOP => path_io::UNSAFE_LINK,
            Errno::NAMETOOLONG => path_io::NAME_TOO_LONG,
            _ => path_io::FAILED,
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use super::{Location, path_io};

    pub(super) struct Store;

    impl Store {
        pub(super) fn open(_: Location, _: i32) -> Result<Self, i32> {
            Err(path_io::FAILED)
        }

        pub(super) fn text(&self, _: i32) -> &str {
            ""
        }

        pub(super) fn value(&self, _: i32) -> i64 {
            -1
        }

        pub(super) fn space(&self, _: i32) -> Result<i64, i32> {
            Err(path_io::FAILED)
        }
    }
}
