//! Ahead-of-time compilation from Java application archives.

mod archive;
pub mod archive_runtime;
mod bytecode;
pub use bytecode::{compile_array_list_step, select_native_classes};
pub use bytecode::datatype::host as xml_datatype_host;
#[cfg(feature = "compiler")]
mod checksum;
#[cfg(feature = "compiler")]
mod component;
#[cfg(feature = "compiler")]
mod console;
mod deployment_xml;
mod validation_xml;
pub mod datagram_address;
pub mod dynamic_class;
#[cfg(feature = "compiler")]
mod environment;
pub mod epoll_abi;
#[cfg(feature = "compiler")]
mod file_descriptor;
pub mod foreign_upcalls;
#[cfg(feature = "compiler")]
mod heap;
mod http;
#[cfg(feature = "compiler")]
mod jdk_internal;
#[cfg(feature = "compiler")]
mod launch;
#[cfg(feature = "compiler")]
mod memory;
#[cfg(feature = "compiler")]
mod network;
pub mod nio_file_abi;
mod object_layout;
#[cfg(feature = "compiler")]
mod process;
#[cfg(feature = "compiler")]
mod process_handle;
#[cfg(feature = "compiler")]
mod random;
#[cfg(feature = "compiler")]
mod shared;
pub mod signals;
pub mod split;
mod strings;
#[cfg(feature = "compiler")]
mod time;
#[cfg(feature = "compiler")]
mod timezone;
#[cfg(feature = "compiler")]
mod zip_stream;

#[cfg(test)]
pub(crate) use bytecode::declarations::platform_classes;
pub(crate) use bytecode::declarations::{
    PlatformClass, PlatformType, platform_class, platform_class_names, platform_class_signature,
    platform_field_signature, platform_method_exceptions, platform_method_signature,
    platform_resource_names, platform_types, runtime_jakarta_alias,
};
pub use bytecode::declarations::declares_importable_static;
pub use bytecode::lifetime;
pub use bytecode::{
    compile_binary_archive, compile_binary_archive_with_namespace, compile_binary_browser, compile_binary_display, compile_binary_command,
    compile_binary_command_with_namespace, compile_binary_entry, compile_binary_servlet,
    compile_binary_web_archive,
};
#[cfg(feature = "compiler")]
pub use component::link_components;
#[cfg(feature = "compiler")]
pub use http::{
    BINARY_SERVLET_RUNTIME, binary_servlet_component, binary_servlet_component_core,
    is_servlet_component, link_servlet_runtime,
};
#[cfg(feature = "compiler")]
pub use shared::{is_shared_component, link_shared_components};

pub const SYSTEM_PROPERTY_ENV_PREFIX: &str = "UNJW_PROPERTY_";
pub const LAUNCH_COMMAND_ENV: &str = "UNJW_LAUNCH_COMMAND";
pub const LAUNCH_VM_ARGUMENTS_ENV: &str = "UNJW_LAUNCH_VM_ARGUMENTS";
pub const BUNDLED_OTEL_MARKER: &str = "unjw.otel-api-v1";
const LAUNCH_PROPERTIES_MARKER: &str = "unjw.vm-launch-properties";
/// Matches the stack-switching backends enabled by the bundled Wasmtime.
/// Other targets drive the queue from nested calls on the current stack.
pub const NATIVE_CONTINUATIONS: bool = cfg!(all(
    not(feature = "portable-scheduler"),
    target_arch = "x86_64",
    any(target_os = "linux", target_os = "macos")
));

pub const THREAD_SCHEDULER_MARKER: &str = "unjw.thread-scheduler";

/// An error while inspecting or composing a WebAssembly artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    Input(String),
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Input(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for CompileError {}

type Result<T> = std::result::Result<T, CompileError>;

// Shared with the CLI when it is already visiting the module sections.
#[doc(hidden)]
pub const CORE_EXIT_MARKER: &str = "unjw.process-exit";

#[doc(hidden)]
pub fn scheduler_import(module: &str) -> bool {
    matches!(
        module,
        dynamic_class::BUILTIN_DISPATCH_MODULE
            | dynamic_class::VIRTUAL_DISPATCH_MODULE
            | dynamic_class::APPLICATION_BUILTIN_DISPATCH_MODULE
            | dynamic_class::DISPATCH_MODULE
            | dynamic_class::INVOCATION_MODULE
    )
}

/// Reports whether the engine needs stack switching. A lazily linked
/// dispatch module can use continuations even if the entry module does not.
pub fn uses_thread_scheduler(bytes: &[u8]) -> bool {
    use wasmparser::{Parser, Payload};

    Parser::new(0)
        .parse_all(bytes)
        .map_while(std::result::Result::ok)
        .any(|payload| match payload {
            Payload::CustomSection(section) => section.name() == THREAD_SCHEDULER_MARKER,
            Payload::ImportSection(section) => section
                .into_imports()
                .flatten()
                .any(|import| scheduler_import(import.module)),
            _ => false,
        })
}

fn has_marker(bytes: &[u8], marker: &str) -> bool {
    wasmparser::Parser::new(0)
        .parse_all(bytes)
        .map_while(std::result::Result::ok)
        .any(|payload| matches!(payload, wasmparser::Payload::CustomSection(s) if s.name() == marker))
}

/// Reports whether a compiled artifact reads Java launch properties.
pub fn uses_vm_launch_properties(bytes: &[u8]) -> bool {
    has_marker(bytes, LAUNCH_PROPERTIES_MARKER)
}

/// Reports the provider selected at conversion. Older images lack this
/// marker and cannot opt into runtime telemetry. It never authorizes I/O.
pub fn uses_bundled_opentelemetry(bytes: &[u8]) -> bool {
    has_marker(bytes, BUNDLED_OTEL_MARKER)
}

/// Reports whether a core module uses the full eight-bit Java exit status.
pub fn uses_core_process_exit(bytes: &[u8]) -> bool {
    wasmparser::Parser::is_core_wasm(bytes)
        && wasmparser::Parser::new(0).parse_all(bytes).map_while(std::result::Result::ok).any(|payload| {
            matches!(payload, wasmparser::Payload::CustomSection(section) if section.name() == CORE_EXIT_MARKER)
        })
}

#[cfg(feature = "compiler")]
fn component_validator() -> wasmparser::Validator {
    wasmparser::Validator::new_with_features(
        wasmparser::WasmFeatures::default() | wasmparser::WasmFeatures::STACK_SWITCHING,
    )
}
