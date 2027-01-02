//! Component adapter for paths on preopened directories.
use crate::runtime_cli::http_host::HostState;
pub(in crate::runtime_cli) use unjw_fs::open::*;
use wasmtime::component::Resource;
use wasmtime_wasi::filesystem::Descriptor;
pub(super) async fn component(
    state: &mut HostState,
    directory: Option<Resource<Descriptor>>,
    dirfd: i32,
    address: i64,
    flags: i32,
    mode: i32,
) -> wasmtime::Result<Result<Resource<Descriptor>, i32>> {
    let path = match state.native_memory.c_string(address, PATH_MAX) {
        Ok(path) => path,
        Err(errno) => return Ok(Err(errno)),
    };
    let base = if is_mount_path(dirfd, &path) {
        resolve_mount(state.mounts()?, &path)
    } else {
        let descriptor = directory
            .as_ref()
            .map(|fd| state.table.get(fd))
            .transpose()?;
        relative(descriptor, &path)
    };
    let (dir, path) = match base {
        Ok(base) => base,
        Err(errno) => return Ok(Err(errno)),
    };
    let opened = tokio::task::spawn_blocking(move || open_at(dir, &path, flags, mode)).await?;
    opened
        .map(|descriptor| state.table.push(descriptor))
        .map_or_else(|errno| Ok(Err(errno)), |resource| Ok(Ok(resource?)))
}
