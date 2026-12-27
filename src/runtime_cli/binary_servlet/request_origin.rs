//! Request URL, origin, and transport metadata for binary Servlets.

use std::{borrow::Cow, net::SocketAddr};

use unjw::wasm::archive_runtime::{
    Import, MODULE, servlet_request_origin as abi, servlet_request_tls,
};
use wasmtime::{Caller, Linker, Result};

use super::{Exchange, Host, active};
use crate::runtime_cli::{
    network::{lookup, reverse},
    servlet_connection::{SocketConnection, http_protocol},
};

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ServletRequestPort.name(),
        |mut caller: Caller<'_, Host>, token: i64, field: i32| {
            active(&mut caller, token).map_or(0, |exchange| match field {
                abi::SERVER_PORT => i32::from(server_port(exchange)),
                abi::REMOTE_PORT => exchange
                    .sockets
                    .map(SocketConnection::remote)
                    .map_or(0, port),
                abi::LOCAL_PORT => exchange
                    .sockets
                    .and_then(SocketConnection::local)
                    .map_or(0, port),
                abi::SECURE => i32::from(exchange.is_secure()),
                servlet_request_tls::KEY_SIZE => {
                    exchange.tls.as_ref().map_or(0, |tls| tls.key_size)
                }
                _ => 0,
            })
        },
    )?;
    Ok(())
}

pub(super) fn text(exchange: &Exchange, field: i32) -> Option<Vec<u16>> {
    let text = match field {
        abi::PROTOCOL => Cow::Borrowed(http_protocol(exchange.version)),
        abi::SCHEME => Cow::Borrowed(scheme(exchange)),
        abi::SERVER_NAME => server_name(exchange),
        abi::REMOTE_ADDR => address(exchange.sockets.map(SocketConnection::remote)),
        abi::LOCAL_ADDR => address(exchange.sockets.and_then(SocketConnection::local)),
        abi::LOCAL_NAME => Cow::Borrowed(local_name(exchange)),
        abi::REQUEST_URL => {
            let mut url = origin(exchange);
            url.push_str(&exchange.view.uri);
            Cow::Owned(url)
        }
        _ => return None,
    };
    Some(text.encode_utf16().collect())
}

pub(super) fn origin(exchange: &Exchange) -> String {
    let scheme = scheme(exchange);
    let host = server_name(exchange);
    let port = server_port(exchange);
    if port == default_port(exchange) {
        format!("{scheme}://{host}")
    } else {
        format!("{scheme}://{host}:{port}")
    }
}

pub(super) fn scheme(exchange: &Exchange) -> &'static str {
    if exchange.is_secure() { "https" } else { "http" }
}

fn default_port(exchange: &Exchange) -> u16 {
    if exchange.is_secure() { 443 } else { 80 }
}

fn port(socket: SocketAddr) -> i32 {
    i32::from(socket.port())
}

fn address(socket: Option<SocketAddr>) -> Cow<'static, str> {
    socket.map_or(Cow::Borrowed(""), |socket| {
        Cow::Owned(socket.ip().to_string())
    })
}

fn local_name(exchange: &Exchange) -> &str {
    exchange.local_name.get_or_init(|| {
        let Some(socket) = exchange.sockets.and_then(SocketConnection::local) else {
            return String::new();
        };
        let ip = socket.ip().to_canonical();
        reverse::confirmed(ip, lookup::java_policy(false, None)).unwrap_or_else(|| ip.to_string())
    })
}

fn server_name(exchange: &Exchange) -> Cow<'_, str> {
    if let Some(authority) = exchange.authority() {
        return Cow::Borrowed(authority.host());
    }
    let local = exchange.sockets.and_then(SocketConnection::local);
    match local.map(|socket| socket.ip()) {
        Some(ip) if !ip.is_loopback() => match ip {
            std::net::IpAddr::V4(ip) => Cow::Owned(ip.to_string()),
            std::net::IpAddr::V6(ip) => Cow::Owned(format!("[{ip}]")),
        },
        _ => Cow::Borrowed("localhost"),
    }
}

fn server_port(exchange: &Exchange) -> u16 {
    match exchange.authority() {
        Some(authority) => authority.port_u16().unwrap_or_else(|| default_port(exchange)),
        None => exchange
            .sockets
            .and_then(SocketConnection::local)
            .map_or_else(|| default_port(exchange), |socket| socket.port()),
    }
}
