//! Pack ConstantValue attributes without changing declaration order within a class.
use crate::{
    data_index::directory,
    index::{Pool, RELEASES},
};
use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    path::PathBuf,
};

fn mask(releases: &str) -> u8 {
    const { assert!(RELEASES.len() <= u8::BITS as usize) };
    let mut mask = 0;
    for release in releases.split(',') {
        let release = release.parse::<i32>().expect("constant release");
        let index = RELEASES
            .iter()
            .position(|&v| v == release)
            .expect("unknown constant release");
        let bit = 1 << index;
        assert_eq!(mask & bit, 0, "duplicate constant release {release}");
        mask |= bit;
    }
    mask
}

// Big-endian bytes, just like the source hex. Never convert floats through
// arithmetic or strings through Unicode scalar values.
fn value(descriptor: &str, bits: &str) -> Vec<u8> {
    match descriptor {
        "Ljava/lang/String;" => {
            assert!(bits.is_ascii() && bits.len() % 4 == 0, "invalid UTF-16 hex");
            (0..bits.len())
                .step_by(4)
                .flat_map(|i| {
                    u16::from_str_radix(&bits[i..i + 4], 16)
                        .unwrap()
                        .to_be_bytes()
                })
                .collect()
        }
        "J" | "D" => u64::from_str_radix(bits, 16)
            .unwrap()
            .to_be_bytes()
            .to_vec(),
        "F" | "Z" | "B" | "C" | "S" | "I" => u32::from_str_radix(bits, 16)
            .unwrap()
            .to_be_bytes()
            .to_vec(),
        _ => panic!("invalid constant descriptor {descriptor}"),
    }
}

pub fn generate() {
    let inputs = ["platform", "rest"].map(|kind| {
        let path = format!("src/runtime_data/{kind}-constants.tsv");
        println!("cargo:rerun-if-changed={}", std::path::absolute(&path).unwrap().display());
        fs::read_to_string(path).expect("constant declarations")
    });
    let mut classes = BTreeMap::<&str, Vec<u8>>::new();
    let mut seen = HashMap::new();
    let mut names = Pool::new();
    let mut descriptors = Pool::new();
    let mut values = Pool::new();
    for line in inputs.iter().flat_map(|input| input.lines()) {
        if line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let [class, name, descriptor, flags, bits, releases] =
            std::array::from_fn(|_| parts.next().expect("missing constant column"));
        assert!(parts.next().is_none(), "extra constant column: {line}");
        let mask = mask(releases);
        let previous = seen.entry((class, name, descriptor)).or_insert(0u8);
        assert_eq!(
            *previous & mask,
            0,
            "overlapping constant declarations: {line}"
        );
        *previous |= mask;
        let row = classes.entry(class).or_default();
        row.extend(names.intern(name).to_le_bytes());
        row.push(u8::try_from(descriptors.intern(descriptor)).unwrap());
        row.extend(u16::from_str_radix(flags, 16).unwrap().to_le_bytes());
        row.extend(values.intern(value(descriptor, bits)).to_le_bytes());
        row.push(mask);
    }
    let bytes = directory(
        [
            directory(classes.keys().copied()),
            directory(names.values.into_iter()),
            directory(descriptors.values.into_iter()),
            directory(values.values.into_iter()),
            directory(classes.into_values()),
        ]
        .into_iter(),
    );
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("constants.bin");
    fs::write(path, bytes).unwrap();
}
