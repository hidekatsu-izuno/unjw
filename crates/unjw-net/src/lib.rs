//! Address resolution, interface discovery and socket access policy.
pub mod access;
#[cfg(any(windows, target_os = "macos", test))]
mod handshake_metadata;
pub mod interfaces;
pub mod lookup;
pub mod ports;
pub mod reachability;
#[cfg(any(windows, target_os = "macos"))]
pub mod records;
pub mod reverse;
#[cfg(target_os = "macos")]
pub mod secure_transport;
#[cfg(windows)]
#[path = "schannel.rs"]
pub mod tls;
#[cfg(target_os = "macos")]
#[path = "network.rs"]
pub mod tls;
#[cfg(unix)]
mod unix_address;
#[cfg(windows)]
pub mod windows_trust;
pub use reachability::probe;

/// Decode a certificate without opening a trust store or authorizing its key.
/// The caller separately checks the DER framing and performs path validation.
#[cfg(windows)]
pub fn accepts_certificate_der(der: &[u8]) -> bool {
    !der.is_empty()
        && u32::try_from(der.len()).is_ok()
        && schannel::cert_context::CertContext::new(der).is_ok_and(|cert| cert.to_der() == der)
}

#[cfg(target_os = "macos")]
pub fn accepts_certificate_der(der: &[u8]) -> bool {
    !der.is_empty()
        && security_framework::certificate::SecCertificate::from_der(der)
            .is_ok_and(|cert| cert.to_der().as_slice() == der)
}

pub fn host_name(host: &str) -> &str {
    host.strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host)
}

#[cfg(windows)]
struct Winsock;

#[cfg(windows)]
impl Winsock {
    fn start() -> Option<Self> {
        use windows_sys::Win32::Networking::WinSock::WSAStartup;

        let mut data = std::mem::MaybeUninit::uninit();
        // SAFETY: Winsock writes the startup data before returning success.
        if unsafe { WSAStartup(0x0202, data.as_mut_ptr()) } != 0 {
            return None;
        }
        Some(Self)
    }
}

#[cfg(windows)]
impl Drop for Winsock {
    fn drop(&mut self) {
        // SAFETY: This guard is constructed only after a successful WSAStartup.
        unsafe { windows_sys::Win32::Networking::WinSock::WSACleanup() };
    }
}

#[cfg(windows)]
pub fn platform_hostname() -> Option<String> {
    use windows_sys::Win32::Networking::WinSock::GetHostNameW;

    let _winsock = Winsock::start()?;
    let mut name = [0u16; 256];
    // SAFETY: GetHostNameW receives the capacity in UTF-16 units.
    let status = unsafe { GetHostNameW(name.as_mut_ptr(), name.len() as i32) };
    if status != 0 {
        return None;
    }
    let length = name
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(name.len());
    Some(String::from_utf16_lossy(&name[..length]))
}
