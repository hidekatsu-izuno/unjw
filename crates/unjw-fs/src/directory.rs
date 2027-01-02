//! Open directory cursors backed by WASI directory-entry streams.

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{self as abi, Import, filesystem::path_io};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context as _};
use wasmtime_wasi::p2::{FsError, bindings::filesystem::types::DirectoryEntryStream};

use super::*;

struct Cursor {
    fs: Filesystem,
    entries: Resource<DirectoryEntryStream>,
}

use unjw_host_wasmtime::Handle;
type OpenDirectory = Arc<Mutex<Option<Cursor>>>;

pub fn link<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DirectoryCreate.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, parents: i32| {
            let path = units(&mut caller, &path)?;
            let Some(location) = location(runtime(caller.data_mut()), &path) else {
                return Ok(path_io::DENIED);
            };
            Ok(match in_tokio(create(location, parents != 0)) {
                Ok(true) => path_io::CREATED_PARENTS,
                Ok(false) => path_io::OK,
                Err(ErrorCode::Exist) => path_io::ALREADY_EXISTS,
                Err(ErrorCode::NotDirectory) => path_io::NOT_DIRECTORY_COMPONENT,
                Err(error) => status(error),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PathDelete.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray| {
            let path = units(&mut caller, &path)?;
            let Some(location) = location(runtime(caller.data_mut()), &path) else {
                return Ok(path_io::DENIED);
            };
            Ok(match in_tokio(delete(location)) {
                Ok(()) => path_io::OK,
                Err(ErrorCode::NotDirectory) => path_io::NOT_DIRECTORY_COMPONENT,
                Err(error) => status(error),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DirectoryOpen.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray| {
            let path = units(&mut caller, &path)?;
            let Some(location) = location(runtime(caller.data_mut()), &path) else {
                return Ok((None, path_io::DENIED));
            };
            match in_tokio(Cursor::open(location)) {
                Ok(cursor) => {
                    let handle = ExternRef::new(&mut caller, Arc::new(Mutex::new(Some(cursor))))?;
                    Ok((Some(handle), path_io::OK))
                }
                Err(error) => Ok((None, status(error))),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DirectoryNext.name(),
        |mut caller: Caller<'_, T>, handle: Handle, chars: GuestArray| {
            let handle = directory_handle(&caller, &handle)?;
            let mut cursor = handle
                .lock()
                .map_err(|_| wasmtime::format_err!("directory cursor lock was poisoned"))?;
            let Some(cursor) = &mut *cursor else {
                return Ok((path_io::OK, None));
            };
            let result = in_tokio(cursor.fs.view().read_directory_entry(copy(&cursor.entries)));
            match result {
                Ok(Some(entry)) => Ok((
                    path_io::OK,
                    Some(char_array(&mut caller, &chars, entry.name.encode_utf16())?),
                )),
                Ok(None) => Ok((path_io::OK, None)),
                Err(_) => Ok((path_io::FAILED, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DirectoryClose.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<()> {
            let handle = directory_handle(&caller, &handle)?;
            handle
                .lock()
                .map_err(|_| wasmtime::format_err!("directory cursor lock was poisoned"))?
                .take();
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ReadSymbolicLink.name(),
        move |mut caller: Caller<'_, T>, chars: GuestArray| {
            let path = units(&mut caller, &chars)?;
            let Some(location) = location(runtime(caller.data_mut()), &path) else {
                return Ok((path_io::DENIED, None));
            };
            let target = in_tokio(read_link(location));
            match target {
                Ok(target) => Ok((
                    path_io::OK,
                    Some(char_array(&mut caller, &chars, target.encode_utf16())?),
                )),
                Err(ErrorCode::Invalid) => Ok((path_io::NOT_LINK, None)),
                Err(error) => Ok((status(error), None)),
            }
        },
    )?;
    Ok(())
}

async fn create(location: Location, parents: bool) -> std::result::Result<bool, ErrorCode> {
    let mut fs = Filesystem::default();
    let (dir, path) = fs.location(location).map_err(|_| ErrorCode::Io)?;
    let mut view = fs.view();
    if parents {
        mkdirs(&mut view, dir, &path, true).await
    } else {
        view.create_directory_at(dir, path)
            .await
            .map(|()| false)
            .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))
    }
}

async fn delete(location: Location) -> std::result::Result<(), ErrorCode> {
    let mut fs = Filesystem::default();
    let (dir, path) = fs.location(location).map_err(|_| ErrorCode::Io)?;
    let mut view = fs.view();
    let fs_error = |error: FsError| error.downcast_ref().copied().unwrap_or(ErrorCode::Io);
    let metadata = view
        .stat_at(copy(&dir), PathFlags::empty(), path.clone())
        .await
        .map_err(fs_error)?;
    if metadata.type_ == types::DescriptorType::Directory {
        view.remove_directory_at(dir, path)
            .await
            .map_err(|error| match fs_error(error) {
                ErrorCode::Exist => ErrorCode::NotEmpty,
                error => error,
            })
    } else {
        view.unlink_file_at(dir, path).await.map_err(fs_error)
    }
}

impl Cursor {
    async fn open(location: Location) -> std::result::Result<Self, ErrorCode> {
        let mut fs = Filesystem::default();
        let (directory, path) = fs.location(location).map_err(|_| ErrorCode::Io)?;
        let mut view = fs.view();
        let directory = view
            .open_at(
                directory,
                PathFlags::SYMLINK_FOLLOW,
                path,
                OpenFlags::DIRECTORY,
                DescriptorFlags::READ,
            )
            .await
            .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))?;
        let entries = view
            .read_directory(directory)
            .await
            .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))?;
        Ok(Self { fs, entries })
    }
}

fn directory_handle<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<OpenDirectory> {
    unjw_host_wasmtime::host_ref_opt::<OpenDirectory, _>(caller, &handle)?
        .cloned()
        .context("invalid directory handle")
}

fn location(runtime: &impl Context, path: &[u16]) -> Option<Location> {
    let absolute = String::from_utf16(&absolute(path, cwd(runtime))).ok()?;
    Location::absolute(runtime, &absolute)
}

async fn read_link(location: Location) -> std::result::Result<String, ErrorCode> {
    let mut fs = Filesystem::default();
    let (dir, path) = fs.location(location).map_err(|_| ErrorCode::Io)?;
    fs.view()
        .readlink_at(dir, path)
        .await
        .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))
}

fn status(error: ErrorCode) -> i32 {
    match error {
        ErrorCode::NoEntry => path_io::MISSING,
        ErrorCode::NotDirectory => path_io::NOT_DIRECTORY,
        ErrorCode::NotEmpty => path_io::DIRECTORY_NOT_EMPTY,
        ErrorCode::Access | ErrorCode::NotPermitted => path_io::DENIED,
        _ => path_io::FAILED,
    }
}
