//! Reuse compiler output only for inputs we can enumerate. Annotation processors,
//! compiler plug-ins, argument files and external source paths can have inputs
//! invisible to the project and always require a clean compilation.
use super::resolver::digest;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Cursor,
    path::{Path, PathBuf},
};
use unjw::java::compiler::emit::Incremental;
use crate::runtime_cli::project::ProjectOutput;

fn append(data: &mut Vec<u8>, value: &[u8]) {
    data.extend_from_slice(&(value.len() as u64).to_le_bytes());
    data.extend_from_slice(value);
}

fn hash_file(data: &mut Vec<u8>, path: &Path, name: &Path) -> Result<()> {
    append(data, name.as_os_str().as_encoded_bytes());
    append(data, digest(&fs::read(path)?)?.as_bytes());
    Ok(())
}

#[derive(Default, Deserialize, Serialize)]
struct Stamp {
    key: String,
    sources: Vec<String>,
    declarations: Vec<[u8; 32]>,
    owners: BTreeMap<String, usize>,
    jar: String,
}

#[derive(Default)]
pub(super) struct Classes {
    pub dir: Option<PathBuf>,
    pub entries: BTreeMap<String, Option<Vec<u8>>>,
    pub previous: Option<zip::ZipArchive<Cursor<Vec<u8>>>>,
    cache: Option<(PathBuf, Stamp)>,
}

impl Classes {
    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name) || self.dir.as_ref().is_some_and(|dir| dir.join(name).is_file())
    }

    pub fn save(&mut self, jar: &Path) -> Result<()> {
        let Some((cache, stamp)) = &mut self.cache else {
            return Ok(());
        };
        if cache.exists() {
            ensure!(
                cache.symlink_metadata()?.is_dir() && cache.join("stamp").is_file(),
                "unrecognized compiler cache {}",
                cache.display()
            );
        } else {
            fs::create_dir(&*cache)?;
        }
        stamp.jar = digest(&fs::read(jar)?)?;
        let temp = tempfile::NamedTempFile::new_in(&*cache)?;
        serde_json::to_writer(&temp, &stamp)?;
        temp.persist(cache.join("stamp"))?;
        Ok(())
    }
}

pub(super) struct Plan {
    pub output: ProjectOutput,
    classes: Classes,
}

impl Plan {
    pub fn new(
        dir: Option<PathBuf>,
        cache: &Path,
        jar: &Path,
        files: &[PathBuf],
        key: Option<String>,
    ) -> Result<Self> {
        let mut plan = Self {
            output: ProjectOutput::default(),
            classes: Classes {
                dir,
                ..Default::default()
            },
        };
        let Some(key) = key else { return Ok(plan) };
        let sources = files
            .iter()
            .map(|file| digest(&fs::read(file)?))
            .collect::<Result<Vec<_>>>()?;
        let mut stamp = Stamp {
            key,
            sources,
            ..Default::default()
        };
        let mut state = Incremental::default();
        if let Ok(previous) = load(cache, jar, &stamp) {
            let (old, archive) = previous;
            state.declarations = old.declarations;
            state.reuse = old
                .sources
                .iter()
                .zip(&stamp.sources)
                .map(|(a, b)| a == b)
                .collect();
            stamp.owners = old.owners;
            plan.classes.previous = Some(archive);
        }
        plan.output.incremental = Some(state);
        plan.classes.cache = Some((cache.to_owned(), stamp));
        Ok(plan)
    }

    pub fn unchanged(&self) -> bool {
        self.output
            .incremental
            .as_ref()
            .is_some_and(|s| !s.reuse.is_empty() && s.reuse.iter().all(|&v| v))
    }

    pub fn finish(mut self, stderr: bool) -> Result<Classes> {
        if let Some(state) = self.output.incremental {
            let (_, stamp) = self.classes.cache.as_mut().unwrap();
            stamp.declarations = state.declarations;
            stamp
                .owners
                .retain(|_, i| state.reuse.get(*i) == Some(&true));
            self.classes.entries = stamp
                .owners
                .keys()
                .map(|name| (name.clone(), None))
                .collect();
            let count = state.reuse.iter().filter(|&&v| v).count();
            if count > 0 {
                let message = format!(
                    "Reusing compiled classes from {count}/{} sources",
                    stamp.sources.len()
                );
                if stderr {
                    eprintln!("{message}")
                } else {
                    println!("{message}")
                }
            }
        }
        for (index, name, bytes) in self.output.classes {
            if let Some((_, stamp)) = &mut self.classes.cache {
                stamp.owners.insert(name.clone(), index);
            }
            ensure!(
                self.classes
                    .entries
                    .insert(name.clone(), Some(bytes))
                    .is_none(),
                "duplicate class {name}"
            );
        }
        Ok(self.classes)
    }
}

// The last published JAR is the class cache. Resources and manifests are
// always supplied by the current build, never inferred from entry suffixes.
fn load(
    cache: &Path,
    jar: &Path,
    current: &Stamp,
) -> Result<(Stamp, zip::ZipArchive<Cursor<Vec<u8>>>)> {
    let old: Stamp = serde_json::from_slice(&fs::read(cache.join("stamp"))?)?;
    let n = current.sources.len();
    ensure!(old.key == current.key && old.sources.len() == n && old.declarations.len() == n);
    let bytes = fs::read(jar)?;
    ensure!(digest(&bytes)? == old.jar);
    let archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    for (name, &index) in &old.owners {
        ensure!(index < n && archive.index_for_name(name).is_some());
    }
    Ok((old, archive))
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
    append(&mut data, b"unjw-compiler-v2");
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
    for path in files {
        append(&mut data, path.as_os_str().as_encoded_bytes());
    }
    for path in deps {
        hash_file(&mut data, path, path)?;
    }
    Ok(Some(digest(&data)?))
}
