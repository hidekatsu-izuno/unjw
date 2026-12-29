//! A ZipFS mount gets a private index on its first mutation. Ordinary ZipFile
//! readers retain their original central directory and compressed data.
use super::super::{Filesystem, copy, zip_output};
use super::*;
use indexmap::IndexMap;
use unjw::wasm::archive_runtime::filesystem::attribute;
use wasmtime_wasi::p2::bindings::filesystem::types::{
    DescriptorFlags, DescriptorType, HostDescriptor, OpenFlags, PathFlags,
};
use zip::{DateTime, ZipWriter, write::SimpleFileOptions};

mod attributes;
mod encoded;
mod output;
mod spool;
mod transfer;

#[derive(Clone)]
pub(super) enum Item {
    Original(usize),
    Directory(u32),
    Written(Arc<Archive>),
}

pub(super) struct Changes {
    items: IndexMap<String, Item>,
    dirty: bool,
    attributes: HashMap<String, attributes::Update>,
}

fn initial_mode(flags: i32) -> Option<u32> {
    let encoded = flags >> abi::FS_MODE_SHIFT;
    (1..=0o1000)
        .contains(&encoded)
        .then(|| (encoded - 1) as u32)
}

// Files cannot also be directories, even implicit parents. Sort slash-
// terminated keys so a file always precedes its directory or first child.
// Keep this check specific to mounting, not ordinary ZipFile access.
fn conflicting_paths(entries: &Directory, encoding: Encoding) -> Result<bool> {
    let mut paths = Vec::with_capacity(entries.len());
    for index in 0..entries.len() {
        let entry = entries.by_index_data(index)?;
        let codec = entry_encoding(entry.flags().as_u16(), encoding);
        let name = codec.decode_strict(entry.name_raw()).context("invalid entry name")?;
        let mut key = String::with_capacity(name.len() + 1);
        for part in name.split('/').filter(|part| !part.is_empty()) {
            key.push_str(part);
            key.push('/');
        }
        paths.push((key, name.ends_with('/')));
    }
    paths.sort_unstable();
    Ok(paths.windows(2).any(|pair| {
        let (path, directory) = &pair[0];
        !directory && pair[1].0.starts_with(path.as_str())
    }))
}

impl Changes {
    fn ensure(entries: &mut Directory, encoding: Encoding) -> std::result::Result<&mut Self, i32> {
        if entries.edits.is_none() {
            entries.edits = Some(Box::new(
                Self::load(entries, encoding).map_err(|_| abi::FS_IO)?,
            ));
        }
        entries.edits.as_deref_mut().ok_or(abi::FS_IO)
    }

    fn load(entries: &Directory, encoding: Encoding) -> Result<Self> {
        let mut items = IndexMap::with_capacity(entries.len());
        for index in 0..entries.len() {
            let e = entries.by_index_data(index)?;
            let codec = entry_encoding(e.flags().as_u16(), encoding);
            let name = codec
                .decode_strict(e.name_raw())
                .context("invalid entry name")?;
            items.insert(name.into_owned(), Item::Original(index));
        }
        Ok(Self {
            items,
            dirty: false,
            attributes: HashMap::new(),
        })
    }

    pub(super) fn lookup(&self, name: &str, directories: bool) -> i32 {
        self.items
            .get_index_of(name)
            .or_else(|| {
                if directories && !name.ends_with('/') {
                    self.items.get_index_of(&format!("{name}/"))
                } else {
                    None
                }
            })
            .map_or(-1, |i| i as i32)
    }

    pub(super) fn original(&self, name: &str) -> Option<usize> {
        match self.items.get(name)? {
            Item::Original(index) => Some(*index),
            Item::Directory(_) | Item::Written(_) => None,
        }
    }

    pub(super) fn item(&self, index: usize) -> Result<Item> {
        Ok(self
            .items
            .get_index(index)
            .context("invalid ZIP index")?
            .1
            .clone())
    }

    pub(super) fn directory(&self, index: usize, dos: u32) -> Result<Metadata> {
        Ok(Metadata {
            name: self
                .items
                .get_index(index)
                .context("invalid ZIP index")?
                .0
                .clone(),
            size: 0,
            compressed: 0,
            crc: 0,
            method: STORED,
            comment: None,
            extra: None,
            dos,
        })
    }

    fn has_children(&self, dir: &str) -> bool {
        self.items
            .keys()
            .any(|name| name.len() > dir.len() && name.starts_with(dir))
    }

    fn change(&mut self, name: &str, op: i32, dos: u32) -> i32 {
        let name = name.strip_prefix('/').unwrap_or(name);
        let mode = initial_mode(op);
        let op = op & ((1 << abi::FS_MODE_SHIFT) - 1);
        if op == abi::FS_MKDIRS {
            let mut prefix = String::new();
            for part in name.split('/').filter(|p| !p.is_empty()) {
                prefix.push_str(part);
                if self.items.contains_key(&prefix) {
                    return abi::FS_EXISTS;
                }
                prefix.push('/');
                if !self.items.contains_key(&prefix) && !self.has_children(&prefix) {
                    if mode.is_some() {
                        self.attributes.entry(prefix.clone()).or_default().mode = mode;
                    }
                    self.items.insert(prefix.clone(), Item::Directory(dos));
                    self.dirty = true;
                }
            }
            return self.items.len() as i32;
        }
        let dir = format!("{name}/");
        if name.is_empty() {
            return if op == abi::FS_MKDIR {
                abi::FS_EXISTS
            } else {
                abi::FS_IO
            };
        }
        match op {
            abi::FS_MKDIR => {
                if self.items.contains_key(name)
                    || self.items.contains_key(&dir)
                    || self.has_children(&dir)
                {
                    return abi::FS_EXISTS;
                }
                if let Some((parent, _)) = name.rsplit_once('/') {
                    let prefix = format!("{parent}/");
                    if !self.items.contains_key(&prefix) && !self.has_children(&prefix) {
                        return abi::FS_MISSING;
                    }
                }
                if mode.is_some() {
                    self.attributes.entry(dir.clone()).or_default().mode = mode;
                }
                self.items.insert(dir, Item::Directory(dos));
            }
            abi::FS_DELETE => {
                if self.has_children(&dir) {
                    return abi::FS_NOT_EMPTY;
                }
                self.attributes.remove(name);
                self.attributes.remove(&dir);
                if self.items.shift_remove(name).is_none()
                    && self.items.shift_remove(&dir).is_none()
                {
                    return abi::FS_MISSING;
                }
            }
            _ => return abi::FS_IO,
        }
        self.dirty = true;
        self.items.len() as i32
    }

    fn write(&self, entries: &mut Directory, file: &mut File, encoding: Encoding) -> Result<()> {
        let mut out = ZipWriter::new(file);
        out.set_raw_comment(entries.archive.comment().into())?;
        if entries.mount_options & abi::MOUNT_ZIP64 != 0 {
            out.set_raw_zip64_extensible_data_sector(Box::default());
        }
        for (name, item) in &self.items {
            let update = self.attributes.get(name);
            match *item {
                Item::Original(i) => attributes::write(&mut out, entries.by_index(i)?, update)?,
                Item::Written(ref archive) => {
                    let mut guard = archive.entries.lock_unpoisoned();
                    let source = guard.as_mut().context("closed staged entry")?;
                    attributes::write(&mut out, source.by_index(0)?, update)?;
                }
                Item::Directory(dos) => {
                    let time = DateTime::try_from_msdos((dos >> 16) as u16, dos as u16)?;
                    let options = SimpleFileOptions::default()
                        .compression_method(CompressionMethod::Stored)
                        .last_modified_time(time);
                    let options = if let Some(update) = update {
                        update.options(options, true)?
                    } else {
                        options.into_full_options()
                    };
                    if matches!(encoding, Encoding::Utf8) || name.is_ascii() {
                        out.add_directory(name.as_str(), options)?;
                    } else {
                        let raw = encoded::name(encoding, name)?;
                        encoded::write(&mut out, &raw, true, options, io::empty())?;
                    }
                }
            }
        }
        out.finish()?.sync_all()?;
        Ok(())
    }
}

fn writable(zip: &Archive, dir: &Directory) -> bool {
    dir.view.is_none()
        && dir.mount_options & abi::MOUNT_READ_ONLY == 0
        && zip.location.as_deref().is_some_and(|location| {
            location.clone().attribute(attribute::WRITE) != 0
                && location
                    .clone()
                    .stat(false)
                    .is_ok_and(|s| s.type_ == DescriptorType::RegularFile)
        })
}

fn commit(zip: &Archive) -> Result<()> {
    let mut guard = zip.entries.lock_unpoisoned();
    let entries = guard.as_mut().context("closed ZipFS")?;
    if !entries.edits.as_ref().is_some_and(|edits| edits.dirty) {
        return Ok(());
    }
    wasmtime::ensure!(writable(zip, entries), "read-only ZipFS");
    let location = zip
        .location
        .as_deref()
        .context("missing ZIP location")?
        .clone();
    let permissions = match zip.file.lock_unpoisoned().as_ref() {
        Some(Backing::File(file)) => file.metadata()?.permissions(),
        _ => wasmtime::bail!("not a local archive"),
    };
    let mut random = [0u8; 16];
    crate::runtime_cli::entropy::rand_bytes(&mut random)?;
    let edits = entries.edits.take().context("missing ZIP edits")?;
    in_tokio(async {
        let mut fs = Filesystem::default();
        let (dir, path) = fs.location(location)?;
        let parent = path.rfind('/').map_or("", |i| &path[..=i]);
        let tmp = format!("{parent}.unjw-{:032x}.tmp", u128::from_ne_bytes(random));
        let mut view = fs.view();
        let fd = view
            .open_at(
                copy(&dir),
                PathFlags::empty(),
                tmp.clone(),
                OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
                DescriptorFlags::WRITE,
            )
            .await
            .map_err(|e| wasmtime::format_err!("{e}"))?;
        let write = (|| -> Result<()> {
            let Descriptor::File(file) = view.table.delete(fd)? else {
                wasmtime::bail!("not a file");
            };
            let mut file = file.file.try_clone()?;
            file.set_permissions(permissions)?;
            edits.write(entries, &mut file, zip.encoding)
        })();
        let result = match write {
            Ok(()) => view
                .rename_at(copy(&dir), tmp.clone(), copy(&dir), path)
                .await
                .map_err(|e| wasmtime::format_err!("{e}")),
            Err(error) => Err(error),
        };
        if result.is_err() {
            let _ = view.unlink_file_at(dir, tmp).await;
        }
        result
    })
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    output::link(linker, runtime)?;
    attributes::link(linker, runtime)?;
    transfer::link(linker, runtime)?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsConfigure.name(),
        |caller: Caller<'_, T>, handle: Handle, options: i32| {
            let zip = archive(&caller, &handle)?;
            let mut guard = zip.entries.lock_unpoisoned();
            let dir = guard.as_mut().context("closed ZipFS")?;
            match conflicting_paths(dir, zip.encoding) {
                Ok(true) => return Ok(abi::FS_EXISTS),
                Err(_) => return Ok(abi::FS_IO),
                Ok(false) => {}
            }
            dir.mount_options |=
                options & (abi::MOUNT_ZIP64 | abi::MOUNT_READ_ONLY | abi::MOUNT_TEMP_FILE);
            let writable = writable(zip, dir);
            Ok(if !writable && options & abi::MOUNT_READ_WRITE != 0 {
                abi::FS_READ_ONLY
            } else {
                i32::from(writable)
            })
        },
    )?;
    // Retain the original query for already compiled modules.
    linker.func_wrap(
        MODULE,
        Import::ZipFsChange.name(),
        move |mut caller: Caller<'_, T>, handle: Handle, path: GuestArray, op: i32| {
            let Ok(name) = String::from_utf16(&units(&mut caller, &path)?) else {
                return Ok(abi::FS_IO);
            };
            let zone = date_format::default_zone(runtime(caller.data_mut())).zone;
            let dos = zip_output::dos_time(jiff::Timestamp::now().as_millisecond(), &zone);
            let zip = archive(&caller, &handle)?;
            let mut guard = zip.entries.lock_unpoisoned();
            let dir = guard.as_mut().context("closed ZipFS")?;
            if !writable(zip, dir) {
                return Ok(abi::FS_READ_ONLY);
            }
            Ok(match Changes::ensure(dir, zip.encoding) {
                Ok(changes) => changes.change(&name, op, dos),
                Err(status) => status,
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipFsCommit.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            Ok(if commit(archive(&caller, &handle)?).is_ok() {
                0
            } else {
                abi::FS_IO
            })
        },
    )?;
    Ok(())
}
