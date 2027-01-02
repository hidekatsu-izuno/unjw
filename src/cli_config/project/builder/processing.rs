//! Run explicitly configured tools in a separate build-only Wasm instance.
use super::*;
use unjw::java::compiler::emit::processing::{ENV, bindings};

/// Match the processor's closed source list against regular files discovered
/// inside the output tree. Never open a host path supplied by the guest.
pub(super) fn sources_for_compilation(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let list = fs::read_to_string(dir.join(".unjw-sources"))?;
    let published: std::collections::HashSet<_> = list.lines().map(Path::new).collect();
    let mut candidates = Vec::new();
    sources(dir, &mut candidates)?;
    for file in candidates {
        if published.contains(file.strip_prefix(dir)?) {
            files.push(file);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    work: &Path,
    generated: &Path,
    classes: &Path,
    headers: Option<&Path>,
    path: &OsStr,
    processors: &[String],
    options: &[String],
    model: &crate::runtime_cli::project::ProcessorModel,
    preview: bool,
) -> Result<()> {
    fs::create_dir(generated)?;
    fs::write(generated.join(".unjw-round"), &model.declarations)?;
    fs::write(generated.join(".unjw-inputs"), &model.index)?;
    // Filer may read compilation dependencies, but must never load them as
    // processor classes or modify files in the dependency cache.
    for (index, input) in model.files.iter().enumerate() {
        let entry = Path::new(input);
        let path = generated.join(format!(".unjw-input-{index}.jar"));
        if entry.is_dir() {
            archive::write(&path, "", &["-M".into()], None, &[entry])?;
        } else {
            fs::copy(entry, &path)?;
        }
    }
    let mut host = incremental::Classes::default();
    let tools = env::split_paths(path).collect::<Vec<_>>();
    let links = super::stage_runtime_libs(&tools, &work.join("tools"), "tools")?;
    for name in processors {
        ensure!(
            super::super::class_name(name),
            "invalid processor class {name}"
        );
    }
    let binding = bindings(processors, options, preview)?;
    for (name, bytes) in binding.classes {
        host.entries.insert(format!("{name}.class"), Some(bytes));
    }
    let manifest = work.join("processor-manifest");
    let mut file = fs::File::create(&manifest)?;
    writeln!(file, "Manifest-Version: 1.0\nMain-Class: {ENV}")?;
    write_manifest_classpath(&mut file, &links)?;
    drop(file);
    let jar = work.join("processors.jar");
    archive::write(&jar, &fs::read_to_string(manifest)?, &[], Some(&mut host), &[])?;
    let mut args: Vec<OsString> = vec![
        "-Dunjw.processor.host=true".into(),
        "--allow-dir".into(),
        format!("{}::/generated", text(generated)?).into(),
        "--allow-dir".into(),
        format!("{}::/classes", text(classes)?).into(),
        "--allow-env".into(),
        "".into(),
        "--allow-incoming".into(),
        "".into(),
        "--allow-outgoing".into(),
        "".into(),
        "--allow-process".into(),
        "".into(),
        "--no-aot-cache".into(),
    ];
    if let Some(dir) = headers {
        fs::create_dir_all(dir)?;
        args.push("--allow-dir".into());
        args.push(format!("{}::/headers", text(dir)?).into());
    }
    args.push(jar.into_os_string());
    args.push("--".into());
    args.extend(binding.arguments.into_iter().map(OsString::from));
    // Each run installs a process-wide network policy. Keep the build tools
    // independent from one another and from the eventual test launcher.
    let status = std::process::Command::new(env::current_exe()?)
        .arg("run")
        .args(args)
        .status()?;
    ensure!(status.success(), "annotation processing failed");
    Ok(())
}
