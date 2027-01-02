//! Native TLS for TCP sockets accepted by the Servlet listener.
use super::{Attributes, Connection, Protocol};
use anyhow::{Context, Result, ensure};
use std::{path::Path, sync::Arc};
use tokio::net::TcpStream;
use unjw_net::{records::Tunnel, tls::Server};

#[derive(Clone)]
pub struct Tls(Server, pub bool);

impl Tls {
    pub fn load(certificate: &Path, key: Option<&Path>, ca: Option<&Path>) -> Result<Self> {
        ensure!(
            key.is_none(),
            "--tls-key is not accepted by the OS listener"
        );
        let der = std::fs::read(certificate)
            .with_context(|| format!("reading server certificate {}", certificate.display()))?;
        let server = Server::from_certificate(&der)
            .context("expected a DER certificate matching an OS server identity")?;
        if let Some(path) = ca {
            let pem = std::fs::read_to_string(path)
                .with_context(|| format!("reading client CA {}", path.display()))?;
            let anchors = unjw_crypto::pem::certificates(&pem)
                .context("expected a nonempty PEM bundle of client CA certificates")?;
            return Ok(Self(server.with_client_anchors(&anchors)?, true));
        }
        Ok(Self(server, false))
    }

    pub async fn accept(&self, socket: TcpStream) -> Result<(Tunnel<TcpStream>, Connection)> {
        let stream = self.0.accept(socket).await?;
        let (protocol, cipher_suite) = stream.engine().negotiated()?;
        let key_size = if cipher_suite.contains("AES_128") {
            128
        } else {
            256
        };
        #[cfg(windows)]
        let session_id = stream
            .engine()
            .session_id()
            .ok()
            .filter(|id| !id.is_empty())
            .map(|id| id.iter().map(|b| format!("{b:02x}")).collect::<String>());
        #[cfg(target_os = "macos")]
        let session_id = None;
        let certificates = stream.engine().verified_client().unwrap_or_default();
        let fingerprint = certificates
            .first()
            .map(|leaf| unjw_crypto::sha256(leaf))
            .transpose()?;
        let attributes = Some(Arc::new(Attributes {
            protocol,
            cipher_suite,
            key_size,
            session_id,
            fingerprint,
            certificates: certificates.iter().map(|der| Arc::from(der.as_slice())).collect(),
        }));
        #[cfg(windows)]
        let protocol = match stream.alpn()?.as_deref() {
            Some(b"h2") => Protocol::Http2,
            Some(b"http/1.1") | None => Protocol::Http1,
            _ => anyhow::bail!("unsupported Servlet ALPN protocol"),
        };
        #[cfg(target_os = "macos")]
        let protocol = Protocol::Http1;
        Ok((
            stream,
            Connection {
                protocol,
                attributes,
            },
        ))
    }
}
