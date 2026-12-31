//! Read only the address and scope fields of a Unix socket address.
//! In particular, BSD network masks may omit trailing zero octets.
use std::mem::{offset_of, size_of};
use std::net::{SocketAddr, SocketAddrV4, SocketAddrV6};

#[derive(Clone, Copy)]
pub(super) enum Source {
    Resolver { family: i32, len: usize },
    Interface,
    Mask,
}

/// # Safety
/// A non-null pointer must refer to a live getaddrinfo or getifaddrs
/// address matching the source. For Resolver, pass the family's actual
/// ai_family and ai_addrlen. IP records must have initialized address and
/// scope fields up to their advertised length.
pub(super) unsafe fn read(ptr: *const libc::sockaddr, source: Source) -> Option<SocketAddr> {
    if ptr.is_null() {
        return None;
    }
    let (family, len) = match source {
        Source::Resolver { family, len } => (family, len),
        Source::Interface | Source::Mask => {
            // SAFETY: getifaddrs supplies the address header. Read only the
            // header fields, without forming a reference to a full sockaddr.
            unsafe {
                #[cfg(any(
                    target_vendor = "apple",
                    target_os = "freebsd",
                    target_os = "openbsd",
                    target_os = "netbsd",
                    target_os = "dragonfly"
                ))]
                let len = usize::from((&raw const (*ptr).sa_len).read_unaligned());
                #[cfg(not(any(
                    target_vendor = "apple",
                    target_os = "freebsd",
                    target_os = "openbsd",
                    target_os = "netbsd",
                    target_os = "dragonfly"
                )))]
                let len = usize::MAX;
                (
                    i32::from((&raw const (*ptr).sa_family).read_unaligned()),
                    len,
                )
            }
        }
    };
    let mask = matches!(source, Source::Mask);
    let copy_address = |offset: usize, dst: &mut [u8]| {
        let count = len.saturating_sub(offset).min(dst.len());
        if count != 0 {
            // SAFETY: Only the IP octets are copied. The length check covers
            // shortened masks and the output is a fresh stack array.
            unsafe {
                ptr.cast::<u8>()
                    .add(offset)
                    .copy_to_nonoverlapping(dst.as_mut_ptr(), count)
            };
        }
    };
    match family {
        libc::AF_INET => {
            if !mask && len < size_of::<libc::sockaddr_in>() {
                return None;
            }
            let start = offset_of!(libc::sockaddr_in, sin_addr);
            let mut octets = [0; 4];
            copy_address(start, &mut octets);
            Some(SocketAddrV4::new(octets.into(), 0).into())
        }
        libc::AF_INET6 => {
            if !mask && len < size_of::<libc::sockaddr_in6>() {
                return None;
            }
            let start = offset_of!(libc::sockaddr_in6, sin6_addr);
            let mut octets = [0; 16];
            copy_address(start, &mut octets);
            let scope = if mask {
                0
            } else {
                // SAFETY: Non-mask IPv6 records have a full sockaddr_in6.
                unsafe {
                    (&raw const (*ptr.cast::<libc::sockaddr_in6>()).sin6_scope_id).read_unaligned()
                }
            };
            Some(SocketAddrV6::new(octets.into(), 0, 0, scope).into())
        }
        _ => None,
    }
}
