//! Check the optional crate directly, without compiling the VM. Keep the
//! visibility masks aligned with the VM adapter's inventory test.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    process::Command,
};
use unjw_swing::api;

fn reference() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let result = Command::new("bash")
        .current_dir(root)
        .args([
            "-c",
            r#"
        set -eu
        work=$(mktemp -d)
        trap 'rm -rf "$work"' EXIT
        bash tests/compile-swing-reference.sh "$work"
        java tests/fixtures/SwingDeclarations.java "$work/models"
    "#,
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
#[ignore = "requires javac 25 and the local Java comparison sources"]
fn local_swing_api_inventory() {
    let filter = std::env::var("UNJW_SWING_DETAILS").ok();
    let mut packages = BTreeMap::<&str, [usize; 4]>::new();
    let reference = reference();
    let mut hierarchy_gaps = 0;
    for line in reference.lines() {
        let mut parts = line.split('\t');
        let name = parts.next().unwrap();
        let parent = parts.next().unwrap();
        let interfaces = parts
            .next()
            .unwrap()
            .split(',')
            .filter(|name| !name.is_empty());
        let access = parts.next().unwrap().parse::<u16>().unwrap();
        let package = name.rsplit_once('/').unwrap().0;
        let expected = parts.filter(|s| !s.is_empty()).collect::<Vec<_>>();
        let counts = packages.entry(package).or_default();
        counts[1] += 1;
        counts[3] += expected.len();
        let report = filter
            .as_ref()
            .is_some_and(|prefix| name.starts_with(prefix));
        let Some(actual) = api::definition(name) else {
            if report {
                println!("missing class {name}");
            }
            continue;
        };
        counts[0] += 1;
        if actual.super_class.as_deref().unwrap_or("") != parent {
            println!(
                "superclass {name} expected {parent} actual {:?}",
                actual.super_class
            );
            hierarchy_gaps += 1;
        }
        for interface in interfaces {
            if !actual.interfaces.iter().any(|s| s == interface) {
                println!("interface {name} missing {interface}");
                hierarchy_gaps += 1;
            }
        }
        // Interface, abstract, final, annotation and enum flags affect
        // subclassing and dispatch even when descriptors agree.
        let flags = 0x6610;
        if (actual.access ^ access) & flags != 0 {
            println!(
                "class flags {name} expected {:x} actual {:x}",
                access & flags,
                actual.access & flags
            );
            hierarchy_gaps += 1;
        }
        let mut signatures = BTreeSet::new();
        let mut members = BTreeSet::new();
        for m in &actual.methods {
            assert!(
                signatures.insert((&m.name, &m.descriptor)),
                "duplicate {name}.{}{}",
                m.name,
                m.descriptor
            );
            assert_ne!(
                m.access & 0x0500,
                0,
                "missing native or abstract flag {name}.{}",
                m.name
            );
            members.insert(format!("{} {} {}", m.name, m.descriptor, m.access & 13));
        }
        for f in &actual.fields {
            members.insert(format!("{} {} {}", f.name, f.descriptor, f.access & 13));
        }
        for member in expected {
            if members.contains(member) {
                counts[2] += 1;
            } else if report {
                println!("missing declaration {name}.{member}");
            }
        }
    }
    let mut total = [0; 4];
    for (package, counts) in packages {
        println!(
            "{package} types {}/{} members {}/{}",
            counts[0], counts[1], counts[2], counts[3]
        );
        for (sum, count) in total.iter_mut().zip(counts) {
            *sum += count;
        }
    }
    assert!(total[1] > 0);
    println!(
        "Swing declarations: types {}/{} members {}/{}",
        total[0], total[1], total[2], total[3]
    );
    assert_eq!(total[0], total[1], "missing Swing types");
    assert_eq!(total[2], total[3], "missing Swing members");
    assert_eq!(hierarchy_gaps, 0, "incompatible Swing hierarchy");
}
