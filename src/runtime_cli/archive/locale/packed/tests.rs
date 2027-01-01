use super::*;
use crate::runtime_cli::archive::release_data::read_release_entry;

const BASE: &[u8] = include_bytes!("../../../../runtime_data/locale-display.bin");
const EXTRA: &[u8] = include_bytes!("../../../../runtime_data/locale-qualifiers.bin");
const ZONES: &[u8] = include_bytes!("../../../../runtime_data/locale-qualifiers-tz.bin");
const OLD_BASE: &[u8] = include_bytes!("../../../../runtime_data/locale-display.zip");
const OLD_EXTRA: &[u8] = include_bytes!("../../../../runtime_data/locale-qualifiers.zip");

#[test]
fn all_sections_parents_and_values_match_masked_sources() {
    for (i, version) in JavaVersion::ALL.into_iter().enumerate() {
        assert_eq!(version.release(), u16::from(HEADER[5 + i]));
    }
    for (packed, archive, prefix) in [
        (BASE, OLD_BASE, ""),
        (EXTRA, OLD_EXTRA, ""),
        (ZONES, OLD_EXTRA, "tz-"),
    ] {
        let index = Index::new(packed);
        for version in JavaVersion::ALL {
            let v = version.index();
            let text = read_release_entry(archive, prefix, i32::from(version.release()), v);
            let mut present = vec![false; index.tags.len()];
            let mut count = 0;
            let mut id = None;
            for row in text.lines() {
                let mut parts = row.splitn(3, '\t');
                let kind = parts.next().unwrap();
                let key = parts.next().unwrap();
                let value = parts.next().unwrap();
                if kind == "@" {
                    let i = index.tags.find(key).unwrap();
                    let parent = if value.is_empty() {
                        NO_PARENT
                    } else {
                        index.tags.find(value).unwrap() as u16
                    };
                    assert_eq!(index.parent(i, v), parent, "{version:?} {key}");
                    present[i] = true;
                    id = Some(i);
                } else {
                    let code = index.keys.find(&format!("{kind}{key}")).unwrap() as u16;
                    let block = index.block(id.unwrap()).unwrap();
                    assert_eq!(block.get(code, v), Some(value), "{version:?} {key}");
                    count += 1;
                }
            }
            let mut actual = 0;
            for (i, exists) in present.into_iter().enumerate() {
                assert_eq!(index.parent(i, v) != ABSENT, exists);
                if let Some(block) = index.block(i) {
                    actual += block.rows.iter().filter(|r| r.mask & (1 << v) != 0).count();
                }
            }
            assert_eq!(actual, count);
        }
    }
}

#[test]
fn lazy_blocks_are_shared_even_when_parents_change() {
    let index = Index::new(BASE);
    let loaded = || {
        index
            .decoded
            .iter()
            .filter(|cell| cell.get().is_some())
            .count()
    };
    let ja = ["ja", "", "", ""];
    assert_eq!(index.view(ja, 0).get(Kind::Language, "unknown-key"), None);
    assert_eq!(loaded(), 0);
    for version in JavaVersion::ALL {
        let view = index.view(ja, version.index());
        assert_eq!(view.get(Kind::Language, "ja"), Some("日本語"));
        assert_eq!(loaded(), 1);
    }
    let child = index.tags.find("kk|Cyrl|KZ|").unwrap();
    assert_eq!(index.tags.text(index.parent(child, 3) as usize), "kk|||");
    assert_eq!(
        index.tags.text(index.parent(child, 4) as usize),
        "kk|Cyrl||"
    );
    for (old, modern) in [("iw", "he"), ("in", "id"), ("ji", "yi")] {
        assert_eq!(
            index.view([old, "", "", ""], 2).id,
            index.view([modern, "", "", ""], 2).id
        );
    }
}

#[test]
fn empty_value_stops_lookup_and_missing_release_skips_row() {
    let block = Block {
        rows: vec![
            Row {
                key: 0,
                mask: 0x15,
                end: 1,
            },
            Row {
                key: 0,
                mask: 2,
                end: 1,
            },
        ]
        .into(),
        text: "x".into(),
    };
    assert_eq!(block.get(0, 0), Some("x"));
    assert_eq!(block.get(0, 1), Some(""));
    assert_eq!(block.get(0, 3), None);
    assert_eq!(block.get(0, 4), Some("x"));
}

#[cfg(feature = "compiler")]
#[test]
fn selected_blocks_preserve_parents_and_lookup() {
    let mut set = LocaleSelection::default();
    set.add("ja,kk,he").unwrap();
    for bytes in [BASE, EXTRA, ZONES] {
        let selected = selected(bytes, &set);
        let compact = Index::new(&selected);
        let full = Index::new(bytes);
        assert!(compact.tags.len() < full.tags.len());
        for id in 0..compact.tags.len() {
            let tag = compact.tags.text(id);
            let original = full.tags.find(tag).unwrap();
            assert_eq!(compact.blocks.get(id), full.blocks.get(original));
            for v in 0..VERSIONS {
                let p = full.parent(original, v);
                let expected = if p >= NO_PARENT {
                    p
                } else {
                    compact
                        .tags
                        .find(full.tags.text(p as usize))
                        .map_or(NO_PARENT, |i| i as u16)
                };
                assert_eq!(compact.parent(id, v), expected);
            }
        }
        for v in 0..VERSIONS {
            for locale in [
                ["ja", "", "JP", ""],
                ["kk", "Cyrl", "KZ", ""],
                ["iw", "", "IL", ""],
            ] {
                for (kind, key) in [
                    (Kind::Language, "ja"),
                    (Kind::Script, "Hant"),
                    (Kind::Qualifier, "tz-usnyc"),
                ] {
                    assert_eq!(
                        compact.view(locale, v).get(kind, key),
                        full.view(locale, v).get(kind, key)
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "manual comparison with the original per-release loader"]
fn measure_display_names() {
    use std::{hint::black_box, time::Instant};
    let ja = ["ja", "", "", ""];
    let version = JavaVersion::Java25;
    let v = version.index();
    let start = Instant::now();
    let old = names::Names::new(read_release_entry(OLD_BASE, "", 25, v).leak());
    let expected = old.get(ja, Kind::Language, "ja");
    let old_first = start.elapsed();
    let start = Instant::now();
    let index = Index::new(BASE);
    let value = index.view(ja, v).get(Kind::Language, "ja");
    let first = start.elapsed();
    assert_eq!(value, expected);
    let tags: Vec<_> = (0..index.tags.len())
        .filter(|&i| index.parent(i, v) != ABSENT)
        .map(|i| {
            let mut parts = index.tags.text(i).splitn(4, '|');
            std::array::from_fn(|_| parts.next().unwrap())
        })
        .collect();
    fn measure<'a>(tags: &[[&str; 4]], get: impl Fn([&str; 4]) -> Option<&'a str>) {
        let start = Instant::now();
        for _ in 0..10_000 {
            black_box(get(black_box(["ja", "", "", ""])));
        }
        let repeat = start.elapsed();
        let start = Instant::now();
        for &tag in tags {
            black_box(get(tag));
        }
        println!(
            "10k {repeat:?}, {} locales {:?}",
            tags.len(),
            start.elapsed()
        );
    }
    println!("first ja: TSV {old_first:?}, indexed {first:?}");
    measure(&tags, |tag| old.get(tag, Kind::Language, "ja"));
    measure(&tags, |tag| index.view(tag, v).get(Kind::Language, "ja"));
}
