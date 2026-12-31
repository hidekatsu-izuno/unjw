//! JVM Signature attributes shared by reflection, compiler and virtual classes.
//! The profile interval distinguishes changes to the same erased descriptor.

use std::{collections::HashMap, sync::LazyLock};

type Key = (&'static str, &'static str, &'static str);

struct Entry {
    signature: &'static str,
    first: u16,
    last: u16,
}

static SIGNATURES: LazyLock<HashMap<Key, Vec<Entry>>> = LazyLock::new(|| {
    static TEXT: std::sync::OnceLock<[String; 7]> = std::sync::OnceLock::new();
    let files = TEXT.get_or_init(|| {
        [
            "collection-signatures.tsv",
            "cdi-signatures.tsv",
            "field-signatures.tsv",
            "http-signatures.tsv",
            "structured-signatures.tsv",
            "model-signatures.tsv",
            "platform-signatures.tsv",
        ]
        .map(super::read_compiler_table)
    });
    let mut table = HashMap::<Key, Vec<Entry>>::new();
    for row in files
        .iter()
        .flat_map(|text| text.lines())
        .filter(|row| !row.starts_with('#'))
    {
        let [owner, name, descriptor, signature, first, last] =
            row.split('\t').collect::<Vec<_>>()[..]
        else {
            panic!("invalid generic signature row {row}");
        };
        let first = first.parse().expect("first signature profile");
        let last = last.parse().expect("last signature profile");
        let variants = table.entry((owner, name, descriptor)).or_default();
        assert!(first <= last && variants.iter().all(|v| v.last < first || last < v.first));
        variants.push(Entry {
            signature,
            first,
            last,
        });
    }
    table
});

pub(super) fn lookup(
    owner: &str,
    name: &str,
    descriptor: &str,
    release: u16,
) -> Option<&'static str> {
    SIGNATURES
        .get(&(owner, name, descriptor))?
        .iter()
        .find(|v| (v.first..=v.last).contains(&release))
        .map(|v| v.signature)
}

pub(in crate::wasm::bytecode) fn classes(
    release: u16,
) -> impl Iterator<Item = (&'static str, &'static str)> {
    SIGNATURES
        .iter()
        .filter_map(move |(&(owner, name, descriptor), entries)| {
            if name != "-" || descriptor != "-" {
                return None;
            }
            let entry = entries
                .iter()
                .find(|e| (e.first..=e.last).contains(&release))?;
            Some((owner, entry.signature))
        })
}

#[test]
fn registered_signatures_parse_for_each_profile() {
    use crate::java::classfile::signatures;

    for (release, expected) in [(8, 1158), (11, 1288), (17, 1364), (21, 1461), (25, 1599)] {
        let mut platform_signatures = 0;
        for &(owner, name, descriptor) in SIGNATURES.keys() {
            let Some(signature) = lookup(owner, name, descriptor, release) else {
                continue;
            };
            if name == "-" {
                assert_eq!(descriptor, "-");
                assert!(signatures::class(signature).is_some(), "{owner}");
            } else if !descriptor.starts_with('(') {
                assert!(signatures::field(signature).is_some(), "{owner}.{name}");
                assert!(signatures::field(descriptor).is_some(), "{owner}.{name}");
                continue;
            } else {
                let parsed = signatures::method(signature).expect(signature);
                let erased = signatures::method(descriptor).expect(descriptor);
                assert_eq!(parsed.formals.len(), erased.formals.len(), "{owner}.{name}");
            }
            if !owner.starts_with("java/net/http/") && !owner.starts_with("jakarta/") {
                platform_signatures += 1;
            }
        }
        assert_eq!(platform_signatures, expected, "Java {release}");
    }
}

#[test]
fn stream_factories_preserve_generic_and_varargs_contracts() {
    use crate::java::classfile::{VARARGS, signatures};

    for (release, module) in [(8, ""), (25, "java.base")] {
        for (owner, arity) in [("java/util/stream/Stream", 1), ("java/util/stream/Collector", 3)] {
            let class = super::platform_class(release, module, owner).unwrap();
            let signature = super::platform_class_signature(owner, release).unwrap();
            assert_eq!(signatures::class(signature).unwrap().parameters.len(), arity);
            let factories = class.methods.iter().filter(|(_, m)| m.name == "of");
            assert_eq!(factories.clone().count(), 2);
            for (access, method) in factories {
                let descriptor = &method.descriptor;
                let signature =
                    super::platform_method_signature(owner, "of", descriptor, release).unwrap();
                assert!(!signatures::method(signature).unwrap().parameters.is_empty());
                assert_eq!(
                    access & VARARGS != 0,
                    descriptor.contains('['),
                    "{owner}.of{descriptor}"
                );
            }
        }
        let arrays = super::platform_class(release, module, "java/util/Arrays").unwrap();
        let (access, _) = arrays
            .methods
            .iter()
            .find(|(_, m)| {
                m.name == "stream" && m.descriptor == "([Ljava/lang/Object;)Ljava/util/stream/Stream;"
            })
            .unwrap();
        assert_eq!(access & VARARGS, 0);
    }
}

#[test]
fn generic_hierarchies_match_erased_platform_types() {
    use crate::java::classfile::signatures::{self, Type};

    let mut differences = Vec::new();
    for release in [8, 11, 17, 21, 25] {
        for &(owner, name, descriptor) in SIGNATURES.keys() {
            if name != "-" {
                continue;
            }
            let Some(signature) = lookup(owner, name, descriptor, release) else {
                continue;
            };
            let module = if release == 8 || owner.starts_with("jakarta/") {
                ""
            } else if owner.starts_with("javax/management/") {
                "java.management"
            } else if owner.starts_with("javax/lang/model/") {
                "java.compiler"
            } else if owner.starts_with("java/sql/") {
                "java.sql"
            } else if owner.starts_with("java/net/http/") {
                "java.net.http"
            } else {
                "java.base"
            };
            let class = super::platform_class(release, module, owner).expect(owner);
            let parsed = signatures::class(signature).unwrap();
            let expected: Vec<_> = parsed
                .parents
                .iter()
                .map(|ty| match ty {
                    Type::Class { name, .. } => name.as_str(),
                    _ => panic!("invalid supertype in {signature}"),
                })
                .collect();
            let actual: Vec<_> = std::iter::once(class.parent.unwrap_or("java/lang/Object"))
                .chain(class.interfaces)
                .collect();
            if expected != actual {
                differences.push(format!(
                    "{release} {owner} expected {expected:?}, got {actual:?}"
                ));
            }
        }
    }
    differences.sort();
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
