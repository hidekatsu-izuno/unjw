//! TLS record queues for SSLEngine. No socket access or background tasks.
#[cfg(windows)]
use schannel::tls_stream::{
    HandshakeError, MidHandshakeTlsStream as Pending, TlsStream as RecordStream,
};
#[cfg(target_os = "macos")]
use security_framework::secure_transport::{
    ClientHandshakeError as HandshakeError, MidHandshakeClientBuilder as Pending,
    SslStream as RecordStream,
};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
};
#[derive(Default)]
pub(crate) struct Records {
    input: VecDeque<u8>,
    pub(crate) output: VecDeque<u8>,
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
pub(crate) enum State {
    Handshake(Pending<Records>),
    #[cfg(target_os = "macos")]
    Accept(security_framework::secure_transport::MidHandshakeSslStream<Records>),
    Open(RecordStream<Records>),
    Failed,
}
pub struct Engine {
    pub(crate) platform_trust: bool,
    #[cfg(target_os = "macos")]
    pub(crate) client_auth: Option<crate::secure_transport::ClientAuth>,
    pub(crate) metadata: crate::handshake_metadata::Metadata,
    pub(crate) state: State,
    #[cfg(windows)]
    pub(crate) chain: std::sync::Arc<std::sync::OnceLock<Vec<Vec<u8>>>>,
}
impl Engine {
    pub fn platform_trust(&self) -> bool {
        self.platform_trust
    }
    pub(crate) fn transition(
        &mut self,
        result: Result<RecordStream<Records>, HandshakeError<Records>>,
    ) -> io::Result<()> {
        self.state = match result {
            Ok(stream) => State::Open(stream),
            Err(HandshakeError::Interrupted(mid)) => State::Handshake(mid),
            Err(HandshakeError::Failure(e)) => return Err(io::Error::other(e)),
        };
        Ok(())
    }
    pub(crate) fn records(&mut self) -> io::Result<&mut Records> {
        match &mut self.state {
            State::Handshake(mid) => Ok(mid.get_mut()),
            #[cfg(target_os = "macos")]
            State::Accept(mid) => Ok(mid.get_mut()),
            State::Open(s) => Ok(s.get_mut()),
            State::Failed => Err(io::ErrorKind::NotConnected.into()),
        }
    }
    pub(crate) fn open(&mut self) -> io::Result<&mut RecordStream<Records>> {
        match &mut self.state {
            State::Open(s) => Ok(s),
            _ => Err(io::ErrorKind::NotConnected.into()),
        }
    }
    pub fn ready(&self) -> bool {
        matches!(self.state, State::Open(_))
    }
    pub fn key_exchange(&self) -> Option<(u16, u16)> {
        self.metadata.signature()
    }
    pub fn feed(&mut self, input: &[u8]) -> io::Result<()> {
        let records = self.records()?;
        if !records.output.is_empty() || !records.input.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        records.input.extend(input);
        if !self.ready() {
            self.metadata.record(input);
            match std::mem::replace(&mut self.state, State::Failed) {
                State::Handshake(mid) => self.transition(mid.handshake())?,
                #[cfg(target_os = "macos")]
                State::Accept(mid) => self.accept_step(mid.handshake())?,
                _ => return Err(io::ErrorKind::NotConnected.into()),
            }
        }
        Ok(())
    }
    pub fn has_output(&self) -> bool {
        match &self.state {
            State::Handshake(mid) => !mid.get_ref().output.is_empty(),
            #[cfg(target_os = "macos")]
            State::Accept(mid) => !mid.get_ref().output.is_empty(),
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
    pub fn take_output(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.records()?.output.read(buf)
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
}

use std::{
    pin::Pin,
    task::{Context, Poll, ready},
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
pub struct Tunnel<S> {
    socket: S,
    engine: Engine,
    closed: bool,
    partial: Vec<u8>,
    plaintext: VecDeque<u8>,
    pending: Option<std::sync::Arc<std::sync::atomic::AtomicI32>>,
}
pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(
    socket: S,
    engine: Engine,
) -> io::Result<Tunnel<S>> {
    let mut tunnel = Tunnel {
        socket,
        engine,
        partial: Vec::new(),
        plaintext: VecDeque::new(),
        pending: None,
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
    pub fn track_pending(&mut self, count: std::sync::Arc<std::sync::atomic::AtomicI32>) {
        self.pending = Some(count);
    }
    /// Adjust the caller's transport options without replacing the TLS state.
    pub fn transport_mut(&mut self) -> &mut S {
        &mut self.socket
    }
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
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
        // Read exactly one TLS record. A Java socket layered with
        // autoClose=false may continue with plaintext after close_notify.
        loop {
            let used = self.partial.len();
            let size = if used < 5 {
                5
            } else {
                5 + usize::from(u16::from_be_bytes([self.partial[3], self.partial[4]]))
            };
            if size > 5 + 16384 + 2048 {
                return Poll::Ready(Err(io::ErrorKind::InvalidData.into()));
            }
            if used == size {
                let result = self.engine.feed(&self.partial);
                self.partial.clear();
                return Poll::Ready(result);
            }
            let mut bytes = [0; 4096];
            let mut input = ReadBuf::new(&mut bytes[..(size - used).min(4096)]);
            ready!(Pin::new(&mut self.socket).poll_read(cx, &mut input))?;
            if input.filled().is_empty() {
                return Poll::Ready(Err(io::ErrorKind::UnexpectedEof.into()));
            }
            self.partial.extend_from_slice(input.filled());
        }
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
            if !self.plaintext.is_empty() {
                let n = self.plaintext.read(buf.initialize_unfilled())?;
                buf.advance(n);
                if let Some(count) = &self.pending {
                    count.store(
                        self.plaintext.len() as i32,
                        std::sync::atomic::Ordering::Relaxed,
                    );
                }
                return Poll::Ready(Ok(()));
            }
            let mut block = [0; 16384];
            let small = self.pending.is_some() && buf.remaining() < block.len();
            match self.engine.decrypt(if small {
                &mut block
            } else {
                buf.initialize_unfilled()
            }) {
                Ok(n) => {
                    if small {
                        let copied = n.min(buf.remaining());
                        buf.put_slice(&block[..copied]);
                        self.plaintext.extend(&block[copied..n]);
                        if let Some(count) = &self.pending {
                            count.store((n - copied) as i32, std::sync::atomic::Ordering::Relaxed);
                        }
                    } else {
                        buf.advance(n);
                    }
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

const SUITES: &[(u16, &str)] = &[
    (0x1301, "TLS_AES_128_GCM_SHA256"),
    (0x1302, "TLS_AES_256_GCM_SHA384"),
    (0x1303, "TLS_CHACHA20_POLY1305_SHA256"),
    (0xc02f, "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256"),
    (0xc030, "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384"),
    (0xc02b, "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256"),
    (0xc02c, "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384"),
    (0xcca8, "TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256"),
    (0xcca9, "TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256"),
];

pub fn suite_name(id: u16) -> io::Result<&'static str> {
    SUITES
        .iter()
        .find(|(code, _)| *code == id)
        .map(|(_, n)| *n)
        .ok_or(io::ErrorKind::Unsupported.into())
}

#[cfg(target_os = "macos")]
pub fn suite_id(name: &str) -> Option<u16> {
    SUITES
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(code, _)| *code)
}
