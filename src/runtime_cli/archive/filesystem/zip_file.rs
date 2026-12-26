//! Seekable ZIP archives opened through guest filesystem capabilities or embedded bytes.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    sync::{Arc, Mutex, OnceLock},
};

use unjw::wasm::archive_runtime::{
    Import, MODULE,
    filesystem::output::NATIVE_CHANNEL,
    jar_manifest::{BASE_FEATURE, BOOT_NESTED_LOOKUP, ManifestIndex, VersionedDirectories, overlay_feature},
    resources::{Destination, ResourceFile, Transfer},
    zip_file as abi,
};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Val, error::Context,
};
use wasmtime_wasi::filesystem::Descriptor;
use zip::{CompressionMethod, ZipArchive};
use zlib_rs::ReturnCode;

use super::super::{date_format, structured::Encoding, zip_input};
use super::{
    ErrorCode, GuestArray, Location, Runtime, char_array, in_tokio, output::OpenedFile, units,
};
use crate::runtime_cli::{
    MutexExt,
    http_io::{GuestBytes, bytes_array},
    zip_stream::ZipInflater,
};

use crate::runtime_cli::archive::Handle;
type SharedFile = Arc<Mutex<Option<Backing>>>;
mod directory;
mod edit;
mod release;
use directory::Directory;
mod signed;
mod url_cache;
pub(in crate::runtime_cli::archive) use url_cache::JarUrlCache;
const BUFFER: usize = 16 * 1024;
const STORED: i32 = 0;
const DEFLATED: i32 = 8;

enum Backing {
    File(Arc<File>),
    Bytes(Vec<u8>),
    Packed(ResourceFile),
}

fn copy_parts<T>(caller: &mut Caller<'_, T>, dest: &GuestBytes, transfer: Transfer) -> Result<()> {
    let mut offset = 0;
    let mut copy = |part: &[u8]| -> Result<()> {
        dest.copy_from(&mut *caller, offset, part)?;
        offset += part.len();
        Ok(())
    };
    match transfer {
        Transfer::Parts(first, rest) => {
            copy(&first)?;
            for part in rest {
                copy(&part)?;
            }
        }
        Transfer::Blocks(mut blocks) => {
            while let Some(part) = blocks
                .next_chunk()
                .map_err(|e| wasmtime::format_err!("{e:#}"))?
            {
                copy(part)?;
            }
        }
    }
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    edit::link(linker, runtime)?;
    signed::link_stream(linker, runtime)?;
    url_cache::link(linker, runtime)?;
    linker.func_wrap(
        MODULE,
        Import::ResourceIndex.name(),
        move |mut caller: Caller<'_, T>,
              offset: i32,
              length: i32,
              key: i64,
              template: GuestArray| {
            let bytes = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .read(key, usize::try_from(offset)?, usize::try_from(length)?)
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            let ty = template.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_from_index_le(&mut caller, &allocator, &bytes)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceBytes.name(),
        move |mut caller: Caller<'_, T>,
              offset: i32,
              length: i32,
              key: i64,
              template: GuestArray| {
            let transfer = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .transfer(
                    key,
                    usize::try_from(offset)?,
                    usize::try_from(length)?,
                    Destination::New,
                )
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            if let Transfer::Parts(first, rest) = &transfer
                && rest.is_empty()
            {
                return bytes_array(&mut caller, &template, first);
            }
            let ty = template.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, ty);
            let array = match ArrayRef::new(&mut caller, &allocator, &Val::I32(0), length as u32) {
                Ok(array) => array,
                Err(error) => {
                    // Preserve the original precedence of damaged data over
                    // allocation failure, without preflighting successful reads.
                    if let Transfer::Blocks(mut blocks) = transfer {
                        while blocks
                            .next_chunk()
                            .map_err(|e| wasmtime::format_err!("{e:#}"))?
                            .is_some()
                        {}
                    }
                    return Err(error);
                }
            };
            let dest = GuestBytes::new(&caller, &array, 0, length)?;
            copy_parts(&mut caller, &dest, transfer)?;
            Ok(array)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceWindow.name(),
        move |mut caller: Caller<'_, T>, array: GuestArray, offset: i32, length: i32, key: i64| {
            let dest = GuestBytes::new(&caller, &array, 0, length)?;
            let bytes = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .window(key, usize::try_from(offset)?, dest.len())
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            dest.copy_from(&mut caller, 0, &bytes)?;
            Ok(i32::try_from(bytes.len())?)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ResourceCopy.name(),
        move |mut caller: Caller<'_, T>,
              array: GuestArray,
              start: i32,
              offset: i32,
              length: i32,
              key: i64| {
            let dest = GuestBytes::new(&caller, &array, start, length)?;
            let transfer = runtime(caller.data_mut())
                .defined_classes
                .resources()
                .transfer(
                    key,
                    usize::try_from(offset)?,
                    dest.len(),
                    Destination::Existing,
                )
                .map_err(|e| wasmtime::format_err!("{e:#}"))?;
            copy_parts(&mut caller, &dest, transfer)
        },
    )?;
    for (import, boot_nested) in [
        (Import::ResourceZipOpen, false),
        (Import::ResourceZipOpenNested, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>, key: i64| {
                let store = runtime(caller.data_mut()).defined_classes.resources();
                let file = store
                    .open(key)
                    .map_err(|e| wasmtime::format_err!("{e:#}"))?;
                let length = file.length() as u64;
                match Archive::from_backing(
                    Backing::Packed(file),
                    length,
                    Encoding::Utf8,
                    boot_nested,
                ) {
                    Ok((archive, count)) => {
                        Ok((Some(ExternRef::new(&mut caller, archive)?), count))
                    }
                    Err(status) => Ok((None, status)),
                }
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::ZipFileOpen.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, release: i32, delete: i32| {
            let text = units(&mut caller, &path)?;
            let opened = Archive::open(
                runtime(caller.data_mut()),
                &text,
                release,
                delete != 0,
                Encoding::Utf8,
            );
            match opened {
                Ok((archive, count)) => Ok((Some(ExternRef::new(&mut caller, archive)?), count)),
                Err(status) => Ok((None, status)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileOpenCharset.name(),
        move |mut caller: Caller<'_, T>,
              path: GuestArray,
              release: i32,
              delete: i32,
              label: GuestArray| {
            let label = String::from_utf16_lossy(&units(&mut caller, &label)?);
            let Some(encoding) = Encoding::open(&label) else {
                return Ok((None, abi::OPEN_BAD));
            };
            let text = units(&mut caller, &path)?;
            let opened = Archive::open(
                runtime(caller.data_mut()),
                &text,
                release,
                delete != 0,
                encoding,
            );
            match opened {
                Ok((archive, count)) => Ok((Some(ExternRef::new(&mut caller, archive)?), count)),
                Err(status) => Ok((None, status)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileArchiveSize.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            Ok(i64::try_from(archive(&caller, &handle)?.length)?)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsPermissions.name(),
        |mut caller: Caller<'_, T>, handle: Handle, name: GuestArray| {
            let name = String::from_utf16_lossy(&units(&mut caller, &name)?);
            let zip = archive(&caller, &handle)?;
            let guard = zip.entries.lock_unpoisoned();
            let entries = guard.as_ref().context("closed ZIP metadata")?;
            // getEntry already resolved any version alias and directory suffix.
            let index = if let Some(edits) = &entries.edits {
                if let Some(mode) = edits.mode(&name) {
                    return Ok(mode);
                }
                edits.original(&name)
            } else {
                match &zip.decoded_names {
                    Some(names) => names.get(&name).copied(),
                    None => entries.index_for_name_raw(name.as_bytes()),
                }
            };
            let Some(entry) = index.and_then(|i| entries.by_index_data(i).ok()) else {
                return Ok(-1);
            };
            // DOS attributes must not be synthesized into Unix permissions.
            if entry.system() != zip::System::Unix {
                return Ok(-1);
            }
            Ok(((entry.external_attributes() >> 16) & 0o777) as i32)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsRelease.name(),
        |mut caller: Caller<'_, T>, handle: Handle, target: i32, kind: i32, value: GuestArray| {
            let value = String::from_utf16_lossy(&units(&mut caller, &value)?);
            Ok(release::configure(archive(&caller, &handle)?, target, kind, &value))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsAliases.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let aliases = {
                let guard = archive(&caller, &handle)?.entries.lock_unpoisoned();
                guard.as_ref().and_then(|entries| entries.view.as_ref()).map(|view| view.aliases())
            };
            aliases.map(|map| ExternRef::new(&mut caller, map)).transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsUriPath.name(),
        |mut caller: Caller<'_, T>, handle: Handle, chars: GuestArray| {
            let path = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let aliases = crate::runtime_cli::archive::host_ref::<Arc<release::Aliases>, _>(&caller, &handle, "invalid ZipFS alias table")?;
            let Some((_, version)) = path.strip_prefix('/').and_then(|name| aliases.get(name)) else {
                return Ok(None);
            };
            let physical = format!("/META-INF/versions/{version}{path}");
            Ok(Some(char_array(&mut caller, &chars, physical.encode_utf16())?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileLookup.name(),
        |mut caller: Caller<'_, T>, handle: Handle, name: GuestArray, directories: i32| {
            let units = units(&mut caller, &name)?;
            let Some(name) = String::from_utf16(&units).ok() else {
                return Ok(-1);
            };
            let zip = archive(&caller, &handle)?;
            let guard = zip.entries.lock_unpoisoned();
            let entries = guard.as_ref().context("closed ZIP metadata")?;
            if let Some(edits) = &entries.edits {
                return Ok(edits.lookup(&name, directories != 0));
            }
            if let Some(view) = &entries.view
                && let Some(index) = view.lookup(&name, directories != 0)
            {
                return Ok(index as i32);
            }
            // Java 8 and 11 getEntry encode the query before searching raw
            // names. An enumerated entry can still be opened by its UTF-8 name.
            if directories == abi::LOOKUP_ENCODED && zip.decoded_names.is_some() {
                let Some(raw) = zip.encoding.encode_strict(&name) else {
                    return Ok(abi::LOOKUP_UNMAPPABLE);
                };
                let index = entries.index_for_name_raw(&raw).or_else(|| {
                    if raw.ends_with(b"/") {
                        return None;
                    }
                    let mut path = raw.into_owned();
                    path.push(b'/');
                    entries.index_for_name_raw(&path)
                });
                return Ok(index.map_or(-1, |index| index as i32));
            }
            let lookup = |key: &str| match &zip.decoded_names {
                Some(names) => names.get(key).copied(),
                None => entries.index_for_name_raw(key.as_bytes()),
            };
            let index = lookup(&name).or_else(|| {
                (directories != 0 && !name.ends_with('/'))
                    .then(|| lookup(&format!("{name}/")))
                    .flatten()
            });
            Ok(index
                .and_then(|index| i32::try_from(index).ok())
                .unwrap_or(-1))
        },
    )?;
    for (import, release) in [(Import::JarFileInfo, 11), (Import::JarFileInfoModern, 17)] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |caller: Caller<'_, T>, handle: Handle| {
                let archive = archive(&caller, &handle)?;
                let index = archive.manifest.selected(release).map_or(-1, |i| i as i32);
                Ok((index, i32::from(archive.signed)))
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::JarNames.name(),
        |mut caller: Caller<'_, T>, feature: i32| {
            ExternRef::new(
                &mut caller,
                Mutex::new(JarNames {
                    feature,
                    index: 0,
                    seen: HashSet::new(),
                }),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarNextName.name(),
        |mut caller: Caller<'_, T>, handle: Handle, cursor: Handle, chars: GuestArray| {
            let next = {
                let cursor = crate::runtime_cli::archive::host_ref::<Mutex<JarNames>, _>(&caller, &cursor, "invalid versioned JAR iterator")?;
                let guard = archive(&caller, &handle)?.entries.lock_unpoisoned();
                let entries = guard.as_ref().context("closed ZIP metadata")?;
                cursor.lock_unpoisoned().next(entries)?
            };
            next.map(|name| char_array(&mut caller, &chars, name.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarFileLookup.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         name: GuestArray,
         feature: i32,
         release: i32| {
            let text = units(&mut caller, &name)?;
            let Ok(name) = String::from_utf16(&text) else {
                return Ok(-1);
            };
            let directories =
                VersionedDirectories::for_loader(release as u32, release == BOOT_NESTED_LOOKUP);
            if feature <= BASE_FEATURE
                || name.starts_with("META-INF/")
                || (directories == VersionedDirectories::None && name.ends_with('/'))
            {
                return Ok(-1);
            }
            let archive = archive(&caller, &handle)?;
            let guard = archive.entries.lock_unpoisoned();
            let entries = guard.as_ref().context("closed ZIP metadata")?;
            let versions = if directories == VersionedDirectories::All {
                &archive.versions
            } else {
                &archive.file_versions
            };
            for version in versions.range(..=feature).rev() {
                let candidate = format!("META-INF/versions/{version}/{name}");
                let index = entries
                    .index_for_name_raw(candidate.as_bytes())
                    .or_else(|| {
                        (directories != VersionedDirectories::None && !name.ends_with('/'))
                            .then(|| entries.index_for_name_raw(format!("{candidate}/").as_bytes()))
                            .flatten()
                    });
                if let Some(index) = index {
                    return Ok(i32::try_from(index)?);
                }
            }
            Ok(-1)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileEntryTimed.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              index: i32,
              chars: GuestArray,
              bytes: GuestArray,
              release: i32| {
            let item = archive(&caller, &handle)?.metadata(usize::try_from(index)?)?;
            // A zero release requests the unconverted central directory field.
            let timestamp = if release == 0 {
                i64::from(item.dos)
            } else {
                let legacy = release == 8;
                let timestamp = item
                    .extra
                    .as_deref()
                    .and_then(|extra| zip_input::extra_time(extra, legacy));
                timestamp.unwrap_or_else(|| {
                    let zone = date_format::default_zone(runtime(caller.data_mut())).zone;
                    zip_input::dos_time(item.dos, &zone, legacy)
                })
            };
            let (name, size, compressed, crc, method, extra, comment) =
                entry_fields(&mut caller, &chars, &bytes, item)?;
            Ok((
                name, size, compressed, crc, method, extra, comment, timestamp,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileComment.name(),
        |mut caller: Caller<'_, T>, handle: Handle, chars: GuestArray| {
            let comment = {
                let zip = archive(&caller, &handle)?;
                let guard = zip.entries.lock_unpoisoned();
                let archive = guard.as_ref().context("closed ZIP metadata")?;
                (!archive.archive.comment().is_empty())
                    .then(|| zip.encoding.decode(archive.archive.comment()).into_owned())
            };
            comment
                .map(|comment| char_array(&mut caller, &chars, comment.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileStream.name(),
        |mut caller: Caller<'_, T>, handle: Handle, index: i32, release: i32| {
            let reader = archive(&caller, &handle)?.reader(usize::try_from(index)?, release);
            match reader {
                Ok((reader, _)) => Ok(Some(ExternRef::new(&mut caller, Mutex::new(reader))?)),
                Err(_) => Ok(None),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarFileVerifiedStream.name(),
        move |mut caller: Caller<'_, T>, handle: Handle, index: i32, release: i32| {
            let signed = archive(&caller, &handle)?.signed;
            let limits = signed.then(|| crate::runtime_cli::archive::language::security::Settings::jar(runtime(caller.data_mut()), release));
            let reader =
                archive(&caller, &handle)?.verified_reader(usize::try_from(index)?, release, limits.as_deref());
            match reader {
                Ok(reader) => Ok((Some(ExternRef::new(&mut caller, Mutex::new(reader))?), 0)),
                Err(status) => Ok((None, status)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarFileSignerChains.name(),
        signed::chains::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileClose.name(),
        move |mut caller: Caller<'_, T>, handle: Handle| {
            let archive = archive(&caller, &handle)?;
            archive.entries.lock_unpoisoned().take();
            archive.file.lock_unpoisoned().take();
            if let Some(cache) = &archive.declarations {
                cache.lock_unpoisoned().take();
            }
            if let Some(key) = archive.url_key.get().cloned() {
                runtime(caller.data_mut()).jar_url_cache.evict(&key);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileRead.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: Option<GuestArray>,
         start: i32,
         len: i32| {
            let target = array
                .as_ref()
                .map(|array| GuestBytes::new(&caller, array, start, len))
                .transpose()?;
            let mut bytes = vec![0; target.as_ref().map_or(1, |bytes| bytes.len().min(BUFFER))];
            let result = reader(&caller, &handle)?.lock_unpoisoned().read(&mut bytes);
            let count = match result {
                Ok(count) => count,
                Err(status) => return Ok(status),
            };
            if let Some(target) = target {
                target.copy_from(&mut caller, 0, &bytes[..count])?;
                Ok(count as i32)
            } else {
                Ok(i32::from(bytes[0]))
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFileStreamState.name(),
        |caller: Caller<'_, T>, handle: Handle, operation: i32, value: i64| {
            let mut reader = reader(&caller, &handle)?.lock_unpoisoned();
            let status = match operation {
                abi::AVAILABLE => Ok(reader.available()),
                abi::SKIP => reader.skip(value),
                abi::CLOSE => {
                    reader.close();
                    Ok(0)
                }
                _ => wasmtime::bail!("unknown ZIP entry stream operation {operation}"),
            };
            Ok(match status {
                Ok(value) => (value, 0),
                Err(status) => (0, status),
            })
        },
    )?;
    Ok(())
}

fn archive<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Archive> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid ZIP file")
}

fn reader<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Mutex<EntryReader>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid ZIP entry stream")
}

// Keep at most the last declaration for metadata followed by a stream open.
// Streams retain their own references and still observe closing the archive.
struct Declaration {
    index: usize,
    bytes: Arc<[u8]>,
    crc: u32,
}

// Keep only names visited by this traversal. A short-circuiting stream
// should not read the metadata or payloads of later entries.
struct JarNames {
    feature: i32,
    index: usize,
    seen: HashSet<String>,
}

impl JarNames {
    fn next(&mut self, entries: &Directory) -> Result<Option<String>> {
        while self.index < entries.len() {
            let index = self.index;
            self.index += 1;
            let item = entries.by_index_data(index)?;
            let name = std::str::from_utf8(item.name_raw())?;
            let base = if let Some(path) = name.strip_prefix("META-INF/versions/") {
                let Some((version, suffix)) = path.split_once('/') else {
                    continue;
                };
                let Ok(version) = version.parse::<i32>() else {
                    continue;
                };
                if version > self.feature || suffix.is_empty() {
                    continue;
                }
                suffix
            } else {
                name
            };
            if self.seen.insert(base.to_owned()) {
                return Ok(Some(base.to_owned()));
            }
        }
        Ok(None)
    }
}

// ZIP general-purpose bit 11 applies to both the name and the entry comment.
fn entry_encoding(flags: u16, fallback: Encoding) -> Encoding {
    if flags & (1 << 11) != 0 {
        Encoding::Utf8
    } else {
        fallback
    }
}

struct Archive {
    location: Option<Box<Location>>,
    url_key: OnceLock<Arc<url_cache::Key>>,
    encoding: Encoding,
    decoded_names: Option<HashMap<String, usize>>,
    declarations: Option<Mutex<Option<Declaration>>>,
    file: SharedFile,
    length: u64,
    entries: Mutex<Option<Directory>>,
    manifest: ManifestIndex,
    signed: bool,
    signing: OnceLock<std::result::Result<signed::Plan, signed::Error>>,
    verified: Arc<Mutex<BTreeSet<String>>>,
    versions: BTreeSet<i32>,
    file_versions: BTreeSet<i32>,
}

struct Metadata {
    name: String,
    size: i64,
    compressed: i64,
    crc: i64,
    method: i32,
    comment: Option<String>,
    extra: Option<Vec<u8>>,
    dos: u32,
}

type EntryFields = (
    GuestArray,
    i64,
    i64,
    i64,
    i32,
    Option<GuestArray>,
    Option<GuestArray>,
);

fn entry_fields<T: 'static>(
    caller: &mut Caller<'_, T>,
    chars: &GuestArray,
    bytes: &GuestArray,
    item: Metadata,
) -> Result<EntryFields> {
    let name = char_array(caller, chars, item.name.encode_utf16())?;
    let comment = item
        .comment
        .map(|text| char_array(caller, chars, text.encode_utf16()))
        .transpose()?;
    let extra = item
        .extra
        .map(|data| bytes_array(caller, bytes, &data))
        .transpose()?;
    Ok((
        name,
        item.size,
        item.compressed,
        item.crc,
        item.method,
        extra,
        comment,
    ))
}

impl Archive {
    fn signed_plan(&self, release: i32, limits: &crate::runtime_cli::tls::certificates::JarLimits) -> std::result::Result<&signed::Plan, i32> {
        self.signing
            .get_or_init(|| {
                let mut entries = self.entries.lock_unpoisoned();
                let archive = entries.as_mut().ok_or(signed::Error::Metadata)?;
                let mut plan = signed::Plan::load(&mut archive.archive, release as u16)?;
                limits.restrict(&mut plan)?;
                Ok(plan)
            })
            .as_ref()
            .map_err(|error| match error {
                signed::Error::Manifest => abi::SIGNED_MANIFEST,
                _ => abi::SIGNED_METADATA,
            })
    }

    fn verified_reader(&self, index: usize, release: i32, limits: Option<&crate::runtime_cli::tls::certificates::JarLimits>) -> std::result::Result<EntryReader, i32> {
        let (mut reader, index) = self.reader(index, release).map_err(|_| abi::BAD_ENTRY)?;
        if self.signed {
            let plan = self.signed_plan(release, limits.ok_or(abi::SIGNED_METADATA)?)?;
            let item = self.metadata(index).map_err(|_| abi::BAD_ENTRY)?;
            if let Some(entry) = plan.entry(&item.name) {
                let mut digest = entry.reader().map_err(|_| abi::SIGNED_METADATA)?;
                if reader.declaration.is_some() {
                    // The signature covers the original bytes. Publish signers
                    // only when the client has consumed the declaration.
                    let mut entries = self.entries.lock_unpoisoned();
                    let mut original = entries
                        .as_mut()
                        .ok_or(abi::BAD_ENTRY)?
                        .by_index(index)
                        .map_err(|_| abi::BAD_ENTRY)?;
                    let mut buffer = [0; BUFFER];
                    loop {
                        let n = original.read(&mut buffer).map_err(|_| abi::SIGNED_ENTRY)?;
                        if n == 0 {
                            break;
                        }
                        digest.update(&buffer[..n]).map_err(|_| abi::SIGNED_ENTRY)?;
                    }
                }
                reader.verification = Some(SignedRead {
                    reader: digest,
                    name: item.name,
                    verified: self.verified.clone(),
                });
                if reader.size == 0 {
                    reader.authenticate(&[])?;
                }
            }
        }
        Ok(reader)
    }

    fn open(
        runtime: &Runtime,
        path: &[u16],
        release: i32,
        delete: bool,
        encoding: Encoding,
    ) -> std::result::Result<(Self, i32), i32> {
        if path.contains(&0) {
            return Err(abi::OPEN_INVALID_PATH);
        }
        if path.is_empty() {
            return Err(abi::OPEN_MISSING);
        }
        let location = Location::resolve(runtime, path, release).ok_or(abi::OPEN_DENIED)?;
        let descriptor = in_tokio(async {
            let mut opened = OpenedFile::open(location.clone(), NATIVE_CHANNEL).await?;
            if delete {
                opened.unlink().await;
            }
            opened.take()
        })
        .map_err(|error| match error {
            ErrorCode::NoEntry | ErrorCode::NotDirectory => abi::OPEN_MISSING,
            ErrorCode::Access | ErrorCode::NotPermitted => abi::OPEN_DENIED,
            ErrorCode::IsDirectory => abi::OPEN_DIRECTORY,
            _ => abi::OPEN_IO,
        })?;
        let Descriptor::File(wasi) = descriptor else {
            return Err(abi::OPEN_DIRECTORY);
        };
        let length = wasi.file.metadata().map_err(|_| abi::OPEN_IO)?.len();
        let (mut archive, count) = Self::from_backing(
            Backing::File(wasi.file), length, encoding.for_release(release), false,
        )?;
        if !delete {
            archive.location = Some(Box::new(location));
        }
        Ok((archive, count))
    }

    fn from_backing(
        backing: Backing,
        length: u64,
        encoding: Encoding,
        boot_nested: bool,
    ) -> std::result::Result<(Self, i32), i32> {
        if length == 0 {
            return Err(abi::OPEN_EMPTY);
        }
        // Only JarURLConnection opens embedded bytes. Files explicitly opened
        // by an application must keep their original ZIP contents.
        let declarations =
            matches!(backing, Backing::Bytes(_) | Backing::Packed(_)).then(|| Mutex::new(None));
        let file = Arc::new(Mutex::new(Some(backing)));
        let source = Source {
            file: file.clone(),
            length,
            position: 0,
        };
        let entries = Directory::new(source, boot_nested).map_err(|_| abi::OPEN_BAD)?;
        let count = i32::try_from(entries.len()).map_err(|_| abi::OPEN_BAD)?;
        // Keep the existing raw index for UTF-8 archives, including all JARs.
        let mut decoded_names = (!matches!(encoding, Encoding::Utf8)).then(HashMap::new);
        let mut manifest = ManifestIndex::default();
        let mut signed = false;
        let mut versions = BTreeSet::new();
        let mut file_versions = BTreeSet::new();
        for index in 0..entries.len() {
            let entry = entries.by_index_data(index).map_err(|_| abi::OPEN_BAD)?;
            if entry.encrypted() || method(entry.compression()).is_none() {
                return Err(abi::OPEN_BAD);
            }
            let codec = entry_encoding(entry.flags().as_u16(), encoding);
            let name = codec.decode_strict(entry.name_raw()).ok_or(abi::OPEN_BAD)?;
            if let Some(names) = &mut decoded_names {
                names.insert(name.into_owned(), index);
                continue;
            }
            if let Some((version, _)) = name
                .strip_prefix("META-INF/versions/")
                .and_then(|entry| entry.split_once('/'))
                && let Some(feature) = overlay_feature(version)
            {
                versions.insert(feature);
                if !name.ends_with('/') {
                    file_versions.insert(feature);
                }
            }
            if let Some((directory, resource)) = name.split_once('/')
                && directory.eq_ignore_ascii_case("META-INF")
                && !resource.contains('/')
            {
                if resource.eq_ignore_ascii_case("MANIFEST.MF") {
                    manifest.observe(name.as_bytes(), index, entry.central_header_start());
                } else {
                    let name = resource.to_ascii_uppercase();
                    signed |= name.starts_with("SIG-")
                        || [".RSA", ".DSA", ".EC"]
                            .iter()
                            .any(|suffix| name.ends_with(suffix));
                }
            }
        }
        let entries = Mutex::new(Some(entries));
        Ok((
            Self {
                location: None,
                url_key: OnceLock::new(),
                encoding,
                decoded_names,
                declarations,
                file,
                length,
                entries,
                signed: signed && manifest.selected(17).is_some(),
                manifest,
                signing: OnceLock::new(),
                verified: Arc::new(Mutex::new(BTreeSet::new())),
                versions,
                file_versions,
            },
            count,
        ))
    }

    fn declaration(
        &self,
        archive: &mut Directory,
        index: usize,
    ) -> Result<Option<(Arc<[u8]>, u32)>> {
        let Some(cache) = &self.declarations else {
            return Ok(None);
        };
        if !archive
            .by_index_data(index)?
            .name_raw()
            .ends_with(b".class")
        {
            return Ok(None);
        }
        let mut cached = cache.lock_unpoisoned();
        if let Some(item) = cached.as_ref().filter(|item| item.index == index) {
            return Ok(Some((item.bytes.clone(), item.crc)));
        }
        let mut original = Vec::new();
        archive.by_index(index)?.read_to_end(&mut original)?;
        let bytes: Arc<[u8]> = unjw::java::bound_declaration_stub(&original)
            .map_err(|error| wasmtime::format_err!("invalid embedded class: {error}"))?
            .into();
        let crc = zlib_rs::crc32::crc32(0, &bytes);
        *cached = Some(Declaration {
            index,
            bytes: bytes.clone(),
            crc,
        });
        Ok(Some((bytes, crc)))
    }

    fn metadata(&self, index: usize) -> Result<Metadata> {
        let mut entries = self.entries.lock_unpoisoned();
        let archive = entries.as_mut().context("closed ZIP metadata")?;
        if let Some(edits) = &archive.edits {
            let mut data = match edits.item(index)? {
                edit::Item::Original(i) => self.physical_metadata(archive, i)?,
                edit::Item::Directory(dos) => archive.edits.as_ref().unwrap().directory(index, dos)?,
                edit::Item::Written(file) => {
                    let mut data = file.metadata(0)?;
                    // OpenJDK publishes the CRC of STORED entries on remount.
                    // Leave the staged archive's actual checksum intact.
                    if data.method == STORED {
                        data.crc = 0;
                    }
                    data
                }
            };
            archive.edits.as_ref().unwrap().apply(&mut data);
            return Ok(data);
        }
        self.physical_metadata(archive, index)
    }

    fn physical_metadata(&self, archive: &mut Directory, index: usize) -> Result<Metadata> {
        let logical = index.checked_sub(archive.len()).and_then(|i| archive.view.as_ref()?.extra(i));
        let index = logical.as_ref().map_or(index, |(_, physical)| *physical);
        // A damaged entry must not trap the Wasm module during enumeration.
        // The stream open reports BAD_ENTRY if no declaration can be built.
        let declaration = self.declaration(archive, index).ok().flatten();
        let entry = archive.by_index_data(index)?;
        let codec = entry_encoding(entry.flags().as_u16(), self.encoding);
        let name = match logical {
            Some((name, _)) => name,
            None => codec.decode_strict(entry.name_raw()).context("invalid ZIP name")?.into_owned(),
        };
        let comment = (!entry.comment_raw().is_empty())
            .then(|| codec.decode(entry.comment_raw()).into_owned());
        let (dos, extra) = self.central_metadata(entry.central_header_start())?;
        let (size, compressed, crc, method) = if let Some((bytes, crc)) = declaration {
            let size = i64::try_from(bytes.len())?;
            (size, size, i64::from(crc), STORED)
        } else {
            (
                i64::try_from(entry.size())?,
                i64::try_from(entry.compressed_size())?,
                i64::from(entry.crc32()),
                method(entry.compression()).context("unsupported ZIP method")?,
            )
        };
        archive.remember(index);
        Ok(Metadata {
            name,
            size,
            compressed,
            crc,
            method,
            comment,
            extra,
            dos,
        })
    }

    fn central_metadata(&self, offset: u64) -> io::Result<(u32, Option<Vec<u8>>)> {
        let mut file = Source {
            file: self.file.clone(),
            length: self.length,
            position: offset,
        };
        let mut header = [0; 46];
        file.read_exact(&mut header)?;
        let dos = u32::from_le_bytes([header[12], header[13], header[14], header[15]]);
        let name_length = u16::from_le_bytes([header[28], header[29]]);
        let extra_length = u16::from_le_bytes([header[30], header[31]]);
        if extra_length == 0 {
            return Ok((dos, None));
        }
        file.seek(SeekFrom::Current(i64::from(name_length)))?;
        let mut extra = vec![0; usize::from(extra_length)];
        file.read_exact(&mut extra)?;
        Ok((dos, Some(extra)))
    }

    fn reader(&self, index: usize, release: i32) -> Result<(EntryReader, usize)> {
        let mut guard = self.entries.lock_unpoisoned();
        let archive = guard.as_mut().context("closed ZIP metadata")?;
        let index = if let Some(edits) = &archive.edits {
            match edits.item(index)? {
                edit::Item::Original(i) => i,
                edit::Item::Directory(_) => wasmtime::bail!("directory has no byte stream"),
                edit::Item::Written(file) => return file.reader(0, release),
            }
        } else {
            archive.stream_index(index)
        };
        let declaration = self.declaration(archive, index)?.map(|(bytes, _)| bytes);
        let entry = archive.for_stream(index)?;
        let start = entry.data_start().context("missing ZIP data offset")?;
        let end = start
            .checked_add(entry.compressed_size())
            .context("ZIP entry file offset overflow")?;
        wasmtime::ensure!(end <= self.length, "truncated ZIP entry");
        let source = Source {
            file: self.file.clone(),
            length: end,
            position: start,
        };
        let method = method(entry.compression()).context("unsupported ZIP method")?;
        let compressed = if declaration.is_none() && method == DEFLATED {
            Some(Compressed {
                decoder: ZipInflater::new()
                    .map_err(|_| wasmtime::format_err!("cannot initialize ZIP inflater"))?,
                input: BufReader::with_capacity(BUFFER, source),
                finished: false,
            })
        } else {
            None
        };
        Ok((
            EntryReader {
                file: self.file.clone(),
                start,
                size: match &declaration {
                    Some(data) => i64::try_from(data.len())?,
                    None => i64::try_from(entry.size())?,
                },
                declaration,
                consumed: 0,
                release,
                closed: false,
                compressed,
                deflated: method == DEFLATED,
                verification: None,
            },
            index,
        ))
    }
}

fn method(method: CompressionMethod) -> Option<i32> {
    match method {
        CompressionMethod::Stored => Some(STORED),
        CompressionMethod::Deflated => Some(DEFLATED),
        _ => None,
    }
}

#[derive(Clone)]
struct Source {
    file: SharedFile,
    length: u64,
    position: u64,
}

impl Read for Source {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        let amount = target
            .len()
            .min(usize::try_from(self.length.saturating_sub(self.position)).unwrap_or(usize::MAX));
        if amount == 0 {
            return Ok(0);
        }
        let guard = self.file.lock_unpoisoned();
        let count = match guard.as_ref().ok_or(io::ErrorKind::BrokenPipe)? {
            Backing::File(file) => {
                let mut file = file.as_ref();
                file.seek(SeekFrom::Start(self.position))?;
                file.read(&mut target[..amount])?
            }
            Backing::Packed(file) => {
                file.read_at(self.position as usize, &mut target[..amount])
                    .map_err(io::Error::other)?;
                amount
            }
            Backing::Bytes(bytes) => {
                let start = self.position as usize;
                target[..amount].copy_from_slice(&bytes[start..start + amount]);
                amount
            }
        };
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for Source {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        let position = match position {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(delta) => self.length.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
        };
        self.position = position.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}

struct EntryReader {
    declaration: Option<Arc<[u8]>>,
    file: SharedFile,
    start: u64,
    size: i64,
    consumed: i64,
    release: i32,
    closed: bool,
    compressed: Option<Compressed>,
    deflated: bool,
    verification: Option<SignedRead>,
}

struct SignedRead {
    reader: signed::Reader,
    name: String,
    verified: Arc<Mutex<BTreeSet<String>>>,
}

impl EntryReader {
    fn authenticate(&mut self, bytes: &[u8]) -> std::result::Result<(), i32> {
        let complete = self.remaining() == 0;
        let Some(verification) = &mut self.verification else {
            return Ok(());
        };
        if self.declaration.is_none() {
            verification
                .reader
                .update(bytes)
                .map_err(|_| abi::SIGNED_ENTRY)?;
        }
        if complete {
            if let Some(compressed) = &mut self.compressed {
                if compressed.read(&mut [0; 1])? != 0 {
                    return Err(abi::SIGNED_ENTRY);
                }
            }
            verification
                .reader
                .finish()
                .map_err(|_| abi::SIGNED_ENTRY)?;
            verification
                .verified
                .lock_unpoisoned()
                .insert(std::mem::take(&mut verification.name));
            self.verification = None;
        }
        Ok(())
    }

    fn remaining(&self) -> i64 {
        self.size.saturating_sub(self.consumed).max(0)
    }

    fn available(&self) -> i64 {
        if self.closed || self.file.lock_unpoisoned().is_none() {
            0
        } else {
            self.remaining().min(i64::from(i32::MAX))
        }
    }

    fn close(&mut self) {
        self.closed = true;
        self.compressed.take();
        self.declaration.take();
    }

    fn read(&mut self, target: &mut [u8]) -> std::result::Result<usize, i32> {
        if self.file.lock_unpoisoned().is_none() {
            return Err(if self.deflated {
                abi::STREAM_CLOSED
            } else if self.release == 8 {
                abi::EOF
            } else {
                abi::ZIP_CLOSED
            });
        }
        if !self.deflated {
            if self.closed || self.remaining() == 0 {
                return Err(abi::EOF);
            }
        } else if self.closed {
            return Err(abi::STREAM_CLOSED);
        }
        if target.is_empty() {
            return Ok(0);
        }
        let count = if let Some(bytes) = &self.declaration {
            let offset = usize::try_from(self.consumed).map_err(|_| abi::OFFSET)?;
            let source = bytes.get(offset..).ok_or(abi::OFFSET)?;
            let count = target.len().min(source.len());
            target[..count].copy_from_slice(&source[..count]);
            count
        } else if let Some(compressed) = self.compressed.as_mut() {
            compressed.read(target)?
        } else {
            let offset = u64::try_from(self.consumed).map_err(|_| abi::OFFSET)?;
            let length = self
                .start
                .checked_add(self.size as u64)
                .ok_or(abi::BAD_ENTRY)?;
            let position = self.start.checked_add(offset).ok_or(abi::BAD_ENTRY)?;
            let mut source = Source {
                file: self.file.clone(),
                length,
                position,
            };
            source.read(target).map_err(|_| abi::INPUT_IO)?
        };
        if self.verification.is_some() && (count == 0 || count as i64 > self.remaining()) {
            return Err(abi::SIGNED_ENTRY);
        }
        if count == 0 {
            return Err(abi::EOF);
        }
        self.consumed = self.consumed.saturating_add(count as i64);
        self.authenticate(&target[..count])?;
        Ok(count)
    }

    fn skip(&mut self, count: i64) -> std::result::Result<i64, i32> {
        if !self.deflated && self.verification.is_none() {
            let count = if self.release == 8 {
                count.min(self.remaining())
            } else {
                count.clamp(0, self.remaining())
            };
            if self.closed {
                return Ok(0);
            }
            self.consumed = self.consumed.saturating_add(count);
            return Ok(count);
        }
        if count < 0 {
            return Err(abi::NEGATIVE_SKIP);
        }
        let mut skipped = 0;
        let mut buffer = [0; BUFFER];
        while skipped < count {
            let length = (count - skipped).min(BUFFER as i64) as usize;
            match self.read(&mut buffer[..length]) {
                Ok(len) => skipped += len as i64,
                Err(abi::EOF) => break,
                Err(error) => return Err(error),
            }
        }
        Ok(skipped)
    }
}

struct Compressed {
    decoder: ZipInflater,
    input: BufReader<Source>,
    finished: bool,
}

impl Compressed {
    fn read(&mut self, output: &mut [u8]) -> std::result::Result<usize, i32> {
        use std::io::BufRead;
        while !self.finished {
            let input = self.input.fill_buf().map_err(|_| abi::INPUT_IO)?;
            let (consumed, finished, status, bytes) =
                self.decoder.inflate(input, vec![0; output.len()]);
            self.input.consume(consumed);
            self.finished = finished;
            if status != ReturnCode::Ok as i32 && status != ReturnCode::StreamEnd as i32 {
                return Err(abi::BAD_ENTRY);
            }
            if !bytes.is_empty() {
                output[..bytes.len()].copy_from_slice(&bytes);
                return Ok(bytes.len());
            }
            if consumed == 0 && !finished {
                return Err(abi::BAD_ENTRY);
            }
        }
        Ok(0)
    }
}
