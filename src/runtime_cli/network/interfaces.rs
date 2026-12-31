//! Snapshots the configured addresses used by OpenJDK's NetworkInterface.

mod properties;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::platform_interfaces;

use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
};

pub(in crate::runtime_cli) use properties::{PropertyValue, property};

pub(in crate::runtime_cli) struct Interface {
    pub name: String,
    pub display_name: Option<Vec<u16>>,
    pub index: u32,
    pub addresses: Vec<Binding>,
}

#[derive(Clone)]
pub(in crate::runtime_cli) struct Binding {
    pub address: SocketAddr,
    pub prefix: u16,
    pub broadcast: Option<Ipv4Addr>,
}

pub(super) fn snapshot(ipv4_only: bool) -> io::Result<Vec<u8>> {
    records(ipv4_only).map(|interfaces| encode(&interfaces, cfg!(windows)))
}

pub(in crate::runtime_cli) fn records(ipv4_only: bool) -> io::Result<Vec<Interface>> {
    if !crate::runtime_cli::network::unrestricted() {
        return Ok(Vec::new());
    }
    platform_interfaces(ipv4_only)
}

pub(in crate::runtime_cli) fn parent_position(
    interfaces: &[Interface],
    name: &str,
) -> Option<usize> {
    let (parent, _) = name.split_once(':')?;
    interfaces.iter().position(|entry| entry.name == parent)
}

fn encode(interfaces: &[Interface], windows: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend((interfaces.len() as u32).to_le_bytes());
    for interface in interfaces {
        let parent = parent_position(interfaces, &interface.name);
        bytes.extend((interface.name.encode_utf16().count() as u32).to_le_bytes());
        bytes.extend(interface.name.encode_utf16().flat_map(u16::to_le_bytes));
        bytes.extend(interface.index.to_le_bytes());
        bytes.extend(parent.map_or(-1, |index| index as i32).to_le_bytes());
        bytes.extend((interface.addresses.len() as u32).to_le_bytes());
        for binding in &interface.addresses {
            let length = if binding.address.is_ipv4() { 4 } else { 16 };
            bytes.push(length);
            let scope = match binding.address {
                SocketAddr::V4(address) => {
                    bytes.extend(address.ip().octets());
                    0
                }
                SocketAddr::V6(address) => {
                    bytes.extend(address.ip().octets());
                    address.scope_id()
                }
            };
            bytes.extend(scope.to_le_bytes());
            bytes.extend(binding.prefix.to_le_bytes());
            bytes.push(u8::from(binding.broadcast.is_some()));
            if let Some(broadcast) = binding.broadcast {
                bytes.extend(broadcast.octets());
            }
        }
    }
    // The optional platform flag and display names follow the original snapshot records.
    if windows || interfaces.iter().any(|entry| entry.display_name.is_some()) {
        bytes.push(u8::from(windows));
        for interface in interfaces {
            if let Some(name) = &interface.display_name {
                bytes.extend((name.len() as i32).to_le_bytes());
                bytes.extend(name.iter().flat_map(|unit| unit.to_le_bytes()));
            } else {
                bytes.extend((-1_i32).to_le_bytes());
            }
        }
    }
    bytes
}

#[cfg(unix)]
struct IfAddresses(*mut libc::ifaddrs);

#[cfg(unix)]
impl IfAddresses {
    fn read() -> io::Result<Self> {
        let mut list = std::ptr::null_mut();
        // SAFETY: On success, getifaddrs supplies an owned linked list.
        if unsafe { libc::getifaddrs(&mut list) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(list))
    }

    fn named(&self) -> impl Iterator<Item = (&libc::ifaddrs, &std::ffi::CStr)> {
        // SAFETY: The entries and strings remain valid for the lifetime of the list.
        std::iter::successors(unsafe { self.0.as_ref() }, |entry| unsafe {
            entry.ifa_next.as_ref()
        })
        .filter_map(|entry| {
            if entry.ifa_name.is_null() {
                return None;
            }
            // SAFETY: getifaddrs owns each NUL-terminated name until the
            // list is freed. Both references borrow this list guard.
            let name = unsafe { std::ffi::CStr::from_ptr(entry.ifa_name) };
            Some((entry, name))
        })
    }
}

#[cfg(unix)]
impl Drop for IfAddresses {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: The list belongs to this guard after a successful getifaddrs.
            unsafe { libc::freeifaddrs(self.0) };
        }
    }
}

#[cfg(unix)]
fn broadcast_address(entry: &libc::ifaddrs) -> *const libc::sockaddr {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        entry.ifa_ifu
    }
    #[cfg(any(
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    ))]
    {
        entry.ifa_dstaddr
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    )))]
    {
        let _ = entry;
        std::ptr::null()
    }
}

#[cfg(unix)]
fn platform_interfaces(ipv4_only: bool) -> io::Result<Vec<Interface>> {
    use super::unix_address::{Source, read};
    use std::ffi::{CStr, CString};

    fn index_of(name: &CStr) -> u32 {
        // SAFETY: the borrowed name is NUL-terminated and valid for this call.
        unsafe { libc::if_nametoindex(name.as_ptr()) }
    }

    let list = IfAddresses::read()?;
    let mut interfaces: Vec<Interface> = Vec::new();
    #[cfg(target_os = "linux")]
    let mut hidden_v6 = std::collections::HashSet::new();
    for (entry, raw_name) in list.named() {
        // SAFETY: All addresses below belong to this live getifaddrs
        // record. Only inspect the broadcast union for broadcast interfaces.
        let (address, mask, candidate) = unsafe {
            let Some(address) = read(entry.ifa_addr, Source::Interface) else {
                continue;
            };
            let mask = read(entry.ifa_netmask, Source::Mask);
            let candidate = if address.is_ipv4()
                && entry.ifa_flags & libc::IFF_BROADCAST as libc::c_uint != 0
            {
                read(broadcast_address(entry), Source::Interface)
            } else {
                None
            };
            (address, mask, candidate)
        };
        if ipv4_only && address.is_ipv6() {
            // Remember filtered interfaces so the AF_PACKET pass does
            // not mistake an IPv6-only interface for an unconfigured one.
            #[cfg(target_os = "linux")]
            hidden_v6.insert(raw_name);
            continue;
        }
        let name = raw_name.to_string_lossy();
        let index = if let Some(interface) = interfaces.iter().position(|entry| entry.name == name)
        {
            interface
        } else {
            let mut index = index_of(raw_name);
            if index == 0
                && let Some(end) = raw_name.to_bytes().iter().position(|&b| b == b':')
            {
                // Preserve the native bytes even for non-UTF-8 interface aliases.
                let base = CString::new(&raw_name.to_bytes()[..end]).expect("CStr prefix");
                index = index_of(&base);
            }
            let position = interfaces.len();
            interfaces.push(Interface {
                name: name.into_owned(),
                display_name: None,
                index,
                addresses: Vec::new(),
            });
            position
        };
        let prefix = match mask {
            Some(SocketAddr::V4(mask)) => u32::from(*mask.ip()).leading_ones(),
            Some(SocketAddr::V6(mask)) => u128::from(*mask.ip()).leading_ones(),
            None => 0,
        };
        let broadcast =
            if address.is_ipv4() && entry.ifa_flags & libc::IFF_BROADCAST as libc::c_uint != 0 {
                match (candidate, address, mask) {
                    (Some(SocketAddr::V4(broadcast)), _, _) => Some(*broadcast.ip()),
                    (None, SocketAddr::V4(address), Some(SocketAddr::V4(mask))) => Some(
                        Ipv4Addr::from(u32::from(*address.ip()) | !u32::from(*mask.ip())),
                    ),
                    _ => None,
                }
            } else {
                None
            };
        interfaces[index].addresses.push(Binding {
            address,
            prefix: prefix as u16,
            broadcast,
        });
    }
    // Linux provides a link-layer entry even for interfaces without IP
    // addresses. Append those after the address pass to retain the order
    // of configured interfaces and the IPv4-only filter.
    #[cfg(target_os = "linux")]
    for (entry, raw) in list.named() {
        if entry.ifa_addr.is_null() {
            continue;
        }
        // SAFETY: The list owns this non-null address header.
        let family = unsafe { (&raw const (*entry.ifa_addr).sa_family).read_unaligned() };
        if i32::from(family) != libc::AF_PACKET || hidden_v6.contains(raw) {
            continue;
        }
        let name = raw.to_string_lossy();
        if interfaces.iter().any(|iface| iface.name == name) {
            continue;
        }
        interfaces.push(Interface {
            name: name.into_owned(),
            display_name: None,
            index: index_of(raw),
            addresses: Vec::new(),
        });
    }
    // The Unix JDK exposes addresses of virtual aliases on their parent
    // as well as through the individual alias.
    let aliases: Vec<_> = interfaces
        .iter()
        .filter_map(|entry| {
            let (parent, _) = entry.name.split_once(':')?;
            let parent = interfaces.iter().position(|entry| entry.name == parent)?;
            Some((parent, entry.addresses.clone()))
        })
        .collect();
    for (parent, addresses) in aliases {
        interfaces[parent].addresses.extend(addresses);
    }
    Ok(interfaces)
}

#[cfg(not(any(unix, windows)))]
fn platform_interfaces(_: bool) -> io::Result<Vec<Interface>> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}
