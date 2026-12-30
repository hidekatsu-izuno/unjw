//! Byte-range locks owned by Java's open WASI files.

use std::{
    collections::HashMap,
    fs::File,
    io,
    sync::{Arc, Weak},
    time::Duration,
};

use unjw::wasm::nio_file_abi as abi;
use wasmtime::{
    Result,
    component::{Linker, Resource},
};
use wasmtime_wasi::filesystem::{Descriptor, File as WasiFile, OpenMode};

use super::http_host::HostState;

pub(super) const CORE_MODULE: &str = "unjw:runtime/file-locks";
pub(super) const INTERFACE: &str = "unjw:runtime/file-locks@0.1.0";

#[derive(Default)]
pub(super) struct Locks {
    files: HashMap<usize, Weak<File>>,
}

#[derive(Clone, Copy)]
struct Range {
    start: i64,
    length: i64,
}

impl Range {
    const ALL: Self = Self {
        start: 0,
        length: 0,
    };

    fn new(start: i64, length: i64) -> Option<Self> {
        if start < 0 || length < 0 {
            return None;
        }
        let length = if length == i64::MAX { 0 } else { length };
        start.checked_add(length)?;
        Some(Self { start, length })
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Shared,
    Exclusive,
    Unlock,
}

impl Locks {
    pub(super) async fn lock(
        &mut self,
        descriptor: &WasiFile,
        blocking: bool,
        start: i64,
        length: i64,
        shared: bool,
    ) -> i32 {
        loop {
            match self.try_lock(descriptor, start, length, shared) {
                abi::NO_LOCK if blocking => {
                    // Keep blocking host calls cancellable while a different process owns the range.
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                status => return status,
            }
        }
    }

    pub(super) fn try_lock(
        &mut self,
        descriptor: &WasiFile,
        start: i64,
        length: i64,
        shared: bool,
    ) -> i32 {
        let Some(range) = Range::new(start, length) else {
            return abi::LOCK_FAILED;
        };
        let mode = if shared {
            if !descriptor.open_mode.contains(OpenMode::READ) {
                return abi::LOCK_FAILED;
            }
            Mode::Shared
        } else {
            if !descriptor.open_mode.contains(OpenMode::WRITE)
                || descriptor.perms.write_not_permitted()
            {
                return abi::LOCK_FAILED;
            }
            Mode::Exclusive
        };

        match change_lock(&descriptor.file, range, mode) {
            Ok(()) => {
                self.files.insert(
                    Arc::as_ptr(&descriptor.file) as usize,
                    Arc::downgrade(&descriptor.file),
                );
                abi::LOCKED
            }
            Err(error) if contention(&error) => abi::NO_LOCK,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => abi::LOCK_INTERRUPTED,
            Err(_) => abi::LOCK_FAILED,
        }
    }

    pub(super) fn unlock(&mut self, file: &File, start: i64, length: i64) -> i32 {
        let Some(range) = Range::new(start, length) else {
            return abi::LOCK_FAILED;
        };
        status(unlock(file, range))
    }

    pub(super) fn close(&mut self, file: &Arc<File>) -> i32 {
        // MappedMemoryUtils can still own this open description after the
        // guest descriptor has closed. Release its locks before dropping it.
        let key = Arc::as_ptr(file) as usize;
        if !self.files.contains_key(&key) {
            return 0;
        }
        let result = unlock(file, Range::ALL);
        if result.is_ok() {
            self.files.remove(&key);
        }
        status(result)
    }
}

impl Drop for Locks {
    fn drop(&mut self) {
        for descriptor in self.files.values().filter_map(Weak::upgrade) {
            let _ = unlock(&descriptor, Range::ALL);
        }
    }
}

fn unlock(file: &File, range: Range) -> io::Result<()> {
    loop {
        match change_lock(file, range, Mode::Unlock) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => return result,
        }
    }
}

fn status(result: io::Result<()>) -> i32 {
    if result.is_ok() {
        abi::LOCKED
    } else {
        abi::LOCK_FAILED
    }
}

fn contention(error: &io::Error) -> bool {
    // fcntl uses either EAGAIN or EACCES for overlapping locks. WASI access
    // and the file's open mode have already been checked.
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::PermissionDenied
    )
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn change_lock(file: &File, range: Range, mode: Mode) -> io::Result<()> {
    let l_start = range
        .start
        .try_into()
        .map_err(|_| io::ErrorKind::InvalidInput)?;
    let l_len = range
        .length
        .try_into()
        .map_err(|_| io::ErrorKind::InvalidInput)?;
    let l_type = match mode {
        Mode::Shared => libc::F_RDLCK,
        Mode::Exclusive => libc::F_WRLCK,
        Mode::Unlock => libc::F_UNLCK,
    } as _;
    // OFD locks require l_pid == 0. Only 32-bit MIPS glibc/uClibc
    // layouts can contain private reserved fields.
    #[cfg(not(all(
        any(target_arch = "mips", target_arch = "mips32r6"),
        not(target_env = "musl")
    )))]
    let request = libc::flock {
        l_type,
        l_whence: libc::SEEK_SET as _,
        l_start,
        l_len,
        l_pid: 0,
    };
    #[cfg(all(
        any(target_arch = "mips", target_arch = "mips32r6"),
        not(target_env = "musl")
    ))]
    let request = {
        // SAFETY: flock consists of integer fields and padding; zero
        // initializes the reserved fields, sysid and the required OFD pid.
        let mut request: libc::flock = unsafe { std::mem::zeroed() };
        request.l_whence = libc::SEEK_SET as _;
        request.l_type = l_type;
        request.l_start = l_start;
        request.l_len = l_len;
        request
    };
    // OFD locks conflict with native process locks and isolate distinct opens
    // of the same file within the Wasmtime host process.
    #[cfg(target_os = "linux")]
    {
        use nix::fcntl::{FcntlArg, fcntl};
        fcntl(file, FcntlArg::F_OFD_SETLK(&request))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let mut request = request;
        // SAFETY: fcntl reads the initialized flock only for the duration of the call.
        if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &raw mut request) } < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn change_lock(_: &File, _: Range, _: Mode) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(super) fn link(linker: &mut Linker<HostState>) -> Result<()> {
    let mut interface = linker.instance(INTERFACE)?;
    interface.func_wrap_async(
        "lock",
        |mut store, (file, blocking, start, length, shared): (Resource<Descriptor>, i32, i64, i64, i32)| {
            Box::new(async move {
                let state = store.data_mut();
                let Descriptor::File(file) = state.table.get(&file)? else {
                    return Ok((abi::LOCK_FAILED,));
                };
                let file = file.clone();
                Ok((state.file_locks.lock(&file, blocking != 0, start, length, shared != 0).await,))
            })
        },
    )?;
    interface.func_wrap(
        "unlock",
        |mut store, (file, start, length): (Resource<Descriptor>, i64, i64)| {
            let state = store.data_mut();
            let Descriptor::File(file) = state.table.get(&file)? else {
                return Ok((abi::LOCK_FAILED,));
            };
            Ok((state.file_locks.unlock(&file.file, start, length),))
        },
    )?;
    interface.func_wrap("close", |mut store, (file,): (Resource<Descriptor>,)| {
        let state = store.data_mut();
        let Descriptor::File(file) = state.table.get(&file)? else {
            return Ok((0_i32,));
        };
        Ok((state.file_locks.close(&file.file),))
    })?;
    Ok(())
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
#[test]
fn independent_opens_conflict_only_for_overlapping_exclusive_ranges() -> io::Result<()> {
    let file = tempfile::NamedTempFile::new()?;
    let first = file.as_file();
    let second = file.reopen()?;
    let range = Range::new(4, 3).unwrap();
    change_lock(first, range, Mode::Shared)?;
    change_lock(&second, range, Mode::Shared)?;
    change_lock(&second, Range::new(7, 1).unwrap(), Mode::Exclusive)?;
    let error = change_lock(&second, Range::new(6, 1).unwrap(), Mode::Exclusive).unwrap_err();
    assert!(contention(&error));
    change_lock(first, range, Mode::Unlock)?;
    change_lock(&second, range, Mode::Exclusive)
}
