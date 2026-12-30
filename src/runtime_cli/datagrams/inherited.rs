//! Capabilities for sockets the command launcher passed as standard input.

use crate::runtime_cli::MutexExt;
#[cfg(unix)]
mod unix;
#[cfg(target_os = "linux")]
pub(super) use unix::{SocketFile, SocketRegistration, poll_socket, status};

use std::collections::HashMap;

use wasmtime_wasi::WasiCtxBuilder;

use super::{Caller, Datagrams, HostState, LinkerInstance, Result, abi};

pub(in crate::runtime_cli) const INTERFACE: &str = "unjw:runtime/network@0.14.0";

#[derive(Clone)]
enum Descriptor {
    Null,
    Stdin,
    PreClosed,
    #[cfg(unix)]
    Socket(std::sync::Arc<unix::SocketFile>),
}

#[derive(Default)]
pub(super) struct NativeSockets {
    descriptors: HashMap<i32, Descriptor>,
    #[cfg(target_os = "linux")]
    archive_channel: Option<i32>,
    #[cfg(unix)]
    command: unix::CommandStreams,
}

impl NativeSockets {
    #[cfg(target_os = "linux")]
    pub(super) fn contains_socket(&self, fd: i32) -> bool {
        matches!(self.descriptors.get(&fd), Some(Descriptor::Socket(_)))
    }

    #[cfg(target_os = "linux")]
    pub(super) fn unix_guest_name(&self, host_path: &std::path::Path) -> Option<Vec<u8>> {
        self.descriptors.values().find_map(|entry| {
            let Descriptor::Socket(socket) = entry else {
                return None;
            };
            let name = socket.unix_name.lock_unpoisoned();
            name.as_ref()
                .filter(|name| name.host_path == host_path)
                .map(|name| name.guest_path.clone())
        })
    }

    #[cfg(target_os = "linux")]
    pub(super) fn duplicate_datagram(&mut self, source: i32, target: i32) -> bool {
        let Some(Descriptor::Socket(socket)) = self.descriptors.get(&source) else {
            return false;
        };
        if !socket.is_datagram() {
            return false;
        }
        let socket = socket.clone();
        match self.descriptors.get_mut(&target) {
            Some(entry @ Descriptor::PreClosed) => *entry = Descriptor::Socket(socket),
            Some(Descriptor::Socket(entry)) if entry.is_datagram() => *entry = socket,
            _ => return false,
        }
        true
    }

    fn owns(&self, fd: i32) -> bool {
        self.descriptors.contains_key(&fd)
    }

    pub(super) fn pre_close(&mut self, fd: i32) -> bool {
        let Some(entry) = self.descriptors.get_mut(&fd) else {
            return false;
        };
        *entry = Descriptor::PreClosed;
        true
    }

    pub(super) fn close(&mut self, fd: i32) -> bool {
        #[cfg(target_os = "linux")]
        if self.archive_channel == Some(fd) {
            self.archive_channel = None;
            if let Some(socket) = self.socket(fd) {
                // Release the live socket even while the launcher still owns its descriptor.
                socket.shutdown(2);
            }
            for stream in 0..3 {
                self.command.detach(stream);
            }
        }
        self.descriptors.remove(&fd).is_some()
    }

    pub(super) fn failure(&self, fd: i32) -> i32 {
        match self.descriptors.get(&fd) {
            Some(Descriptor::PreClosed) => abi::INTERRUPTED,
            _ => abi::FAILED,
        }
    }

    pub(super) fn set_blocking(&mut self, fd: i32, blocking: bool) -> Option<i32> {
        #[cfg(unix)]
        if let Some(socket) = self.socket(fd) {
            socket.set_blocking(blocking);
            return Some(0);
        }
        let _ = blocking;
        self.owns(fd).then_some(abi::FAILED)
    }

    pub(super) fn can_block(&self, fd: i32) -> bool {
        #[cfg(unix)]
        if let Some(socket) = self.socket(fd) {
            return socket.can_block();
        }
        let _ = fd;
        false
    }

    fn duplicate(&self, fd: i32) -> Option<Descriptor> {
        if fd == 0 {
            #[cfg(unix)]
            if crate::runtime_cli::network::unrestricted()
                && let Some(socket) = self.command.socket()
            {
                return Some(Descriptor::Socket(socket));
            }
            return Some(Descriptor::Stdin);
        }
        match self.descriptors.get(&fd)? {
            Descriptor::PreClosed => None,
            descriptor => Some(descriptor.clone()),
        }
    }

    fn replace_standard_stream(&mut self, source: i32, target: i32) -> i32 {
        if !matches!(self.descriptors.get(&source), Some(Descriptor::Null))
            || !(0..3).contains(&target)
        {
            return abi::FAILED;
        }
        #[cfg(unix)]
        self.command.detach(target as usize);
        0
    }

    #[cfg(unix)]
    pub(super) fn socket(&self, fd: i32) -> Option<&unix::SocketFile> {
        match self.descriptors.get(&fd)? {
            Descriptor::Socket(socket) => Some(socket),
            _ => None,
        }
    }

    fn property(&self, fd: i32, property: i32) -> i32 {
        #[cfg(unix)]
        if let Some(socket) = self.socket(fd) {
            return socket.property(property);
        }
        let _ = fd;
        if property == 2 { 0 } else { -1 }
    }

    pub(super) fn address_part(&self, fd: i32, remote: bool, part: i32) -> Option<u64> {
        #[cfg(unix)]
        return self
            .socket(fd)
            .map(|socket| socket.address_part(remote, part));
        #[cfg(not(unix))]
        {
            let _ = (fd, remote, part);
            None
        }
    }

    fn unix_part(&self, fd: i32, offset: i32) -> i32 {
        #[cfg(unix)]
        if let Some(socket) = self.socket(fd) {
            return socket.unix_part(offset);
        }
        let _ = (fd, offset);
        -1
    }
}

impl Datagrams {
    pub(in crate::runtime_cli) fn for_command(builder: &mut WasiCtxBuilder) -> Self {
        #[cfg(unix)]
        let native = NativeSockets {
            command: unix::CommandStreams::capture(builder),
            ..NativeSockets::default()
        };
        #[cfg(not(unix))]
        let native = {
            let _ = builder;
            NativeSockets::default()
        };
        Self {
            native,
            ..Self::default()
        }
    }

    pub(in crate::runtime_cli) fn share_command_streams(&mut self, source: &Self) {
        #[cfg(unix)]
        {
            self.native.command = source.native.command.clone();
        }
        #[cfg(not(unix))]
        let _ = source;
    }

    pub(in crate::runtime_cli) fn command_stream_detached(&self, fd: usize) -> bool {
        #[cfg(unix)]
        return self.native.command.is_detached(fd);
        #[cfg(not(unix))]
        {
            let _ = fd;
            false
        }
    }

    fn insert_inherited(&mut self, entry: Descriptor) -> i32 {
        let Some(fd) = self.next_descriptor() else {
            return abi::FAILED;
        };
        self.next += 1;
        self.native.descriptors.insert(fd, entry);
        fd
    }

    pub(super) fn archive_inherited_socket(&mut self) -> (i32, i32) {
        if !crate::runtime_cli::network::unrestricted() {
            return (-1, 0);
        }
        #[cfg(target_os = "linux")]
        {
            use unjw::wasm::archive_runtime::nio_socket as channel;

            if let Some(socket) = self.native.command.socket()
                && socket.is_stream()
                && matches!(socket.property(1), 1 | 2)
            {
                let kind = if socket.property(2) != 0 {
                    channel::INHERITED_CONNECTED
                } else {
                    channel::INHERITED_LISTENER
                };
                let fd = self.insert_inherited(Descriptor::Socket(socket));
                if fd < 0 {
                    return (-1, channel::IO);
                }
                self.native.archive_channel = Some(fd);
                return (fd, kind);
            }
        }
        (-1, 0)
    }

    fn duplicate_inherited(&mut self, fd: i32) -> i32 {
        match self.native.duplicate(fd) {
            Some(entry) => self.insert_inherited(entry),
            None => abi::FAILED,
        }
    }

    fn close_inherited(&mut self, fd: i32) -> i32 {
        if self.native.close(fd) {
            self.selectors.deregister(fd);
            0
        } else {
            abi::FAILED
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn insert_host_socket(&mut self, socket: SocketFile) -> i32 {
        self.insert_inherited(Descriptor::Socket(std::sync::Arc::new(socket)))
    }
}

pub(in crate::runtime_cli) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    state: fn(&mut T) -> &mut Datagrams,
) -> Result<()> {
    use crate::runtime_cli::network::CORE_MODULE;

    linker.func_wrap(
        CORE_MODULE,
        "inherited-open-null",
        move |mut caller: Caller<'_, T>| {
            state(caller.data_mut()).insert_inherited(Descriptor::Null)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-dup",
        move |mut caller: Caller<'_, T>, fd: i32| state(caller.data_mut()).duplicate_inherited(fd),
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-dup2",
        move |mut caller: Caller<'_, T>, source: i32, target: i32| {
            state(caller.data_mut())
                .native
                .replace_standard_stream(source, target)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-close",
        move |mut caller: Caller<'_, T>, fd: i32| state(caller.data_mut()).close_inherited(fd),
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-property",
        move |mut caller: Caller<'_, T>, fd: i32, property: i32| {
            state(caller.data_mut()).native.property(fd, property)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-peer-part",
        move |mut caller: Caller<'_, T>, fd: i32, part: i32| {
            state(caller.data_mut())
                .native
                .address_part(fd, true, part)
                .unwrap_or(u64::MAX)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "inherited-unix-part",
        move |mut caller: Caller<'_, T>, fd: i32, offset: i32| {
            state(caller.data_mut()).native.unix_part(fd, offset)
        },
    )?;
    Ok(())
}

pub(in crate::runtime_cli) fn link_component(
    interface: &mut LinkerInstance<'_, HostState>,
) -> Result<()> {
    interface.func_wrap("inherited-open-null", |mut store, ()| {
        Ok((store
            .data_mut()
            .datagrams
            .insert_inherited(Descriptor::Null),))
    })?;
    interface.func_wrap("inherited-dup", |mut store, (fd,): (i32,)| {
        Ok((store.data_mut().datagrams.duplicate_inherited(fd),))
    })?;
    interface.func_wrap(
        "inherited-dup2",
        |mut store, (source, target): (i32, i32)| {
            Ok((store
                .data_mut()
                .datagrams
                .native
                .replace_standard_stream(source, target),))
        },
    )?;
    interface.func_wrap("inherited-close", |mut store, (fd,): (i32,)| {
        Ok((store.data_mut().datagrams.close_inherited(fd),))
    })?;
    interface.func_wrap("inherited-property", |store, (fd, property): (i32, i32)| {
        Ok((store.data().datagrams.native.property(fd, property),))
    })?;
    interface.func_wrap("inherited-peer-part", |store, (fd, part): (i32, i32)| {
        Ok((store
            .data()
            .datagrams
            .native
            .address_part(fd, true, part)
            .unwrap_or(u64::MAX),))
    })?;
    interface.func_wrap("inherited-unix-part", |store, (fd, offset): (i32, i32)| {
        Ok((store.data().datagrams.native.unix_part(fd, offset),))
    })?;
    Ok(())
}
