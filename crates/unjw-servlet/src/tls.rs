//! TLS transport for the binary Servlet listener.
use std::sync::Arc;

#[cfg(any(windows, target_os = "macos"))]
mod native;
#[cfg(any(windows, target_os = "macos"))]
pub use native::Tls;
#[cfg(not(any(windows, target_os = "macos")))]
#[path = "tls/openssl.rs"]
mod platform;
#[cfg(not(any(windows, target_os = "macos")))]
pub use platform::Tls;

pub enum Protocol {
    Http1,
    Http2,
}

pub struct Connection {
    pub protocol: Protocol,
    pub attributes: Option<Arc<Attributes>>,
}

pub struct Attributes {
    pub protocol: &'static str,
    pub cipher_suite: &'static str,
    pub key_size: i32,
    pub session_id: Option<String>,
    pub fingerprint: Option<[u8; 32]>,
    #[cfg(not(any(windows, target_os = "macos")))]
    pub certificates: Vec<openssl::x509::X509>,
    #[cfg(any(windows, target_os = "macos"))]
    pub certificates: Vec<Arc<[u8]>>,
}
