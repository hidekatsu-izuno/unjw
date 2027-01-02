//! JVM classfiles and Java deployment archives.

pub mod access_flags;
pub mod binary_archive;
#[doc(hidden)]
pub mod case_data;
#[doc(hidden)]
pub mod character_names;
#[doc(hidden)]
pub mod grapheme;
#[doc(hidden)]
pub mod regex;
pub(crate) mod classfile;
#[doc(hidden)]
pub use classfile::{ClassFormatFailure, append_modified_utf8, append_write_utf, bound_declaration_stub, modified_utf8};
#[doc(hidden)]
pub mod collation;
pub mod compiler;
#[doc(hidden)]
pub mod data_index;
#[doc(hidden)]
pub mod bidi;
pub mod civil;
pub use unjw_text::encoding;
pub mod numbers;
pub mod floating;
pub use unjw_text::identifier;
#[doc(hidden)]
pub mod jar_signing;
pub(crate) mod manifest;
#[doc(hidden)]
pub mod mime_types;
pub mod module_descriptor;
pub(crate) mod platform;
#[doc(hidden)]
pub mod properties;
pub mod services;
pub mod source_version;

pub use unjw_text::JavaVersion;
