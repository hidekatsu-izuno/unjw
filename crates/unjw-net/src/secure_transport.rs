//! TLS over caller-owned records on macOS. The default HTTP transport
//! uses Network.framework. Secure Transport never opens its own TCP socket.
pub use crate::records::Engine;
pub use crate::records::Tunnel;
use crate::records::{Records, State};
use security_framework::cipher_suite::CipherSuite;
use security_framework::secure_transport::{ClientBuilder, SslProtocol};
use security_framework::{
    certificate::SecCertificate,
    policy::SecPolicy,
    secure_transport::{SslAuthenticate, SslContext, SslProtocolSide},
};
use std::{io, sync::Arc};

pub(crate) struct ClientAuth {
    anchors: Arc<[SecCertificate]>,
    verified: Option<Vec<Vec<u8>>>,
}

impl ClientAuth {
    fn verify(&mut self, context: &SslContext) -> io::Result<()> {
        if self.verified.is_some() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let Some(mut trust) = context.peer_trust2().map_err(io::Error::other)? else {
            // With optional client authentication, the break can also
            // report an empty Certificate message.
            // A server context does not reliably report the client-side
            // REQUESTED state. Recheck for a peer trust at completion.
            return Ok(());
        };
        trust
            .set_network_fetch_allowed(false)
            .map_err(io::Error::other)?;
        trust
            .set_policy(&SecPolicy::create_ssl(SslProtocolSide::CLIENT, None))
            .map_err(io::Error::other)?;
        trust
            .set_anchor_certificates(&self.anchors)
            .map_err(io::Error::other)?;
        trust
            .set_trust_anchor_certificates_only(true)
            .map_err(io::Error::other)?;
        trust.evaluate_with_error().map_err(|error| {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("client trust evaluation: {error}"),
            )
        })?;
        let mut chain = (0..trust.certificate_count())
            .map(|i| {
                trust
                    .certificate_at_index(i)
                    .map(|c| c.to_der())
                    .ok_or(io::ErrorKind::InvalidData)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let root = chain.last().ok_or(io::ErrorKind::PermissionDenied)?;
        if !self.anchors.iter().any(|anchor| anchor.to_der() == *root) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        if chain.len() > 1 {
            chain.pop();
        }
        self.verified = Some(chain);
        Ok(())
    }
}

use tokio::io::{AsyncRead, AsyncWrite};
const SUITES: &[(&str, CipherSuite)] = &[
    (
        "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256",
        CipherSuite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,
    ),
    (
        "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384",
        CipherSuite::TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384,
    ),
    (
        "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256",
        CipherSuite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256,
    ),
    (
        "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384",
        CipherSuite::TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384,
    ),
];

impl Engine {
    pub fn negotiated(&self) -> io::Result<(&'static str, &'static str)> {
        Ok((self.protocol()?, self.suite()?))
    }
    pub fn protocol(&self) -> io::Result<&'static str> {
        if !self.ready() {
            return Err(io::ErrorKind::NotConnected.into());
        }
        Ok("TLSv1.2")
    }
    pub fn new(host: &str, alpn: &[&[u8]], tls12: bool) -> io::Result<Self> {
        Self::with_ciphers(host, alpn, tls12, None)
    }
    pub fn with_ciphers(
        host: &str,
        alpn: &[&[u8]],
        tls12: bool,
        ciphers: Option<&[&str]>,
    ) -> io::Result<Self> {
        Self::client_with_anchors(host, alpn, tls12, ciphers, None)
    }
    pub fn client_with_anchors(
        host: &str,
        alpn: &[&[u8]],
        tls12: bool,
        ciphers: Option<&[&str]>,
        roots: Option<&[Vec<u8>]>,
    ) -> io::Result<Self> {
        if !tls12 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        if host.is_empty() || host.contains('\0') {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut protocols = Vec::new();
        let mut total = 0;
        for name in alpn {
            if name.is_empty() || name.len() > 255 || name.contains(&0) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            total += 1 + name.len();
            if total > 65535 {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            protocols.push(std::str::from_utf8(name).map_err(|_| io::ErrorKind::InvalidInput)?);
        }
        let mut builder = ClientBuilder::new();
        if let Some(anchors) = roots {
            if anchors.is_empty() {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            builder.trust_anchor_certificates_only(true);
            for der in anchors {
                let cert = SecCertificate::from_der(der).map_err(io::Error::other)?;
                builder.add_anchor_certificate(&cert);
            }
        }
        builder
            .protocol_min(SslProtocol::TLS12)
            .protocol_max(SslProtocol::TLS12);
        if !protocols.is_empty() {
            builder.alpn_protocols(&protocols);
        }
        if let Some(names) = ciphers {
            let suites: Vec<_> = names
                .iter()
                .filter_map(|name| {
                    SUITES
                        .iter()
                        .find(|(n, _)| n == name)
                        .map(|(_, suite)| *suite)
                })
                .collect();
            if suites.is_empty() {
                return Err(io::ErrorKind::Unsupported.into());
            }
            builder.whitelist_ciphers(&suites);
        }
        let mut engine = Self {
            platform_trust: roots.is_none(),
            client_auth: None,
            state: State::Failed,
            metadata: Default::default(),
        };
        engine.transition(builder.handshake(host, Records::default()))?;
        Ok(engine)
    }
    pub fn suite(&self) -> io::Result<&'static str> {
        let State::Open(stream) = &self.state else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        let cipher = stream
            .context()
            .negotiated_cipher()
            .map_err(io::Error::other)?;
        SUITES
            .iter()
            .find(|(_, s)| *s == cipher)
            .map(|(name, _)| *name)
            .ok_or_else(|| io::ErrorKind::Unsupported.into())
    }
    pub fn chain(&self) -> io::Result<Vec<Vec<u8>>> {
        let State::Open(stream) = &self.state else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        let trust = stream
            .context()
            .peer_trust2()
            .map_err(io::Error::other)?
            .ok_or(io::ErrorKind::InvalidData)?;
        (0..trust.certificate_count())
            .map(|i| {
                trust
                    .certificate_at_index(i)
                    .map(|cert| cert.to_der())
                    .ok_or_else(|| io::ErrorKind::InvalidData.into())
            })
            .collect()
    }
    pub fn alpn(&self) -> io::Result<Option<Vec<u8>>> {
        let State::Open(s) = &self.state else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        Ok(s.context()
            .alpn_protocols()
            .map_err(io::Error::other)?
            .into_iter()
            .next()
            .map(String::into_bytes))
    }
    pub fn peer_certificate(&self) -> io::Result<Vec<u8>> {
        let State::Open(s) = &self.state else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        s.context()
            .peer_trust2()
            .map_err(io::Error::other)?
            .and_then(|trust| trust.certificate_at_index(0))
            .map(|cert| cert.to_der())
            .ok_or_else(|| io::ErrorKind::InvalidData.into())
    }
    pub fn close(&mut self) -> io::Result<()> {
        self.open()?.close()
    }
}
pub async fn upgrade<S: AsyncRead + AsyncWrite + Unpin>(
    socket: S,
    host: &str,
    alpn: &[&[u8]],
) -> io::Result<Tunnel<S>> {
    crate::records::handshake(socket, Engine::new(host, alpn, true)?).await
}

impl Engine {
    /// Accept TLS on a stream already owned by the Java application.
    pub fn apple_server(
        identity: &security_framework::identity::SecIdentity,
        chain: &[security_framework::certificate::SecCertificate],
    ) -> io::Result<Self> {
        Self::server_with_anchors(identity, chain, None)
    }

    pub fn verified_client(&self) -> Option<&[Vec<u8>]> {
        self.client_auth.as_ref()?.verified.as_deref()
    }

    pub(crate) fn server_with_anchors(
        identity: &security_framework::identity::SecIdentity,
        chain: &[SecCertificate],
        anchors: Option<Arc<[SecCertificate]>>,
    ) -> io::Result<Self> {
        use security_framework::secure_transport::ServerBuilder;
        let mut context = ServerBuilder::new(identity, chain)
            .new_ssl_context()
            .map_err(io::Error::other)?;
        context
            .set_protocol_version_min(SslProtocol::TLS12)
            .map_err(io::Error::other)?;
        context
            .set_protocol_version_max(SslProtocol::TLS12)
            .map_err(io::Error::other)?;
        context
            .set_enabled_ciphers(&SUITES.iter().map(|(_, s)| *s).collect::<Vec<_>>())
            .map_err(io::Error::other)?;
        if anchors.is_some() {
            context
                .set_client_side_authenticate(SslAuthenticate::TRY)
                .map_err(io::Error::other)?;
            context
                .set_break_on_client_auth(true)
                .map_err(io::Error::other)?;
        }
        let mut engine = Self {
            platform_trust: false,
            client_auth: anchors.map(|anchors| ClientAuth {
                anchors,
                verified: None,
            }),
            metadata: Default::default(),
            state: State::Failed,
        };
        engine.accept_step(context.handshake(Records::default()))?;
        Ok(engine)
    }

    pub(crate) fn accept_step(
        &mut self,
        result: Result<
            security_framework::secure_transport::SslStream<Records>,
            security_framework::secure_transport::HandshakeError<Records>,
        >,
    ) -> io::Result<()> {
        use security_framework::secure_transport::HandshakeError;
        // Secure Transport suspends automatic verification at the peer-auth
        // break. Resume only after checking against the configured anchors.
        let result = match result {
            Err(HandshakeError::Interrupted(mid)) if mid.server_auth_completed() => {
                let auth = self
                    .client_auth
                    .as_mut()
                    .ok_or(io::ErrorKind::PermissionDenied)?;
                auth.verify(mid.context())?;
                mid.handshake()
            }
            other => other,
        };
        self.state = match result {
            Ok(stream) => {
                if let Some(auth) = &self.client_auth {
                    let trust = stream.context().peer_trust2().map_err(io::Error::other)?;
                    match (trust, &auth.verified) {
                        (None, None) => {}
                        (Some(trust), Some(chain))
                            if chain.first().is_some_and(|leaf| {
                                trust
                                    .certificate_at_index(0)
                                    .is_some_and(|cert| cert.to_der() == *leaf)
                            }) => {}
                        _ => {
                            return Err(io::Error::new(
                                io::ErrorKind::PermissionDenied,
                                "client certificate changed or was not validated",
                            ));
                        }
                    }
                }
                State::Open(stream)
            }
            Err(HandshakeError::Interrupted(mid)) if mid.would_block() => State::Accept(mid),
            Err(HandshakeError::Interrupted(mid)) => return Err(io::Error::other(*mid.error())),
            Err(HandshakeError::Failure(e)) => return Err(io::Error::other(e)),
        };
        Ok(())
    }
}
