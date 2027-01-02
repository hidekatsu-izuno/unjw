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
    Open(RecordStream<Records>),
    Failed,
}
pub struct Engine {
    pub(crate) state: State,
    #[cfg(windows)]
    pub(crate) chain: std::sync::Arc<std::sync::OnceLock<Vec<Vec<u8>>>>,
}
impl Engine {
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
