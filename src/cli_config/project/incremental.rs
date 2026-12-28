//! Reuse compiler output only for inputs we can enumerate. Annotation processors,
//! compiler plug-ins, argument files and external source paths can have inputs
//! invisible to the project and always require a clean compilation.
use super::resolver::digest;
use anyhow::{Result, ensure};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn append(data: &mut Vec<u8>, value: &[u8]) {
    data.extend_from_slice(&(value.len() as u64).to_le_bytes());
    data.extend_from_slice(value);
}

fn hash_file(data: &mut Vec<u8>, path: &Path, name: &Path) -> Result<()> {
    append(data, name.as_os_str().as_encoded_bytes());
    append(data, digest(&fs::read(path)?).as_bytes());
    Ok(())
}

fn tree(root: &Path, dir: &Path, data: &mut Vec<u8>) -> Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            tree(root, &path, data)?;
        } else {
            ensure!(kind.is_file(), "unexpected compiler output");
            hash_file(data, &path, path.strip_prefix(root)?)?;
        }
    }
    Ok(())
}

fn output(classes: &Path) -> Result<String> {
    ensure!(
        classes.symlink_metadata()?.is_dir(),
        "invalid classes directory"
    );
    let mut data = Vec::new();
    tree(classes, classes, &mut data)?;
    Ok(digest(&data))
}

pub(super) fn key(
    files: &[PathBuf],
    deps: &[PathBuf],
    args: &[String],
    release: &str,
    preview: bool,
) -> Result<Option<String>> {
    let mut options = args.iter();
    while let Some(arg) = options.next() {
        match arg.as_str() {
            "--release" | "-encoding" | "-source" | "-target" | "--source" | "--target" => {
                if options.next().is_none_or(|v| v.starts_with(['@', '-'])) {
                    return Ok(None);
                }
            }
            "-g" | "-parameters" | "-nowarn" | "-Werror" | "-deprecation" | "--enable-preview" => {}
            _ if arg.starts_with("-g:")
                || arg.starts_with("-Xlint")
                || arg.starts_with("--release=") => {}
            _ => return Ok(None),
        }
    }
    let mut data = Vec::new();
    let meta = fs::metadata(env::current_exe()?)?;
    append(&mut data, b"unjw-compiler-v1");
    append(&mut data, env!("CARGO_PKG_VERSION").as_bytes());
    append(&mut data, &meta.len().to_le_bytes());
    append(
        &mut data,
        &meta
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
            .to_le_bytes(),
    );
    append(&mut data, &serde_json::to_vec(&(args, release, preview))?);
    for path in files.iter().chain(deps) {
        hash_file(&mut data, path, path)?;
    }
    Ok(Some(digest(&data)))
}

pub(super) fn reuse(cache: &Path, key: &str) -> bool {
    let Ok(saved) = fs::read_to_string(cache.join("stamp")) else {
        return false;
    };
    let Some((inputs, classes)) = saved.split_once('\n') else {
        return false;
    };
    inputs == key && output(&cache.join("classes")).is_ok_and(|actual| actual == classes)
}

pub(super) fn save(cache: &Path, work: &Path, classes: &Path, key: &str) -> Result<PathBuf> {
    let new = work.join("compiled");
    fs::create_dir(&new)?;
    fs::write(new.join("stamp"), format!("{key}\n{}", output(classes)?))?;
    fs::rename(classes, new.join("classes"))?;
    if cache.exists() {
        ensure!(
            cache.join("stamp").is_file(),
            "unrecognized compiler cache {}",
            cache.display()
        );
        fs::rename(cache, work.join("previous"))?;
    }
    fs::rename(new, cache)?;
    Ok(cache.join("classes"))
}
