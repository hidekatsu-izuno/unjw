//! Read-only weights and locale defaults extracted from the matching OpenJDK.

use std::{
    collections::BTreeMap,
    io::{BufReader, Cursor, Read},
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
        self.rules.extend("&Ă<â,Â&ş=ș&Ş=Ș&ţ=ț&Ţ=Ț".encode_utf16());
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

pub struct Data {
    pub tables: Vec<Arc<Table>>,
    pub profiles: BTreeMap<String, Profile>,
}

impl Data {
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
    const ARCHIVE: &[u8] = include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/collator.zip"));
    static DATA: OnceLock<[Data; 5]> = OnceLock::new();
    let index = release.index();
    &DATA.get_or_init(|| {
        let mut zip =
            ZipArchive::new(Cursor::new(ARCHIVE)).expect("embedded OpenJDK collation archive");
        let file = zip
            .by_name("collator")
            .expect("embedded OpenJDK collation data");
        let mut input = BufReader::new(file);
        let data = read_bundle(&mut Reader(&mut input)).expect("decoding OpenJDK collation data");
        // Read through EOF so the ZIP reader also checks the entry CRC.
        std::io::copy(&mut input, &mut std::io::sink()).expect("checking OpenJDK collation data");
        data
    })[index]
}

struct Reader<'a>(&'a mut dyn Read);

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
    loop {
        let code_point = reader.int()?;
        if code_point == u32::MAX {
            break;
        }
        let weight = reader.int()?;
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
            .filter_map(|(index, (candidate, forward))| (index == 0 || forward).then_some(candidate))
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

fn read_bundle(reader: &mut Reader<'_>) -> Result<[Data; 5]> {
    let magic: [u8; 4] = reader.bytes()?;
    let [version] = reader.bytes()?;
    anyhow::ensure!(&magic == b"JCOL" && version == 1, "invalid collator bundle header");
    let mut pool: Vec<Arc<Table>> = reader.list(|reader| read_table(reader).map(Arc::new))?;
    let release_count = reader.int()?;
    anyhow::ensure!(release_count == 5, "unexpected collator release count");
    let mut slots: [Option<Data>; 5] = [const { None }; 5];
    for _ in 0..release_count {
        let release = reader.int()?;
        let slot = u16::try_from(release)
            .ok()
            .and_then(JavaVersion::release_index)
            .with_context(|| format!("unexpected collator release {release}"))?;
        let ids = reader.list(Reader::int)?;
        let profiles = read_profiles(reader)?;
        // All five releases currently share one Romanian table. Apply the
        // tailoring once, before sharing that table with the profiles.
        if let Some(ro) = profiles.get("ro___") {
            let index = *ids.get(ro.table as usize).context("invalid Romanian table index")?;
            let entry = pool.get_mut(index as usize).context("missing Romanian table")?;
            if let Some(table) = Arc::get_mut(entry) {
                table.tailor_romanian();
            }
        }
        let mut tables = Vec::with_capacity(ids.len());
        for id in ids {
            let table = pool
                .get(id as usize)
                .with_context(|| format!("invalid collator table index {id}"))?;
            tables.push(Arc::clone(table));
        }
        slots[slot] = Some(Data { tables, profiles });
    }
    Ok(slots.map(|slot| slot.expect("missing collator release data")))
}

/// Keep the table IDs used by the Java ABI stable, but store only the weights
/// reachable from a retained profile. Unused slots alias the root table.
#[cfg(feature = "compiler")]
pub fn select_profiles(
    bytes: &[u8],
    set: &crate::java::binary_archive::LocaleSelection,
) -> Result<Vec<u8>> {
    let mut input = bytes;
    anyhow::ensure!(
        Reader(&mut input).bytes::<5>()? == *b"JCOL\x01",
        "invalid collator bundle"
    );
    let mut tables = Vec::new();
    for _ in 0..Reader(&mut input).int()? {
        let start = input;
        read_table(&mut Reader(&mut input))?;
        tables.push(&start[..start.len() - input.len()]);
    }
    let mut reader = Reader(&mut input);
    let mut kept = BTreeMap::new();
    let mut releases = Vec::new();
    for _ in 0..reader.int()? {
        let release = reader.int()?;
        let ids = reader.list(Reader::int)?;
        let mut profiles = read_profiles(&mut reader)?;
        profiles.retain(|key, _| {
            let mut fields = key.splitn(4, '_');
            set.retains(std::array::from_fn(|_| fields.next().unwrap_or("")))
        });
        for p in profiles.values() {
            kept.insert(ids[p.table as usize], 0u32);
        }
        releases.push((release, ids, profiles));
    }
    let mut out = b"JCOL\x01".to_vec();
    out.extend((kept.len() as u32).to_be_bytes());
    for (new, (&old, mapped)) in kept.iter_mut().enumerate() {
        *mapped = new as u32;
        out.extend(tables[old as usize]);
    }
    out.extend((releases.len() as u32).to_be_bytes());
    for (release, ids, profiles) in releases {
        let root = kept[&ids[profiles["___"].table as usize]];
        out.extend(release.to_be_bytes());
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
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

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
            for table in &data.tables {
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
