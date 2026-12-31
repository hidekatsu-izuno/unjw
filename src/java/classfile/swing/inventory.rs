//! Compare declarations against the local fork only. The report checks ABI
//! shape; a matching signature alone cannot establish behavioral equivalence.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn collect(dir: &Path, ext: &str, classes: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for file in fs::read_dir(dir)? {
        let file = file?;
        if file.file_type()?.is_dir() {
            collect(&file.path(), ext, classes)?;
        } else if file.path().extension().is_some_and(|x| x == ext) {
            classes.push(file.path());
        }
    }
    Ok(())
}

fn members(file: &ClassFile) -> BTreeSet<(&str, &str, u16)> {
    let api = PUBLIC | PROTECTED;
    file.methods
        .iter()
        .map(|m| (&m.name, &m.descriptor, m.access))
        .chain(
            file.fields
                .iter()
                .map(|f| (&f.name, &f.descriptor, f.access)),
        )
        .filter(|(_, _, a)| a & api != 0)
        .map(|(name, desc, access)| (name.as_str(), desc.as_str(), access & (api | STATIC)))
        .collect()
}

#[test]
#[ignore = "requires javac 25 and the local Swing comparison sources"]
fn local_swing_api_inventory() {
    // Old build artifacts can contain unresolved descriptors. Always use
    // the same --patch-module compilation as the behavioral comparisons.
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    let src = Path::new("java/swing/src/main/java");
    let mut sources = vec![];
    collect(src, "java", &mut sources).unwrap();
    sources.sort();
    assert!(
        std::process::Command::new("javac")
            .arg("--patch-module")
            .arg(format!("java.desktop={}", src.display()))
            .args(["-proc:none", "-encoding", "UTF-8", "-d"])
            .arg(root)
            .args(sources)
            .status()
            .unwrap()
            .success()
    );
    let filter = std::env::var("UNJW_SWING_DETAILS").ok();
    let mut paths = vec![];
    collect(&root.join("javax/swing"), "class", &mut paths).unwrap();
    paths.sort();
    assert!(!paths.is_empty());
    let mut packages = BTreeMap::<String, [usize; 4]>::new();
    for path in paths {
        let bytes = fs::read(&path).unwrap();
        let reference = ClassFile::read(&bytes, JavaVersion::Java25, false)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        if reference.inner_access.unwrap_or(reference.access) & (PUBLIC | PROTECTED) == 0 {
            continue;
        }
        let name = &reference.name;
        let package = name.rsplit_once('/').unwrap().0;
        let counts = packages.entry(package.to_string()).or_default();
        let expected = members(&reference);
        counts[1] += 1;
        counts[3] += expected.len();
        let report = filter
            .as_ref()
            .is_some_and(|prefix| name.starts_with(prefix));
        let Some(native) = declaration(name) else {
            if report {
                println!("missing class {name}");
            }
            continue;
        };
        counts[0] += 1;
        let mut unique = BTreeSet::new();
        for method in &native.methods {
            assert!(
                unique.insert((&method.name, &method.descriptor)),
                "duplicate {name}.{}{}",
                method.name,
                method.descriptor
            );
            assert_ne!(
                method.access & (ABSTRACT | NATIVE),
                0,
                "{name}.{}",
                method.name
            );
        }
        let actual = members(&native);
        counts[2] += expected.intersection(&actual).count();
        if report {
            for (key, ty, _) in expected.difference(&actual) {
                println!("missing declaration {name}.{key} {ty}");
            }
        }
    }
    let mut total = [0; 4];
    for (package, counts) in packages {
        println!(
            "{package} types {}/{} members {}/{}",
            counts[0], counts[1], counts[2], counts[3]
        );
        for (sum, value) in total.iter_mut().zip(counts) {
            *sum += value;
        }
    }
    println!(
        "Swing declarations: types {}/{} members {}/{}",
        total[0], total[1], total[2], total[3]
    );
}
