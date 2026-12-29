//! Anonymous temporary files in a guest-authorized directory.

use std::{fs::File, io};

use crate::runtime_cli::entropy::rand_bytes;
use wasmtime_wasi::{
    filesystem::{Descriptor, Dir},
    p2::bindings::filesystem::types::{DescriptorFlags, HostDescriptor, OpenFlags, PathFlags},
    runtime::in_tokio,
};

use super::{Filesystem, Location, Runtime, copy};

pub(in crate::runtime_cli) struct TemporaryDirectory(Dir);

impl TemporaryDirectory {
    pub fn open(runtime: &Runtime, path: &str) -> io::Result<Self> {
        let units = path.encode_utf16().collect::<Vec<_>>();
        let location = Location::resolve(runtime, &units, 25)
            .ok_or_else(|| io::Error::from(io::ErrorKind::PermissionDenied))?;
        in_tokio(async {
            let mut fs = Filesystem::default();
            let (dir, path) = fs.location(location).map_err(io_error)?;
            let mut view = fs.view();
            let handle = view
                .open_at(
                    dir,
                    PathFlags::SYMLINK_FOLLOW,
                    path,
                    OpenFlags::DIRECTORY,
                    DescriptorFlags::READ,
                )
                .await
                .map_err(io_error)?;
            match view.table.delete(handle).map_err(io_error)? {
                Descriptor::Dir(directory) => Ok(Self(directory)),
                Descriptor::File(_) => Err(io::Error::from(io::ErrorKind::NotADirectory)),
            }
        })
    }

    pub fn create_file(&self) -> io::Result<File> {
        let mut random = [0; 16];
        rand_bytes(&mut random)?;
        let path = format!(".unjw-{:032x}.tmp", u128::from_ne_bytes(random));
        let location = Location {
            dir: self.0.clone(),
            path,
        };
        in_tokio(async {
            let mut fs = Filesystem::default();
            let (dir, path) = fs.location(location).map_err(io_error)?;
            let mut view = fs.view();
            let handle = view
                .open_at(
                    copy(&dir),
                    PathFlags::empty(),
                    path.clone(),
                    OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
                    DescriptorFlags::READ | DescriptorFlags::WRITE,
                )
                .await
                .map_err(io_error)?;
            view.unlink_file_at(dir, path).await.map_err(io_error)?;
            match view.table.delete(handle).map_err(io_error)? {
                Descriptor::File(file) => file.file.try_clone(),
                Descriptor::Dir(_) => Err(io::Error::from(io::ErrorKind::IsADirectory)),
            }
        })
    }
}

fn io_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}
