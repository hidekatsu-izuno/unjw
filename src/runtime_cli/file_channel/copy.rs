//! Positioned transfer between two already-open WASI file capabilities.

use std::{
    fs::{File, Metadata},
    io,
};

use unjw::wasm::nio_file_abi as abi;
use wasmtime::{
    Result,
    component::{Linker, Resource},
};
use wasmtime_wasi::filesystem::{Descriptor, File as WasiFile, OpenMode};

use super::HostState;

pub(in crate::runtime_cli) const CORE_MODULE: &str = "unjw:runtime/file-copy";
pub(in crate::runtime_cli) const INTERFACE: &str = "unjw:runtime/file-copy@0.1.0";

pub(in crate::runtime_cli) fn identity(file: &WasiFile) -> Option<(u64, u64)> {
    file_key(&file.file, &file.file.metadata().ok()?)
        .ok()
        .flatten()
}

pub(in crate::runtime_cli) async fn transfer(
    source: WasiFile,
    target: WasiFile,
    read_at: i64,
    write_at: i64,
    count: i64,
) -> Result<i64> {
    if read_at < 0
        || write_at < 0
        || count < 0
        || !source.open_mode.contains(OpenMode::READ)
        || !target.open_mode.contains(OpenMode::WRITE)
        || target.perms.write_not_permitted()
    {
        return Ok(abi::FAILED);
    }
    if count == 0 {
        return Ok(0);
    }
    let max_size = usize::try_from(count)
        .unwrap_or(usize::MAX)
        .min(isize::MAX as usize);
    let result = tokio::task::spawn_blocking(move || {
        copy_range(
            &source.file,
            &target.file,
            read_at as u64,
            write_at as u64,
            max_size,
        )
    })
    .await?;
    Ok(match result {
        Ok(Some(copied)) => copied as i64,
        Ok(None) => abi::UNSUPPORTED_CASE,
        Err(error) => match error.kind() {
            io::ErrorKind::WouldBlock => abi::UNAVAILABLE,
            io::ErrorKind::Interrupted => abi::INTERRUPTED,
            io::ErrorKind::Unsupported => abi::UNSUPPORTED_CASE,
            _ => abi::FAILED,
        },
    })
}

fn copy_range(
    source: &File,
    target: &File,
    read_at: u64,
    write_at: u64,
    count: usize,
) -> io::Result<Option<usize>> {
    #[cfg(target_os = "linux")]
    {
        use rustix::{fs::copy_file_range, io::Errno};

        let (mut read, mut write) = (read_at, write_at);
        match copy_file_range(source, Some(&mut read), target, Some(&mut write), count) {
            Ok(copied) if copied > 0 => return Ok(Some(copied)),
            Ok(_) | Err(Errno::INVAL | Errno::XDEV | Errno::NOSYS | Errno::NOTSUP) => {}
            Err(error) => return Err(error.into()),
        }
    }
    buffered_copy(source, target, read_at, write_at, count)
}

fn buffered_copy(
    source: &File,
    target: &File,
    read_at: u64,
    write_at: u64,
    count: usize,
) -> io::Result<Option<usize>> {
    let source_metadata = source.metadata()?;
    let target_metadata = target.metadata()?;
    if !source_metadata.is_file() || !target_metadata.is_file() {
        return Ok(None);
    }
    let available = source_metadata
        .len()
        .saturating_sub(read_at)
        .min(count as u64);
    if available == 0 {
        return Ok(Some(0));
    }
    // Leave self-overwrite to OpenJDK's mapped or buffered transfer path.
    // Check the entire range, even when copying just one bounded chunk.
    if read_at < write_at.saturating_add(available) && write_at < read_at.saturating_add(available)
    {
        let source_key = file_key(source, &source_metadata)?;
        let target_key = file_key(target, &target_metadata)?;
        if source_key.is_none() || target_key.is_none() || source_key == target_key {
            return Ok(None);
        }
    }
    let length = available.min(abi::TRANSFER_LIMIT as u64) as usize;
    let mut bytes =
        super::super::native_memory::zeroed(length).ok_or(io::ErrorKind::OutOfMemory)?;
    let read = read_at_position(source, &mut bytes, read_at)?;
    if read == 0 {
        return Ok(Some(0));
    }
    // Update the sequential cursor by the bytes actually written. A short
    // write leaves the unread-by-the-target suffix available for retry.
    write_at_position(target, &bytes[..read], write_at).map(Some)
}

#[cfg(unix)]
pub(in crate::runtime_cli) fn file_key(
    _: &File,
    meta: &Metadata,
) -> io::Result<Option<(u64, u64)>> {
    use std::os::unix::fs::MetadataExt;

    Ok(Some((meta.dev(), meta.ino())))
}

#[cfg(windows)]
pub(in crate::runtime_cli) fn file_key(
    file: &File,
    _: &Metadata,
) -> io::Result<Option<(u64, u64)>> {
    let info = file_information(file)?;
    let id = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok(Some((u64::from(info.dwVolumeSerialNumber), id)))
}

#[cfg(windows)]
pub(in crate::runtime_cli) fn file_information(
    file: &File,
) -> io::Result<windows_sys::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };

    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: file owns the handle and info is writable for the entire call.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

#[cfg(not(any(unix, windows)))]
pub(in crate::runtime_cli) fn file_key(_: &File, _: &Metadata) -> io::Result<Option<(u64, u64)>> {
    Ok(None)
}

#[cfg(unix)]
fn read_at_position(file: &File, bytes: &mut [u8], offset: u64) -> io::Result<usize> {
    use std::os::unix::fs::FileExt;
    file.read_at(bytes, offset)
}

#[cfg(unix)]
fn write_at_position(file: &File, bytes: &[u8], offset: u64) -> io::Result<usize> {
    use std::os::unix::fs::FileExt;
    file.write_at(bytes, offset)
}

#[cfg(windows)]
fn read_at_position(file: &File, bytes: &mut [u8], offset: u64) -> io::Result<usize> {
    use std::os::windows::fs::FileExt;
    file.seek_read(bytes, offset)
}

#[cfg(windows)]
fn write_at_position(file: &File, bytes: &[u8], offset: u64) -> io::Result<usize> {
    use std::os::windows::fs::FileExt;
    file.seek_write(bytes, offset)
}

#[cfg(not(any(unix, windows)))]
fn read_at_position(_: &File, _: &mut [u8], _: u64) -> io::Result<usize> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(any(unix, windows)))]
fn write_at_position(_: &File, _: &[u8], _: u64) -> io::Result<usize> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(in crate::runtime_cli) fn link(linker: &mut Linker<HostState>) -> Result<()> {
    let mut interface = linker.instance(INTERFACE)?;
    interface.func_wrap_async(
        "copy-range",
        |store,
         (source, target, start, destination, count): (
            Resource<Descriptor>,
            Resource<Descriptor>,
            i64,
            i64,
            i64,
        )| {
            Box::new(async move {
                let state = store.data();
                let (Descriptor::File(source), Descriptor::File(target)) =
                    (state.table.get(&source)?, state.table.get(&target)?)
                else {
                    return Ok((abi::UNSUPPORTED_CASE,));
                };
                if state.direct_files.get(&source.file).is_some()
                    || state.direct_files.get(&target.file).is_some()
                {
                    return Ok((abi::UNSUPPORTED_CASE,));
                }
                let (source, target) = (source.clone(), target.clone());
                Ok((transfer(source, target, start, destination, count).await?,))
            })
        },
    )?;
    interface.func_wrap("identity", |store, (file,): (Resource<Descriptor>,)| {
        let Descriptor::File(file) = store.data().table.get(&file)? else {
            return Ok((None,));
        };
        Ok((identity(file),))
    })?;
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn bounded_copy_fallback_keeps_unwritten_bytes_available() {
        let length = abi::TRANSFER_LIMIT as usize;
        let bytes = vec![42; length + 1];
        let source = super::super::super::Temporary::create(&bytes).unwrap();
        let target = super::super::super::Temporary::create(&[]).unwrap();
        let input = File::open(&source.0).unwrap();
        let output = fs::OpenOptions::new().write(true).open(&target.0).unwrap();
        assert_eq!(
            buffered_copy(&input, &output, 0, 0, bytes.len()).unwrap(),
            Some(length)
        );
        assert_eq!(
            buffered_copy(&input, &output, length as u64, length as u64, 10).unwrap(),
            Some(1)
        );
        assert_eq!(fs::read(&target.0).unwrap(), bytes);
        assert_eq!(
            buffered_copy(&input, &output, bytes.len() as u64, 0, 2).unwrap(),
            Some(0)
        );

        let alias = fs::OpenOptions::new().write(true).open(&source.0).unwrap();
        assert_eq!(buffered_copy(&input, &alias, 0, 1, 2).unwrap(), None);
    }
}
