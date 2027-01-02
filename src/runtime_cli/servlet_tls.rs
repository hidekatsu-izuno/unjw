//! Native TLS for TCP sockets accepted by the Servlet listener.
use anyhow::{Context, Result, ensure};
use std::{path::Path, sync::Arc};
use tokio::net::TcpStream;
use unjw_net::{records::Tunnel, tls::Server};
pub(super) use unjw_servlet::tls::{Attributes, Connection, Protocol};

#[derive(Clone)]
pub(super) struct Tls(Server, pub bool);

impl Tls {
    pub(super) fn load(certificate: &Path, key: Option<&Path>, ca: Option<&Path>) -> Result<Self> {
        ensure!(
            key.is_none(),
            "PEM private keys are not accepted by the OS listener"
        );
        ensure!(
            ca.is_none(),
            "--tls-client-ca is unavailable for native Servlet TLS"
        );
        let der = std::fs::read(certificate)
            .with_context(|| format!("reading server certificate {}", certificate.display()))?;
        let server = Server::from_certificate(&der)
            .context("expected a DER certificate matching an OS server identity")?;
        Ok(Self(server, false))
    }

    pub(super) async fn accept(
        &self,
        socket: TcpStream,
    ) -> Result<(Tunnel<TcpStream>, Connection)> {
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
        let attributes = Some(Arc::new(Attributes {
            protocol,
            cipher_suite,
            key_size,
            session_id,
            fingerprint: None,
            certificates: Vec::new(),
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
