//! Direct HTTP requests with the platform TLS context. Preserve Java callbacks,
//! explicit trust stores, SNI overrides and socket options on their own paths.
use super::*;

pub(super) async fn direct(
    host: &str,
    port: u16,
    config: &ClientTls,
    prefer_http2: bool,
    callbacks: Option<&HandshakeCallbacks>,
    local: Option<SocketOptions>,
    require_peer: bool,
) -> Result<Option<(DirectStream, Session, Option<std::net::IpAddr>)>, Error> {
    if local.is_some() {
        return Ok(None);
    }
    let Some(rules) = eligible(config, callbacks)? else {
        return Ok(None);
    };
    if host.is_empty() || host.contains('\0') {
        return Err(Error::HttpRequestUriInvalid);
    }
    #[cfg(windows)]
    {
        let socket = local_address::connect(host, port, None).await?;
        let peer = if require_peer {
            socket.peer_addr().ok().map(|a| a.ip())
        } else {
            None
        };
        let (connection, session) = upgrade(socket, host, port, prefer_http2, &rules).await?;
        Ok(Some((Box::new(connection), session, peer)))
    }
    #[cfg(target_os = "macos")]
    {
        use crate::runtime_cli::network;
        if !network::allowed() {
            return Err(Error::HttpRequestDenied);
        }
        let mut peer = None;
        let connection = if !require_peer && unjw_net::access::outgoing_unrestricted() {
            unjw_net::tls::connect_http(host, port, prefer_http2)
                .await
                .map_err(tls_error)?
        } else {
            let addresses = network::endpoints((host, port)).await.map_err(|e| {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    Error::HttpRequestDenied
                } else {
                    Error::Connect(e)
                }
            })?;
            let mut last = None;
            let mut connected = None;
            for addr in addresses {
                match unjw_net::tls::connect_address(host, addr, prefer_http2).await {
                    Ok(stream) => {
                        peer = Some(addr.ip());
                        connected = Some(stream);
                        break;
                    }
                    Err(e) => last = Some(e),
                }
            }
            connected.ok_or_else(|| last.map(tls_error).unwrap_or(Error::HttpRequestDenied))?
        };
        let session = tls::Session::from_network(&connection, host.to_owned(), port.into(), &rules)
            .map_err(tls_error)?;
        Ok(Some((Box::new(connection), session, peer)))
    }
}

pub(super) fn eligible(
    config: &ClientTls,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<Option<Arc<tls::policy::Rules>>, Error> {
    if callbacks.is_some() || config.server_names.is_some() || config.packet_size != 0 {
        return Ok(None);
    }
    let both = jca::TLS_1_2 | jca::TLS_1_3;
    if config.protocols.is_some_and(|p| p != both) {
        return Ok(None);
    }
    let rules = config.policy.clone().unwrap_or_default();
    match &config.context {
        ClientContext::Platform if config.policy.is_none() && config.ciphers.is_none() => {}
        ClientContext::Java(Some((context, enabled)))
            if config.default_client && config.platform_trust && *enabled == both =>
        {
            if !rules.supports_native_handshake() || rules.native_protocols(both) != both {
                return Ok(None);
            }
            if let Some(requested) = &config.ciphers
                && !requested
                    .names()
                    .eq(tls::CipherSuites::available(context, both, false)
                        .map_err(tls_error)?
                        .names())
            {
                return Ok(None);
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(rules))
}

pub(super) async fn upgrade<S: AsyncRead + AsyncWrite + Unpin>(
    socket: S,
    host: &str,
    port: u16,
    prefer_http2: bool,
    rules: &tls::policy::Rules,
) -> Result<(unjw_net::records::Tunnel<S>, Session), Error> {
    let alpn: &[&[u8]] = if prefer_http2 {
        &[b"h2", b"http/1.1"]
    } else {
        &[b"http/1.1"]
    };
    #[cfg(windows)]
    let engine =
        unjw_net::records::Engine::windows_client(host, alpn, true, true).map_err(tls_error)?;
    #[cfg(target_os = "macos")]
    let engine = unjw_net::records::Engine::new(host, alpn, true).map_err(tls_error)?;
    let connection = unjw_net::records::handshake(socket, engine)
        .await
        .map_err(tls_error)?;
    let session =
        tls::Session::from_native_records(connection.engine(), host.to_owned(), port.into(), rules)
            .map_err(tls_error)?;
    Ok((connection, session))
}
