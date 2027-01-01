#![deny(unsafe_op_in_unsafe_fn, unused_unsafe)]

//! Java archive input and WebAssembly GC compilation.

pub mod java;
pub mod wasm;

#[cfg(feature = "swing")]
pub use unjw_swing as swing;
