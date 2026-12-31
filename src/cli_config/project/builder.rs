use super::{Target, component, incremental, resolver};
use crate::cli_config::{Config, config_path, defaults};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};

pub(crate) fn build(args: impl Iterator<Item = OsString>, skip: Option<&str>) -> Result<ExitCode, String> {
    let mut args = args.peekable();
    let mut path = None;
    let mut offline = false;
    let mut locked = false;
    let mut targets = Vec::new();
    let mut extras = Extras::default();
    while let Some(arg) = args.next() {
        if let Some(file) = config_path(&arg, &mut args)? {
            if path.replace(file).is_some() {
                return Err("specify --config only once".into());
            }
        } else if arg == "--keep-locale" || arg.to_string_lossy().starts_with("--keep-locale=") {
            let tag = if arg == "--keep-locale" {
                args.next().and_then(|v| v.into_string().ok()).ok_or("--keep-locale requires a tag")?
            } else {
                arg.to_string_lossy()["--keep-locale=".len()..].to_owned()
            };
            extras.keep_locales.push(tag);
        } else if arg == "--target" || arg.to_string_lossy().starts_with("--target=") {
            let name = if arg == "--target" {
                args.next().ok_or("--target needs a stage")?
            } else {
                OsString::from(&arg.to_string_lossy()[9..])
            };
            targets.push(match name.to_str() {
                Some("compile") => Target::Compile,
                Some("jar") => Target::Jar,
                Some("wasm") => Target::Wasm,
                Some("aot" | "aot-cache") => Target::Aot,
                Some("native") => Target::Native,
                _ => return Err(format!("unknown build target {}", name.to_string_lossy())),
            });
        } else if arg == "--with-sources" {
            extras.sources = true;
        } else if arg == "--with-javadoc" {
            extras.javadoc = true;
        } else if arg == "--offline" {
            offline = true
        } else if arg == "--locked" {
            locked = true
        } else if arg == "--help" || arg == "-h" {
            return crate::show_help(
                "Usage: unjw build [--config FILE] [--target compile|jar|wasm|aot|native]... [--keep-locale TAG]... [--with-sources] [--with-javadoc] [--offline] [--locked]",
            );
        } else {
            return Err(format!(
                "unsupported build argument: {}",
                arg.to_string_lossy()
            ));
        }
    }
    let file = path.unwrap_or_else(super::default_config);
    execute(&file, locked, offline, targets, extras, skip)
        .map_err(|e| format!("{}: {e:#}", file.display()))?;
    Ok(ExitCode::SUCCESS)
}

pub(super) fn sources(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for child in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let child = child?;
        let kind = child.file_type()?;
        if kind.is_dir() {
            sources(&child.path(), files)?
        } else if kind.is_file() && child.path().extension().is_some_and(|s| s == "java") {
            files.push(child.path())
        }
    }
    Ok(())
}

mod archive;
mod processing;

fn text(path: &Path) -> Result<String> {
    Ok(path.to_str().context("expected a UTF-8 path")?.to_owned())
}

fn compile(args: &[String]) -> Result<()> {
    crate::runtime_cli::project::compile_sources(args, false)
}

pub(super) fn resolve_release(options: &[OsString]) -> Result<(String, bool)> {
    let mut release = "25";
    let mut preview = false;
    let mut args = options.iter();
    while let Some(option) = args.next() {
        let flag = option.to_str().unwrap();
        match flag {
            "--java-version" => release = args.next().unwrap().to_str().unwrap(),
            "--enable-preview" => preview = true,
            "-o" | "--output" => {
                anyhow::bail!("use build.outputDir to set the project output directory")
            }
            _ if super::super::kind("compile", flag).is_some_and(|k| k.takes_value(flag)) => {
                args.next();
            }
            _ => {}
        }
    }
    ensure!(
        matches!(release, "8" | "11" | "17" | "21" | "25"),
        "invalid Java release {release}"
    );
    Ok((release.to_owned(), preview))
}

pub(super) fn validate_compile_options(options: &[String]) -> Result<()> {
    ensure!(
        !options.iter().any(|s| matches!(
            s.as_str(),
            "-d" | "-s"
                | "-classpath"
                | "-cp"
                | "--class-path"
                | "-processor"
                | "-processorpath"
                | "--processor-path"
                | "--processor-module-path"
        ) || s.starts_with("-proc:")
            || s.starts_with("--processor-path=")
            || s.starts_with("--class-path=")),
        "build manages compiler output, classpath and annotation processing"
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn compile_java(
    files: &[PathBuf],
    classpath: &[PathBuf],
    compile_options: &[String],
    processor_path: Option<&OsStr>,
    processors: &[String],
    release: &str,
    preview: bool,
    cache: Option<&Path>,
    work: &Path,
    classes_dir: PathBuf,
    generated_dir: PathBuf,
    stderr: bool,
) -> Result<PathBuf> {
    let key = match cache {
        Some(_) if processor_path.is_none() => {
            incremental::key(files, classpath, compile_options, release, preview)?
        }
        _ => None,
    };
    let mut classes = classes_dir;
    fs::create_dir(&classes)?;
    validate_compile_options(compile_options)?;
    if let (Some(cache), Some(key)) = (cache, key.as_deref())
        && incremental::reuse(cache, key)
    {
        classes = cache.join("classes");
        if stderr {
            eprintln!("Reusing compiled classes {}", classes.display());
        } else {
            println!("Reusing compiled classes {}", classes.display());
        }
    } else {
        if stderr {
            eprintln!("Running unjw JavaCompiler");
        } else {
            println!("Running unjw JavaCompiler");
        }
        let mut args = compile_options.to_vec();
        if !args.iter().any(|s| {
            s.starts_with("--release=")
                || matches!(
                    s.as_str(),
                    "--release" | "-source" | "--source" | "-target" | "--target"
                )
        }) {
            args.extend(["--release".into(), release.into()]);
        }
        let mut inputs = files.to_vec();
        if let Some(path) = processor_path {
            // Only the processor host consumes Filer defaults and -A keys.
            let mut processor_args = Vec::new();
            let mut headers = None;
            let mut options = std::mem::take(&mut args).into_iter();
            while let Some(option) = options.next() {
                if option == "-h" {
                    let dir = options.next().context("missing directory for -h")?;
                    ensure!(!dir.is_empty() && !dir.contains("::"), "invalid directory for -h");
                    headers = Some(PathBuf::from(dir));
                    // The processor only needs to know whether the location exists.
                    processor_args.push(option);
                } else if option == "--default-module-for-created-files" {
                    let module = options.next().context(
                        "missing value for --default-module-for-created-files",
                    )?;
                    processor_args.push(format!("{option}={module}"));
                } else {
                    if !option.starts_with("-A")
                        && !option.starts_with("--default-module-for-created-files=")
                    {
                        args.push(option.clone());
                    }
                    processor_args.push(option);
                }
            }
            let mut model_args = args.clone();
            model_args.extend(["-classpath".into(), text(Path::new(&env::join_paths(classpath)?))?]);
            for file in files {
                model_args.push(text(file)?);
            }
            let model = crate::runtime_cli::project::source_model(&model_args, path)?;
            processing::run(
                work, &generated_dir, &classes, headers.as_deref(), path, processors, &processor_args, &model,
                args.iter().any(|arg| arg == "--enable-preview"),
            )?;
            // Include module-specific generated units in the same compilation
            // as the original module sources.
            let mut next_path = false;
            for arg in &mut args {
                let path = if next_path {
                    next_path = false;
                    arg.as_str()
                } else if let Some(value) = arg.strip_prefix("--module-source-path=") {
                    value
                } else {
                    next_path = arg == "--module-source-path";
                    continue;
                };
                let extra = if let Some((module, _)) = path.split_once('=') {
                    generated_dir.join(module)
                } else {
                    generated_dir.clone()
                };
                if extra.is_dir() {
                    arg.push(':');
                    arg.push_str(&text(&extra)?);
                }
            }
            processing::sources_for_compilation(&generated_dir, &mut inputs)?;
            inputs.sort();
        }
        let cp = env::join_paths(std::iter::once(&classes).chain(classpath))?;
        args.extend([
            "-d".into(),
            text(&classes)?,
            "-classpath".into(),
            text(Path::new(&cp))?,
        ]);
        for file in inputs {
            args.push(text(&file)?);
        }
        crate::runtime_cli::project::compile_sources(&args, processor_path.is_some())?;
        if let (Some(cache), Some(key)) = (cache, key.as_deref()) {
            classes = incremental::save(cache, work, &classes, key)?;
        }
    }
    Ok(classes)
}

pub(super) fn stage_runtime_libs(
    deps: &[PathBuf],
    lib_dir: &Path,
    prefix: &str,
) -> Result<Vec<String>> {
    if deps.is_empty() {
        return Ok(Vec::new());
    }
    fs::create_dir_all(lib_dir)?;
    let mut entries = Vec::with_capacity(deps.len());
    for (index, file) in deps.iter().enumerate() {
        // Preserve the Maven filename for --split-jar selectors. Different
        // groups may publish artifacts with the same basename.
        let dir = lib_dir.join(index.to_string());
        fs::create_dir_all(&dir)?;
        let name = file.file_name().unwrap().to_string_lossy();
        let mut staged = tempfile::NamedTempFile::new_in(&dir)?;
        std::io::copy(&mut fs::File::open(file)?, &mut staged)?;
        staged.persist(dir.join(name.as_ref()))?;
        entries.push(format!("{prefix}/{index}/{name}"));
    }
    Ok(entries)
}

pub(super) fn write_manifest_classpath(manifest: &mut fs::File, entries: &[String]) -> Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut full = String::from("Class-Path:");
    for entry in entries {
        full.push(' ');
        full.push_str(entry);
    }
    let mut rest = full.as_str();
    let mut limit = 70;
    while rest.len() > limit {
        let mut split = limit;
        while !rest.is_char_boundary(split) {
            split -= 1;
        }
        writeln!(manifest, "{}", &rest[..split])?;
        write!(manifest, " ")?;
        rest = &rest[split..];
        limit = 69;
    }
    writeln!(manifest, "{rest}")?;
    Ok(())
}

pub(super) fn pack_jar(
    staged: &Path,
    manifest: &Path,
    jar_options: &[String],
    classes: &Path,
    resources: &Path,
) -> Result<()> {
    archive::write(
        staged,
        &fs::read_to_string(manifest)?,
        jar_options,
        &[classes, resources],
    )
}

pub(super) fn aot_directory(options: &[String]) -> Result<Option<PathBuf>> {
    match options {
        [] => Ok(None),
        [flag, path] if flag == "--aot-cache-dir" => Ok(Some(PathBuf::from(path))),
        _ => anyhow::bail!("expected --aot-cache-dir PATH in aot"),
    }
}

pub(super) fn execute(
    file: &Path,
    locked: bool,
    offline: bool,
    requested: Vec<Target>,
    mut extras: Extras,
    skip: Option<&str>,
) -> Result<()> {
    let root = env::current_dir()?
        .join(file)
        .parent()
        .context("missing project directory")?
        .to_path_buf();
    let mut cfg = Config::parse_project(&fs::read(file)?, skip).map_err(anyhow::Error::msg)?;
    cfg.jar.retain(|option| {
        match option.as_str() {
            "--with-sources" => extras.sources = true,
            "--with-javadoc" => extras.javadoc = true,
            _ => return true,
        }
        false
    });
    let project = cfg.project.context("missing project")?;
    ensure!(component(&project.name), "invalid project name");
    for tag in extras.keep_locales {
        cfg.wasm.extend(["--keep-locale".into(), tag]);
    }
    let options = defaults("compile", cfg.wasm, &Default::default()).map_err(anyhow::Error::msg)?;
    let (release, preview) = resolve_release(&options)?;
    let release = release.as_str();
    let implicit = requested.is_empty() && cfg.build.targets.is_none();
    let targets = if requested.is_empty() {
        cfg.build.targets.unwrap_or_else(|| vec![Target::Aot])
    } else {
        requested
    };
    ensure!(!targets.is_empty(), "build.targets must not be empty");
    let mut files = vec![];
    sources(&root.join("src/main/java"), &mut files)?;
    files.sort();
    ensure!(!files.is_empty(), "no Java sources in src/main/java");
    let (application, tools) =
        super::build_dependencies(cfg.dependencies, cfg.build_dependencies);
    let mut lock = resolver::ProjectLock::read(&root, locked)?;
    let processor_path = if cfg.processors.is_empty() {
        None
    } else {
        let libs = lock.resolve(
            &root,
            cfg.build.repositories.clone(),
            tools,
            &cfg.management,
            resolver::Graph::Processors,
            locked,
            offline,
            None,
        )?;
        ensure!(!libs.runtime.is_empty(), "empty annotation processor path");
        Some(env::join_paths(libs.runtime)?)
    };
    let deps = lock.resolve(
        &root,
        cfg.build.repositories,
        application,
        &cfg.management,
        resolver::Graph::Application,
        locked,
        offline,
        None,
    )?;
    lock.save(&root)?;
    let out = root.join(cfg.build.output_dir.unwrap_or_else(|| "build".into()));
    fs::create_dir_all(&out)?;
    let work = tempfile::tempdir_in(&out)?;
    let compile_only = targets.iter().all(|t| *t == Target::Compile);
    let cache = out.join(".unjw-compile");
    let classes = compile_java(
        &files,
        &deps.compile,
        &cfg.compile,
        processor_path.as_deref(),
        &cfg.processors,
        release,
        preview,
        (!compile_only).then_some(cache.as_path()),
        work.path(),
        work.path().join("classes"),
        work.path().join("generated"),
        false,
    )?;
    if compile_only {
        let destination = out.join("classes");
        if destination.exists() {
            ensure!(
                destination.join(".unjw-classes").is_file(),
                "{} already exists and was not created by unjw",
                destination.display()
            );
            fs::rename(&destination, work.path().join("old"))?;
        }
        fs::write(classes.join(".unjw-classes"), b"")?;
        fs::rename(&classes, &destination)?;
        println!("Classes {}", destination.display());
        return Ok(());
    }
    let mut manifest = fs::File::create(work.path().join("manifest"))?;
    writeln!(manifest, "Manifest-Version: 1.0")?;
    if let Some(main) = project.main_class {
        ensure!(super::class_name(&main), "invalid project.mainClass");
        ensure!(
            classes
                .join(format!("{}.class", main.replace('.', "/")))
                .is_file(),
            "missing main class {main}"
        );
        writeln!(manifest, "Main-Class: {main}")?;
    }
    if extras.publish.is_none() {
        let entries = stage_runtime_libs(&deps.runtime, &out.join("lib"), "lib")?;
        super::record(
            &out,
            &project.name,
            entries.iter().map(|entry| out.join(entry)),
        )?;
        write_manifest_classpath(&mut manifest, &entries)?;
    }
    drop(manifest);
    let jar = out.join(format!("{}.jar", project.name));
    let staged = work.path().join("app.jar");
    pack_jar(
        &staged,
        &work.path().join("manifest"),
        &cfg.jar,
        &classes,
        &root.join("src/main/resources"),
    )?;
    let mut attachments = Vec::new();
    if extras.sources || extras.javadoc {
        let generated = work.path().join("generated");
        if generated.is_dir() {
            processing::sources_for_compilation(&generated, &mut files)?;
        }
        let src = root.join("src/main/java");
        if extras.sources {
            let tree = work.path().join("sources");
            for file in &files {
                let relative = file
                    .strip_prefix(&src)
                    .or_else(|_| file.strip_prefix(&generated))?;
                let copy = tree.join(relative);
                fs::create_dir_all(copy.parent().unwrap())?;
                fs::copy(file, copy)?;
            }
            attachments.push(attachment(work.path(), &tree, "sources")?);
        }
        if extras.javadoc {
            let doc = work.path().join("javadoc");
            let encoding = cfg
                .compile
                .windows(2)
                .find(|v| v[0] == "-encoding")
                .map_or("UTF-8", |v| v[1].as_str());
            fs::create_dir(&doc)?;
            let mut args = vec![
                "-d".to_owned(),
                text(&doc)?,
                "-encoding".into(),
                encoding.into(),
            ];
            for file in &files {
                args.push(text(file)?);
            }
            crate::runtime_cli::project::document_sources(&args)?;
            attachments.push(attachment(work.path(), &doc, "javadoc")?);
        }
    }
    if let Some(publication) = extras.publish {
        return publication.deploy(&deps.direct, &staged, &attachments);
    }
    fs::rename(staged, &jar)?;
    super::record(&out, &project.name, [jar.clone()])?;
    for (classifier, path) in attachments {
        let file = out.join(format!("{}-{classifier}.jar", project.name));
        fs::rename(path, &file)?;
        super::record(&out, &project.name, [file.clone()])?;
        println!("JAR {}", file.display());
    }
    println!("JAR {}", jar.display());
    if targets
        .iter()
        .any(|t| matches!(t, Target::Wasm | Target::Aot | Target::Native))
    {
        let wasm = jar.with_extension("wasm");
        let with_aot = options.iter().any(|s| s == "--with-aot");
        let mut args = options;
        if with_aot && !args.iter().any(|s| s == "--aot-cache-dir") {
            args.extend(cfg.aot.iter().map(OsString::from));
        }
        args.extend([
            OsString::from("-o"),
            wasm.clone().into_os_string(),
            OsString::from("--"),
            jar.into_os_string(),
        ]);
        let status =
            crate::compile_archive("wasm", args.into_iter(), &[], Some((&out, &project.name)))
                .map_err(anyhow::Error::msg)?;
        ensure!(status == ExitCode::SUCCESS, "Wasm compilation failed");
        println!("Wasm {}", wasm.display());
        if targets.contains(&Target::Aot) && !with_aot {
            match precompile(&wasm, &cfg.aot) {
                Err(e) if implicit && !cfg!(target_os = "linux") => {
                    eprintln!("AOT skipped: {e}")
                }
                result => result?,
            }
        }
        if targets.contains(&Target::Native) {
            let options =
                defaults("native", cfg.native, &Default::default()).map_err(anyhow::Error::msg)?;
            ensure!(options.len() <= 2, "expected one native output path");
            let output = crate::build_native(&wasm, options.get(1).map(PathBuf::from))
                .map_err(anyhow::Error::msg)?;
            if options.is_empty() {
                super::record(&out, &project.name, [output.clone()])?;
            }
            println!("Native {}", output.display());
        }
    }
    Ok(())
}

fn explicit(args: impl Iterator<Item = OsString>, use_defaults: bool) -> Result<(Config, Vec<OsString>), String> {
    let mut file = None;
    let mut rest = vec![];
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        if let Some(path) = config_path(&arg, &mut args)? {
            if file.replace(path).is_some() {
                return Err("specify --config only once".into());
            }
        } else {
            rest.push(arg);
        }
    }
    let config = if use_defaults && let Some(path) = file.or_else(|| {
        let local = super::default_config();
        local.exists().then_some(local)
    }) {
        Config::parse(&fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?)?
    } else {
        Config::default()
    };
    Ok((config, rest))
}

pub(crate) fn compile_sources(args: impl Iterator<Item = OsString>, use_defaults: bool) -> Result<ExitCode, String> {
    let (cfg, rest) = explicit(args, use_defaults)?;
    let mut args = cfg.compile;
    for arg in rest {
        args.push(
            arg.into_string()
                .map_err(|_| "expected UTF-8 compiler arguments")?,
        );
    }
    compile(&args).map_err(|e| format!("{e:#}"))?;
    Ok(ExitCode::SUCCESS)
}

fn precompile(wasm: &Path, options: &[String]) -> Result<()> {
    let directory = aot_directory(options)?;
    crate::runtime_cli::project::precompile(wasm, directory.as_deref())
}

pub(crate) fn aot(args: impl Iterator<Item = OsString>, use_defaults: bool) -> Result<ExitCode, String> {
    let (cfg, args) = explicit(args, use_defaults)?;
    let mut args = args.into_iter();
    let mut file = None;
    let mut directory = None;
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            return crate::show_help("Usage: unjw aot [--aot-cache-dir PATH] file.wasm");
        }
        if arg == "--aot-cache-dir" {
            directory = Some(PathBuf::from(args.next().ok_or("missing cache directory")?));
        } else if file.replace(PathBuf::from(arg)).is_some() {
            return Err("expected one Wasm file".into());
        }
    }
    let file = file.ok_or("expected one Wasm file")?;
    if let Some(dir) = directory {
        crate::runtime_cli::project::precompile(&file, Some(&dir))
    } else {
        precompile(&file, &cfg.aot)
    }
    .map_err(|e| format!("{}: {e:#}", file.display()))?;
    Ok(ExitCode::SUCCESS)
}

#[derive(Default)]
pub(super) struct Extras {
    keep_locales: Vec<String>,
    pub sources: bool,
    pub javadoc: bool,
    pub publish: Option<super::publish::Publication>,
}

fn attachment(
    work: &Path,
    tree: &Path,
    classifier: &'static str,
) -> Result<(&'static str, PathBuf)> {
    let file = work.join(format!("{classifier}.jar"));
    archive::write(&file, "Manifest-Version: 1.0\n", &[], &[tree])?;
    Ok((classifier, file))
}
