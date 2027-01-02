//! Files.copy and Files.move using the source and destination capabilities.

use unjw::wasm::archive_runtime::filesystem::{move_file as mv, path_io};
use wasmtime_wasi::p2::FsError;

use super::*;

const BUFFER: u64 = 64 * 1024;
type Directory = Resource<Descriptor>;
type Outcome<T> = std::result::Result<T, Failure>;

struct Failure {
    error: ErrorCode,
    path: i32,
    atomic: bool,
}

impl Failure {
    fn at(path: i32, error: ErrorCode) -> Self {
        Self {
            error,
            path,
            atomic: false,
        }
    }

    fn code(&self) -> i32 {
        match self.error {
            ErrorCode::CrossDevice | ErrorCode::Unsupported if self.atomic => {
                mv::ATOMIC_UNSUPPORTED
            }
            ErrorCode::NoEntry => path_io::MISSING,
            ErrorCode::Exist => path_io::ALREADY_EXISTS,
            ErrorCode::Access => path_io::DENIED,
            ErrorCode::NotEmpty if self.path != mv::BOTH => path_io::DIRECTORY_NOT_EMPTY,
            _ => path_io::FAILED,
        }
    }

    fn reason(&self) -> Option<&'static str> {
        match self.code() {
            mv::ATOMIC_UNSUPPORTED | path_io::FAILED => Some(match self.error {
                ErrorCode::CrossDevice => "Invalid cross-device link",
                ErrorCode::Unsupported => "Operation not supported",
                ErrorCode::NotEmpty => "Directory not empty",
                ErrorCode::NotDirectory => "Not a directory",
                ErrorCode::IsDirectory => "Is a directory",
                ErrorCode::NameTooLong => "File name too long",
                ErrorCode::Loop => "Too many levels of symbolic links",
                ErrorCode::ReadOnly => "Read-only file system",
                ErrorCode::NotPermitted => "Operation not permitted",
                ErrorCode::InsufficientSpace => "No space left on device",
                ErrorCode::Busy => "Device or resource busy",
                ErrorCode::Invalid => "Invalid argument",
                _ => "Input/output error",
            }),
            _ => None,
        }
    }
}

pub fn link<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    for import in [Import::PathMove, Import::PathCopy] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  source: GuestArray,
                  target: GuestArray,
                  options: i32| {
                let from = units(&mut caller, &source)?;
                let to = units(&mut caller, &target)?;
                let environment = runtime(caller.data_mut());
                let result = if matches!(import, Import::PathCopy) {
                    in_tokio(copy_path(environment, &from, &to, options))
                } else {
                    in_tokio(rename(environment, &from, &to, options))
                };
                let Err(failure) = result else {
                    return Ok((path_io::OK, mv::BOTH, None));
                };
                let reason = failure
                    .reason()
                    .map(|reason| char_array(&mut caller, &source, reason.encode_utf16()))
                    .transpose()?;
                Ok((failure.code(), failure.path, reason))
            },
        )?;
    }
    Ok(())
}

fn location(runtime: &impl Context, path: &[u16], file: i32) -> Outcome<Location> {
    let denied = || Failure::at(file, ErrorCode::Access);
    let name = String::from_utf16(&absolute(path, cwd(runtime))).map_err(|_| denied())?;
    Location::absolute(runtime, &name).ok_or_else(denied)
}

async fn rename(runtime: &impl Context, from: &[u16], to: &[u16], options: i32) -> Outcome<()> {
    let mut filesystem = Filesystem::default();
    let from = location(runtime, from, mv::SOURCE)?;
    let to = location(runtime, to, mv::TARGET)?;
    let (source, from) = filesystem
        .location(from)
        .map_err(|_| Failure::at(mv::SOURCE, ErrorCode::Io))?;
    let (target, to) = filesystem
        .location(to)
        .map_err(|_| Failure::at(mv::TARGET, ErrorCode::Io))?;
    let mut view = filesystem.view();
    let atomic = options & mv::ATOMIC != 0;
    if atomic {
        return move_on_host(&mut view, &source, &from, &target, &to, false)
            .await
            .map_err(|error| Failure {
                error,
                path: mv::BOTH,
                atomic,
            });
    }

    let from_stat = view
        .stat_at(copy(&source), PathFlags::empty(), from.clone())
        .await
        .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
    if same_or_prepare_target(
        &mut view,
        &source,
        &from,
        &target,
        &to,
        PathFlags::empty(),
        options,
    )
    .await?
    {
        return Ok(());
    }

    let exclusive = options & mv::REPLACE == 0;
    match move_on_host(&mut view, &source, &from, &target, &to, exclusive).await {
        Ok(()) => Ok(()),
        Err(ErrorCode::CrossDevice) => {
            cross_device(&mut view, &source, &from, &target, &to, from_stat).await
        }
        Err(ErrorCode::Exist) if exclusive => Err(Failure::at(mv::TARGET, ErrorCode::Exist)),
        Err(error) => Err(Failure::at(mv::BOTH, error)),
    }
}

async fn same_or_prepare_target(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    follow: PathFlags,
    options: i32,
) -> Outcome<bool> {
    let previous = match view
        .stat_at(copy(target), PathFlags::empty(), to.into())
        .await
    {
        Ok(previous) => previous,
        Err(error) if error.downcast_ref() == Some(&ErrorCode::NoEntry) => return Ok(false),
        Err(error) => return Err(Failure::at(mv::TARGET, error_code(error))),
    };
    let left = view
        .metadata_hash_at(copy(source), follow, from.into())
        .await
        .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
    let right = view
        .metadata_hash_at(copy(target), PathFlags::empty(), to.into())
        .await
        .map_err(|error| Failure::at(mv::TARGET, error_code(error)))?;
    if left.lower == right.lower && left.upper == right.upper {
        return Ok(true);
    }
    if options & mv::REPLACE == 0 {
        return Err(Failure::at(mv::TARGET, ErrorCode::Exist));
    }
    remove(view, target, to, previous.type_)
        .await
        .map_err(|error| Failure::at(mv::TARGET, error))?;
    Ok(false)
}

async fn copy_path(runtime: &impl Context, from: &[u16], to: &[u16], options: i32) -> Outcome<()> {
    let mut filesystem = Filesystem::default();
    let from = location(runtime, from, mv::SOURCE)?;
    let to = location(runtime, to, mv::TARGET)?;
    let (source, from) = filesystem
        .location(from)
        .map_err(|_| Failure::at(mv::SOURCE, ErrorCode::Io))?;
    let (target, to) = filesystem
        .location(to)
        .map_err(|_| Failure::at(mv::TARGET, ErrorCode::Io))?;
    let follow = if options & mv::NOFOLLOW == 0 {
        PathFlags::SYMLINK_FOLLOW
    } else {
        PathFlags::empty()
    };
    let mut view = filesystem.view();
    let stat = view
        .stat_at(copy(&source), follow, from.clone())
        .await
        .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
    if same_or_prepare_target(&mut view, &source, &from, &target, &to, follow, options).await? {
        return Ok(());
    }
    copy_entry(
        &mut view,
        &source,
        &from,
        &target,
        &to,
        stat.type_,
        follow,
        options & mv::COPY_ATTRIBUTES != 0,
    )
    .await?;
    if options & mv::COPY_ATTRIBUTES != 0 && stat.type_ != DescriptorType::SymbolicLink {
        if let Err(error) = copy_times(&mut view, &target, &to, &stat).await {
            let _ = remove(&mut view, &target, &to, stat.type_).await;
            return Err(Failure::at(mv::TARGET, error));
        }
    }
    Ok(())
}

fn error_code(error: FsError) -> ErrorCode {
    error.downcast_ref().copied().unwrap_or(ErrorCode::Io)
}

async fn remove(
    view: &mut WasiFilesystemCtxView<'_>,
    directory: &Directory,
    path: &str,
    kind: DescriptorType,
) -> std::result::Result<(), ErrorCode> {
    let result = if kind == DescriptorType::Directory {
        view.remove_directory_at(copy(directory), path.into()).await
    } else {
        view.unlink_file_at(copy(directory), path.into()).await
    };
    result.map_err(error_code)
}

async fn cross_device(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    stat: types::DescriptorStat,
) -> Outcome<()> {
    let kind = stat.type_;
    copy_entry(
        view,
        source,
        from,
        target,
        to,
        kind,
        PathFlags::empty(),
        true,
    )
    .await?;
    if kind != DescriptorType::SymbolicLink {
        // Retain the move fallback's best-effort behavior on timestamp updates.
        let _ = copy_times(view, target, to, &stat).await;
    }
    if let Err(error) = remove(view, source, from, kind).await {
        let _ = remove(view, target, to, kind).await;
        return Err(Failure::at(mv::SOURCE, error));
    }
    Ok(())
}

async fn copy_entry(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    kind: DescriptorType,
    follow: PathFlags,
    preserve: bool,
) -> Outcome<()> {
    match kind {
        DescriptorType::RegularFile => {
            copy_file(view, source, from, target, to, follow, preserve).await?
        }
        DescriptorType::Directory => {
            view.create_directory_at(copy(target), to.into())
                .await
                .map_err(|error| Failure::at(mv::TARGET, error_code(error)))?;
            #[cfg(target_os = "linux")]
            if preserve {
                copy_directory_attributes(view, source, from, target, to, follow).await;
            }
        }
        DescriptorType::SymbolicLink => {
            let text = view
                .readlink_at(copy(source), from.into())
                .await
                .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
            view.symlink_at(copy(target), text, to.into())
                .await
                .map_err(|error| Failure::at(mv::TARGET, error_code(error)))?;
        }
        _ => return Err(Failure::at(mv::SOURCE, ErrorCode::Unsupported)),
    }
    Ok(())
}

// Linux copies extended attributes on a best-effort basis. Use the already
// confined descriptors and only expose the same namespace as the user view.
#[cfg(target_os = "linux")]
fn copy_user_attributes(input: &std::fs::File, output: &std::fs::File) {
    use rustix::fs::{XattrFlags, fgetxattr, flistxattr, fsetxattr};
    use unjw::wasm::archive_runtime::filesystem::path_attributes::XATTR_MAX;
    let mut names = vec![0; XATTR_MAX];
    let Ok(len) = flistxattr(input, &mut names[..]) else {
        return;
    };
    if len == 0 {
        return;
    }
    let mut bytes = vec![0; XATTR_MAX];
    for name in names[..len].split(|&b| b == 0) {
        if name.starts_with(b"user.")
            && let Ok(n) = fgetxattr(input, name, &mut bytes[..])
        {
            let _ = fsetxattr(output, name, &bytes[..n], XattrFlags::empty());
        }
    }
}

#[cfg(target_os = "linux")]
async fn copy_directory_attributes(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    follow: PathFlags,
) {
    let Ok(input) = view
        .open_at(
            copy(source),
            follow,
            from.into(),
            OpenFlags::DIRECTORY,
            DescriptorFlags::READ,
        )
        .await
    else {
        return;
    };
    let Ok(output) = view
        .open_at(
            copy(target),
            PathFlags::empty(),
            to.into(),
            OpenFlags::DIRECTORY,
            DescriptorFlags::READ,
        )
        .await
    else {
        return;
    };
    if let (Ok(Descriptor::Dir(input)), Ok(Descriptor::Dir(output))) =
        (view.table.get(&input), view.table.get(&output))
        && !output.perms.write_not_permitted()
    {
        let input = input.dir.clone();
        let output = output.dir.clone();
        let _ = tokio::task::spawn_blocking(move || copy_user_attributes(&input, &output)).await;
    }
}

async fn copy_times(
    view: &mut WasiFilesystemCtxView<'_>,
    target: &Directory,
    to: &str,
    stat: &types::DescriptorStat,
) -> std::result::Result<(), ErrorCode> {
    let time = |value: Option<types::Datetime>| {
        value.map_or(NewTimestamp::NoChange, NewTimestamp::Timestamp)
    };
    view.set_times_at(
        copy(target),
        PathFlags::empty(),
        to.into(),
        time(stat.data_access_timestamp),
        time(stat.data_modification_timestamp),
    )
    .await
    .map_err(error_code)
}

async fn copy_file(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    follow: PathFlags,
    preserve: bool,
) -> Outcome<()> {
    #[cfg(not(target_os = "linux"))]
    let _ = preserve;
    let input = view
        .open_at(
            copy(source),
            follow,
            from.into(),
            OpenFlags::empty(),
            DescriptorFlags::READ,
        )
        .await
        .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
    let output = view
        .open_at(
            copy(target),
            PathFlags::empty(),
            to.into(),
            OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
            DescriptorFlags::WRITE,
        )
        .await
        .map_err(|error| Failure::at(mv::TARGET, error_code(error)))?;

    let result = copy_contents(view, &input, &output).await;
    if result.is_ok() {
        if let (Ok(Descriptor::File(input)), Ok(Descriptor::File(output))) =
            (view.table.get(&input), view.table.get(&output))
        {
            let input = input.file.clone();
            let output = output.file.clone();
            let _ = tokio::task::spawn_blocking(move || {
                #[cfg(target_os = "linux")]
                if preserve {
                    copy_user_attributes(&input, &output);
                }
                if let Ok(metadata) = input.metadata() {
                    let _ = output.set_permissions(metadata.permissions());
                }
            })
            .await;
        }
    } else {
        let _ = remove(view, target, to, DescriptorType::RegularFile).await;
    }
    result
}

async fn copy_contents(
    view: &mut WasiFilesystemCtxView<'_>,
    input: &Resource<Descriptor>,
    output: &Resource<Descriptor>,
) -> Outcome<()> {
    let mut position = 0;
    loop {
        let (chunk, eof) = view
            .read(copy(input), BUFFER, position)
            .await
            .map_err(|error| Failure::at(mv::SOURCE, error_code(error)))?;
        if chunk.is_empty() {
            return if eof {
                Ok(())
            } else {
                Err(Failure::at(mv::SOURCE, ErrorCode::Io))
            };
        }
        let mut left = chunk.as_slice();
        while !left.is_empty() {
            let count = view
                .write(copy(output), left.to_vec(), position)
                .await
                .map_err(|error| Failure::at(mv::TARGET, error_code(error)))?;
            if count == 0 || count > left.len() as u64 {
                return Err(Failure::at(mv::TARGET, ErrorCode::Io));
            }
            position += count;
            left = &left[count as usize..];
        }
    }
}

// Preserve the original EXDEV error, which the current WASI host maps to generic I/O.
#[cfg(target_os = "linux")]
async fn move_on_host(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    exclusive: bool,
) -> std::result::Result<(), ErrorCode> {
    use crate::open::pin_path;
    use rustix::{
        fs::{RenameFlags, renameat, renameat_with},
        io::Errno,
    };

    let dir = |handle: &Directory| -> std::result::Result<Dir, ErrorCode> {
        match view.table.get(handle) {
            Ok(Descriptor::Dir(dir)) => Ok(dir.clone()),
            _ => Err(ErrorCode::BadDescriptor),
        }
    };
    let source = dir(source)?;
    let target = dir(target)?;
    if source.perms.write_not_permitted()
        || target.perms.write_not_permitted()
        || source.perms != target.perms
    {
        return Err(ErrorCode::NotPermitted);
    }
    let from = from.to_owned();
    let to = to.to_owned();
    tokio::task::spawn_blocking(move || {
        let parent = |directory: &Dir, path: &str| {
            pin_path(&directory.dir, path.as_bytes(), true).map_err(|error| {
                if error == Errno::XDEV {
                    ErrorCode::Access
                } else {
                    rename_error(error)
                }
            })
        };
        let (from_parent, from) = from.rsplit_once('/').unwrap_or((".", &from));
        let (to_parent, to) = to.rsplit_once('/').unwrap_or((".", &to));
        let source = parent(&source, from_parent)?;
        let target = parent(&target, to_parent)?;
        if exclusive {
            renameat_with(&source, from, &target, to, RenameFlags::NOREPLACE)
        } else {
            renameat(&source, from, &target, to)
        }
        .map_err(rename_error)
    })
    .await
    .map_err(|_| ErrorCode::Io)?
}

#[cfg(target_os = "linux")]
fn rename_error(error: rustix::io::Errno) -> ErrorCode {
    use rustix::io::Errno;
    match error {
        Errno::XDEV => ErrorCode::CrossDevice,
        Errno::ROFS => ErrorCode::ReadOnly,
        other => ErrorCode::from(std::io::Error::from_raw_os_error(other.raw_os_error())),
    }
}

#[cfg(not(target_os = "linux"))]
async fn move_on_host(
    view: &mut WasiFilesystemCtxView<'_>,
    source: &Directory,
    from: &str,
    target: &Directory,
    to: &str,
    _exclusive: bool,
) -> std::result::Result<(), ErrorCode> {
    view.rename_at(copy(source), from.into(), copy(target), to.into())
        .await
        .map_err(error_code)
}
