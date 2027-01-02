//! Guest file paths and operations on WASI preopened directories.

mod attributes;
mod basic;
mod channel;
mod configuration;
#[cfg(any(unix, windows))]
pub(super) use configuration::configuration_base;
pub(in crate::runtime_cli) use configuration::trace_config_sources;
pub(super) use configuration::{Configuration, trace_source};
mod delete_on_exit;
mod file_permission;
mod http_input;
mod matcher;
mod output;
mod path;
mod preferences;
mod principal;
pub(super) use preferences::Store as PreferencesStore;
mod real_path;
mod temp_entries;
mod temporary;
mod watch;
pub(super) mod zip_file;
use unjw_zip::output as zip_output;

pub(super) use channel::locking::Shared as ChannelLocks;
pub(in crate::runtime_cli) use channel::{BufferBacking, BufferEndpoint, buffer_offset};
pub(super) use delete_on_exit::PendingDeletions;
pub(in crate::runtime_cli) use temporary::TemporaryDirectory;
pub(super) use zip_file::JarUrlCache;

use std::{borrow::Cow, time::Duration};

use unjw::wasm::archive_runtime::{
    self as abi, Import,
    filesystem::{ROOT, SEPARATOR, attribute, mutation, text},
};
use wasmtime::{Caller, Linker, Result, Rooted, StructRef, Val};
use wasmtime_wasi::{
    filesystem::{Descriptor, Dir},
    p2::bindings::filesystem::types::{
        self, DescriptorFlags, DescriptorType, ErrorCode, HostDescriptor, OpenFlags, PathFlags,
    },
    runtime::in_tokio,
};

use super::{
    Runtime,
    http::{GuestArray, char_array, char_array_from_slice, units},
};
pub(super) use unjw_fs::normalize;
use unjw_fs::{
    Filesystem, Location, absolute, copy, join, parent_units, platform::query_at, uri_path,
};
impl unjw_fs::Context for Runtime {
    fn cwd(&self) -> &str {
        cwd(self)
    }
    fn mounts(&self) -> &[(String, Dir)] {
        &self.mounts
    }
}

pub(super) fn link_rest_config<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestConfiguration.name(),
        move |mut caller: Caller<'_, T>,
              home: Option<GuestArray>,
              release: i32,
              kind: i32|
              -> Result<Option<GuestArray>> {
            let Some(home) = home else { return Ok(None) };
            let path = units(&mut caller, &home)?;
            rest_configuration(runtime(caller.data_mut()), path, release, kind)
                .map(|value| char_array_from_slice(&mut caller, &home, &value))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn link_el_config<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ElConfiguration.name(),
        move |mut caller: Caller<'_, T>,
              home: Option<GuestArray>,
              release: i32|
              -> Result<(i32, Option<GuestArray>)> {
            let Some(home) = home else {
                return Ok((0, None));
            };
            let path = units(&mut caller, &home)?;
            match el_configuration(runtime(caller.data_mut()), path, release) {
                Ok(Some(value)) => {
                    Ok((0, Some(char_array_from_slice(&mut caller, &home, &value)?)))
                }
                Ok(None) => Ok((0, None)),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    Ok(())
}

pub(super) fn link_logging_config<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::LoggingConfiguration.name(),
        move |mut caller: Caller<'_, T>,
              explicit: Option<GuestArray>,
              _home: Option<GuestArray>,
              release: i32,
              template: GuestArray|
              -> Result<Option<GuestArray>> {
            let path = explicit.map(|a| units(&mut caller, &a)).transpose()?;
            let Ok(bytes) = logging_configuration(runtime(caller.data_mut()), path, release) else {
                return Ok(None);
            };
            crate::runtime_cli::http_io::bytes_array(&mut caller, &template, &bytes).map(Some)
        },
    )?;
    Ok(())
}

pub(super) fn link_preferences<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    preferences::link(linker, runtime)?;
    Ok(())
}

pub(super) fn link_watch<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    watch::link(linker, runtime)?;
    Ok(())
}

pub(super) fn link_paths<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    path::link(linker, runtime)?;
    matcher::link(linker)?;
    real_path::link(linker, runtime)?;
    file_permission::link(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::FilePathText.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, parent: Option<GuestArray>, op: i32| {
            let child = units(&mut caller, &path)?;
            let value = match op {
                text::NORMALIZE => Some(Cow::Owned(normalize(&child))),
                text::RESOLVE_CHILD => {
                    let child = normalize(&child);
                    Some(Cow::Owned(if let Some(parent) = parent {
                        let parent = normalize(&units(&mut caller, &parent)?);
                        join(
                            if parent.is_empty() {
                                &[SEPARATOR]
                            } else {
                                &parent
                            },
                            &child,
                        )
                    } else {
                        child
                    }))
                }
                text::NAME => child
                    .rsplit(|&unit| unit == SEPARATOR)
                    .next()
                    .map(Cow::Borrowed),
                text::PARENT => parent_units(&child).map(Cow::Borrowed),
                text::ABSOLUTE => Some(absolute(&child, cwd(runtime(caller.data_mut())))),
                text::URI_PATH | text::URI_DIRECTORY_PATH => {
                    Some(Cow::Owned(uri_path(child, op == text::URI_DIRECTORY_PATH)))
                }
                _ => wasmtime::bail!("unknown file path operation {op}"),
            };
            value
                .map(|value| char_array_from_slice(&mut caller, &path, &value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CompareFilePaths.name(),
        |mut caller: Caller<'_, T>, left: GuestArray, right: GuestArray| -> Result<i32> {
            let left = units(&mut caller, &left)?;
            let right = units(&mut caller, &right)?;
            Ok(left
                .iter()
                .zip(&right)
                .find_map(|(&left, &right)| {
                    (left != right).then(|| i32::from(left) - i32::from(right))
                })
                .unwrap_or_else(|| left.len() as i32 - right.len() as i32))
        },
    )?;
    Ok(())
}

pub(super) fn link_io<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    unjw_fs::link_access(linker, runtime)?;
    output::link(linker, runtime)?;
    unjw_fs::link_links(linker, runtime)?;
    unjw_fs::link_move_file(linker, runtime)?;
    Ok(())
}

pub(super) fn link_channel<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
    wasi: super::WasiAccess<T>,
) -> Result<()> {
    channel::link(linker, runtime, wasi)?;
    Ok(())
}

pub(super) fn link_directories<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    delete_on_exit::link(linker, runtime)?;
    unjw_fs::link_directory(linker, runtime)?;
    temp_entries::link(linker, runtime)?;
    Ok(())
}

pub(super) fn link_output<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    zip_output::link(linker, move |s| {
        super::date_format::default_zone(runtime(s)).zone
    })?;
    Ok(())
}

pub(super) fn link_attributes<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    unjw_fs::link_file_time(linker)?;
    attributes::link(linker, runtime)?;
    basic::link(linker, runtime)?;
    unjw_fs::link_store(linker, runtime)?;
    principal::link(linker, runtime)?;
    Ok(())
}

pub(super) fn link_http<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    http_input::link(linker, runtime)?;
    Ok(())
}

pub(super) use unjw_fs::link_files;

fn cwd(runtime: &Runtime) -> &str {
    runtime
        .properties
        .get("user.dir")
        .map_or(ROOT, String::as_str)
}

pub(super) fn settings_path(runtime: &Runtime, name: &str) -> Vec<u16> {
    let units: Vec<_> = name.encode_utf16().collect();
    path::collapse_dots(&absolute(&units, cwd(runtime)))
}

// Canonical paths identify include cycles only. The original guest path
// always determines which mount grants access to the file.
pub(super) fn settings_identity(runtime: &Runtime, path: &[u16]) -> String {
    let path = String::from_utf16_lossy(path);
    real_path::canonical(runtime, &path).unwrap_or(path)
}

pub(super) fn url_metadata(runtime: &Runtime, path: Option<&[u16]>, operation: i32) -> i64 {
    use unjw::wasm::archive_runtime::url_connection as op;
    let stat = path
        .and_then(|path| Location::resolve(runtime, path, 25))
        .and_then(|location| location.stat(true).ok());
    match operation {
        op::CONTENT_LENGTH => stat
            .and_then(|stat| i64::try_from(stat.size).ok())
            .unwrap_or(-1),
        op::LAST_MODIFIED => stat
            .and_then(|stat| stat.data_modification_timestamp)
            .map_or(0, |time| {
                (time.seconds as i64)
                    .wrapping_mul(1000)
                    .wrapping_add(i64::from(time.nanoseconds / 1_000_000))
            }),
        _ => 0,
    }
}

pub(super) fn download_directory_error(runtime: &Runtime, path: &[u16]) -> Option<&'static str> {
    let Some(location) = Location::resolve(runtime, path, 25) else {
        return Some("not a directory: ");
    };
    match location.clone().stat(true) {
        Err(error) if error.downcast_ref() == Some(&ErrorCode::NoEntry) => {
            Some("non-existent directory: ")
        }
        Ok(stat) if stat.type_ == DescriptorType::Directory => {
            (query_at(&location.dir, &location.path, 2, 0) == 0)
                .then_some("non-writable directory: ")
        }
        _ => Some("not a directory: "),
    }
}

pub(super) fn guest_exists(runtime: &Runtime, path: &[u16], release: i32) -> bool {
    Location::resolve(runtime, path, release)
        .is_some_and(|location| location.attribute(attribute::EXISTS) != 0)
}

// Feed Properties.load entries in file order. The caller decides whether
// entries preceding a malformed escape are usable.
pub(super) fn read_properties(
    runtime: &Runtime,
    source: Configuration<'_>,
    release: i32,
    mut accept: impl FnMut(unjw::java::properties::Entry),
) -> std::result::Result<bool, ErrorCode> {
    let mut lines = unjw::java::properties::Lines::new(release >= 11);
    let mut malformed = false;
    let mut parse = |chunk: Vec<u8>, eof| {
        if !malformed {
            let chars: Vec<u16> = chunk.into_iter().map(u16::from).collect();
            let (entries, invalid) = lines.feed(&chars, eof);
            malformed = invalid;
            entries.into_iter().for_each(&mut accept);
        }
    };
    source.chunks(runtime, release, |chunk| parse(chunk, false))?;
    parse(Vec::new(), true);
    Ok(malformed)
}

// REST FactoryFinder treats an unreadable or malformed optional file as
// absent. Do not use a partial result from before a malformed escape.
fn rest_configuration(
    runtime: &Runtime,
    mut home: Vec<u16>,
    release: i32,
    kind: i32,
) -> Option<Vec<u16>> {
    use abi::rest_configuration::*;
    let suffix = match kind {
        DELEGATE => "ws.rs.ext.RuntimeDelegate",
        CLIENT => "ws.rs.client.ClientBuilder",
        SSE => "ws.rs.sse.SseEventSource.Builder",
        _ => return None,
    };
    if home.is_empty() {
        return None;
    }
    home.extend("/lib/jaxrs.properties".encode_utf16());
    let source = Configuration::Guest(&home, "jaxrs.properties", "java-home");
    let mut current = None;
    let mut legacy = None;
    let malformed = read_properties(runtime, source, release, |(key, entry)| {
        if key
            .iter()
            .copied()
            .eq("jakarta.".encode_utf16().chain(suffix.encode_utf16()))
        {
            current = Some(entry);
        } else if key
            .iter()
            .copied()
            .eq("javax.".encode_utf16().chain(suffix.encode_utf16()))
        {
            legacy = Some(entry);
        }
    })
    .ok()?;
    if malformed { None } else { current.or(legacy) }
}

// EL uses lib even on modular JDKs. Keep the Properties parser and the
// entire file on the runtime side, returning only the selected class name.
fn el_configuration(
    runtime: &Runtime,
    mut home: Vec<u16>,
    release: i32,
) -> std::result::Result<Option<Vec<u16>>, i32> {
    if home.is_empty() {
        return Ok(None);
    }
    home.extend("/lib/el.properties".encode_utf16());
    let mut value = None;
    match read_properties(
        runtime,
        Configuration::Guest(&home, "el.properties", "java-home"),
        release,
        |(key, entry)| {
            if key
                .iter()
                .copied()
                .eq("jakarta.el.ExpressionFactory".encode_utf16())
            {
                value = Some(entry);
            }
        },
    ) {
        Err(
            ErrorCode::NoEntry
            | ErrorCode::Access
            | ErrorCode::NotPermitted
            | ErrorCode::NotDirectory
            | ErrorCode::IsDirectory,
        ) => return Ok(None),
        Err(_) => return Err(abi::el_configuration::IO),
        Ok(true) => return Err(abi::el_configuration::MALFORMED),
        Ok(false) => {}
    }
    Ok(value)
}

// Only absence of the optional guest override selects the runtime defaults.
// In particular an empty file counts as a complete configuration.
fn logging_configuration(
    runtime: &Runtime,
    explicit: Option<Vec<u16>>,
    release: i32,
) -> std::result::Result<Vec<u8>, ErrorCode> {
    if let Some(path) = explicit {
        return read_bytes(runtime, &path, release)
            .inspect(|_| trace_source("logging.properties", "explicit"));
    }
    let mut bytes = Vec::new();
    Configuration::Logging.chunks(runtime, release, |chunk| {
        if bytes.is_empty() {
            bytes = chunk;
        } else {
            bytes.extend(chunk);
        }
    })?;
    Ok(bytes)
}

/// An explicit guest mount shadows the host even if the file is absent
/// or inaccessible. Only the OS configuration has a host fallback. All
/// paths named by it (including keytabs) remain guest paths.
pub(super) fn default_krb5_config(
    runtime: &Runtime,
    home: Option<&str>,
    release: i32,
) -> Option<Vec<u8>> {
    if let Some(home) = home {
        let dir = if release == 8 {
            "lib/security"
        } else {
            "conf/security"
        };
        let path: Vec<_> = format!("{home}/{dir}/krb5.conf").encode_utf16().collect();
        if let Some(location) = Location::resolve(runtime, &path, release) {
            match read_location(location) {
                Err(ErrorCode::NoEntry) => {}
                result => {
                    return result
                        .ok()
                        .inspect(|_| trace_source("krb5.conf", "java-home"));
                }
            }
        }
    }
    const PATH: &str = "/etc/krb5.conf";
    if let Some(location) = Location::absolute(runtime, PATH) {
        return read_location(location)
            .ok()
            .inspect(|_| trace_source("krb5.conf", "mount"));
    }
    #[cfg(unix)]
    {
        std::fs::read(PATH)
            .ok()
            .inspect(|_| trace_source("krb5.conf", "os"))
    }
    #[cfg(not(unix))]
    None
}

pub(super) fn read_bytes(
    runtime: &Runtime,
    path: &[u16],
    release: i32,
) -> std::result::Result<Vec<u8>, ErrorCode> {
    let location = Location::resolve(runtime, path, release).ok_or(ErrorCode::Access)?;
    read_location(location)
}

fn read_location(location: Location) -> std::result::Result<Vec<u8>, ErrorCode> {
    let mut contents = Vec::new();
    read_chunks(location, |chunk| contents.extend_from_slice(&chunk))?;
    Ok(contents)
}

// Keep secret bytes in owned, zeroizing buffers from the first WASI read.
// Growing a Vec in place could leave the old allocation uncleared.
pub(super) fn read_secret(
    runtime: &Runtime,
    path: &[u16],
    release: i32,
) -> std::result::Result<zeroize::Zeroizing<Vec<u8>>, ErrorCode> {
    use zeroize::Zeroizing;
    let location = Location::resolve(runtime, path, release).ok_or(ErrorCode::Access)?;
    let mut data = Zeroizing::new(Vec::new());
    read_chunks(location, |chunk| {
        let chunk = Zeroizing::new(chunk);
        if data.is_empty() {
            data = chunk;
            return;
        }
        let required = data.len() + chunk.len();
        if required > data.capacity() {
            let mut next = Zeroizing::new(Vec::with_capacity(required.max(data.len() * 2)));
            next.extend_from_slice(&data);
            data = next;
        }
        data.extend_from_slice(&chunk);
    })?;
    Ok(data)
}

fn read_chunks(
    location: Location,
    mut consume: impl FnMut(Vec<u8>),
) -> std::result::Result<(), ErrorCode> {
    in_tokio(async {
        let mut fs = Filesystem::default();
        let (dir, path) = fs.location(location).map_err(|_| ErrorCode::Io)?;
        let mut view = fs.view();
        let file = view
            .open_at(
                dir,
                PathFlags::SYMLINK_FOLLOW,
                path,
                OpenFlags::empty(),
                DescriptorFlags::READ,
            )
            .await
            .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))?;
        if matches!(view.table.get(&file), Ok(Descriptor::Dir(_))) {
            return Err(ErrorCode::IsDirectory);
        }
        let mut offset = 0;
        loop {
            let (chunk, end) = view
                .read(copy(&file), 16 * 1024, offset)
                .await
                .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))?;
            offset += chunk.len() as u64;
            consume(chunk);
            if end {
                return Ok(());
            }
        }
    })
}

pub(super) fn validate_compiler_destination(
    runtime: &Runtime,
    path: &str,
    release: i32,
) -> std::result::Result<(), ErrorCode> {
    let units: Vec<_> = path.encode_utf16().collect();
    let location = Location::resolve(runtime, &units, release).ok_or(ErrorCode::Access)?;
    match location.stat(true) {
        Ok(stat) if stat.type_ == DescriptorType::Directory => Ok(()),
        Ok(_) => Err(ErrorCode::NotDirectory),
        Err(error) if release >= 11 && error.downcast_ref() == Some(&ErrorCode::NoEntry) => Ok(()),
        Err(error) => Err(error.downcast_ref().copied().unwrap_or(ErrorCode::Io)),
    }
}

pub(super) fn read_class_directory(
    runtime: &Runtime,
    root: &str,
    release: i32,
) -> std::result::Result<Vec<(String, Vec<u8>)>, ErrorCode> {
    let mut pending = vec![String::new()];
    let mut classes = Vec::new();
    while let Some(directory) = pending.pop() {
        let path: Vec<_> = format!("{root}/{directory}").encode_utf16().collect();
        let location = Location::resolve(runtime, &path, release).ok_or(ErrorCode::Access)?;
        for entry in location.typed_entries()? {
            let relative = if directory.is_empty() {
                entry.name
            } else {
                format!("{directory}/{}", entry.name)
            };
            if entry.type_ == DescriptorType::Directory {
                pending.push(relative);
            } else if relative.ends_with(".class") && relative != "module-info.class" {
                let path: Vec<_> = format!("{root}/{relative}").encode_utf16().collect();
                classes.push((relative, read_bytes(runtime, &path, release)?));
            }
        }
    }
    Ok(classes)
}

/// Keep compiler JAR reads seekable so scanning manifest links does not
/// require a second full in-memory copy of each class path archive.
pub(super) fn compiler_archive(
    runtime: &Runtime,
    path: &[u16],
    release: i32,
) -> std::result::Result<std::sync::Arc<std::fs::File>, ErrorCode> {
    use abi::filesystem::output::NATIVE_CHANNEL;
    let location = Location::resolve(runtime, path, release).ok_or(ErrorCode::Access)?;
    let descriptor = in_tokio(async {
        output::OpenedFile::open(location, NATIVE_CHANNEL)
            .await?
            .take()
    })?;
    match descriptor {
        Descriptor::File(file) => Ok(file.file),
        Descriptor::Dir(_) => Err(ErrorCode::IsDirectory),
    }
}

pub(super) fn compiler_modified(runtime: &Runtime, path: &str, release: i32) -> Option<u128> {
    let path: Vec<_> = path.encode_utf16().collect();
    let stat = Location::resolve(runtime, &path, release)?
        .stat(true)
        .ok()?;
    let time = stat.data_modification_timestamp?;
    Some(u128::from(time.seconds) * 1000 + u128::from(time.nanoseconds / 1_000_000))
}

pub(super) fn compiler_file_type(
    runtime: &Runtime,
    path: &str,
    release: i32,
) -> std::result::Result<DescriptorType, ErrorCode> {
    let path: Vec<_> = path.encode_utf16().collect();
    let location = Location::resolve(runtime, &path, release).ok_or(ErrorCode::Access)?;
    location
        .stat(true)
        .map(|stat| stat.type_)
        .map_err(|error| error.downcast_ref().copied().unwrap_or(ErrorCode::Io))
}

pub(super) fn compiler_directory_entries(
    runtime: &Runtime,
    path: &str,
    release: i32,
) -> std::result::Result<Vec<types::DirectoryEntry>, ErrorCode> {
    let path: Vec<_> = path.encode_utf16().collect();
    let location = Location::resolve(runtime, &path, release).ok_or(ErrorCode::Access)?;
    location.typed_entries()
}

pub(super) fn write_compiler_output(
    runtime: &Runtime,
    path: &str,
    release: i32,
    bytes: Vec<u8>,
) -> std::result::Result<(), ErrorCode> {
    let path: Vec<_> = path.encode_utf16().collect();
    let location = Location::resolve(runtime, &path, release).ok_or(ErrorCode::Access)?;
    if let Some(parent) = parent_units(&path).filter(|parent| !parent.is_empty()) {
        let directory = || Location::resolve(runtime, parent, release).ok_or(ErrorCode::Access);
        if directory()?.attribute(attribute::IS_DIRECTORY) == 0
            && directory()?.mutate(None, 0, mutation::MKDIRS) == 0
            && directory()?.attribute(attribute::IS_DIRECTORY) == 0
        {
            return Err(ErrorCode::Access);
        }
    }
    output::write_bytes(location, bytes)
}

pub(in crate::runtime_cli) fn copy_output(
    runtime: &Runtime,
    path: &str,
    source: impl std::io::Read,
) -> std::result::Result<(), ErrorCode> {
    let path = path.encode_utf16().collect::<Vec<_>>();
    let location = Location::resolve(runtime, &path, 25).ok_or(ErrorCode::Access)?;
    output::write_from(location, source)
}
