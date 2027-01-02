//! OpenJDK metadata and permission operations on preopened filesystem capabilities.

pub(super) mod open;

use super::http_host::HostState;
use wasmtime::component::{Linker, Resource};
use wasmtime_wasi::filesystem::Descriptor;

pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/unix-filesystem@0.1.0";
pub(super) const CORE_MODULE: &str = "unjw:runtime/unix-filesystem";

pub(super) use unjw_fs::platform::*;

pub(super) fn link(linker: &mut Linker<HostState>) -> anyhow::Result<()> {
    let mut interface = linker.instance(COMPONENT_INTERFACE)?;
    interface.func_wrap_async(
        "query-at",
        |store,
         (directory, path, argument, operation): (Resource<Descriptor>, String, i32, i32)| {
            Box::new(async move {
                let descriptor = store.data().table.get(&directory)?;
                let Descriptor::Dir(dir) = descriptor else {
                    return Ok((0_i64,));
                };
                let directory = dir.clone();
                let result = tokio::task::spawn_blocking(move || {
                    query_at(&directory, &path, argument, operation)
                })
                .await?;
                Ok((result,))
            })
        },
    )?;
    interface.func_wrap_async(
        "open",
        |mut store,
         (directory, dirfd, address, flags, mode): (
            Option<Resource<Descriptor>>,
            i32,
            i64,
            i32,
            i32,
        )| {
            Box::new(async move {
                Ok((
                    open::component(store.data_mut(), directory, dirfd, address, flags, mode)
                        .await?,
                ))
            })
        },
    )?;
    Ok(())
}
