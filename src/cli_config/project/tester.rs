//! Compile src/main/java and src/test/java into two JARs, link a single test
//! Wasm with AOT caching, and run a unit-test launcher's main method.
use super::{builder, component, resolver};
use crate::cli_config::{Config, config_path, defaults, kind};
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashSet,
    env,
    ffi::{OsStr, OsString},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};

const DEFAULT_LAUNCHER: &str = "org.junit.platform.console.ConsoleLauncher";

const HELP: &str = "\
Usage: unjw test [--config FILE] [--offline] [--locked] [--launcher CLASS] [run options] [-- args...]
Compile src/main/java and src/test/java into two JARs, convert the test archive
into a single Wasm module with AOT caching, and invoke the test launcher's main.
Defaults to org.junit.platform.console.ConsoleLauncher with 'execute --scan-classpath'
when no arguments are provided after --.
Use --launcher CLASS (or set it in test.args of unjw.config.json) to choose another runner.";

pub(crate) fn test(args: impl Iterator<Item = OsString>, use_defaults: bool) -> Result<ExitCode, String> {
    let mut args = args.peekable();
    let mut config_file = None;
    let mut offline = false;
    let mut locked = false;
    let mut cli_launcher = None;
    let mut cli_run_args = Vec::new();
    let mut overrides = HashSet::new();
    let mut launcher_args = Vec::new();

    while let Some(arg) = args.next() {
        if arg == "--" {
            launcher_args.extend(args);
            break;
        }
        if arg == "--help" || arg == "-h" {
            return crate::show_help(HELP);
        }
        if let Some(file) = config_path(&arg, &mut args)? {
            if config_file.replace(file).is_some() {
                return Err("specify --config only once".into());
            }
            continue;
        }
        if arg == "--offline" {
            offline = true;
            continue;
        }
        if arg == "--locked" {
            locked = true;
            continue;
        }
        if arg == "--launcher" || arg.to_str().is_some_and(|s| s.starts_with("--launcher=")) {
            let value = if arg == "--launcher" {
                args.next()
                    .and_then(|v| v.into_string().ok())
                    .filter(|s| !s.is_empty())
                    .ok_or("--launcher requires a Java class name")?
            } else {
                let s = arg.to_str().unwrap();
                let v = s.strip_prefix("--launcher=").unwrap();
                if v.is_empty() {
                    return Err("--launcher requires a Java class name".into());
                }
                v.to_owned()
            };
            if cli_launcher.replace(value).is_some() {
                return Err("specify --launcher only once".into());
            }
            overrides.insert(("launcher", String::new()));
            continue;
        }
        if let Some(name) = arg.to_str()
            && let Some(spec) = kind("test", name)
        {
            let value = if spec.takes_value(name) {
                Some(
                    args.next()
                        .ok_or_else(|| format!("{name} requires a value"))?,
                )
            } else {
                None
            };
            if let Some(key) = spec.key(name, value.as_deref().and_then(OsStr::to_str)) {
                overrides.insert(key);
            }
            cli_run_args.push(arg);
            cli_run_args.extend(value);
            continue;
        }
        return Err(format!(
            "unsupported test argument: {} (pass launcher arguments after --)",
            arg.to_string_lossy()
        ));
    }

    let file = config_file.unwrap_or_else(super::default_config);
    execute(
        &file,
        locked,
        offline,
        cli_launcher,
        cli_run_args,
        use_defaults.then_some(overrides),
        launcher_args,
    )
    .map_err(|e| format!("{}: {e:#}", file.display()))
}

fn execute(
    file: &Path,
    mut locked: bool,
    mut offline: bool,
    cli_launcher: Option<String>,
    cli_run_args: Vec<OsString>,
    overrides: Option<HashSet<(&'static str, String)>>,
    launcher_args: Vec<OsString>,
) -> Result<ExitCode> {
    let config_abs = env::current_dir()?.join(file);
    let root = config_abs.parent().context("missing project directory")?;
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut cfg = Config::parse(&fs::read(file)?).map_err(anyhow::Error::msg)?;
    cfg.jar
        .retain(|o| !matches!(o.as_str(), "--with-sources" | "--with-javadoc"));
    let project = cfg.project.context("missing project")?;
    ensure!(component(&project.name), "invalid project name");

    // Expand config defaults for test options, splitting out --launcher.
    let config_test = if let Some(overrides) = overrides {
        defaults("test", cfg.test, &overrides).map_err(anyhow::Error::msg)?
    } else {
        Vec::new()
    };
    let mut config_launcher = None;
    let mut run_args = Vec::new();
    for (arg, value) in test_options(&config_test) {
        if arg == "--offline" {
            offline = true;
        } else if arg == "--locked" {
            locked = true;
        } else if arg == "--launcher" || arg.starts_with("--launcher=") {
            let launcher = arg
                .strip_prefix("--launcher=")
                .or_else(|| value.and_then(OsStr::to_str))
                .filter(|s| !s.is_empty())
                .context("test: --launcher requires a Java class name")?;
            ensure!(
                config_launcher.replace(launcher.to_owned()).is_none(),
                "specify --launcher only once"
            );
        } else {
            run_args.push(OsString::from(arg));
            run_args.extend(value.map(OsStr::to_owned));
        }
    }
    run_args.extend(cli_run_args);

    let launcher = cli_launcher
        .or(config_launcher)
        .unwrap_or_else(|| DEFAULT_LAUNCHER.to_owned());
    ensure!(
        super::class_name(&launcher),
        "invalid test launcher class {launcher}"
    );

    let wasm_defaults =
        defaults("compile", cfg.wasm.clone(), &Default::default()).map_err(anyhow::Error::msg)?;
    let (release, preview) = builder::resolve_release(&wasm_defaults)?;
    let test_wasm_options = filter_test_wasm_options(&wasm_defaults);

    let mut main_files = Vec::new();
    let main_src = root.join("src/main/java");
    if main_src.is_dir() {
        builder::sources(&main_src, &mut main_files)?;
        main_files.sort();
    }
    let mut test_files = Vec::new();
    let test_src = root.join("src/test/java");
    ensure!(test_src.is_dir(), "no Java sources in src/test/java");
    builder::sources(&test_src, &mut test_files)?;
    test_files.sort();
    ensure!(!test_files.is_empty(), "no Java sources in src/test/java");

    let (test_dep_spec, has_test_deps) =
        super::test_dependencies(cfg.dependencies.clone(), cfg.dev_dependencies, &cfg.build_dependencies);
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
    let main_deps = lock.resolve(
        &root,
        cfg.build.repositories.clone(),
        application,
        &cfg.management,
        resolver::Graph::Application,
        locked,
        offline,
        None,
    )?;
    let test_deps = if has_test_deps {
        lock.resolve(
            &root,
            cfg.build.repositories,
            test_dep_spec,
            &cfg.management,
            resolver::Graph::Tests,
            locked,
            offline,
            None,
        )?
    } else {
        resolver::Paths {
            direct: Default::default(),
            compile: main_deps.compile.clone(),
            runtime: main_deps.runtime.clone(),
        }
    };

    lock.save(&root)?;
    let out = root.join(cfg.build.output_dir.unwrap_or_else(|| "build".into()));
    fs::create_dir_all(&out)?;
    let work = tempfile::tempdir_in(&out)?;
    let main_work = work.path().join("main");
    let test_work = work.path().join("test");
    fs::create_dir(&main_work)?;
    fs::create_dir(&test_work)?;

    // 1. Compile src/main/java -> build/<name>.jar
    let main_classes = if main_files.is_empty() {
        let empty = main_work.join("classes");
        fs::create_dir(&empty)?;
        empty
    } else {
        let cache = out.join(".unjw-compile");
        builder::compile_java(
            &main_files,
            &main_deps.compile,
            &cfg.compile,
            processor_path.as_deref(),
            &cfg.processors,
            &release,
            preview,
            Some(&cache),
            &main_work,
            main_work.join("classes"),
            main_work.join("generated"),
            true,
        )?
    };
    let main_manifest_path = main_work.join("manifest");
    let mut main_manifest = fs::File::create(&main_manifest_path)?;
    writeln!(main_manifest, "Manifest-Version: 1.0")?;
    if let Some(main) = project.main_class {
        ensure!(super::class_name(&main), "invalid project.mainClass");
        if main_classes
            .join(format!("{}.class", main.replace('.', "/")))
            .is_file()
        {
            writeln!(main_manifest, "Main-Class: {main}")?;
        }
    }
    let main_lib_entries =
        builder::stage_runtime_libs(&main_deps.runtime, &out.join("lib"), "lib")?;
    super::record(
        &out,
        &project.name,
        main_lib_entries.iter().map(|entry| out.join(entry)),
    )?;
    builder::write_manifest_classpath(&mut main_manifest, &main_lib_entries)?;
    drop(main_manifest);

    let main_jar = out.join(format!("{}.jar", project.name));
    let staged_main = main_work.join("app.jar");
    builder::pack_jar(
        &staged_main,
        &main_manifest_path,
        &cfg.jar,
        &main_classes,
        &root.join("src/main/resources"),
    )?;
    fs::rename(staged_main, &main_jar)?;
    super::record(&out, &project.name, [main_jar.clone()])?;

    // 2. Compile src/test/java -> build/<name>-test.jar
    let mut test_compile_cp = Vec::with_capacity(1 + test_deps.compile.len());
    test_compile_cp.push(main_jar.clone());
    let mut seen_compile = HashSet::new();
    for path in &test_deps.compile {
        let key = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
        if seen_compile.insert(key) {
            test_compile_cp.push(path.clone());
        }
    }
    let test_cache = out.join(".unjw-test-compile");
    let test_classes = builder::compile_java(
        &test_files,
        &test_compile_cp,
        &cfg.compile,
        processor_path.as_deref(),
        &cfg.processors,
        &release,
        preview,
        Some(&test_cache),
        &test_work,
        test_work.join("classes"),
        test_work.join("generated"),
        true,
    )?;

    ensure_launcher_present(
        &launcher,
        &test_classes,
        &main_jar,
        &main_deps.runtime,
        &test_deps.runtime,
    )?;

    let main_runtime_set: HashSet<PathBuf> = main_deps
        .runtime
        .iter()
        .map(|p| fs::canonicalize(p).unwrap_or_else(|_| p.clone()))
        .collect();
    let extra_test_runtime: Vec<PathBuf> = test_deps
        .runtime
        .iter()
        .filter(|p| {
            let key = fs::canonicalize(p).unwrap_or_else(|_| (*p).clone());
            !main_runtime_set.contains(&key)
        })
        .cloned()
        .collect();
    let extra_test_entries =
        builder::stage_runtime_libs(&extra_test_runtime, &out.join("test-lib"), "test-lib")?;
    let mut test_cp_entries = Vec::with_capacity(1 + extra_test_entries.len());
    test_cp_entries.push(format!("{}.jar", project.name));
    super::record(
        &out,
        &project.name,
        extra_test_entries.iter().map(|entry| out.join(entry)),
    )?;
    test_cp_entries.extend(extra_test_entries);

    let test_manifest_path = test_work.join("manifest");
    let mut test_manifest = fs::File::create(&test_manifest_path)?;
    writeln!(test_manifest, "Manifest-Version: 1.0")?;
    writeln!(test_manifest, "Main-Class: {launcher}")?;
    builder::write_manifest_classpath(&mut test_manifest, &test_cp_entries)?;
    drop(test_manifest);

    let test_jar = out.join(format!("{}-test.jar", project.name));
    let staged_test = test_work.join("test.jar");
    builder::pack_jar(
        &staged_test,
        &test_manifest_path,
        &cfg.jar,
        &test_classes,
        &root.join("src/test/resources"),
    )?;
    fs::rename(staged_test, &test_jar)?;
    super::record(&out, &project.name, [test_jar.clone()])?;

    // 3. Convert test JAR (+ main JAR + dependencies via manifest Class-Path) into a single Wasm.
    let test_wasm = out.join(format!("{}-test.wasm", project.name));
    let wasm_stamp = out.join(".unjw-test-wasm");
    let wasm_key = test_wasm_key(
        &test_wasm_options,
        &test_jar,
        &main_jar,
        &main_deps.runtime,
        &extra_test_runtime,
    )?;
    if reuse_test_wasm(&wasm_stamp, &test_wasm, &wasm_key) {
        eprintln!("Reusing test Wasm {}", test_wasm.display());
    } else {
        let mut compile_args = test_wasm_options;
        compile_args.extend([
            OsString::from("-o"),
            test_wasm.clone().into_os_string(),
            OsString::from("--"),
            test_jar.clone().into_os_string(),
        ]);
        let status = crate::compile_archive(
            "wasm",
            compile_args.into_iter(),
            &[],
            Some((&out, &project.name)),
        )
        .map_err(anyhow::Error::msg)?;
        ensure!(status == ExitCode::SUCCESS, "test Wasm compilation failed");
        save_test_wasm_stamp(&wasm_stamp, &test_wasm, &wasm_key)?;
    }

    // 4. Populate AOT cache unless disabled.
    let no_aot_cache = test_options(&run_args).any(|(name, _)| name == "--no-aot-cache");
    let cli_aot_dir = find_option_value(&run_args, "--aot-cache-dir");
    let cfg_aot_dir = builder::aot_directory(&cfg.aot)?;
    let effective_aot_dir = cli_aot_dir.clone().or_else(|| cfg_aot_dir.clone());
    if !no_aot_cache {
        match crate::runtime_cli::project::precompile_to_stderr(
            &test_wasm,
            effective_aot_dir.as_deref(),
        ) {
            Err(e) if !cfg!(target_os = "linux") => eprintln!("AOT skipped: {e}"),
            result => result?,
        }
    }

    // 5. Run the test launcher's main method via Wasmtime runtime.
    let mut final_args = Vec::new();
    if !no_aot_cache
        && cli_aot_dir.is_none()
        && let Some(dir) = cfg_aot_dir
    {
        final_args.push(OsString::from("--aot-cache-dir"));
        final_args.push(dir.into_os_string());
    }
    let has_allow_dir = test_options(&run_args).any(|(name, _)| name == "--allow-dir");
    if !has_allow_dir {
        let root_str = root.to_string_lossy();
        final_args.push(OsString::from("--allow-dir"));
        final_args.push(OsString::from(format!("{root_str}::{root_str}")));
        if !has_system_property(&run_args, "user.dir") {
            final_args.push(OsString::from(format!("-Duser.dir={root_str}")));
        }
        if !has_system_property(&run_args, "java.io.tmpdir") {
            let tmp_dir = out.join(".unjw-test-tmp");
            fs::create_dir_all(&tmp_dir)?;
            let tmp_str = tmp_dir.to_string_lossy();
            final_args.push(OsString::from(format!("-Djava.io.tmpdir={tmp_str}")));
        }
    }
    let test_jar_abs = fs::canonicalize(&test_jar).unwrap_or_else(|_| test_jar.clone());
    let has_assertion_switch =
        test_options(&run_args).any(|(name, _)| crate::runtime_cli::is_assertion_switch(name));
    if !has_assertion_switch {
        final_args.push(OsString::from("-ea"));
    }
    final_args.extend(run_args);
    final_args.push(test_wasm.into_os_string());

    let effective_launcher_args = if launcher_args.is_empty() && launcher == DEFAULT_LAUNCHER {
        vec![
            OsString::from("execute"),
            OsString::from("--scan-classpath"),
        ]
    } else {
        launcher_args
    };
    if !effective_launcher_args.is_empty() {
        final_args.push(OsString::from("--"));
        final_args.extend(effective_launcher_args);
    }

    crate::run_with_launch_path(final_args.into_iter(), Some(&test_jar_abs))
        .map_err(anyhow::Error::msg)
}

fn filter_test_wasm_options(options: &[OsString]) -> Vec<OsString> {
    let mut result = Vec::new();
    let mut iter = options.iter();
    let mut has_keep_assertions = false;
    while let Some(arg) = iter.next() {
        let Some(flag) = arg.to_str() else {
            result.push(arg.clone());
            continue;
        };
        match flag {
            // Skip output, split, AOT, display, servlet, entry and native-trimming options.
            "-o" | "--output" | "--split-jar" | "--split-report" | "--lifetime-report"
            | "--aot-cache-dir" | "--servlet" | "--entry" | "--keep-class" | "--keep-locale" => {
                iter.next();
            }
            "--with-aot"
            | "--web"
            | "--desktop"
            | "--wasi-http-component"
            | "--cdi-xml-alternatives"
            | "--command" => {}
            s if crate::runtime_cli::browser::selector(s).is_some() => {}
            "--keep-assertions" => {
                has_keep_assertions = true;
                result.push(arg.clone());
            }
            _ => {
                result.push(arg.clone());
                if kind("compile", flag).is_some_and(|k| k.takes_value(flag))
                    && let Some(value) = iter.next()
                {
                    result.push(value.clone());
                }
            }
        }
    }
    if !has_keep_assertions {
        result.push(OsString::from("--keep-assertions"));
    }
    result
}

fn ensure_launcher_present(
    launcher: &str,
    test_classes: &Path,
    main_jar: &Path,
    main_runtime: &[PathBuf],
    test_runtime: &[PathBuf],
) -> Result<()> {
    let entry = format!("{}.class", launcher.replace('.', "/"));
    if test_classes.join(&entry).is_file() {
        return Ok(());
    }
    for jar in std::iter::once(main_jar)
        .chain(main_runtime.iter().map(PathBuf::as_path))
        .chain(test_runtime.iter().map(PathBuf::as_path))
    {
        if jar_contains_class(jar, &entry)? {
            return Ok(());
        }
    }
    if launcher == DEFAULT_LAUNCHER {
        anyhow::bail!(
            "missing test launcher class {launcher} (add org.junit.platform:junit-platform-console-standalone or org.junit.platform:junit-platform-console to devDependencies, or pass --launcher CLASS)"
        );
    }
    anyhow::bail!("missing test launcher class {launcher}")
}

fn jar_contains_class(jar: &Path, entry: &str) -> Result<bool> {
    let file = match fs::File::open(jar) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e).with_context(|| format!("opening {}", jar.display())),
    };
    let mut archive =
        zip::ZipArchive::new(file).with_context(|| format!("reading {}", jar.display()))?;
    if archive.by_name(entry).is_ok() {
        return Ok(true);
    }
    let versioned_suffix = format!("/{entry}");
    for i in 0..archive.len() {
        if let Ok(item) = archive.by_index_raw(i)
            && let Ok(name) = item.name()
            && name.starts_with("META-INF/versions/")
            && name.ends_with(&versioned_suffix)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

// Both config defaults and CLI options have already been validated. Keep
// each value with its option, even when a path or environment name looks
// like a flag. Launcher arguments after "--" are handled separately.
fn test_options(args: &[OsString]) -> impl Iterator<Item = (&str, Option<&OsStr>)> {
    let mut iter = args.iter();
    std::iter::from_fn(move || {
        let name = iter.next()?.to_str()?;
        let value = if kind("test", name).is_some_and(|spec| spec.takes_value(name)) {
            iter.next().map(OsString::as_os_str)
        } else {
            None
        };
        Some((name, value))
    })
}

fn find_option_value(args: &[OsString], flag: &str) -> Option<PathBuf> {
    test_options(args)
        .find(|(name, _)| *name == flag)
        .and_then(|(_, value)| value.map(PathBuf::from))
}

fn has_system_property(args: &[OsString], key: &str) -> bool {
    let prefix = format!("-D{key}");
    test_options(args).any(|(name, _)| {
        name == prefix
            || name
                .strip_prefix(&prefix)
                .is_some_and(|rest| rest.starts_with('='))
    })
}

fn append_bytes(data: &mut Vec<u8>, value: &[u8]) {
    data.extend_from_slice(&(value.len() as u64).to_le_bytes());
    data.extend_from_slice(value);
}

fn test_wasm_key(
    options: &[OsString],
    test_jar: &Path,
    main_jar: &Path,
    main_runtime: &[PathBuf],
    extra_test_runtime: &[PathBuf],
) -> Result<String> {
    let mut data = Vec::new();
    append_bytes(&mut data, b"unjw-test-wasm-v1");
    append_bytes(&mut data, env!("CARGO_PKG_VERSION").as_bytes());
    if let Ok(exe) = env::current_exe()
        && let Ok(meta) = fs::metadata(&exe)
    {
        append_bytes(&mut data, &meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified()
            && let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH)
        {
            append_bytes(&mut data, &dur.as_nanos().to_le_bytes());
        }
    }
    for opt in options {
        append_bytes(&mut data, opt.as_os_str().as_encoded_bytes());
    }
    for path in [test_jar, main_jar]
        .into_iter()
        .chain(main_runtime.iter().map(PathBuf::as_path))
        .chain(extra_test_runtime.iter().map(PathBuf::as_path))
    {
        append_bytes(&mut data, path.as_os_str().as_encoded_bytes());
        append_bytes(&mut data, resolver::digest(&fs::read(path)?)?.as_bytes());
    }
    resolver::digest(&data)
}

fn reuse_test_wasm(stamp: &Path, wasm: &Path, key: &str) -> bool {
    let Ok(saved) = fs::read_to_string(stamp) else {
        return false;
    };
    let Some((inputs, expected_wasm)) = saved.split_once('\n') else {
        return false;
    };
    if inputs != key {
        return false;
    }
    fs::read(wasm).is_ok_and(|bytes| resolver::digest(&bytes).is_ok_and(|d| d == expected_wasm.trim_end()))
}

fn save_test_wasm_stamp(stamp: &Path, wasm: &Path, key: &str) -> Result<()> {
    let wasm_digest = resolver::digest(&fs::read(wasm)?)?;
    let dir = stamp.parent().unwrap_or_else(|| Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    writeln!(temp, "{key}\n{wasm_digest}")?;
    temp.persist(stamp)?;
    Ok(())
}
