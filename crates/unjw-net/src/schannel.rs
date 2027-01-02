//! Tokio transport for Schannel. SChannel owns the record and handshake state.
use schannel::{
    schannel_cred::{Direction, Protocol, SchannelCred},
    tls_stream::{Builder, HandshakeError, TlsStream},
};
use std::{
    io::{self, Read, Write},
    pin::Pin,
    task::{Context, Poll, ready},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
};

// Schannel's synchronous adapter signals WouldBlock. Poll the supplied
// transport with the current task's waker so CONNECT tunnels and existing
// sockets need neither a worker thread nor another DNS lookup.
struct Socket<S> {
    stream: S,
    waker: std::task::Waker,
}
fn sync<T>(result: Poll<io::Result<T>>) -> io::Result<T> {
    match result {
        Poll::Pending => Err(io::ErrorKind::WouldBlock.into()),
        Poll::Ready(value) => value,
    }
}
impl<S: AsyncRead + Unpin> Read for Socket<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut buf = ReadBuf::new(buf);
        sync(
            Pin::new(&mut self.stream).poll_read(&mut Context::from_waker(&self.waker), &mut buf),
        )?;
        Ok(buf.filled().len())
    }
}
impl<S: AsyncWrite + Unpin> Write for Socket<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        sync(Pin::new(&mut self.stream).poll_write(&mut Context::from_waker(&self.waker), buf))
    }
    fn flush(&mut self) -> io::Result<()> {
        sync(Pin::new(&mut self.stream).poll_flush(&mut Context::from_waker(&self.waker)))
    }
}
pub struct Client<S = TcpStream> {
    stream: TlsStream<Socket<S>>,
    // The binding requires retries of interrupted writes with identical bytes.
    pending: Vec<u8>,
    sent: usize,
    closed: bool,
}

pub async fn connect(host: &str, port: u16) -> io::Result<Client> {
    connect_http(host, port, false).await
}

pub async fn connect_http(host: &str, port: u16, prefer_h2: bool) -> io::Result<Client> {
    if host.is_empty() || host.contains('\0') || port == 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let protocols: &[&[u8]] = if prefer_h2 {
        &[b"h2", b"http/1.1"]
    } else {
        &[b"http/1.1"]
    };
    upgrade(TcpStream::connect((host, port)).await?, host, protocols).await
}

pub async fn upgrade<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    host: &str,
    alpn: &[&[u8]],
) -> io::Result<Client<S>> {
    validate(host, alpn)?;
    let credentials = SchannelCred::builder()
        .enabled_protocols(&[Protocol::Tls12, Protocol::Tls13])
        .acquire(Direction::Outbound)?;
    let mut builder = Builder::new();
    builder.domain(host);
    if !alpn.is_empty() {
        builder.request_application_protocols(alpn);
    }
    let mut initial = Some((credentials, stream));
    let mut pending: Option<schannel::tls_stream::MidHandshakeTlsStream<Socket<S>>> = None;
    std::future::poll_fn(move |cx| {
        let result = if let Some(mut mid) = pending.take() {
            mid.get_mut().waker.clone_from(cx.waker());
            mid.handshake()
        } else if let Some((credentials, stream)) = initial.take() {
            builder.connect(
                credentials,
                Socket {
                    stream,
                    waker: cx.waker().clone(),
                },
            )
        } else {
            return Poll::Ready(Err(io::ErrorKind::InvalidData.into()));
        };
        match result {
            Ok(mut stream) => {
                stream.get_mut().waker = std::task::Waker::noop().clone();
                Poll::Ready(Ok(Client {
                    stream,
                    pending: Vec::new(),
                    sent: 0,
                    closed: false,
                }))
            }
            Err(HandshakeError::Failure(e)) => Poll::Ready(Err(e)),
            Err(HandshakeError::Interrupted(mut mid)) => {
                mid.get_mut().waker = std::task::Waker::noop().clone();
                pending = Some(mid);
                Poll::Pending
            }
        }
    })
    .await
}

impl<S: AsyncRead + AsyncWrite + Unpin> Client<S> {
    pub fn negotiated_cipher(&self) -> io::Result<(&'static str, u16)> {
        self.stream.negotiated_cipher()
    }
    pub fn alpn(&self) -> io::Result<Option<Vec<u8>>> {
        self.stream.negotiated_application_protocol()
    }
    pub fn peer_certificate(&self) -> io::Result<Vec<u8>> {
        Ok(self.stream.peer_certificate()?.to_der().to_vec())
    }
    fn drain(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.stream.get_mut().waker.clone_from(cx.waker());
        while self.sent < self.pending.len() {
            match self.stream.write(&self.pending[self.sent..]) {
                Ok(0) => return Poll::Ready(Err(io::ErrorKind::WriteZero.into())),
                Ok(n) => self.sent += n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Poll::Pending,
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
        self.sent = 0;
        self.pending.clear();
        Poll::Ready(Ok(()))
    }
}
impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for Client<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        ready!(self.drain(cx))?;
        match self.stream.read(buf.initialize_unfilled()) {
            Ok(n) => {
                buf.advance(n);
                return Poll::Ready(Ok(()));
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Poll::Pending,
            Err(e) => return Poll::Ready(Err(e)),
        }
    }
}
impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for Client<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closed {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        ready!(self.drain(cx))?;
        let n = buf.len().min(16384);
        self.pending.extend_from_slice(&buf[..n]);
        if let Poll::Ready(result) = self.drain(cx) {
            result?;
        }
        Poll::Ready(Ok(n))
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.drain(cx))?;
        match self.stream.flush() {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Poll::Pending,
            result => return Poll::Ready(result),
        }
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.as_mut().poll_flush(cx))?;
        if !self.closed {
            self.closed = true;
            match self.stream.shutdown() {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                result => result?,
            }
        }
        self.poll_flush(cx)
    }
}

fn validate(host: &str, alpn: &[&[u8]]) -> io::Result<()> {
    if host.is_empty()
        || host.contains('\0')
        || alpn.iter().any(|p| p.is_empty() || p.len() > 255)
        || alpn
            .iter()
            .try_fold(0usize, |n, p| n.checked_add(1 + p.len()))
            .is_none_or(|n| n > 65535)
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }

    Ok(())
}
use crate::records::{Engine, Records, State};
impl Engine {
    pub fn windows_client(
        host: &str,
        alpn: &[&[u8]],
        tls12: bool,
        tls13: bool,
    ) -> io::Result<Self> {
        Self::windows_client_with_anchors(host, alpn, tls12, tls13, None)
    }
    pub fn windows_client_with_anchors(
        host: &str,
        alpn: &[&[u8]],
        tls12: bool,
        tls13: bool,
        roots: Option<std::sync::Arc<[Vec<u8>]>>,
    ) -> io::Result<Self> {
        validate(host, alpn)?;
        let mut versions = Vec::new();
        if tls12 {
            versions.push(Protocol::Tls12);
        }
        if tls13 {
            versions.push(Protocol::Tls13);
        }
        if versions.is_empty() {
            return Err(io::ErrorKind::Unsupported.into());
        }
        let creds = SchannelCred::builder()
            .enabled_protocols(&versions)
            .acquire(Direction::Outbound)?;
        let mut builder = Builder::new();
        builder.domain(host);
        if !alpn.is_empty() {
            builder.request_application_protocols(alpn);
        }
        if let Some(anchors) = &roots {
            if anchors.is_empty() {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            let mut extra = schannel::cert_store::Memory::new()?;
            for der in anchors.iter() {
                extra.add_encoded_certificate(der)?;
            }
            builder.cert_store(extra.into_store());
        }
        let mut engine = Self {
            platform_trust: roots.is_none(),
            state: State::Failed,
            metadata: Default::default(),
            chain: Default::default(),
        };
        let verified = engine.chain.clone();
        builder.verify_callback(move |validation| {
            validation.result()?;
            let chain = validation.chain().ok_or(io::ErrorKind::InvalidData)?;
            let certs = chain
                .certificates()
                .map(|cert| cert.to_der().to_vec())
                .collect::<Vec<_>>();
            if certs.is_empty() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            // Schannel's additional store supplements Windows roots. Require
            // the end of the validated path to be in the Java trust store too.
            if let Some(anchors) = &roots
                && !certs.last().is_some_and(|root| anchors.contains(root))
            {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            let original = verified.get_or_init(|| certs.clone());
            if original != &certs {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(())
        });
        engine.transition(builder.connect(creds, Records::default()))?;
        Ok(engine)
    }
    fn stream(&self) -> io::Result<&TlsStream<Records>> {
        let State::Open(s) = &self.state else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        Ok(s)
    }
    pub fn negotiated(&self) -> io::Result<(&'static str, &'static str)> {
        let (version, id) = self.stream()?.negotiated_cipher()?;
        Ok((version, crate::records::suite_name(id)?))
    }
    pub fn protocol(&self) -> io::Result<&'static str> {
        Ok(self.stream()?.negotiated_cipher()?.0)
    }
    pub fn suite(&self) -> io::Result<&'static str> {
        crate::records::suite_name(self.stream()?.negotiated_cipher()?.1)
    }
    pub fn chain(&self) -> io::Result<Vec<Vec<u8>>> {
        self.stream()?;
        self.chain
            .get()
            .cloned()
            .ok_or_else(|| io::ErrorKind::InvalidData.into())
    }
    pub fn alpn(&self) -> io::Result<Option<Vec<u8>>> {
        self.stream()?.negotiated_application_protocol()
    }
    pub fn peer_certificate(&self) -> io::Result<Vec<u8>> {
        Ok(self.stream()?.peer_certificate()?.to_der().to_vec())
    }
    pub fn close(&mut self) -> io::Result<()> {
        self.open()?.shutdown()
    }
}

/// An inbound credential for exactly one caller-selected TLS identity.
/// No implicit credentials or client authentication are requested.
#[derive(Clone)]
pub struct Server(SchannelCred, Option<std::sync::Arc<[Vec<u8>]>>);
impl Server {
    /// Only the exact certificate in the caller's personal store is eligible.
    pub fn from_certificate(der: &[u8]) -> io::Result<Self> {
        let store = schannel::cert_store::CertStoreBuilder::new()
            .read_only()
            .open_current_user("My")?;
        let certificate = store
            .certs()
            .find(|cert| cert.to_der() == der)
            .ok_or(io::ErrorKind::NotFound)?;
        Self::new(certificate)
    }

    pub fn new(cert: schannel::cert_context::CertContext) -> io::Result<Self> {
        let creds = SchannelCred::builder()
            .enabled_protocols(&[Protocol::Tls12, Protocol::Tls13])
            .cert(cert)
            .acquire(Direction::Inbound)?;
        Ok(Self(creds, None))
    }

    pub fn with_client_anchors(mut self, roots: &[Vec<u8>]) -> io::Result<Self> {
        let mut store = schannel::cert_store::Memory::new()?;
        if roots.is_empty() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        for root in roots {
            store.add_encoded_certificate(root)?;
        }
        self.1 = Some(roots.into());
        Ok(self)
    }
    pub async fn accept<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: S,
    ) -> io::Result<crate::records::Tunnel<S>> {
        let mut builder = Builder::new();
        builder.request_application_protocols(&[b"h2", b"http/1.1"]);
        let mut engine = Engine {
            platform_trust: false,
            state: State::Failed,
            metadata: Default::default(),
            chain: Default::default(),
        };
        if self.1.is_some() {
            builder.request_client_certificate();
        }
        engine.transition(builder.accept(self.0.clone(), Records::default()))?;
        let stream = crate::records::handshake(stream, engine).await?;
        if let Some(roots) = &self.1 {
            // Schannel verifies possession of the private key. The application
            // is responsible for the client chain and authentication purpose.
            let leaf = match stream.engine().stream()?.peer_certificate() {
                Ok(leaf) => leaf,
                Err(e)
                    if e.raw_os_error()
                        == Some(windows_sys::Win32::Foundation::SEC_E_NO_CREDENTIALS) =>
                {
                    return Ok(stream);
                }
                Err(e) => return Err(e),
            };
            let mut input = vec![leaf.to_der().to_vec()];
            if let Some(store) = leaf.cert_store() {
                for cert in store.certs() {
                    if cert.to_der() != leaf.to_der() {
                        input.push(cert.to_der().to_vec());
                    }
                }
            }
            let verified = crate::windows_trust::verify_client(&input, roots)
                .ok_or(io::ErrorKind::PermissionDenied)?;
            stream
                .engine()
                .chain
                .set(verified)
                .map_err(|_| io::ErrorKind::InvalidData)?;
        }
        Ok(stream)
    }
}
impl Engine {
    pub fn verified_client(&self) -> Option<&[Vec<u8>]> {
        self.chain.get().map(Vec::as_slice)
    }

    pub fn session_id(&self) -> io::Result<Vec<u8>> {
        self.stream()?.session_id()
    }
}
