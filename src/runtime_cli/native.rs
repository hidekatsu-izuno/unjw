//! The compiler and the AOT-only host are built separately to keep Cranelift
//! out of the deployment. Both use the same archive service registry.

use super::{archive, binary_servlet, core_host};
use unjw::wasm::{
    archive_runtime::{Import, MODULE},
    foreign_upcalls,
};
use wasmtime::{Linker, Module};

#[cfg(feature = "compiler")]
mod build;
#[cfg(feature = "compiler")]
mod locales;
#[cfg(feature = "compiler")]
pub(crate) use build::build;
#[cfg(not(feature = "compiler"))]
pub(super) mod launch;
#[cfg(not(feature = "compiler"))]
pub use launch::Application;

// The first four bytes describe the entry point and optional core services.
// A class linkage mask, system and archive group slots follow in the same order in both builds.
const SERVLET: usize = 0;
const SYSTEM: usize = 1;
const PROCESS_EXIT: usize = 2;
// Some archive imports need the command's inherited streams even if
// the module never imports a WASI function directly.
const COMMAND_HOST: usize = 3;
const CLASS_LINKAGE: usize = 4;
const SYSTEM_START: usize = 5;
const SERVICES: usize = SYSTEM_START + core_host::SYSTEM_GROUPS.len();
type Systems = [Option<core_host::System>; core_host::SYSTEM_GROUPS.len()];

const fn systems(plan: &[u8]) -> Systems {
    let mut selected = [None; core_host::SYSTEM_GROUPS.len()];
    let mut i = 0;
    while i < selected.len() {
        if plan[SYSTEM_START + i] != 0 {
            selected[i] = Some(core_host::SYSTEM_GROUPS[i]);
        }
        i += 1;
    }
    selected
}

// Validation and execution use exactly the same subset and store adapters.
// No unselected registration is referenced from these functions.
fn link_selected<T: 'static>(
    linker: &mut Linker<T>,
    selected: &archive::Selected<T>,
    runtime: fn(&mut T) -> &mut archive::Runtime,
    wasi: Option<fn(&mut T) -> &mut wasmtime_wasi::p1::WasiP1Ctx>,
    exchange: archive::request_context::Exchange<T>,
) -> anyhow::Result<()> {
    for register in selected.iter().flatten() {
        register(linker, runtime, wasi, exchange)?;
    }
    Ok(())
}

fn link_command(
    linker: &mut Linker<core_host::Host>,
    selected: &archive::Selected<core_host::Host>,
    system: &Systems,
    process_exit: bool,
    command_host: bool,
) -> anyhow::Result<()> {
    link_selected(
        linker,
        selected,
        core_host::runtime,
        command_host.then_some(core_host::wasi),
        |_| None,
    )?;
    for register in system.iter().flatten() {
        register(linker, process_exit)?;
    }
    Ok(())
}

fn link_servlet_services(
    linker: &mut Linker<binary_servlet::Host>,
    selected: &archive::Selected<binary_servlet::Host>,
) -> anyhow::Result<()> {
    link_selected(
        linker,
        selected,
        binary_servlet::runtime,
        None,
        binary_servlet::exchange,
    )
}

enum Helper<'a> {
    Registry,
    Function { name: &'a str, export: &'static str },
}

// The helper images are stored in import order. They are self-contained,
// with no dependencies on the application's Java state.
fn helpers(module: &Module) -> impl Iterator<Item = Helper<'_>> {
    let mut registry = false;
    module.imports().filter_map(move |import| {
        if import.module() == foreign_upcalls::MODULE && !registry {
            registry = true;
            return Some(Helper::Registry);
        }
        if import.module() != MODULE {
            return None;
        }
        let export = helper_export(import.name())?;
        Some(Helper::Function {
            name: import.name(),
            export,
        })
    })
}

fn helper_export(name: &str) -> Option<&'static str> {
    let (key, _) = name.split_once('/')?;
    if key == Import::ArrayListStep.name() {
        Some("step")
    } else if key == Import::CharacterLoop.name() {
        Some("property")
    } else {
        None
    }
}
