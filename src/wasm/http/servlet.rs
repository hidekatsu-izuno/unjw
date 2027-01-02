//! Jakarta Servlet facade for the WASI HTTP ingress adapter.

mod annotations;
mod binary_annotations;
mod binary_resources;
mod descriptor;
pub(in crate::wasm) use descriptor::{
    BinaryContext, BinaryDeployment, BinaryRegistration, Environment, LifecycleMethods, binary_registrations,
};
mod fragments;
pub(super) mod initializers;
pub(in crate::wasm) use initializers::{BinaryInitializer, WebSocketArchive};
#[cfg(feature = "compiler")]
pub(super) mod request;
#[cfg(feature = "compiler")]
pub(super) mod response;
#[cfg(feature = "compiler")]
pub(super) mod runtime;

fn java_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let allowed = |ch: char| ch.is_alphabetic() || matches!(ch, '$' | '_');
    chars.next().is_some_and(allowed) && chars.all(|ch| allowed(ch) || ch.is_alphanumeric())
}
