#![deny(unsafe_op_in_unsafe_fn, unused_unsafe)]
//! Public compiler API and the optional native launcher.

#[cfg(not(test))]
pub use unjw_core::*;

// Preserve the existing cargo test --lib entry point for private compiler tests.
#[cfg(test)]
pub mod java;
#[cfg(test)]
pub mod wasm;
#[cfg(all(test, feature = "swing"))]
pub use unjw_swing as swing;

#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
pub use unjw_host_runtime::Application;
