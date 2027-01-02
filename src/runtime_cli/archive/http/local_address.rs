//! Source binding and TCP buffers for new HttpClient connections.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    fmt, io,
    net::{IpAddr, SocketAddr},
};

use crate::runtime_cli::network;
use hyper::Request;
use unjw::wasm::archive_runtime::http_layout;
use tokio::net::{TcpSocket, TcpStream};
use wasmtime::{Caller, Result, Rooted, StructRef, error::Context};
use wasmtime_wasi_http::Error;

use crate::runtime_cli::archive::object::Payload as _;

use super::{array_field, inet_address, payload, reference_field};

#[derive(Clone, Copy)]
pub(in crate::runtime_cli) struct SocketOptions {
    local: Option<SocketAddr>,
    receive: Option<u32>,
    send: Option<u32>,
}

impl SocketOptions {
    #[cfg(target_os = "macos")]
    pub(in crate::runtime_cli) fn bind_address(self) -> Option<SocketAddr> {
        self.local
    }

    pub(super) fn read<T>(
        caller: &mut Caller<'_, T>,
        client: &Rooted<StructRef>,
        runtime: fn(&mut T) -> &mut super::super::Runtime,
        release: i32,
    ) -> Result<Option<Self>> {
        let local = Self::source(caller, client)?;
        let properties = &runtime(caller.data_mut()).properties;
        let size = |name: &str| {
            let value = properties.get(name)?;
            u32::try_from(super::proxy::decode_number(value, release)?)
                .ok()
                .filter(|&bytes| bytes > 0)
        };
        let receive = size("jdk.httpclient.receiveBufferSize");
        // The Java 11 client only applies the receive buffer property.
        let send = if release >= 17 {
            size("jdk.httpclient.sendBufferSize")
        } else {
            None
        };
        Ok(
            (local.is_some() || receive.is_some() || send.is_some()).then_some(Self {
                local,
                receive,
                send,
            }),
        )
    }

    fn source<T>(
        caller: &mut Caller<'_, T>,
        client: &Rooted<StructRef>,
    ) -> Result<Option<SocketAddr>> {
        let Some(address) =
            reference_field(&mut *caller, client, http_layout::CLIENT_LOCAL_ADDRESS)?
        else {
            return Ok(None);
        };
        let object = address
            .rooted_struct(&mut *caller)?
            .context("invalid HTTP local address")?;
        let octets = array_field(&mut *caller, &object, http_layout::INET_ADDRESS_BYTES)?;
        let size = octets.len(&*caller)? as i32;
        let octets = payload(&mut *caller, &octets, 0, size)?;
        let scope = object
            .payload_field(&mut *caller, http_layout::INET_ADDRESS_SCOPE as usize)?
            .unwrap_i32();
        let address = inet_address::from_octets(&octets, scope as u32)
            .context("invalid HTTP local address bytes")?;
        Ok(Some(address))
    }

    pub(in crate::runtime_cli) fn for_request<B>(request: &Request<B>) -> Option<Self> {
        request.extensions().get::<Self>().copied()
    }
}

pub(in crate::runtime_cli) async fn connect(
    host: &str,
    port: u16,
    options: Option<SocketOptions>,
) -> std::result::Result<TcpStream, Error> {
    if !crate::runtime_cli::network::allowed() {
        return Err(Error::HttpRequestDenied);
    }
    let addresses = network::endpoints((host, port)).await.map_err(|error| {
        if error.kind() == io::ErrorKind::PermissionDenied {
            Error::HttpRequestDenied
        } else {
            Error::Connect(error)
        }
    })?;
    let Some(SocketOptions {
        local,
        receive,
        send,
    }) = options
    else {
        return TcpStream::connect(addresses.as_slice())
            .await
            .map_err(Error::Connect);
    };
    let mut failure = None;
    for mut remote in addresses {
        let socket = match (local, remote.ip()) {
            (None | Some(SocketAddr::V4(_)), IpAddr::V4(_)) => TcpSocket::new_v4(),
            (Some(SocketAddr::V4(_)), IpAddr::V6(ip)) => {
                let Some(ip) = ip.to_ipv4_mapped() else {
                    continue;
                };
                remote = SocketAddr::new(ip.into(), port);
                TcpSocket::new_v4()
            }
            (Some(SocketAddr::V6(_)), IpAddr::V4(ip)) => {
                remote = SocketAddr::new(ip.to_ipv6_mapped().into(), port);
                TcpSocket::new_v6()
            }
            (None | Some(SocketAddr::V6(_)), IpAddr::V6(_)) => TcpSocket::new_v6(),
        }
        .map_err(Error::Connect)?;
        // Set receive capacity before the TCP handshake negotiates window
        // scaling. Like OpenJDK, keep connecting if an OS rejects a hint.
        if let Some(bytes) = receive {
            let _ = socket.set_recv_buffer_size(bytes);
        }
        if let Some(bytes) = send {
            let _ = socket.set_send_buffer_size(bytes);
        }
        if let Some(local) = local {
            if !network::permits(local) {
                return Err(Error::HttpRequestDenied);
            }
            socket
                .bind(local)
                .map_err(|error| Error::Connect(io::Error::new(error.kind(), BindError(error))))?;
        }
        match socket.connect(remote).await {
            Ok(stream) => return Ok(stream),
            Err(error) => failure = Some(error),
        }
    }
    Err(Error::Connect(failure.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::AddrNotAvailable,
            "No remote address for the configured local address family",
        )
    })))
}

#[derive(Debug)]
struct BindError(io::Error);

impl fmt::Display for BindError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for BindError {}

pub(super) fn bind_message(error: &Error) -> Option<String> {
    let Error::Connect(error) = error else {
        return None;
    };
    let error = &error.get_ref()?.downcast_ref::<BindError>()?.0;
    let mut message = error.to_string();
    if let Some(marker) = message.rfind(" (os error ") {
        message.truncate(marker);
    }
    Some(message)
}
