//! Run explicitly configured tools in a separate build-only Wasm instance.
use super::*;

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
            archive::write(&path, "", &["-M".into()], &[entry])?;
        } else {
            fs::copy(entry, &path)?;
        }
    }
    let host = work.join("processor-host");
    fs::create_dir(&host)?;
    let tools = env::split_paths(path).collect::<Vec<_>>();
    let links = super::stage_runtime_libs(&tools, &work.join("tools"), "tools")?;
    let mut init = String::new();
    for (index, name) in processors.iter().enumerate() {
        ensure!(
            super::super::class_name(name),
            "invalid processor class {name}"
        );
        init.push_str(&format!("if (index=={index}) return new {name}();\n"));
    }
    let source = work.join("ProcessorHost.java");
    let code = include_str!("../ProcessorHost.java")
        .replace("/* processors */", &init)
        .replace("/* count */", &processors.len().to_string());
    fs::write(&source, code)?;
    let model_source = work.join("ProcessorModel.java");
    fs::write(&model_source, include_str!("../ProcessorModel.java"))?;
    compile(&[
        "-d".into(),
        text(&host)?,
        "-classpath".into(),
        text(Path::new(path))?,
        text(&source)?,
        text(&model_source)?,
    ])
    .context("compiling annotation processor host")?;
    let manifest = work.join("processor-manifest");
    let mut file = fs::File::create(&manifest)?;
    writeln!(file, "Manifest-Version: 1.0\nMain-Class: ProcessorHost")?;
    write_manifest_classpath(&mut file, &links)?;
    drop(file);
    let jar = work.join("processors.jar");
    archive::write(&jar, &fs::read_to_string(manifest)?, &[], &[&host])?;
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
        "--no-aot-cache".into(),
        jar.into_os_string(),
        "--".into(),
    ];
    if preview {
        args.push("--enable-preview".into());
    }
    if options
        .iter()
        .any(|s| s == "--release" || s.starts_with("--release="))
    {
        args.push("--release".into());
    }
    for (i, option) in options.iter().enumerate() {
        let level = match option.as_str() {
            "--release" | "--source" | "-source" => options.get(i + 1).map(String::as_str),
            _ => option
                .strip_prefix("--release=")
                .or_else(|| option.strip_prefix("--source=")),
        };
        if let Some(level) = level {
            let level = level.strip_prefix("1.").unwrap_or(level);
            args.push(format!("RELEASE_{level}").into());
        }
    }
    args.extend(
        options
            .iter()
            .filter(|a| a.starts_with("-A") || matches!(a.as_str(), "-nowarn" | "-Werror"))
            .map(OsString::from),
    );
    // Each run installs a process-wide network policy. Keep the build tools
    // independent from one another and from the eventual test launcher.
    let status = std::process::Command::new(env::current_exe()?)
        .arg("run")
        .args(args)
        .status()?;
    ensure!(status.success(), "annotation processing failed");
    Ok(())
}
