//! Adapt the deployment's filesystem and module graph to javax.tools.
use super::{Runtime, filesystem};
use unjw::java::{
    JavaVersion,
    compiler::classpath::services::{Bindings, ServiceModule},
};
#[cfg(feature = "compiler")]
pub use unjw_tools::ProcessorModel;
use wasmtime_wasi::p2::bindings::filesystem::types::{self, DescriptorType, ErrorCode};

pub(super) fn link<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> wasmtime::Result<()> {
    unjw_tools::link(linker, move |state| runtime(state))
}

impl unjw_tools::Environment for Runtime {
    fn property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    fn bind_services(
        &self,
        modules: &[(ServiceModule, String)],
        service: &str,
        version: JavaVersion,
    ) -> anyhow::Result<Bindings> {
        let (parents, uses, application) = self.defined_classes.boot_module_bindings();
        ServiceModule::bind_with_graph(modules, service, version, parents, uses, application)
    }
    fn compiler_file_type(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<DescriptorType, ErrorCode> {
        filesystem::compiler_file_type(self, path, release)
    }
    fn read_bytes(&self, path: &[u16], release: i32) -> std::result::Result<Vec<u8>, ErrorCode> {
        filesystem::read_bytes(self, path, release)
    }
    fn read_class_directory(
        &self,
        root: &str,
        release: i32,
    ) -> std::result::Result<Vec<(String, Vec<u8>)>, ErrorCode> {
        filesystem::read_class_directory(self, root, release)
    }
    fn validate_compiler_destination(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<(), ErrorCode> {
        filesystem::validate_compiler_destination(self, path, release)
    }
    fn write_compiler_output(
        &self,
        path: &str,
        release: i32,
        bytes: Vec<u8>,
    ) -> std::result::Result<(), ErrorCode> {
        filesystem::write_compiler_output(self, path, release, bytes)
    }
    fn settings_identity(&self, path: &[u16]) -> String {
        filesystem::settings_identity(self, path)
    }
    fn settings_path(&self, name: &str) -> Vec<u16> {
        filesystem::settings_path(self, name)
    }
    fn compiler_archive(
        &self,
        path: &[u16],
        release: i32,
    ) -> std::result::Result<std::sync::Arc<std::fs::File>, ErrorCode> {
        filesystem::compiler_archive(self, path, release)
    }
    fn compiler_modified(&self, path: &str, release: i32) -> Option<u128> {
        filesystem::compiler_modified(self, path, release)
    }
    fn compiler_directory_entries(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<Vec<types::DirectoryEntry>, ErrorCode> {
        filesystem::compiler_directory_entries(self, path, release)
    }
}

#[cfg(feature = "compiler")]
fn tool_runtime() -> anyhow::Result<Runtime> {
    let cwd = std::env::current_dir()?;
    let root = cwd.ancestors().last().unwrap();
    let mut wasi = wasmtime_wasi::WasiCtxBuilder::new();
    crate::runtime_cli::preopen_directories(&mut wasi, &[(root.to_owned(), "/".into())])?;
    let mounts = crate::runtime_cli::unix_filesystem::mounts(&mut wasi.build_p1())?;
    let mut runtime = Runtime::new(&[], &[], mounts, None);
    runtime
        .properties
        .insert("user.dir".into(), cwd.to_string_lossy().into_owned());
    Ok(runtime)
}

#[cfg(feature = "compiler")]
pub fn compile_sources(args: &[String], processed: bool, output: &mut unjw_tools::ProjectOutput) -> anyhow::Result<()> {
    unjw_tools::compile_sources(&tool_runtime()?, args, processed, output)
}

#[cfg(feature = "compiler")]
pub fn source_model(
    args: &[String],
    processor_path: &std::ffi::OsStr,
) -> anyhow::Result<ProcessorModel> {
    unjw_tools::source_model(&tool_runtime()?, args, processor_path)
}

#[cfg(feature = "compiler")]
pub fn document_sources(args: &[String]) -> anyhow::Result<()> {
    unjw_tools::document_sources(&tool_runtime()?, args)
}
