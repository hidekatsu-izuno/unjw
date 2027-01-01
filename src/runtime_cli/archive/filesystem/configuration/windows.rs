//! Open fixed settings below APPDATA without following directory junctions.
use std::fs::{File, OpenOptions};
use std::io::{self, Error, ErrorKind};
use std::os::windows::{
    fs::{MetadataExt, OpenOptionsExt},
    io::{AsRawHandle, FromRawHandle},
};
use std::path::Path;
use windows_sys::{
    Wdk::{
        Foundation::OBJECT_ATTRIBUTES,
        Storage::FileSystem::{FILE_NON_DIRECTORY_FILE, FILE_SYNCHRONOUS_IO_NONALERT, NtOpenFile},
    },
    Win32::{
        Foundation::{
            OBJ_CASE_INSENSITIVE, OBJ_DONT_REPARSE, RtlNtStatusToDosError, UNICODE_STRING,
        },
        Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
            FILE_GENERIC_READ, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        },
        System::IO::IO_STATUS_BLOCK,
    },
};

pub(super) fn open_user_file(base: &Path, dir: &str, name: &str) -> io::Result<File> {
    let parent = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(base)?;
    let meta = parent.metadata()?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::from(ErrorKind::PermissionDenied));
    }
    let mut path: Vec<_> = format!(r"unjw\{dir}\{name}").encode_utf16().collect();
    let length = u16::try_from(path.len() * 2).map_err(|_| ErrorKind::InvalidInput)?;
    let relative = UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: path.as_mut_ptr(),
    };
    let attrs = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: &relative,
        Attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
        ..Default::default()
    };
    let mut handle = std::ptr::null_mut();
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY: parent, relative and its UTF-16 buffer live through this
    // synchronous call. A successful open transfers one owned file handle.
    let file = unsafe {
        let result = NtOpenFile(
            &mut handle,
            FILE_GENERIC_READ,
            &attrs,
            &mut status,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT,
        );
        if result < 0 {
            return Err(Error::from_raw_os_error(
                RtlNtStatusToDosError(result) as i32
            ));
        }
        File::from_raw_handle(handle)
    };
    let info = crate::runtime_cli::file_channel::copy::file_information(&file)?;
    if info.nNumberOfLinks != 1 || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::from(ErrorKind::PermissionDenied));
    }
    Ok(file)
}
