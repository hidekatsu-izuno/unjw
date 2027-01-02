//! Immutable archive data, shared between the servlet, class path and JAR views.
//! The guest carries logical offsets. Only the host handles LZ4 and class images.
mod archive;
mod headers;
mod compression;
use compression::compressed_media;
mod index;
mod jar_urls;
mod transfer;
pub(crate) use archive::is_archive;
pub(crate) use archive::virtualize;
pub use transfer::{Destination, Transfer};

use crate::java::{
    classfile::image,
    compiler::emit::{write_platform_class, write_platform_module},
    platform::system_modules,
};
use anyhow::{Context, Result, bail, ensure};
use bytes::Bytes;
use lz4_flex::block;
use unjw_crypto::sha256;
use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub const SECTION: &str = "unjw.resources.lz4.v1";
const BLOCK: usize = 256 * 1024;
const MAX_CLASS: usize = 64 * 1024 * 1024;
const RAW: u8 = 0;
const DECLARATION: u8 = 1;
const PLATFORM: u8 = 2;
const LINK: u8 = 3;
const PLATFORM_KEY: u8 = 4;
const INDEX_DELTA: u8 = 5;
const JAR_HEADERS: u8 = 6;
const SMALL: usize = 4096;

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

// Stable across builds even if the order of builtins changes. The record's
// length and CRC still validate the generated declaration on first access.
fn platform_key(module: &str, name: &str) -> Result<[u8; 8]> {
    Ok(sha256(format!("{module}\0{name}").as_bytes())?[..8].try_into()?)
}

fn platform_entry(release: u16, key: [u8; 8]) -> Result<(&'static str, &'static str)> {
    use std::sync::OnceLock;
    type Catalog = HashMap<[u8; 8], (&'static str, &'static str)>;
    static CATALOGS: OnceLock<Mutex<HashMap<u16, Catalog>>> = OnceLock::new();
    ensure!((8..=25).contains(&release), "unknown platform release");
    let mut catalogs = lock_unpoisoned(CATALOGS.get_or_init(Default::default));
    if let std::collections::hash_map::Entry::Vacant(slot) = catalogs.entry(release) {
        let mut catalog = Catalog::new();
        for (module, name) in crate::wasm::platform_resource_names(release) {
            let pair = (module, name);
            ensure!(
                catalog
                    .insert(platform_key(module, name)?, pair)
                    .is_none_or(|old| old == pair),
                "ambiguous platform resource"
            );
        }
        slot.insert(catalog);
    }
    catalogs[&release]
        .get(&key)
        .copied()
        .context("unknown platform resource")
}
const COMPRESSED: u8 = 128;
const CACHE: usize = 4 * 1024 * 1024;

#[derive(Default)]
pub(crate) struct Builder {
    blocks: Vec<u8>,
    ids: HashMap<(u8, [u8; 32]), u32>,
    hashes: Vec<[u8; 32]>,
    tables: Vec<u8>,
    table_hashes: HashMap<i64, [u8; 32]>,
    jar_keys: HashMap<[u8; 32], i64>,
    linked: Vec<u8>,
    indexes: Vec<index::Pending>,
}

#[derive(Default)]
pub(crate) struct Payload {
    refs: Vec<u32>,
    small: Vec<Vec<u8>>,
    len: usize,
    // Only a classpath table has independently addressable offsets. A
    // ServletContext stream or a ZIP view must retain its original order.
    positions: Option<HashMap<u32, (usize, i32)>>,
}

impl Payload {
    pub fn offset(&self) -> i32 {
        self.len as i32
    }

    // Reuse any identical contiguous run already in the classpath table,
    // including a file stored as part of a previously visited virtual JAR.
    pub(crate) fn classpath_range(
        &mut self,
        append: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<(i32, i32)> {
        let start = self.offset();
        let first = self.refs.len();
        self.positions.get_or_insert_with(HashMap::new);
        append(self)?;
        let length = self.offset() - start;
        let added = &self.refs[first..];
        if let Some(id) = added.first()
            && let Some(&(previous, offset)) = self.positions.as_ref().unwrap().get(id)
            && previous + added.len() <= first
            && !added.contains(&u32::MAX)
            && self.refs[previous..first].starts_with(added)
        {
            // All these IDs existed before the append. No new map entry
            // can refer to the discarded suffix.
            self.refs.truncate(first);
            self.len = start as usize;
            return Ok((offset, length));
        }
        Ok((start, length))
    }

    fn push(&mut self, id: u32, n: usize) -> Result<()> {
        ensure!(
            n <= i32::MAX as usize - self.len,
            "resource data exceeds JVM array limits"
        );
        if id != u32::MAX && let Some(positions) = &mut self.positions {
            positions.entry(id).or_insert((self.refs.len(), self.len as i32));
        }
        self.refs.push(id);
        self.len += n;
        Ok(())
    }

    pub fn bytes(&mut self, pack: &mut Builder, bytes: &[u8]) -> Result<()> {
        let compressed = compressed_media(bytes);
        for part in bytes.chunks(BLOCK) {
            self.push(pack.data_block(part, compressed)?, part.len())?;
        }
        Ok(())
    }

    pub fn platform(
        &mut self,
        pack: &mut Builder,
        release: u16,
        module: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<()> {
        let mut id = release.to_le_bytes().to_vec();
        if name != "module-info" && (8..=25).contains(&release) {
            id.extend(platform_key(module, name)?);
            return self.push(pack.block(PLATFORM_KEY, bytes, &id)?, bytes.len());
        }
        id.extend(module.as_bytes());
        id.push(0);
        id.extend(name.as_bytes());
        self.push(pack.block(PLATFORM, bytes, &id)?, bytes.len())
    }

    pub fn resource(&mut self, pack: &mut Builder, name: &str, bytes: &[u8]) -> Result<()> {
        self.resource_data(pack, name, Cow::Borrowed(bytes))
    }

    pub(super) fn resource_data(
        &mut self,
        pack: &mut Builder,
        name: &str,
        bytes: Cow<'_, [u8]>,
    ) -> Result<()> {
        let owner = crate::wasm::split::resource_owner(name, &bytes)?;
        let start = pack.hashes.len();
        let result = if name.ends_with(".class") && bytes.len() > 8 {
            let plan = image::encode(&bytes, false)?;
            self.push(pack.block(DECLARATION, &bytes, &plan)?, bytes.len())
        } else if archive::is_archive(name, &bytes) {
            self.archive(pack, &bytes, false, 0)
        } else if owner == 0 && (1..=SMALL).contains(&bytes.len())
            && !name.contains("!/") && !compressed_media(&bytes) {
            self.push(u32::MAX, bytes.len())?;
            self.small.push(bytes.into_owned());
            Ok(())
        } else {
            self.bytes(pack, &bytes)
        };
        crate::wasm::split::mark(owner, &pack.hashes[start..]);
        result
    }

    // Defer small resources until we know which ones repeat. Their logical
    // offsets stay fixed, regardless of how many physical blocks they share.
    fn pack_small(&mut self, pack: &mut Builder) -> Result<()> {
        let files = std::mem::take(&mut self.small);
        let mut counts = HashMap::new();
        for bytes in &files {
            *counts.entry(bytes.as_slice()).or_insert(0usize) += 1;
        }
        let mut files = files.iter();
        let mut group = Vec::new();
        let mut flush = |group: &mut Vec<u8>, refs: &mut Vec<u32>| -> Result<()> {
            if !group.is_empty() {
                refs.push(pack.block(RAW, group, group)?);
                group.clear();
            }
            Ok(())
        };
        for id in std::mem::take(&mut self.refs) {
            if id != u32::MAX {
                flush(&mut group, &mut self.refs)?;
                self.refs.push(id);
                continue;
            }
            let file = files.next().unwrap();
            let shared = counts[file.as_slice()] > 1;
            if shared || group.len() + file.len() > SMALL {
                flush(&mut group, &mut self.refs)?;
            }
            group.extend(file);
            if shared {
                flush(&mut group, &mut self.refs)?;
            }
        }
        flush(&mut group, &mut self.refs)
    }

    pub fn finish(mut self, pack: &mut Builder) -> Result<i64> {
        if !self.small.is_empty() {
            self.pack_small(pack)?;
        }
        let mut digest = unjw_crypto::Sha256::new()?;
        for &id in &self.refs {
            digest.update(&pack.hashes[id as usize])?;
        }
        self.finish_hash(pack, digest.finish()?)
    }

    fn finish_hash(self, pack: &mut Builder, hash: [u8; 32]) -> Result<i64> {
        let key = i64::from_le_bytes(hash[..8].try_into().unwrap());
        if let Some(existing) = pack.table_hashes.get(&key) {
            ensure!(existing == &hash, "resource table key collision");
            return Ok(key);
        }
        pack.table_hashes.insert(key, hash);
        pack.tables.extend(key.to_le_bytes());
        put(&mut pack.tables, self.refs.len())?;
        for id in self.refs {
            pack.tables.extend(id.to_le_bytes());
        }
        Ok(key)
    }
}

fn put(out: &mut Vec<u8>, n: usize) -> Result<()> {
    out.extend(u32::try_from(n)?.to_le_bytes());
    Ok(())
}

fn checksum(data: &[u8]) -> u32 {
    zlib_rs::crc32::crc32(0, data)
}

impl Builder {
    fn data_block(&mut self, bytes: &[u8], compressed: bool) -> Result<u32> {
        if !compressed {
            return self.block(RAW, bytes, bytes);
        }
        let hash = sha256(bytes)?;
        if let Some(&id) = self.ids.get(&(RAW, hash)) {
            return Ok(id);
        }
        self.store_block(RAW, hash, bytes, bytes.len(), bytes)
    }

    fn block(&mut self, kind: u8, bytes: &[u8], plan: &[u8]) -> Result<u32> {
        ensure!(
            plan.len() <= MAX_CLASS && bytes.len() <= MAX_CLASS,
            "oversized resource record"
        );
        let hash = sha256(bytes)?;
        if let Some(&id) = self.ids.get(&(kind, hash)) {
            return Ok(id);
        }
        let mut stored = plan;
        let compressed;
        if plan.len() >= 13 && kind != PLATFORM {
            compressed = block::compress(plan);
            if compression::worthwhile(plan.len(), compressed.len()) {
                stored = &compressed;
            }
        }
        self.store_block(kind, hash, bytes, plan.len(), stored)
    }

    fn store_block(
        &mut self,
        kind: u8,
        hash: [u8; 32],
        bytes: &[u8],
        length: usize,
        stored: &[u8],
    ) -> Result<u32> {
        let id = u32::try_from(self.ids.len())?;
        self.ids.insert((kind, hash), id);
        self.hashes.push(hash);
        if self.blocks.is_empty() {
            // Patch the count in place when all deduplicated blocks are known.
            self.blocks.extend(0u32.to_le_bytes());
        }
        self.blocks
            .push(kind | if stored.len() < length { COMPRESSED } else { 0 });
        put(&mut self.blocks, bytes.len())?;
        put(&mut self.blocks, length)?;
        put(&mut self.blocks, stored.len())?;
        self.blocks.extend(checksum(bytes).to_le_bytes());
        self.blocks.extend(stored);
        Ok(id)
    }

    pub(crate) fn implementation(&mut self, bytes: &[u8]) -> Result<u32> {
        if let Some(&id) = self.ids.get(&(LINK, sha256(bytes)?)) {
            return Ok(id);
        }
        self.block(LINK, bytes, &image::encode(bytes, true)?)
    }

    pub fn link(&mut self, key: &[u8; 32], bytes: &[u8], binding: bool) -> Result<()> {
        let id = self.implementation(bytes)?;
        self.linked.push(u8::from(binding));
        self.linked.extend(key);
        self.linked.extend(id.to_le_bytes());
        Ok(())
    }

    pub fn finish(mut self) -> Result<Option<Vec<u8>>> {
        self.pack_indexes()?;
        crate::wasm::split::blocks(&self.hashes);
        if self.ids.is_empty() && self.tables.is_empty() {
            return Ok(None);
        }
        let mut data = self.blocks;
        if data.is_empty() {
            // A table for an empty resource has no physical blocks.
            put(&mut data, 0)?;
        } else {
            data[..4].copy_from_slice(&u32::try_from(self.ids.len())?.to_le_bytes());
        }
        put(&mut data, self.tables.len())?;
        data.extend(self.tables);
        data.extend(self.linked);
        Ok(Some(data))
    }
}

struct Input<'a>(&'a [u8]);
impl<'a> Input<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (bytes, rest) = self
            .0
            .split_at_checked(len)
            .context("truncated resource section")?;
        self.0 = rest;
        Ok(bytes)
    }
    fn word(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn size(&mut self) -> Result<usize> {
        Ok(self.word()? as usize)
    }
}

struct Record {
    kind: u8,
    size: usize,
    length: usize,
    crc: u32,
    data: Bytes,
    verified: bool,
}

impl Record {
    fn decode(&self) -> Result<Bytes> {
        let plan = if self.kind & COMPRESSED == 0 {
            self.data.clone()
        } else {
            Bytes::from(block::decompress(&self.data, self.length)?)
        };
        ensure!(plan.len() == self.length, "incorrect LZ4 output size");
        let bytes: Bytes = match self.kind & !COMPRESSED {
            RAW => plan,
            INDEX_DELTA => index::restore(&plan, self.size)?.into(),
            JAR_HEADERS => headers::restore(&plan, self.size)?.into(),
            DECLARATION => image::materialize(&plan, false)?.into(),
            LINK => image::materialize(&plan, true)?.into(),
            PLATFORM | PLATFORM_KEY => {
                let mut data = Input(&plan);
                let release = u16::from_le_bytes(data.take(2)?.try_into().unwrap());
                let (module, name) = if self.kind & !COMPRESSED == PLATFORM_KEY {
                    platform_entry(release, data.0.try_into()?)?
                } else {
                    std::str::from_utf8(data.0)?
                        .split_once('\0')
                        .context("invalid platform resource")?
                };
                if name == "module-info" {
                    let descriptor = system_modules(release)
                        .and_then(|m| m.descriptors.get(module))
                        .context("unknown platform module")?;
                    write_platform_module(descriptor, release)?.into()
                } else {
                    let class = crate::wasm::platform_class(release, module, name)
                        .context("unknown platform class")?;
                    write_platform_class(class, release)?.into()
                }
            }
            _ => bail!("unknown resource type"),
        };
        ensure!(
            bytes.len() == self.size && checksum(&bytes) == self.crc,
            "incompatible or damaged resource record"
        );
        Ok(bytes)
    }
}

#[derive(Default)]
pub struct Store {
    records: Arc<Mutex<Records>>,
}

/// A seekable archive can outlive the Wasmtime call that opened it. Keep only
/// its table key and a reference to the same bounded cache as classpath reads.
pub struct ResourceFile {
    records: Arc<Mutex<Records>>,
    key: i64,
    length: usize,
}

impl ResourceFile {
    pub fn length(&self) -> usize {
        self.length
    }

    pub fn read_at(&self, start: usize, target: &mut [u8]) -> Result<()> {
        let mut records = lock_unpoisoned(&self.records);
        let mut written = 0;
        records.visit(self.key, start, target.len(), |part| {
            target[written..written + part.len()].copy_from_slice(&part);
            written += part.len();
        })
    }
}

impl Store {
    pub fn register(&mut self, section: &[u8]) -> Result<()> {
        self.register_owned(Bytes::copy_from_slice(section))
    }

    /// Take ownership of a reconstructed pack so records can share its storage.
    pub fn register_owned(&mut self, section: Bytes) -> Result<()> {
        lock_unpoisoned(&self.records).register(section)
    }

    pub fn class(&self, key: &[u8; 32], binding: bool) -> Result<Option<Vec<u8>>> {
        lock_unpoisoned(&self.records).class(key, binding)
    }

    pub fn length(&self, key: i64) -> Result<usize> {
        lock_unpoisoned(&self.records).length(key)
    }

    pub fn open(&self, key: i64) -> Result<ResourceFile> {
        Ok(ResourceFile {
            records: self.records.clone(),
            key,
            length: self.length(key)?,
        })
    }

    /// Read ahead only within the record containing the requested byte. In
    /// particular, damage to the next record must not fail this read.
    pub fn window(&self, key: i64, start: usize, limit: usize) -> Result<Bytes> {
        let mut records = lock_unpoisoned(&self.records);
        let entries = records.tables.get(&key).context("unknown resource table")?;
        let i = entries.partition_point(|&(end, _)| end <= start);
        let &(end, _) = entries.get(i).context("invalid resource position")?;
        ensure!(limit > 0, "empty resource window");
        records.read(key, start, limit.min(end - start))
    }

    /// Validate the complete request before exposing any part to a mutable guest array.
    pub fn parts(&self, key: i64, start: usize, len: usize) -> Result<(Bytes, Vec<Bytes>)> {
        let mut first = None;
        let mut rest = Vec::new();
        lock_unpoisoned(&self.records).visit(key, start, len, |part| {
            if first.is_none() {
                first = Some(part);
            } else {
                rest.push(part);
            }
        })?;
        Ok((first.unwrap_or_default(), rest))
    }

    pub fn read(&self, key: i64, start: usize, len: usize) -> Result<Bytes> {
        lock_unpoisoned(&self.records).read(key, start, len)
    }
}

#[derive(Default)]
struct Records {
    blocks: Vec<Record>,
    // End offsets are exclusive. One lookup locates the first intersecting block.
    tables: HashMap<i64, Vec<(usize, usize)>>,
    classes: HashMap<(bool, [u8; 32]), usize>,
    cached: hashlink::LinkedHashMap<usize, Bytes>,
    retained: usize,
}

impl Records {
    fn register(&mut self, storage: Bytes) -> Result<()> {
        let base = self.blocks.len();
        let mut data = Input(&storage);
        for _ in 0..data.size()? {
            let kind = data.take(1)?[0];
            let size = data.size()?;
            let length = data.size()?;
            let stored = data.size()?;
            let crc = data.word()?;
            let limit = if kind & !COMPRESSED == RAW {
                BLOCK
            } else {
                MAX_CLASS
            };
            ensure!(
                kind & !COMPRESSED <= JAR_HEADERS
                    && (kind & !COMPRESSED != INDEX_DELTA
                        || (size <= BLOCK && size % 4 == 0 && length == size + 4 && stored < size))
                    && (1..=limit).contains(&size)
                    && (1..=limit).contains(&length)
                    && stored > 0
                    && if kind & COMPRESSED != 0 {
                        stored < length
                    } else {
                        stored == length
                    },
                "invalid packed resource header"
            );
            self.blocks.push(Record {
                kind,
                size,
                length,
                crc,
                data: storage.slice_ref(data.take(stored)?),
                verified: false,
            });
        }
        let n = data.size()?;
        let mut tables = Input(data.take(n)?);
        while !tables.0.is_empty() {
            let key = i64::from_le_bytes(tables.take(8)?.try_into().unwrap());
            let mut entries = Vec::new();
            let mut end = 0usize;
            for _ in 0..tables.size()? {
                let index = base + tables.size()?;
                let record = self.blocks.get(index).context("unknown resource index")?;
                end = end
                    .checked_add(record.size)
                    .context("resource size overflow")?;
                ensure!(end <= i32::MAX as usize, "oversized resource table");
                entries.push((end, index));
            }
            self.tables.entry(key).or_insert(entries);
        }
        while !data.0.is_empty() {
            let binding = data.take(1)?[0];
            let key = data.take(32)?.try_into().unwrap();
            let id = base + data.size()?;
            ensure!(
                binding <= 1
                    && self
                        .blocks
                        .get(id)
                        .is_some_and(|b| b.kind & !COMPRESSED == LINK),
                "invalid class implementation index"
            );
            self.classes.insert((binding == 1, key), id);
        }
        Ok(())
    }

    pub fn class(&self, key: &[u8; 32], binding: bool) -> Result<Option<Vec<u8>>> {
        self.classes
            .get(&(binding, *key))
            .map(|&id| Ok(self.blocks[id].decode()?.into()))
            .transpose()
    }

    pub fn length(&self, key: i64) -> Result<usize> {
        Ok(self
            .tables
            .get(&key)
            .context("unknown resource table")?
            .last()
            .map_or(0, |p| p.0))
    }

    // An ordinary read stays inside one block. Keep a shared slice alive
    // across the Wasmtime call, without allocating a temporary byte vector.
    fn read(&mut self, key: i64, start: usize, len: usize) -> Result<Bytes> {
        let mut shared = None;
        let mut result = Vec::new();
        self.visit(key, start, len, |part| {
            if part.len() == len {
                shared = Some(part);
            } else {
                if result.is_empty() {
                    result.reserve_exact(len);
                }
                result.extend_from_slice(&part);
            }
        })?;
        Ok(shared.unwrap_or_else(|| result.into()))
    }

    fn visit(
        &mut self,
        key: i64,
        mut start: usize,
        len: usize,
        mut consume: impl FnMut(Bytes),
    ) -> Result<()> {
        let entries = self.tables.get(&key).context("unknown resource table")?;
        let end = start.checked_add(len).context("resource range overflow")?;
        ensure!(
            end <= entries.last().map_or(0, |p| p.0),
            "invalid resource range"
        );
        for &(limit, id) in &entries[entries.partition_point(|&(n, _)| n <= start)..] {
            if start == end {
                break;
            }
            let record = &mut self.blocks[id];
            let part = if record.kind == RAW {
                // This is already in the backing allocation. Verify once without
                // evicting decoded blocks from the bounded cache.
                if !record.verified {
                    record.decode()?;
                    record.verified = true;
                }
                record.data.clone()
            } else if let Some(hit) = self.cached.to_back(&id) {
                hit.clone()
            } else {
                let part = record.decode()?;
                if len <= CACHE && part.len() <= CACHE {
                    while self.retained + part.len() > CACHE {
                        self.retained -= self.cached.pop_front().unwrap().1.len();
                    }
                    self.retained += part.len();
                    self.cached.insert(id, part.clone());
                }
                part
            };
            let from = start - (limit - part.len());
            let n = limit.min(end) - start;
            consume(part.slice(from..from + n));
            start += n;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_pack_keeps_original_storage_after_registration() -> Result<()> {
        let body = b"uncompressed split resource";
        let mut builder = Builder::default();
        let mut payload = Payload::default();
        payload.bytes(&mut builder, body)?;
        let key = payload.finish(&mut builder)?;
        let packed = builder.finish()?.unwrap();
        let original = packed
            .windows(body.len())
            .find(|w| *w == body)
            .unwrap()
            .as_ptr();
        let mut store = Store::default();
        store.register_owned(packed.into())?;
        let view = store.read(key, 0, body.len())?;
        assert_eq!(view.as_ptr(), original);
        drop(store);
        assert_eq!(&view[..], body);
        Ok(())
    }

    #[test]
    fn lz4_is_shared_across_views_and_reads_cross_block_ranges() -> Result<()> {
        let body = b"hello, unjw\n".repeat(40000);
        let mut builder = Builder::default();
        let mut a = Payload::default();
        let mut b = Payload::default();
        a.bytes(&mut builder, &body)?;
        b.bytes(&mut builder, b"header")?;
        b.bytes(&mut builder, &body)?;
        let left = a.finish(&mut builder)?;
        let table_size = builder.tables.len();
        let mut duplicate = Payload::default();
        duplicate.bytes(&mut builder, &body)?;
        assert_eq!(duplicate.finish(&mut builder)?, left);
        assert_eq!(builder.tables.len(), table_size);
        let right = b.finish(&mut builder)?;
        let packed = builder.finish()?.unwrap();
        assert!(packed.len() < body.len() / 10);
        let mut store = Store::default();
        store.register(&packed)?;
        assert_eq!(
            store.records.lock().unwrap().blocks.len(),
            body.len().div_ceil(BLOCK) + 1
        );
        assert_eq!(
            store.records.lock().unwrap().blocks[0].kind,
            COMPRESSED | RAW
        );
        assert_eq!(
            &*store.records.lock().unwrap().blocks[0].data,
            block::compress(&body[..BLOCK])
        );
        assert_eq!(store.records.lock().unwrap().retained, 0);
        assert_eq!(
            store.read(left, BLOCK - 7, 29)?,
            body[BLOCK - 7..BLOCK + 22]
        );
        assert_eq!(
            store.read(right, BLOCK - 1, 29)?,
            body[BLOCK - 7..BLOCK + 22]
        );
        assert_eq!(store.read(left, 0, body.len())?, body);
        assert!(store.read(left, body.len(), 0)?.is_empty());
        assert!(store.read(left, body.len(), 1).is_err());
        assert!(store.read(left, usize::MAX, 2).is_err());
        Ok(())
    }

    #[test]
    fn archive_range_reads_share_cache_without_inflating_skipped_blocks() -> Result<()> {
        let mut builder = Builder::default();
        let mut payload = Payload::default();
        for value in 0..32u8 {
            payload.bytes(&mut builder, &vec![value; BLOCK])?;
        }
        let key = payload.finish(&mut builder)?;
        let mut store = Store::default();
        store.register(&builder.finish()?.unwrap())?;
        let file = store.open(key)?;
        assert_eq!(file.length(), BLOCK * 32);
        assert_eq!(store.records.lock().unwrap().retained, 0);
        let mut buf = [0; 4];
        file.read_at(BLOCK * 31 - 2, &mut buf)?;
        assert_eq!(buf, [30, 30, 31, 31]);
        assert_eq!(store.read(key, BLOCK * 31, 2)?, [31, 31][..]);
        assert_eq!(store.records.lock().unwrap().retained, BLOCK * 2);
        assert!(file.read_at(file.length() - 1, &mut buf).is_err());
        assert!(file.read_at(usize::MAX, &mut buf).is_err());
        drop(store);
        for i in 0..32 {
            file.read_at(i * BLOCK, &mut buf)?;
            assert_eq!(buf, [i as u8; 4]);
        }
        assert_eq!(file.records.lock().unwrap().retained, CACHE);
        Ok(())
    }

    #[test]
    fn stored_zip_members_share_body_blocks_in_both_build_orders() -> Result<()> {
        use std::io::{Cursor, Write};
        use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};
        let body = [vec![1; BLOCK], vec![2; BLOCK], vec![3; 97]].concat();
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file(
            "data.bin",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )?;
        zip.write_all(&body)?;
        let bytes = zip.finish()?.into_inner();
        for archive_first in [false, true] {
            let mut pack = Builder::default();
            let mut content = Payload::default();
            if !archive_first {
                content.bytes(&mut pack, &body)?;
            }
            let jar = pack.virtual_jar(&bytes)?;
            if archive_first {
                content.bytes(&mut pack, &body)?;
            }
            let file = content.finish(&mut pack)?;
            let mut store = Store::default();
            store.register(&pack.finish()?.unwrap())?;
            let records = store.records.lock().unwrap();
            assert_eq!(records.blocks.len(), 5);
            for &(_, id) in &records.tables[&file] {
                assert!(records.tables[&jar].iter().any(|r| r.1 == id));
            }
            drop(records);
            assert_eq!(store.read(jar, 0, bytes.len())?, bytes);
            assert_eq!(store.read(file, 0, body.len())?, body);
        }
        Ok(())
    }

    #[test]
    fn small_groups_preserve_offsets_duplicates_and_empty_files() -> Result<()> {
        let mut pack = Builder::default();
        let mut payload = Payload::default();
        let mut data = Vec::new();
        for value in [1, 2, 3, 3, 4, 5, 6, 7, 8] {
            let file = vec![value; 1000];
            assert_eq!(payload.offset() as usize, data.len());
            payload.resource(&mut pack, "a.txt", &file)?;
            payload.resource(&mut pack, "empty", &[])?;
            data.extend(file);
        }
        let key = payload.finish(&mut pack)?;
        let mut store = Store::default();
        store.register(&pack.finish()?.unwrap())?;
        assert_eq!(store.records.lock().unwrap().blocks.len(), 4);
        assert_eq!(store.read(key, 0, data.len())?, data);
        let (first, rest) = store.parts(key, 1999, 2002)?;
        assert_eq!(first.as_ref(), &[2]);
        assert_eq!(rest.concat(), data[2000..4001]);
        Ok(())
    }

    #[test]
    fn raw_and_bulk_reads_do_not_displace_hot_blocks() -> Result<()> {
        let mut pack = Builder::default();
        let mut payload = Payload::default();
        payload.bytes(&mut pack, b"raw")?;
        for v in 0..18 {
            payload.bytes(&mut pack, &vec![v; BLOCK])?;
        }
        let key = payload.finish(&mut pack)?;
        let mut store = Store::default();
        store.register(&pack.finish()?.unwrap())?;
        store.read(key, 0, 4)?;
        store.parts(key, 3 + BLOCK, 17 * BLOCK)?;
        let records = store.records.lock().unwrap();
        assert!(records.blocks[0].verified);
        assert_eq!(records.retained, BLOCK);
        assert!(records.cached.contains_key(&1));
        Ok(())
    }

    #[test]
    fn platform_keys_match_legacy_names() -> Result<()> {
        for release in [8, 11, 17, 21, 25] {
            let (module, name) = crate::wasm::platform_resource_names(release)
                .find(|(_, name)| *name == "java/lang/String")
                .unwrap();
            let class = crate::wasm::platform_class(release, module, name).unwrap();
            let bytes = write_platform_class(class, release)?;
            let mut builder = Builder::default();
            let mut payload = Payload::default();
            payload.platform(&mut builder, release, module, name, &bytes)?;
            let mut plan = release.to_le_bytes().to_vec();
            plan.extend(format!("{module}\0{name}").bytes());
            payload.push(builder.block(PLATFORM, &bytes, &plan)?, bytes.len())?;
            let key = payload.finish(&mut builder)?;
            let mut store = Store::default();
            store.register(&builder.finish()?.unwrap())?;
            assert_eq!(store.read(key, 0, bytes.len() * 2)?, bytes.repeat(2));
        }
        Ok(())
    }

    #[test]
    fn damaged_metadata_or_content_does_not_reach_java() -> Result<()> {
        let mut builder = Builder::default();
        let mut payload = Payload::default();
        payload.bytes(&mut builder, b"plain")?;
        let key = payload.finish(&mut builder)?;
        let mut packed = builder.finish()?.unwrap();
        for len in 0..packed.len() {
            assert!(Store::default().register(&packed[..len]).is_err());
        }
        let first = packed.windows(5).position(|w| w == b"plain").unwrap();
        packed[first] ^= 1;
        let mut store = Store::default();
        store.register(&packed)?;
        assert!(store.read(key, 0, 5).is_err());
        assert_eq!(store.records.lock().unwrap().retained, 0);
        packed[4] = 12;
        assert!(Store::default().register(&packed).is_err());
        Ok(())
    }
}
