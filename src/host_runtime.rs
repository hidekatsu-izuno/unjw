#![deny(unsafe_op_in_unsafe_fn, unused_unsafe)]
//! Shared command, servlet and native host implementations.

#[cfg(feature = "compiler")]
pub mod runtime_cli;

#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
#[allow(dead_code, unused_imports)]
mod runtime_cli;
#[cfg(all(feature = "native-runtime", not(feature = "compiler")))]
pub use runtime_cli::native::Application;
