//! Live NetworkInterface properties.

use std::io;

#[derive(Clone, Copy)]
pub(super) enum Property {
    Up,
    Loopback,
    PointToPoint,
    Multicast,
    Mtu,
    HardwareAddress,
}

pub(crate) enum PropertyValue {
    Number(i32),
    Bytes(Vec<u8>),
}

pub(crate) fn property(name: Option<&str>, index: i32, kind: i32) -> io::Result<PropertyValue> {
    if !crate::runtime_cli::network::unrestricted() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let property = match kind {
        0 => Property::Up,
        1 => Property::Loopback,
        2 => Property::PointToPoint,
        3 => Property::Multicast,
        4 => Property::Mtu,
        5 => Property::HardwareAddress,
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    platform_property(name, index, property)
}

#[cfg(unix)]
fn flag(property: Property, flags: libc::c_uint) -> PropertyValue {
    let mask = match property {
        Property::Up => libc::IFF_UP | libc::IFF_RUNNING,
        Property::Loopback => libc::IFF_LOOPBACK,
        Property::PointToPoint => libc::IFF_POINTOPOINT,
        Property::Multicast => libc::IFF_MULTICAST,
        Property::Mtu | Property::HardwareAddress => unreachable!(),
    } as libc::c_uint;
    PropertyValue::Number(i32::from(flags & mask == mask))
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn platform_property(name: Option<&str>, _: i32, property: Property) -> io::Result<PropertyValue> {
    use socket2::{Domain, Socket, Type};
    use std::os::fd::AsRawFd;

    let name = name
        .filter(|name| name.len() < libc::IFNAMSIZ && !name.is_empty())
        .ok_or(io::ErrorKind::InvalidInput)?;
    let mut request = libc::ifreq {
        ifr_name: [0; libc::IFNAMSIZ],
        ifr_ifru: libc::__c_anonymous_ifr_ifru {
            ifru_hwaddr: libc::sockaddr {
                sa_family: 0,
                sa_data: [0; 14],
            },
        },
    };
    for (destination, byte) in request.ifr_name.iter_mut().zip(name.bytes()) {
        *destination = byte as libc::c_char;
    }
    let socket = match Socket::new(Domain::IPV4, Type::DGRAM, None) {
        Err(error)
            if matches!(
                error.raw_os_error(),
                Some(libc::EPROTONOSUPPORT | libc::EAFNOSUPPORT)
            ) =>
        {
            Socket::new(Domain::IPV6, Type::DGRAM, None)?
        }
        socket => socket?,
    };
    let command = match property {
        Property::Mtu => libc::SIOCGIFMTU,
        Property::HardwareAddress => libc::SIOCGIFHWADDR,
        _ => libc::SIOCGIFFLAGS,
    };
    // SAFETY: The kernel writes the union member specified by command.
    if unsafe { libc::ioctl(socket.as_raw_fd(), command as _, &mut request) } < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The successful ioctl initialized the field selected by property.
    Ok(unsafe {
        match property {
            Property::Mtu => PropertyValue::Number(request.ifr_ifru.ifru_mtu),
            Property::HardwareAddress => {
                let octets = &request.ifr_ifru.ifru_hwaddr.sa_data[..6];
                let bytes = if octets.iter().any(|&octet| octet != 0) {
                    octets.iter().map(|&octet| octet as u8).collect()
                } else {
                    Vec::new()
                };
                PropertyValue::Bytes(bytes)
            }
            _ => flag(property, request.ifr_ifru.ifru_flags as u16 as libc::c_uint),
        }
    })
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
fn platform_property(name: Option<&str>, _: i32, property: Property) -> io::Result<PropertyValue> {
    let name = name.ok_or(io::ErrorKind::InvalidInput)?;
    let list = super::IfAddresses::read()?;
    let mut interfaces = list
        .named()
        .filter_map(|(entry, raw)| (raw.to_bytes() == name.as_bytes()).then_some(entry));
    match property {
        Property::Mtu | Property::HardwareAddress => link_property(interfaces, property),
        _ => interfaces
            .next()
            .map(|entry| flag(property, entry.ifa_flags as libc::c_uint))
            .ok_or_else(|| io::ErrorKind::NotFound.into()),
    }
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "dragonfly",
    target_os = "openbsd",
    target_os = "netbsd",
))]
fn link_property<'a>(
    mut interfaces: impl Iterator<Item = &'a libc::ifaddrs>,
    property: Property,
) -> io::Result<PropertyValue> {
    let entry = interfaces
        .find(|entry| {
            // SAFETY: The borrowed list owns all non-null addresses.
            unsafe { entry.ifa_addr.as_ref() }
                .is_some_and(|address| i32::from(address.sa_family) == libc::AF_LINK)
        })
        .ok_or(io::ErrorKind::NotFound)?;
    match property {
        Property::HardwareAddress => {
            // The link address has a variable tail containing the name
            // followed immediately by the hardware address.
            let link = entry.ifa_addr.cast::<libc::sockaddr_dl>();
            // SAFETY: AF_LINK identifies the fixed header in the live list.
            let (name_length, address_length, length) = unsafe {
                (
                    (*link).sdl_nlen as usize,
                    (*link).sdl_alen as usize,
                    (*link).sdl_len as usize,
                )
            };
            let start = std::mem::offset_of!(libc::sockaddr_dl, sdl_data) + name_length;
            let bytes = if address_length == 6 && start + address_length <= length {
                // SAFETY: The checked range fits within this live AF_LINK record.
                unsafe { std::slice::from_raw_parts(link.cast::<u8>().add(start), address_length) }
                    .to_vec()
            } else {
                Vec::new()
            };
            Ok(PropertyValue::Bytes(bytes))
        }
        Property::Mtu => link_mtu(entry),
        _ => unreachable!(),
    }
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "dragonfly",
    target_os = "openbsd",
))]
fn link_mtu(entry: &libc::ifaddrs) -> io::Result<PropertyValue> {
    // SAFETY: BSD attaches the link-layer if_data structure to AF_LINK entries.
    let data = unsafe { entry.ifa_data.cast::<libc::if_data>().as_ref() }
        .ok_or(io::ErrorKind::Unsupported)?;
    let mtu = i32::try_from(data.ifi_mtu).map_err(|_| io::ErrorKind::InvalidData)?;
    Ok(PropertyValue::Number(mtu))
}

#[cfg(target_os = "netbsd")]
fn link_mtu(_: &libc::ifaddrs) -> io::Result<PropertyValue> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "dragonfly",
        target_os = "openbsd",
        target_os = "netbsd",
    ))
))]
fn link_property<'a>(
    _: impl Iterator<Item = &'a libc::ifaddrs>,
    _: Property,
) -> io::Result<PropertyValue> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(windows)]
fn platform_property(_: Option<&str>, index: i32, property: Property) -> io::Result<PropertyValue> {
    super::windows::platform_property(index, property)
}

#[cfg(not(any(unix, windows)))]
fn platform_property(_: Option<&str>, _: i32, _: Property) -> io::Result<PropertyValue> {
    Err(io::ErrorKind::Unsupported.into())
}
