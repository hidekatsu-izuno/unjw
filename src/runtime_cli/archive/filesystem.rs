//! Guest file paths and operations on WASI preopened directories.

mod access;
mod attributes;
mod basic;
mod channel;
mod configuration;
pub(super) use configuration::{Configuration, trace_source};
pub(in crate::runtime_cli) use configuration::trace_config_sources;
#[cfg(any(unix, windows))]
pub(super) use configuration::configuration_base;
mod delete_on_exit;
mod directory;
mod file_permission;
mod file_time;
mod http_input;
mod links;
mod matcher;
mod move_file;
mod output;
mod path;
mod preferences;
mod principal;
pub(super) use preferences::Store as PreferencesStore;
mod real_path;
mod store;
mod temp_entries;
mod temporary;
mod watch;
mod zip_file;
mod zip_output;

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

use super::{
    Runtime,
    http::{GuestArray, char_array, char_array_from_slice, units},
    object::PayloadAllocator,
};
use crate::runtime_cli::unix_filesystem::{open::resolve_mount, query_at};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
    wasi: super::WasiAccess<T>,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestConfiguration.name(),
        move |mut caller: Caller<'_, T>, home: Option<GuestArray>, release: i32, kind: i32|
              -> Result<Option<GuestArray>> {
            let Some(home) = home else { return Ok(None) };
            let path = units(&mut caller, &home)?;
            rest_configuration(runtime(caller.data_mut()), path, release, kind)
                .map(|value| char_array_from_slice(&mut caller, &home, &value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ElConfiguration.name(),
        move |mut caller: Caller<'_, T>, home: Option<GuestArray>, release: i32|
              -> Result<(i32, Option<GuestArray>)> {
            let Some(home) = home else {
                return Ok((0, None));
            };
            let path = units(&mut caller, &home)?;
            match el_configuration(runtime(caller.data_mut()), path, release) {
                Ok(Some(value)) => Ok((0, Some(char_array_from_slice(&mut caller, &home, &value)?))),
                Ok(None) => Ok((0, None)),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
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
            let Ok(bytes) = logging_configuration(runtime(caller.data_mut()), path, release)
            else {
                return Ok(None);
            };
            crate::runtime_cli::http_io::bytes_array(&mut caller, &template, &bytes).map(Some)
        },
    )?;
    preferences::link(linker, runtime)?;
    watch::link(linker, runtime)?;
    path::link(linker, runtime)?;
    access::link(linker, runtime)?;
    matcher::link(linker)?;
    output::link(linker, runtime)?;
    channel::link(linker, runtime, wasi)?;
    delete_on_exit::link(linker, runtime)?;
    zip_file::link(linker, runtime)?;
    zip_output::link(linker, runtime)?;
    directory::link(linker, runtime)?;
    links::link(linker, runtime)?;
    move_file::link(linker, runtime)?;
    temp_entries::link(linker, runtime)?;
    file_time::link(linker)?;
    real_path::link(linker, runtime)?;
    file_permission::link(linker, runtime)?;
    attributes::link(linker, runtime)?;
    basic::link(linker, runtime)?;
    store::link(linker, runtime)?;
    principal::link(linker, runtime)?;
    http_input::link(linker, runtime)?;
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

pub(super) fn normalize(path: &[u16]) -> Vec<u16> {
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

fn join(parent: &[u16], child: &[u16]) -> Vec<u16> {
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

fn parent_units(path: &[u16]) -> Option<&[u16]> {
    let index = path.iter().rposition(|&unit| unit == SEPARATOR)?;
    (path.len() > 1).then_some(&path[..index.max(1)])
}

fn absolute<'a>(path: &'a [u16], cwd: &str) -> Cow<'a, [u16]> {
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

fn uri_path(mut path: Vec<u16>, directory: bool) -> Vec<u16> {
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
struct Location {
    dir: Dir,
    path: String,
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
        if key.iter().copied().eq("jakarta.".encode_utf16().chain(suffix.encode_utf16())) {
            current = Some(entry);
        } else if key.iter().copied().eq("javax.".encode_utf16().chain(suffix.encode_utf16())) {
            legacy = Some(entry);
        }
    }).ok()?;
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
    match read_properties(runtime, Configuration::Guest(&home, "el.properties", "java-home"), release, |(key, entry)| {
        if key.iter().copied().eq("jakarta.el.ExpressionFactory".encode_utf16()) {
            value = Some(entry);
        }
    }) {
        Err(ErrorCode::NoEntry | ErrorCode::Access | ErrorCode::NotPermitted
            | ErrorCode::NotDirectory | ErrorCode::IsDirectory) => return Ok(None),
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
                result => return result.ok().inspect(|_| trace_source("krb5.conf", "java-home")),
            }
        }
    }
    const PATH: &str = "/etc/krb5.conf";
    if let Some(location) = Location::absolute(runtime, PATH) {
        return read_location(location).ok().inspect(|_| trace_source("krb5.conf", "mount"));
    }
    #[cfg(unix)]
    {
        std::fs::read(PATH).ok().inspect(|_| trace_source("krb5.conf", "os"))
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
        output::OpenedFile::open(location, NATIVE_CHANNEL).await?.take()
    })?;
    match descriptor {
        Descriptor::File(file) => Ok(file.file),
        Descriptor::Dir(_) => Err(ErrorCode::IsDirectory),
    }
}

pub(super) fn compiler_modified(runtime: &Runtime, path: &str, release: i32) -> Option<u128> {
    let path: Vec<_> = path.encode_utf16().collect();
    let stat = Location::resolve(runtime, &path, release)?.stat(true).ok()?;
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

impl Location {
    fn resolve(runtime: &Runtime, path: &[u16], release: i32) -> Option<Self> {
        if (path.is_empty() && release < 25) || path.contains(&0) {
            return None;
        }
        let path = String::from_utf16(&absolute(path, cwd(runtime))).ok()?;
        Self::absolute(runtime, &path)
    }

    fn absolute(runtime: &Runtime, path: &str) -> Option<Self> {
        let (dir, path) = resolve_mount(&runtime.mounts, path.as_bytes()).ok()?;
        Some(Self {
            dir,
            path: String::from_utf8(path).ok()?,
        })
    }

    fn attribute(self, op: i32) -> i64 {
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

    fn stat(self, follow: bool) -> Result<types::DescriptorStat> {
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

    fn mutate(self, target: Option<Self>, argument: i64, op: i32) -> i32 {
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

    fn entries(self) -> Option<Vec<String>> {
        Some(
            self.typed_entries()
                .ok()?
                .into_iter()
                .map(|entry| entry.name)
                .collect(),
        )
    }

    fn typed_entries(self) -> std::result::Result<Vec<types::DirectoryEntry>, ErrorCode> {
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
struct Filesystem {
    context: WasiFilesystemCtx,
    table: ResourceTable,
}

impl Filesystem {
    fn location(&mut self, location: Location) -> Result<(Resource<Descriptor>, String)> {
        let dir = self.table.push(Descriptor::Dir(location.dir))?;
        Ok((dir, location.path))
    }

    fn view(&mut self) -> WasiFilesystemCtxView<'_> {
        WasiFilesystemCtxView {
            ctx: &mut self.context,
            table: &mut self.table,
        }
    }
}

fn copy<T: 'static>(resource: &Resource<T>) -> Resource<T> {
    Resource::new_borrow(resource.rep())
}

async fn mkdirs(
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
