//! Wasmtime CLI and embedded runtime entry points.

#[cfg(feature = "compiler")]
mod aot_cache;
#[cfg(feature = "compiler")]
pub(crate) mod project;
#[cfg(not(feature = "compiler"))]
use native::launch as aot_cache;
mod archive;
mod binary_servlet;
#[cfg(feature = "compiler")]
pub(super) mod browser;
mod checksum;
mod component_host;
mod container_metrics;
mod compute;
mod core_host;
mod datagrams;
mod entropy;
mod file_channel;
mod file_locks;
mod finalization;
mod heap;
mod host_text;
mod host_calls;
mod http_fields;
mod http_host;
mod http_io;
mod http_tls;
mod http_upgrade;
pub(crate) mod native;
mod native_memory;
mod network;
mod otlp;
mod servlet_connection;
mod servlet_host;
mod servlet_path;
mod servlet_realm;
mod servlet_routing;
mod servlet_tls;
mod servlet_transport;
mod signals;
mod split;
mod terminal_echo;
mod timezone;
mod tls;
mod unix_filesystem;
mod zip_stream;

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs;
#[cfg(test)]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use unjw::java::{
    JavaVersion,
    binary_archive::{BinaryArchive, ModuleOptions},
};

// All guest file access starts from these WASI directory handles. The
// archive runtime obtains its mount table from the same preopens.
fn preopen_directories(
    builder: &mut wasmtime_wasi::WasiCtxBuilder,
    directories: &[(PathBuf, String)],
) -> anyhow::Result<()> {
    for (host, guest) in directories {
        builder
            .preopened_dir(host, guest, wasmtime_wasi::FsPerms::ReadWrite)
            .map_err(|error| error.context(format!("preopening {} for {guest}", host.display())))?;
    }
    Ok(())
}

pub(crate) trait MutexExt<T> {
    fn lock_unpoisoned(&self) -> std::sync::MutexGuard<'_, T>;
    fn get_mut_unpoisoned(&mut self) -> &mut T;
}

impl<T> MutexExt<T> for std::sync::Mutex<T> {
    fn lock_unpoisoned(&self) -> std::sync::MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn get_mut_unpoisoned(&mut self) -> &mut T {
        self.get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub(crate) fn lock_unpoisoned<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock_unpoisoned()
}

fn current_time_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or_else(
        |before| -(before.duration().as_millis() as i64),
        |after| after.as_millis() as i64,
    )
}

pub(super) fn is_assertion_switch(option: &str) -> bool {
    archive::assertions::is_switch(option)
}

#[cfg(feature = "compiler")]
pub fn run(args: impl Iterator<Item = OsString>) -> Result<ExitCode, String> {
    run_with_launch_path(args, None)
}

#[cfg(feature = "compiler")]
pub fn run_with_launch_path(
    mut args: impl Iterator<Item = OsString>,
    launch_path: Option<&Path>,
) -> Result<ExitCode, String> {
    let mut cache_dir = None;

    let mut module = None;
    let mut names = HashSet::new();
    let mut preloads = Vec::new();
    let mut invoke = None;
    let mut java_version = None;
    let mut module_path = None;
    let mut module_options = ModuleOptions::default();
    let mut preview = false;
    let mut command = false;
    let mut keep_assertions = false;
    let mut session_store = None;
    let mut opentelemetry = None;
    let mut otlp_endpoint = None;
    let mut remap_javax = true;
    let mut addr = None;
    let mut handler = None;
    let mut realm = None;
    let mut context_path = None;
    let mut https_redirect = None;
    let mut max_locales = None;
    let mut max_cpus = None;
    let mut tls_cert = None;
    let mut tls_key = None;
    let mut tls_client_ca = None;
    let mut network = network::Access::default();
    let mut inherit_dirs = true;
    let mut guest_env = None;
    let mut directories = Vec::new();
    let mut environment = Vec::new();
    let mut processes = archive::process::Capabilities {
        unrestricted: true,
        ..Default::default()
    };
    let mut vm_arguments = Vec::new();
    let mut assertion_arguments = Vec::new();
    let mut trailing = Vec::new();
    let mut trace_config_sources = false;
    let mut aot_enabled = true;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => return crate::show_help(&crate::cli_config::runtime_help()),
            Some("--") => {
                trailing.extend(args);
                break;
            }
            Some("--trace-config-sources") => trace_config_sources = true,
            Some("--no-aot-cache") => aot_enabled = false,
            Some("--otlp-endpoint") => {
                if otlp_endpoint.is_some() {
                    return Err("specify --otlp-endpoint only once".into());
                }
                otlp_endpoint = Some(args.next().and_then(|v| v.into_string().ok())
                    .ok_or("--otlp-endpoint requires an HTTPS base URL")?);
            }
            Some("--ipp-uri") => archive::ipp::configure(args.next())?,
            Some("--aot-cache-dir") if cache_dir.is_none() => {
                cache_dir = Some(PathBuf::from(
                    args.next()
                        .filter(|v| !v.is_empty())
                        .ok_or("--aot-cache-dir requires a directory")?,
                ));
            }
            Some("--module") => {
                let spec = args.next().ok_or("--module requires NAME=PATH")?;
                let (name, path) = spec
                    .to_str()
                    .and_then(|spec| spec.split_once('='))
                    .ok_or("--module requires NAME=PATH")?;
                if name.is_empty() || path.is_empty() || !names.insert(name.to_owned()) {
                    return Err(
                        "each --module requires a unique, nonempty module name and path".into(),
                    );
                }
                preloads.push((name.to_owned(), PathBuf::from(path)));
            }
            Some("--invoke") if invoke.is_none() => {
                let name = args.next().ok_or("--invoke requires an export name")?;
                invoke = Some(name);
            }
            Some("--java-version") => {
                java_version = Some(
                    args.next()
                        .as_deref()
                        .and_then(OsStr::to_str)
                        .ok_or("--java-version requires a release number")?
                        .parse::<JavaVersion>()?,
                );
            }
            Some("--session-store") => {
                if session_store.is_some() { return Err("duplicate --session-store".into()); }
                session_store = Some(args.next().and_then(|v| v.into_string().ok())
                    .ok_or("--session-store requires nosql:NAMESPACE[:BEAN]")?);
            }
            Some("--enable-opentelemetry") => opentelemetry = Some(true),
            Some("--disable-opentelemetry") => opentelemetry = Some(false),
            Some("--command") => command = true,
            Some("--keep-assertions") => keep_assertions = true,
            Some("--enable-preview") => {
                preview = true;
                vm_arguments.push("--enable-preview".to_owned());
            }
            Some("--module-path") if module_path.is_none() => {
                module_path = Some(args.next().ok_or("--module-path requires a path list")?);
            }
            Some(option) if crate::is_module_option(option) => {
                crate::read_module_option(option, &mut module_options, &mut args)?;
            }
            Some("--disable-javax-to-jakarta") => remap_javax = false,
            Some(option @ ("--allow-incoming" | "--allow-outgoing")) => {
                let spec = args.next().ok_or_else(|| format!("{option} requires HOST[:PORT] or CIDR"))?;
                network.add(option, spec.to_str().ok_or_else(|| format!("{option} requires UTF-8"))?)?;
            }
            Some("--allow-dir") => {
                let spec = args.next().ok_or("--allow-dir requires HOST[::GUEST]")?;
                let text = spec.to_str().ok_or("--allow-dir requires a UTF-8 path")?;
                inherit_dirs = false;
                if text.is_empty() {
                    directories.clear();
                    continue;
                }
                let (host, guest) = text.split_once("::").unwrap_or((text, text));
                if host.is_empty() || guest.is_empty() {
                    return Err("--allow-dir requires nonempty host and guest paths".into());
                }
                directories.push((PathBuf::from(host), guest.to_owned()));
            }
            Some("--allow-env") => {
                let spec = args.next().ok_or("--allow-env requires NAME[=VALUE]")?;
                let spec = spec.to_str().ok_or("--allow-env requires UTF-8")?;
                let values = guest_env.get_or_insert_with(std::collections::BTreeMap::new);
                if spec.is_empty() {
                    values.clear();
                    continue;
                }
                let (name, value) = match spec.split_once('=') {
                    Some((name, value)) => (name, Some(value.to_owned())),
                    None => (spec, std::env::var(spec).ok()),
                };
                if name.is_empty() || !archive::guest_environment_name(name) {
                    return Err("empty or reserved environment variable name".into());
                }
                if let Some(value) = value {
                    values.insert(name.to_owned(), value);
                } else {
                    values.remove(name);
                }
            }
            Some("--allow-process") => {
                let spec = args
                    .next()
                    .ok_or("--allow-process requires NAME=ABSOLUTE_PATH")?;
                processes.unrestricted = false;
                if spec.is_empty() {
                    processes.programs.clear();
                    continue;
                }
                let (name, executable) = spec
                    .to_str()
                    .and_then(|text| text.split_once('='))
                    .filter(|(name, path)| !name.is_empty() && Path::new(path).is_absolute())
                    .ok_or("--allow-process requires NAME=ABSOLUTE_PATH")?;
                if processes
                    .programs
                    .insert(name.to_owned(), PathBuf::from(executable))
                    .is_some()
                {
                    return Err(format!("duplicate --allow-process command {name}"));
                }
            }
            Some(option) if option.starts_with("-D") => {
                let property = &option[2..];
                let (key, value) = property.split_once('=').unwrap_or((property, ""));
                if key.is_empty() {
                    return Err("-D requires a nonempty property name".into());
                }
                let name = format!("{}{key}", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
                environment.push((name, value.to_owned()));
                // The launcher properties have their own entries in OpenJDK's startup data.
                if !matches!(
                    key,
                    "java.class.path" | "sun.java.command" | "sun.java.launcher"
                ) {
                    vm_arguments.push(option.to_owned());
                }
            }
            Some(option) if is_assertion_switch(option) => {
                keep_assertions |= archive::assertions::enables(option);
                assertion_arguments.push(option.to_owned());
                vm_arguments.push(option.to_owned());
            }
            Some("--handler") if handler.is_none() => {
                handler = Some(
                    args.next()
                        .and_then(|value| value.into_string().ok())
                        .ok_or("--handler requires a component export name")?,
                );
            }
            Some(option) if is_listen_option(option) => {
                parse_listen(option, &mut args, &mut addr)?;
            }
            Some("--context-path") if context_path.is_none() => {
                let value = args
                    .next()
                    .and_then(|p| p.into_string().ok())
                    .ok_or("--context-path requires a path")?;
                let path = if value == "/" { String::new() } else { value };
                if !servlet_path::valid_context(&path) {
                    return Err("--context-path requires / or a decoded absolute path without empty, dot or trailing segments".into());
                }
                context_path = Some(path);
            }
            Some("--max-cpus") if max_cpus.is_none() => {
                max_cpus = Some(
                    args.next()
                        .and_then(|v| v.to_str()?.parse::<std::num::NonZeroUsize>().ok())
                        .ok_or("--max-cpus requires a positive integer")?,
                );
            }
            Some("--max-locales") if max_locales.is_none() => {
                max_locales = Some(parse_max_locales(args.next())?);
            }
            Some("--realm") if realm.is_none() => {
                realm = Some(PathBuf::from(args.next().ok_or("--realm requires a path")?));
            }
            Some("--https-redirect-origin") if https_redirect.is_none() => {
                let origin = args
                    .next()
                    .and_then(|origin| origin.into_string().ok())
                    .ok_or("--https-redirect-origin requires an HTTPS origin")?;
                https_redirect = Some(
                    servlet_transport::HttpsRedirect::parse(&origin)
                        .map_err(|error| format!("{error:#}"))?,
                );
            }
            Some("--tls-cert") if tls_cert.is_none() => {
                tls_cert = Some(PathBuf::from(
                    args.next()
                        .ok_or("--tls-cert requires a PEM certificate path")?,
                ));
            }
            Some("--tls-client-ca") if tls_client_ca.is_none() => {
                tls_client_ca = Some(PathBuf::from(
                    args.next().ok_or("--tls-client-ca requires a PEM CA path")?,
                ));
            }
            Some("--tls-key") if tls_key.is_none() => {
                tls_key = Some(PathBuf::from(
                    args.next()
                        .ok_or("--tls-key requires a PEM private key path")?,
                ));
            }
            Some(option) if option.starts_with('-') => {
                return Err(format!("unknown run option {option}"));
            }
            _ if module.is_none() => module = Some(PathBuf::from(arg)),
            _ => return Err("specify one Wasm file and put its arguments after --".into()),
        }
    }

    archive::filesystem::trace_config_sources(trace_config_sources);
    compute::configure(max_cpus);
    network.install()?;
    environment.extend(guest_env.unwrap_or_else(|| {
        std::env::vars_os()
            .filter_map(|(name, value)| {
                let name = name.into_string().ok()?;
                if !archive::guest_environment_name(&name) {
                    return None;
                }
                Some((name, value.into_string().ok()?))
            })
            .collect()
    }));
    let module = module.ok_or_else(crate::cli_config::runtime_help)?;
    let runtime_arguments = unjw::wasm::archive_runtime::management::RUNTIME_ARGUMENTS_ENV;
    environment.retain(|(name, _)| name != runtime_arguments);
    if !vm_arguments.is_empty() {
        let value = serde_json::to_string(&vm_arguments).expect("serialize VM input arguments");
        environment.push((runtime_arguments.to_owned(), value));
    }
    let command_path = launch_path.unwrap_or(&module);
    let class_path = format!(
        "{}java.class.path",
        unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX
    );
    if !environment.iter().any(|(name, _)| *name == class_path) {
        environment.push((class_path, command_path.to_string_lossy().into_owned()));
    }
    if inherit_dirs {
        let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
        let user_dir = format!("{}user.dir", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
        if !environment.iter().any(|(key, _)| *key == user_dir) {
            environment.push((user_dir, cwd.to_string_lossy().into_owned()));
        }
        let root = cwd
            .ancestors()
            .last()
            .ok_or("working directory has no root")?;
        directories.push((root.to_owned(), "/".into()));
    } else {
        processes.directory = directories.first().map(|(host, _)| host.clone());
    }
    if !assertion_arguments.is_empty() {
        use unjw::wasm::archive_runtime::ASSERTION_OPTIONS_ENV;

        let options =
            serde_json::to_string(&assertion_arguments).expect("serialize assertion switches");
        environment.retain(|(name, _)| name != ASSERTION_OPTIONS_ENV);
        environment.push((ASSERTION_OPTIONS_ENV.to_owned(), options));
    }
    let open_cache = || {
        if aot_enabled && !inherit_dirs && processes.programs.is_empty() {
            aot_cache::Cache::open(&directories, cache_dir.as_deref())
        } else {
            None
        }
    };
    let archive = module
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jar") || ext.eq_ignore_ascii_case("war"));
    if session_store.is_some() && (command || !module.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("war"))) {
        return Err("--session-store requires a WAR input. For Wasm, select the store during conversion".into());
    }
    if command && !archive {
        return Err("--command requires a JAR or WAR input".into());
    }
    if command && handler.is_some() {
        return Err("--command cannot be combined with --handler".into());
    }
    let compiled = if archive {
        if invoke.is_some() {
            return Err("--invoke requires a Wasm artifact compiled with --entry".into());
        }
        let version = java_version.unwrap_or_default();
        let wasm = (|| -> anyhow::Result<_> {
            let input = fs::File::open(&module)?;
            let war = module
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("war"));
            let mut properties = archive::launch_properties(&environment);
            properties.extend(archive::command_properties(&module, &trailing));
            let extensions = properties.get("java.ext.dirs").cloned();
            let modified = input.metadata().and_then(|metadata| metadata.modified()).ok();
            let mut archive = BinaryArchive::open_deployment(
                input,
                version,
                war,
                properties,
                &environment.iter().cloned().collect(),
                module_path.is_none().then_some(module.as_path()),
            )?;
            if let Some(time) = modified {
                archive.set_archive_modified(time);
            }
            if !war {
                archive.require_jar_main()?;
            }
            if let Some(dirs) = extensions {
                archive.install_extensions(&dirs)?;
            }
            archive.keep_assertions = keep_assertions;
            archive.session_store = session_store;
            archive.opentelemetry = opentelemetry.unwrap_or(false);
            crate::configure_modules(
                &mut archive,
                &module,
                module_path.as_deref(),
                version,
                preview,
                remap_javax,
                std::mem::take(&mut module_options),
            )?;
            if war && !command {
                return unjw::wasm::compile_binary_web_archive(
                    archive,
                    version,
                    preview,
                    None,
                    remap_javax,
                );
            }
            unjw::wasm::compile_binary_command_with_namespace(
                archive,
                version,
                preview,
                remap_javax,
            )
        })()
        .map_err(|error| format!("{}: {error:#}", module.display()))?;
        Some(wasm)
    } else {
        if opentelemetry.is_some() {
            return Err("OpenTelemetry provider selection requires a JAR or WAR".into());
        }
        if java_version.is_some() || preview {
            return Err("Java version and preview options require a JAR or WAR".into());
        }
        if module_path.is_some() || !module_options.is_empty() {
            return Err("module options require archive conversion".into());
        }
        None
    };
    let read = |path: &Path| -> Result<Vec<u8>, String> {
        let bytes = read(path)?;
        if keep_assertions {
            use unjw::wasm::archive_runtime::STRIPPED_ASSERTIONS_SECTION;
            use wasmparser::{Parser, Payload};
            if Parser::new(0).parse_all(&bytes).any(|payload| {
                matches!(payload, Ok(Payload::CustomSection(s)) if s.name() == STRIPPED_ASSERTIONS_SECTION)
            }) {
                return Err(format!(
                    "{}: Java assertions were stripped. Recompile with --keep-assertions",
                    path.display()
                ));
            }
        }
        Ok(bytes)
    };
    let launch_properties = |enabled: bool, environment: &mut Vec<(String, String)>| {
        use unjw::wasm::{LAUNCH_COMMAND_ENV, LAUNCH_VM_ARGUMENTS_ENV};

        if enabled {
            let guest_command = std::iter::once(command_path.as_os_str())
                .chain(trailing.iter().map(OsString::as_os_str))
                .map(OsStr::to_string_lossy)
                .collect::<Vec<_>>()
                .join(" ");
            environment
                .retain(|(name, _)| name != LAUNCH_COMMAND_ENV && name != LAUNCH_VM_ARGUMENTS_ENV);
            environment.push((LAUNCH_COMMAND_ENV.into(), guest_command));
            environment.push((LAUNCH_VM_ARGUMENTS_ENV.into(), vm_arguments.join(" ")));
        }
    };
    if tls_cert.is_some() != tls_key.is_some() {
        return Err("--tls-cert and --tls-key must be specified together".into());
    }
    if tls_client_ca.is_some() && tls_cert.is_none() {
        return Err("--tls-client-ca requires --tls-cert and --tls-key".into());
    }
    let tls_paths = tls_cert.as_deref().zip(tls_key.as_deref())
        .map(|(cert, key)| (cert, key, tls_client_ca.as_deref()));
    if handler.is_some() && max_locales.is_some() {
        return Err("--max-locales requires a binary Servlet deployment".into());
    }
    if handler.is_some() && context_path.is_some() {
        return Err("--context-path requires a binary Servlet deployment".into());
    }
    let mut app = match compiled {
        Some(bytes) => bytes,
        None => read(&module)?,
    };
    let desktop = unjw::wasm::archive_runtime::DESKTOP_SECTION;
    if memchr::memmem::find(&app, desktop.as_bytes()).is_some()
        && binary_servlet::section(&app, desktop).is_some()
    {
        return Err("desktop GUI rendering is not implemented yet".into());
    }
    let display = browser::entry(&app).map_err(|e| e.to_string())?;
    let otlp = otlp_endpoint.as_deref().map(|s| otlp::Endpoint::parse(s, &app)).transpose()?;
    if otlp.is_some() && (display.is_some() || handler.is_some()) {
        return Err("--otlp-endpoint requires a Java command or Servlet deployment".into());
    }
    let web = display.is_some() || handler.is_some() || is_web_deployment(&app);
    if web {
        if !trailing.is_empty() || invoke.is_some() || !processes.programs.is_empty() {
            return Err(
                "Web deployments do not accept guest arguments, --invoke or --allow-process".into(),
            );
        }
    } else if addr.is_some()
        || context_path.is_some()
        || max_locales.is_some()
        || realm.is_some()
        || https_redirect.is_some()
        || tls_paths.is_some()
    {
        return Err("server options require a Web deployment".into());
    }
    if let Some(handler) = handler {
        if !preloads.is_empty() {
            return Err("--module for web execution requires a split Servlet deployment".into());
        }
        if tls_paths.is_some() {
            return Err("--tls-cert and --tls-key require a binary Servlet deployment".into());
        }
        if https_redirect.is_some() {
            return Err("--https-redirect-origin requires a binary Servlet deployment".into());
        }
        if realm.is_some() {
            return Err("--realm requires a Servlet deployment".into());
        }
        let bytes =
            unjw::wasm::http_component(&app, &handler).map_err(|error| error.to_string())?;
        launch_properties(
            unjw::wasm::uses_vm_launch_properties(&bytes),
            &mut environment,
        );
        return serve_embedded(
            &bytes,
            Default::default(),
            addr.as_deref(),
            "",
            None,
            &directories,
            &environment,
            None,
            None,
            None,
            None,
            open_cache().as_ref(),
        )
        .map(|()| ExitCode::SUCCESS);
    } else if web {
        let bytes = app;
        if let Some(entry) = display {
            if !preloads.is_empty()
                || max_locales.is_some()
                || context_path.is_some()
                || tls_paths.is_some()
                || https_redirect.is_some()
                || realm.is_some()
            {
                return Err(
                    "browser display does not support Servlet, TLS or split-module options".into(),
                );
            }
            launch_properties(
                unjw::wasm::uses_vm_launch_properties(&bytes),
                &mut environment,
            );
            let cache = open_cache();
            return browser::serve(
                bytes,
                module,
                entry,
                addr.as_deref(),
                directories,
                environment,
                cache,
            )
            .map(|()| ExitCode::SUCCESS)
            .map_err(|e| format!("browser display: {e:#}"));
        }
        let libraries =
            split::Libraries::open(&bytes, &module, &preloads).map_err(|e| format!("{e:#}"))?;
        if !preloads.is_empty() && libraries.is_empty() {
            return Err("--module for web execution requires a split deployment".into());
        }
        let core = unjw::wasm::binary_servlet_component_core(&bytes);
        launch_properties(
            unjw::wasm::uses_vm_launch_properties(core.unwrap_or(&bytes)),
            &mut environment,
        );
        let binary = core.is_some() || binary_servlet::routes(&bytes).is_some();
        if !binary && max_locales.is_some() {
            return Err("--max-locales requires a binary Servlet deployment".into());
        }
        if !binary && context_path.is_some() {
            return Err("--context-path requires a binary Servlet deployment".into());
        }
        if !binary && tls_paths.is_some() {
            return Err("--tls-cert and --tls-key require a binary Servlet deployment".into());
        }
        if !binary && https_redirect.is_some() {
            return Err("--https-redirect-origin requires a binary Servlet deployment".into());
        }
        if realm.is_some() && !binary && !unjw::wasm::is_servlet_component(&bytes) {
            return Err("--realm requires a Servlet deployment".into());
        }
        return serve_embedded(
            &bytes,
            libraries,
            addr.as_deref(),
            context_path.as_deref().unwrap_or_default(),
            max_locales,
            &directories,
            &environment,
            realm.as_deref(),
            https_redirect,
            tls_paths,
            otlp,
            open_cache().as_ref(),
        )
        .map(|()| ExitCode::SUCCESS);
    }

    if wasmparser::Parser::is_component(&app) {
        if !processes.programs.is_empty() {
            return Err("--allow-process requires an embedded Java archive command".into());
        }
        let shared = unjw::wasm::is_shared_component(&app);
        let needs_linking = shared || !preloads.is_empty();
        if needs_linking {
            let dependencies = preloads
                .iter()
                .map(|(name, path)| Ok((name.as_str(), read(path)?)))
                .collect::<Result<Vec<_>, String>>()?;
            let dependencies: Vec<_> = dependencies
                .iter()
                .map(|(name, bytes)| (*name, bytes.as_slice()))
                .collect();
            app = if shared {
                unjw::wasm::link_shared_components(&app, &dependencies)
            } else {
                unjw::wasm::link_components(&app, &dependencies)
            }
            .map_err(|error| error.to_string())?;
        }
        launch_properties(
            unjw::wasm::uses_vm_launch_properties(&app),
            &mut environment,
        );
        return run_command(otlp, |_| component_host::run(
            &app,
            &module,
            invoke.as_deref(),
            &trailing,
            &directories,
            &environment,
            open_cache().as_ref(),
        ));
    }
    browser::headless(&mut environment, true);
    let mut inputs = core_host::Preloads::new(&preloads);
    let needs_launch_properties = inputs.inspect(&app);
    launch_properties(needs_launch_properties, &mut environment);
    if !processes.programs.is_empty() && !inputs.has_runtime(&app) {
        return Err("--allow-process requires an embedded Java archive command".into());
    }
    run_command(otlp, |sender| {
        inputs.telemetry = sender;
        core_host::run(
            &app,
            &module,
            command_path,
            invoke.as_deref(),
            &trailing,
            &directories,
            &environment,
            &processes,
            inputs,
            open_cache().as_ref(),
        )
    })
}

#[cfg(feature = "compiler")]
fn run_command(
    endpoint: Option<otlp::Endpoint>,
    run: impl FnOnce(Option<otlp::Sender>) -> anyhow::Result<()>,
) -> Result<ExitCode, String> {
    let start = endpoint.as_ref().map(|_| otlp::Start::now());
    let (sender, task) = endpoint.clone().map(|ep| {
        wasmtime_wasi::runtime::in_tokio(async { ep.start() })
    }).unzip();
    let status = embedded_status(run(sender));
    if let Some((endpoint, start)) = endpoint.zip(start) {
        endpoint.command(start, !status.as_ref().is_ok_and(|code| *code == ExitCode::SUCCESS));
    }
    if let Some(task) = task {
        wasmtime_wasi::runtime::in_tokio(otlp::flush(task));
    }
    status
}

fn embedded_status(result: anyhow::Result<()>) -> Result<ExitCode, String> {
    match result {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(error) => match error.downcast_ref::<wasmtime_wasi::I32Exit>() {
            Some(exit) => Ok(ExitCode::from(exit.0 as u8)),
            None => Err(format!("Wasmtime run failed: {error:#}")),
        },
    }
}

fn engine(scheduler: bool) -> anyhow::Result<wasmtime::Engine> {
    archive_engine(scheduler, false)
}

fn archive_engine(scheduler: bool, java_traces: bool) -> anyhow::Result<wasmtime::Engine> {
    let mut config = wasmtime::Config::new();
    config.wasm_gc(true);
    // Weak references in the runtime require the copying collector. Starting
    // with a 32 MiB virtual GC heap avoids repeated small-heap copy thrashing
    // on allocating workloads while keeping RSS compact and leaving
    // short-lived / low-allocation apps unaffected via OS demand paging.
    config.collector(wasmtime::Collector::Copying);
    config.gc_heap_initial_size(32 * 1024 * 1024);
    if scheduler {
        config.wasm_stack_switching(true);
    }
    if java_traces {
        // The Java depth counts visible frames, excluding generated Wasm helpers.
        config.wasm_backtrace_max_frames(std::num::NonZeroUsize::new(4096));
    }
    wasmtime::Engine::new(&config).map_err(Into::into)
}

#[cfg(feature = "compiler")]
fn is_web_deployment(bytes: &[u8]) -> bool {
    use wasmparser::{Parser, Payload};
    if Parser::is_core_wasm(bytes) {
        return memchr::memmem::find(
            bytes,
            unjw::wasm::archive_runtime::SERVLET_SECTION.as_bytes(),
        )
        .is_some()
            && binary_servlet::routes(bytes).is_some();
    }
    if !Parser::is_component(bytes) {
        return false;
    }
    if unjw::wasm::is_servlet_component(bytes) {
        return true;
    }
    // Only public HTTP handlers select server mode, never nested components.
    let mut depth = 0;
    for payload in Parser::new(0).parse_all(bytes).map_while(Result::ok) {
        match payload {
            Payload::ComponentSection { .. } | Payload::ModuleSection { .. } => depth += 1,
            Payload::End(_) if depth > 0 => depth -= 1,
            Payload::ComponentExportSection(exports) if depth == 0 => {
                if exports
                    .into_iter()
                    .flatten()
                    .any(|e| e.name.name.split('@').next() == Some("wasi:http/incoming-handler"))
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

pub(super) fn is_listen_option(option: &str) -> bool {
    option == "--listen" || option.starts_with("--listen=")
}

fn parse_listen(
    option: &str,
    args: &mut impl Iterator<Item = OsString>,
    addr: &mut Option<OsString>,
) -> Result<(), String> {
    if addr.is_some() {
        return Err("specify --listen only once".into());
    }
    let value = option
        .strip_prefix("--listen=")
        .map(OsString::from)
        .or_else(|| args.next());
    *addr = Some(
        value
            .filter(|s| !s.is_empty() && !s.as_encoded_bytes().starts_with(b"-"))
            .ok_or("--listen requires an address")?,
    );
    Ok(())
}

fn parse_max_locales(value: Option<std::ffi::OsString>) -> Result<i32, String> {
    value
        .and_then(|count| count.into_string().ok()?.parse::<i32>().ok())
        .filter(|&count| count >= -1)
        .ok_or_else(|| "--max-locales requires a non-negative integer or -1".into())
}

fn serve_embedded(
    bytes: &[u8],
    libraries: split::Libraries,
    addr: Option<&OsStr>,
    context_path: &str,
    max_locales: Option<i32>,
    directories: &[(PathBuf, String)],
    environment: &[(String, String)],
    realm: Option<&Path>,
    https_redirect: Option<servlet_transport::HttpsRedirect>,
    tls_paths: Option<(&Path, &Path, Option<&Path>)>,
    otlp: Option<otlp::Endpoint>,
    cache: Option<&aot_cache::Cache>,
) -> Result<(), String> {
    let addr = addr.unwrap_or_else(|| OsStr::new("0.0.0.0:8080"));
    let addr = addr.to_str().ok_or("serve address must be UTF-8")?;
    let realm = realm
        .map(servlet_realm::Realm::read)
        .transpose()
        .map_err(|error| format!("{error:#}"))?
        .unwrap_or_default();
    let tls = tls_paths
        .map(|(certificate, key, ca)| servlet_tls::Tls::load(certificate, key, ca))
        .transpose()
        .map_err(|error| format!("{error:#}"))?;
    servlet_host::serve(
        bytes,
        libraries,
        addr,
        context_path,
        max_locales,
        directories,
        environment,
        realm,
        https_redirect,
        tls,
        otlp,
        cache,
    )
    .map_err(|error| format!("Wasmtime serve failed: {error:#}"))
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
struct Temporary(PathBuf);

#[cfg(test)]
impl Temporary {
    fn create(bytes: &[u8]) -> std::io::Result<Self> {
        for attempt in 0.. {
            let path =
                std::env::temp_dir().join(format!("unjw-{}-{attempt}.wasm", std::process::id()));
            let mut file = match fs::File::create_new(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            let artifact = Self(path);
            file.write_all(bytes)?;
            return Ok(artifact);
        }
        unreachable!()
    }
}

#[cfg(test)]
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
