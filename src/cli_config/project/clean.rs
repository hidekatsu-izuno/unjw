//! Keep a project-specific inventory in the output directory. Never recursively
//! delete outputDir itself: it can be shared with other tools or be the project root.
use super::component;
use crate::cli_config::{Config, config_path};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    path::{Component, Path, PathBuf},
    process::ExitCode,
};

fn inventory(out: &Path, name: &str) -> PathBuf {
    out.join(format!(".unjw-outputs-{name}.json"))
}

fn read(file: &Path) -> Result<BTreeSet<PathBuf>> {
    match fs::read(file) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn record(
    out: &Path,
    name: &str,
    files: impl IntoIterator<Item = PathBuf>,
) -> Result<()> {
    let file = inventory(out, name);
    let mut paths = read(&file)?;
    let before = paths.len();
    for path in files {
        paths.insert(path.strip_prefix(out)?.to_owned());
    }
    if paths.len() != before {
        let mut tmp = tempfile::NamedTempFile::new_in(out)?;
        serde_json::to_writer(&mut tmp, &paths)?;
        tmp.persist(file)?;
    }
    Ok(())
}

pub(crate) fn clean(mut args: impl Iterator<Item = OsString>) -> Result<ExitCode, String> {
    let mut file = None;
    let mut dry = false;
    while let Some(arg) = args.next() {
        if let Some(path) = config_path(&arg, &mut args)? {
            if file.replace(path).is_some() {
                return Err("specify --config only once".into());
            }
        } else if arg == "--dry-run" {
            dry = true;
        } else if arg == "--help" || arg == "-h" {
            return crate::show_help(
                "Usage: unjw clean [--config FILE] [--dry-run]\nRemove tracked project outputs and compiler caches. Keep dependencies and AOT caches.",
            );
        } else {
            return Err(format!("unexpected argument {}", arg.to_string_lossy()));
        }
    }
    let file = file.unwrap_or_else(super::default_config);
    execute(&file, dry).map_err(|e| format!("{}: {e:#}", file.display()))?;
    Ok(ExitCode::SUCCESS)
}

fn execute(file: &Path, dry: bool) -> Result<()> {
    let cfg = Config::parse(&fs::read(file)?).map_err(anyhow::Error::msg)?;
    let name = cfg.project.context("missing project")?.name;
    ensure!(component(&name), "invalid project name");
    let root = std::path::absolute(file)?;
    let out = root
        .parent()
        .unwrap()
        .join(cfg.build.output_dir.unwrap_or_else(|| "build".into()));
    if !out.try_exists()? {
        return Ok(());
    }
    ensure!(
        out.symlink_metadata()?.is_dir(),
        "expected a real output directory"
    );
    let index = inventory(&out, &name);
    let mut targets = vec![];
    let mut dirs = BTreeSet::new();
    for relative in read(&index)? {
        ensure!(
            relative
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
            "invalid output path"
        );
        let parts: Vec<_> = relative.iter().map(|s| s.to_str().unwrap_or("")).collect();
        let valid = match parts.as_slice() {
            [file] => {
                [
                    ".jar",
                    "-sources.jar",
                    "-javadoc.jar",
                    "-test.jar",
                    ".wasm",
                    "-test.wasm",
                ]
                .iter()
                .any(|suffix| *file == format!("{name}{suffix}"))
                    || *file == format!("{name}{}", std::env::consts::EXE_SUFFIX)
                        && !matches!(*file, "unjw.config.json" | "unjw.lock")
            }
            ["lib" | "test-lib", slot, jar] => {
                slot.parse::<usize>().is_ok() && jar.ends_with(".jar")
            }
            [libs, wasm] => *libs == format!("{name}.libs") && wasm.ends_with(".wasm"),
            _ => false,
        };
        ensure!(valid, "invalid tracked output {}", relative.display());
        let path = out.join(&relative);
        let mut parent = out.clone();
        for part in &parts[..parts.len() - 1] {
            parent.push(part);
            if !parent.try_exists()? {
                break;
            }
            ensure!(
                parent.symlink_metadata()?.is_dir(),
                "unsafe output {}",
                parent.display()
            );
            dirs.insert(parent.clone());
        }
        if path.try_exists()? {
            ensure!(
                path.symlink_metadata()?.is_file(),
                "unexpected output {}",
                path.display()
            );
            targets.push(path);
        }
    }
    for (dir, marker) in [
        ("classes", ".unjw-classes"),
        (".unjw-compile", "stamp"),
        (".unjw-test-compile", "stamp"),
    ] {
        let path = out.join(dir);
        if path.symlink_metadata().is_ok_and(|m| m.is_dir()) && path.join(marker).is_file() {
            targets.push(path);
        }
    }
    for path in [out.join(".unjw-test-wasm"), index] {
        if path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            targets.push(path);
        }
    }
    for path in targets {
        if dry {
            println!("Would remove {}", path.display());
            continue;
        }
        if path.symlink_metadata()?.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
        println!("Removed {}", path.display());
    }
    if !dry {
        for dir in dirs.into_iter().rev() {
            let _ = fs::remove_dir(dir);
        }
    }
    Ok(())
}
