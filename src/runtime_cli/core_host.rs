//! Embedded Wasmtime execution for core modules that use Java runtime services.

mod descriptor_aliases;

use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, OsString},
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, Weak},
};

use anyhow::{Context, Result, bail};
use unjw::wasm::foreign_upcalls;
use wasmtime::{Caller, Extern, Linker, Store, Val, ValType};
use wasmtime_wasi::{
    WasiCtx,
    filesystem::{Descriptor, WasiFilesystemView},
    p1::WasiP1Ctx,
};

use super::file_channel::{copy as file_copy, direct};
use super::{
    checksum, container_metrics, file_locks, finalization, heap, native_memory, network, signals,
    terminal_echo, timezone, unix_filesystem, zip_stream,
};

pub(super) struct Host {
    archive: super::archive::Runtime,
    wasi: WasiP1Ctx,
    container_metrics: Option<container_metrics::Snapshot>,
    network: network::Network,
    datagrams: super::datagrams::Datagrams,
    timezone: timezone::Output,
    native_memory: native_memory::Memory,
    file_locks: file_locks::Locks,
    direct_files: direct::Files,
    zip_streams: zip_stream::Streams,
    terminal_echo: terminal_echo::Echo,
    files_before_open: HashSet<u32>,
    opened_files: HashMap<i32, (u32, Weak<File>)>,
    descriptor_aliases: descriptor_aliases::Aliases,
}

#[cfg(feature = "compiler")]
#[derive(Default)]
pub(super) struct ModuleFlags {
    pub scheduler: bool,
    pub process_exit: bool,
    pub traces: bool,
}

#[cfg(feature = "compiler")]
impl ModuleFlags {
    pub fn observe(&mut self, payload: &wasmparser::Payload<'_>, core: bool) {
        use unjw::wasm;
        use wasmparser::Payload;
        match payload {
            Payload::ImportSection(section) if !self.scheduler => {
                self.scheduler = section
                    .clone()
                    .into_imports()
                    .flatten()
                    .any(|item| wasm::scheduler_import(item.module));
            }
            Payload::CustomSection(section) => match section.name() {
                wasm::THREAD_SCHEDULER_MARKER => self.scheduler = true,
                wasm::CORE_EXIT_MARKER if core => self.process_exit = true,
                wasm::archive_runtime::stack_trace::SECTION if core => self.traces = true,
                _ => {}
            },
            _ => {}
        }
    }

    fn include(&mut self, bytes: &[u8]) {
        let core = wasmparser::Parser::is_core_wasm(bytes);
        for payload in wasmparser::Parser::new(0)
            .parse_all(bytes)
            .map_while(std::result::Result::ok)
        {
            self.observe(&payload, core);
            if self.scheduler && self.process_exit && self.traces {
                break;
            }
        }
    }
}

pub(super) fn requires_runtime(bytes: &[u8]) -> bool {
    use wasmparser::{Parser, Payload};
    Parser::is_core_wasm(bytes)
        && Parser::new(0)
            .parse_all(bytes)
            .map_while(std::result::Result::ok)
            .any(|payload| match payload {
                Payload::ImportSection(section) => section.into_imports().flatten().any(|item| {
                    unjw::wasm::scheduler_import(item.module)
                        || matches!(
                            item.module,
                            unjw::wasm::archive_runtime::MODULE
                                | unix_filesystem::CORE_MODULE
                                | heap::CORE_MODULE
                                | finalization::MODULE
                                | network::CORE_MODULE
                                | timezone::CORE_MODULE
                                | checksum::CORE_MODULE
                                | zip_stream::CORE_MODULE
                                | native_memory::CORE_MODULE
                                | super::file_channel::CORE_MODULE
                                | direct::CORE_MODULE
                                | file_copy::CORE_MODULE
                                | file_locks::CORE_MODULE
                                | native_memory::MAPPED_MODULE
                                | native_memory::METRICS_MODULE
                                | native_memory::PERF_MODULE
                                | container_metrics::CORE_MODULE
                                | foreign_upcalls::MODULE
                                | terminal_echo::CORE_MODULE
                                | unjw::wasm::signals::MODULE
                        )
                }),
                Payload::CustomSection(section) => {
                    matches!(
                        section.name(),
                        unjw::wasm::archive_runtime::COMMAND_SECTION
                            | unjw::wasm::split::SECTION
                            | unjw::wasm::THREAD_SCHEDULER_MARKER
                            | unjw::wasm::CORE_EXIT_MARKER
                    )
                }
                _ => false,
            })
}

// Reuse the bytes inspected for launch properties when linking preloads.
pub(super) struct Preloads<'a> {
    #[cfg(feature = "compiler")]
    pub(super) telemetry: Option<super::otlp::Sender>,
    pub(super) signing_keys: super::signing::Keys,
    #[cfg(feature = "compiler")]
    pub(super) display: Option<super::browser::Display>,
    paths: &'a [(String, PathBuf)],
    inspected: HashMap<&'a str, Vec<u8>>,
}

impl<'a> Preloads<'a> {
    pub fn new(paths: &'a [(String, PathBuf)]) -> Self {
        Self {
            #[cfg(feature = "compiler")]
            display: None,
            #[cfg(feature = "compiler")]
            telemetry: None,
            signing_keys: Default::default(),
            paths,
            inspected: HashMap::new(),
        }
    }

    pub fn inspect(&mut self, core: &[u8]) -> bool {
        let mut properties = unjw::wasm::uses_vm_launch_properties(core);
        for (name, path) in self.paths {
            // Leave read errors to the loader with its original context.
            if let Ok(bytes) = std::fs::read(path) {
                properties = properties || unjw::wasm::uses_vm_launch_properties(&bytes);
                self.inspected.insert(name, bytes);
            }
        }
        properties
    }

    pub fn has_runtime(&self, core: &[u8]) -> bool {
        requires_runtime(core) || self.inspected.values().any(|bytes| requires_runtime(bytes))
    }
}

pub(super) fn runtime(host: &mut Host) -> &mut super::archive::Runtime {
    &mut host.archive
}

pub(super) fn wasi(host: &mut Host) -> &mut WasiP1Ctx {
    &mut host.wasi
}

mod system;
#[cfg(feature = "compiler")]
pub(super) use system::SYSTEM_NAMES;
pub(super) use system::{System, SYSTEM_GROUPS};

#[cfg(feature = "compiler")]
pub(super) fn link_system(linker: &mut Linker<Host>, process_exit: bool) -> Result<()> {
    for register in SYSTEM_GROUPS {
        register(linker, process_exit)?;
    }
    Ok(())
}

pub(super) fn host(
    path: &Path,
    arguments: &[OsString],
    directories: &[(PathBuf, String)],
    environment: &[(String, String)],
    processes: &super::archive::process::Capabilities,
    bytes: &[u8],
    cache: Option<&super::aot_cache::Cache>,
) -> Result<Host> {
    let argv: Vec<_> = std::iter::once(path.as_os_str())
        .chain(arguments.iter().map(OsString::as_os_str))
        .map(OsStr::to_string_lossy)
        .collect();
    let mut builder = WasiCtx::builder();
    super::network::configure_wasi(&mut builder);
    builder.inherit_stdio().args(&argv).envs(environment);
    super::preopen_directories(&mut builder, directories)?;
    let datagrams = super::datagrams::Datagrams::for_command(&mut builder);
    let mut wasi = builder.build_p1();
    let mounts = unix_filesystem::mounts(&mut wasi)?;
    let mut archive =
        super::archive::Runtime::command(bytes, path, arguments, environment, mounts, cache)?;
    archive.signals = signals::Signals::for_command();
    archive.share_command_streams(&datagrams);
    archive.processes = processes.clone();
    Ok(Host {
        archive,
        wasi,
        container_metrics: None,
        network: network::Network::default(),
        datagrams,
        timezone: timezone::Output::default(),
        native_memory: native_memory::Memory::default(),
        file_locks: file_locks::Locks::default(),
        direct_files: direct::Files::default(),
        zip_streams: zip_stream::Streams::default(),
        terminal_echo: terminal_echo::Echo::for_inherited_stdin(),
        files_before_open: HashSet::new(),
        opened_files: HashMap::new(),
        descriptor_aliases: descriptor_aliases::Aliases::default(),
    })
}

#[cfg(feature = "compiler")]
fn imports_process_start(bytes: &[u8]) -> bool {
    use unjw::wasm::archive_runtime::{Import, MODULE};
    wasmparser::Parser::new(0).parse_all(bytes).any(|payload| {
        let Ok(wasmparser::Payload::ImportSection(section)) = payload else {
            return false;
        };
        section.into_imports().flatten().any(|item| {
            item.module == MODULE
                && (item.name == Import::ProcessStartRedirected.name()
                    || item.name == Import::ProcessStartStage.name())
        })
    })
}

#[cfg(feature = "compiler")]
pub(super) fn run(
    bytes: &[u8],
    path: &Path,
    launch_path: &Path,
    invoke: Option<&OsStr>,
    arguments: &[OsString],
    directories: &[(PathBuf, String)],
    environment: &[(String, String)],
    processes: &super::archive::process::Capabilities,
    mut inputs: Preloads<'_>,
    cache: Option<&super::aot_cache::Cache>,
) -> Result<()> {
    #[cfg(feature = "compiler")]
    let display = inputs.display.take();
    let (libraries, preloads) = {
        let libraries =
            super::split::Libraries::open_inspected(bytes, path, inputs.paths, &mut inputs.inspected)?;
        let preloads = if libraries.is_empty() {
            inputs.paths
        } else {
            &[]
        };
        let preloads = preloads
            .iter()
            .map(|(name, path)| {
                let bytes = match inputs.inspected.remove(name.as_str()) {
                    Some(bytes) => bytes,
                    None => std::fs::read(path)
                        .with_context(|| format!("reading Wasm module {}", path.display()))?,
                };
                Ok((name, bytes))
            })
            .collect::<Result<Vec<_>>>()?;
        (libraries, preloads)
    };
    let mut flags = ModuleFlags::default();
    flags.include(bytes);
    for (_, preload) in &preloads {
        flags.include(preload);
    }
    // A host subprocess can write outside guest mounts, including the AOT cache.
    let cache = cache.filter(|_| {
        !processes.unrestricted || !std::iter::once(bytes)
            .chain(preloads.iter().map(|(_, b)| b.as_slice()))
            .chain(libraries.modules.iter().map(|(_, b)| b.as_slice()))
            .any(imports_process_start)
    });
    let engine = super::archive_engine(flags.scheduler, flags.traces)?;
    let (module, compilation) = super::archive::compile_module(&engine, bytes, cache);
    let module = module?;
    let mut linker = Linker::new(&engine);
    {
        super::archive::link(&mut linker, runtime, Some(wasi))?;
        link_system(&mut linker, flags.process_exit)?;
    }
    let host = host(
        launch_path,
        arguments,
        directories,
        environment,
        processes,
        bytes,
        cache,
    )?;
    #[cfg(feature = "compiler")]
    let host = {
        let mut host = host;
        host.archive.telemetry = inputs.telemetry;
        host.archive.signing_keys = inputs.signing_keys;
        // Browser sessions share the HTTP process, including its signal handlers.
        if display.is_some() {
            host.archive.signals = signals::Signals::default();
        }
        host.archive.display = display.map(std::sync::Arc::new);
        host
    };
    let mut store = Store::new(&engine, host);
    store
        .data_mut()
        .archive
        .register_module_metadata(&module, bytes, compilation)?;
    let dependencies = preloads
        .into_iter()
        .map(|(name, bytes)| {
            let (module, compilation) = super::archive::compile_module(&engine, &bytes, cache);
            let module = module?;
            store
                .data_mut()
                .archive
                .register_module_metadata(&module, &bytes, compilation)?;
            Ok((name, module))
        })
        .collect::<Result<Vec<_>>>()?;
    let _java = store.data().archive.enter_java();
    {
        if std::iter::once(&module)
            .chain(dependencies.iter().map(|(_, module)| module))
            .any(|module| {
                module
                    .imports()
                    .any(|import| import.module() == foreign_upcalls::MODULE)
            })
        {
            let (registry, compilation) =
                super::archive::compile_module(&engine, &foreign_upcalls::registry(), cache);
            let registry = registry?;
            store.data_mut().archive.record_compilation(compilation);
            let instance = linker.instantiate(&mut store, &registry)?;
            store.data_mut().archive.record_native_image(&registry);
            linker.instance(&mut store, foreign_upcalls::MODULE, instance)?;
        }
        for (name, dependency) in dependencies {
            super::archive::bind_class_linkage(
                &mut store,
                |host| &mut host.archive,
                Some(|host| &mut host.wasi),
                &mut linker,
                &dependency,
            )?;
            linker.module(&mut store, name, &dependency)?;
        }
        super::archive::bind_class_linkage(
            &mut store,
            |host| &mut host.archive,
            Some(|host| &mut host.wasi),
            &mut linker,
            &module,
        )?;
    }
    let instance = linker.instantiate(&mut store, &module)?;
    libraries.bind(&mut store, &mut linker, instance, cache, |host| {
        &mut host.archive
    })?;
    invoke_entry(store, instance, runtime, invoke, arguments)
}

pub(super) fn invoke_entry<T: 'static>(
    mut store: Store<T>,
    instance: wasmtime::Instance,
    runtime: fn(&mut T) -> &mut super::archive::Runtime,
    invoke: Option<&OsStr>,
    arguments: &[OsString],
) -> Result<()> {
    super::archive::bind_archive_resolvers(&mut store, instance, runtime);
    if invoke.is_some()
        && let Ok(initialize) = instance.get_typed_func::<(), ()>(&mut store, "_initialize")
    {
        initialize.call(&mut store, ())?;
    }
    let entry = invoke
        .unwrap_or(OsStr::new("_start"))
        .to_str()
        .context("entry point must be UTF-8")?;
    let function = instance
        .get_func(&mut store, entry)
        .with_context(|| format!("no core function named {entry}"))?;
    let ty = function.ty(&store);
    let mut params = Vec::new();
    if invoke.is_some() {
        if ty.params().len() != arguments.len() {
            bail!("{entry} expects {} arguments", ty.params().len());
        }
        for (value, ty) in arguments.iter().zip(ty.params()) {
            let value = value.to_str().context("export arguments must be UTF-8")?;
            params.push(match ty {
                ValType::I32 => Val::I32(value.parse()?),
                ValType::I64 => Val::I64(value.parse()?),
                ValType::F32 => Val::F32(value.parse::<f32>()?.to_bits()),
                ValType::F64 => Val::F64(value.parse::<f64>()?.to_bits()),
                _ => bail!("unsupported core argument type {ty}"),
            });
        }
    }
    let mut results = vec![Val::I32(0); ty.results().len()];
    let counters = super::host_calls::Counters::load(&mut store, instance);
    let called = function.call(&mut store, &params, &mut results);
    if let Some(mut counters) = counters {
        counters.report(&mut store);
    }
    super::archive::report_gc(&mut store, runtime);
    called?;
    for result in results {
        match result {
            Val::I32(value) => println!("{value}"),
            Val::I64(value) => println!("{value}"),
            Val::F32(value) => println!("{}", f32::from_bits(value)),
            Val::F64(value) => println!("{}", f64::from_bits(value)),
            _ => bail!("unsupported core result type"),
        }
    }
    Ok(())
}

fn finish_file_open(host: &mut Host, fd: i32) {
    let filesystem = host.wasi.filesystem();
    // Preview 1 owns the fd-to-resource table. The compiler brackets the
    // single synchronous path_open call while no other guest code can run,
    // so its new file descriptor is the only new file resource.
    let mut opened = filesystem.table.iter_mut().filter_map(|(id, value)| {
        if host.files_before_open.contains(&id) {
            return None;
        }
        let Descriptor::File(file) = value.entry().downcast_ref::<Descriptor>()? else {
            return None;
        };
        Some((id, Arc::downgrade(&file.file)))
    });
    if let Some((_, old)) = host.opened_files.remove(&fd)
        && let Some(file) = old.upgrade()
    {
        host.direct_files.close(&file);
        host.file_locks.close(&file);
    }
    if let Some(file) = opened.next()
        && opened.next().is_none()
    {
        host.opened_files.insert(fd, file);
    }
}

fn map_file(
    mut caller: Caller<'_, Host>,
    fd: i32,
    mode: i32,
    position: i64,
    length: i64,
    sync: i32,
) -> i64 {
    let host = caller.data_mut();
    let Some(descriptor) = opened_file(host, fd) else {
        return -1;
    };
    host.native_memory
        .map(descriptor, mode, position, length, sync != 0)
}

fn opened_file(host: &mut Host, fd: i32) -> Option<wasmtime_wasi::filesystem::File> {
    backing_file(host, host.descriptor_aliases.resolve(fd)?)
}

fn release_tracked_file(host: &mut Host, fd: i32) -> i32 {
    let file = backing_file(host, fd);
    host.opened_files.remove(&fd);
    file.map_or(0, |file| {
        host.direct_files.close(&file.file);
        host.file_locks.close(&file.file)
    })
}

fn backing_file(host: &mut Host, fd: i32) -> Option<wasmtime_wasi::filesystem::File> {
    use wasmtime::component::Resource;

    let (id, file) = host.opened_files.get(&fd)?;
    let filesystem = host.wasi.filesystem();
    let Ok(Descriptor::File(descriptor)) = filesystem.table.get(&Resource::new_borrow(*id)) else {
        return None;
    };
    // A closed fd and a recycled resource-table index cannot select a file
    // opened by a different path_open call.
    Weak::ptr_eq(file, &Arc::downgrade(&descriptor.file)).then(|| descriptor.clone())
}

fn query_at(
    mut caller: Caller<'_, Host>,
    mount: i32,
    mount_size: i32,
    path: i32,
    path_size: i32,
    argument: i32,
    operation: i32,
) -> i64 {
    let Some(Extern::Memory(memory)) = caller.get_export("memory") else {
        return 0;
    };
    let memory = memory.data(&caller);
    let text = |start: i32, len: i32| {
        let start = usize::try_from(start).ok()?;
        let len = usize::try_from(len).ok().filter(|&len| len <= 16_384)?;
        std::str::from_utf8(memory.get(start..start.checked_add(len)?)?).ok()
    };
    let (Some(mount), Some(path)) = (text(mount, mount_size), text(path, path_size)) else {
        return 0;
    };
    caller
        .data()
        .archive
        .mounts
        .iter()
        .find(|(name, _)| name == mount)
        .map_or(0, |(_, directory)| {
            unix_filesystem::query_at(directory, path, argument, operation)
        })
}
