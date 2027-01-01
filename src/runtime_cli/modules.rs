//! Java module path options shared by compilation and direct execution.
use std::{
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::Path,
};
use unjw::java::{
    JavaVersion,
    binary_archive::{BinaryArchive, ModuleOptions, ModulePathJar},
};

pub fn is_module_option(argument: &str) -> bool {
    ModuleOptions::recognizes(
        argument
            .split_once('=')
            .map_or(argument, |(option, _)| option),
    )
}

pub fn read_module_option(
    argument: &str,
    options: &mut ModuleOptions,
    args: &mut impl Iterator<Item = OsString>,
) -> Result<(), String> {
    let owned_value;
    let (option, value) = if let Some((option, value)) = argument.split_once('=') {
        (option, value)
    } else {
        owned_value = args
            .next()
            .and_then(|value| value.into_string().ok())
            .ok_or_else(|| format!("{argument} requires a UTF-8 argument"))?;
        (argument, owned_value.as_str())
    };
    options
        .add(option, value)
        .map_err(|error| error.to_string())
}

pub fn configure_modules(
    archive: &mut BinaryArchive<fs::File>,
    application: &Path,
    module_path: Option<&OsStr>,
    version: JavaVersion,
    preview: bool,
    remap: bool,
    options: ModuleOptions,
) -> anyhow::Result<()> {
    use anyhow::Context;

    let Some(paths) = module_path else {
        for warning in archive.configure_class_path_modules(version, options)? {
            eprintln!("WARNING: {warning}");
        }
        return Ok(());
    };
    let mut jars = Vec::new();
    for (path_entry, path) in env::split_paths(paths)
        .enumerate()
        .filter(|(_, path)| !path.as_os_str().is_empty())
    {
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
        };
        if metadata.is_dir() {
            let mut files = fs::read_dir(&path)?
                .map(|entry| entry.map(|entry| entry.path()))
                .collect::<io::Result<Vec<_>>>()?;
            files.retain(|file| archive_kind(file) == Some(false) && file.is_file());
            files.sort_unstable();
            jars.extend(files.into_iter().map(|file| (path_entry, file)));
        } else {
            anyhow::ensure!(
                archive_kind(&path) == Some(false),
                "expected a module JAR at {}",
                path.display()
            );
            jars.push((path_entry, path));
        }
    }
    let application_file = application
        .file_name()
        .context("missing application JAR name")?;
    let application_path = fs::canonicalize(application)?;
    let jars = jars.into_iter().filter_map(|(path_entry, path)| {
        let jar = fs::canonicalize(&path).and_then(|resolved| {
            if resolved == application_path && path.file_name() == Some(application_file) {
                return Ok(None);
            }
            let bytes = fs::read(&path)?;
            Ok(Some(ModulePathJar {
                path_entry,
                path: path.to_string_lossy().into_owned(),
                bytes,
            }))
        });
        jar.with_context(|| format!("reading {}", path.display()))
            .transpose()
    });
    let warnings = archive.resolve_module_launch(
        &application_file.to_string_lossy(),
        jars,
        version,
        preview,
        remap,
        options,
    )?;
    for warning in warnings {
        eprintln!("WARNING: {warning}");
    }
    Ok(())
}

pub fn archive_kind(path: &Path) -> Option<bool> {
    let extension = path.extension()?;
    if extension.eq_ignore_ascii_case("war") {
        Some(true)
    } else if extension.eq_ignore_ascii_case("jar") {
        Some(false)
    } else {
        None
    }
}
