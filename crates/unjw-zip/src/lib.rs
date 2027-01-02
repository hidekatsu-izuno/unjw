//! ZIP streams, physical directory records and Java ZIP framing.
pub mod directory;
pub mod input;
pub mod output;
mod streams;
pub use streams::{Streams, ZipInflater};
