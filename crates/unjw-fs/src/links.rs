//! Link creation through WASI descriptors for the selected guest paths.

use unjw::wasm::archive_runtime::{self as abi, Import, filesystem::path_io};
use wasmtime::{Caller, Linker, Result};

use super::{
    Context, ErrorCode, Filesystem, GuestArray, HostDescriptor, Location, PathFlags, absolute,
    char_array, cwd, in_tokio, units,
};

pub fn link<T: 'static, R: Context>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut R,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PathLink.name(),
        move |mut caller: Caller<'_, T>, link: GuestArray, target: GuestArray, symbolic: i32| {
            let name = units(&mut caller, &link)?;
            let target = units(&mut caller, &target)?;
            let result = in_tokio(create(runtime(caller.data_mut()), &name, &target, symbolic != 0));
            let (status, reason) = match result {
                Ok(()) => (path_io::OK, None),
                Err(ErrorCode::NoEntry) => (path_io::MISSING, None),
                Err(ErrorCode::Exist) => (path_io::ALREADY_EXISTS, None),
                Err(ErrorCode::Access) => (path_io::DENIED, None),
                Err(error) => {
                    let reason = match error {
                        ErrorCode::NotPermitted => "Operation not permitted",
                        ErrorCode::NotDirectory => "Not a directory",
                        ErrorCode::ReadOnly => "Read-only file system",
                        ErrorCode::CrossDevice => "Invalid cross-device link",
                        ErrorCode::Loop => {
                            "Too many levels of symbolic links or unable to access attributes of symbolic link"
                        }
                        ErrorCode::TooManyLinks => "Too many links",
                        ErrorCode::NameTooLong => "File name too long",
                        ErrorCode::InsufficientSpace => "No space left on device",
                        ErrorCode::Unsupported => "Operation not supported",
                        ErrorCode::Invalid => "Invalid argument",
                        _ => "Input/output error",
                    };
                    (path_io::FAILED, Some(reason))
                }
            };
            let reason = reason
                .map(|reason| char_array(&mut caller, &link, reason.encode_utf16()))
                .transpose()?;
            Ok((status, reason))
        },
    )?;
    Ok(())
}

async fn create(
    runtime: &impl Context,
    link: &[u16],
    target: &[u16],
    symbolic: bool,
) -> std::result::Result<(), ErrorCode> {
    let mut filesystem = Filesystem::default();
    let link = location(runtime, link)?;
    let (link_dir, link_name) = filesystem.location(link).map_err(|_| ErrorCode::Io)?;
    let result = if symbolic {
        // The target stays relative to the link's directory, even for dangling links.
        // WASI rejects absolute targets to keep host paths out of the guest namespace.
        let target = String::from_utf16(target).map_err(|_| ErrorCode::Invalid)?;
        filesystem
            .view()
            .symlink_at(link_dir, target, link_name)
            .await
    } else {
        let target = location(runtime, target)?;
        let (target_dir, target_name) = filesystem.location(target).map_err(|_| ErrorCode::Io)?;
        filesystem
            .view()
            .link_at(
                target_dir,
                PathFlags::empty(),
                target_name,
                link_dir,
                link_name,
            )
            .await
    };
    result.map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))
}

fn location(runtime: &impl Context, path: &[u16]) -> std::result::Result<Location, ErrorCode> {
    let name = String::from_utf16(&absolute(path, cwd(runtime))).map_err(|_| ErrorCode::Invalid)?;
    Location::absolute(runtime, &name).ok_or(ErrorCode::Access)
}
