use anyhow::Result;
use std::path::Path;

#[cfg(not(target_os = "linux"))]
pub(crate) fn precompile(_: &Path, _: Option<&Path>) -> Result<()> {
    anyhow::bail!("persistent AOT cache is available on Linux only")
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn precompile_to_stderr(_: &Path, _: Option<&Path>) -> Result<()> {
    anyhow::bail!("persistent AOT cache is available on Linux only")
}

#[cfg(target_os = "linux")]
pub(crate) fn precompile(path: &Path, directory: Option<&Path>) -> Result<()> {
    precompile_inner(path, directory, false)
}

#[cfg(target_os = "linux")]
pub(crate) fn precompile_to_stderr(path: &Path, directory: Option<&Path>) -> Result<()> {
    precompile_inner(path, directory, true)
}

#[cfg(target_os = "linux")]
fn precompile_inner(path: &Path, directory: Option<&Path>, stderr: bool) -> Result<()> {
    use super::Cache;
    use crate::runtime_cli::{archive, archive_engine, split};
    use anyhow::Context;
    let cache = Cache::open(&[], directory).context("private AOT cache unavailable")?;
    let bytes = std::fs::read(path)?;
    let component = wasmparser::Parser::is_component(&bytes);
    let engine = archive_engine(
        unjw::wasm::uses_thread_scheduler(&bytes),
        !component && archive::stack_trace::section(&bytes).is_some(),
    )?;
    let populate = |name: &str, data: &[u8]| -> Result<()> {
        let (created, path) = cache.directory.load(
            &engine,
            data,
            if component { b"component" } else { b"module" },
            || {
                if component {
                    engine.precompile_component(data)
                } else {
                    engine.precompile_module(data)
                }
            },
            |artifact| {
                let created = artifact.created;
                let path = artifact.path();
                if component {
                    artifact.component(&engine)?;
                } else {
                    artifact.module(&engine)?;
                }
                Ok((created, path))
            },
            |_| {
                Err(wasmtime::format_err!(
                    "unable to persist AOT cache for {name}"
                ))
            },
        )?;
        let action = if created { "created" } else { "reused" };
        if stderr {
            eprintln!("AOT {action} {name}");
        } else {
            println!("AOT {action} {name}");
        }
        if let Some(path) = path {
            if stderr {
                eprintln!("AOT cache {}", path.display());
            } else {
                println!("AOT cache {}", path.display());
            }
        }
        Ok(())
    };
    populate(&path.display().to_string(), &bytes)?;
    if !component {
        for (name, module) in split::Libraries::open(&bytes, path, &[])?.modules {
            populate(&name, &module)?;
        }
    }
    Ok(())
}
