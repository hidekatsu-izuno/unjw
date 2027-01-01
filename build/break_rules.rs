//! Convert OpenJDK BIdata to shared forward and reverse state machines and category indexes.

use super::{ByteIndex, RELEASES};
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::PathBuf,
};

#[derive(PartialEq)]
struct Machine {
    states: Vec<u8>,
    reverse: Vec<u8>,
    accepting: Vec<u8>,
    lookahead: Vec<u8>,
    dictionary: Vec<u8>,
}

fn take<'a>(input: &mut &'a [u8], count: usize) -> &'a [u8] {
    let (part, rest) = input.split_at(count);
    *input = rest;
    part
}

fn decode(bytes: &[u8], index: &mut ByteIndex) -> (Machine, Vec<u16>, i64) {
    assert_eq!(&bytes[..8], b"BIdata\0\x01");
    let sizes = bytes[12..40].as_chunks::<4>().0;
    let count = |i: usize| u32::from_be_bytes(sizes[i]) as usize;
    let checksum = i64::from_be_bytes(bytes[40..48].try_into().unwrap());
    let mut rest = &bytes[48..];
    let states = take(&mut rest, count(0) * 2)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&v| u8::try_from(u16::from_be_bytes(v)).expect("break state exceeds 8 bits"))
        .collect();
    let reverse = take(&mut rest, count(1) * 2)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&v| u8::try_from(u16::from_be_bytes(v)).expect("reverse state exceeds 8 bits"))
        .collect();
    let accepting = take(&mut rest, count(2)).to_vec();
    let lookahead = take(&mut rest, count(3)).to_vec();
    let offsets = take(&mut rest, 512 * 2).as_chunks::<2>().0;
    let bmp = take(&mut rest, count(4));
    let ranges = take(&mut rest, count(5) * 4).as_chunks::<4>().0;
    assert_eq!(rest.len(), count(6));
    let machine = Machine {
        states,
        reverse,
        accepting,
        lookahead,
        dictionary: rest.to_vec(),
    };

    let mut root = Vec::new();
    let mut group = [0; 4096];
    for page in offsets.chunks_exact(32) {
        for (block, &offset) in group.chunks_exact_mut(128).zip(page) {
            let start = u16::from_be_bytes(offset) as usize;
            block.copy_from_slice(&bmp[start..start + 128]);
        }
        root.push(index.intern(&group));
    }
    // The final supplementary record is an exclusive sentinel.
    let mut cursor = 0x10000;
    for pair in ranges.windows(2) {
        assert_eq!(cursor, (u32::from_be_bytes(pair[0]) >> 8) as usize);
        let end = (u32::from_be_bytes(pair[1]) >> 8) as usize;
        // Repeated starts mean the last entry wins, as with partition_point.
        assert!(cursor <= end && end <= 0x110000);
        while cursor < end {
            let offset = cursor % group.len();
            let n = (end - cursor).min(group.len() - offset);
            group[offset..offset + n].fill(pair[0][3]);
            cursor += n;
            if cursor % group.len() == 0 {
                root.push(index.intern(&group));
            }
        }
    }
    assert_eq!(cursor, 0x110000);
    (machine, root, checksum)
}

pub(super) fn generate() {
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("break_rules.rs");
    let mut out = BufWriter::new(fs::File::create(path).unwrap());
    let mut index = ByteIndex::new();
    let mut machines = Vec::new();
    writeln!(out, "fn load_rules(version: usize, kind: i32, thai: bool) -> Rules {{ match (version,kind,thai) {{").unwrap();
    for (kind, thai, stem) in [
        ("CHARACTER", "_", "break-iterator/character"),
        ("WORD", "false", "word-break"),
        ("WORD", "true", "word-break-th"),
        ("LINE", "false", "break-iterator/line"),
        ("LINE", "true", "break-iterator/line-th"),
        ("SENTENCE", "_", "break-iterator/sentence"),
    ] {
        for (version, release) in RELEASES.into_iter().enumerate() {
            if kind == "CHARACTER" && release >= 21 {
                continue;
            }
            let path = format!("src/runtime_data/{stem}-{release}.bin");
            println!("cargo:rerun-if-changed={}", std::path::absolute(&path).unwrap().display());
            let (machine, root, checksum) =
                decode(&fs::read(path).expect("break rules"), &mut index);
            let id = machines
                .iter()
                .position(|existing| *existing == machine)
                .unwrap_or_else(|| {
                    machines.push(machine);
                    machines.len() - 1
                });
            writeln!(out, "({version}, abi::{kind}, {thai}) => Rules {{ machine: &MACHINES[{id}], root: &{root:?}, checksum: {checksum} }},").unwrap();
        }
    }
    writeln!(out, "_ => unreachable!(\"invalid break rules\"), }} }}").unwrap();
    writeln!(out, "static MACHINES: &[Machine] = &[").unwrap();
    for Machine {
        states,
        reverse,
        accepting,
        lookahead,
        dictionary,
    } in machines
    {
        let categories = states.len() / accepting.len();
        writeln!(out, "Machine {{ states: &{states:?}, reverse: &{reverse:?}, accepting: &{accepting:?}, lookahead: &{lookahead:?}, dictionary_categories: &{dictionary:?}, categories: {categories} }},").unwrap();
    }
    writeln!(out, "];").unwrap();
    index.write(&mut out);
    out.flush().unwrap();
}
