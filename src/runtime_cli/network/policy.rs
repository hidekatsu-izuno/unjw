//! Apply the same socket policy at the WASI and HTTP host boundaries.
use unjw_net::access::{self, allowed, listen, permits, unrestricted};

pub(in crate::runtime_cli) fn check_http_target(
    uri: &hyper::Uri,
) -> Result<(), wasmtime_wasi_http::Error> {
    use wasmtime_wasi_http::Error;
    if access::outgoing_unrestricted() {
        return Ok(());
    }
    let host = uri.host().ok_or(Error::HttpRequestUriInvalid)?;
    let port = uri
        .port_u16()
        .unwrap_or(if uri.scheme_str() == Some("https") {
            443
        } else {
            80
        });
    access::permits_host(host, port)
        .then_some(())
        .ok_or(Error::HttpRequestDenied)
}

pub(in crate::runtime_cli) fn configure_wasi(builder: &mut wasmtime_wasi::WasiCtxBuilder) {
    configure(builder, false);
}

pub(in crate::runtime_cli) fn configure_nio(builder: &mut wasmtime_wasi::WasiCtxBuilder) {
    configure(builder, true);
}

fn configure(builder: &mut wasmtime_wasi::WasiCtxBuilder, nio: bool) {
    use wasmtime_wasi::sockets::SocketAddrUse;
    builder
        .allow_tcp(allowed())
        .allow_udp(allowed())
        .allow_ip_name_lookup(access::outgoing_unrestricted());
    if unrestricted() {
        builder.inherit_network();
    } else {
        builder.socket_addr_check(move |address, usage| {
            // Wasmtime checks the OS-assigned source port before a connect.
            // The private NIO context checks explicit binds in endpoint() and
            // socket_endpoint() before entering WASI. Raw WASI has no such gate.
            let implicit = nio
                && allowed()
                && address.port() == 0
                && address.ip().is_unspecified()
                && matches!(usage, SocketAddrUse::TcpBind | SocketAddrUse::UdpBind);
            let grant = match usage {
                SocketAddrUse::TcpBind | SocketAddrUse::UdpBind => {
                    implicit || listen(address.port())
                }
                SocketAddrUse::TcpListen => listen(address.port()),
                SocketAddrUse::TcpConnect | SocketAddrUse::UdpSend => permits(address),
                SocketAddrUse::TcpAccept | SocketAddrUse::UdpReceive => {
                    // The callback only carries the peer. Private Java sockets
                    // check the full pair again before delivering any data.
                    // Raw WASI must be safe for every permitted local port.
                    access::permits_peer(address, nio)
                }
            };
            Box::pin(async move { grant })
        });
    }
}
