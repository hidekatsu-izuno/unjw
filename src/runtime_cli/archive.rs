use std::{
    collections::HashMap,
    ffi::OsString,
    io::{self, Write},
    time::Duration,
};
use wasmtime_wasi::filesystem::Dir;

// Keep import names and aliases in unjw-host-abi. Each callback advertises
// the imports it installs together. The native launcher only retains callbacks.
macro_rules! service {
    ([$first:ident $(, $(#[$attr:meta])* $id:ident)* $(,)?]
        $(requires [$($dep:ident),+])? $(command [$($cmd:ident),+])?, $register:expr $(,)?) => {{
        // Give each callback a stable, distinct name in linker maps. Keep the
        // callback lazy so an unused registration cannot root a feature.
        struct $first;
        impl $first {
            #[inline(never)]
            fn register_host_group<S: 'static>(
                linker: &mut wasmtime::Linker<S>,
                runtime: fn(&mut S) -> &mut $crate::runtime_cli::archive::Runtime,
                wasi: $crate::runtime_cli::archive::WasiAccess<S>,
                exchange: $crate::runtime_cli::archive::request_context::Exchange<S>,
            ) -> wasmtime::Result<()> {
                let bind: $crate::runtime_cli::archive::Register<S> = $register;
                bind(linker, runtime, wasi, exchange)
            }
        }
        $crate::runtime_cli::archive::Service {
            register: $first::register_host_group,
            #[cfg(feature = "compiler")]
            symbol: stringify!($first),
            #[cfg(feature = "compiler")]
            contract: unjw_host_registry::Contract {
                provides: &[unjw_host_abi::Import::$first, $($(#[$attr])* unjw_host_abi::Import::$id),*],
                requires: &[$($(unjw_host_abi::Import::$dep),+)?],
                command: &[$($(unjw_host_abi::Import::$cmd),+)?],
            },
        }
    }};
}

mod array_classes;
mod array_order;
mod array_wire;
pub(super) mod assertions;
mod telemetry;
mod base;
#[cfg(feature = "swing")]
#[path = "../../crates/unjw-swing/bridge/runtime/mod.rs"]
mod swing;
mod base64;
mod services;
#[cfg(all(test, feature = "compiler"))]
pub(super) use services::group_imports;
#[cfg(feature = "compiler")]
pub(super) use services::{group_layout, plan_services};
pub(super) use services::{SERVICE_COUNT, Selected, select, all as services};
mod big_decimal;
mod big_integer;
#[cfg(test)]
mod bytecode_tests;
mod break_iterator;
mod calendar;
mod chrono;
mod class_file;
mod class_name;
mod collator;
mod command_line;
mod compilation;
mod compiler;
#[cfg(feature = "compiler")]
pub use compiler::{ProcessorModel, compile_sources, document_sources, source_model};
mod crypto;
pub(super) use crypto::certificate_array;
pub(super) use crypto::pss_hashes;
mod date_format;
mod decoder;
mod dynamic_classes;
pub(super) use dynamic_classes::link_local_classes;
mod symbol;
pub(super) use dynamic_classes::linkage as class_linkage;
pub(super) use dynamic_classes::bind_module as bind_class_linkage;
pub(super) mod filesystem;
mod floating_parse;
mod form_url;
mod formatter;
mod floating;
pub(super) mod http;
mod instant;
mod integer_parse;
mod jar_manifest;
mod language;
pub(super) use language::guest_environment_name;
mod legacy_time_zone;
mod local_date;
pub(super) mod locale;
mod management;
mod message_format;
mod module_descriptor;
pub(super) mod object;
pub(super) mod process;
mod properties;
mod serial_filter;
mod credential_permission;
mod property_permission;
mod printdoc;
mod jndildap;
pub(super) mod ipp;
mod midi_file;
mod sampled;
mod jndiname;
mod socket_permission;
mod references;
mod regex;
pub(super) mod release_data;

pub(in crate::runtime_cli::archive) type Handle = wasmtime::Rooted<wasmtime::ExternRef>;
pub(in crate::runtime_cli::archive) type Object = wasmtime::Rooted<wasmtime::StructRef>;
pub(in crate::runtime_cli::archive) type GuestRef = Option<wasmtime::Rooted<wasmtime::EqRef>>;

pub(in crate::runtime_cli::archive) fn host_ref_opt<'a, T: 'static, S>(
    caller: &'a wasmtime::Caller<'_, S>,
    handle: &Handle,
) -> wasmtime::Result<Option<&'a T>> {
    Ok(handle
        .data(caller)?
        .and_then(|data| data.downcast_ref::<T>()))
}

pub(in crate::runtime_cli::archive) fn host_ref<'a, T: 'static, S>(
    caller: &'a wasmtime::Caller<'_, S>,
    handle: &Handle,
    message: &'static str,
) -> wasmtime::Result<&'a T> {
    host_ref_opt(caller, handle)?.context(message)
}
pub(super) mod request_context;
pub(super) mod servlet_cookie;
mod sql_date_time;
pub(super) mod stack_trace;
pub(super) mod stages;
mod stdin;
mod stream_tokenizer;
mod string_case;
mod string_intern;
mod string_replace;
mod string_text;
mod string_tokenizer;
mod kerberos;
mod catalog;
mod sasl;
#[cfg(feature = "compiler")]
mod script;
mod structured;
mod awt_layout;
mod fonts;
mod image_io;
mod rmi;
mod uri;
mod url;
mod uuid;
mod zip_input;
mod zoned_date_time;

pub(super) use compilation::compile_module;
pub(super) use date_format::{servlet_http_date, servlet_parse_http_date};
pub(super) use management::memory::report_gc;
pub(super) use structured::Encoding as TextEncoding;
pub(super) use structured::char_range;
type WasiAccess<T> = Option<fn(&mut T) -> &mut wasmtime_wasi::p1::WasiP1Ctx>;

use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{
    Func, Global, GlobalType, Linker, Result, StorageType,
    StoreContextMut, Val, ensure, error::Context,
};


#[derive(Default)]
pub(super) struct Runtime {
    // Late class and proxy images share the entry image's dispositions.
    // Only the standalone command host enables OS delivery.
    pub(super) signals: super::signals::Signals,
    pub(super) telemetry: Option<super::otlp::Sender>,
    #[cfg(feature = "compiler")]
    pub(super) display: Option<std::sync::Arc<super::browser::Display>>,
    compute_jobs: array_order::Jobs,
    manual_requests: request_context::ManualRequests,
    regex_tables: regex::dfa::Tables,
    aot_cache: Option<super::aot_cache::Cache>,
    arguments: Vec<Vec<u16>>,
    assertions: assertions::Launch,
    properties: HashMap<String, String>,
    exception_details: Option<ExceptionDetails>,
    bundle_encoding: std::sync::OnceLock<Option<String>>,
    legacy_range_suffixes: HashMap<&'static str, String>,
    property_overrides: HashMap<Vec<u16>, Option<Vec<u16>>>,
    system_properties: Option<wasmtime::OwnedRooted<wasmtime::EqRef>>,
    startup_charset: Option<structured::Encoding>,
    encodings_initialized: bool,
    defer_default_charset: bool,
    startup_line_separator: Option<String>,
    legacy_temporary_directory: Option<Vec<u16>>,
    legacy_file_temporary_directory: Option<Vec<u16>>,
    environment: HashMap<String, String>,
    pub(super) processes: process::Capabilities,
    #[cfg(feature = "native-access")]
    native_libraries: unjw_native_access::Libraries,
    #[cfg(feature = "native-access")]
    native_loaders: HashMap<i32, wasmtime::WeakGcRef>,
    #[cfg(feature = "native-access")]
    native_loader_epoch: u64,
    #[cfg(feature = "native-access")]
    native_loader_count: i32,
    #[cfg(feature = "native-access")]
    native_warnings: std::collections::HashSet<String>,
    process_children: Vec<std::sync::Weak<process::HostProcess>>,
    legacy_time_zone_default: Option<legacy_time_zone::Shared>,
    date_century_start: i32,
    pub mounts: Vec<(String, Dir)>,
    channel_locks: filesystem::ChannelLocks,
    watch_event_limit: std::sync::OnceLock<usize>,
    // Runtime only. Never embed the build user's home in a Wasm archive.
    configuration_home: Option<std::path::PathBuf>,
    net_properties: std::sync::OnceLock<HashMap<String, String>>,
    security_settings: std::sync::OnceLock<language::security::Settings>,
    jaxp_access: Option<language::jaxp::Defaults>,
    url_mime_types: std::sync::OnceLock<Option<Box<HashMap<String, String>>>>,
    user_mime_types: std::sync::OnceLock<HashMap<String, String>>,
    preferences: filesystem::PreferencesStore,
    keytab_config: std::sync::OnceLock<kerberos::KeyTabConfig>,
    delete_on_exit: filesystem::PendingDeletions,
    nio_sockets: Option<Box<super::datagrams::Datagrams>>,
    pub(super) finalizers: super::finalization::Finalizers,
    high_surrogate: [Option<u16>; 2],
    console_encoders: Option<[Option<structured::StreamEncoder>; 2]>,
    hint_keys: fonts::HintKeys,
    class_mirrors: Option<Box<array_classes::ClassMirrors>>,
    defined_classes: dynamic_classes::DefinedClasses,
    pub(super) archive_class_resolver: Option<Func>,
    shared_providers: Option<Box<SharedProviders>>,
    builtin_globals: HashMap<String, wasmtime::Global>,
    input: stdin::StandardInput,
    interned_strings: string_intern::InternedStrings,
    jar_url_cache: filesystem::JarUrlCache,
    print_error: [bool; 2],
    output_closed: [bool; 2],
    stages: stages::Stages,
    uploads: http::upload::Uploads,
    http_headers: http::request_headers::Settings,
    strict_post_redirect: std::sync::Arc<std::sync::atomic::AtomicBool>,
    http_keep_alive: Option<http::keep_alive::Policy>,
    http_buffer_size: Option<i32>,
    http_retry_limit: Option<usize>,
    url_redirect_limit: Option<i32>,
    url_allow_restricted_headers: Option<bool>,
    http_retry_all_methods: Option<bool>,
    http_retry_connect: Option<bool>,
    http_interim_limit: Option<u32>,
    http_header_limit: Option<usize>,
    responses: http::response::Responses,
    handshakes: http::handshake::Handshakes,
    cookies: http::cookies::Cookies,
    url_auth_cache: std::sync::Arc<http::UrlAuthCache>,
    tls_bindings: crypto::session::Bindings,
    #[cfg(feature = "remote-rmi")]
    remote_rmi: unjw_remote_rmi::Servers,
    rmi_leases: rmi::Leases,
    rmi_registries: rmi::Registries,
    traces: stack_trace::Traces,
    zip_inflaters: super::zip_stream::Streams,
    operating_system: management::Measurements,
    runtime_info: management::runtime::Info,
    compilation_time: Duration,
    memory: management::memory::Memory,
    synchronizers: management::Synchronizers,
    thread_cpu: Option<management::thread_cpu::Tracking>,
}

fn builtin_global<T>(
    mut store: StoreContextMut<'_, T>,
    runtime: fn(&mut T) -> &mut Runtime,
    name: &str,
    ty: GlobalType,
) -> Result<Global> {
    if let Some(&global) = runtime(store.data_mut()).builtin_globals.get(name) {
        return Ok(global);
    }
    let initial = Val::default_for_ty(ty.content()).context("invalid builtin static field type")?;
    let global = Global::new(&mut store, ty, initial)?;
    runtime(store.data_mut())
        .builtin_globals
        .insert(name.into(), global);
    Ok(global)
}

// The Java launcher writes these after parsing -D options. Use the artifact
// actually launched and the original arguments, before Boot prepends defaults.
pub(super) fn command_properties(
    path: &std::path::Path,
    arguments: &[OsString],
) -> [(String, String); 3] {
    let path = path.to_string_lossy().into_owned();
    launcher_properties(path.clone(), path, arguments)
}

fn launcher_properties(
    mut command: String,
    class_path: String,
    arguments: &[OsString],
) -> [(String, String); 3] {
    for arg in arguments {
        command.push(' ');
        command.push_str(&arg.to_string_lossy());
    }
    [
        ("java.class.path".into(), class_path),
        ("sun.java.command".into(), command),
        ("sun.java.launcher".into(), "SUN_STANDARD".into()),
    ]
}

pub(super) fn launch_properties(environment: &[(String, String)]) -> HashMap<String, String> {
    environment
        .iter()
        .filter_map(|(name, value)| {
            name.strip_prefix(unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX)
                .map(|key| (key.to_owned(), value.clone()))
        })
        .collect()
}

#[derive(Clone, Copy, Default)]
struct ExceptionDetails {
    non_socket: bool,
    user: bool,
}

struct SharedProviders {
    image: wasmtime::Instance,
    factories: [Option<Func>; unjw::wasm::dynamic_class::SHARED_PROVIDER_EXPORTS.len()],
    mask: u8,
}

pub(super) fn bind_archive_resolvers<T: 'static>(
    store: &mut wasmtime::Store<T>,
    instance: wasmtime::Instance,
    runtime: fn(&mut T) -> &mut Runtime,
) {
    use unjw::wasm::dynamic_class::{RESOLVE_ARCHIVE_CLASS, SHARED_PROVIDER_EXPORTS};
    let resolve = instance.get_func(&mut *store, RESOLVE_ARCHIVE_CLASS);
    let providers = SHARED_PROVIDER_EXPORTS.map(|name| instance.get_func(&mut *store, name));
    let archive = runtime(store.data_mut());
    archive.archive_class_resolver = resolve;
    let mask = providers.iter().enumerate().fold(0u8, |mask, (i, provider)| {
        mask | (u8::from(provider.is_some()) << i)
    });
    archive.shared_providers = (mask != 0).then(|| Box::new(SharedProviders {
        image: instance,
        factories: providers,
        mask,
    }));
}

impl Runtime {
    #[cfg(feature = "native-access")]
    fn prune_native_loaders(&mut self, epoch: u64) {
        if epoch == self.native_loader_epoch { return; }
        self.native_loader_epoch = epoch;
        self.native_loaders.retain(|&loader, reference| {
            if reference.is_cleared() {
                self.native_libraries.release_loader(loader);
                false
            } else {
                true
            }
        });
    }

    // JDK 25 initializes all exception disclosure categories together.
    // Keep that snapshot local to the guest, including across dynamic images.
    fn exception_details(&mut self) -> ExceptionDetails {
        *self.exception_details.get_or_insert_with(|| {
            let property = self
                .properties
                .get("jdk.includeInExceptions")
                .map_or("hostInfoExclSocket", String::as_str);
            let mut details = ExceptionDetails::default();
            for token in property.split(',') {
                let token = token.trim_matches(|c| c <= ' ');
                details.non_socket |= token.eq_ignore_ascii_case("hostInfo")
                    || token.eq_ignore_ascii_case("hostInfoExclSocket");
                details.user |= token.eq_ignore_ascii_case("userInfo");
            }
            details
        })
    }

    pub fn new(
        arguments: &[OsString],
        environment: &[(String, String)],
        mounts: Vec<(String, Dir)>,
        cache: Option<&super::aot_cache::Cache>,
    ) -> Self {
        let properties = launch_properties(environment);
        let startup_charset = properties
            .get("file.encoding")
            .and_then(|name| structured::Encoding::open(name));
        let startup_line_separator = properties.get("line.separator").cloned();
        Self {
            compute_jobs: Default::default(),
            aot_cache: cache.cloned(),
            arguments: arguments
                .iter()
                .map(|arg| arg.to_string_lossy().encode_utf16().collect())
                .collect(),
            assertions: assertions::Launch::from_environment(environment),
            runtime_info: management::runtime::Info::from_environment(environment),
            #[cfg(any(unix, windows))]
            configuration_home: filesystem::configuration_base().map(|base| base.join("unjw")),
            properties,
            startup_charset,
            startup_line_separator,
            environment: environment.iter().cloned().collect(),
            mounts,
            ..Self::default()
        }
    }

    pub(super) fn command(
        bytes: &[u8],
        path: &std::path::Path,
        arguments: &[OsString],
        environment: &[(String, String)],
        mounts: Vec<(String, Dir)>,
        cache: Option<&super::aot_cache::Cache>,
    ) -> anyhow::Result<Self> {
        let mut runtime = Self::new(arguments, environment, mounts, cache);
        runtime.prepare_command(bytes, path, arguments)?;
        Ok(runtime)
    }

    pub(super) fn prepare_command(
        &mut self,
        bytes: &[u8],
        path: &std::path::Path,
        arguments: &[OsString],
    ) -> anyhow::Result<()> {
        use wasmparser::{Parser, Payload};
        for payload in Parser::new(0).parse_all(bytes) {
            if let Payload::CustomSection(section) = payload?
                && section.name() == abi::COMMAND_SECTION
            {
                let module = section
                    .data()
                    .strip_prefix(abi::MODULE_COMMAND_PREFIX)
                    .map(serde_json::from_slice::<(String, String)>)
                    .transpose()?;
                let startup = if let Some((name, _)) = &module {
                    launcher_properties(name.clone(), String::new(), arguments)
                } else {
                    command_properties(path, arguments)
                };
                // Keep the startup values for System.setProperties(null).
                let main = module
                    .as_ref()
                    .map(|(name, _)| ("jdk.module.main".into(), name.clone()));
                for (key, value) in startup.into_iter().chain(main) {
                    self.environment.insert(
                        format!("{}{key}", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX),
                        value.clone(),
                    );
                    self.properties.insert(key, value);
                }
                if let Some((_, class)) = module {
                    // LauncherHelper sets this property after VM initialization.
                    self.properties
                        .insert("jdk.module.main.class".into(), class);
                } else if !section.data().is_empty() {
                    let (defaults, startup) = unjw::java::binary_archive::boot_launch(
                        section.data(),
                        &mut self.properties,
                        &self.environment,
                    )?;
                    for (key, value) in startup {
                        self.environment.insert(
                            format!("{}{key}", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX),
                            value,
                        );
                    }
                    self.arguments.splice(
                        ..0,
                        defaults.into_iter().map(|s| s.encode_utf16().collect()),
                    );
                }
                break;
            }
        }
        Ok(())
    }

    fn nio_sockets(&mut self) -> &mut super::datagrams::Datagrams {
        self.nio_sockets.get_or_insert_default()
    }

    // Printing alone must not create socket tables or inherited stream handles.
    fn command_stream_detached(&self, stream: usize) -> bool {
        self.nio_sockets.as_ref().is_some_and(|sockets| sockets.command_stream_detached(stream))
    }

    pub(super) fn share_command_streams(&mut self, sockets: &super::datagrams::Datagrams) {
        self.nio_sockets().share_command_streams(sockets);
    }

    pub(super) fn resources(&mut self) -> &mut abi::resources::Store {
        self.defined_classes.resources()
    }

    pub fn register_module_metadata(
        &mut self,
        module: &wasmtime::Module,
        bytes: &[u8],
        compilation: Duration,
    ) -> anyhow::Result<()> {
        self.record_compilation(compilation);
        self.record_native_image(module);
        // Inspect the imports once, including for late-loaded modules.
        let mut needs_dfa = false;
        for import in module.imports().filter(|i| i.module() == abi::MODULE) {
            if self.thread_cpu.is_none() && import.name() == Import::ThreadCpuMetric.name() {
                self.thread_cpu = Some(management::thread_cpu::Tracking::new());
            }
            needs_dfa |= import.name() == Import::RegexDfaMatch.name();
            if needs_dfa && self.thread_cpu.is_some() {
                break;
            }
        }
        if needs_dfa {
            self.regex_tables.register(bytes);
        }
        self.defined_classes.register_bindings(bytes)?;
        self.traces.register(module, bytes)
    }

    pub(super) fn record_compilation(&mut self, compilation: Duration) {
        self.compilation_time = self.compilation_time.saturating_add(compilation);
    }

    pub(super) fn record_native_image(&mut self, module: &wasmtime::Module) {
        self.memory.record_image(module);
    }

    pub(super) fn enter_java(&self) -> Option<management::thread_cpu::Invocation> {
        self.thread_cpu
            .as_ref()
            .map(management::thread_cpu::Tracking::enter)
    }

    fn argument(&self, index: i32) -> Result<&[u16]> {
        self.arguments
            .get(index as usize)
            .map(Vec::as_slice)
            .context("invalid Java argument index")
    }

    fn line_separator(&self) -> &str {
        self.startup_line_separator
            .as_deref()
            .unwrap_or(language::PLATFORM_LINE_SEPARATOR)
    }

    fn default_java_home(&self) -> Option<&str> {
        self.configuration_home.as_deref()?.to_str()
    }

    fn startup_java_home(&self) -> (&str, bool) {
        let key = format!("{}java.home", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
        match self.environment.get(&key) {
            Some(value) => (value, true),
            None => (self.default_java_home().unwrap_or_default(), false),
        }
    }

    fn configure_console(&mut self, release: i32) {
        if self.console_encoders.is_some() {
            return;
        }
        let setting = |key: &str| {
            let key = format!("{}{key}", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
            self.environment.get(&key).map(String::as_str)
        };
        // On 11 and 17, constructing either standard stream with the default
        // charset forces its lookup at startup. If both have explicit codecs
        // the first application use still observes changes to file.encoding.
        self.defer_default_charset = matches!(release, 11 | 17)
            && ["sun.stdout.encoding", "sun.stderr.encoding"].iter()
                .all(|key| setting(key).and_then(structured::Encoding::open).is_some());
        self.console_encoders = Some(["stdout", "stderr"].map(|name| {
            let legacy = setting(&format!("sun.{name}.encoding"));
            let encoding = if release >= 19 {
                setting(&format!("{name}.encoding"))
                    .or(legacy)
                    .and_then(structured::Encoding::open)
            } else {
                legacy.and_then(structured::Encoding::open).or(self.startup_charset)
            };
            match encoding {
                None | Some(structured::Encoding::Utf8) => None,
                Some(encoding) => Some(structured::StreamEncoder::new(encoding, release, false)),
            }
        }));
    }

    fn default_charset(&mut self) -> structured::Encoding {
        if std::mem::take(&mut self.defer_default_charset) {
            self.startup_charset = self.properties.get("file.encoding")
                .and_then(|name| structured::Encoding::open(name));
        }
        self.startup_charset.unwrap_or(structured::Encoding::Utf8)
    }

    fn print(
        &mut self,
        stream: i32,
        units: impl IntoIterator<Item = u16>,
        line: bool,
    ) -> Result<()> {
        ensure!(matches!(stream, 1 | 2), "invalid Java standard stream");
        if self.output_closed[stream as usize - 1] {
            self.print_error[stream as usize - 1] = true;
            return Ok(());
        }
        if self.command_stream_detached(stream as usize) {
            return Ok(());
        }
        let newline = if line {
            self.startup_line_separator
                .as_deref()
                .unwrap_or(language::PLATFORM_LINE_SEPARATOR)
        } else {
            ""
        };
        // Keep the direct UTF-8 path for the normal console. Other encodings
        // retain their BOM, shift state and pending surrogate across calls.
        if let Some(encoder) = self.console_encoders.as_mut()
            .and_then(|streams| streams[stream as usize - 1].as_mut())
        {
            let text: Vec<_> = units.into_iter().chain(newline.encode_utf16()).collect();
            let result = if stream == 1 {
                encoder.print(&text, &mut io::stdout().lock())
            } else {
                encoder.print(&text, &mut io::stderr().lock())
            };
            self.print_error[stream as usize - 1] |= result.is_err();
            return Ok(());
        }
        let pending = &mut self.high_surrogate[stream as usize - 1];
        let mut buffer = String::new();
        for unit in units.into_iter().chain(newline.encode_utf16()) {
            if let Some(high) = pending.take() {
                if (0xdc00..=0xdfff).contains(&unit) {
                    let scalar =
                        0x10000 + ((u32::from(high) - 0xd800) << 10) + (u32::from(unit) - 0xdc00);
                    buffer.push(char::from_u32(scalar).expect("paired UTF-16 surrogates"));
                    continue;
                }
                buffer.push('?');
            }
            match unit {
                0xd800..=0xdbff => *pending = Some(unit),
                0xdc00..=0xdfff => buffer.push('?'),
                _ => {
                    buffer.push(char::from_u32(u32::from(unit)).expect("non-surrogate UTF-16 unit"))
                }
            }
        }
        // PrintStream records I/O failures internally and keeps the caller running.
        let write = |stream: &mut dyn Write| {
            stream
                .write_all(buffer.as_bytes())
                .and_then(|()| stream.flush())
        };
        let result = if stream == 1 {
            write(&mut io::stdout().lock())
        } else {
            write(&mut io::stderr().lock())
        };
        self.print_error[stream as usize - 1] |= result.is_err();
        Ok(())
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
) -> Result<()> {
    // Late class and reflection images create a fresh linker. Preserve the
    // deployment's request context and Servlet imports only for Servlet stores.
    #[cfg(feature = "compiler")]
    {
        use super::binary_servlet as servlet;
        if let Some(host) = (linker as &mut dyn std::any::Any)
            .downcast_mut::<Linker<servlet::Host>>()
        {
            link_with_exchange(host, servlet::runtime, None, servlet::exchange)?;
            return servlet::link_servlet(host)
                .map_err(|error| wasmtime::Error::msg(error.to_string()));
        }
    }
    link_with_exchange(linker, runtime, wasi, |_| None)
}

pub(super) fn link_with_exchange<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
    wasi: WasiAccess<T>,
    exchange: request_context::Exchange<T>,
) -> Result<()> {
    for register in services() {
        register(linker, runtime, wasi, exchange)?;
    }
    #[cfg(feature = "compiler")]
    {
        dynamic_classes::link(linker, runtime, wasi)?;
        script::link(linker)?;
    }
    Ok(())
}

pub(super) struct Service<T> {
    pub(super) register: Register<T>,
    #[cfg(feature = "compiler")]
    symbol: &'static str,
    #[cfg(feature = "compiler")]
    contract: unjw_host_registry::Contract,
}

pub(super) type Register<T> = fn(
    &mut Linker<T>,
    fn(&mut T) -> &mut Runtime,
    WasiAccess<T>,
    request_context::Exchange<T>,
) -> Result<()>;
