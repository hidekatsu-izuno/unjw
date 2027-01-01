//! Build shared indexes over the versioned OpenJDK Unicode range tables.

use std::{
    env, fs,
    io::{BufWriter, Write},
    path::PathBuf,
};

#[path = "break_rules.rs"]
mod break_rules;

use crate::index::{Pool, RELEASES};

const BLOCK: usize = 16;
const PAGE: usize = 64 * BLOCK;

pub fn generate() {
    generate_graphemes();
    break_rules::generate();
    let mut properties = Pool::new();
    let mut blocks = Pool::new();
    let mut pages = Pool::new();
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("character_data.rs");
    let mut out = BufWriter::new(fs::File::create(path).unwrap());
    writeln!(
        out,
        "fn root(release: i32) -> Option<&'static [u16; {}]> {{ match release {{",
        0x110000 / PAGE
    )
    .unwrap();
    for release in RELEASES {
        let path = format!("src/runtime_data/identifier-{release}.bin");
        println!("cargo:rerun-if-changed={}", std::path::absolute(&path).unwrap().display());
        let bytes = fs::read(path).expect("OpenJDK Character data");
        let (entries, []) = bytes.as_chunks::<12>() else {
            panic!("misaligned Character data")
        };
        // Expand one page at a time. Surrogates are valid inputs to Character.
        let mut roots = Vec::new();
        let mut page = [0u16; PAGE];
        let mut cursor = 0;
        for (i, entry) in entries.iter().enumerate() {
            let [start, flags, numeric] = entry.as_chunks::<4>().0 else {
                unreachable!()
            };
            assert_eq!(cursor, u32::from_le_bytes(*start) as usize);
            let end = entries.get(i + 1).map_or(0x110000, |next| {
                u32::from_le_bytes(next[..4].try_into().unwrap()) as usize
            });
            assert!(cursor < end && end <= 0x110000);
            let id = properties.intern((u32::from_le_bytes(*flags), i32::from_le_bytes(*numeric)));
            while cursor < end {
                let offset = cursor % PAGE;
                let count = (PAGE - offset).min(end - cursor);
                page[offset..offset + count].fill(id);
                cursor += count;
                if cursor % PAGE == 0 {
                    let parts = page.as_chunks::<BLOCK>().0;
                    let ids: [u16; PAGE / BLOCK] = std::array::from_fn(|j| blocks.intern(parts[j]));
                    roots.push(pages.intern(ids));
                }
            }
        }
        assert_eq!(cursor, 0x110000);
        writeln!(out, "{release} => Some(&{roots:?}),").unwrap();
    }
    writeln!(out, "_ => None, }} }}").unwrap();
    writeln!(
        out,
        "static PAGES: [[u16; {}]; {}] = {:?};",
        PAGE / BLOCK,
        pages.values.len(),
        pages.values
    )
    .unwrap();
    writeln!(
        out,
        "static BLOCKS: [[u16; {BLOCK}]; {}] = {:?};",
        blocks.values.len(),
        blocks.values
    )
    .unwrap();
    writeln!(
        out,
        "static PROPERTIES: [(u32, i32); {}] = {:?};",
        properties.values.len(),
        properties.values
    )
    .unwrap();
    out.flush().unwrap();
}

// Grapheme flags fit in a byte. Intern 16-code-point blocks and two more
// levels of 16-way links, sharing identical subtrees across Java releases.
fn generate_graphemes() {
    let mut index = ByteIndex::new();
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("grapheme_data.rs");
    let mut out = BufWriter::new(fs::File::create(path).unwrap());
    writeln!(
        out,
        "fn grapheme_data(release: i32) -> Grapheme {{ match release {{"
    )
    .unwrap();
    for release in [11, 17, 21, 25] {
        let path = format!("src/runtime_data/break-iterator/grapheme-{release}.bin");
        println!("cargo:rerun-if-changed={}", std::path::absolute(&path).unwrap().display());
        let bytes = fs::read(path).expect("OpenJDK grapheme data");
        let types = if release == 11 { 13 } else { 15 };
        let (rules, data) = bytes.split_at(types * types);
        let (ranges, []) = data.as_chunks::<4>() else {
            panic!("misaligned grapheme data")
        };
        let mut roots = Vec::new();
        let mut group = [0u8; 4096];
        let mut cursor = 0;
        for (i, entry) in ranges.iter().enumerate() {
            assert_eq!(cursor, (u32::from_be_bytes(*entry) >> 8) as usize);
            let end = ranges
                .get(i + 1)
                .map_or(0x110000, |next| (u32::from_be_bytes(*next) >> 8) as usize);
            assert!(cursor < end && end <= 0x110000);
            while cursor < end {
                let offset = cursor % group.len();
                let count = (group.len() - offset).min(end - cursor);
                group[offset..offset + count].fill(entry[3]);
                cursor += count;
                if cursor % group.len() == 0 {
                    // JDK-8394801: Ahom vowel signs A and AA have GCB=Other
                    // in the Unicode versions used by Java 21 and later.
                    if release >= 21 && cursor == 0x12000 {
                        group[0x720..=0x721].fill(0);
                    }
                    roots.push(index.intern(&group));
                }
            }
        }
        assert_eq!(cursor, 0x110000);
        let pattern = if release == 25 {
            "_".to_owned()
        } else {
            release.to_string()
        };
        writeln!(
            out,
            "{pattern} => Grapheme {{ rules: &{rules:?}, types: {types}, root: &{roots:?} }},"
        )
        .unwrap();
    }
    writeln!(out, "}} }}").unwrap();
    index.write(&mut out);
    out.flush().unwrap();
}

// Index 4096-code-point groups in three 16-way steps.
struct ByteIndex {
    blocks: Pool<[u8; 16]>,
    pages: Pool<[u16; 16]>,
    groups: Pool<[u16; 16]>,
}

impl ByteIndex {
    fn new() -> Self {
        Self {
            blocks: Pool::new(),
            pages: Pool::new(),
            groups: Pool::new(),
        }
    }

    fn intern(&mut self, group: &[u8; 4096]) -> u16 {
        let chunks = group.as_chunks::<16>().0;
        let pages = std::array::from_fn(|p| {
            let ids = std::array::from_fn(|b| self.blocks.intern(chunks[p * 16 + b]));
            self.pages.intern(ids)
        });
        self.groups.intern(pages)
    }

    fn write(self, out: &mut impl Write) {
        let Self {
            blocks,
            pages,
            groups,
        } = self;
        writeln!(
            out,
            "static GROUPS: [[u16; 16]; {}] = {:?};",
            groups.values.len(),
            groups.values
        )
        .unwrap();
        writeln!(
            out,
            "static PAGES: [[u16; 16]; {}] = {:?};",
            pages.values.len(),
            pages.values
        )
        .unwrap();
        writeln!(
            out,
            "static BLOCKS: [[u8; 16]; {}] = {:?};",
            blocks.values.len(),
            blocks.values
        )
        .unwrap();
    }
}
