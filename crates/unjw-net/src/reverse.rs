//! Resolves an IP address to a name without a numeric-address fallback.

use std::net::IpAddr;

pub fn confirmed(address: IpAddr, policy: i32) -> Option<String> {
    resolve(address).filter(|host| {
        super::lookup::resolve(Some(host.clone()), policy)
            .iter()
            .any(|forward| forward.ip() == address)
    })
}

pub fn name(length: i32, low: u64, high: u64) -> Option<String> {
    let low = low.to_le_bytes();
    let address = match length {
        4 => IpAddr::from(<[u8; 4]>::try_from(&low[..4]).unwrap()),
        16 => {
            let mut bytes = [0; 16];
            bytes[..8].copy_from_slice(&low);
            bytes[8..].copy_from_slice(&high.to_le_bytes());
            IpAddr::from(bytes)
        }
        _ => return None,
    };
    resolve(address)
}

#[cfg(unix)]
pub fn resolve(address: IpAddr) -> Option<String> {
    if !crate::access::unrestricted() {
        return None;
    }
    let socket = socket2::SockAddr::from(std::net::SocketAddr::new(address, 0));
    let mut name = [0u8; 1025];
    // SAFETY: SockAddr supplies the matching family, size and alignment.
    // The writable host buffer lives through the call. No service is requested.
    let status = unsafe {
        libc::getnameinfo(
            socket.as_ptr().cast(),
            socket.len(),
            name.as_mut_ptr().cast(),
            name.len() as _,
            std::ptr::null_mut(),
            0,
            libc::NI_NAMEREQD,
        )
    };
    if status != 0 {
        return None;
    }
    let length = name.iter().position(|&byte| byte == 0)?;
    String::from_utf8(name[..length].to_vec()).ok()
}

#[cfg(windows)]
pub fn resolve(address: IpAddr) -> Option<String> {
    if !crate::access::unrestricted() {
        return None;
    }
    use windows_sys::Win32::Networking::WinSock::{GetNameInfoW, NI_NAMEREQD};

    let _winsock = super::Winsock::start()?;
    let socket = socket2::SockAddr::from(std::net::SocketAddr::new(address, 0));
    let mut name = [0u16; 1025];
    // SAFETY: SockAddr owns a valid Winsock address throughout this call.
    // The output capacity is in UTF-16 units and no service is requested.
    let status = unsafe {
        GetNameInfoW(
            socket.as_ptr().cast(),
            socket.len() as _,
            name.as_mut_ptr(),
            name.len() as u32,
            std::ptr::null_mut(),
            0,
            NI_NAMEREQD as i32,
        )
    };
    if status != 0 {
        return None;
    }
    let length = name.iter().position(|&unit| unit == 0)?;
    String::from_utf16(&name[..length]).ok()
}

#[cfg(not(any(unix, windows)))]
pub fn resolve(_: IpAddr) -> Option<String> {
    None
}
