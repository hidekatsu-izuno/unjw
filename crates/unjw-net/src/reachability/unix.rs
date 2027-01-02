use std::{
    io::{self, ErrorKind},
    mem::MaybeUninit,
    net::SocketAddr,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use socket2::{Protocol, SockAddr, Socket, Type};

use super::{Request, ResultCode, no_route, wait_until};

const RETRY_INTERVAL: Duration = Duration::from_secs(1);

pub(super) fn echo(request: Request) -> Option<ResultCode> {
    let ipv4 = request.destination.is_ipv4();
    let protocol = if ipv4 {
        Protocol::ICMPV4
    } else {
        Protocol::ICMPV6
    };
    // OpenJDK uses the TCP echo port when a raw ICMP socket cannot be opened.
    let socket = Socket::new(request.domain(), Type::RAW, Some(protocol)).ok()?;
    if let Err(error) = request.configure(&socket) {
        return Some(ResultCode::socket(error));
    }
    #[cfg(target_os = "linux")]
    if !ipv4 {
        let checksum_offset = 2_i32;
        use std::os::fd::AsRawFd;
        // SAFETY: Pass one live i32 with its exact byte size.
        // Linux handles the IPv6 pseudo-header checksum on this raw socket.
        // Match OpenJDK's explicit checksum offset for kernels that require it.
        unsafe {
            libc::setsockopt(
                socket.as_raw_fd(),
                libc::SOL_RAW,
                libc::IPV6_CHECKSUM,
                (&raw const checksum_offset).cast(),
                size_of::<i32>() as libc::socklen_t,
            );
        }
    }
    Some(exchange(&socket, request).unwrap_or_else(ResultCode::socket))
}

fn exchange(socket: &Socket, request: Request) -> io::Result<ResultCode> {
    static NEXT_PROBE: AtomicU64 = AtomicU64::new(0);

    let ipv4 = request.destination.is_ipv4();
    let mut query = [0_u8; 20];
    query[0] = if ipv4 { 8 } else { 128 };
    query[4..6].copy_from_slice(&(std::process::id() as u16).to_be_bytes());
    query[8..12].copy_from_slice(&std::process::id().to_be_bytes());
    query[12..].copy_from_slice(&NEXT_PROBE.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    let target = SockAddr::from(request.destination);
    let deadline = Instant::now() + request.timeout;
    let mut sequence = 1_u16;
    loop {
        query[6..8].copy_from_slice(&sequence.to_be_bytes());
        if ipv4 {
            query[2..4].fill(0);
            let checksum = checksum(&query);
            query[2..4].copy_from_slice(&checksum.to_be_bytes());
        }
        let tick = deadline.min(Instant::now() + RETRY_INTERVAL);
        if let Err(error) = socket.send_to(&query, &target) {
            if no_route(&error)
                || (cfg!(target_os = "linux") && error.kind() == ErrorKind::InvalidInput)
            {
                return Ok(ResultCode::Unreachable);
            }
            if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) {
                return Err(error);
            }
        }
        if receive(socket, tick, request.destination, &query)? {
            return Ok(ResultCode::Reachable);
        }
        if Instant::now() >= deadline {
            break;
        }
        sequence = sequence.wrapping_add(1);
    }
    Ok(ResultCode::Unreachable)
}

fn receive(
    socket: &Socket,
    deadline: Instant,
    target: SocketAddr,
    query: &[u8; 20],
) -> io::Result<bool> {
    let mut buffer = [MaybeUninit::<u8>::uninit(); 128];
    while wait(socket, PollFlags::IN, deadline)? {
        let result = rustix::net::recvfrom(socket, &mut buffer, rustix::net::RecvFlags::empty());
        match result.map_err(io::Error::from) {
            Ok(((bytes, _), _, sender)) => {
                if sender
                    .and_then(|a| SocketAddr::try_from(a).ok())
                    .is_some_and(|sender| {
                        sender.ip() == target.ip() || target.ip().is_unspecified()
                    })
                    && is_reply(target.is_ipv4(), bytes, query)
                {
                    return Ok(true);
                }
            }
            Err(error)
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
            Err(error) if no_route(&error) => return Ok(false),
            Err(error) => return Err(error),
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    Ok(false)
}

fn is_reply(ipv4: bool, packet: &[u8], query: &[u8; 20]) -> bool {
    let (header, reply_type) = if ipv4 {
        let Some(&first) = packet.first() else {
            return false;
        };
        let header = (first & 15) as usize * 4;
        if first >> 4 != 4 || header < 20 {
            return false;
        }
        (header, 0)
    } else {
        (0, 129)
    };
    packet
        .get(header..header + query.len())
        .is_some_and(|icmp| {
            icmp[..2] == [reply_type, 0] && icmp[4..6] == query[4..6] && icmp[8..] == query[8..]
        })
}

fn checksum(packet: &[u8; 20]) -> u16 {
    let mut sum = packet
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u32::from(u16::from_be_bytes(pair)))
        .sum::<u32>();
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

pub(super) fn writable(socket: &Socket, deadline: Instant) -> io::Result<bool> {
    wait(socket, PollFlags::OUT, deadline)
}

fn wait(socket: &Socket, events: PollFlags, deadline: Instant) -> io::Result<bool> {
    let mut fd = [PollFd::new(socket, events)];
    wait_until(deadline, |millis| {
        let timeout = Timespec {
            tv_sec: (millis / 1000).into(),
            tv_nsec: ((millis % 1000) * 1_000_000).into(),
        };
        Ok(poll(&mut fd, Some(&timeout))? != 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_echo_replies_for_the_current_probe() {
        let mut query = [0; 20];
        query[0] = 8;
        query[4..8].copy_from_slice(&[1, 2, 0, 1]);
        query[8..].copy_from_slice(b"currentprobe");
        assert_eq!(checksum(&query), 0x7261);
        let value = checksum(&query);
        query[2..4].copy_from_slice(&value.to_be_bytes());
        assert_eq!(checksum(&query), 0);

        let mut v4 = [0; 44];
        v4[0] = 0x46; // IPv4 with a 24-byte header.
        v4[24..].copy_from_slice(&query);
        v4[24] = 0;
        assert!(is_reply(true, &v4, &query));
        assert!(!is_reply(true, &v4[..43], &query));

        let mut v6 = query;
        v6[0] = 129;
        assert!(is_reply(false, &v6, &query));
        v6[19] ^= 1;
        assert!(!is_reply(false, &v6, &query));
    }
}
