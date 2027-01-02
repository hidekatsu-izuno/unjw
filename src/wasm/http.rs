//! WAR metadata is also needed by the runtime. Only the compiler emits adapters.
mod servlet;
pub(super) use servlet::{
    BinaryContext, BinaryDeployment, BinaryInitializer, WebSocketArchive, BinaryRegistration, Environment, LifecycleMethods,
    binary_registrations,
};

#[cfg(feature = "compiler")]
mod adapter;
#[cfg(feature = "compiler")]
mod binary;
#[cfg(feature = "compiler")]
mod fields;
#[cfg(feature = "compiler")]
pub(super) mod filesystem;

#[cfg(feature = "compiler")]
use super::memory;
#[cfg(feature = "compiler")]
use adapter::{HANDLER, HTTP_TYPES, POLL, STREAM_ERROR, STREAMS, http_error, mark_servlet_deployment, mem};
#[cfg(feature = "compiler")]
pub use adapter::{is_servlet_component, link_servlet_runtime};
#[cfg(feature = "compiler")]
pub use binary::{BINARY_SERVLET_RUNTIME, binary_servlet_component, binary_servlet_component_core};
