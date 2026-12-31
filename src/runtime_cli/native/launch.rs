//! Runtime for an immutable, trusted native image. There is no path-based
//! deserialization, cache lookup or fallback to a Wasm compiler.
use super::*;
use crate::runtime_cli::{self, archive, binary_servlet, core_host};
use anyhow::{Context, Result, ensure};
use archive::class_linkage::Binders;
use std::{ffi::OsString, path::PathBuf, process::ExitCode};
use wasmtime::{Engine, Store};

type Entry = fn(&'static Application) -> Result<ExitCode, String>;

enum Bindings {
    Archive(
        Binders<archive::Runtime>,
        archive::Selected<archive::Runtime>,
    ),
    Command(
        Binders<core_host::Host>,
        archive::Selected<core_host::Host>,
        Systems,
        bool,
    ),
    Servlet(
        Binders<binary_servlet::Host>,
        archive::Selected<binary_servlet::Host>,
    ),
}

pub struct Application {
    metadata: &'static [u8],
    code: &'static [u8],
    bindings: Bindings,
    entry: Entry,
}

impl Application {
    /// # Safety
    /// The code stream must contain only unmodified Wasmtime serializations
    /// produced by the corresponding unjw packager.
    pub const unsafe fn new(
        metadata: &'static [u8],
        code: &'static [u8],
        selection: &[u8],
    ) -> Self {
        assert!(selection.len() == SERVICES + archive::SERVICE_COUNT);
        let (bindings, entry) = if selection[SERVLET] != 0 {
            (
                Bindings::Servlet(
                    Binders::select(selection[CLASS_LINKAGE]),
                    archive::select(selection, SERVICES),
                ),
                serve as Entry,
            )
        } else if selection[COMMAND_HOST] == 0 {
            // The selected entry never constructs or drops a core_host::Host.
            (
                Bindings::Archive(
                    Binders::select(selection[CLASS_LINKAGE]),
                    archive::select(selection, SERVICES),
                ),
                command::<false> as Entry,
            )
        } else {
            (
                Bindings::Command(
                    Binders::select(selection[CLASS_LINKAGE]),
                    archive::select(selection, SERVICES),
                    systems(selection),
                    selection[PROCESS_EXIT] != 0,
                ),
                command::<true> as Entry,
            )
        };
        Self {
            metadata,
            code,
            bindings,
            entry,
        }
    }

    pub fn run(&'static self) -> ExitCode {
        (self.entry)(self).unwrap_or_else(|error| {
            eprintln!("{error}");
            ExitCode::FAILURE
        })
    }
}

#[derive(Clone, Copy)]
pub(in crate::runtime_cli) struct Cache(&'static Application);

fn next_image<'a>(stream: &mut &'a [u8]) -> Option<&'a [u8]> {
    let size = u64::from_le_bytes(stream.split_off(..8)?.try_into().ok()?);
    stream.split_off(..usize::try_from(size).ok()?)
}

pub(in crate::runtime_cli) fn module(
    engine: &Engine,
    bytes: &[u8],
    cache: Option<&Cache>,
) -> wasmtime::Result<Module> {
    let Some(Cache(app)) = cache else {
        wasmtime::bail!("missing embedded application");
    };
    wasmtime::ensure!(
        std::ptr::eq(bytes, app.metadata),
        "runtime compilation is unavailable"
    );
    let mut stream = app.code;
    let image =
        next_image(&mut stream).ok_or_else(|| wasmtime::format_err!("missing application code"))?;
    // SAFETY: the constructor requires trusted, immutable Wasmtime output.
    unsafe { Module::deserialize(engine, image) }
}

pub(in crate::runtime_cli) fn component(
    _: &Engine,
    _: &[u8],
    _: Option<&Cache>,
) -> wasmtime::Result<wasmtime::component::Component> {
    wasmtime::bail!("native deployments use core modules")
}

impl Cache {
    pub(in crate::runtime_cli) fn bind_helpers<T: 'static>(
        &self,
        store: &mut Store<T>,
        linker: &mut Linker<T>,
        module: &Module,
    ) -> Result<()> {
        let mut stream = self.0.code;
        next_image(&mut stream).context("missing application code")?;
        for helper in helpers(module) {
            let image = next_image(&mut stream).context("missing native helper")?;
            // SAFETY: same provenance as the main image, with boundaries
            // written by the packager, never supplied by the guest.
            let compiled = unsafe { Module::deserialize(linker.engine(), image)? };
            let instance = wasmtime::Instance::new(&mut *store, &compiled, &[])?;
            match helper {
                Helper::Registry => {
                    linker.instance(&mut *store, foreign_upcalls::MODULE, instance)?;
                }
                Helper::Function { name, export } => {
                    let function = instance
                        .get_func(&mut *store, export)
                        .context("missing native helper export")?;
                    linker.define(&mut *store, MODULE, name, function)?;
                }
            }
        }
        ensure!(stream.is_empty(), "unexpected trailing native code");
        Ok(())
    }

    pub(in crate::runtime_cli) fn bind_servlet(
        &self,
        store: &mut Store<binary_servlet::Host>,
        linker: &mut Linker<binary_servlet::Host>,
        module: &Module,
    ) -> Result<()> {
        let Bindings::Servlet(classes, _) = &self.0.bindings else {
            anyhow::bail!("expected a Servlet image");
        };
        self.bind_helpers(store, linker, module)?;
        classes.install(store, binary_servlet::runtime, None, linker, module)
    }

    pub(in crate::runtime_cli) fn link_servlet(
        &self,
        linker: &mut Linker<binary_servlet::Host>,
    ) -> Result<()> {
        let Bindings::Servlet(_, services) = &self.0.bindings else {
            anyhow::bail!("expected a Servlet image");
        };
        link_servlet_services(linker, services)
    }
}

fn command<const SYSTEM_HOST: bool>(app: &'static Application) -> Result<ExitCode, String> {
    let mut args = std::env::args_os();
    let program = PathBuf::from(args.next().unwrap_or_default());
    let args: Vec<_> = args.collect();
    let mut env = vec![(
        format!(
            "{}java.class.path",
            unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX
        ),
        program.to_string_lossy().into_owned(),
    )];
    let desktop =
        binary_servlet::section(app.metadata, unjw::wasm::archive_runtime::DESKTOP_SECTION)
            .is_some();
    env.push((
        format!(
            "{}java.awt.headless",
            unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX
        ),
        (!desktop).to_string(),
    ));
    let command = std::iter::once(program.as_os_str())
        .chain(args.iter().map(OsString::as_os_str))
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    env.push((unjw::wasm::LAUNCH_COMMAND_ENV.into(), command));
    env.push((unjw::wasm::LAUNCH_VM_ARGUMENTS_ENV.into(), String::new()));
    runtime_cli::embedded_status(start::<SYSTEM_HOST>(app, &program, &args, &env))
}

fn start<const SYSTEM_HOST: bool>(
    app: &'static Application,
    program: &std::path::Path,
    args: &[OsString],
    env: &[(String, String)],
) -> Result<()> {
    let cache = Cache(app);
    let engine = runtime_cli::archive_engine(
        unjw::wasm::uses_thread_scheduler(app.metadata),
        archive::stack_trace::section(app.metadata).is_some(),
    )?;
    if SYSTEM_HOST {
        let Bindings::Command(classes, services, system, exit) = &app.bindings else {
            anyhow::bail!("expected a system command image");
        };
        let mut linker = Linker::new(&engine);
        link_command(&mut linker, services, system, *exit, true)?;
        let host = core_host::host(
            program,
            args,
            &[],
            env,
            &Default::default(),
            app.metadata,
            Some(&cache),
        )?;
        execute(
            cache,
            classes,
            linker,
            host,
            core_host::runtime,
            Some(core_host::wasi),
        )
    } else {
        let Bindings::Archive(classes, services) = &app.bindings else {
            anyhow::bail!("expected an archive command image");
        };
        let mut linker = Linker::new(&engine);
        link_selected(&mut linker, services, |runtime| runtime, None, |_| None)?;
        let runtime =
            archive::Runtime::command(app.metadata, program, args, env, Vec::new(), Some(&cache))?;
        execute(cache, classes, linker, runtime, |runtime| runtime, None)
    }
}

fn execute<T: 'static>(
    cache: Cache,
    classes: &Binders<T>,
    mut linker: Linker<T>,
    mut host: T,
    runtime: fn(&mut T) -> &mut archive::Runtime,
    wasi: Option<fn(&mut T) -> &mut wasmtime_wasi::p1::WasiP1Ctx>,
) -> Result<()> {
    let bytes = cache.0.metadata;
    let (module, elapsed) = archive::compile_module(linker.engine(), bytes, Some(&cache));
    let module = module?;
    runtime(&mut host).register_module_metadata(&module, bytes, elapsed)?;
    let _java = runtime(&mut host).enter_java();
    let mut store = Store::new(linker.engine(), host);
    cache.bind_helpers(&mut store, &mut linker, &module)?;
    classes.install(&mut store, runtime, wasi, &mut linker, &module)?;
    let instance = linker.instantiate(&mut store, &module)?;
    core_host::invoke_entry(store, instance, runtime, None, &[])
}

fn serve(app: &'static Application) -> Result<ExitCode, String> {
    let mut args = std::env::args_os().skip(1);
    let mut network = runtime_cli::network::Access::default();
    let mut addr = None;
    let mut context = String::new();
    let mut max_accept_languages = None;
    let mut https_redirect = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some(option) if runtime_cli::is_listen_option(option) => {
                runtime_cli::parse_listen(option, &mut args, &mut addr)?;
            }
            Some(option @ ("--allow-incoming" | "--allow-outgoing")) => {
                let spec = args.next().ok_or_else(|| format!("{option} requires HOST[:PORT] or CIDR"))?;
                network.add(option, spec.to_str().ok_or_else(|| format!("{option} requires UTF-8"))?)?;
            }
            Some("--trace-config-sources") => archive::filesystem::trace_config_sources(true),
            Some("--ipp-uri") => archive::ipp::configure(args.next())?,
            Some("--https-redirect-origin") if https_redirect.is_none() => {
                https_redirect = Some(runtime_cli::parse_https_redirect(args.next())?);
            }
            Some("--max-accept-languages") if max_accept_languages.is_none() => {
                max_accept_languages = Some(runtime_cli::parse_max_accept_languages(args.next())?);
            }
            Some("--context-path") => {
                context = args
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or("--context-path requires a path")?;
                if context == "/" {
                    context.clear();
                }
                if !runtime_cli::servlet_path::valid_context(&context) {
                    return Err("invalid context path".into());
                }
            }
            Some("--help" | "-h") => {
                println!(
                    "Usage: <server> [--trace-config-sources] [--ipp-uri URI] [--listen ADDRESS] [--context-path PATH] [--max-accept-languages COUNT] [--https-redirect-origin ORIGIN]"
                );
                return Ok(ExitCode::SUCCESS);
            }
            _ => return Err(format!("unknown server option {}", arg.to_string_lossy())),
        }
    }
    network.install()?;
    runtime_cli::serve_embedded(
        app.metadata,
        Default::default(),
        addr.as_deref(),
        &context,
        max_accept_languages,
        &[],
        &[],
        None,
        https_redirect,
        None,
        None,
        Some(&Cache(app)),
    )
    .map(|()| ExitCode::SUCCESS)
}
