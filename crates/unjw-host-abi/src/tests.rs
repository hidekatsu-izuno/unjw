use super::{Import, MODULE};
use std::collections::BTreeMap;
use wasm_encoder::{AbstractHeapType, HeapType, ValType};

fn types(values: &[ValType]) -> String {
    assert!(values.len() <= 64);
    values
        .iter()
        .map(|ty| match ty {
            ValType::I32 => "i32".into(),
            ValType::I64 => "i64".into(),
            ValType::F32 => "f32".into(),
            ValType::F64 => "f64".into(),
            ValType::Ref(r) => {
                let HeapType::Abstract { shared: false, ty } = r.heap_type else {
                    panic!("{r:?}")
                };
                let name = match ty {
                    AbstractHeapType::Array => "array",
                    AbstractHeapType::Struct => "struct",
                    AbstractHeapType::Extern => "extern",
                    AbstractHeapType::Func => "func",
                    AbstractHeapType::Eq => "eq",
                    other => panic!("{other:?}"),
                };
                format!("{name}{}", if r.nullable { "?" } else { "" })
            }
            other => panic!("{other:?}"),
        })
        .collect::<Vec<String>>()
        .join(",")
}

#[test]
fn archive_v1() {
    let mut actual = BTreeMap::new();
    for &import in Import::ALL {
        let (params, results) = import.signature();
        for name in import.names() {
            let alias = if name == import.name() {
                String::new()
            } else {
                format!(" = {}", import.name())
            };
            let line = format!("{name} ({}) -> ({}){alias}", types(params), types(results));
            assert!(
                !name.is_empty() && actual.insert(name, line).is_none(),
                "duplicate or empty name: {name}"
            );
        }
    }
    let mut lines = include_str!("../archive-v1.txt").lines();
    assert_eq!(lines.next(), Some(MODULE));
    for line in lines {
        let (feature, entry) = line.split_once(' ').unwrap();
        let enabled = match feature {
            "core" => true,
            "swing" => cfg!(feature = "swing"),
            "remote-rmi" => cfg!(feature = "remote-rmi"),
            "native-access" => cfg!(feature = "native-access"),
            _ => panic!("{feature}"),
        };
        if enabled {
            let name = entry.split_once(' ').unwrap().0;
            assert_eq!(
                actual.remove(name).as_deref(),
                Some(entry),
                "{MODULE}::{name}"
            );
        }
    }
    assert!(actual.is_empty(), "unrecorded imports: {actual:?}");
}

#[test]
fn release_names() {
    use Import::*;
    for (import, release, expected) in [
        (ArrayListStep, 17, "array-list-step/17"),
        (CharacterLoop, 25, "character-loop/25"),
        (TextDecode, 8, "text-decode-java8"),
        (TextDecode, 11, "text-decode-legacy-utf16"),
        (TextDecode, 12, "text-decode"),
        (TextDecodeKnown, 8, "text-decode-known-legacy-utf16"),
        (ImageReaderOpen, 8, "image-reader-open-java8"),
        (ImageReaderOpen, 11, "image-reader-open"),
    ] {
        assert_eq!(import.name_for_release(release), expected);
    }
}
