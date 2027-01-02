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

struct Socket {
    stream: TcpStream,
    writing: bool,
}
impl Read for Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.writing = false;
        self.stream.try_read(buf)
    }
}
impl Write for Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writing = true;
        self.stream.try_write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Socket {
    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.writing {
            self.stream.poll_write_ready(cx)
        } else {
            self.stream.poll_read_ready(cx)
        }
    }
}

pub struct Client {
    stream: TlsStream<Socket>,
    // The binding requires retries of interrupted writes with identical bytes.
    pending: Vec<u8>,
    sent: usize,
    closed: bool,
}

pub async fn connect(host: &str, port: u16) -> io::Result<Client> {
    if host.is_empty() || host.contains('\0') || port == 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let credentials = SchannelCred::builder()
        .enabled_protocols(&[Protocol::Tls12, Protocol::Tls13])
        .acquire(Direction::Outbound)?;
    let socket = Socket {
        stream: TcpStream::connect((host, port)).await?,
        writing: false,
    };
    let mut result = Builder::new().domain(host).connect(credentials, socket);
    loop {
        match result {
            Ok(stream) => {
                return Ok(Client {
                    stream,
                    pending: Vec::new(),
                    sent: 0,
                    closed: false,
                });
            }
            Err(HandshakeError::Failure(e)) => return Err(e),
            Err(HandshakeError::Interrupted(mid)) => {
                std::future::poll_fn(|cx| mid.get_ref().poll_ready(cx)).await?;
                result = mid.handshake();
            }
        }
    }
}
impl Client {
    fn drain(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        while self.sent < self.pending.len() {
            match self.stream.write(&self.pending[self.sent..]) {
                Ok(0) => return Poll::Ready(Err(io::ErrorKind::WriteZero.into())),
                Ok(n) => self.sent += n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    ready!(self.stream.get_ref().poll_ready(cx))?
                }
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
        self.sent = 0;
        self.pending.clear();
        Poll::Ready(Ok(()))
    }
}
impl AsyncRead for Client {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        ready!(self.drain(cx))?;
        loop {
            match self.stream.read(buf.initialize_unfilled()) {
                Ok(n) => {
                    buf.advance(n);
                    return Poll::Ready(Ok(()));
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    ready!(self.stream.get_ref().poll_ready(cx))?
                }
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
    }
}
impl AsyncWrite for Client {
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
        loop {
            match self.stream.flush() {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    ready!(self.stream.get_ref().poll_ready(cx))?
                }
                result => return Poll::Ready(result),
            }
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
