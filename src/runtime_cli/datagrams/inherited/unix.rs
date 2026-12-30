use crate::runtime_cli::MutexExt;
use std::{
    io::{self, ErrorKind},
    net::SocketAddr,
    os::{
        fd::{AsFd, BorrowedFd, OwnedFd},
        unix::ffi::OsStrExt,
    },
    pin::Pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    task::{Context, Poll},
    time::Duration,
};

#[cfg(not(target_os = "linux"))]
use socket2::SockAddr;
use socket2::{Domain, Socket, Type};
use tokio::io::{
    AsyncRead, AsyncWrite, Interest, ReadBuf,
    unix::{AsyncFd, AsyncFdReadyGuard},
};
use wasmtime_wasi::{
    WasiCtxBuilder,
    cli::{IsTerminal, StdinStream, StdoutStream},
};

use super::super::{
    IoBuffer, Memory, Result, abi, address_part, canonical, encode_address, options::Name, selector,
};

#[derive(Clone, Default)]
pub(super) struct CommandStreams {
    socket: Arc<Mutex<Option<Arc<SocketFile>>>>,
    detached: [Arc<AtomicBool>; 3],
}

impl CommandStreams {
    pub(super) fn capture(builder: &mut WasiCtxBuilder) -> Self {
        let streams = Self::default();
        let Ok(fd) = io::stdin().as_fd().try_clone_to_owned() else {
            return streams;
        };
        let socket = Socket::from(fd);
        let Ok(kind @ (Type::STREAM | Type::DGRAM)) = socket.r#type() else {
            return streams;
        };
        *streams.socket.lock_unpoisoned() = Some(Arc::new(SocketFile::new(socket, kind)));
        builder
            .stdin(Input(streams.detached[0].clone()))
            .stdout(Output(streams.detached[1].clone(), false))
            .stderr(Output(streams.detached[2].clone(), true));
        streams
    }

    pub(super) fn detach(&mut self, fd: usize) {
        self.detached[fd].store(true, Relaxed);
        if fd == 0 {
            *self.socket.lock_unpoisoned() = None;
        }
    }

    pub(super) fn socket(&self) -> Option<Arc<SocketFile>> {
        self.socket.lock_unpoisoned().clone()
    }

    pub(super) fn is_detached(&self, fd: usize) -> bool {
        self.detached[fd].load(Relaxed)
    }
}

struct Input(Arc<AtomicBool>);
struct Output(Arc<AtomicBool>, bool);
struct Stream<T: ?Sized>(Arc<AtomicBool>, Pin<Box<T>>);

impl IsTerminal for Input {
    fn is_terminal(&self) -> bool {
        false
    }
}

impl IsTerminal for Output {
    fn is_terminal(&self) -> bool {
        !self.0.load(Relaxed)
            && if self.1 {
                io::stderr().is_terminal()
            } else {
                io::stdout().is_terminal()
            }
    }
}

impl StdinStream for Input {
    fn async_stream(&self) -> Box<dyn AsyncRead + Send + Sync> {
        Box::new(Stream(
            self.0.clone(),
            Pin::from(io::stdin().async_stream()),
        ))
    }
}

impl StdoutStream for Output {
    fn async_stream(&self) -> Box<dyn AsyncWrite + Send + Sync> {
        let inner = if self.1 {
            io::stderr().async_stream()
        } else {
            io::stdout().async_stream()
        };
        Box::new(Stream(self.0.clone(), Pin::from(inner)))
    }
}

impl AsyncRead for Stream<dyn AsyncRead + Send + Sync> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.0.load(Relaxed) {
            Poll::Ready(Ok(()))
        } else {
            self.1.as_mut().poll_read(cx, buf)
        }
    }
}

impl AsyncWrite for Stream<dyn AsyncWrite + Send + Sync> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.0.load(Relaxed) {
            Poll::Ready(Ok(buf.len()))
        } else {
            self.1.as_mut().poll_write(cx, buf)
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.0.load(Relaxed) {
            Poll::Ready(Ok(()))
        } else {
            self.1.as_mut().poll_flush(cx)
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.0.load(Relaxed) {
            Poll::Ready(Ok(()))
        } else {
            self.1.as_mut().poll_shutdown(cx)
        }
    }
}

pub(in crate::runtime_cli::datagrams) struct SocketFile {
    pub(in crate::runtime_cli::datagrams) socket: Socket,
    kind: Type,
    blocking: AtomicBool,
    input_shutdown: AtomicBool,
    #[cfg(target_os = "linux")]
    pub(in crate::runtime_cli::datagrams) tcp_connect_status: std::sync::atomic::AtomicI32,
    #[cfg(target_os = "linux")]
    pub(in crate::runtime_cli::datagrams) udp_bound: std::sync::Mutex<Option<SocketAddr>>,
    #[cfg(target_os = "linux")]
    pub(in crate::runtime_cli::datagrams) unix_name:
        std::sync::Mutex<Option<Arc<super::super::unix_domain::linux::BoundName>>>,
}

impl SocketFile {
    pub(in crate::runtime_cli::datagrams) fn new(socket: Socket, kind: Type) -> Self {
        Self {
            socket,
            kind,
            blocking: AtomicBool::new(true),
            input_shutdown: AtomicBool::new(false),
            #[cfg(target_os = "linux")]
            tcp_connect_status: std::sync::atomic::AtomicI32::new(0),
            #[cfg(target_os = "linux")]
            udp_bound: std::sync::Mutex::new(None),
            #[cfg(target_os = "linux")]
            unix_name: std::sync::Mutex::new(None),
        }
    }

    pub(in crate::runtime_cli::datagrams) fn is_stream(&self) -> bool {
        self.kind == Type::STREAM
    }

    pub(in crate::runtime_cli::datagrams) fn is_datagram(&self) -> bool {
        self.kind == Type::DGRAM
    }

    pub(in crate::runtime_cli::datagrams) fn shutdown(&self, how: i32) -> i32 {
        use std::net::Shutdown;

        let how = match how {
            0 => Shutdown::Read,
            1 => Shutdown::Write,
            2 => Shutdown::Both,
            _ => return abi::FAILED,
        };
        let result = match self.socket.shutdown(how) {
            Ok(()) => 0,
            Err(error) if error.kind() == ErrorKind::NotConnected => 0,
            Err(error) => status(error),
        };
        if result == 0 && matches!(how, Shutdown::Read | Shutdown::Both) {
            self.input_shutdown.store(true, Relaxed);
        }
        result
    }

    pub(in crate::runtime_cli::datagrams) fn send_urgent(&self, byte: u8) -> i32 {
        if !self.is_stream() {
            return abi::FAILED;
        }
        self.socket
            .send_with_flags(
                &[byte],
                libc::MSG_OOB | libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
            )
            .map_or_else(status, |count| count as i32)
    }

    pub(in crate::runtime_cli::datagrams) fn discard_urgent(&self) -> i32 {
        if !self.is_stream() {
            return abi::FAILED;
        }
        let mut byte = [std::mem::MaybeUninit::uninit()];
        loop {
            match self
                .socket
                .recv_with_flags(&mut byte, libc::MSG_OOB | libc::MSG_DONTWAIT)
            {
                Ok(size) => return i32::from(size == 1),
                // When the urgent pointer is absent or SO_OOBINLINE is set,
                // Linux reports EINVAL instead of EAGAIN.
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::InvalidInput | ErrorKind::WouldBlock
                    ) =>
                {
                    return 0;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return status(error),
            }
        }
    }

    pub(in crate::runtime_cli::datagrams) fn available(&self) -> i32 {
        if self.input_shutdown.load(Relaxed) {
            return 0;
        }
        match rustix::io::ioctl_fionread(&self.socket) {
            Ok(count) => count.min(i32::MAX as u64) as i32,
            Err(error) => status(error.into()),
        }
    }

    pub(in crate::runtime_cli::datagrams) async fn poll(
        &self,
        mask: i32,
        timeout: i64,
    ) -> Result<i32> {
        if timeout == 0 {
            return Ok(poll_socket(&self.socket, mask, 0));
        }
        let duplicate = match self.socket.try_clone() {
            Ok(socket) => socket,
            Err(error) => return Ok(status(error)),
        };
        let millis = timeout.clamp(-1, i64::from(i32::MAX)) as i32;
        Ok(tokio::task::spawn_blocking(move || poll_socket(&duplicate, mask, millis)).await?)
    }

    pub(in crate::runtime_cli::datagrams) fn option(
        &self,
        name: Name,
        value: Option<i32>,
        convert: bool,
    ) -> io::Result<i32> {
        use Name::*;
        #[cfg(target_os = "linux")]
        if let Some(result) = self.multicast_option(name, value) {
            return result;
        }
        let socket = &self.socket;
        if let Some(value) = value {
            let enabled = value != 0;
            match name {
                ReuseAddress => socket.set_reuse_address(enabled),
                Broadcast => socket.set_broadcast(enabled),
                SendBuffer => socket.set_send_buffer_size(buffer_size(value)?),
                ReceiveBuffer => socket.set_recv_buffer_size(buffer_size(value)?),
                KeepAlive => socket.set_keepalive(enabled),
                #[cfg(not(target_os = "redox"))]
                InlineUrgentData => socket.set_out_of_band_inline(enabled),
                Linger => socket.set_linger(u64::try_from(value).ok().map(Duration::from_secs)),
                NoDelay => socket.set_tcp_nodelay(enabled),
                #[cfg(target_os = "linux")]
                KeepIdle | KeepInterval | KeepCount => {
                    tcp_keepalive_option(socket, name, Some(value)).map(|_| ())
                }
                _ => Err(ErrorKind::Unsupported.into()),
            }?;
            return Ok(0);
        }
        match name {
            ReuseAddress => socket.reuse_address().map(i32::from),
            Broadcast => socket.broadcast().map(i32::from),
            SendBuffer => socket
                .send_buffer_size()
                .map(|size| java_buffer_size(size, convert)),
            ReceiveBuffer => socket
                .recv_buffer_size()
                .map(|size| java_buffer_size(size, convert)),
            KeepAlive => socket.keepalive().map(i32::from),
            #[cfg(not(target_os = "redox"))]
            InlineUrgentData => socket.out_of_band_inline().map(i32::from),
            Linger => socket.linger().map(|value| {
                value.map_or(-1, |duration| {
                    duration.as_secs().min(i32::MAX as u64) as i32
                })
            }),
            NoDelay => socket.tcp_nodelay().map(i32::from),
            #[cfg(target_os = "linux")]
            KeepIdle | KeepInterval | KeepCount => tcp_keepalive_option(socket, name, None),
            _ => Err(ErrorKind::Unsupported.into()),
        }
    }

    pub(super) fn property(&self, property: i32) -> i32 {
        match property {
            0 if self.kind == Type::STREAM => 1,
            0 => 2,
            1 => match self.socket.local_addr().ok().map(|a| a.domain()) {
                Some(Domain::IPV4) => 1,
                Some(Domain::IPV6) => 2,
                Some(Domain::UNIX) => 3,
                _ => -1,
            },
            2 => i32::from(self.socket.peer_addr().is_ok()),
            3 => self.address_part(true, 1) as i32,
            _ => -1,
        }
    }

    pub(super) fn address_part(&self, remote: bool, part: i32) -> u64 {
        let endpoint = if remote {
            self.socket.peer_addr()
        } else {
            self.socket.local_addr()
        };
        endpoint
            .ok()
            .and_then(|a| a.as_socket())
            .map_or(u64::MAX, |a| address_part(canonical(a), part))
    }

    pub(super) fn unix_part(&self, offset: i32) -> i32 {
        let Ok(address) = self.socket.peer_addr() else {
            return -1;
        };
        if !address.is_unix() {
            return -1;
        }
        let bytes = address
            .as_pathname()
            .map_or(&[][..], |p| p.as_os_str().as_bytes());
        if offset == -1 {
            bytes.len() as i32
        } else {
            bytes
                .get(offset as usize)
                .map_or(-1, |&byte| i32::from(byte))
        }
    }

    pub(in crate::runtime_cli::datagrams) fn set_blocking(&self, value: bool) {
        self.blocking.store(value, Relaxed);
    }

    pub(in crate::runtime_cli::datagrams) fn can_block(&self) -> bool {
        self.blocking.load(Relaxed)
    }

    pub(in crate::runtime_cli::datagrams) fn endpoint(
        &self,
        addr: SocketAddr,
        connect: bool,
    ) -> i32 {
        if !self.is_datagram() {
            return abi::FAILED;
        }
        #[cfg(target_os = "linux")]
        return self.udp_endpoint(addr, connect);
        #[cfg(not(target_os = "linux"))]
        {
            let addr = SockAddr::from(addr);
            let result = if connect {
                self.socket.connect(&addr)
            } else {
                self.socket.bind(&addr)
            };
            result.map_or_else(status, |()| 0)
        }
    }

    pub(in crate::runtime_cli::datagrams) async fn receive(
        &self,
        memory: &mut Memory,
        buffers: &[IoBuffer],
        sender: i64,
        wait: bool,
    ) -> Result<i32> {
        if sender != 0 && !self.is_datagram() {
            return Ok(abi::FAILED);
        }
        if self.is_stream() && self.input_shutdown.load(Relaxed) {
            return Ok(0);
        }
        let mut data = Vec::with_capacity(buffer_length(buffers));
        let result = self
            .attempt(Interest::READABLE, wait, || {
                use rustix::net::{RecvFlags, recv, recvfrom};
                if self.is_datagram() && crate::runtime_cli::network::filters_incoming() {
                    let local = self
                        .socket
                        .local_addr()?
                        .as_socket()
                        .ok_or(ErrorKind::InvalidData)?;
                    loop {
                        data.clear();
                        let out = rustix::buffer::spare_capacity(&mut data);
                        let (len, _, addr) = recvfrom(&self.socket, out, RecvFlags::DONTWAIT)?;
                        if let Some(peer) = addr.and_then(|a| SocketAddr::try_from(a).ok())
                            && crate::runtime_cli::network::accept(peer, local.port())
                        {
                            return Ok((len, (sender != 0).then_some(peer)));
                        }
                    }
                }
                let out = rustix::buffer::spare_capacity(&mut data);
                if sender == 0 {
                    recv(&self.socket, out, RecvFlags::DONTWAIT)
                        .map(|(len, _)| (len, None))
                        .map_err(Into::into)
                } else {
                    recvfrom(&self.socket, out, RecvFlags::DONTWAIT)
                        .map(|(len, _, addr)| {
                            (len, addr.and_then(|a| SocketAddr::try_from(a).ok()))
                        })
                        .map_err(Into::into)
                }
            })
            .await;
        let (length, address) = match result {
            Ok(value) => value,
            Err(error) => return Ok(status(error)),
        };
        let mut remaining = data.as_slice();
        for buffer in buffers {
            let (head, tail) = remaining.split_at(buffer.length.min(remaining.len()));
            memory.write_bytes(buffer.address, head)?;
            remaining = tail;
        }
        if let Some(address) = address {
            memory.write_bytes(sender, &encode_address(address))?;
        }
        Ok(length as i32)
    }

    pub(in crate::runtime_cli::datagrams) async fn send(
        &self,
        memory: &mut Memory,
        buffers: &[IoBuffer],
        destination: Option<SocketAddr>,
        wait: bool,
    ) -> Result<i32> {
        if self.is_datagram()
            && buffers
                .iter()
                .fold(0usize, |n, b| n.saturating_add(b.length))
                > usize::from(u16::MAX)
        {
            return Ok(abi::FAILED);
        }
        let mut remaining = buffer_length(buffers);
        let mut data = Vec::with_capacity(remaining);
        for buffer in buffers {
            let length = remaining.min(buffer.length);
            memory.with_bytes(buffer.address, length as i64, |bytes| {
                data.extend_from_slice(bytes);
                Ok(())
            })?;
            remaining -= length;
        }
        #[cfg(target_os = "linux")]
        let destination = match destination
            .map(|address| self.host_address(address, false))
            .transpose()
        {
            Ok(destination) => destination,
            Err(error) => return Ok(status(error)),
        };
        #[cfg(not(target_os = "linux"))]
        let destination = destination.map(SockAddr::from);
        let flags = libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL;
        let result = self
            .attempt(Interest::WRITABLE, wait, || match &destination {
                Some(address) if self.is_datagram() => {
                    self.socket.send_to_with_flags(&data, address, flags)
                }
                Some(_) => Err(ErrorKind::InvalidInput.into()),
                None => self.socket.send_with_flags(&data, flags),
            })
            .await;
        Ok(result.map_or_else(status, |length| length as i32))
    }

    pub(in crate::runtime_cli::datagrams) async fn attempt<T>(
        &self,
        interest: Interest,
        wait: bool,
        mut io: impl FnMut() -> io::Result<T>,
    ) -> io::Result<T> {
        match io() {
            Err(error) if error.kind() == ErrorKind::WouldBlock && wait && self.can_block() => {}
            result => return result,
        }
        let fd = SocketRegistration::new(&self.socket, interest)?;
        loop {
            let mut ready = fd.ready().await?;
            if let Ok(result) = ready.try_io(|_| io()) {
                return result;
            }
        }
    }
}

// Keep the registered file descriptor private. Neither a selector nor a
// pending read/write can replace it while Tokio is observing it.
pub(in crate::runtime_cli::datagrams) struct SocketRegistration {
    fd: AsyncFd<OwnedFd>,
    interest: Interest,
}

impl SocketRegistration {
    pub(in crate::runtime_cli::datagrams) fn new(
        socket: &Socket,
        interest: Interest,
    ) -> io::Result<Self> {
        let duplicate = socket.as_fd().try_clone_to_owned()?;
        // SAFETY: OwnedFd keeps the duplicate open and stable until
        // deregistration. This wrapper exposes only shared borrows.
        let fd = unsafe { AsyncFd::register_with_interest(duplicate, interest) }?;
        Ok(Self { fd, interest })
    }

    pub(in crate::runtime_cli::datagrams) async fn ready(
        &self,
    ) -> io::Result<AsyncFdReadyGuard<'_, OwnedFd>> {
        self.fd.ready(self.interest).await
    }
}

impl AsFd for SocketRegistration {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.fd.get_ref().as_fd()
    }
}

#[cfg(target_os = "linux")]
fn tcp_keepalive_option(socket: &Socket, name: Name, value: Option<i32>) -> io::Result<i32> {
    use rustix::net::sockopt;

    if let Some(value) = value {
        let n = u32::try_from(value).map_err(|_| ErrorKind::InvalidInput)?;
        match name {
            Name::KeepIdle => sockopt::set_tcp_keepidle(socket, Duration::from_secs(n.into()))?,
            Name::KeepInterval => {
                sockopt::set_tcp_keepintvl(socket, Duration::from_secs(n.into()))?
            }
            Name::KeepCount => sockopt::set_tcp_keepcnt(socket, n)?,
            _ => unreachable!(),
        }
        return Ok(value);
    }
    let n = match name {
        Name::KeepIdle => sockopt::tcp_keepidle(socket)?.as_secs(),
        Name::KeepInterval => sockopt::tcp_keepintvl(socket)?.as_secs(),
        Name::KeepCount => u64::from(sockopt::tcp_keepcnt(socket)?),
        _ => unreachable!(),
    };
    i32::try_from(n).map_err(|_| ErrorKind::InvalidData.into())
}

pub(in crate::runtime_cli::datagrams) fn poll_socket(
    socket: &impl AsFd,
    mask: i32,
    timeout: i32,
) -> i32 {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};

    const EVENTS: [(i32, PollFlags); 6] = [
        (selector::READ, PollFlags::IN),
        (selector::PRIORITY, PollFlags::PRI),
        (selector::WRITE, PollFlags::OUT),
        (selector::ERROR, PollFlags::ERR),
        (selector::HANGUP, PollFlags::HUP),
        (selector::INVALID, PollFlags::NVAL),
    ];
    let events = EVENTS
        .iter()
        .filter(|(java, _)| mask & java != 0)
        .fold(PollFlags::empty(), |all, (_, unix)| all | *unix);
    let mut descriptors = [PollFd::new(socket, events)];
    let limit = (timeout >= 0).then(|| Timespec {
        tv_sec: (timeout / 1000).into(),
        tv_nsec: ((timeout % 1000) * 1_000_000).into(),
    });
    if let Err(error) = poll(&mut descriptors, limit.as_ref()) {
        return status(error.into());
    }
    let ready = descriptors[0].revents();
    EVENTS
        .iter()
        .filter(|(_, unix)| ready.intersects(*unix))
        .fold(0, |all, (java, _)| all | java)
}

fn buffer_size(value: i32) -> io::Result<usize> {
    usize::try_from(value).map_err(|_| ErrorKind::InvalidInput.into())
}

fn java_buffer_size(value: usize, convert: bool) -> i32 {
    let size = if cfg!(target_os = "linux") && convert {
        value / 2
    } else {
        value
    };
    size.min(i32::MAX as usize) as i32
}

fn buffer_length(buffers: &[IoBuffer]) -> usize {
    buffers
        .iter()
        .fold(0usize, |length, b| length.saturating_add(b.length))
        .min(64 * 1024)
}

pub(in crate::runtime_cli::datagrams) fn status(error: io::Error) -> i32 {
    match error.kind() {
        ErrorKind::WouldBlock => abi::UNAVAILABLE,
        ErrorKind::Interrupted => abi::INTERRUPTED,
        ErrorKind::ConnectionRefused => abi::REFUSED,
        _ => abi::FAILED,
    }
}
