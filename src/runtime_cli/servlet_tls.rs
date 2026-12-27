//! TLS transport for the binary Servlet listener.

use std::{fmt::Write, path::Path, pin::Pin, sync::Arc};

use anyhow::{Context, Result};
use openssl::ssl::{
    AlpnError, Ssl, SslAcceptor, SslFiletype, SslMethod, SslOptions, SslRef, select_next_proto,
};
use tokio::net::TcpStream;
use tokio_openssl::SslStream;

#[derive(Clone)]
pub(super) struct Tls(SslAcceptor, pub(super) bool);

pub(super) enum Protocol {
    Http1,
    Http2,
}

pub(super) struct Connection {
    pub protocol: Protocol,
    pub attributes: Option<Arc<Attributes>>,
}

pub(super) struct Attributes {
    pub protocol: &'static str,
    pub cipher_suite: &'static str,
    pub key_size: i32,
    pub session_id: Option<String>,
    pub fingerprint: Option<[u8; 32]>,
    pub certificates: Vec<openssl::x509::X509>,
}

impl Attributes {
    fn negotiated(ssl: &SslRef) -> Option<Self> {
        let cipher = ssl.current_cipher()?;
        let session_id = ssl
            .session()
            .map(|session| session.id())
            .filter(|id| !id.is_empty());
        Some(Self {
            protocol: ssl.version_str(),
            fingerprint: None,
            certificates: Vec::new(),
            cipher_suite: cipher.standard_name().unwrap_or_else(|| cipher.name()),
            key_size: cipher.bits().secret,
            session_id: session_id.map(|id| {
                let mut text = String::with_capacity(id.len() * 2);
                for byte in id {
                    write!(text, "{byte:02x}").unwrap();
                }
                text
            }),
        })
    }
}

impl Tls {
    pub(super) fn load(certificate: &Path, key: &Path, client_ca: Option<&Path>) -> Result<Self> {
        let mut acceptor = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls_server())?;
        // Stateless TLS 1.2 tickets leave the server-side session ID empty.
        // Keep IDs in this listener's bounded cache for Servlet attributes.
        acceptor.set_options(SslOptions::NO_TICKET);
        acceptor.set_session_id_context(b"unjw-servlet")?;
        if let Some(path) = client_ca {
            use openssl::{
                ssl::{SslSessionCacheMode, SslVerifyMode},
                x509::{X509, store::X509StoreBuilder},
            };
            let mut store = X509StoreBuilder::new()?;
            let roots = X509::stack_from_pem(
                &std::fs::read(path)
                    .with_context(|| format!("reading client CA {}", path.display()))?,
            )?;
            anyhow::ensure!(!roots.is_empty(), "empty client CA list");
            for root in roots {
                acceptor.add_client_ca(&root)?;
                store.add_cert(root)?;
            }
            acceptor.set_cert_store(store.build());
            acceptor.set_verify(SslVerifyMode::PEER);
            // Revalidate the complete chain on every new connection.
            acceptor.set_session_cache_mode(SslSessionCacheMode::OFF);
            acceptor.set_num_tickets(0)?;
        } else {
            acceptor.set_session_cache_size(1024);
        }
        acceptor
            .set_certificate_chain_file(certificate)
            .with_context(|| {
                format!(
                    "loading Servlet TLS certificate chain {}",
                    certificate.display()
                )
            })?;
        acceptor
            .set_private_key_file(key, SslFiletype::PEM)
            .with_context(|| format!("loading Servlet TLS private key {}", key.display()))?;
        acceptor
            .check_private_key()
            .context("checking Servlet TLS certificate and private key match")?;
        acceptor.set_alpn_select_callback(|_, offered| {
            select_next_proto(b"\x02h2\x08http/1.1", offered).ok_or(AlpnError::ALERT_FATAL)
        });
        Ok(Self(acceptor.build(), client_ca.is_some()))
    }

    pub(super) async fn accept(
        &self,
        socket: TcpStream,
    ) -> Result<(SslStream<TcpStream>, Connection)> {
        let ssl = Ssl::new(self.0.context())?;
        let mut stream = SslStream::new(ssl, socket)?;
        Pin::new(&mut stream).accept().await?;
        let protocol = match stream.ssl().selected_alpn_protocol() {
            Some(b"h2") => Protocol::Http2,
            _ => Protocol::Http1,
        };
        let ssl = stream.ssl();
        let mut attributes = Attributes::negotiated(ssl);
        if self.1
            && let Some(peer) = ssl.peer_certificate()
        {
            anyhow::ensure!(
                ssl.verify_result() == openssl::x509::X509VerifyResult::OK,
                "unverified client certificate"
            );
            let attrs = attributes.as_mut().context("missing TLS metadata")?;
            let leaf = peer.to_der()?;
            attrs.fingerprint = Some(openssl::sha::sha256(&leaf));
            attrs.certificates.push(peer);
            // Expose only verified intermediates actually sent by the peer.
            let chain = ssl
                .verified_chain()
                .context("missing verified client chain")?;
            if let Some(sent) = ssl.peer_cert_chain() {
                for cert in chain.iter().skip(1) {
                    if sent.iter().any(|candidate| candidate == cert) {
                        attrs.certificates.push(cert.to_owned());
                    }
                }
            }
        }
        let attributes = attributes.map(Arc::new);
        Ok((
            stream,
            Connection {
                protocol,
                attributes,
            },
        ))
    }
}
