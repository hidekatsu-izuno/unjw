use crate::runtime_cli::MutexExt;
use std::{
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6},
    os::fd::AsRawFd,
    sync::OnceLock,
};

use socket2::{Domain, Protocol, SockAddr, SockAddrStorage, Socket, Type};

use super::super::{
    Datagrams, abi,
    inherited::{SocketFile, status},
    options::Name,
};

pub(super) fn capability(kind: i32) -> bool {
    match kind {
        0 => {
            static REUSE_PORT: OnceLock<bool> = OnceLock::new();
            *REUSE_PORT.get_or_init(|| {
                Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
                    .and_then(|socket| socket.set_reuse_port(true))
                    .is_ok()
            })
        }
        // A Linux dual-stack socket accepts IPv4 membership and both option levels.
        1..=3 => true,
        _ => false,
    }
}

impl Datagrams {
    pub(super) fn open_host_udp(&mut self, ipv6: bool, reuse: bool) -> i32 {
        if !crate::runtime_cli::network::allowed() {
            return abi::FAILED;
        }
        let create = || {
            let domain = if ipv6 { Domain::IPV6 } else { Domain::IPV4 };
            let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
            if ipv6 {
                socket.set_only_v6(false)?;
                socket.set_multicast_hops_v6(1)?;
                multicast_all(socket.set_multicast_all_v6(false))?;
            }
            multicast_all(socket.set_multicast_all_v4(false))?;
            if reuse {
                socket.set_reuse_address(true)?;
            }
            socket.set_nonblocking(true)?;
            Ok(SocketFile::new(socket, Type::DGRAM))
        };
        create().map_or_else(status, |socket| self.insert_host_socket(socket))
    }
}

impl SocketFile {
    pub(in crate::runtime_cli::datagrams) fn multicast_option(
        &self,
        name: Name,
        value: Option<i32>,
    ) -> Option<io::Result<i32>> {
        use Name::*;
        let socket = &self.socket;
        if let Some(value) = value {
            let octet = || {
                u8::try_from(value)
                    .map(u32::from)
                    .map_err(|_| io::ErrorKind::InvalidInput.into())
            };
            let result = match name {
                ReusePort => socket.set_reuse_port(value != 0),
                TrafficClass4 => octet().and_then(|value| socket.set_tos_v4(value)),
                TrafficClass6 => octet().and_then(|value| socket.set_tclass_v6(value)),
                MulticastInterface4 | MulticastInterface6 => {
                    return Some(
                        self.multicast_interface(name == MulticastInterface6, Some(value)),
                    );
                }
                MulticastHops4 => octet().and_then(|value| socket.set_multicast_ttl_v4(value)),
                MulticastHops6 => octet().and_then(|value| socket.set_multicast_hops_v6(value)),
                MulticastLoop4 => socket.set_multicast_loop_v4(value != 0),
                MulticastLoop6 => socket.set_multicast_loop_v6(value != 0),
                _ => return None,
            };
            return Some(result.map(|()| 0));
        }
        Some(match name {
            ReusePort => socket.reuse_port().map(i32::from),
            TrafficClass4 => socket.tos_v4().map(|value| value as i32),
            TrafficClass6 => socket.tclass_v6().map(|value| value as i32),
            MulticastInterface4 | MulticastInterface6 => {
                self.multicast_interface(name == MulticastInterface6, None)
            }
            MulticastHops4 => socket.multicast_ttl_v4().map(|value| value as i32),
            MulticastHops6 => socket.multicast_hops_v6().map(|value| value as i32),
            MulticastLoop4 => socket.multicast_loop_v4().map(i32::from),
            MulticastLoop6 => socket.multicast_loop_v6().map(i32::from),
            _ => return None,
        })
    }

    pub(in crate::runtime_cli::datagrams) fn udp_endpoint(
        &self,
        address: SocketAddr,
        connect: bool,
    ) -> i32 {
        let result = || -> io::Result<()> {
            let address = self.host_address(address, !connect)?;
            let mut bound = self.udp_bound.lock_unpoisoned();
            if connect {
                let before = self.local_ip_address()?;
                self.socket.connect(&address)?;
                if bound.is_none() {
                    let port = self.local_ip_address()?.port();
                    *bound = Some(SocketAddr::new(before.ip(), port));
                }
            } else {
                self.socket.bind(&address)?;
                *bound = Some(self.local_ip_address()?);
            }
            Ok(())
        };
        result().map_or_else(status, |()| 0)
    }

    pub(in crate::runtime_cli::datagrams) fn disconnect_udp(&self) -> i32 {
        if !self.is_datagram() {
            return abi::FAILED;
        }
        if self.socket.peer_addr().is_err() {
            return 0;
        }
        let original = self
            .udp_bound
            .lock_unpoisoned()
            .or_else(|| self.local_ip_address().ok());
        if let Err(error) = rustix::net::connect_unspec(&self.socket) {
            return status(error.into());
        }
        if let Some(original) = original
            && self
                .local_ip_address()
                .is_ok_and(|current| current != original)
        {
            // Linux can release an automatically allocated port. Rebind the
            // same socket so memberships, options and descriptor aliases stay live.
            // DatagramChannelImpl can repair the socket itself if this bind fails.
            let _ = self.socket.bind(&SockAddr::from(original));
        }
        0
    }

    fn local_ip_address(&self) -> io::Result<SocketAddr> {
        self.socket
            .local_addr()?
            .as_socket()
            .ok_or(io::ErrorKind::InvalidInput.into())
    }

    pub(super) fn membership4(
        &self,
        interface: u32,
        group: u32,
        source: u32,
        filter: bool,
        enable: bool,
    ) -> i32 {
        let group = Ipv4Addr::from(group);
        let interface = Ipv4Addr::from(interface);
        let source = Ipv4Addr::from(source);
        let socket = &self.socket;
        let result = if filter {
            let request = libc::ip_mreq_source {
                imr_multiaddr: in_addr(group),
                imr_interface: in_addr(interface),
                imr_sourceaddr: in_addr(source),
            };
            let option = if enable {
                libc::IP_BLOCK_SOURCE
            } else {
                libc::IP_UNBLOCK_SOURCE
            };
            set_option(socket, libc::IPPROTO_IP, option, &request)
        } else {
            match (source.is_unspecified(), enable) {
                (true, true) => socket.join_multicast_v4(&group, &interface),
                (true, false) => socket.leave_multicast_v4(&group, &interface),
                (false, true) => socket.join_ssm_v4(&source, &group, &interface),
                (false, false) => socket.leave_ssm_v4(&source, &group, &interface),
            }
        };
        membership_status(result, enable)
    }

    pub(super) fn membership6(
        &self,
        interface: u32,
        group: (u64, u64),
        source: Option<(u64, u64)>,
        filter: bool,
        enable: bool,
    ) -> i32 {
        let group = ipv6(group);
        let socket = &self.socket;
        let result = if let Some(source) = source {
            let request = GroupSourceRequest {
                gsr_interface: interface,
                gsr_group: storage(group, interface),
                gsr_source: storage(ipv6(source), interface),
            };
            let option = match (filter, enable) {
                (false, true) => libc::MCAST_JOIN_SOURCE_GROUP,
                (false, false) => libc::MCAST_LEAVE_SOURCE_GROUP,
                (true, true) => libc::MCAST_BLOCK_SOURCE,
                (true, false) => libc::MCAST_UNBLOCK_SOURCE,
            };
            set_option(socket, libc::IPPROTO_IPV6, option, &request)
        } else if filter {
            return abi::FAILED;
        } else if enable {
            socket.join_multicast_v6(&group, interface)
        } else {
            socket.leave_multicast_v6(&group, interface)
        };
        membership_status(result, enable)
    }

    pub(in crate::runtime_cli::datagrams) fn multicast_interface(
        &self,
        ipv6: bool,
        value: Option<i32>,
    ) -> io::Result<i32> {
        match (ipv6, value) {
            (false, None) => self
                .socket
                .multicast_if_v4()
                .map(|address| u32::from(address) as i32),
            (true, None) => self.socket.multicast_if_v6().map(|index| index as i32),
            (false, Some(value)) => self
                .socket
                .set_multicast_if_v4(&Ipv4Addr::from(value as u32))
                .map(|()| 0),
            (true, Some(value)) => self
                .socket
                .set_multicast_if_v6(u32::try_from(value).map_err(|_| io::ErrorKind::InvalidInput)?)
                .map(|()| 0),
        }
    }
}

fn ipv6((low, high): (u64, u64)) -> Ipv6Addr {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&low.to_le_bytes());
    bytes[8..].copy_from_slice(&high.to_le_bytes());
    Ipv6Addr::from(bytes)
}

fn in_addr(address: Ipv4Addr) -> libc::in_addr {
    libc::in_addr {
        s_addr: u32::from_ne_bytes(address.octets()),
    }
}

// Keep socket2's transparent sockaddr_storage wrapper intact, including
// the IPv6 scope ID. Verify the Linux ABI on each supported architecture.
#[repr(C)]
struct GroupSourceRequest {
    gsr_interface: u32,
    gsr_group: SockAddrStorage,
    gsr_source: SockAddrStorage,
}

const _: () = {
    use libc::group_source_req as Kernel;
    use std::mem::{align_of, offset_of, size_of};
    type Request = GroupSourceRequest;
    assert!(size_of::<Request>() == size_of::<Kernel>());
    assert!(align_of::<Request>() == align_of::<Kernel>());
    assert!(offset_of!(Request, gsr_interface) == offset_of!(Kernel, gsr_interface));
    assert!(offset_of!(Request, gsr_group) == offset_of!(Kernel, gsr_group));
    assert!(offset_of!(Request, gsr_source) == offset_of!(Kernel, gsr_source));
};

fn storage(address: Ipv6Addr, interface: u32) -> SockAddrStorage {
    SockAddr::from(SocketAddrV6::new(address, 0, 0, interface)).as_storage()
}

fn set_option<T>(socket: &Socket, level: i32, option: i32, value: &T) -> io::Result<()> {
    // SAFETY: Each caller pairs its fixed Linux option with the kernel's request struct.
    let result = unsafe {
        libc::setsockopt(
            socket.as_raw_fd(),
            level,
            option,
            std::ptr::from_ref(value).cast(),
            std::mem::size_of_val(value) as _,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn multicast_all(result: io::Result<()>) -> io::Result<()> {
    result.or_else(|error| {
        if error.raw_os_error() == Some(libc::ENOPROTOOPT) {
            Ok(())
        } else {
            Err(error)
        }
    })
}

fn membership_status(result: io::Result<()>, enable: bool) -> i32 {
    match result {
        Ok(()) => 0,
        Err(error)
            if enable
                && matches!(
                    error.raw_os_error(),
                    Some(libc::ENOPROTOOPT | libc::EOPNOTSUPP)
                ) =>
        {
            abi::UNAVAILABLE
        }
        Err(error) => status(error),
    }
}
