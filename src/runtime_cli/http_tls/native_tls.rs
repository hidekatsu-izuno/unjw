//! Direct HTTP requests with the platform TLS context. Preserve Java callbacks,
//! SNI overrides and socket options on their own paths.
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
    let Some(rules) = eligible(config, callbacks)? else {
        return Ok(None);
    };
    if host.is_empty() || host.contains('\0') {
        return Err(Error::HttpRequestUriInvalid);
    }
    #[cfg(target_os = "macos")]
    if rules.tls13 {
        use crate::runtime_cli::network;
        // Network.framework manages TCP buffer sizes. The Java buffer
        // properties are hints, but an explicit bind address is mandatory.
        let bind = local.and_then(SocketOptions::bind_address);
        if !network::allowed() {
            return Err(Error::HttpRequestDenied);
        }
        let mut peer = None;
        let connection = if !require_peer && unjw_net::access::outgoing_unrestricted() {
            unjw_net::tls::connect_with_anchors(
                host,
                None,
                port,
                prefer_http2,
                !rules.tls12,
                bind,
                rules.ciphers.as_deref(),
                rules.anchors.as_deref(),
            )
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
                match unjw_net::tls::connect_with_anchors(
                    host,
                    Some(addr),
                    port,
                    prefer_http2,
                    !rules.tls12,
                    bind,
                    rules.ciphers.as_deref(),
                    rules.anchors.as_deref(),
                )
                .await
                {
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
        let session =
            tls::Session::from_network(&connection, host.to_owned(), port.into(), &rules.rules)
                .map_err(tls_error)?;
        return Ok(Some((Box::new(connection), session, peer)));
    }
    // For a TLS 1.2-only connection use the record API so Java policy
    // can inspect the signed key exchange before sending application data.
    let socket = local_address::connect(host, port, local).await?;
    let peer = if require_peer {
        socket.peer_addr().ok().map(|a| a.ip())
    } else {
        None
    };
    let (connection, session) = upgrade(socket, host, port, prefer_http2, &rules).await?;
    Ok(Some((Box::new(connection), session, peer)))
}

pub(super) struct NativeConfig {
    anchors: Option<Arc<[Vec<u8>]>>,
    rules: Arc<tls::policy::Rules>,
    tls12: bool,
    tls13: bool,
    #[cfg(target_os = "macos")]
    ciphers: Option<Vec<&'static str>>,
}

pub(super) fn eligible(
    config: &ClientTls,
    callbacks: Option<&HandshakeCallbacks>,
) -> Result<Option<NativeConfig>, Error> {
    if callbacks.is_some() || config.server_names.is_some() || config.packet_size != 0 {
        return Ok(None);
    }
    let both = jca::TLS_1_2 | jca::TLS_1_3;
    let rules = config.policy.clone().unwrap_or_default();
    let mut protocols = config.protocols.unwrap_or(both) & both;
    #[cfg(target_os = "macos")]
    let mut ciphers = None;
    match &config.context {
        ClientContext::Platform if config.policy.is_none() && config.ciphers.is_none() => {}
        ClientContext::Java(Some((context, enabled)))
            if (config.default_client && config.platform_trust) || config.anchors.is_some() =>
        {
            protocols &= *enabled;
            if !rules.supports_native_handshake() {
                return Ok(None);
            }
            if let Some(requested) = &config.ciphers
                && !requested
                    .names()
                    .eq(tls::CipherSuites::available(context, both, false)
                        .map_err(tls_error)?
                        .names())
            {
                #[cfg(windows)]
                return Ok(None);
                #[cfg(target_os = "macos")]
                {
                    let names: Vec<_> = requested.names().collect();
                    let mut available = 0;
                    for name in &names {
                        match unjw_net::records::suite_id(name) {
                            Some(0x1301..=0x1303) => available |= jca::TLS_1_3,
                            Some(_) => available |= jca::TLS_1_2,
                            None => {}
                        }
                    }
                    protocols &= available;
                    ciphers = Some(names);
                }
            }
        }
        _ => return Ok(None),
    }
    protocols = rules.native_protocols(protocols);
    if protocols == 0 {
        return Err(tls_error(io::Error::other("No enabled TLS protocol")));
    }
    Ok(Some(NativeConfig {
        anchors: config.anchors.clone(),
        rules,
        tls12: protocols & jca::TLS_1_2 != 0,
        tls13: protocols & jca::TLS_1_3 != 0,
        #[cfg(target_os = "macos")]
        ciphers,
    }))
}

pub(super) async fn upgrade<S: AsyncRead + AsyncWrite + Unpin>(
    socket: S,
    host: &str,
    port: u16,
    prefer_http2: bool,
    config: &NativeConfig,
) -> Result<(unjw_net::records::Tunnel<S>, Session), Error> {
    let alpn: &[&[u8]] = if prefer_http2 {
        &[b"h2", b"http/1.1"]
    } else {
        &[b"http/1.1"]
    };
    #[cfg(windows)]
    let engine = unjw_net::records::Engine::windows_client_with_anchors(
        host,
        alpn,
        config.tls12,
        config.tls13,
        config.anchors.clone(),
    )
    .map_err(tls_error)?;
    #[cfg(target_os = "macos")]
    let engine = unjw_net::records::Engine::client_with_anchors(
        host,
        alpn,
        config.tls12,
        config.ciphers.as_deref(),
        config.anchors.as_deref(),
    )
    .map_err(tls_error)?;
    let connection = unjw_net::records::handshake(socket, engine)
        .await
        .map_err(tls_error)?;
    let session = tls::Session::from_native_records(
        connection.engine(),
        host.to_owned(),
        port.into(),
        &config.rules,
    )
    .map_err(tls_error)?;
    #[cfg(target_os = "macos")]
    if config
        .ciphers
        .as_ref()
        .is_some_and(|names| !names.contains(&session.cipher))
    {
        return Err(tls_error(io::Error::from(io::ErrorKind::PermissionDenied)));
    }
    Ok((connection, session))
}
