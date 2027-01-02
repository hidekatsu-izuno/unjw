//! A ZIP is an API view. Its class entries are generated from records, just
//! like the same files opened through ClassLoader and ServletContext.
use anyhow::{Context, Result, ensure};
use std::borrow::Cow;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use tempfile::{SpooledData, SpooledTempFile, spooled_tempfile};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{Builder, Payload};
use crate::java::{binary_archive::BundleFilter, bound_declaration_stub};
use zip::unstable::read::ZipIterable;

struct Rewrite<'a> {
    remaining: u64,
    bundles: &'a BundleFilter,
}

const SPOOL_LIMIT: usize = 4 * 1024 * 1024;
const MAX_DEPTH: usize = 16;
const MAX_EXPANDED: u64 = i32::MAX as u64;

pub(crate) fn is_archive(name: &str, bytes: &[u8]) -> bool {
    // Some executable JARs have a launcher prefix. Conversely a resource
    // with a .jar suffix or a PK prefix can be ordinary application data.
    (bytes.starts_with(b"PK\x03\x04") || nested(name))
        && ZipArchive::new(Cursor::new(bytes)).is_ok()
}

pub(crate) fn nested(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ["jar", "war", "zip"]
            .iter()
            .any(|s| ext.eq_ignore_ascii_case(s))
    }) || name.starts_with("BOOT-INF/lib/")
        || name.starts_with("WEB-INF/lib/")
        || name.starts_with("WEB-INF/lib-provided/")
}

fn jar_path(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ext.eq_ignore_ascii_case("jar") || ext.eq_ignore_ascii_case("war")
    })
}

fn signed<R: Read + std::io::Seek>(zip: &ZipArchive<R>) -> bool {
    zip.file_names().flatten().any(|path| signature(&path))
}

fn signature(path: &str) -> bool {
    path.to_ascii_uppercase()
        .strip_prefix("META-INF/")
        .is_some_and(|n| n.ends_with(".SF") || n.starts_with("SIG-"))
}

// Callers that need contiguous bytes can reuse the input allocation after
// the last read, even when the rewritten ZIP is larger than the spool limit.
pub(crate) fn virtualize(name: &str, mut bytes: Vec<u8>, bundles: &BundleFilter) -> Result<Vec<u8>> {
    let zip = ZipArchive::new(Cursor::new(&bytes))?;
    let mut budget = Rewrite { remaining: MAX_EXPANDED, bundles };
    let Some(result) = rewrite(zip, false, jar_path(name), 0, &mut budget)? else {
        return Ok(bytes);
    };
    match result.into_inner() {
        SpooledData::InMemory(data) => Ok(data.into_inner()),
        SpooledData::OnDisk(mut file) => {
            file.rewind()?;
            bytes.clear();
            file.read_to_end(&mut bytes)?;
            Ok(bytes)
        }
    }
}

// STORED class spans become declaration records. Only private signed
// JarFile views need the original class bytes for signature verification.
// None preserves the exact input ZIP if no member needs virtualization.
fn rewrite<R: Read + Seek>(
    mut zip: ZipArchive<R>,
    internal: bool,
    jar: bool,
    depth: usize,
    budget: &mut Rewrite<'_>,
) -> Result<Option<SpooledTempFile>> {
    ensure!(depth <= MAX_DEPTH, "nested resource archive too deep");
    if (!jar || zip.has_duplicate_names()) && !zip
        .file_names()
        .flatten()
        .any(|p| p.ends_with(".class") || nested(&p) || budget.bundles.excludes(&p))
    {
        return Ok(None);
    }
    let out = spooled_tempfile(SPOOL_LIMIT);
    let result = if zip.has_duplicate_names() {
        let comment = zip.comment().to_vec();
        let preserve = internal && signed(&zip);
        rewrite_physical(zip.into_inner(), &comment, preserve, depth, budget, out)?
    } else {
        rewrite_zip(&mut zip, internal, depth, budget, out)?
    };
    Ok(Some(result))
}

// The root view is consumed immediately. Large deployments need seekable
// scratch space for ZIP header updates, but no contiguous output buffer.
fn virtualize_root<R: Read + Seek>(root: &mut Option<ZipArchive<R>>, bundles: &BundleFilter) -> Result<SpooledTempFile> {
    let mut budget = Rewrite { remaining: MAX_EXPANDED, bundles };
    let out = spooled_tempfile(SPOOL_LIMIT);
    let zip = root.as_mut().expect("root archive");
    if zip.has_duplicate_names() {
        let comment = zip.comment().to_vec();
        let preserve = signed(zip);
        return crate::java::binary_archive::with_archive_reader(root, |input| {
            rewrite_physical(input, &comment, preserve, 0, &mut budget, out)
        });
    }
    rewrite_zip(zip, true, 0, &mut budget, out)
}

fn rewrite_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    internal: bool,
    depth: usize,
    budget: &mut Rewrite<'_>,
    out: SpooledTempFile,
) -> Result<SpooledTempFile> {
    let signed_internal = internal && signed(zip);
    let mut output = ZipWriter::new(out);
    output.set_raw_comment(zip.comment().into())?;
    for index in 0..zip.len() {
        let file = zip.by_index(index)?;
        if budget.bundles.active() && budget.bundles.excludes(&file.name()?) {
            continue;
        }
        rewrite_entry(
            file,
            &mut output,
            signed_internal,
            depth,
            budget,
        )?;
    }
    Ok(output.finish()?)
}

fn rewrite_entry<R: Read>(
    mut item: zip::read::ZipFile<'_, R>,
    output: &mut ZipWriter<SpooledTempFile>,
    signed_internal: bool,
    depth: usize,
    budget: &mut Rewrite<'_>,
) -> Result<()> {
    let name = item.name()?.into_owned();
    // The seekable ZIP here only defines the API view. Give each member
    // a contiguous logical range so its payload can share the classpath
    // blocks instead of retaining a second, DEFLATE-compressed copy.
    let ordinary = !name.ends_with(".class") && !nested(&name);
    if item.is_dir() || (ordinary && item.compression() == CompressionMethod::Stored) {
        output.raw_copy_file(item)?;
        return Ok(());
    }
    let mut options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    if let Some(time) = item.last_modified() {
        options = options.last_modified_time(time);
    }
    if let Some(mode) = item.unix_mode() {
        options = options.unix_permissions(mode);
    }
    ensure!(item.size() <= budget.remaining, "oversized nested entry {name}");
    output.start_file(&name, options)?;
    let mut reader = (&mut item).take(budget.remaining + 1);
    if ordinary {
        let size = std::io::copy(&mut reader, output)?;
        budget.remaining = budget.remaining.checked_sub(size).context("nested resource size limit")?;
    } else if name.ends_with(".class") {
        let mut body = Vec::new();
        reader.read_to_end(&mut body)?;
        budget.remaining = budget.remaining
            .checked_sub(body.len() as u64)
            .context("nested resource size limit")?;
        if !signed_internal {
            body = bound_declaration_stub(&body).with_context(|| format!("virtualizing {name}"))?;
        }
        output.write_all(&body)?;
    } else {
        // The inflated member needs random access for its central directory.
        // Bound both sides independently, including recursively nested ZIPs.
        let mut source = spooled_tempfile(SPOOL_LIMIT);
        let size = std::io::copy(&mut reader, &mut source)?;
        budget.remaining = budget.remaining
            .checked_sub(size)
            .context("nested resource size limit")?;
        let rewritten = match ZipArchive::new(&mut source) {
            Ok(zip) => rewrite(zip, false, jar_path(&name), depth + 1, budget)?,
            // A .jar suffix alone does not make application data a ZIP.
            Err(zip::result::ZipError::Io(error))
                if error.kind() != std::io::ErrorKind::UnexpectedEof =>
            {
                return Err(error.into());
            }
            Err(_) => None,
        };
        let mut body = rewritten.unwrap_or(source);
        body.rewind()?;
        std::io::copy(&mut body, output)?;
    }
    Ok(())
}

// ZipWriter requires unique names. Emit one member at a time at its final
// offset and collect its central record in physical order. Only archives
// containing duplicates need this path.
fn rewrite_physical<R: Read + Seek>(
    input: R,
    comment: &[u8],
    signed_internal: bool,
    depth: usize,
    budget: &mut Rewrite<'_>,
    out: SpooledTempFile,
) -> Result<SpooledTempFile> {
    use zip::unstable::format::blocks::{
        Zip32CentralDirectoryEnd, Zip64CentralDirectoryEndLocator,
    };
    let mut zip = ZipIterable::try_new(input, Default::default())?;
    let mut count = zip.len() as u64;
    let files = zip.files()?;
    let mut out = out;
    let mut directory = Vec::new();
    while let Some(entry) = files.next() {
        // ZipIterable seeks to the next central record after each body read.
        let file = entry?.with_reader(files.reader_mut(), zip::ZipReadOptions::new())?;
        if budget.bundles.active() && budget.bundles.excludes(&file.name()?) {
            count -= 1;
            continue;
        }
        let mut writer = ZipWriter::new(out);
        rewrite_entry(file, &mut writer, signed_internal, depth, budget)?;
        let archive = writer.finish_into_readable()?;
        let start = archive.central_directory_start();
        out = archive.into_inner();
        out.seek(SeekFrom::Start(start))?;
        let mut fixed = [0; 46];
        out.read_exact(&mut fixed)?;
        let extra = fixed[28..34]
            .chunks_exact(2)
            .map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
            .sum::<usize>();
        directory.extend_from_slice(&fixed);
        let at = directory.len();
        directory.resize(at + extra, 0);
        out.read_exact(&mut directory[at..])?;
        out.set_len(start)?;
        out.seek(SeekFrom::Start(start))?;
    }
    let start = out.stream_position()?;
    let size = directory.len() as u64;
    out.write_all(&directory)?;
    if count >= u16::MAX as u64 || start >= u32::MAX as u64 || size >= u32::MAX as u64 {
        let offset = out.stream_position()?;
        out.write_all(b"PK\x06\x06")?;
        out.write_all(&44u64.to_le_bytes())?;
        out.write_all(&[45, 0, 45, 0])?;
        for value in [0, count, count, size, start] {
            out.write_all(&value.to_le_bytes())?;
        }
        Zip64CentralDirectoryEndLocator {
            disk_with_central_directory: 0,
            end_of_central_directory_offset: offset,
            number_of_disks: 1,
        }
        .write(&mut out)?;
    }
    let short = u16::try_from(count).unwrap_or(u16::MAX);
    Zip32CentralDirectoryEnd {
        disk_number: 0,
        disk_with_central_directory: 0,
        number_of_files_on_this_disk: short,
        number_of_files: short,
        central_directory_size: u32::try_from(size).unwrap_or(u32::MAX),
        central_directory_offset: u32::try_from(start).unwrap_or(u32::MAX),
        zip_file_comment: comment.into(),
    }
    .write(&mut out)?;
    Ok(out)
}

impl Builder {
    pub(crate) fn root_jar<R: Read + Seek>(
        &mut self,
        root: &mut Option<ZipArchive<R>>,
        bundles: &BundleFilter,
    ) -> Result<i64> {
        self.spooled_jar(virtualize_root(root, bundles)?)
    }

    fn spooled_jar(&mut self, archive: SpooledTempFile) -> Result<i64> {
        let mut payload = Payload::default();
        match archive.into_inner() {
            SpooledData::InMemory(data) => payload.archive(self, data.get_ref(), true, 0)?,
            SpooledData::OnDisk(file) => {
                let len = file.metadata()?.len();
                payload.archive_reader(
                    self,
                    FileView {
                        file: &file,
                        base: 0,
                        len,
                        pos: 0,
                    },
                    true,
                    0,
                )?;
            }
        }
        payload.finish(self)
    }

    // Only immutable dependency inputs share this cache. The root archive
    // and directory views have already been virtualized by their readers.
    pub(crate) fn dependency_jar(&mut self, bytes: &[u8], bundles: &BundleFilter) -> Result<i64> {
        let digest = unjw_crypto::sha256(bytes)?;
        if let Some(&key) = self.jar_keys.get(&digest) {
            return Ok(key);
        }
        let start = self.hashes.len();
        let zip = ZipArchive::new(Cursor::new(bytes))?;
        let mut budget = Rewrite { remaining: MAX_EXPANDED, bundles };
        let key = match rewrite(zip, true, true, 0, &mut budget)? {
            Some(archive) => self.spooled_jar(archive)?,
            None => self.virtual_jar(bytes)?,
        };
        crate::wasm::split::mark(
            crate::wasm::split::resource_owner("", bytes)?,
            &self.hashes[start..],
        );
        self.jar_keys.insert(digest, key);
        Ok(key)
    }

    pub(crate) fn virtual_jar(&mut self, bytes: &[u8]) -> Result<i64> {
        let mut payload = Payload::default();
        payload.archive(self, bytes, true, 0)?;
        payload.finish(self)
    }
}

// Subarchives have their own ZIP-relative offsets. Limit each reader to
// its member so the ZIP parser cannot see the enclosing central directory.
trait ArchiveReader: Read + Seek + Sized {
    fn range(&self, start: usize, end: usize) -> Result<Cow<'_, [u8]>>;
    fn window(&self, start: usize, end: usize) -> Self;
}

impl ArchiveReader for Cursor<&[u8]> {
    fn range(&self, start: usize, end: usize) -> Result<Cow<'_, [u8]>> {
        Ok(Cow::Borrowed(&self.get_ref()[start..end]))
    }
    fn window(&self, start: usize, end: usize) -> Self {
        Cursor::new(&self.get_ref()[start..end])
    }
}

struct FileView<'a> {
    file: &'a std::fs::File,
    base: u64,
    len: u64,
    pos: u64,
}

impl Seek for FileView<'_> {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        self.pos = match from {
            SeekFrom::Start(pos) => Some(pos),
            SeekFrom::Current(delta) => self.pos.checked_add_signed(delta),
            SeekFrom::End(delta) => self.len.checked_add_signed(delta),
        }
        .ok_or(std::io::ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}

impl Read for FileView<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let count = self.len.saturating_sub(self.pos).min(buf.len() as u64) as usize;
        if count == 0 {
            return Ok(0);
        }
        // Parent and child share the file cursor, not their logical positions.
        self.file.seek(SeekFrom::Start(self.base + self.pos))?;
        let n = self.file.read(&mut buf[..count])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl ArchiveReader for FileView<'_> {
    fn range(&self, start: usize, end: usize) -> Result<Cow<'_, [u8]>> {
        let mut data = vec![0; end - start];
        self.window(start, end).read_exact(&mut data)?;
        Ok(Cow::Owned(data))
    }
    fn window(&self, start: usize, end: usize) -> Self {
        Self {
            file: self.file,
            base: self.base + start as u64,
            len: (end - start) as u64,
            pos: 0,
        }
    }
}

impl Payload {
    // ClassLoader sees declarations even for signed libraries. The private
    // JarFile view is packed separately to retain the bytes used by verification.
    pub(crate) fn library_resource(
        &mut self,
        pack: &mut Builder,
        address: &str,
        bytes: &[u8],
    ) -> Result<()> {
        let mut budget = Rewrite { remaining: MAX_EXPANDED, bundles: &BundleFilter::default() };
        let zip = ZipArchive::new(Cursor::new(bytes))?;
        let Some(archive) = rewrite(zip, false, true, 0, &mut budget)? else {
            return self.resource(pack, address, bytes);
        };
        match archive.into_inner() {
            SpooledData::InMemory(data) => self.resource(pack, address, data.get_ref()),
            SpooledData::OnDisk(file) => {
                let len = file.metadata()?.len();
                let view = FileView {
                    file: &file,
                    base: 0,
                    len,
                    pos: 0,
                };
                let owner = crate::wasm::split::archive_owner(
                    address,
                    view.window(0, usize::try_from(len)?),
                )?;
                let first = pack.hashes.len();
                self.archive_reader(pack, view, false, 0)?;
                crate::wasm::split::mark(owner, &pack.hashes[first..]);
                Ok(())
            }
        }
    }

    pub(crate) fn archive(
        &mut self,
        pack: &mut Builder,
        bytes: &[u8],
        internal: bool,
        depth: usize,
    ) -> Result<()> {
        self.archive_reader(pack, Cursor::new(bytes), internal, depth)
    }

    fn archive_reader(
        &mut self,
        pack: &mut Builder,
        mut input: impl ArchiveReader,
        internal: bool,
        depth: usize,
    ) -> Result<()> {
        ensure!(depth <= MAX_DEPTH, "nested resource archive too deep");
        let len = usize::try_from(input.seek(SeekFrom::End(0))?)?;
        ensure!(len <= MAX_EXPANDED as usize, "oversized virtual ZIP");
        let mut preserve = false;
        let mut spans = Vec::new();
        // Physical iteration retains duplicate names, including shadowed classes.
        let mut zip = ZipIterable::try_new(&mut input, Default::default())?;
        let files = zip.files()?;
        while let Some(entry) = files.next() {
            let f = entry?.with_reader(files.reader_mut(), zip::ZipReadOptions::new())?;
            let name = f.name()?;
            preserve |= internal && signature(&name);
            if f.size() == 0 {
                continue;
            }
            let class = name.ends_with(".class");
            if f.compression() != CompressionMethod::Stored {
                ensure!(!class, "unprocessed class in nested archive");
                continue;
            }
            let nested_name = nested(&name).then(|| name.into_owned());
            let start = usize::try_from(f.data_start().context("missing ZIP data offset")?)?;
            let end = start
                .checked_add(usize::try_from(f.size())?)
                .context("oversized ZIP member")?;
            spans.push((start, end, class, nested_name));
        }
        drop(zip);
        spans.sort_unstable();
        let mut pos = 0;
        for (start, end, class, nested_name) in spans {
            ensure!(start >= pos && end <= len, "invalid ZIP member bounds");
            if !class
                && let Some(name) = nested_name
                && end - start >= 4
                && input.range(start, start + 4)?.as_ref() == b"PK\x03\x04"
                && ZipArchive::new(input.window(start, end)).is_ok()
            {
                self.archive_headers(pack, &input, pos, start)?;
                let owner = crate::wasm::split::archive_owner(&name, input.window(start, end))?;
                let first = pack.hashes.len();
                self.archive_reader(pack, input.window(start, end), false, depth + 1)?;
                crate::wasm::split::mark(owner, &pack.hashes[first..]);
                pos = end;
                continue;
            }
            self.archive_headers(pack, &input, pos, start)?;
            if class && end - start > 8 {
                let value = input.range(start, end)?;
                if preserve {
                    self.push(pack.implementation(&value)?, value.len())?;
                } else {
                    self.resource(pack, "entry.class", &value)?;
                }
            } else {
                // One independent block grid per virtual jar!/path, even
                // when this archive is visited before the classpath index.
                self.archive_bytes(pack, &input, start, end)?;
            }
            pos = end;
        }
        self.archive_headers(pack, &input, pos, len)
    }

    fn archive_headers(
        &mut self,
        pack: &mut Builder,
        input: &impl ArchiveReader,
        start: usize,
        end: usize,
    ) -> Result<()> {
        if start < end && end - start <= super::MAX_CLASS {
            let bytes = input.range(start, end)?;
            if let Some(plan) = super::headers::encode(&bytes)
                && plan.len() <= super::MAX_CLASS
            {
                let id = pack.block(super::JAR_HEADERS, &bytes, &plan)?;
                return self.push(id, bytes.len());
            }
        }
        self.archive_bytes(pack, input, start, end)
    }

    fn archive_bytes(
        &mut self,
        pack: &mut Builder,
        input: &impl ArchiveReader,
        mut start: usize,
        end: usize,
    ) -> Result<()> {
        let compressed = super::compressed_media(&input.range(start, end.min(start + 12))?);
        while start < end {
            let next = (start + super::BLOCK).min(end);
            let bytes = input.range(start, next)?;
            self.push(pack.data_block(&bytes, compressed)?, bytes.len())?;
            start = next;
        }
        Ok(())
    }
}
