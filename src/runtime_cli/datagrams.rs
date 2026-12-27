//! Java NIO descriptors for WASI 0.2 sockets and guest pipes.

pub(super) mod archive;
pub(super) mod inherited;
pub(super) mod multicast;
pub(super) mod native_tcp;
pub(super) mod options;
pub(super) mod pipe;
pub(super) mod selector;
pub(super) mod tcp;
pub(super) mod unix_domain;

use std::{
    collections::HashMap,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6},
};

use unjw::wasm::datagram_address as abi;
use wasmtime::{
    Caller, Result,
    component::{LinkerInstance, Resource},
};
use wasmtime_wasi::{
    WasiCtx,
    p1::WasiP1Ctx,
    p2::{
        SocketResult, UdpSocket,
        bindings::{
            io::poll::{HostPollable, Pollable},
            sockets::{
                instance_network::Host as _,
                network::{ErrorCode, IpAddressFamily},
                udp::{
                    self, HostIncomingDatagramStream, HostOutgoingDatagramStream, HostUdpSocket,
                },
                udp_create_socket::Host as _,
            },
        },
    },
    sockets::{WasiSocketsCtxView, WasiSocketsView},
};

use super::{http_host::HostState, native_memory::Memory};

pub(super) const INTERFACE: &str = "unjw:runtime/network@0.10.0";
pub(super) const DISPATCH_INTERFACE: &str = "unjw:runtime/network@0.11.0";

#[derive(Default)]
pub(super) struct Datagrams {
    wasi: Option<WasiP1Ctx>,
    descriptors: HashMap<i32, Descriptor>,
    sockets: HashMap<i32, Socket>,
    tcp: HashMap<i32, tcp::Socket>,
    selectors: selector::Selectors,
    pipes: pipe::Pipes,
    native: inherited::NativeSockets,
    next: u32,
}

struct Socket {
    handle: Resource<UdpSocket>,
    streams: Option<Streams>,
    family: IpAddressFamily,
    bound: Option<SocketAddr>,
    peer: Option<SocketAddr>,
    blocking: bool,
    references: usize,
    options: options::Settings,
}

#[derive(Clone, Copy)]
enum Descriptor {
    Open(i32),
    Tcp,
    PreClosed,
}

struct Streams {
    incoming: Resource<udp::IncomingDatagramStream>,
    outgoing: Resource<udp::OutgoingDatagramStream>,
}

struct IoBuffer {
    address: i64,
    length: usize,
}

const IOVEC_SIZE: usize = 16;

fn buffers(
    memory: &Memory,
    address: i64,
    length: i32,
    vectored: bool,
) -> Result<Option<Vec<IoBuffer>>> {
    if !vectored {
        return Ok(usize::try_from(length)
            .ok()
            .map(|length| vec![IoBuffer { address, length }]));
    }
    if length < 0 {
        return Ok(None);
    }
    memory.with_bytes(
        address,
        i64::from(length.min(abi::IOV_MAX)) * IOVEC_SIZE as i64,
        |bytes| {
            Ok(bytes
                .chunks_exact(IOVEC_SIZE)
                .map(|iovec| {
                    Some(IoBuffer {
                        address: i64::from_le_bytes(iovec[..8].try_into().unwrap()),
                        length: usize::try_from(i64::from_le_bytes(iovec[8..].try_into().unwrap()))
                            .ok()?,
                    })
                })
                .collect())
        },
    )
}

impl Datagrams {
    fn wasi(&mut self) -> &mut WasiP1Ctx {
        self.wasi.get_or_insert_with(|| {
            let mut builder = WasiCtx::builder();
            super::network::configure_nio(&mut builder);
            builder.build_p1()
        })
    }

    fn next_descriptor(&self) -> Option<i32> {
        i32::try_from(self.next)
            .ok()
            .and_then(|next| abi::FIRST_DESCRIPTOR.checked_add(next))
    }

    pub(super) async fn open(&mut self, ipv6: bool) -> Result<i32> {
        if !crate::runtime_cli::network::allowed() {
            return Ok(abi::FAILED);
        }
        let family = if ipv6 {
            IpAddressFamily::Ipv6
        } else {
            IpAddressFamily::Ipv4
        };
        let Some(descriptor) = self.next_descriptor() else {
            return Ok(abi::FAILED);
        };
        let wasi = self.wasi();
        match wasi.sockets().create_udp_socket(family).await {
            Ok(handle) => {
                self.next += 1;
                self.descriptors
                    .insert(descriptor, Descriptor::Open(descriptor));
                self.sockets.insert(
                    descriptor,
                    Socket {
                        handle,
                        streams: None,
                        family,
                        bound: None,
                        peer: None,
                        blocking: true,
                        references: 1,
                        options: options::Settings::new(),
                    },
                );
                Ok(descriptor)
            }
            Err(error) => status(Err(error)),
        }
    }

    fn socket(&mut self, fd: i32) -> Option<(&mut Socket, WasiSocketsCtxView<'_>)> {
        let Descriptor::Open(id) = *self.descriptors.get(&fd)? else {
            return None;
        };
        Some((self.sockets.get_mut(&id)?, self.wasi.as_mut()?.sockets()))
    }

    pub(super) async fn endpoint(
        &mut self,
        fd: i32,
        address: SocketAddr,
        connect: bool,
    ) -> Result<i32> {
        if !super::network::endpoint(address, connect) {
            return Ok(abi::FAILED);
        }
        #[cfg(unix)]
        if let Some(socket) = self.native.socket(fd) {
            return Ok(socket.endpoint(canonical(address), connect));
        }
        let Some((socket, mut wasi)) = self.socket(fd) else {
            return Ok(abi::FAILED);
        };
        let address = canonical(address);
        let result = if connect {
            socket.connect(&mut wasi, address).await
        } else {
            socket.bind(&mut wasi, address).await
        };
        status(result)
    }

    pub(super) async fn disconnect(&mut self, fd: i32) -> Result<i32> {
        #[cfg(target_os = "linux")]
        if let Some(socket) = self.native.socket(fd) {
            return Ok(socket.disconnect_udp());
        }
        let Some((socket, mut wasi)) = self.socket(fd) else {
            return Ok(abi::FAILED);
        };
        status(socket.disconnect(&mut wasi).await)
    }

    pub(super) fn blocking(&mut self, fd: i32, blocking: bool) -> i32 {
        if let Some(socket) = self.tcp.get_mut(&fd) {
            socket.blocking = blocking;
            return 0;
        }
        if let Some(status) = self.native.set_blocking(fd, blocking) {
            return status;
        }
        if self.pipes.contains(fd) {
            return self.pipes.blocking(fd, blocking);
        }
        if self.selectors.events.contains_key(&fd) {
            return 0;
        }
        let Some((socket, _)) = self.socket(fd) else {
            return abi::FAILED;
        };
        socket.blocking = blocking;
        0
    }

    pub(super) async fn close(&mut self, fd: i32) -> Result<i32> {
        if self.pipes.close(fd, false) || self.native.close(fd) {
            self.selectors.deregister(fd);
            return Ok(0);
        }
        if self.selectors.close(fd) {
            return Ok(0);
        }
        let Some(descriptor) = self.descriptors.remove(&fd) else {
            return Ok(abi::FAILED);
        };
        self.selectors.deregister(fd);
        self.release(fd, descriptor).await?;
        Ok(0)
    }

    async fn pre_close(&mut self, fd: i32) -> Result<i32> {
        if self.pipes.close(fd, true) || self.native.pre_close(fd) {
            self.selectors.deregister(fd);
            return Ok(0);
        }
        let Some(descriptor) = self.descriptors.get_mut(&fd) else {
            return Ok(abi::FAILED);
        };
        let previous = std::mem::replace(descriptor, Descriptor::PreClosed);
        self.selectors.deregister(fd);
        self.release(fd, previous).await?;
        Ok(0)
    }

    async fn duplicate(&mut self, source: i32, target: i32) -> Result<i32> {
        #[cfg(target_os = "linux")]
        if self.native.contains_socket(source) {
            if !self.native.duplicate_datagram(source, target) {
                return Ok(abi::FAILED);
            }
            if source != target {
                self.selectors.deregister(target);
            }
            return Ok(0);
        }
        let Some(Descriptor::Open(id)) = self.descriptors.get(&source).copied() else {
            return Ok(abi::FAILED);
        };
        let Some(destination) = self.descriptors.get_mut(&target) else {
            return Ok(abi::FAILED);
        };
        if matches!(destination, Descriptor::Tcp) {
            return Ok(abi::FAILED);
        }
        if matches!(*destination, Descriptor::Open(existing) if existing == id) {
            return Ok(0);
        }
        self.sockets.get_mut(&id).unwrap().references += 1;
        let previous = std::mem::replace(destination, Descriptor::Open(id));
        self.selectors.deregister(target);
        self.release(target, previous).await?;
        Ok(0)
    }

    fn can_block(&mut self, fd: i32) -> bool {
        self.pipes.can_block(fd)
            || self.native.can_block(fd)
            || self.tcp.get(&fd).is_some_and(|socket| socket.blocking)
            || self.socket(fd).is_some_and(|(socket, _)| socket.blocking)
    }

    fn io_failure(&self, fd: i32) -> i32 {
        if matches!(self.descriptors.get(&fd), Some(Descriptor::PreClosed)) {
            abi::INTERRUPTED
        } else {
            self.native.failure(fd)
        }
    }

    async fn release(&mut self, fd: i32, descriptor: Descriptor) -> Result<()> {
        if matches!(descriptor, Descriptor::Tcp) {
            return self
                .tcp
                .remove(&fd)
                .unwrap()
                .close(&mut self.wasi().sockets())
                .await;
        }
        let Descriptor::Open(id) = descriptor else {
            return Ok(());
        };
        let socket = self.sockets.get_mut(&id).unwrap();
        socket.references -= 1;
        if socket.references != 0 {
            return Ok(());
        }
        let mut socket = self.sockets.remove(&id).unwrap();
        let mut wasi = self.wasi.as_mut().unwrap().sockets();
        socket.drop_streams(&mut wasi).await?;
        HostUdpSocket::drop(&mut wasi, socket.handle)?;
        Ok(())
    }

    pub(super) fn address_part(&mut self, fd: i32, remote: bool, part: i32) -> Result<u64> {
        if let Some((socket, mut wasi)) = self.tcp_socket(fd) {
            return Ok(socket
                .address(&mut wasi, remote)
                .map_or(u64::MAX, |address| address_part(canonical(address), part)));
        }
        if let Some(part) = self.native.address_part(fd, remote, part) {
            return Ok(part);
        }
        let Some((socket, mut wasi)) = self.socket(fd) else {
            return Ok(u64::MAX);
        };
        let address = if remote {
            let Some(address) = socket.peer else {
                return Ok(u64::MAX);
            };
            address
        } else if socket.bound.is_some() {
            wasi.local_address(borrow(&socket.handle))?.into()
        } else {
            socket.wildcard()
        };
        Ok(address_part(canonical(address), part))
    }

    pub(super) async fn receive(
        &mut self,
        memory: &mut Memory,
        fd: i32,
        buffer: i64,
        length: i32,
        sender: i64,
        connected: bool,
        vectored: bool,
        wait_for_ready: bool,
    ) -> Result<i32> {
        let Some(buffers) = buffers(memory, buffer, length, vectored)? else {
            return Ok(abi::FAILED);
        };
        for entry in &buffers {
            memory.check_write(entry.address, entry.length as i64)?;
        }
        if let Some((socket, mut wasi)) = self.tcp_socket(fd) {
            if sender != 0 {
                return Ok(abi::FAILED);
            }
            return socket
                .receive(&mut wasi, memory, &buffers, wait_for_ready)
                .await;
        }
        if sender == 0 && self.pipes.contains(fd) {
            let status = self.pipes.read(fd, memory, &buffers)?;
            return Ok(self.pipes.complete_io(fd, status, wait_for_ready).await);
        }
        if sender != 0 {
            memory.check_write(sender, abi::IPV6_SIZE as i64)?;
        }
        #[cfg(unix)]
        if let Some(socket) = self.native.socket(fd) {
            let result = socket
                .receive(memory, &buffers, sender, wait_for_ready)
                .await?;
            return Ok(if !connected && result == abi::REFUSED {
                abi::UNAVAILABLE
            } else {
                result
            });
        }
        let Some((socket, mut wasi)) = self.socket(fd) else {
            return Ok(self.io_failure(fd));
        };
        if let Err(error) = socket.ensure_streams(&mut wasi).await {
            return status(Err(error));
        }
        let streams = socket.streams.as_ref().unwrap();
        loop {
            let packets = match wasi.receive(borrow(&streams.incoming), 1) {
                Ok(packets) => packets,
                Err(error) => {
                    let code = status(Err(error))?;
                    return Ok(if !connected && code == abi::REFUSED {
                        abi::UNAVAILABLE
                    } else {
                        code
                    });
                }
            };
            if let Some(packet) = packets.into_iter().next() {
                if super::network::filters_incoming() {
                    let local = SocketAddr::from(wasi.local_address(borrow(&socket.handle))?);
                    if !super::network::accept(packet.remote_address.into(), local.port()) {
                        continue;
                    }
                }
                let mut remaining = packet.data.as_slice();
                for entry in &buffers {
                    if remaining.is_empty() {
                        break;
                    }
                    let (data, rest) = remaining.split_at(remaining.len().min(entry.length));
                    memory.write_bytes(entry.address, data)?;
                    remaining = rest;
                }
                if sender != 0 {
                    let address = SocketAddr::from(packet.remote_address);
                    memory.write_bytes(sender, &encode_address(address))?;
                }
                return Ok((packet.data.len() - remaining.len()) as i32);
            }
            if !socket.blocking || !wait_for_ready {
                return Ok(abi::UNAVAILABLE);
            }
            let ready =
                HostIncomingDatagramStream::subscribe(&mut wasi, borrow(&streams.incoming))?;
            wait(&mut wasi, ready).await?;
        }
    }

    pub(super) async fn send(
        &mut self,
        memory: &mut Memory,
        fd: i32,
        buffer: i64,
        length: i32,
        target: i64,
        target_length: i32,
        vectored: bool,
        wait_for_ready: bool,
    ) -> Result<i32> {
        let Some(buffers) = buffers(memory, buffer, length, vectored)? else {
            return Ok(abi::FAILED);
        };
        if let Some((socket, mut wasi)) = self.tcp_socket(fd) {
            if target_length != 0 {
                return Ok(abi::FAILED);
            }
            return socket
                .send(&mut wasi, memory, &buffers, wait_for_ready)
                .await;
        }
        if target_length == 0 && self.pipes.contains(fd) {
            let status = self.pipes.write(fd, memory, &buffers)?;
            return Ok(self.pipes.complete_io(fd, status, wait_for_ready).await);
        }
        let destination = if target_length == 0 {
            None
        } else {
            let Some(address) = read_address(memory, target, target_length)? else {
                return Ok(abi::FAILED);
            };
            if !super::network::permits(address) {
                return Ok(abi::FAILED);
            }
            Some(canonical(address))
        };
        #[cfg(unix)]
        if let Some(socket) = self.native.socket(fd) {
            return socket
                .send(memory, &buffers, destination, wait_for_ready)
                .await;
        }
        let length = buffers
            .iter()
            .fold(0usize, |size, entry| size.saturating_add(entry.length));
        if length > usize::from(u16::MAX) {
            return Ok(abi::FAILED);
        }
        let Some((socket, mut wasi)) = self.socket(fd) else {
            return Ok(self.io_failure(fd));
        };
        if socket.peer.is_none() && destination.is_none()
            || socket.peer.is_some() && destination.is_some() && socket.peer != destination
        {
            return Ok(abi::FAILED);
        }
        if let Err(error) = socket.ensure_streams(&mut wasi).await {
            return status(Err(error));
        }
        let streams = socket.streams.as_ref().unwrap();
        loop {
            let permitted = match wasi.check_send(borrow(&streams.outgoing)) {
                Ok(permitted) => permitted,
                Err(error) => return status(Err(error)),
            };
            if permitted != 0 {
                let mut data = Vec::with_capacity(length);
                for entry in &buffers {
                    memory.with_bytes(entry.address, entry.length as i64, |bytes| {
                        data.extend_from_slice(bytes);
                        Ok(())
                    })?;
                }
                let packet = udp::OutgoingDatagram {
                    data,
                    remote_address: destination.map(Into::into),
                };
                match wasi.send(borrow(&streams.outgoing), vec![packet]) {
                    Ok(1..) => return Ok(length as i32),
                    Ok(0) => {}
                    Err(error) => return status(Err(error)),
                }
            }
            if !socket.blocking || !wait_for_ready {
                return Ok(abi::UNAVAILABLE);
            }
            let ready =
                HostOutgoingDatagramStream::subscribe(&mut wasi, borrow(&streams.outgoing))?;
            wait(&mut wasi, ready).await?;
        }
    }
}

impl Socket {
    fn wildcard(&self) -> SocketAddr {
        match self.family {
            IpAddressFamily::Ipv4 => SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
            IpAddressFamily::Ipv6 => SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
        }
    }

    async fn bind(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        address: SocketAddr,
    ) -> SocketResult<()> {
        bind(wasi, &self.handle, address).await?;
        self.bound = Some(wasi.local_address(borrow(&self.handle))?.into());
        Ok(())
    }

    async fn ensure_bound(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> SocketResult<()> {
        if self.bound.is_none() {
            self.bind(wasi, self.wildcard()).await?;
        }
        Ok(())
    }

    async fn ensure_streams(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> SocketResult<()> {
        self.ensure_bound(wasi).await?;
        if self.streams.is_none() {
            self.change_peer(wasi, self.peer).await?;
        }
        Ok(())
    }

    async fn drop_streams(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> Result<()> {
        if let Some(streams) = self.streams.take() {
            let incoming = HostIncomingDatagramStream::drop(wasi, streams.incoming).await;
            let outgoing = HostOutgoingDatagramStream::drop(wasi, streams.outgoing).await;
            incoming.and(outgoing)?;
        }
        Ok(())
    }

    async fn change_peer(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        peer: Option<SocketAddr>,
    ) -> SocketResult<()> {
        self.drop_streams(wasi)
            .await
            .map_err(wasmtime_wasi::p2::SocketError::trap)?;
        let (incoming, outgoing) = wasi
            .stream(borrow(&self.handle), peer.map(Into::into))
            .await?;
        self.peer = peer;
        self.streams = Some(Streams { incoming, outgoing });
        Ok(())
    }

    async fn connect(
        &mut self,
        wasi: &mut WasiSocketsCtxView<'_>,
        peer: SocketAddr,
    ) -> SocketResult<()> {
        self.ensure_bound(wasi).await?;
        self.change_peer(wasi, Some(peer)).await
    }

    async fn disconnect(&mut self, wasi: &mut WasiSocketsCtxView<'_>) -> SocketResult<()> {
        let Some(original) = self.bound else {
            return Ok(());
        };
        if self.peer.is_some() {
            self.change_peer(wasi, None).await?;
        }
        let local = SocketAddr::from(wasi.local_address(borrow(&self.handle))?);
        // A wildcard/ephemeral bind can lose its port on Linux when a peer is released.
        if local.port() == 0 && original.port() != 0 {
            let replacement = wasi.create_udp_socket(self.family).await?;
            for (&name, &value) in &self.options {
                if let Err(error) = name.udp_set(wasi, borrow(&replacement), value) {
                    HostUdpSocket::drop(wasi, replacement)
                        .map_err(wasmtime_wasi::p2::SocketError::trap)?;
                    return Err(error);
                }
            }
            if let Err(error) = bind(wasi, &replacement, original).await {
                HostUdpSocket::drop(wasi, replacement)
                    .map_err(wasmtime_wasi::p2::SocketError::trap)?;
                return Err(error);
            }
            self.drop_streams(wasi)
                .await
                .map_err(wasmtime_wasi::p2::SocketError::trap)?;
            let previous = std::mem::replace(&mut self.handle, replacement);
            HostUdpSocket::drop(wasi, previous).map_err(wasmtime_wasi::p2::SocketError::trap)?;
        }
        Ok(())
    }
}

async fn bind(
    wasi: &mut WasiSocketsCtxView<'_>,
    socket: &Resource<UdpSocket>,
    address: SocketAddr,
) -> SocketResult<()> {
    let network = wasi
        .instance_network()
        .map_err(wasmtime_wasi::p2::SocketError::trap)?;
    let result = wasi
        .start_bind(borrow(socket), borrow(&network), address.into())
        .await;
    wasi.table
        .delete(network)
        .map_err(wasmtime_wasi::p2::SocketError::trap)?;
    result?;
    wasi.finish_bind(borrow(socket))
}

async fn wait(wasi: &mut WasiSocketsCtxView<'_>, ready: Resource<Pollable>) -> Result<()> {
    let result = HostPollable::block(wasi.table, borrow(&ready)).await;
    HostPollable::drop(wasi.table, ready)?;
    result
}

pub(super) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    state: fn(&mut T) -> (&mut Datagrams, &mut Memory),
) -> Result<()> {
    use super::network::CORE_MODULE as MODULE;
    use wasmtime_wasi::runtime::in_tokio;

    linker.func_wrap(
        MODULE,
        "udp-open",
        move |mut caller: Caller<'_, T>, ipv6: i32| {
            in_tokio(state(caller.data_mut()).0.open(ipv6 != 0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-endpoint",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              family: i32,
              low: u64,
              high: u64,
              scope: i32,
              port: i32,
              connect: i32| {
            let Some(address) = decode_endpoint(family, low, high, scope, port) else {
                return Ok(abi::FAILED);
            };
            in_tokio(
                state(caller.data_mut())
                    .0
                    .endpoint(fd, address, connect != 0),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-address",
        move |mut caller: Caller<'_, T>, fd: i32, remote: i32, part: i32| {
            state(caller.data_mut())
                .0
                .address_part(fd, remote != 0, part)
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-disconnect",
        move |mut caller: Caller<'_, T>, fd: i32| {
            in_tokio(state(caller.data_mut()).0.disconnect(fd))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-blocking",
        move |mut caller: Caller<'_, T>, fd: i32, blocking: i32| {
            state(caller.data_mut()).0.blocking(fd, blocking != 0)
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-close",
        move |mut caller: Caller<'_, T>, fd: i32| in_tokio(state(caller.data_mut()).0.close(fd)),
    )?;
    linker.func_wrap(
        MODULE,
        "udp-receive",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              buffer: i64,
              length: i32,
              sender: i64,
              connected: i32| {
            let (sockets, memory) = state(caller.data_mut());
            in_tokio(sockets.receive(
                memory,
                fd,
                buffer,
                length,
                sender,
                connected != 0,
                false,
                true,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-send",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              buffer: i64,
              length: i32,
              target: i64,
              target_length: i32| {
            let (sockets, memory) = state(caller.data_mut());
            in_tokio(sockets.send(
                memory,
                fd,
                buffer,
                length,
                target,
                target_length,
                false,
                true,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-pre-close",
        move |mut caller: Caller<'_, T>, fd: i32| {
            in_tokio(state(caller.data_mut()).0.pre_close(fd))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-duplicate",
        move |mut caller: Caller<'_, T>, source: i32, target: i32| {
            in_tokio(state(caller.data_mut()).0.duplicate(source, target))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-can-block",
        move |mut caller: Caller<'_, T>, fd: i32| {
            i32::from(state(caller.data_mut()).0.can_block(fd))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-read",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              buffer: i64,
              length: i32,
              sender: i64,
              connected: i32,
              vectored: i32,
              wait: i32| {
            let (sockets, memory) = state(caller.data_mut());
            in_tokio(sockets.receive(
                memory,
                fd,
                buffer,
                length,
                sender,
                connected != 0,
                vectored != 0,
                wait != 0,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "udp-write",
        move |mut caller: Caller<'_, T>,
              fd: i32,
              buffer: i64,
              length: i32,
              target: i64,
              target_length: i32,
              vectored: i32,
              wait: i32| {
            let (sockets, memory) = state(caller.data_mut());
            in_tokio(sockets.send(
                memory,
                fd,
                buffer,
                length,
                target,
                target_length,
                vectored != 0,
                wait != 0,
            ))
        },
    )?;
    Ok(())
}

pub(super) fn link_component(interface: &mut LinkerInstance<'_, HostState>) -> Result<()> {
    interface.func_wrap_async("udp-open", |mut store, (ipv6,): (bool,)| {
        Box::new(async move { Ok((store.data_mut().datagrams.open(ipv6).await?,)) })
    })?;
    interface.func_wrap_async("udp-endpoint", |mut store, (fd, family, low, high, scope, port, connect): (i32, i32, u64, u64, i32, i32, bool)| {
        Box::new(async move {
            let Some(address) = decode_endpoint(family, low, high, scope, port) else { return Ok((abi::FAILED,)); };
            Ok((store.data_mut().datagrams.endpoint(fd, address, connect).await?,))
        })
    })?;
    interface.func_wrap(
        "udp-address",
        |mut store, (fd, remote, part): (i32, bool, i32)| {
            Ok((store.data_mut().datagrams.address_part(fd, remote, part)?,))
        },
    )?;
    interface.func_wrap_async("udp-disconnect", |mut store, (fd,): (i32,)| {
        Box::new(async move { Ok((store.data_mut().datagrams.disconnect(fd).await?,)) })
    })?;
    interface.func_wrap("udp-blocking", |mut store, (fd, blocking): (i32, bool)| {
        Ok((store.data_mut().datagrams.blocking(fd, blocking),))
    })?;
    interface.func_wrap_async("udp-close", |mut store, (fd,): (i32,)| {
        Box::new(async move { Ok((store.data_mut().datagrams.close(fd).await?,)) })
    })?;
    interface.func_wrap_async(
        "udp-receive",
        |mut store, (fd, buffer, length, sender, connected): (i32, i64, i32, i64, bool)| {
            Box::new(async move {
                let state = store.data_mut();
                Ok((state
                    .datagrams
                    .receive(
                        &mut state.native_memory,
                        fd,
                        buffer,
                        length,
                        sender,
                        connected,
                        false,
                        true,
                    )
                    .await?,))
            })
        },
    )?;
    interface.func_wrap_async(
        "udp-send",
        |mut store, (fd, buffer, length, target, target_length): (i32, i64, i32, i64, i32)| {
            Box::new(async move {
                let state = store.data_mut();
                Ok((state
                    .datagrams
                    .send(
                        &mut state.native_memory,
                        fd,
                        buffer,
                        length,
                        target,
                        target_length,
                        false,
                        true,
                    )
                    .await?,))
            })
        },
    )?;
    Ok(())
}

pub(super) fn link_dispatch_component(interface: &mut LinkerInstance<'_, HostState>) -> Result<()> {
    interface.func_wrap_async("udp-pre-close", |mut store, (fd,): (i32,)| {
        Box::new(async move { Ok((store.data_mut().datagrams.pre_close(fd).await?,)) })
    })?;
    interface.func_wrap_async(
        "udp-duplicate",
        |mut store, (source, target): (i32, i32)| {
            Box::new(
                async move { Ok((store.data_mut().datagrams.duplicate(source, target).await?,)) },
            )
        },
    )?;
    interface.func_wrap("udp-can-block", |mut store, (fd,): (i32,)| {
        Ok((store.data_mut().datagrams.can_block(fd),))
    })?;
    interface.func_wrap_async(
        "udp-read",
        |mut store,
         (fd, buffer, length, sender, connected, vectored, wait): (
            i32,
            i64,
            i32,
            i64,
            bool,
            bool,
            bool,
        )| {
            Box::new(async move {
                let state = store.data_mut();
                Ok((state
                    .datagrams
                    .receive(
                        &mut state.native_memory,
                        fd,
                        buffer,
                        length,
                        sender,
                        connected,
                        vectored,
                        wait,
                    )
                    .await?,))
            })
        },
    )?;
    interface.func_wrap_async(
        "udp-write",
        |mut store,
         (fd, buffer, length, target, target_length, vectored, wait): (
            i32,
            i64,
            i32,
            i64,
            i32,
            bool,
            bool,
        )| {
            Box::new(async move {
                let state = store.data_mut();
                Ok((state
                    .datagrams
                    .send(
                        &mut state.native_memory,
                        fd,
                        buffer,
                        length,
                        target,
                        target_length,
                        vectored,
                        wait,
                    )
                    .await?,))
            })
        },
    )?;
    Ok(())
}

fn borrow<T: 'static>(resource: &Resource<T>) -> Resource<T> {
    Resource::new_borrow(resource.rep())
}

fn status(result: SocketResult<()>) -> Result<i32> {
    match result {
        Ok(()) => Ok(0),
        Err(error) => Ok(match error.downcast()? {
            ErrorCode::WouldBlock => abi::UNAVAILABLE,
            ErrorCode::ConnectionRefused => abi::REFUSED,
            _ => abi::FAILED,
        }),
    }
}

pub(super) fn decode_endpoint(
    family: i32,
    low: u64,
    high: u64,
    scope: i32,
    port: i32,
) -> Option<SocketAddr> {
    let port = u16::try_from(port).ok()?;
    match family {
        4 => Some(SocketAddr::from((
            Ipv4Addr::from((low as u32).to_le_bytes()),
            port,
        ))),
        6 => {
            let mut bytes = [0; 16];
            bytes[..8].copy_from_slice(&low.to_le_bytes());
            bytes[8..].copy_from_slice(&high.to_le_bytes());
            Some(SocketAddrV6::new(Ipv6Addr::from(bytes), port, 0, scope as u32).into())
        }
        _ => None,
    }
}

fn address_part(address: SocketAddr, part: i32) -> u64 {
    let family = if address.is_ipv4() { 4 } else { 6 };
    match (address, part) {
        (_, 0) => family,
        (_, 1) => u64::from(address.port()),
        (SocketAddr::V4(address), 2) => u64::from(u32::from_le_bytes(address.ip().octets())),
        (SocketAddr::V6(address), 2) => {
            u64::from_le_bytes(address.ip().octets()[..8].try_into().unwrap())
        }
        (SocketAddr::V6(address), 3) => {
            u64::from_le_bytes(address.ip().octets()[8..].try_into().unwrap())
        }
        (SocketAddr::V6(address), 4) => u64::from(address.scope_id()),
        _ => 0,
    }
}

fn canonical(address: SocketAddr) -> SocketAddr {
    if let SocketAddr::V6(v6) = address
        && let Some(ipv4) = v6.ip().to_ipv4_mapped()
    {
        return SocketAddr::from((ipv4, v6.port()));
    }
    address
}

fn read_address(memory: &Memory, pointer: i64, length: i32) -> Result<Option<SocketAddr>> {
    if length != abi::IPV4_SIZE as i32 && length != abi::IPV6_SIZE as i32 {
        return Ok(None);
    }
    memory.with_bytes(pointer, i64::from(length), |bytes| {
        let family = u16::from_le_bytes(bytes[abi::FAMILY..abi::FAMILY + 2].try_into().unwrap());
        let port = u16::from_be_bytes(bytes[abi::PORT..abi::PORT + 2].try_into().unwrap());
        Ok(match family {
            abi::IPV4 if bytes.len() == abi::IPV4_SIZE => {
                let ip: [u8; 4] = bytes[abi::IPV4_ADDRESS..abi::IPV4_ADDRESS + 4]
                    .try_into()
                    .unwrap();
                Some(SocketAddr::from((ip, port)))
            }
            abi::IPV6 if bytes.len() == abi::IPV6_SIZE => {
                let ip: [u8; 16] = bytes[abi::IPV6_ADDRESS..abi::IPV6_ADDRESS + 16]
                    .try_into()
                    .unwrap();
                let flow = u32::from_be_bytes(
                    bytes[abi::IPV6_FLOW..abi::IPV6_FLOW + 4]
                        .try_into()
                        .unwrap(),
                );
                let scope = u32::from_le_bytes(
                    bytes[abi::IPV6_SCOPE..abi::IPV6_SCOPE + 4]
                        .try_into()
                        .unwrap(),
                );
                Some(SocketAddrV6::new(Ipv6Addr::from(ip), port, flow, scope).into())
            }
            _ => None,
        })
    })
}

fn encode_address(address: SocketAddr) -> [u8; abi::IPV6_SIZE] {
    let mut bytes = [0; abi::IPV6_SIZE];
    let family = match address {
        SocketAddr::V4(address) => {
            bytes[abi::IPV4_ADDRESS..abi::IPV4_ADDRESS + 4].copy_from_slice(&address.ip().octets());
            abi::IPV4
        }
        SocketAddr::V6(address) => {
            bytes[abi::IPV6_ADDRESS..abi::IPV6_ADDRESS + 16]
                .copy_from_slice(&address.ip().octets());
            bytes[abi::IPV6_SCOPE..abi::IPV6_SCOPE + 4]
                .copy_from_slice(&address.scope_id().to_le_bytes());
            bytes[abi::IPV6_FLOW..abi::IPV6_FLOW + 4]
                .copy_from_slice(&address.flowinfo().to_be_bytes());
            abi::IPV6
        }
    };
    bytes[abi::FAMILY..abi::FAMILY + 2].copy_from_slice(&family.to_le_bytes());
    bytes[abi::PORT..abi::PORT + 2].copy_from_slice(&address.port().to_be_bytes());
    bytes
}
