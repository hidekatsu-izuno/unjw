//! Read-only weights and locale defaults extracted from the matching OpenJDK.

use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
    sync::{Arc, OnceLock},
};

mod rules;
use crate::java::JavaVersion;
use anyhow::{Context, Result};
use zip::ZipArchive;

pub(super) const UNMAPPED: u32 = u32::MAX;
pub(super) const EXPANSION: u32 = 0x7e00_0000;
pub(super) const CONTRACTION: u32 = 0x7f00_0000;

pub struct Candidate {
    pub text: Vec<u16>,
    pub weight: u32,
}

const ROMANIAN: &str = "&Ă<â,Â&ş=ș&Ş=Ș&ţ=ț&Ţ=Ț";

pub struct Table {
    pub rules: Vec<u16>,
    pub french: bool,
    pub reorder: bool,
    pub max_secondary: u16,
    pub max_tertiary: u16,
    latin1: [u32; 256],
    weights: Weights,
    pub expansions: Vec<Vec<u32>>,
    pub contractions: Vec<Vec<Candidate>>,
}

// The archive lists mapped code points in ascending order. Each nonempty
// block stores a bitmap and the start of its packed weights. The number of
// preceding set bits gives a code point's offset within that block.
struct Block {
    bits: u64,
    start: usize,
}

#[derive(Default)]
struct Weights {
    index: Vec<u16>,
    blocks: Vec<Block>,
    values: Vec<u32>,
}

impl Weights {
    fn push(&mut self, code: u32, value: u32) -> Result<()> {
        anyhow::ensure!(code <= 0x10ffff, "invalid collation code point");
        let page = code as usize / 64;
        if page >= self.index.len() {
            self.index.resize(page, 0);
            self.blocks.push(Block {
                bits: 0,
                start: self.values.len(),
            });
            // Zero denotes an absent block. Unicode has at most 17,408 blocks.
            self.index.push(self.blocks.len() as u16);
        }
        let bit = 1u64 << (code % 64);
        let block = self.blocks.last_mut().expect("nonempty weight block");
        anyhow::ensure!(
            page + 1 == self.index.len() && bit > block.bits,
            "unordered collation weights"
        );
        block.bits |= bit;
        self.values.push(value);
        Ok(())
    }

    fn offset(&self, code: u32) -> Option<usize> {
        let id = *self.index.get(code as usize / 64)?;
        let block = &self.blocks[id.checked_sub(1)? as usize];
        let bit = 1u64 << (code % 64);
        if block.bits & bit == 0 {
            return None;
        }
        let offset = (block.bits & (bit - 1)).count_ones() as usize;
        Some(block.start + offset)
    }

    fn get(&self, code: u32) -> Option<u32> {
        self.offset(code).map(|offset| self.values[offset])
    }

    fn compact(&mut self) {
        self.index.shrink_to_fit();
        self.blocks.shrink_to_fit();
        self.values.shrink_to_fit();
    }
}

impl Table {
    // JDK-8043276. Keep the other OpenJDK weights (including expansions
    // for accented letters) and insert â immediately after ă. Both forms
    // of the Romanian s and t must also work with decomposition enabled.
    fn tailor_romanian(&mut self) {
        let after = self.weight('ă' as u32) & 0xffff0000;
        let shift = |weight: &mut u32| {
            if *weight < EXPANSION && (*weight & 0xffff0000) > after {
                *weight += 1 << 16;
            }
        };
        for weight in self
            .latin1
            .iter_mut()
            .chain(&mut self.weights.values)
            .chain(self.expansions.iter_mut().flatten())
        {
            shift(weight);
        }
        for candidate in self.contractions.iter_mut().flatten() {
            shift(&mut candidate.weight);
        }
        for (ch, base, mark, weight) in [
            ('â', 'a', 0x302, after + 0x10000),
            ('Â', 'A', 0x302, after + 0x10001),
            ('ș', 's', 0x326, self.weight('ş' as u32)),
            ('Ș', 'S', 0x326, self.weight('Ş' as u32)),
            ('ț', 't', 0x326, self.weight('ţ' as u32)),
            ('Ț', 'T', 0x326, self.weight('Ţ' as u32)),
        ] {
            let point = ch as usize;
            if point < 256 {
                self.latin1[point] = weight;
            } else {
                let offset = self.weights.offset(ch as u32).expect("Romanian letter");
                self.weights.values[offset] = weight;
            }
            let group = (self.weight(base as u32) - CONTRACTION) as usize;
            self.contractions[group].push(Candidate {
                text: vec![base as u16, mark],
                weight,
            });
        }
        self.rules.extend(ROMANIAN.encode_utf16());
    }

    pub fn weight(&self, code_point: u32) -> u32 {
        self.latin1
            .get(code_point as usize)
            .copied()
            .or_else(|| self.weights.get(code_point))
            .unwrap_or(UNMAPPED)
    }
}

#[derive(Clone, Copy)]
pub struct Profile {
    pub table: i32,
    pub strength: i32,
    pub decomposition: i32,
    pub available: bool,
}

const ARCHIVE: &[u8] = include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/collator.zip"));

fn hash_unit(hash: u32, unit: u16) -> u32 {
    hash.wrapping_mul(31).wrapping_add(u32::from(unit))
}

struct SharedTable {
    archive: ZipArchive<Cursor<&'static [u8]>>,
    id: usize,
    hash: u32,
    romanian: bool,
    decoded: OnceLock<Arc<Table>>,
}

impl SharedTable {
    fn get(&self) -> &Arc<Table> {
        self.decoded.get_or_init(|| {
            let mut archive = self.archive.clone();
            let mut bytes = Vec::new();
            archive
                .by_name(&self.id.to_string())
                .expect("embedded collation table")
                .read_to_end(&mut bytes)
                .expect("checking collation table");
            let mut reader = Reader(&bytes);
            let mut table = read_table(&mut reader).expect("decoding collation table");
            assert!(reader.0.is_empty());
            if self.romanian {
                table.tailor_romanian();
            }
            Arc::new(table)
        })
    }
}

#[derive(Clone)]
pub struct Data {
    tables: Vec<Arc<SharedTable>>,
    pub profiles: BTreeMap<String, Profile>,
}

impl Data {
    pub fn table(&self, id: i32) -> Option<&Arc<Table>> {
        self.tables.get(id as usize).map(|entry| entry.get())
    }

    pub fn by_rules(&self, rules: &[u16]) -> Option<&Arc<Table>> {
        let hash = rules.iter().copied().fold(0, hash_unit);
        self.tables
            .iter()
            .filter(|entry| entry.hash == hash)
            .map(|entry| entry.get())
            .find(|table| table.rules == rules)
    }

    pub fn profile(&self, locale: &[String; 4]) -> Profile {
        let [language, script, country, variant] = locale.each_ref().map(String::as_str);
        for script in [script, ""] {
            let mut variant = variant;
            loop {
                let key = format!("{language}_{script}_{country}_{variant}");
                if let Some(profile) = self.profiles.get(&key) {
                    return *profile;
                }
                if variant.is_empty() {
                    break;
                }
                variant = variant.rsplit_once('_').map_or("", |(parent, _)| parent);
            }
            if let Some(profile) = self.profiles.get(&format!("{language}_{script}__")) {
                return *profile;
            }
        }
        self.profiles["___"]
    }
}

pub fn for_release(release: JavaVersion) -> &'static Data {
    static DATA: OnceLock<[Data; JavaVersion::ALL.len()]> = OnceLock::new();
    &DATA.get_or_init(|| read_bundle(ARCHIVE).expect("embedded OpenJDK collation data"))
        [release.index()]
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut bytes = [0; N];
        self.0.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn short(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.bytes()?))
    }

    fn int(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.bytes()?))
    }

    fn list<T>(&mut self, read: impl Fn(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        (0..self.int()?).map(|_| read(self)).collect()
    }

    fn text(&mut self) -> Result<Vec<u16>> {
        self.list(Self::short)
    }
}

fn read_table(reader: &mut Reader<'_>) -> Result<Table> {
    let rules = reader.text()?;
    let [french, reorder] = reader.bytes()?;
    let max_secondary = reader.short()?;
    let max_tertiary = reader.short()?;
    let mut latin1 = [UNMAPPED; 256];
    let mut weights = Weights::default();
    // Eight byte columns, most significant byte first for each u32.
    let count = reader.int()? as usize;
    anyhow::ensure!(count <= 0x110000, "invalid collation weight count");
    let columns = reader
        .0
        .split_off(..8 * count)
        .context("truncated collation weights")?;
    for i in 0..count {
        let word = |start: usize| {
            u32::from_be_bytes(std::array::from_fn(|j| columns[(start + j) * count + i]))
        };
        let code_point = word(0);
        let weight = word(4);
        if let Some(slot) = latin1.get_mut(code_point as usize) {
            *slot = weight;
        } else {
            weights.push(code_point, weight)?;
        }
    }
    weights.compact();
    let expansions = reader.list(|reader| reader.list(Reader::int))?;
    let contractions = reader.list(|reader| {
        let candidates = reader.list(|reader| {
            let text = reader.text()?;
            let weight = reader.int()?;
            let [forward] = reader.bytes()?;
            Ok((Candidate { text, weight }, forward != 0))
        })?;
        Ok(candidates
            .into_iter()
            .enumerate()
            .filter_map(|(index, (candidate, forward))| {
                (index == 0 || forward).then_some(candidate)
            })
            .collect())
    })?;
    Ok(Table {
        rules,
        french: french != 0,
        reorder: reorder != 0,
        max_secondary,
        max_tertiary,
        latin1,
        weights,
        expansions,
        contractions,
    })
}

fn read_profiles(reader: &mut Reader<'_>) -> Result<BTreeMap<String, Profile>> {
    let profiles = reader.list(|reader| {
        let locale = String::from_utf16(&reader.text()?).context("collator locale name")?;
        let table = reader.int()? as i32;
        let [strength, decomposition, available] = reader.bytes()?;
        Ok((
            locale,
            Profile {
                table,
                strength: i32::from(strength),
                decomposition: i32::from(decomposition),
                available: available != 0,
            },
        ))
    })?;
    Ok(profiles.into_iter().collect())
}

struct Release {
    ids: Vec<u32>,
    profiles: BTreeMap<String, Profile>,
}

struct Metadata {
    hashes: Vec<u32>,
    releases: [Release; JavaVersion::ALL.len()],
}

fn metadata(archive: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Metadata> {
    let mut bytes = Vec::new();
    archive.by_name("collator")?.read_to_end(&mut bytes)?;
    let mut reader = Reader(&bytes);
    anyhow::ensure!(
        reader.bytes::<5>()? == *b"JCOL\x02",
        "invalid collator bundle"
    );
    let hashes = reader.list(Reader::int)?;
    anyhow::ensure!(
        archive.len() == hashes.len() + 1,
        "invalid collator table count"
    );
    let mut releases = Vec::new();
    anyhow::ensure!(
        reader.int()? as usize == JavaVersion::ALL.len(),
        "unexpected collator release count"
    );
    for version in JavaVersion::ALL {
        anyhow::ensure!(
            reader.int()? == u32::from(version.release()),
            "unexpected collator release"
        );
        let ids = reader.list(Reader::int)?;
        let profiles = read_profiles(&mut reader)?;
        anyhow::ensure!(
            profiles.values().all(|p| (p.table as usize) < ids.len()),
            "invalid profile table"
        );
        anyhow::ensure!(profiles.contains_key("___"), "missing root collator");
        anyhow::ensure!(
            ids.iter().all(|&id| (id as usize) < hashes.len()),
            "invalid collator table ID"
        );
        releases.push(Release { ids, profiles });
    }
    anyhow::ensure!(reader.0.is_empty(), "trailing collator metadata");
    Ok(Metadata {
        hashes,
        releases: releases
            .try_into()
            .ok()
            .expect("one entry per Java release"),
    })
}

fn read_bundle(bytes: &'static [u8]) -> Result<[Data; JavaVersion::ALL.len()]> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let Metadata { hashes, releases } = metadata(&mut archive)?;
    let mut pool = BTreeMap::new();
    Ok(releases.map(|Release { ids, profiles }| {
        let ro = profiles.get("ro___").map(|p| ids[p.table as usize]);
        let mut tables = Vec::with_capacity(ids.len());
        for id in ids {
            let hash = hashes[id as usize];
            let romanian = Some(id) == ro;
            let entry = pool.entry((id, romanian)).or_insert_with(|| {
                Arc::new(SharedTable {
                    archive: archive.clone(),
                    id: id as usize,
                    hash: if romanian {
                        ROMANIAN.encode_utf16().fold(hash, hash_unit)
                    } else {
                        hash
                    },
                    romanian,
                    decoded: OnceLock::new(),
                })
            });
            tables.push(Arc::clone(entry));
        }
        Data { tables, profiles }
    }))
}

/// Keep the table IDs used by the Java ABI stable, but store only the weights
/// reachable from a retained profile. Unused slots alias the root table.
#[cfg(feature = "compiler")]
pub fn select_profiles(
    bytes: &[u8],
    set: &crate::java::binary_archive::LocaleSelection,
) -> Result<Vec<u8>> {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};

    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let Metadata {
        hashes,
        mut releases,
    } = metadata(&mut archive)?;
    let mut kept = BTreeMap::new();
    for Release { ids, profiles } in &mut releases {
        profiles.retain(|key, _| {
            let mut fields = key.splitn(4, '_');
            set.retains(std::array::from_fn(|_| fields.next().unwrap_or("")))
        });
        for p in profiles.values() {
            kept.insert(ids[p.table as usize], 0u32);
        }
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut out = b"JCOL\x02".to_vec();
    out.extend((kept.len() as u32).to_be_bytes());
    for (new, (&old, mapped)) in kept.iter_mut().enumerate() {
        *mapped = new as u32;
        out.extend(hashes[old as usize].to_be_bytes());
        zip.raw_copy_file_rename(archive.by_name(&old.to_string())?, new)?;
    }
    out.extend((releases.len() as u32).to_be_bytes());
    for (version, Release { ids, profiles }) in JavaVersion::ALL.into_iter().zip(releases) {
        let root = kept[&ids[profiles["___"].table as usize]];
        out.extend(u32::from(version.release()).to_be_bytes());
        out.extend((ids.len() as u32).to_be_bytes());
        for id in ids {
            out.extend(kept.get(&id).unwrap_or(&root).to_be_bytes());
        }
        out.extend((profiles.len() as u32).to_be_bytes());
        for (key, profile) in profiles {
            out.extend((key.encode_utf16().count() as u32).to_be_bytes());
            out.extend(key.encode_utf16().flat_map(u16::to_be_bytes));
            out.extend(profile.table.to_be_bytes());
            out.extend([
                profile.strength as u8,
                profile.decomposition as u8,
                profile.available as u8,
            ]);
        }
    }
    zip.start_file(
        "collator",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    zip.write_all(&out)?;
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_tables_are_shared_and_rules_are_checked() -> Result<()> {
        let releases = read_bundle(ARCHIVE)?;
        let data = &releases[0];
        let root = data.profiles["___"].table;
        assert!(data.table(-1).is_none());
        assert!(data.by_rules(&[]).is_none());
        assert!(data.tables.iter().all(|e| e.decoded.get().is_none()));
        let table = data.table(root).unwrap();
        assert!(Arc::ptr_eq(table, data.by_rules(&table.rules).unwrap()));
        // Preserve String.hashCode while changing two adjacent UTF-16 units.
        let mut collision = table.rules.clone();
        let i = collision
            .windows(2)
            .position(|p| p[0] < u16::MAX && p[1] >= 31)
            .unwrap();
        collision[i] += 1;
        collision[i + 1] -= 31;
        assert!(data.by_rules(&collision).is_none());
        assert_eq!(
            data.tables
                .iter()
                .filter(|e| e.decoded.get().is_some())
                .count(),
            1
        );
        let mut romanian = None;
        for data in &releases {
            let ro = data.table(data.profiles["ro___"].table).unwrap();
            assert!(
                ro.rules
                    .ends_with(&ROMANIAN.encode_utf16().collect::<Vec<_>>())
            );
            assert!(Arc::ptr_eq(ro, data.by_rules(&ro.rules).unwrap()));
            assert!(Arc::ptr_eq(ro, *romanian.get_or_insert(ro)));
        }
        Ok(())
    }

    #[cfg(feature = "compiler")]
    #[test]
    fn selected_profiles_keep_local_ids_and_only_reachable_tables() -> Result<()> {
        let mut set = crate::java::binary_archive::LocaleSelection::default();
        set.add("ro,ja").unwrap();
        let bytes = select_profiles(ARCHIVE, &set)?;
        let selected = read_bundle(bytes.leak())?;
        for version in JavaVersion::ALL {
            let old = for_release(version);
            let new = &selected[version.index()];
            assert_eq!(old.tables.len(), new.tables.len());
            assert!(!new.profiles.contains_key("fr___"));
            for key in ["___", "ja___", "ro___"] {
                let id = old.profiles[key].table;
                assert_eq!(new.profiles[key].table, id);
                assert_eq!(new.table(id).unwrap().rules, old.table(id).unwrap().rules);
            }
            let unused = old.profiles["fr___"].table;
            assert!(Arc::ptr_eq(
                new.table(unused).unwrap(),
                new.table(new.profiles["___"].table).unwrap()
            ));
        }
        Ok(())
    }

    #[test]
    fn sparse_weights_preserve_gaps_and_block_boundaries() -> Result<()> {
        let mut weights = Weights::default();
        for code in (256..=320).chain([322, 383, 512, 0xd800, 0x10ffff]) {
            weights.push(code, code ^ 0x1234)?;
        }
        weights.compact();
        for code in 0..=0x110000 {
            let mapped = matches!(code, 256..=320 | 322 | 383 | 512 | 0xd800 | 0x10ffff);
            assert_eq!(weights.get(code), mapped.then_some(code ^ 0x1234));
        }
        assert_eq!(weights.get(u32::MAX), None);
        Ok(())
    }

    #[test]
    fn rejects_duplicate_out_of_order_and_invalid_code_points() -> Result<()> {
        let mut weights = Weights::default();
        weights.push(400, 1)?;
        for code in [400, 399, 256, 0x110000] {
            assert!(weights.push(code, 2).is_err());
        }
        assert_eq!(weights.get(400), Some(1));
        Ok(())
    }

    #[test]
    fn embedded_tables_have_ordered_weights_for_every_release() {
        use JavaVersion::*;
        for release in [Java8, Java11, Java17, Java21, Java25] {
            let data = for_release(release);
            assert!(!data.tables.is_empty());
            for entry in &data.tables {
                let table = entry.get();
                assert_eq!(table.rules.iter().copied().fold(0, hash_unit), entry.hash);
                assert_eq!(data.by_rules(&table.rules).unwrap().rules, table.rules);
                let weights = &table.weights;
                let count: usize = weights
                    .blocks
                    .iter()
                    .map(|b| b.bits.count_ones() as usize)
                    .sum();
                assert_eq!(count, weights.values.len());
            }
        }
    }
}
