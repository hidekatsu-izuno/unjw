//! Host probes for the InetAddress reachability natives.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::{
    io::{self, ErrorKind},
    net::{SocketAddr, SocketAddrV4, SocketAddrV6},
    time::{Duration, Instant},
};

use socket2::{Domain, Protocol, Socket, Type};

const ECHO_PORT: u16 = 7;

#[derive(Clone, Copy)]
pub struct Request {
    destination: SocketAddr,
    source: Option<SocketAddr>,
    ttl: u32,
    timeout: Duration,
}

pub type Endpoint = (u64, u64, i32);

#[derive(Debug, PartialEq, Eq)]
#[repr(i32)]
enum ResultCode {
    Socket = -1,
    Connect = -2,
    Interrupted = -3,
    Unreachable = 0,
    Reachable = 1,
}

impl ResultCode {
    fn socket(error: io::Error) -> Self {
        if error.kind() == ErrorKind::Interrupted {
            Self::Interrupted
        } else {
            Self::Socket
        }
    }
}

pub fn probe(
    destination: SocketAddr,
    source: Option<SocketAddr>,
    ttl: i32,
    timeout_millis: i32,
) -> i32 {
    let (Ok(ttl), Ok(timeout)) = (u32::try_from(ttl), u64::try_from(timeout_millis)) else {
        return ResultCode::Unreachable as i32;
    };
    Request {
        destination,
        source,
        ttl,
        timeout: Duration::from_millis(timeout),
    }
    .probe() as i32
}

impl Request {
    pub fn run(
        length: i32,
        destination: Endpoint,
        source: Option<Endpoint>,
        ttl: i32,
        timeout_millis: i32,
    ) -> i32 {
        let Some(destination) = address(length, destination) else {
            return ResultCode::Unreachable as i32;
        };
        probe(
            destination,
            source.and_then(|source| address(length, source)),
            ttl,
            timeout_millis,
        )
    }

    fn probe(self) -> ResultCode {
        if !crate::access::permits(self.destination)
            || self.source.is_some_and(|addr| !crate::access::permits(addr)) {
            return ResultCode::Unreachable;
        }
        #[cfg(unix)]
        if let Some(result) = unix::echo(self) {
            return result;
        }
        #[cfg(windows)]
        if let Some(result) = windows::echo(self) {
            return result;
        }
        self.tcp()
    }

    fn domain(self) -> Domain {
        Domain::for_address(self.destination)
    }

    fn configure(self, socket: &Socket) -> io::Result<()> {
        if self.ttl != 0 {
            if self.destination.is_ipv4() {
                socket.set_ttl_v4(self.ttl)?;
            } else {
                socket.set_unicast_hops_v6(self.ttl)?;
            }
        }
        if let Some(source) = self.source {
            socket.bind(&source.into())?;
        }
        socket.set_nonblocking(true)
    }

    fn tcp(self) -> ResultCode {
        let socket = match Socket::new(self.domain(), Type::STREAM, Some(Protocol::TCP)) {
            Ok(socket) => socket,
            Err(error) if no_route(&error) => return ResultCode::Unreachable,
            Err(error) => return ResultCode::socket(error),
        };
        if let Err(error) = self.configure(&socket) {
            return ResultCode::socket(error);
        }
        let mut destination = self.destination;
        destination.set_port(ECHO_PORT);
        let deadline = Instant::now() + self.timeout;
        match socket.connect(&destination.into()) {
            Ok(()) => return ResultCode::Reachable,
            Err(error) if error.kind() == ErrorKind::ConnectionRefused => {
                return ResultCode::Reachable;
            }
            Err(error) if connect_pending(&error) => {}
            Err(error) if no_route(&error) => return ResultCode::Unreachable,
            Err(_) => return ResultCode::Connect,
        }
        #[cfg(unix)]
        let ready = unix::writable(&socket, deadline);
        #[cfg(windows)]
        let ready = windows::writable(&socket, deadline);
        #[cfg(not(any(unix, windows)))]
        let ready = {
            let _ = deadline;
            Ok(false)
        };
        if !matches!(ready, Ok(true)) {
            return ResultCode::Unreachable;
        }
        match socket.take_error() {
            Ok(None) => ResultCode::Reachable,
            Ok(Some(error)) if error.kind() == ErrorKind::ConnectionRefused => {
                ResultCode::Reachable
            }
            _ => ResultCode::Unreachable,
        }
    }
}

fn address(length: i32, (low, high, scope): Endpoint) -> Option<SocketAddr> {
    let first = low.to_le_bytes();
    match length {
        4 => {
            let octets: [u8; 4] = first[..4].try_into().unwrap();
            Some(SocketAddrV4::new(octets.into(), 0).into())
        }
        16 => {
            let mut octets = [0; 16];
            octets[..8].copy_from_slice(&first);
            octets[8..].copy_from_slice(&high.to_le_bytes());
            let scope = u32::try_from(scope).unwrap_or(0);
            Some(SocketAddrV6::new(octets.into(), 0, 0, scope).into())
        }
        _ => None,
    }
}

fn connect_pending(error: &io::Error) -> bool {
    #[cfg(unix)]
    if matches!(
        error.raw_os_error(),
        Some(libc::EINPROGRESS | libc::EALREADY)
    ) {
        return true;
    }
    error.kind() == ErrorKind::WouldBlock
}

fn no_route(error: &io::Error) -> bool {
    #[cfg(unix)]
    if error.raw_os_error() == Some(libc::EAFNOSUPPORT) {
        return true;
    }
    #[cfg(windows)]
    if matches!(
        error.raw_os_error(),
        Some(
            windows_sys::Win32::Networking::WinSock::WSAEAFNOSUPPORT
                | windows_sys::Win32::Networking::WinSock::WSAEPFNOSUPPORT
        )
    ) {
        return true;
    }
    matches!(
        error.kind(),
        ErrorKind::NetworkUnreachable
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkDown
            | ErrorKind::AddrNotAvailable
    )
}

#[cfg(any(unix, windows))]
fn wait_until(
    deadline: Instant,
    mut poll: impl FnMut(i32) -> io::Result<bool>,
) -> io::Result<bool> {
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let millis = remaining
            .as_nanos()
            .div_ceil(1_000_000)
            .min(i32::MAX as u128) as i32;
        match poll(millis) {
            Err(error) if error.kind() == ErrorKind::Interrupted => {
                if Instant::now() >= deadline {
                    return Ok(false);
                }
            }
            result => return result,
        }
    }
}
