//! Java stream sockets backed by WASI 0.2 TCP resources.

pub(in crate::runtime_cli) mod archive;

use std::collections::VecDeque;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

use wasmtime_wasi::p2::{
    DynInputStream, DynOutputStream, SocketError, StreamError, TcpSocket,
    bindings::{
        io::streams::{HostInputStream, HostOutputStream},
        sockets::{
            instance_network::Host as _,
            network::{ErrorCode, IpAddressFamily},
            tcp::{HostTcpSocket, ShutdownType},
            tcp_create_socket::Host as _,
        },
    },
};

use super::{
    Caller, Datagrams, Descriptor, HostState, IoBuffer, LinkerInstance, Memory, Pollable, Resource,
    Result, SocketResult, WasiSocketsCtxView, WasiSocketsView, abi, borrow, canonical,
    decode_endpoint, selector, status, wait,
};

pub(in crate::runtime_cli) const INTERFACE: &str = "unjw:runtime/network@0.15.0";

pub(super) struct Socket {
    handle: Option<Resource<TcpSocket>>,
    prefer_ipv6: bool,
    archive_ipv6_wildcard: bool,
    connecting: bool,
    connect_failure: Option<i32>,
    listening: bool,
    streams: Option<Streams>,
    received: VecDeque<u8>,
    pub(super) blocking: bool,
    pub(super) options: super::options::Settings,
}

struct Streams {
    input: Resource<DynInputStream>,
    output: Resource<DynOutputStream>,
}

impl Socket {
    fn new(prefer_ipv6: bool) -> Self {
        Self {
            handle: None,
            prefer_ipv6,
            archive_ipv6_wildcard: false,
            connecting: false,
            connect_failure: None,
            listening: false,
            streams: None,
            received: VecDeque::new(),
            blocking: true,
            options: super::options::Settings::new(),
        }
    }

    fn handle(&self) -> SocketResult<Resource<TcpSocket>> {
        self.handle
            .as_ref()
            .map(borrow)
            .ok_or(ErrorCode::InvalidState.into())
    }

    fn for_endpoint(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        address: SocketAddr,
    ) -> SocketResult<Resource<TcpSocket>> {
        let family = if address.is_ipv4() {
            IpAddressFamily::Ipv4
        } else if self.prefer_ipv6 {
            IpAddressFamily::Ipv6
        } else {
            return Err(ErrorCode::InvalidArgument.into());
        };
        if let Some(handle) = &self.handle {
            let existing = wasi
                .address_family(borrow(handle))
                .map_err(SocketError::trap)?;
            if existing == family
                || self.connecting
                || self.streams.is_some()
                || wasi.local_address(borrow(handle)).is_ok()
            {
                return Ok(borrow(handle));
            }
        }
        // A socket created to query options before bind/connect is provisional.
        // WASI sockets choose a single family, so apply those settings again
        // when the address selects the other family.
        self.create_handle(wasi, family)?;
        self.handle()
    }

    pub(super) fn option_handle(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
    ) -> SocketResult<Resource<TcpSocket>> {
        if self.handle.is_none() {
            let family = if self.prefer_ipv6 {
                IpAddressFamily::Ipv6
            } else {
                IpAddressFamily::Ipv4
            };
            self.create_handle(wasi, family)?;
        }
        self.handle()
    }

    fn create_handle(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        family: IpAddressFamily,
    ) -> SocketResult<()> {
        let handle = wasi.create_tcp_socket(family)?;
        for (&name, &value) in &self.options {
            if let Err(error) = name.tcp_set(wasi, borrow(&handle), value) {
                HostTcpSocket::drop(wasi, handle).map_err(SocketError::trap)?;
                return Err(error);
            }
        }
        if let Some(previous) = self.handle.replace(handle) {
            HostTcpSocket::drop(wasi, previous).map_err(SocketError::trap)?;
        }
        Ok(())
    }

    pub(super) fn address(
        &self,
        wasi: &mut WasiSocketsCtxView<'_>,
        remote: bool,
    ) -> Option<SocketAddr> {
        if remote {
            wasi.remote_address(self.handle().ok()?)
                .ok()
                .map(Into::into)
        } else {
            let address = self
                .handle()
                .ok()
                .and_then(|handle| wasi.local_address(handle).ok());
            Some(address.map(Into::into).unwrap_or_else(|| {
                if self.prefer_ipv6 {
                    (Ipv6Addr::UNSPECIFIED, 0).into()
                } else {
                    (Ipv4Addr::UNSPECIFIED, 0).into()
                }
            }))
        }
    }

    async fn bind(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        address: SocketAddr,
    ) -> SocketResult<()> {
        let handle = self.for_endpoint(wasi, address)?;
        let network = wasi.instance_network().map_err(SocketError::trap)?;
        let result = wasi
            .start_bind(handle, borrow(&network), address.into())
            .await;
        wasi.table.delete(network).map_err(SocketError::trap)?;
        if result.is_err() {
            // A failed initial bind must leave the descriptor available for a
            // retry, possibly with an address of the other family.
            if wasi.local_address(self.handle()?).is_err() {
                HostTcpSocket::drop(wasi, self.handle.take().unwrap())
                    .map_err(SocketError::trap)?;
            }
        }
        result?;
        wasi.finish_bind(self.handle()?)
    }

    fn start_connect(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        address: SocketAddr,
    ) -> SocketResult<()> {
        let handle = self.for_endpoint(wasi, address)?;
        let network = wasi.instance_network().map_err(SocketError::trap)?;
        let result = wasi.start_connect(handle, borrow(&network), address.into());
        wasi.table.delete(network).map_err(SocketError::trap)?;
        result?;
        self.connect_failure = None;
        self.connecting = true;
        Ok(())
    }

    fn finish_connect(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> Result<i32> {
        if self.streams.is_some() {
            return Ok(1);
        }
        if !self.connecting {
            return Ok(self.connect_failure.unwrap_or(abi::FAILED));
        }
        match wasi.finish_connect(self.handle().unwrap()) {
            Ok((input, output)) => {
                self.streams = Some(Streams { input, output });
                self.connecting = false;
                Ok(1)
            }
            Err(error) => {
                let code = connect_failure(error)?;
                self.connecting = code == abi::UNAVAILABLE;
                self.connect_failure = (!self.connecting).then_some(code);
                Ok(code)
            }
        }
    }

    async fn connect(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        address: SocketAddr,
        block: bool,
    ) -> Result<i32> {
        if !self.connecting {
            if let Err(error) = self.start_connect(wasi, address) {
                let failure = connect_failure(error)?;
                self.connect_failure = Some(failure);
                return Ok(failure);
            }
        }
        loop {
            let result = self.finish_connect(wasi)?;
            if result != abi::UNAVAILABLE {
                return Ok(result);
            }
            if !self.blocking {
                return Ok(0);
            }
            if !block {
                return Ok(abi::UNAVAILABLE);
            }
            let ready = HostTcpSocket::subscribe(wasi, self.handle().unwrap())?;
            wait(wasi, ready).await?;
        }
    }

    async fn listen(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        backlog: i32,
    ) -> SocketResult<()> {
        wasi.set_listen_backlog_size(self.handle()?, u64::from(backlog.max(1) as u32))?;
        wasi.start_listen(self.handle()?).await?;
        wasi.finish_listen(self.handle()?)?;
        self.listening = true;
        Ok(())
    }

    async fn accept(&self, wasi: &mut WasiSocketsCtxView<'_>, block: bool) -> SocketResult<Self> {
        loop {
            match wasi.accept(self.handle()?) {
                Ok((handle, input, output)) => {
                    let accepted = Self {
                        handle: Some(handle),
                        streams: Some(Streams { input, output }),
                        ..Self::new(self.prefer_ipv6)
                    };
                    if !crate::runtime_cli::network::filters_incoming()
                        || accepted.address(wasi, true).zip(accepted.address(wasi, false))
                            .is_some_and(|(peer, local)| crate::runtime_cli::network::accept(peer, local.port()))
                    {
                        return Ok(accepted);
                    }
                    accepted.close(wasi).await.map_err(SocketError::trap)?;
                    continue;
                }
                Err(error) => {
                    let code = error.downcast().map_err(SocketError::trap)?;
                    if !self.blocking || !block || code != ErrorCode::WouldBlock {
                        return Err(code.into());
                    }
                }
            }
            let ready =
                HostTcpSocket::subscribe(wasi, self.handle()?).map_err(SocketError::trap)?;
            wait(wasi, ready).await.map_err(SocketError::trap)?;
        }
    }

    fn shutdown(&mut self, wasi: &mut WasiSocketsCtxView<'_>, how: i32) -> SocketResult<()> {
        let mode = match how {
            0 => ShutdownType::Receive,
            1 => ShutdownType::Send,
            2 => ShutdownType::Both,
            _ => return Err(ErrorCode::InvalidArgument.into()),
        };
        HostTcpSocket::shutdown(wasi, self.handle()?, mode)?;
        if how != 1 {
            self.received.clear();
        }
        Ok(())
    }

    pub(super) async fn close(self, wasi: &mut WasiSocketsCtxView<'_>) -> Result<()> {
        if let Some(handle) = self.handle {
            if let Some(streams) = self.streams {
                // Let accepted writes finish before disposing of the resources.
                let _ = HostTcpSocket::shutdown(wasi, borrow(&handle), ShutdownType::Both);
                let read = HostInputStream::drop(wasi.table, streams.input).await;
                let write = HostOutputStream::drop(wasi.table, streams.output).await;
                let socket = HostTcpSocket::drop(wasi, handle);
                return read.and(write).and(socket);
            }
            HostTcpSocket::drop(wasi, handle)?;
        }
        Ok(())
    }

    pub(super) fn subscribe(
        &self,
        wasi: &mut WasiSocketsCtxView<'_>,
        fd: i32,
        mask: i32,
        sources: &mut Vec<(i32, i32, Resource<Pollable>)>,
    ) -> Result<i32> {
        use selector::{READ, WRITE};
        let mut ready = 0;
        if let Some(streams) = &self.streams {
            if mask & READ != 0 {
                if self.received.is_empty() {
                    sources.push((
                        fd,
                        READ,
                        HostInputStream::subscribe(wasi.table, borrow(&streams.input))?,
                    ));
                } else {
                    ready = READ;
                }
            }
            if mask & WRITE != 0 {
                sources.push((
                    fd,
                    WRITE,
                    HostOutputStream::subscribe(wasi.table, borrow(&streams.output))?,
                ));
            }
        } else if let Some(handle) = &self.handle {
            let event = if self.listening {
                READ
            } else if self.connecting {
                WRITE
            } else {
                0
            };
            if mask & event != 0 {
                sources.push((fd, event, HostTcpSocket::subscribe(wasi, borrow(handle))?));
            }
        }
        Ok(ready)
    }

    fn available(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> Result<i32> {
        let Some(streams) = &self.streams else {
            return Ok(abi::FAILED);
        };
        let capacity = BUFFER_LIMIT - self.received.len();
        if capacity > 0 {
            // WASI streams do not expose a byte count. Keep any bytes read
            // here in order, including across repeated available() calls.
            match wasi.table.get_mut(&streams.input)?.read(capacity) {
                Ok(bytes) => self.received.extend(bytes),
                Err(StreamError::Closed) => {}
                Err(error) => return stream_failure(error),
            }
        }
        Ok(self.received.len() as i32)
    }

    pub(super) async fn receive(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        memory: &mut Memory,
        buffers: &[IoBuffer],
        block: bool,
    ) -> Result<i32> {
        self.receive_into(wasi, buffer_length(buffers), block, |bytes| {
            scatter(memory, buffers, bytes)
        })
        .await
    }

    async fn receive_into(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        length: usize,
        block: bool,
        output: impl FnOnce(&[u8]) -> Result<()>,
    ) -> Result<i32> {
        let Some(streams) = &self.streams else {
            return Ok(abi::FAILED);
        };
        if length == 0 {
            return Ok(0);
        }
        let queued = length.min(self.received.len());
        if queued > 0 {
            output(&self.received.make_contiguous()[..queued])?;
            self.received.drain(..queued);
            return Ok(queued as i32);
        }
        loop {
            match wasi.table.get_mut(&streams.input)?.read(length) {
                Ok(bytes) if !bytes.is_empty() => {
                    output(&bytes)?;
                    return Ok(bytes.len() as i32);
                }
                Ok(_) => {}
                Err(StreamError::Closed) => return Ok(0),
                Err(error) => return stream_failure(error),
            }
            if !self.blocking || !block {
                return Ok(abi::UNAVAILABLE);
            }
            let ready = HostInputStream::subscribe(wasi.table, borrow(&streams.input))?;
            wait(wasi, ready).await?;
        }
    }

    pub(super) async fn send(
        &self,
        wasi: &mut WasiSocketsCtxView<'_>,
        memory: &mut Memory,
        buffers: &[IoBuffer],
        block: bool,
    ) -> Result<i32> {
        self.send_from(
            wasi,
            buffer_length(buffers),
            block,
            (memory, buffers),
            |(memory, buffers), length| {
                let mut bytes = Vec::with_capacity(length);
                for entry in buffers {
                    let count = entry.length.min(length - bytes.len());
                    memory.with_bytes(entry.address, count as i64, |part| {
                        bytes.extend_from_slice(part);
                        Ok(())
                    })?;
                }
                Ok(bytes)
            },
        )
        .await
    }

    async fn send_from<T>(
        &self,
        wasi: &mut WasiSocketsCtxView<'_>,
        length: usize,
        block: bool,
        context: T,
        input: impl FnOnce(T, usize) -> Result<Vec<u8>>,
    ) -> Result<i32> {
        let Some(streams) = &self.streams else {
            return Ok(abi::FAILED);
        };
        if length == 0 {
            return Ok(0);
        }
        loop {
            let output = wasi.table.get_mut(&streams.output)?;
            match output.check_write() {
                Ok(permit) if permit > 0 => {
                    let length = length.min(permit);
                    let bytes = input(context, length)?;
                    return match output.write(bytes.into()) {
                        Ok(()) => Ok(length as i32),
                        Err(error) => stream_failure(error),
                    };
                }
                Ok(_) => {}
                Err(error) => return stream_failure(error),
            }
            if !self.blocking || !block {
                return Ok(abi::UNAVAILABLE);
            }
            let ready = HostOutputStream::subscribe(wasi.table, borrow(&streams.output))?;
            wait(wasi, ready).await?;
        }
    }
}

fn connect_failure(error: SocketError) -> Result<i32> {
    let code = error.downcast()?;
    match code {
        ErrorCode::Timeout => Ok(abi::CONNECT_TIMEOUT),
        ErrorCode::RemoteUnreachable => Ok(abi::UNREACHABLE),
        _ => status(Err(code.into())),
    }
}

const BUFFER_LIMIT: usize = 64 * 1024;

fn buffer_length(buffers: &[IoBuffer]) -> usize {
    buffers
        .iter()
        .fold(0usize, |length, entry| length.saturating_add(entry.length))
        .min(BUFFER_LIMIT)
}

fn scatter(memory: &mut Memory, buffers: &[IoBuffer], mut remaining: &[u8]) -> Result<()> {
    for entry in buffers {
        let (part, tail) = remaining.split_at(entry.length.min(remaining.len()));
        memory.write_bytes(entry.address, part)?;
        remaining = tail;
    }
    Ok(())
}

fn stream_failure(error: StreamError) -> Result<i32> {
    match error {
        StreamError::Trap(error) => Err(error),
        StreamError::LastOperationFailed(_) | StreamError::Closed => Ok(abi::FAILED),
    }
}

impl Datagrams {
    fn insert_tcp(&mut self, fd: i32, socket: Socket) -> i32 {
        self.next += 1;
        self.descriptors.insert(fd, Descriptor::Tcp);
        self.tcp.insert(fd, socket);
        fd
    }

    pub(super) async fn open_socket(&mut self, ipv6: bool, stream: bool) -> Result<i32> {
        if !crate::runtime_cli::network::allowed() {
            return Ok(abi::FAILED);
        }
        if !stream {
            return self.open(ipv6).await;
        }
        let Some(fd) = self.next_descriptor() else {
            return Ok(abi::FAILED);
        };
        self.wasi();
        Ok(self.insert_tcp(fd, Socket::new(ipv6)))
    }

    pub(super) fn tcp_socket(&mut self, fd: i32) -> Option<(&mut Socket, WasiSocketsCtxView<'_>)> {
        Some((self.tcp.get_mut(&fd)?, self.wasi.as_mut()?.sockets()))
    }

    async fn socket_endpoint(
        &mut self,
        fd: i32,
        address: SocketAddr,
        connect: bool,
        block: bool,
    ) -> Result<i32> {
        if !crate::runtime_cli::network::endpoint(address, connect) {
            return Ok(abi::FAILED);
        }
        #[cfg(target_os = "linux")]
        if let Some(socket) = self.native.socket(fd).filter(|socket| socket.is_stream()) {
            let address = canonical(address);
            if connect {
                return socket.connect_host_tcp(address, block).await;
            }
            return Ok(socket.bind_host_tcp(address));
        }
        if let Some((socket, mut wasi)) = self.tcp_socket(fd) {
            let address = canonical(address);
            if connect {
                return socket.connect(&mut wasi, address, block).await;
            }
            return status(socket.bind(&mut wasi, address).await);
        }
        if self.io_failure(fd) == abi::INTERRUPTED {
            return Ok(abi::INTERRUPTED);
        }
        let result = self.endpoint(fd, address, connect).await?;
        Ok(if connect && result == 0 { 1 } else { result })
    }

    async fn tcp_listen(&mut self, fd: i32, backlog: i32) -> Result<i32> {
        #[cfg(target_os = "linux")]
        if let Some(socket) = self.native.socket(fd).filter(|socket| socket.is_stream()) {
            return Ok(socket.listen_host_tcp(backlog));
        }
        let Some((socket, mut wasi)) = self.tcp_socket(fd) else {
            return Ok(abi::FAILED);
        };
        status(socket.listen(&mut wasi, backlog).await)
    }

    async fn tcp_accept(&mut self, fd: i32, block: bool) -> Result<i32> {
        let Some(next) = self.next_descriptor() else {
            return Ok(abi::FAILED);
        };
        #[cfg(target_os = "linux")]
        if let Some(socket) = self.native.socket(fd).filter(|socket| socket.is_stream()) {
            return match socket.accept_host_tcp(block).await {
                Ok(accepted) => Ok(self.insert_host_socket(accepted)),
                Err(error) => Ok(super::inherited::status(error)),
            };
        }
        let Some((socket, mut wasi)) = self.tcp_socket(fd) else {
            return Ok(self.io_failure(fd));
        };
        match socket.accept(&mut wasi, block).await {
            Ok(socket) => Ok(self.insert_tcp(next, socket)),
            Err(error) => status(Err(error)),
        }
    }

    async fn tcp_connect_ready(&mut self, fd: i32, timeout: i64) -> Result<i32> {
        #[cfg(target_os = "linux")]
        if let Some(socket) = self.native.socket(fd).filter(|socket| socket.is_stream()) {
            return socket.poll_host_connect(timeout).await;
        }
        let Some((socket, mut wasi)) = self.tcp_socket(fd) else {
            return Ok(self.io_failure(fd));
        };
        let result = socket.finish_connect(&mut wasi)?;
        if result != abi::UNAVAILABLE || timeout == 0 {
            return Ok(result);
        }
        let ready = HostTcpSocket::subscribe(&mut wasi, socket.handle().unwrap())?;
        let wait = selector::wait(
            wasmtime_wasi::p2::bindings::io::poll::HostPollable::block(wasi.table, borrow(&ready)),
            timeout,
        )
        .await;
        wasmtime_wasi::p2::bindings::io::poll::HostPollable::drop(wasi.table, ready)?;
        if let Some(wait) = wait {
            wait?;
        }
        socket.finish_connect(&mut wasi)
    }

    fn tcp_shutdown(&mut self, fd: i32, how: i32) -> Result<i32> {
        #[cfg(unix)]
        if let Some(socket) = self.native.socket(fd) {
            return Ok(socket.shutdown(how));
        }
        let Some((socket, mut wasi)) = self.tcp_socket(fd) else {
            return Ok(abi::FAILED);
        };
        status(socket.shutdown(&mut wasi, how))
    }

    pub(super) fn socket_available(&mut self, fd: i32) -> Result<i32> {
        #[cfg(unix)]
        if let Some(socket) = self.native.socket(fd) {
            return Ok(socket.available());
        }
        let Some((socket, mut wasi)) = self.tcp_socket(fd) else {
            return Ok(abi::FAILED);
        };
        socket.available(&mut wasi)
    }
}

pub(in crate::runtime_cli) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    state: fn(&mut T) -> &mut Datagrams,
) -> Result<()> {
    use crate::runtime_cli::network::CORE_MODULE as MODULE;
    use wasmtime_wasi::runtime::in_tokio;

    linker.func_wrap(
        MODULE,
        "socket-open",
        move |mut caller: Caller<'_, T>, ipv6: i32, stream: i32| {
            in_tokio(state(caller.data_mut()).open_socket(ipv6 != 0, stream != 0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "socket-endpoint",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              family: i32,
              low: u64,
              high: u64,
              scope: i32,
              port: i32,
              connect: i32,
              block: i32| {
            let Some(address) = decode_endpoint(family, low, high, scope, port) else {
                return Ok(abi::FAILED);
            };
            in_tokio(state(caller.data_mut()).socket_endpoint(
                fd,
                address,
                connect != 0,
                block != 0,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "tcp-listen",
        move |mut caller: Caller<'_, T>, fd: i32, backlog: i32| {
            in_tokio(state(caller.data_mut()).tcp_listen(fd, backlog))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "tcp-accept",
        move |mut caller: Caller<'_, T>, fd: i32, block: i32| {
            in_tokio(state(caller.data_mut()).tcp_accept(fd, block != 0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "tcp-connect-ready",
        move |mut caller: Caller<'_, T>, fd: i32, timeout: i64| {
            in_tokio(state(caller.data_mut()).tcp_connect_ready(fd, timeout))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "tcp-shutdown",
        move |mut caller: Caller<'_, T>, fd: i32, how: i32| {
            state(caller.data_mut()).tcp_shutdown(fd, how)
        },
    )?;
    Ok(())
}

pub(in crate::runtime_cli) fn link_component(
    interface: &mut LinkerInstance<'_, HostState>,
) -> Result<()> {
    interface.func_wrap_async("socket-open", |mut store, (ipv6, stream): (bool, bool)| {
        Box::new(async move { Ok((store.data_mut().datagrams.open_socket(ipv6, stream).await?,)) })
    })?;
    interface.func_wrap_async(
        "socket-endpoint",
        |mut store,
         (fd, family, low, high, scope, port, connect, block): (
            i32,
            i32,
            u64,
            u64,
            i32,
            i32,
            bool,
            bool,
        )| {
            Box::new(async move {
                let Some(address) = decode_endpoint(family, low, high, scope, port) else {
                    return Ok((abi::FAILED,));
                };
                Ok((store
                    .data_mut()
                    .datagrams
                    .socket_endpoint(fd, address, connect, block)
                    .await?,))
            })
        },
    )?;
    interface.func_wrap_async("tcp-listen", |mut store, (fd, backlog): (i32, i32)| {
        Box::new(async move { Ok((store.data_mut().datagrams.tcp_listen(fd, backlog).await?,)) })
    })?;
    interface.func_wrap_async("tcp-accept", |mut store, (fd, block): (i32, bool)| {
        Box::new(async move { Ok((store.data_mut().datagrams.tcp_accept(fd, block).await?,)) })
    })?;
    interface.func_wrap_async(
        "tcp-connect-ready",
        |mut store, (fd, timeout): (i32, i64)| {
            Box::new(async move {
                Ok((store
                    .data_mut()
                    .datagrams
                    .tcp_connect_ready(fd, timeout)
                    .await?,))
            })
        },
    )?;
    interface.func_wrap("tcp-shutdown", |mut store, (fd, how): (i32, i32)| {
        Ok((store.data_mut().datagrams.tcp_shutdown(fd, how)?,))
    })?;
    Ok(())
}
