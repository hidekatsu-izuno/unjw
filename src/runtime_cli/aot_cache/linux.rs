//! Private, atomically published cache files for Linux's executable mmap.
//!
//! The account and every writer with access to this directory must be trusted.
//! Ownership and mode checks do not authenticate the bytes. Never modify a
//! published inode, even if its directory entry has already been removed.

#![forbid(unsafe_code)]

use std::{
    env,
    fmt::Write as _,
    fs::{self, DirBuilder, File, Permissions},
    hash::{Hash, Hasher},
    io::{self, Write},
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    },
    path::{Path, PathBuf},
};

use openssl::sha::Sha256;
use rustix::fs::{Mode, OFlags, StatVfsMountFlags, fstatvfs, open, openat};
use wasmtime::{Engine, Result};

// Only this module may authorize a file for executable mapping.
pub(super) struct Artifact {
    file: File,
    pub(super) created: bool,
}

impl Artifact {
    // Report the actual opened file, including fallback hits. Never use this
    // diagnostic path to reopen an artifact.
    pub(super) fn path(&self) -> Option<PathBuf> {
        fs::read_link(descriptor_path(&self.file)).ok()
    }

    pub(super) fn into_file(self) -> File {
        self.file
    }
}

pub(super) struct Directory {
    handle: OwnedFd,
    uid: u32,
    writable: bool,
    fallback: Option<Box<Directory>>,
}

impl Directory {
    pub(super) fn open(mounts: &[(PathBuf, String)], directory: Option<&Path>) -> Option<Self> {
        let uid = rustix::process::geteuid().as_raw();
        let mounts = mounts
            .iter()
            .map(|(host, _)| host.canonicalize())
            .collect::<io::Result<Vec<_>>>()
            .ok()?;
        if let Some(path) = directory {
            return Self::open_private(path, uid, &mounts).ok();
        }
        let standard = env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| env::home_dir().map(|home| home.join(".cache")));
        let primary = standard.map(|base| base.join("unjw/aot"));
        let temporary = env::temp_dir().join(format!("unjw-aot-{uid}"));
        Self::open_default(primary.as_deref(), &temporary, uid, &mounts)
    }

    fn open_default(
        primary: Option<&Path>,
        temporary: &Path,
        uid: u32,
        mounts: &[PathBuf],
    ) -> Option<Self> {
        let fallback = || Self::open_private(temporary, uid, mounts).ok();
        let Some(mut directory) =
            primary.and_then(|path| Self::open_private(path, uid, mounts).ok())
        else {
            return fallback();
        };
        // A read-only home may already contain usable native artifacts.
        // Keep reading them, but store new artifacts in the private temp cache.
        if !directory.writable {
            directory.fallback = fallback().map(Box::new);
        }
        Some(directory)
    }

    fn open_private(path: &Path, uid: u32, mounts: &[PathBuf]) -> io::Result<Self> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        match DirBuilder::new().mode(0o700).create(path) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
        let handle = open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        let writable = Self::check_directory(&handle, uid)?;
        let path = fs::read_link(descriptor_path(&handle))?;
        if mounts
            .iter()
            .any(|mount| mount.starts_with(&path) || path.starts_with(mount))
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let flags = fstatvfs(&handle)?.f_flag;
        if flags.contains(StatVfsMountFlags::NOEXEC) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(Self {
            handle,
            uid,
            writable: writable && !flags.contains(StatVfsMountFlags::RDONLY),
            fallback: None,
        })
    }

    // Keep checking the opened directory, not a path that may have been
    // renamed since startup. An already-open descriptor survives chmod.
    fn check_directory(handle: &OwnedFd, uid: u32) -> io::Result<bool> {
        let info = rustix::fs::fstat(handle)?;
        let permissions = info.st_mode & 0o777;
        if info.st_uid != uid || info.st_nlink == 0 || !matches!(permissions, 0o500 | 0o700) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(permissions == 0o700)
    }

    pub(super) fn load<T>(
        &self,
        engine: &Engine,
        wasm: &[u8],
        kind: &[u8],
        compile: impl FnOnce() -> Result<Vec<u8>>,
        map: impl Fn(Artifact) -> Result<T>,
        load: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let key = key(engine, wasm, kind);
        if let Ok(file) = self.read(&key)
            && let Ok(module) = map(Artifact {
                file,
                created: false,
            })
        {
            return Ok(module);
        }
        if let Some(fallback) = self.fallback.as_deref()
            && let Ok(file) = fallback.read(&key)
            && let Ok(module) = map(Artifact {
                file,
                created: false,
            })
        {
            return Ok(module);
        }
        let compiled = compile()?;
        let destination = self.fallback.as_deref().unwrap_or(self);
        if destination.writable
            && let Ok(file) = destination.publish(&key, &compiled)
            && let Ok(module) = map(file)
        {
            return Ok(module);
        }
        load(&compiled)
    }

    fn read(&self, key: &str) -> io::Result<File> {
        Self::check_directory(&self.handle, self.uid)?;
        let file = File::from(openat(
            &self.handle,
            key,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )?);
        let info = file.metadata()?;
        if !info.is_file()
            || info.len() == 0
            || info.uid() != self.uid
            || info.mode() & 0o7777 != 0o400
            || info.nlink() != 1
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(file)
    }

    fn publish(&self, key: &str, contents: &[u8]) -> io::Result<Artifact> {
        if !self.writable || !Self::check_directory(&self.handle, self.uid)? {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let directory = descriptor_path(&self.handle);
        let mut pending = tempfile::Builder::new()
            .prefix(".staged-")
            .tempfile_in(&directory)?;
        pending.write_all(contents)?;
        pending
            .as_file()
            .set_permissions(Permissions::from_mode(0o400))?;
        pending.as_file().sync_all()?;
        // First publisher wins. Reopen the winner read-only and apply the
        // same checks even if another process populated the cache meanwhile.
        let created = match pending.persist_noclobber(directory.join(key)) {
            Ok(_) => true,
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => false,
            Err(error) => return Err(error.error),
        };
        Ok(Artifact {
            file: self.read(key)?,
            created,
        })
    }
}

pub(super) fn descriptor_path(file: &impl AsRawFd) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

fn key(engine: &Engine, wasm: &[u8], kind: &[u8]) -> String {
    let mut hash = CacheHash(Sha256::new());
    b"unjw-aot-v1".hash(&mut hash);
    env!("CARGO_PKG_VERSION").hash(&mut hash);
    kind.hash(&mut hash);
    engine.precompile_compatibility_hash().hash(&mut hash);
    hash.write(wasm);
    let mut name = String::with_capacity(70);
    for byte in hash.0.finish() {
        write!(&mut name, "{byte:02x}").expect("writing to a String");
    }
    name.push_str(".cwasm");
    name
}

struct CacheHash(Sha256);

impl Hasher for CacheHash {
    fn finish(&self) -> u64 {
        u64::from_be_bytes(self.0.clone().finish()[..8].try_into().unwrap())
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_mapped_modules_and_components() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("cache");
        let cache = super::super::Cache {
            directory: Directory::open_private(
                &directory,
                root.path().metadata().unwrap().uid(),
                &[],
            )
            .unwrap()
            .into(),
        };
        let engine = Engine::default();
        let module = wasm_encoder::Module::new().finish();
        let component = wasm_encoder::Component::new().finish();

        let mut stored = Vec::new();
        for _ in 0..2 {
            super::super::module(&engine, &module, Some(&cache)).unwrap();
            super::super::component(&engine, &component, Some(&cache)).unwrap();
            let cache_entries: Vec<_> = [
                key(&engine, &module, b"module"),
                key(&engine, &component, b"component"),
            ]
            .iter()
            .map(|name| {
                cache
                    .directory
                    .read(name)
                    .unwrap()
                    .metadata()
                    .unwrap()
                    .ino()
            })
            .collect();
            if stored.is_empty() {
                stored = cache_entries;
            } else {
                assert_eq!(stored, cache_entries);
            }
        }
        assert_eq!(fs::read_dir(directory).unwrap().count(), 2);
    }

    #[test]
    fn read_only_default_preserves_hits_and_caches_misses_in_temp() {
        let root = tempfile::tempdir().unwrap();
        let uid = root.path().metadata().unwrap().uid();
        let primary = root.path().join("standard");
        let temporary = root.path().join("temporary");
        let engine = Engine::default();
        let original = Directory::open_private(&primary, uid, &[]).unwrap();
        original
            .publish(&key(&engine, b"old", b"module"), b"existing")
            .unwrap();
        fs::set_permissions(&primary, Permissions::from_mode(0o500)).unwrap();
        let mut compilations = 0;
        for _ in 0..2 {
            let cache = Directory::open_default(Some(&primary), &temporary, uid, &[]).unwrap();
            for (bytes, expected) in [(b"old", "existing"), (b"new", "compiled")] {
                let value = cache
                    .load(
                        &engine,
                        bytes,
                        b"module",
                        || {
                            compilations += 1;
                            Ok(b"compiled".to_vec())
                        },
                        |file| Ok(io::read_to_string(file.into_file())?),
                        |_| panic!("expected file-backed artifact"),
                    )
                    .unwrap();
                assert_eq!(value, expected);
            }
        }
        assert_eq!(compilations, 1);
        assert_eq!(fs::read_dir(&primary).unwrap().count(), 1);
        assert_eq!(fs::read_dir(&temporary).unwrap().count(), 1);
        let mounted = [temporary.canonicalize().unwrap()];
        let cache = Directory::open_default(Some(&primary), &temporary, uid, &mounted).unwrap();
        assert!(cache.fallback.is_none());
        fs::set_permissions(primary, Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn competing_publications_keep_the_first_inode() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("cache");
        let uid = root.path().metadata().unwrap().uid();
        let first = Directory::open_private(&path, uid, &[]).unwrap();
        let second = Directory::open_private(&path, uid, &[]).unwrap();
        let key = "module.cwasm";
        let original = first.publish(key, b"first").unwrap();
        let winner = second.publish(key, b"second").unwrap();
        assert!(original.created);
        assert!(!winner.created);
        let original = original.into_file();
        let winner = winner.into_file();
        assert_eq!(
            original.metadata().unwrap().ino(),
            winner.metadata().unwrap().ino()
        );
        assert_eq!(io::read_to_string(winner).unwrap(), "first");
        assert_eq!(io::read_to_string(original).unwrap(), "first");
        assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    }

    #[test]
    fn rejected_entry_stays_untouched_and_never_reaches_mapping() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("cache");
        let uid = root.path().metadata().unwrap().uid();
        let cache = Directory::open_private(&path, uid, &[]).unwrap();
        let engine = Engine::default();
        let wasm = b"input";
        let entry = path.join(key(&engine, wasm, b"module"));
        fs::write(&entry, b"untrusted").unwrap();
        fs::set_permissions(&entry, Permissions::from_mode(0o600)).unwrap();
        let value = cache
            .load(
                &engine,
                wasm,
                b"module",
                || Ok(b"fresh".to_vec()),
                |_| panic!("rejected entry reached the mapper"),
                |bytes| Ok(bytes.to_vec()),
            )
            .unwrap();
        assert_eq!(value, b"fresh");
        assert_eq!(fs::read(entry).unwrap(), b"untrusted");
        assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    }

    #[test]
    fn rechecks_permissions_and_rejects_unusable_entries() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("cache");
        let uid = root.path().metadata().unwrap().uid();
        let cache = Directory::open_private(&path, uid, &[]).unwrap();
        let key = "module.cwasm";
        let entry = path.join(key);
        cache.publish(key, b"valid").unwrap();

        fs::set_permissions(&path, Permissions::from_mode(0o750)).unwrap();
        assert!(cache.read(key).is_err());
        assert!(cache.publish("other.cwasm", b"other").is_err());
        fs::set_permissions(&path, Permissions::from_mode(0o500)).unwrap();
        assert!(cache.read(key).is_ok());
        assert!(cache.publish("other.cwasm", b"other").is_err());
        fs::set_permissions(&path, Permissions::from_mode(0o700)).unwrap();

        let alias = root.path().join("link");
        fs::hard_link(&entry, &alias).unwrap();
        assert!(cache.read(key).is_err());
        assert!(cache.publish(key, b"replacement").is_err());
        fs::remove_file(alias).unwrap();
        fs::set_permissions(&entry, Permissions::from_mode(0o600)).unwrap();
        assert!(cache.read(key).is_err());
        fs::write(&entry, b"").unwrap();
        fs::set_permissions(&entry, Permissions::from_mode(0o400)).unwrap();
        assert!(cache.read(key).is_err());
        assert!(cache.publish(key, b"replacement").is_err());
        assert_eq!(entry.metadata().unwrap().len(), 0);
        assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    }

    #[test]
    fn rejects_guest_mounts_and_symlinks() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("cache");
        let uid = root.path().metadata().unwrap().uid();
        let canonical_root = root.path().canonicalize().unwrap();
        assert!(
            Directory::open_private(&directory, uid, std::slice::from_ref(&canonical_root))
                .is_err()
        );
        let cache = Directory::open_private(&directory, uid, &[]).unwrap();
        let outside = root.path().join("outside");
        fs::write(&outside, b"outside").unwrap();
        let key = "entry.cwasm";
        std::os::unix::fs::symlink(&outside, directory.join(key)).unwrap();
        assert!(cache.read(key).is_err());
        assert!(cache.publish(key, b"cached").is_err());
        assert!(directory.join(key).is_symlink());
        fs::remove_file(directory.join(key)).unwrap();
        let mut entry = cache.publish(key, b"cached").unwrap().into_file();
        let mut contents = Vec::new();
        io::Read::read_to_end(&mut entry, &mut contents).unwrap();
        assert_eq!(contents, b"cached");
        assert_eq!(fs::read(outside).unwrap(), b"outside");
    }
}
