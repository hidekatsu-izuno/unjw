//! ZipArchive indexes by raw name, whereas ZipFile enumerates physical records.
use super::{BufReader, Source, ZipArchive};
use std::io::{Read, Seek, SeekFrom};
use unjw::java::binary_archive::BootMemberOrder;
use zip::{
    ZipReadOptions,
    read::{OwnedZipFileEntry, ZipFile, ZipFileEntry},
    result::{ZipError, ZipResult},
    unstable::{format::blocks::ZipCentralEntryBlock, read::ZipIterable},
};

type Reader = BufReader<Source>;

pub(super) struct Directory {
    pub(super) mount_options: i32,
    pub(super) edits: Option<Box<super::edit::Changes>>,
    pub(super) archive: ZipArchive<Reader>,
    pub(super) view: Option<Box<super::release::View>>,
    duplicates: Option<Box<PhysicalEntries>>,
}

struct PhysicalEntries {
    records: Vec<OwnedZipFileEntry>,
    // Translate the unique name index to the selected directory record.
    selected: Vec<usize>,
    reader: Reader,
    boot_nested: bool,
    recent: Option<usize>,
}

impl Directory {
    pub(super) fn new(source: Source, boot_nested: bool) -> ZipResult<Self> {
        let archive = ZipArchive::new(BufReader::new(source.clone()))?;
        let duplicates = if archive.has_duplicate_names() {
            let mut iter =
                ZipIterable::try_new(BufReader::new(source.clone()), Default::default())?;
            let mut records: Vec<OwnedZipFileEntry> = Vec::new();
            let mut selected = vec![0; archive.len()];
            let mut order = BootMemberOrder::default();
            for entry in iter.files()? {
                let entry = entry?;
                let slot = archive
                    .index_for_name_raw(entry.name_raw())
                    .ok_or(ZipError::FileNotFound)?;
                if boot_nested {
                    order.push(&entry.name()?);
                }
                selected[slot] = records.len();
                records.push(entry.into());
            }
            // Reverse assignment leaves the first match for each raw name.
            for index in order.positions().rev() {
                let slot = archive
                    .index_for_name_raw(records[index].name_raw())
                    .ok_or(ZipError::FileNotFound)?;
                selected[slot] = index;
            }
            Some(Box::new(PhysicalEntries {
                records,
                selected,
                reader: BufReader::new(source.clone()),
                boot_nested,
                recent: None,
            }))
        } else {
            None
        };
        let directory = Self {
            archive,
            duplicates,
            view: None,
            edits: None,
            mount_options: 0,
        };
        directory.check_zip64_size(source)?;
        Ok(directory)
    }

    // The decoder follows the entry count even when the ZIP64 END size
    // disagrees. Locate the footer from the last physical record, including
    // duplicate names, so the reported size cannot determine its own check.
    fn check_zip64_size(&self, mut source: Source) -> ZipResult<()> {
        let Some(last) = self.len().checked_sub(1) else {
            return Ok(());
        };
        let start = self.by_index_data(last)?.central_header_start();
        source.seek(SeekFrom::Start(start))?;
        let entry = ZipCentralEntryBlock::parse(&mut source)?;
        let variable = i64::from(entry.file_name_length)
            + i64::from(entry.extra_field_length)
            + i64::from(entry.file_comment_length);
        let end = source.seek(SeekFrom::Current(variable))?;
        let mut signature = [0; 4];
        source.read_exact(&mut signature)?;
        if &signature == b"PK\x06\x06" {
            // ZIP64 END stores the central directory size at offset 40.
            source.seek(SeekFrom::Current(36))?;
            let mut size = [0; 8];
            source.read_exact(&mut size)?;
            if self.archive.central_directory_start().checked_add(u64::from_le_bytes(size)) != Some(end) {
                return Err(ZipError::InvalidArchive("inconsistent ZIP64 directory size".into()));
            }
        }
        Ok(())
    }

    pub(super) fn len(&self) -> usize {
        self.duplicates
            .as_ref()
            .map_or_else(|| self.archive.len(), |d| d.records.len())
    }

    pub(super) fn index_for_name_raw(&self, name: &[u8]) -> Option<usize> {
        let index = self.archive.index_for_name_raw(name)?;
        Some(
            self.duplicates
                .as_ref()
                .map_or(index, |d| d.selected[index]),
        )
    }

    pub(super) fn by_index_data(&self, index: usize) -> ZipResult<ZipFileEntry<'_>> {
        match &self.duplicates {
            Some(d) => Ok(d.records.get(index).ok_or(ZipError::FileNotFound)?.as_ref()),
            None => self.archive.by_index_data(index),
        }
    }

    pub(super) fn remember(&mut self, index: usize) {
        if let Some(d) = &mut self.duplicates
            && !d.boot_nested
        {
            d.recent = Some(index);
        }
    }

    // ZipFile reuses the position of the last returned entry if its name
    // matches. A delayed stream open otherwise performs a fresh name lookup.
    pub(super) fn stream_index(&self, index: usize) -> usize {
        if let Some(d) = &self.duplicates
            && let Some(recent) = d.recent
            && let Some(selected) = d.records.get(index)
            && d.records
                .get(recent)
                .is_some_and(|entry| entry.name_raw() == selected.name_raw())
        {
            return recent;
        }
        index
    }

    pub(super) fn by_index(&mut self, index: usize) -> ZipResult<ZipFile<'_, Reader>> {
        match &mut self.duplicates {
            Some(d) => d
                .records
                .get(index)
                .ok_or(ZipError::FileNotFound)?
                .as_ref()
                .with_reader(&mut d.reader, ZipReadOptions::new()),
            None => self.archive.by_index(index),
        }
    }

    pub(super) fn for_stream(&mut self, index: usize) -> ZipResult<ZipFile<'_, Reader>> {
        if self.duplicates.is_some() {
            self.by_index(index)
        } else {
            self.archive.by_index_raw(index)
        }
    }
}
