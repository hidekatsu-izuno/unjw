//! TLS over caller-owned records on macOS. The default HTTP transport
//! uses Network.framework. Secure Transport never opens its own TCP socket.
use security_framework::cipher_suite::CipherSuite;
use security_framework::secure_transport::{
    ClientBuilder, ClientHandshakeError, MidHandshakeClientBuilder, SslProtocol, SslStream,
};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    pin::Pin,
    task::{Context, Poll, ready},
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

#[derive(Default)]
struct Records {
    input: VecDeque<u8>,
    output: VecDeque<u8>,
}
impl Read for Records {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.input.is_empty() && !buf.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.input.read(buf)
    }
}
impl Write for Records {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
enum State {
    Handshake(MidHandshakeClientBuilder<Records>),
    Open(SslStream<Records>),
    Failed,
}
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

pub struct Engine {
    state: State,
}
impl Engine {
    pub fn new(host: &str, alpn: &[&[u8]], tls12: bool) -> io::Result<Self> {
        Self::with_ciphers(host, alpn, tls12, None)
    }
    pub fn with_ciphers(
        host: &str,
        alpn: &[&[u8]],
        tls12: bool,
        ciphers: Option<&[&str]>,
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
            state: State::Failed,
        };
        engine.transition(builder.handshake(host, Records::default()))?;
        Ok(engine)
    }
    fn transition(
        &mut self,
        result: Result<SslStream<Records>, ClientHandshakeError<Records>>,
    ) -> io::Result<()> {
        self.state = match result {
            Ok(stream) => State::Open(stream),
            Err(ClientHandshakeError::Interrupted(mid)) => State::Handshake(mid),
            Err(ClientHandshakeError::Failure(e)) => return Err(io::Error::other(e)),
        };
        Ok(())
    }
    fn records(&mut self) -> io::Result<&mut Records> {
        match &mut self.state {
            State::Handshake(mid) => Ok(mid.get_mut()),
            State::Open(s) => Ok(s.get_mut()),
            State::Failed => Err(io::ErrorKind::NotConnected.into()),
        }
    }
    fn open(&mut self) -> io::Result<&mut SslStream<Records>> {
        match &mut self.state {
            State::Open(s) => Ok(s),
            _ => Err(io::ErrorKind::NotConnected.into()),
        }
    }
    pub fn ready(&self) -> bool {
        matches!(self.state, State::Open(_))
    }
    pub fn feed(&mut self, input: &[u8]) -> io::Result<()> {
        let records = self.records()?;
        if !records.output.is_empty() || !records.input.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        records.input.extend(input);
        if !self.ready() {
            let State::Handshake(mid) = std::mem::replace(&mut self.state, State::Failed) else {
                return Err(io::ErrorKind::NotConnected.into());
            };
            self.transition(mid.handshake())?;
        }
        Ok(())
    }
    pub fn has_output(&self) -> bool {
        match &self.state {
            State::Handshake(mid) => !mid.get_ref().output.is_empty(),
            State::Open(stream) => !stream.get_ref().output.is_empty(),
            State::Failed => false,
        }
    }
    pub fn next_record_size(&mut self) -> io::Result<usize> {
        let bytes = &self.records()?.output;
        if bytes.len() < 5 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let len = 5 + usize::from(u16::from_be_bytes([bytes[3], bytes[4]]));
        if len > bytes.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(len)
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
    pub fn take_output(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.records()?.output.read(buf)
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
    pub fn encrypt(&mut self, data: &[u8]) -> io::Result<usize> {
        if !self.records()?.output.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.open()?.write(&data[..data.len().min(16384)])
    }
    pub fn decrypt(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.open()?.read(buf)
    }
    pub fn close(&mut self) -> io::Result<()> {
        self.open()?.close()
    }
}
pub struct Tunnel<S> {
    socket: S,
    engine: Engine,
    closed: bool,
}
pub async fn upgrade<S: AsyncRead + AsyncWrite + Unpin>(
    socket: S,
    host: &str,
    alpn: &[&[u8]],
) -> io::Result<Tunnel<S>> {
    let mut tunnel = Tunnel {
        socket,
        engine: Engine::new(host, alpn, true)?,
        closed: false,
    };
    std::future::poll_fn(|cx| {
        loop {
            ready!(tunnel.send(cx))?;
            if tunnel.engine.ready() {
                return Poll::Ready(Ok::<(), io::Error>(()));
            }
            ready!(tunnel.receive(cx))?;
        }
    })
    .await?;
    Ok(tunnel)
}
impl<S: AsyncRead + AsyncWrite + Unpin> Tunnel<S> {
    pub fn alpn(&self) -> io::Result<Option<Vec<u8>>> {
        self.engine.alpn()
    }
    pub fn peer_certificate(&self) -> io::Result<Vec<u8>> {
        self.engine.peer_certificate()
    }
    fn send(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let output = &mut self.engine.records()?.output;
        while !output.is_empty() {
            let n = ready!(Pin::new(&mut self.socket).poll_write(cx, output.as_slices().0))?;
            if n == 0 {
                return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
            }
            output.drain(..n);
        }
        Pin::new(&mut self.socket).poll_flush(cx)
    }
    fn receive(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let mut bytes = [0; 16384];
        let mut input = ReadBuf::new(&mut bytes);
        ready!(Pin::new(&mut self.socket).poll_read(cx, &mut input))?;
        if input.filled().is_empty() {
            return Poll::Ready(Err(io::ErrorKind::UnexpectedEof.into()));
        }
        Poll::Ready(self.engine.feed(input.filled()))
    }
}
impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for Tunnel<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        loop {
            ready!(self.send(cx))?;
            match self.engine.decrypt(buf.initialize_unfilled()) {
                Ok(n) => {
                    buf.advance(n);
                    return Poll::Ready(Ok(()));
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    ready!(self.send(cx))?;
                    ready!(self.receive(cx))?;
                }
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
    }
}
impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for Tunnel<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closed {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        ready!(self.send(cx))?;
        let n = self.engine.encrypt(buf)?;
        if let Poll::Ready(result) = self.send(cx) {
            result?;
        }
        Poll::Ready(Ok(n))
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.send(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if !self.closed {
            ready!(self.send(cx))?;
            self.engine.close()?;
            self.closed = true;
        }
        ready!(self.send(cx))?;
        Pin::new(&mut self.socket).poll_shutdown(cx)
    }
}
