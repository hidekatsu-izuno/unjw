//! Compare every generated field against the original TSV reader.
use super::*;
use crate::java::JavaVersion;
use std::collections::HashMap;

type Table = HashMap<&'static str, Vec<Field>>;

fn read(release: u16) -> Table {
    let mut table = Table::new();
    for line in include_str!("../../../../runtime_data/platform-constants.tsv")
        .lines()
        .chain(include_str!("../../../../runtime_data/rest-constants.tsv").lines())
    {
        if line.starts_with('#') {
            continue;
        }
        let [class, name, descriptor, flags, bits, releases] =
            line.split('\t').collect::<Vec<_>>()[..]
        else {
            panic!("invalid platform constant specification");
        };
        if !releases
            .split(',')
            .any(|value| value.parse() == Ok(release))
        {
            continue;
        }
        let access = u16::from_str_radix(flags, 16).expect("platform constant access flags");
        let value = match descriptor {
            "Ljava/lang/String;" => Literal::String(
                (0..bits.len())
                    .step_by(4)
                    .map(|offset| {
                        u16::from_str_radix(&bits[offset..offset + 4], 16)
                            .expect("platform constant UTF-16 unit")
                    })
                    .collect(),
            ),
            "J" => Literal::Number(Number::Long(
                u64::from_str_radix(bits, 16).expect("long platform constant") as i64,
            )),
            "F" => Literal::Number(Number::Float(
                u32::from_str_radix(bits, 16).expect("float platform constant"),
            )),
            "D" => Literal::Number(Number::Double(
                u64::from_str_radix(bits, 16).expect("double platform constant"),
            )),
            "Z" | "B" | "C" | "S" | "I" => Literal::Number(Number::Int(
                u32::from_str_radix(bits, 16).expect("integer platform constant") as i32,
            )),
            _ => panic!("invalid platform constant descriptor {descriptor}"),
        };
        table.entry(class).or_default().push(Field {
            name,
            descriptor,
            access,
            value,
        });
    }
    table
}

#[test]
fn all_releases_match_source_in_declaration_order() {
    assert_eq!(CLASSES.len(), GROUPS.len());
    let mut owners = std::collections::BTreeSet::new();
    for version in JavaVersion::ALL {
        let release = version.release();
        let expected = read(release);
        owners.extend(expected.keys().copied());
        for id in 0..CLASSES.len() {
            let class = CLASSES.text(id);
            let fields = compile_time(class, release);
            let reference = expected.get(class).map_or(&[][..], Vec::as_slice);
            assert_eq!(fields.len(), reference.len(), "{release} {class}");
            for (field, original) in fields.iter().zip(reference) {
                assert_eq!(
                    (field.name, field.descriptor, field.access),
                    (original.name, original.descriptor, original.access),
                    "{release} {class}"
                );
                let same = match (&field.value, &original.value) {
                    (Literal::String(a), Literal::String(b)) => a == b,
                    (Literal::Number(a), Literal::Number(b)) => match (a, b) {
                        (Number::Int(a), Number::Int(b)) => a == b,
                        (Number::Long(a), Number::Long(b)) => a == b,
                        (Number::Float(a), Number::Float(b)) => a == b,
                        (Number::Double(a), Number::Double(b)) => a == b,
                        _ => false,
                    },
                    _ => false,
                };
                assert!(same, "{release} {class}.{}", field.name);
            }
        }
    }
    assert!(
        owners
            .into_iter()
            .eq((0..CLASSES.len()).map(|i| CLASSES.text(i)))
    );
}

#[test]
fn missing_and_repeated_lookups() {
    for name in ["", "java/lang/Intege", "java/lang/IntegerX", "zzz"] {
        assert!(compile_time(name, 25).is_empty());
    }
    assert!(compile_time("java/lang/Integer", 10).is_empty());
    let old = compile_time("java/lang/Double", 8);
    let name = String::from("java/lang/Double");
    assert!(std::ptr::eq(old, compile_time(&name, 8)));
    drop(name);
    let new = compile_time("java/lang/Double", 25);
    assert!(!old.iter().any(|f| f.name == "PRECISION"));
    assert!(new.iter().any(|f| f.name == "PRECISION"));
    assert!(std::ptr::eq(old, compile_time("java/lang/Double", 8)));
}
