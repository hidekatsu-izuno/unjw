//! Resolves Java host names with the platform resolver.

use std::{collections::HashSet, net::SocketAddr};

#[cfg(any(unix, windows))]
use std::net::{SocketAddrV4, SocketAddrV6};

const IPV4: i32 = 1;
const IPV6: i32 = 2;
const IPV4_FIRST: i32 = 4;
const IPV6_FIRST: i32 = 8;

#[derive(Clone, Copy)]
enum Family {
    V4,
    V6,
    Both,
}

#[derive(Default)]
pub(super) struct Lookup {
    name: Vec<u16>,
    remaining: Option<usize>,
    addresses: Vec<SocketAddr>,
}

impl Lookup {
    pub(super) fn start(&mut self, length: i32) {
        self.name.clear();
        self.addresses.clear();
        self.remaining = usize::try_from(length).ok();
    }

    pub(super) fn word(&mut self, mut word: u64) {
        if let Some(remaining) = &mut self.remaining {
            let count = (*remaining).min(4);
            for _ in 0..count {
                self.name.push(word as u16);
                word >>= 16;
            }
            *remaining -= count;
        }
    }

    pub(super) fn take_name(&mut self) -> Option<String> {
        if self.remaining.take() != Some(0) || self.name.is_empty() || self.name.contains(&0) {
            return None;
        }
        String::from_utf16(&self.name).ok()
    }

    pub(super) fn set_addresses(&mut self, addresses: Vec<SocketAddr>) -> i32 {
        let length = addresses.len();
        // The guest snapshots three words per address.
        if length == 0 || length > (i32::MAX / 3) as usize {
            self.addresses.clear();
            return -1;
        }
        self.addresses = addresses;
        length as i32
    }

    pub(super) fn entry(&self, index: i32, part: i32) -> u64 {
        match (self.addresses.get(index as usize), part) {
            (Some(SocketAddr::V4(_)), 0) => 4,
            (Some(SocketAddr::V4(address)), 1) => {
                u64::from(u32::from_be_bytes(address.ip().octets()))
            }
            (Some(SocketAddr::V6(address)), 0) => 6 | (u64::from(address.scope_id()) << 32),
            (Some(SocketAddr::V6(address)), 1 | 2) => {
                let offset = (part as usize - 1) * 8;
                u64::from_le_bytes(
                    address.ip().octets()[offset..offset + 8]
                        .try_into()
                        .unwrap(),
                )
            }
            _ => 0,
        }
    }
}

pub(in crate::runtime_cli) fn resolve(name: Option<String>, policy: i32) -> Vec<SocketAddr> {
    if !crate::runtime_cli::network::allowed() {
        return Vec::new();
    }
    let Some(name) = name else {
        return Vec::new();
    };
    let family = match policy & (IPV4 | IPV6) {
        IPV4 => Family::V4,
        IPV6 => Family::V6,
        3 => Family::Both,
        _ => return Vec::new(),
    };
    let mut addresses = if super::access::outgoing_unrestricted() {
        system_lookup(&name, family)
    } else {
        super::access::pinned(&name)
    };
    apply_policy(&mut addresses, family, policy);
    addresses
}

pub(in crate::runtime_cli) fn java_policy(prefer_ipv4: bool, prefer_ipv6: Option<&str>) -> i32 {
    if prefer_ipv4 {
        return IPV4;
    }
    let order = match prefer_ipv6 {
        Some(value) if value.eq_ignore_ascii_case("true") => IPV6_FIRST,
        Some(value) if value.eq_ignore_ascii_case("system") => 0,
        _ => IPV4_FIRST,
    };
    IPV4 | IPV6 | order
}

fn apply_policy(addresses: &mut Vec<SocketAddr>, family: Family, policy: i32) {
    let mut seen = HashSet::new();
    addresses.retain(|address| {
        let matches_family = match family {
            Family::V4 => address.is_ipv4(),
            Family::V6 => address.is_ipv6(),
            Family::Both => true,
        };
        matches_family && seen.insert(address.ip())
    });
    if policy & IPV4_FIRST != 0 {
        addresses.sort_by_key(SocketAddr::is_ipv6);
    } else if policy & IPV6_FIRST != 0 {
        addresses.sort_by_key(SocketAddr::is_ipv4);
    }
}

#[cfg(unix)]
fn system_lookup(name: &str, family: Family) -> Vec<SocketAddr> {
    use std::{ffi::CString, mem::size_of, ptr};

    let Ok(name) = CString::new(name) else {
        return Vec::new();
    };
    let hints = libc::addrinfo {
        ai_flags: libc::AI_CANONNAME,
        ai_family: match family {
            Family::V4 => libc::AF_INET,
            Family::V6 => libc::AF_INET6,
            Family::Both => libc::AF_UNSPEC,
        },
        ai_socktype: 0,
        ai_protocol: 0,
        ai_addrlen: 0,
        ai_addr: ptr::null_mut(),
        ai_canonname: ptr::null_mut(),
        ai_next: ptr::null_mut(),
    };
    let mut result = ptr::null_mut();
    // SAFETY: The name is NUL terminated; no service or port is requested. A
    // successful call transfers the list until freeaddrinfo.
    if unsafe { libc::getaddrinfo(name.as_ptr(), ptr::null(), &hints, &mut result) } != 0
        || result.is_null()
    {
        return Vec::new();
    }
    struct Addresses(*mut libc::addrinfo);
    impl Drop for Addresses {
        fn drop(&mut self) {
            // SAFETY: This guard owns the non-null list from the successful lookup.
            unsafe { libc::freeaddrinfo(self.0) };
        }
    }
    let list = Addresses(result);
    let mut addresses = Vec::new();
    let mut next = list.0;
    // SAFETY: Only inspect the address layout matching ai_family and ai_addrlen.
    unsafe {
        while let Some(entry) = next.as_ref() {
            let length = entry.ai_addrlen as usize;
            if !entry.ai_addr.is_null() {
                match entry.ai_family {
                    libc::AF_INET if length >= size_of::<libc::sockaddr_in>() => {
                        let address = &*entry.ai_addr.cast::<libc::sockaddr_in>();
                        let octets = address.sin_addr.s_addr.to_ne_bytes();
                        addresses.push(SocketAddrV4::new(octets.into(), 0).into());
                    }
                    libc::AF_INET6 if length >= size_of::<libc::sockaddr_in6>() => {
                        let address = &*entry.ai_addr.cast::<libc::sockaddr_in6>();
                        let octets = address.sin6_addr.s6_addr;
                        addresses.push(
                            SocketAddrV6::new(octets.into(), 0, 0, address.sin6_scope_id).into(),
                        );
                    }
                    _ => {}
                }
            }
            next = entry.ai_next;
        }
    }
    addresses
}

#[cfg(windows)]
fn system_lookup(name: &str, family: Family) -> Vec<SocketAddr> {
    use std::{mem::size_of, ptr};
    use windows_sys::Win32::Networking::WinSock::{
        ADDRINFOW, AF_INET, AF_INET6, AF_UNSPEC, AI_CANONNAME, FreeAddrInfoW, GetAddrInfoW,
        SOCKADDR_IN, SOCKADDR_IN6,
    };

    let Some(_winsock) = super::Winsock::start() else {
        return Vec::new();
    };
    let name = name.encode_utf16().chain([0]).collect::<Vec<_>>();
    let hints = ADDRINFOW {
        ai_flags: AI_CANONNAME as i32,
        ai_family: i32::from(match family {
            Family::V4 => AF_INET,
            Family::V6 => AF_INET6,
            Family::Both => AF_UNSPEC,
        }),
        ..ADDRINFOW::default()
    };
    let mut result = ptr::null_mut();
    // SAFETY: GetAddrInfoW borrows the terminated name and returns an owned list.
    if unsafe { GetAddrInfoW(name.as_ptr(), ptr::null(), &hints, &mut result) } != 0
        || result.is_null()
    {
        return Vec::new();
    }
    struct Addresses(*mut ADDRINFOW);
    impl Drop for Addresses {
        fn drop(&mut self) {
            // SAFETY: This guard owns the non-null list from the successful lookup.
            unsafe { FreeAddrInfoW(self.0) };
        }
    }
    let list = Addresses(result);
    let mut addresses = Vec::new();
    let mut next = list.0;
    // SAFETY: Winsock supplies the union member corresponding to ai_family.
    unsafe {
        while let Some(entry) = next.as_ref() {
            if !entry.ai_addr.is_null() {
                match u16::try_from(entry.ai_family).ok() {
                    Some(AF_INET) if entry.ai_addrlen >= size_of::<SOCKADDR_IN>() => {
                        let address = &*entry.ai_addr.cast::<SOCKADDR_IN>();
                        let octets = address.sin_addr.S_un.S_addr.to_ne_bytes();
                        addresses.push(SocketAddrV4::new(octets.into(), 0).into());
                    }
                    Some(AF_INET6) if entry.ai_addrlen >= size_of::<SOCKADDR_IN6>() => {
                        let address = &*entry.ai_addr.cast::<SOCKADDR_IN6>();
                        let octets = address.sin6_addr.u.Byte;
                        addresses.push(
                            SocketAddrV6::new(octets.into(), 0, 0, address.Anonymous.sin6_scope_id)
                                .into(),
                        );
                    }
                    _ => {}
                }
            }
            next = entry.ai_next;
        }
    }
    addresses
}

#[cfg(not(any(unix, windows)))]
fn system_lookup(name: &str, _family: Family) -> Vec<SocketAddr> {
    use std::net::ToSocketAddrs;

    (name, 0)
        .to_socket_addrs()
        .map(|addresses| addresses.collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_families_and_keeps_stable_ordering_and_scope() {
        let original = [
            "[fe80::1%3]:0".parse().unwrap(),
            "192.0.2.2:0".parse().unwrap(),
            "[fe80::1%4]:0".parse().unwrap(),
            "[2001:db8::1]:0".parse().unwrap(),
            "192.0.2.1:0".parse().unwrap(),
        ];
        let [v6a, v4a, _, v6b, v4b] = original;
        for (family, order, expected) in [
            (Family::Both, 0, vec![v6a, v4a, v6b, v4b]),
            (Family::Both, IPV4_FIRST, vec![v4a, v4b, v6a, v6b]),
            (Family::Both, IPV6_FIRST, vec![v6a, v6b, v4a, v4b]),
            (Family::V4, 0, vec![v4a, v4b]),
            (Family::V6, 0, vec![v6a, v6b]),
        ] {
            let mut addresses = original.to_vec();
            apply_policy(&mut addresses, family, order);
            assert_eq!(addresses, expected);
        }
        let mut lookup = Lookup::default();
        assert_eq!(lookup.set_addresses(vec![v6a, v4a]), 2);
        assert_eq!(lookup.entry(0, 0), 6 | (3 << 32));
        assert_eq!(lookup.entry(0, 1), 0x80fe);
        assert_eq!(lookup.entry(0, 2), 1 << 56);
        assert_eq!(lookup.entry(1, 1), 0xc0000202);
    }
}
