//! Guest filesystem operations restricted to the caller's WASI mounts.
pub mod open;
pub mod platform;
use open::resolve_mount;
use platform::query_at;
use std::{borrow::Cow, time::Duration};
use unjw_host_wasmtime::{GuestArray, char_array, object::PayloadAllocator, units};

use unjw::wasm::archive_runtime::{
    self as abi, Import,
    filesystem::{SEPARATOR, attribute, mutation},
};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, Linker, Result, Rooted, StructRef, Val,
    component::{Resource, ResourceTable},
};
use wasmtime_wasi::{
    filesystem::{Descriptor, Dir, WasiFilesystemCtx, WasiFilesystemCtxView},
    p2::bindings::filesystem::types::{
        self, DescriptorFlags, DescriptorType, ErrorCode, HostDescriptor, HostDirectoryEntryStream,
        NewTimestamp, OpenFlags, PathFlags,
    },
    runtime::in_tokio,
};

pub trait Context: 'static {
    fn cwd(&self) -> &str;
    fn mounts(&self) -> &[(String, Dir)];
}

fn cwd(state: &impl Context) -> &str {
    state.cwd()
}
mod access;
pub use access::link as link_access;
mod directory;
pub use directory::link as link_directory;
mod links;
pub use links::link as link_links;
mod move_file;
pub use move_file::link as link_move_file;
mod store;
pub use store::link as link_store;
mod file_time;
pub use file_time::link as link_file_time;
pub fn link_files<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::FileAttribute.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, op: i32, release: i32| -> Result<i64> {
            let path = units(&mut caller, &path)?;
            if op == attribute::IS_ABSOLUTE {
                return Ok(i64::from(path.starts_with(&[SEPARATOR])));
            }
            if op == attribute::IS_HIDDEN {
                let name = path.rsplit(|&unit| unit == SEPARATOR).next().unwrap();
                return Ok(i64::from(
                    !path.contains(&0) && name.starts_with(&[b'.' as u16]),
                ));
            }
            let Some(location) = Location::resolve(runtime(caller.data_mut()), &path, release)
            else {
                return Ok(0);
            };
            Ok(location.attribute(op))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::NioFileTest.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, op: i32, follow: i32| -> Result<i32> {
            let path = units(&mut caller, &path)?;
            let runtime = runtime(caller.data_mut());
            let Ok(path) = String::from_utf16(&absolute(&path, cwd(runtime))) else {
                return Ok(0);
            };
            let Some(location) = Location::absolute(runtime, &path) else {
                return Ok(0);
            };
            let stat = location.stat(follow != 0);
            let result = match op {
                attribute::EXISTS => stat.is_ok(),
                attribute::NOT_EXISTS => {
                    stat.is_err_and(|error| error.downcast_ref() == Some(&ErrorCode::NoEntry))
                }
                attribute::IS_FILE => {
                    stat.is_ok_and(|stat| stat.type_ == DescriptorType::RegularFile)
                }
                attribute::IS_DIRECTORY => {
                    stat.is_ok_and(|stat| stat.type_ == DescriptorType::Directory)
                }
                attribute::IS_SYMBOLIC_LINK => {
                    stat.is_ok_and(|stat| stat.type_ == DescriptorType::SymbolicLink)
                }
                _ => false,
            };
            Ok(i32::from(result))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FileMutation.name(),
        move |mut caller: Caller<'_, T>,
              path: GuestArray,
              dest: Option<GuestArray>,
              argument: i64,
              op: i32,
              release: i32|
              -> Result<i32> {
            let path = units(&mut caller, &path)?;
            let dest = dest.map(|dest| units(&mut caller, &dest)).transpose()?;
            let state = runtime(caller.data_mut());
            let Some(location) = Location::resolve(state, &path, release) else {
                return Ok(if op == mutation::CREATE { -1 } else { 0 });
            };
            let target = dest.and_then(|dest| Location::resolve(state, &dest, release));
            Ok(location.mutate(target, argument, op))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FileList.name(),
        move |mut caller: Caller<'_, T>,
              path: GuestArray,
              release: i32,
              result: GuestArray,
              string: Rooted<StructRef>| {
            let pathname = units(&mut caller, &path)?;
            let Some(location) = Location::resolve(runtime(caller.data_mut()), &pathname, release)
            else {
                return Ok(None);
            };
            let Some(names) = location.entries() else {
                return Ok(None);
            };
            let string_type = string.ty(&caller)?;
            let allocator = PayloadAllocator::new(&mut caller, string_type);
            let mut entries = Vec::with_capacity(names.len());
            for name in names {
                let chars = char_array(&mut caller, &path, name.encode_utf16())?;
                let fields = [Val::AnyRef(Some(chars.to_anyref().into()))];
                let string = PayloadAllocator::allocate(&mut caller, &allocator, &fields)?;
                entries.push(Val::AnyRef(Some(string.to_anyref().into())));
            }
            let array_type = result.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, array_type);
            ArrayRef::new_fixed(&mut caller, &allocator, &entries).map(Some)
        },
    )?;
    Ok(())
}

pub fn normalize(path: &[u16]) -> Vec<u16> {
    let mut normalized = Vec::with_capacity(path.len());
    for &unit in path {
        if unit != SEPARATOR || normalized.last() != Some(&SEPARATOR) {
            normalized.push(unit);
        }
    }
    if normalized.len() > 1 && normalized.last() == Some(&SEPARATOR) {
        normalized.pop();
    }
    normalized
}

pub fn join(parent: &[u16], child: &[u16]) -> Vec<u16> {
    if child.is_empty() {
        return parent.to_vec();
    }
    let separator = parent.last() != Some(&SEPARATOR) && child.first() != Some(&SEPARATOR);
    let child = if parent.last() == Some(&SEPARATOR) {
        child.strip_prefix(&[SEPARATOR]).unwrap_or(child)
    } else {
        child
    };
    parent
        .iter()
        .copied()
        .chain(separator.then_some(SEPARATOR))
        .chain(child.iter().copied())
        .collect()
}

pub fn parent_units(path: &[u16]) -> Option<&[u16]> {
    let index = path.iter().rposition(|&unit| unit == SEPARATOR)?;
    (path.len() > 1).then_some(&path[..index.max(1)])
}

pub fn absolute<'a>(path: &'a [u16], cwd: &str) -> Cow<'a, [u16]> {
    if path.starts_with(&[SEPARATOR]) {
        return Cow::Borrowed(path);
    }
    // Only the working directory is normalized. Preserve the child verbatim.
    let mut full = Vec::with_capacity(cwd.len() + 1 + path.len());
    for unit in cwd.encode_utf16() {
        if unit != SEPARATOR || full.last() != Some(&SEPARATOR) {
            full.push(unit);
        }
    }
    if path.is_empty() {
        if full.len() > 1 && full.last() == Some(&SEPARATOR) {
            full.pop();
        }
    } else {
        if full.last() != Some(&SEPARATOR) {
            full.push(SEPARATOR);
        }
        full.extend_from_slice(path);
    }
    Cow::Owned(full)
}

#[test]
fn absolute_paths_preserve_utf16_and_join_semantics() {
    for cwd in ["", "/", "///", "/tmp//dir/", "日本語/🦀", "abc//"] {
        let parent = normalize(&cwd.encode_utf16().collect::<Vec<_>>());
        for name in ["", "a", ".", "../b", "a//b/", "/a", "//a", "🦀"] {
            let path = name.encode_utf16().collect::<Vec<_>>();
            let resolved = absolute(&path, cwd);
            if name.starts_with('/') {
                assert!(matches!(resolved, Cow::Borrowed(_)));
                assert_eq!(resolved.as_ref(), path);
            } else {
                assert_eq!(resolved.as_ref(), join(&parent, &path));
            }
        }
        assert_eq!(
            absolute(&[0xd800, 0], cwd).as_ref(),
            join(&parent, &[0xd800, 0])
        );
    }
}

pub fn uri_path(mut path: Vec<u16>, directory: bool) -> Vec<u16> {
    const SLASH: u16 = b'/' as u16;
    for unit in &mut path {
        if *unit == SEPARATOR {
            *unit = SLASH;
        }
    }
    if path.starts_with(&[SLASH, SLASH]) {
        // Keep a leading UNC-like name in the path, leaving the URI authority empty.
        path.splice(..0, [SLASH, SLASH]);
    } else if !path.starts_with(&[SLASH]) {
        path.insert(0, SLASH);
    }
    if directory && path.last() != Some(&SLASH) {
        path.push(SLASH);
    }
    path
}

#[derive(Clone)]
pub struct Location {
    pub dir: Dir,
    pub path: String,
}

impl Location {
    pub fn resolve(runtime: &impl Context, path: &[u16], release: i32) -> Option<Self> {
        if (path.is_empty() && release < 25) || path.contains(&0) {
            return None;
        }
        let path = String::from_utf16(&absolute(path, cwd(runtime))).ok()?;
        Self::absolute(runtime, &path)
    }

    pub fn absolute(runtime: &impl Context, path: &str) -> Option<Self> {
        let (dir, path) = resolve_mount(runtime.mounts(), path.as_bytes()).ok()?;
        Some(Self {
            dir,
            path: String::from_utf8(path).ok()?,
        })
    }

    pub fn attribute(self, op: i32) -> i64 {
        let query = match op {
            attribute::READ => Some((4, 0)),
            attribute::WRITE => Some((2, 0)),
            attribute::EXECUTE => Some((1, 0)),
            attribute::TOTAL_SPACE => Some((0, 8)),
            attribute::FREE_SPACE => Some((1, 8)),
            attribute::USABLE_SPACE => Some((2, 8)),
            _ => None,
        };
        if let Some((arg, kind)) = query {
            return query_at(&self.dir, &self.path, arg, kind);
        }
        self.stat(true).map_or(0, |stat| match op {
            attribute::EXISTS => 1,
            attribute::IS_FILE => i64::from(stat.type_ == DescriptorType::RegularFile),
            attribute::IS_DIRECTORY => i64::from(stat.type_ == DescriptorType::Directory),
            attribute::LENGTH => stat.size as i64,
            attribute::LAST_MODIFIED => stat.data_modification_timestamp.map_or(0, |time| {
                (time.seconds as i64)
                    .wrapping_mul(1_000)
                    .wrapping_add(i64::from(time.nanoseconds / 1_000_000))
            }),
            _ => 0,
        })
    }

    pub fn stat(self, follow: bool) -> Result<types::DescriptorStat> {
        in_tokio(async {
            let mut fs = Filesystem::default();
            let (dir, path) = fs.location(self)?;
            let flags = if follow {
                PathFlags::SYMLINK_FOLLOW
            } else {
                PathFlags::empty()
            };
            match fs.view().stat_at(dir, flags, path).await {
                Ok(stat) => Ok(stat),
                Err(error) => Err(error.downcast()?.into()),
            }
        })
    }

    pub fn mutate(self, target: Option<Self>, argument: i64, op: i32) -> i32 {
        in_tokio(async {
            let mut fs = Filesystem::default();
            let Ok((dir, path)) = fs.location(self) else {
                return if op == mutation::CREATE { -1 } else { 0 };
            };
            let mut view = fs.view();
            let ok = match op {
                mutation::CREATE => {
                    let result = view
                        .open_at(
                            dir,
                            PathFlags::empty(),
                            path,
                            OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
                            DescriptorFlags::WRITE,
                        )
                        .await;
                    return match result {
                        Ok(_) => 1,
                        Err(error) if error.downcast_ref() == Some(&ErrorCode::Exist) => 0,
                        Err(_) => -1,
                    };
                }
                mutation::DELETE => {
                    view.unlink_file_at(copy(&dir), path.clone()).await.is_ok()
                        || view.remove_directory_at(dir, path).await.is_ok()
                }
                mutation::MKDIR => view.create_directory_at(dir, path).await.is_ok(),
                mutation::MKDIRS => mkdirs(&mut view, dir, &path, false).await.is_ok(),
                mutation::RENAME => {
                    let Some((new_dir, new_path)) =
                        target.and_then(|target| fs.location(target).ok())
                    else {
                        return 0;
                    };
                    fs.view()
                        .rename_at(dir, path, new_dir, new_path)
                        .await
                        .is_ok()
                }
                mutation::LAST_MODIFIED => {
                    let duration = Duration::from_millis(argument as u64);
                    let mtime = types::Datetime {
                        seconds: duration.as_secs(),
                        nanoseconds: duration.subsec_nanos(),
                    };
                    view.set_times_at(
                        dir,
                        PathFlags::SYMLINK_FOLLOW,
                        path,
                        NewTimestamp::NoChange,
                        NewTimestamp::Timestamp(mtime),
                    )
                    .await
                    .is_ok()
                }
                _ => false,
            };
            i32::from(ok)
        })
    }

    pub fn entries(self) -> Option<Vec<String>> {
        Some(
            self.typed_entries()
                .ok()?
                .into_iter()
                .map(|entry| entry.name)
                .collect(),
        )
    }

    pub fn typed_entries(self) -> std::result::Result<Vec<types::DirectoryEntry>, ErrorCode> {
        in_tokio(async {
            let mut fs = Filesystem::default();
            let (dir, path) = fs.location(self).map_err(|_| ErrorCode::Io)?;
            let mut view = fs.view();
            let error = |error: wasmtime_wasi::p2::FsError| {
                error.downcast_ref().copied().unwrap_or(ErrorCode::Io)
            };
            let directory = view
                .open_at(
                    dir,
                    PathFlags::SYMLINK_FOLLOW,
                    path,
                    OpenFlags::DIRECTORY,
                    DescriptorFlags::READ,
                )
                .await
                .map_err(error)?;
            let entry_stream = view.read_directory(directory).await.map_err(error)?;
            let mut entries = Vec::new();
            while let Some(entry) = view
                .read_directory_entry(copy(&entry_stream))
                .await
                .map_err(error)?
            {
                entries.push(entry);
            }
            Ok(entries)
        })
    }
}

#[derive(Default)]
pub struct Filesystem {
    context: WasiFilesystemCtx,
    pub table: ResourceTable,
}

impl Filesystem {
    pub fn location(&mut self, location: Location) -> Result<(Resource<Descriptor>, String)> {
        let dir = self.table.push(Descriptor::Dir(location.dir))?;
        Ok((dir, location.path))
    }

    pub fn view(&mut self) -> WasiFilesystemCtxView<'_> {
        WasiFilesystemCtxView {
            ctx: &mut self.context,
            table: &mut self.table,
        }
    }
}

pub fn copy<T: 'static>(resource: &Resource<T>) -> Resource<T> {
    Resource::new_borrow(resource.rep())
}

pub async fn mkdirs(
    view: &mut WasiFilesystemCtxView<'_>,
    dir: Resource<Descriptor>,
    path: &str,
    accept_existing_leaf: bool,
) -> std::result::Result<bool, ErrorCode> {
    let mut pending = Vec::new();
    let mut text = path;
    loop {
        match view.create_directory_at(copy(&dir), text.to_owned()).await {
            Ok(()) => break,
            Err(error) if error.downcast_ref() == Some(&ErrorCode::NoEntry) => {
                pending.push(text);
                let Some((parent, _)) = text
                    .rsplit_once('/')
                    .filter(|(parent, _)| !parent.is_empty())
                else {
                    return Err(ErrorCode::NoEntry);
                };
                text = parent;
            }
            Err(error) if error.downcast_ref() == Some(&ErrorCode::Exist) => {
                let flags = if pending.is_empty() {
                    if !accept_existing_leaf {
                        return Err(ErrorCode::Exist);
                    }
                    PathFlags::empty()
                } else {
                    PathFlags::SYMLINK_FOLLOW
                };
                if view
                    .stat_at(copy(&dir), flags, text.to_owned())
                    .await
                    .is_ok_and(|stat| stat.type_ == DescriptorType::Directory)
                {
                    break;
                }
                return Err(if pending.is_empty() {
                    ErrorCode::Exist
                } else {
                    ErrorCode::NotDirectory
                });
            }
            Err(error) => return Err(error.downcast_ref().copied().unwrap_or(ErrorCode::Io)),
        }
    }
    let created_parents = !pending.is_empty();
    while let Some(target) = pending.pop() {
        if let Err(error) = view
            .create_directory_at(copy(&dir), target.to_owned())
            .await
        {
            // A concurrent mkdir of an intermediate parent can be used when it is a directory.
            let flags = if pending.is_empty() {
                PathFlags::empty()
            } else {
                PathFlags::SYMLINK_FOLLOW
            };
            if (pending.is_empty() && !accept_existing_leaf)
                || error.downcast_ref() != Some(&ErrorCode::Exist)
                || !view
                    .stat_at(copy(&dir), flags, target.to_owned())
                    .await
                    .is_ok_and(|stat| stat.type_ == DescriptorType::Directory)
            {
                return Err(error.downcast_ref().copied().unwrap_or(ErrorCode::Io));
            }
        }
    }
    Ok(created_parents)
}
