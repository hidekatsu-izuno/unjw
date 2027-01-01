//! Link every native body independently of application reachability. An
//! access error in one UI must not hide missing calls in the other delegates.
use super::*;
use std::{fs, io::Cursor, path::Path, process::Command};

fn classes(root: &Path, path: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            classes(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "class") {
            out.push(
                path.strip_prefix(root)
                    .unwrap()
                    .with_extension("")
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
}

#[test]
#[ignore = "requires javac 25 and the local Swing comparison sources"]
fn local_swing_link_audit() {
    audit(JavaVersion::Java25);
}

#[test]
#[ignore = "requires javac 25 and the local Swing comparison sources"]
fn local_swing_link_audit_java8() {
    audit(JavaVersion::Java8);
}

fn audit(target: JavaVersion) {
    let tmp = tempfile::tempdir().unwrap();
    assert!(
        Command::new("bash")
            .arg("tests/compile-swing-reference.sh")
            .arg(tmp.path())
            .status()
            .unwrap()
            .success()
    );
    let root = tmp.path().join("models");
    let mut names = vec![];
    classes(&root, &root.join("javax/swing"), &mut names);
    names.sort();
    let filter = std::env::var("UNJW_SWING_AUDIT").unwrap_or_default();
    let empty = ::zip::ZipWriter::new(Cursor::new(Vec::<u8>::new()))
        .finish()
        .unwrap();
    let mut linker = Linker::new(
        BinaryArchive::open(empty, target, false).unwrap(),
        target,
        false,
    );
    let mut methods = Vec::new();
    let mut checked = 0;
    let mut failed = 0;
    // Binding one class can load helpers specific to the Rust implementation.
    // Include those as well, even if javac chose different anonymous class names.
    let mut names = std::collections::BTreeSet::from_iter(names);
    let mut visited = std::collections::HashSet::new();
    let mut known = 0;
    while let Some(name) = names.pop_first() {
        if !visited.insert(name.clone()) {
            continue;
        }
        if !name.starts_with(&filter) {
            continue;
        }
        let Some(def) = unjw_swing::api::definition_for(&name, target.release()) else {
            continue;
        };
        let id = match linker.classes.load(&name) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("class {name}: {e:#}");
                failed += 1;
                continue;
            }
        };
        let dispatch = linker
            .classes
            .file(id)
            .is_some_and(|file| file.swing_binding());
        for m in def.methods {
            if m.access & NATIVE == 0 {
                continue;
            }
            checked += 1;
            if !dispatch {
                eprintln!(
                    "binding {name}.{}{}: missing Swing dispatch",
                    m.name, m.descriptor
                );
                failed += 1;
                continue;
            }
            let reference = method(&name, &m.name, &m.descriptor);
            methods.push(reference.clone());
            if let Err(e) = bind(&mut linker, id, &reference) {
                eprintln!("binding {name}.{}{}: {e:#}", m.name, m.descriptor);
                failed += 1;
            }
        }
        for id in known..linker.classes.count() {
            if let Some(file) = linker.classes.file(id) {
                if file.name.starts_with("javax/swing/") && !visited.contains(&file.name) {
                    names.insert(file.name.clone());
                }
            }
        }
        known = linker.classes.count();
    }
    eprintln!(
        "Java {} Swing native bindings checked {checked}, failures {failed}",
        target.release()
    );
    assert!(checked > 0);
    assert_eq!(failed, 0);
    if std::env::var_os("UNJW_SWING_AUDIT_WASM").is_some() {
        // Re-link from scratch, with each native method a root. Do not
        // carry over linker tasks queued by the isolated resolution pass.
        drop(linker);
        let empty = ::zip::ZipWriter::new(Cursor::new(Vec::<u8>::new()))
            .finish()
            .unwrap();
        let mut image = Linker::application(
            BinaryArchive::open(empty, target, false).unwrap(),
            target,
            false,
        );
        let exports: Vec<_> = methods
            .into_iter()
            .map(|reference| {
                let label = format!(
                    "{}.{}{}",
                    reference.class, reference.name, reference.descriptor
                );
                let index = image.request(Task::Method(reference));
                (label, index)
            })
            .collect();
        let roots: Vec<_> = exports
            .iter()
            .map(|(label, index)| (label.as_str(), *index))
            .collect();
        emit_archive(image, &roots, &[]).unwrap();
    }
}
