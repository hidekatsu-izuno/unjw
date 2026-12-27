use std::{
    io,
    net::{Ipv6Addr, SocketAddr},
    os::fd::{AsFd, OwnedFd},
    sync::atomic::Ordering::Relaxed,
};

use socket2::{Domain, Protocol, SockAddr, Socket, Type};
use tokio::io::{Interest, unix::AsyncFd};
use wasmtime_wasi::{async_trait, p2::Pollable};

use super::super::{
    Datagrams, Result, abi,
    inherited::{SocketFile, poll_socket, status},
    selector::{ERROR, HANGUP, PRIORITY, READ, WRITE},
};

impl Datagrams {
    pub(super) fn open_host_tcp(&mut self, ipv6: bool, reuse: bool) -> i32 {
        if !crate::runtime_cli::network::allowed() {
            return abi::FAILED;
        }
        let create = || {
            let family = if ipv6 { Domain::IPV6 } else { Domain::IPV4 };
            let socket = Socket::new(family, Type::STREAM, Some(Protocol::TCP))?;
            if ipv6 {
                socket.set_only_v6(false)?;
            }
            if reuse {
                socket.set_reuse_address(true)?;
            }
            socket.set_nonblocking(true)?;
            Ok(SocketFile::new(socket, Type::STREAM))
        };
        create().map_or_else(status, |socket| self.insert_host_socket(socket))
    }
}

impl SocketFile {
    pub(in crate::runtime_cli::datagrams) fn host_address(
        &self,
        address: SocketAddr,
        bind: bool,
    ) -> io::Result<SockAddr> {
        if let SocketAddr::V4(ipv4) = address
            && self.socket.local_addr()?.is_ipv6()
        {
            let ip = if bind && ipv4.ip().is_unspecified() {
                Ipv6Addr::UNSPECIFIED
            } else {
                ipv4.ip().to_ipv6_mapped()
            };
            return Ok(SocketAddr::from((ip, ipv4.port())).into());
        }
        Ok(address.into())
    }

    pub(in crate::runtime_cli::datagrams) fn bind_host_tcp(&self, address: SocketAddr) -> i32 {
        self.host_address(address, true)
            .and_then(|address| self.socket.bind(&address))
            .map_or_else(status, |()| 0)
    }

    pub(in crate::runtime_cli::datagrams) fn listen_host_tcp(&self, backlog: i32) -> i32 {
        // Linux listen() can implicitly bind an unbound socket to all interfaces.
        if crate::runtime_cli::network::filters_incoming()
            && self.socket.local_addr().ok().and_then(|a| a.as_socket())
                .is_none_or(|a| !crate::runtime_cli::network::listen(a.port()))
        {
            return abi::FAILED;
        }
        self.socket
            .listen(backlog.max(1))
            .map_or_else(status, |()| 0)
    }

    pub(in crate::runtime_cli::datagrams) async fn accept_host_tcp(
        &self,
        block: bool,
    ) -> io::Result<Self> {
        self.attempt(Interest::READABLE, block, || {
            loop {
            let (socket, peer) = self.socket.accept()?;
            let port = socket.local_addr()?.as_socket().ok_or(io::ErrorKind::InvalidData)?.port();
            if peer.as_socket().is_none_or(|addr| !crate::runtime_cli::network::accept(addr, port)) {
                continue;
            }
            socket.set_nonblocking(true)?;
            return Ok(Self::new(socket, Type::STREAM));
            }
        })
        .await
    }

    pub(in crate::runtime_cli::datagrams) async fn connect_host_tcp(
        &self,
        address: SocketAddr,
        block: bool,
    ) -> Result<i32> {
        let address = match self.host_address(address, false) {
            Ok(address) => address,
            Err(error) => return Ok(connect_status(error)),
        };
        self.connect_host_socket(&address, block).await
    }

    pub(in crate::runtime_cli::datagrams) async fn connect_host_socket(
        &self,
        address: &SockAddr,
        block: bool,
    ) -> Result<i32> {
        while self.tcp_connect_status.load(Relaxed) != abi::UNAVAILABLE {
            match self.socket.connect(address) {
                Ok(()) => {
                    self.tcp_connect_status.store(1, Relaxed);
                    return Ok(1);
                }
                Err(error)
                    if matches!(
                        error.raw_os_error(),
                        Some(libc::EINPROGRESS | libc::EALREADY)
                    ) =>
                {
                    self.tcp_connect_status.store(abi::UNAVAILABLE, Relaxed);
                }
                Err(error) => {
                    let failure = if address.is_unix() && error.kind() == io::ErrorKind::WouldBlock
                    {
                        // A full Unix-domain accept queue has not started a
                        // connect. A blocking caller can retry the syscall.
                        if self.can_block() {
                            if !block {
                                return Ok(abi::UNAVAILABLE);
                            }
                            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                            continue;
                        }
                        abi::FAILED
                    } else {
                        connect_status(error)
                    };
                    self.tcp_connect_status.store(failure, Relaxed);
                    return Ok(failure);
                }
            }
        }
        if !self.can_block() {
            // Match a nonblocking connect(2): the readiness consumer owns the
            // completion, including any error made available through SO_ERROR.
            return Ok(0);
        }
        self.poll_host_connect(if block { -1 } else { 0 }).await
    }

    pub(in crate::runtime_cli::datagrams) async fn poll_host_connect(
        &self,
        timeout: i64,
    ) -> Result<i32> {
        match self.tcp_connect_status.load(Relaxed) {
            0 => return Ok(self.socket.peer_addr().map_or_else(connect_status, |_| 1)),
            abi::UNAVAILABLE => {}
            completion => return Ok(completion),
        }
        let ready = self.poll(WRITE, timeout).await?;
        if ready <= 0 {
            return Ok(if ready == 0 { abi::UNAVAILABLE } else { ready });
        }
        let completion = match self.socket.take_error() {
            Ok(Some(error)) | Err(error) => connect_status(error),
            Ok(None) if ready & (ERROR | HANGUP) != 0 => abi::FAILED,
            Ok(None) => self.socket.peer_addr().map_or_else(connect_status, |_| 1),
        };
        // SO_ERROR is cleared by getsockopt. Keep the result until close or
        // until a new native connect call, so another poll sees the same error.
        self.tcp_connect_status.store(completion, Relaxed);
        Ok(completion)
    }

    pub(in crate::runtime_cli::datagrams) fn poll_snapshot(&self, mask: i32) -> i32 {
        poll_socket(&self.socket, mask, 0)
    }

    pub(in crate::runtime_cli::datagrams) fn pollable(&self, mask: i32) -> io::Result<SocketPoll> {
        let mut interest = Interest::ERROR;
        if mask & READ != 0 || mask & (READ | WRITE) == 0 {
            interest |= Interest::READABLE;
        }
        if mask & WRITE != 0 {
            interest |= Interest::WRITABLE;
        }
        if mask & PRIORITY != 0 {
            interest |= Interest::PRIORITY;
        }
        let descriptor = self.socket.as_fd().try_clone_to_owned()?;
        // SAFETY: The readiness registration owns its descriptor until deregistration.
        let socket = unsafe { AsyncFd::register_with_interest(descriptor, interest) }?;
        Ok(SocketPoll {
            socket,
            interest,
            mask,
        })
    }
}

fn connect_status(error: io::Error) -> i32 {
    match error.kind() {
        io::ErrorKind::TimedOut => abi::CONNECT_TIMEOUT,
        io::ErrorKind::HostUnreachable | io::ErrorKind::NetworkUnreachable => abi::UNREACHABLE,
        _ => status(error),
    }
}

pub(in crate::runtime_cli::datagrams) struct SocketPoll {
    socket: AsyncFd<OwnedFd>,
    interest: Interest,
    mask: i32,
}

#[async_trait]
impl Pollable for SocketPoll {
    async fn ready(&mut self) {
        while poll_socket(&self.socket, self.mask, 0) == 0 {
            let Ok(mut ready) = self.socket.ready(self.interest).await else {
                return;
            };
            // An event can be consumed between the wakeup and the next poll.
            ready.clear_ready();
        }
    }
}
