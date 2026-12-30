#![deny(unsafe_op_in_unsafe_fn, unused_unsafe)]

//! Java archive input and WebAssembly GC compilation.

pub mod java;
pub mod wasm;

#[cfg(feature = "swing")]
pub use unjw_swing as swing;

// Build the host once as an rlib. Each native application only recompiles
// the launcher and selects its own subset of the host at link time.
#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
extern crate self as unjw;
#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
#[allow(dead_code, unused_imports)]
mod runtime_cli;
#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
pub use runtime_cli::native::Application;
