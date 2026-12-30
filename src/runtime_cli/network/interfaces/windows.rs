//! Native Windows interface and address tables from IP Helper.

use std::{
    collections::HashMap,
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
    ptr, slice,
};

use windows_sys::Win32::{
    Foundation::NO_ERROR,
    NetworkManagement::{
        IpHelper::{
            ConvertInterfaceLuidToNameW, FreeMibTable, GetAnycastIpAddressTable, GetIfEntry2,
            GetIfTable2, GetUnicastIpAddressTable, IF_TYPE_SOFTWARE_LOOPBACK,
            MIB_ANYCASTIPADDRESS_TABLE, MIB_IF_ROW2, MIB_IF_TABLE2, MIB_UNICASTIPADDRESS_TABLE,
        },
        Ndis::{IfOperStatusUp, NET_IF_ACCESS_POINT_TO_POINT, NET_IF_ADMIN_STATUS_UP},
    },
    Networking::WinSock::{
        AF_INET, AF_INET6, AF_UNSPEC, IpDadStateDeprecated, IpDadStatePreferred, SOCKADDR_INET,
    },
};

use super::{
    Binding, Interface,
    properties::{Property, PropertyValue},
};

struct Table<T>(*mut T);

impl<T> Table<T> {
    fn load(fetch: impl FnOnce(*mut *mut T) -> u32) -> io::Result<Self> {
        let mut table = ptr::null_mut();
        status(fetch(&mut table))?;
        if table.is_null() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Self(table))
    }

    /// # Safety
    /// The caller must supply an aligned, initialized array of count rows of R
    /// allocated by IP Helper in this table, fitting in isize::MAX bytes.
    unsafe fn rows<R>(&self, count: u32, first: *const R) -> &[R] {
        // SAFETY: The caller guarantees an IP Helper array of count rows owned by self.
        unsafe { slice::from_raw_parts(first, count as usize) }
    }
}

impl<T> Drop for Table<T> {
    fn drop(&mut self) {
        // SAFETY: These tables are allocated by GetIfTable2/Get*IpAddressTable.
        unsafe { FreeMibTable(self.0.cast()) };
    }
}

fn status(code: u32) -> io::Result<()> {
    if code == NO_ERROR {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

pub(super) fn platform_interfaces(ipv4_only: bool) -> io::Result<Vec<Interface>> {
    let family = if ipv4_only { AF_INET } else { AF_UNSPEC };
    // SAFETY: load supplies writable storage for a MIB_IF_TABLE2 pointer.
    let adapters = Table::<MIB_IF_TABLE2>::load(|table| unsafe { GetIfTable2(table) })?;
    // SAFETY: load supplies the matching out pointer and family is valid.
    let unicast = Table::<MIB_UNICASTIPADDRESS_TABLE>::load(|table| unsafe {
        GetUnicastIpAddressTable(family, table)
    })?;
    // SAFETY: load supplies the matching out pointer and family is valid.
    let anycast = Table::<MIB_ANYCASTIPADDRESS_TABLE>::load(|table| unsafe {
        GetAnycastIpAddressTable(family, table)
    })?;
    let mut addresses = HashMap::<u64, Vec<Binding>>::new();
    // SAFETY: The table wrappers retain the backing memory for all row slices.
    let unicast_rows =
        unsafe { unicast.rows((*unicast.0).NumEntries, &raw const (*unicast.0).Table[0]) };
    for entry in unicast_rows {
        if entry.DadState == IpDadStatePreferred || entry.DadState == IpDadStateDeprecated {
            let address = binding(&entry.Address, Some(entry.OnLinkPrefixLength))?;
            addresses
                // SAFETY: The table initializes all 64 bits of the LUID union.
                .entry(unsafe { entry.InterfaceLuid.Value })
                .or_default()
                .push(address);
        }
    }
    // SAFETY: Both fields come from the same live anycast allocation.
    let anycast_rows =
        unsafe { anycast.rows((*anycast.0).NumEntries, &raw const (*anycast.0).Table[0]) };
    for entry in anycast_rows {
        let address = binding(&entry.Address, None)?;
        addresses
            // SAFETY: The table initializes all 64 bits of the LUID union.
            .entry(unsafe { entry.InterfaceLuid.Value })
            .or_default()
            .push(address);
    }

    // SAFETY: Both fields come from the same live adapter allocation.
    let rows =
        unsafe { adapters.rows((*adapters.0).NumEntries, &raw const (*adapters.0).Table[0]) };
    rows.iter()
        .map(|row| {
            let mut name = row.Description;
            name.fill(0);
            // SAFETY: The LUID is live and name has the given UTF-16 capacity.
            status(unsafe {
                ConvertInterfaceLuidToNameW(&row.InterfaceLuid, name.as_mut_ptr(), name.len())
            })?;
            let mut bindings = addresses
                // SAFETY: This adapter row contains an initialized 64-bit LUID.
                .remove(&unsafe { row.InterfaceLuid.Value })
                .unwrap_or_default();
            // OpenJDK inserts the address-table entries at the head of the list.
            bindings.reverse();
            Ok(Interface {
                name: String::from_utf16_lossy(without_nul(&name)),
                display_name: Some(without_nul(&row.Description).to_vec()),
                index: row.InterfaceIndex,
                addresses: bindings,
            })
        })
        .collect()
}

fn without_nul(units: &[u16]) -> &[u16] {
    &units[..units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len())]
}

fn binding(value: &SOCKADDR_INET, length: Option<u8>) -> io::Result<Binding> {
    // SAFETY: Select the union member indicated by si_family before reading it.
    let (address, broadcast) = unsafe {
        match value.si_family {
            AF_INET => {
                let ip = Ipv4Addr::from(value.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes());
                let broadcast = match length {
                    Some(0) => Some(Ipv4Addr::BROADCAST),
                    Some(length @ 1..=32) => {
                        let mask = u32::MAX.checked_shr(u32::from(length)).unwrap_or(0);
                        Some(Ipv4Addr::from(u32::from(ip) | mask))
                    }
                    Some(_) => return Err(io::ErrorKind::InvalidData.into()),
                    None => None,
                };
                (SocketAddr::from(SocketAddrV4::new(ip, 0)), broadcast)
            }
            AF_INET6 => {
                let ip = value.Ipv6.sin6_addr.u.Byte.into();
                let scope = value.Ipv6.Anonymous.sin6_scope_id;
                (SocketAddr::from(SocketAddrV6::new(ip, 0, 0, scope)), None)
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
    };
    Ok(Binding {
        address,
        prefix: u16::from(length.unwrap_or(0)),
        broadcast,
    })
}

pub(super) fn platform_property(index: i32, property: Property) -> io::Result<PropertyValue> {
    if let Property::Multicast = property {
        // OpenJDK treats multicast as supported on Windows.
        return Ok(PropertyValue::Number(1));
    }
    let mut row = MIB_IF_ROW2 {
        InterfaceIndex: u32::try_from(index)
            .ok()
            .filter(|&index| index != 0)
            .ok_or(io::ErrorKind::InvalidInput)?,
        ..MIB_IF_ROW2::default()
    };
    // SAFETY: The initialized row is writable and contains the requested index.
    status(unsafe { GetIfEntry2(&mut row) })?;
    Ok(match property {
        Property::Up => PropertyValue::Number(i32::from(
            row.AdminStatus == NET_IF_ADMIN_STATUS_UP && row.OperStatus == IfOperStatusUp,
        )),
        Property::Loopback => {
            PropertyValue::Number(i32::from(row.Type == IF_TYPE_SOFTWARE_LOOPBACK))
        }
        Property::PointToPoint => {
            PropertyValue::Number(i32::from(row.AccessType == NET_IF_ACCESS_POINT_TO_POINT))
        }
        Property::Mtu => {
            PropertyValue::Number(i32::try_from(row.Mtu).map_err(|_| io::ErrorKind::InvalidData)?)
        }
        Property::HardwareAddress => {
            let address = row
                .PhysicalAddress
                .get(..row.PhysicalAddressLength as usize)
                .ok_or(io::ErrorKind::InvalidData)?;
            PropertyValue::Bytes(address.to_vec())
        }
        Property::Multicast => unreachable!(),
    })
}
