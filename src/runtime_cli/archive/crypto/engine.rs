//! Nonblocking TLS records over Java NIO buffers.

use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::archive::object::{Payload as _, PayloadAllocator};

use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    sync::{Arc, Mutex},
};

use openssl::{
    error::ErrorStack,
    pkey::{PKey, Public},
    ssl::{Error, ErrorCode, ShutdownState, SslContext, SslRef, SslStream},
};
use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val,
    error::Context,
};
use wasmtime_wasi::runtime::in_tokio;

use super::{
    GuestArray, Handle, Tls,
    settings::{Settings, Update},
    state, string,
};
use crate::runtime_cli::{
    archive::http::char_array,
    http_io::GuestBytes,
    tls::{self, CipherSuites, verification},
};

const RECORD_HEADER: usize = 5;
const APPLICATION: usize = jca::APPLICATION_SIZE as usize;
const PACKET: usize = jca::PACKET_SIZE as usize;

#[derive(Default)]
struct Records {
    inbound: VecDeque<u8>,
    outbound: VecDeque<u8>,
}

impl Read for Records {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        if !target.is_empty() && self.inbound.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        Ok(drain(&mut self.inbound, target))
    }
}

impl Write for Records {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.outbound.extend(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(any(windows, target_os = "macos"))]
mod native;

struct Engine {
    #[cfg(any(windows, target_os = "macos"))]
    default_client: bool,
    #[cfg(any(windows, target_os = "macos"))]
    native: Option<native::Client>,
    settings: Settings,
    stream: Option<SslStream<Records>>,
    verification: Option<verification::Worker<(SslStream<Records>, Result<(), Error>)>>,
    peer: Option<String>,
    peer_port: i32,
    session: Arc<tls::Session>,
    handshake_session: Option<Arc<tls::Session>>,
    http: Option<HttpView>,

    client: Option<bool>,
    handshaking: bool,
    initial_wrap: bool,
    closing: bool,
    inbound_done: bool,
    outbound_done: bool,
    failed: bool,
    check_peer_key: bool,
    pending_key: Option<PKey<Public>>,
    pending: Vec<u8>,
}

type Keys = (tls::identity::Task, tls::identity::Request);
type Trust = (verification::Task, verification::Request);

#[derive(Default)]
struct HttpView {
    trust: Option<Trust>,
    keys: Option<Keys>,
    alpn: Option<Vec<u8>>,
}

pub(in crate::runtime_cli) struct HttpEngine(Arc<Mutex<Engine>>);

impl HttpEngine {
    pub(in crate::runtime_cli) fn new(
        context: SslContext,
        protocols: i32,
        ciphers: Option<CipherSuites>,
        host: &str,
        port: i32,
    ) -> Self {
        let mut engine = Engine::new(context, protocols, Some(host.to_owned()));
        engine.peer_port = port;
        engine.client = Some(true);
        engine.handshaking = true;
        engine.settings.ciphers = ciphers;
        engine.http = Some(HttpView::default());
        Self(Arc::new(Mutex::new(engine)))
    }

    pub(in crate::runtime_cli) fn constraints(
        &self,
    ) -> Option<(i32, CipherSuites, tls::HandshakeAlgorithms)> {
        let engine = self.0.lock_unpoisoned();
        engine.settings.constrained.as_ref().cloned()
    }

    pub(in crate::runtime_cli) fn pause(&self, ssl: &SslRef, error: ErrorCode) -> io::Result<bool> {
        let (trust, keys) = if verification::paused(error) {
            (verification::claim(ssl), None)
        } else if tls::identity::paused(error) {
            (None, tls::identity::claim(ssl))
        } else {
            return Ok(false);
        };
        if trust.is_none() && keys.is_none() {
            return Ok(false);
        }
        let mut engine = self.0.lock_unpoisoned();
        engine.handshake_session = tls::Session::observe(
            ssl,
            engine.peer.as_deref(),
            engine.peer_port,
            engine.handshake_session.as_ref(),
        )?;
        engine.http = Some(HttpView {
            trust,
            keys,
            alpn: ssl.selected_alpn_protocol().map(<[u8]>::to_vec),
        });
        Ok(true)
    }

    pub(in crate::runtime_cli) fn queue_peer_key(&self, ssl: &SslRef) -> Result<bool, ErrorStack> {
        let mut engine = self.0.lock_unpoisoned();
        if !engine.check_peer_key {
            return Ok(false);
        }
        engine.pending_key = tls::peer_key(ssl);
        if engine.pending_key.is_none() && tls::requires_peer_key(ssl) {
            return Err(ErrorStack::get());
        }
        Ok(engine.pending_key.is_some())
    }

    pub(in crate::runtime_cli) fn complete(&self, ssl: &SslRef) -> io::Result<Arc<tls::Session>> {
        let mut engine = self.0.lock_unpoisoned();
        if engine.failed || engine.pending_key.is_some() {
            return Err(ErrorStack::get().into());
        }
        let session = tls::Session::complete(
            ssl,
            engine.peer.clone(),
            engine.peer_port,
            engine.handshake_session.as_deref(),
        )?;
        engine.session = Arc::clone(&session);
        engine.handshake_session = None;
        engine.handshaking = false;
        Ok(session)
    }

    pub(in crate::runtime_cli::archive) fn reference<T>(
        &self,
        store: impl wasmtime::AsContextMut<Data = T>,
    ) -> Result<Handle> {
        ExternRef::new(store, Arc::clone(&self.0))
    }

    pub(in crate::runtime_cli::archive) fn identity(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }
}

impl Drop for HttpEngine {
    fn drop(&mut self) {
        let mut engine = self.0.lock_unpoisoned();
        if let Some(session) = engine.handshake_session.take() {
            session.invalidate();
        }
        engine.handshaking = false;
        engine.http = Some(HttpView::default());
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // An unreachable SSLEngine has no transport to notify. SSL_free would
        // otherwise revoke the shared session ID or latest TLS 1.3 ticket.
        // Do not hide failed handshakes, fatal alerts or truncated input.
        if !self.failed
            && !self.handshaking
            && !self.inbound_done
            && self.session_ready()
            && let Some(stream) = self.stream.as_mut()
        {
            let state = stream.get_shutdown();
            stream.set_shutdown(state | ShutdownState::SENT);
        }
    }
}

impl Engine {
    fn new(context: SslContext, protocols: i32, peer: Option<String>) -> Self {
        Self {
            #[cfg(any(windows, target_os = "macos"))]
            default_client: false,
            #[cfg(any(windows, target_os = "macos"))]
            native: None,
            settings: Settings::new(context, protocols),
            stream: None,
            verification: None,
            peer,
            peer_port: -1,
            session: tls::Session::empty(),
            handshake_session: None,
            http: None,
            client: None,
            handshaking: false,
            initial_wrap: false,
            closing: false,
            inbound_done: false,
            outbound_done: false,
            failed: false,
            check_peer_key: false,
            pending_key: None,
            pending: Vec::new(),
        }
    }

    fn begin(&mut self) -> i32 {
        if self.http.is_some() {
            return jca::TLS_STATE_ERROR;
        }
        if self.failed || self.closing {
            return jca::TLS_FAILURE;
        }
        if self.handshaking {
            return jca::ENGINE_OK;
        }
        let Some(client) = self.client else {
            return jca::TLS_STATE_ERROR;
        };
        if self.stream.is_some() {
            return jca::TLS_FAILURE;
        }
        #[cfg(any(windows, target_os = "macos"))]
        if self.native.is_some() {
            return jca::TLS_FAILURE;
        }
        #[cfg(any(windows, target_os = "macos"))]
        if client
            && self.default_client
            && !self.check_peer_key
            && let Some(host) = self.peer.as_deref()
        {
            match self.settings.native_client(host) {
                Ok(Some((engine, rules, suites))) => {
                    self.native = Some(native::Client {
                        engine,
                        rules,
                        suites,
                    });
                    self.handshaking = true;
                    return jca::ENGINE_OK;
                }
                Err(_) => return jca::TLS_HANDSHAKE_FAILURE,
                Ok(None) => {}
            }
        }
        match self
            .settings
            .ssl(
                self.peer.as_deref(),
                self.peer_port,
                client,
                self.check_peer_key,
            )
            .and_then(|ssl| SslStream::new(ssl, Records::default()).map_err(io::Error::other))
        {
            Ok(stream) => {
                self.stream = Some(stream);
                self.handshaking = true;
                self.initial_wrap = client;
                jca::ENGINE_OK
            }
            Err(_) => jca::TLS_HANDSHAKE_FAILURE,
        }
    }

    fn handshake_status(&self) -> i32 {
        if let Some(http) = &self.http {
            return if http.trust.is_some() || http.keys.is_some() {
                jca::NEED_TASK
            } else if self.handshaking {
                jca::NEED_UNWRAP
            } else {
                jca::NOT_HANDSHAKING
            };
        }
        if self.failed && !self.has_output() {
            return jca::NOT_HANDSHAKING;
        }
        if self.has_output() || self.closing && !self.outbound_done {
            jca::NEED_WRAP
        } else if self.handshaking {
            if let Some(worker) = &self.verification {
                return if worker.waiting() {
                    jca::NEED_TASK
                } else {
                    jca::NEED_WRAP
                };
            }
            #[cfg(any(windows, target_os = "macos"))]
            if self.native.is_some() {
                return jca::NEED_UNWRAP;
            }
            let ssl = self.stream.as_ref().expect("handshake stream").ssl();
            if handshake_task_waiting(ssl) {
                jca::NEED_TASK
            } else if self.initial_wrap
                || tls::matcher::ready(ssl)
                || tls::identity::ready(ssl)
                || tls::verification::ready(ssl)
            {
                jca::NEED_WRAP
            } else {
                jca::NEED_UNWRAP
            }
        } else {
            jca::NOT_HANDSHAKING
        }
    }

    fn has_output(&self) -> bool {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(client) = &self.native {
            return client.engine.has_output();
        }
        self.stream
            .as_ref()
            .is_some_and(|s| !s.get_ref().outbound.is_empty())
    }

    fn control(&mut self, operation: i32) -> i32 {
        match operation {
            jca::ENGINE_BEGIN => self.begin(),
            jca::ENGINE_HAS_PEER_KEY => i32::from(self.pending_key.is_some()),
            jca::ENGINE_CHECK_PEER_KEY if self.http.is_some() || !self.started() => {
                self.check_peer_key = true;
                jca::ENGINE_OK
            }
            jca::ENGINE_ACCEPT_PEER_KEY | jca::ENGINE_DECLINE_SHARE
                if self.pending_key.is_some() =>
            {
                self.pending_key = None;
                let accept = operation == jca::ENGINE_ACCEPT_PEER_KEY;
                if self
                    .stream
                    .as_ref()
                    .is_some_and(|stream| tls::shares::decide(stream.ssl(), accept))
                {
                    // Resume ClientHello on the next wrap, including when
                    // another candidate still needs a policy decision.
                    self.initial_wrap = true;
                    return jca::NEED_WRAP;
                }
                if !accept {
                    return self.reject_key();
                }
                self.check_peer_key = false;
                self.finish_transfer()
            }
            jca::ENGINE_REJECT_PEER_KEY => self.reject_key(),
            jca::ENGINE_HANDSHAKE => self.handshake_status(),
            jca::ENGINE_GET_MODE => i32::from(self.client == Some(true)),
            jca::ENGINE_SET_SERVER | jca::ENGINE_SET_CLIENT if self.started() => {
                jca::TLS_MODE_LOCKED
            }
            jca::ENGINE_SET_SERVER | jca::ENGINE_SET_CLIENT => {
                self.client = Some(operation == jca::ENGINE_SET_CLIENT);
                jca::ENGINE_OK
            }
            jca::ENGINE_CLOSE_INBOUND => {
                let truncated = !self.inbound_done && self.started() && !self.failed;
                self.inbound_done = true;
                self.pending.clear();
                self.cancel_verification();
                if truncated {
                    jca::TLS_FAILURE
                } else {
                    jca::ENGINE_OK
                }
            }
            jca::ENGINE_CLOSE_OUTBOUND => {
                self.closing = true;
                self.cancel_verification();
                #[cfg(any(windows, target_os = "macos"))]
                let detached = self.native.is_none();
                #[cfg(not(any(windows, target_os = "macos")))]
                let detached = true;
                self.outbound_done |= detached && self.stream.is_none();
                jca::ENGINE_OK
            }
            jca::ENGINE_INBOUND_DONE => i32::from(self.inbound_done),
            jca::ENGINE_OUTBOUND_DONE => i32::from(self.outbound_done && !self.has_output()),
            jca::ENGINE_CONSTRAINT_PROTOCOLS
                if self.http.is_some() && self.settings.constrained.is_none() =>
            {
                self.settings.protocols
            }
            jca::ENGINE_CONSTRAINT_PROTOCOLS if self.started() => -1,
            jca::ENGINE_CONSTRAINT_PROTOCOLS | jca::ENGINE_PROTOCOLS => self.settings.protocols,
            jca::ENGINE_SESSION_READY => i32::from(!self.handshaking && self.session_ready()),
            jca::ENGINE_CLIENT_AUTH => self.settings.client_auth,
            operation
                if (jca::ENGINE_SET_SESSION_CREATION..=jca::ENGINE_SET_SESSION_CREATION + 1)
                    .contains(&operation) =>
            {
                self.settings.enable_session_creation =
                    operation != jca::ENGINE_SET_SESSION_CREATION;
                jca::ENGINE_OK
            }
            jca::ENGINE_CIPHER_ORDER => i32::from(self.settings.prefer_local_cipher_order),
            jca::ENGINE_SET_ALPN_SELECTOR | jca::ENGINE_CLEAR_ALPN_SELECTOR => {
                self.settings.alpn_selector = operation == jca::ENGINE_SET_ALPN_SELECTOR;
                jca::ENGINE_OK
            }
            operation
                if (jca::ENGINE_SET_CLIENT_AUTH
                    ..=jca::ENGINE_SET_CLIENT_AUTH + jca::CLIENT_AUTH_NEED)
                    .contains(&operation) =>
            {
                self.settings.client_auth = operation - jca::ENGINE_SET_CLIENT_AUTH;
                jca::ENGINE_OK
            }
            _ => jca::TLS_STATE_ERROR,
        }
    }

    #[cfg(test)]
    fn configure(&mut self, protocols: i32, endpoint: Option<Option<&str>>) -> i32 {
        if self.started() {
            return jca::TLS_MODE_LOCKED;
        }
        self.settings.update(protocols, endpoint.flatten())
    }

    #[cfg(test)]
    fn set_options(
        &mut self,
        protocols: i32,
        endpoint: Option<Option<&str>>,
        ciphers: Option<Vec<Option<String>>>,
        alpn: Option<Vec<String>>,
    ) -> i32 {
        self.settings
            .set_options(protocols, endpoint.flatten(), ciphers, alpn)
    }

    fn application_protocol(&self, handshake: bool) -> Option<&[u8]> {
        if let Some(http) = &self.http {
            return if handshake {
                self.handshaking.then_some(http.alpn.as_deref()).flatten()
            } else {
                self.session_ready()
                    .then_some(self.session.application.as_slice())
            };
        }
        #[cfg(any(windows, target_os = "macos"))]
        if self.native.is_some() {
            return (!handshake && self.session_ready())
                .then_some(self.session.application.as_slice());
        }
        if handshake && let Some(worker) = &self.verification {
            return worker.alpn();
        }
        let ssl = self.stream.as_ref()?.ssl();
        if handshake {
            (self.handshaking && !self.failed)
                .then(|| ssl.selected_alpn_protocol())
                .flatten()
        } else {
            ssl.is_init_finished()
                .then(|| ssl.selected_alpn_protocol().unwrap_or_default())
        }
    }

    fn transfer(&mut self, wrap: bool, source: &[u8], target: &mut [u8]) -> Transfer {
        if self.http.is_some() || self.pending_key.is_some() {
            return Transfer::status(jca::TLS_STATE_ERROR);
        }
        if self.failed {
            #[cfg(any(windows, target_os = "macos"))]
            if self.native.is_some() {
                return Transfer::status(jca::TLS_FAILURE);
            }
            if wrap && self.has_output() {
                let mut result = self.wrap(&[], target);
                result.handshake = self.handshake_status();
                if !self.has_output() {
                    self.outbound_done = true;
                    result.status = jca::CLOSED;
                }
                return result;
            }
            return Transfer::status(jca::TLS_FAILURE);
        }
        if if wrap {
            self.outbound_done && !self.has_output()
        } else {
            self.inbound_done
        } {
            return Transfer::status(jca::CLOSED);
        }
        if !self.started() {
            let started = self.begin();
            if started < 0 {
                return Transfer::status(started);
            }
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(mut client) = self.native.take() {
            let result = client.transfer(self, wrap, source, target);
            self.native = Some(client);
            if result.status < 0 {
                self.failed = true;
            }
            return result;
        }
        let mut result = if wrap {
            self.wrap(source, target)
        } else {
            self.unwrap(source, target)
        };
        if result.status < 0 {
            self.failed = true;
            if let Some(session) = &self.handshake_session {
                session.invalidate();
            }
            return result;
        }
        if self.check_peer_key
            && self.handshaking
            && let Some(stream) = &self.stream
        {
            let ssl = stream.ssl();
            if let Some(key) = tls::shares::pending(ssl).or_else(|| tls::peer_key(ssl)) {
                if !tls::shares::checked(ssl, &key) {
                    self.pending_key = Some(key);
                    result.handshake = jca::ENGINE_PENDING_PEER_KEY;
                    return result;
                }
                self.check_peer_key = false;
            } else if tls::requires_peer_key(ssl) {
                return Transfer::status(self.reject_key());
            }
        }
        result.handshake = self.finish_transfer();
        if result.handshake < 0 {
            return Transfer::status(result.handshake);
        }
        result
    }

    fn reject_key(&mut self) -> i32 {
        self.pending_key = None;
        self.failed = true;
        self.handshaking = false;
        self.stream = None;
        if let Some(session) = self.handshake_session.take() {
            session.invalidate();
        }
        jca::TLS_HANDSHAKE_FAILURE
    }

    // Publish a session only after the Java callback accepts the peer key.
    fn finish_transfer(&mut self) -> i32 {
        if self.handshaking
            && !self.has_output()
            && let Some(stream) = &self.stream
            && stream.ssl().is_init_finished()
        {
            let handshake = self.handshake_session.take();
            match tls::Session::complete(
                stream.ssl(),
                self.peer.clone(),
                self.peer_port,
                handshake.as_deref(),
            ) {
                Ok(session) => self.session = session,
                Err(_) => {
                    self.failed = true;
                    if let Some(handshake) = handshake {
                        handshake.invalidate();
                    }
                    return jca::TLS_HANDSHAKE_FAILURE;
                }
            }
            self.handshaking = false;
            return jca::FINISHED;
        }
        self.handshake_status()
    }

    fn wrap(&mut self, source: &[u8], target: &mut [u8]) -> Transfer {
        let mut result = Transfer::status(jca::ENGINE_OK);
        if !self.has_output() {
            if self.handshaking && !self.closing {
                if self.handshake_status() == jca::NEED_TASK {
                    return result;
                }
                self.initial_wrap = false;
                if self.drive_handshake() < 0 {
                    return Transfer::status(jca::TLS_HANDSHAKE_FAILURE);
                }
            } else if self.closing {
                let stream = self.stream.as_mut().expect("initialized TLS stream");
                if let Err(error) = stream.shutdown()
                    && !retry(&error)
                {
                    return Transfer::status(jca::TLS_FAILURE);
                }
                self.outbound_done = stream.get_shutdown().contains(ShutdownState::SENT);
            } else if !source.is_empty() {
                // Leave the source position unchanged when the destination cannot hold the record.
                let limit = tls::fragment_limit(self.settings.packet_size);
                let source = &source[..source.len().min(limit)];
                let required = if limit < APPLICATION {
                    source.len() + tls::RECORD_OVERHEAD
                } else {
                    source.len() + (PACKET - APPLICATION)
                };
                if target.len() < required {
                    return Transfer::status(jca::OVERFLOW);
                }
                let stream = self.stream.as_mut().expect("initialized TLS stream");
                match stream.ssl_write(source) {
                    Ok(size) => result.consumed = size,
                    Err(error) if retry(&error) => {}
                    Err(_) => return Transfer::status(jca::TLS_FAILURE),
                }
            }
        }
        let Some(stream) = &mut self.stream else {
            // The delegated trust task owns the current handshake step.
            return result;
        };
        let outbound = &mut stream.get_mut().outbound;
        let mut available = target;
        while !outbound.is_empty() {
            let packet = record_size(outbound.make_contiguous()).expect("OpenSSL TLS record");
            if available.len() < packet {
                if result.produced == 0 {
                    result.status = jca::OVERFLOW;
                }
                return result;
            }
            let (output, rest) = available.split_at_mut(packet);
            result.produced += drain(outbound, output);
            available = rest;
        }
        if self.outbound_done {
            result.status = jca::CLOSED;
        }
        result
    }

    fn unwrap(&mut self, source: &[u8], target: &mut [u8]) -> Transfer {
        if self.has_output() || matches!(self.handshake_status(), jca::NEED_WRAP | jca::NEED_TASK) {
            return Transfer::status(jca::ENGINE_OK);
        }
        if !self.pending.is_empty() {
            return self.deliver(target);
        }
        let Some(packet) = record_size(source) else {
            return Transfer::status(jca::UNDERFLOW);
        };
        if packet > PACKET {
            return Transfer::status(jca::TLS_FAILURE);
        }
        let Some(record) = source.get(..packet) else {
            return Transfer::status(jca::UNDERFLOW);
        };
        let stream = self.stream.as_mut().expect("initialized TLS stream");
        stream.get_mut().inbound.extend(record);
        let mut result = Transfer::status(jca::ENGINE_OK);
        result.consumed = packet;
        if self.handshaking {
            if self.drive_handshake() < 0 {
                return Transfer::status(jca::TLS_HANDSHAKE_FAILURE);
            }
        } else {
            let mut plaintext = [0; APPLICATION];
            match stream.ssl_read(&mut plaintext) {
                Ok(size) if size <= target.len() => {
                    target[..size].copy_from_slice(&plaintext[..size]);
                    result.produced = size;
                }
                Ok(size) => {
                    self.pending.extend_from_slice(&plaintext[..size]);
                    result.status = jca::OVERFLOW;
                }
                Err(error) if retry(&error) => {}
                Err(error) if error.code() == ErrorCode::ZERO_RETURN => {
                    self.inbound_done = true;
                    result.status = jca::CLOSED;
                }
                Err(_) => return Transfer::status(jca::TLS_FAILURE),
            }
        }
        result
    }

    fn drive_handshake(&mut self) -> i32 {
        if self.verification.is_none() {
            let stream = self.stream.as_mut().expect("initialized TLS stream");
            if let Some(gate) = verification::server_gate(stream.ssl()) {
                let mut stream = self.stream.take().expect("initialized TLS stream");
                self.verification = Some(verification::Worker::start(
                    gate,
                    self.handshake_session.clone(),
                    move || {
                        let result = stream.do_handshake();
                        (stream, result)
                    },
                ));
            } else {
                return handshake_result(stream.do_handshake());
            }
        }
        let worker = self
            .verification
            .as_mut()
            .expect("server certificate verification");
        let Some((stream, result)) = in_tokio(worker.advance()) else {
            return jca::ENGINE_OK;
        };
        self.stream = Some(stream);
        self.verification = None;
        handshake_result(result)
    }

    fn started(&self) -> bool {
        #[cfg(any(windows, target_os = "macos"))]
        if self.native.is_some() {
            return true;
        }
        self.stream.is_some() || self.verification.is_some() || self.http.is_some()
    }

    fn cancel_verification(&mut self) {
        if self.verification.take().is_some() {
            self.closing = true;
            self.handshaking = false;
            self.inbound_done = true;
            self.outbound_done = true;
            if let Some(session) = self.handshake_session.take() {
                session.invalidate();
            }
        }
    }

    fn claim_verification(&mut self) -> Option<Trust> {
        if let Some(http) = &mut self.http {
            return http.trust.take();
        }
        if let Some(worker) = &self.verification {
            return worker.claim();
        }
        verification::claim(self.stream.as_ref()?.ssl())
    }

    fn claim_key(&mut self) -> Option<Keys> {
        if let Some(http) = &mut self.http {
            return http.keys.take();
        }
        tls::identity::claim(self.stream.as_ref()?.ssl())
    }

    fn deliver(&mut self, target: &mut [u8]) -> Transfer {
        if target.len() < self.pending.len() {
            return Transfer::status(jca::OVERFLOW);
        }
        let size = self.pending.len();
        target[..size].copy_from_slice(&self.pending);
        self.pending.clear();
        let mut result = Transfer::status(jca::ENGINE_OK);
        result.produced = size;
        result
    }

    fn session_ready(&self) -> bool {
        !self.session.id().is_empty()
    }

    fn observe_session(&mut self, create: bool) -> io::Result<Option<(i32, Arc<tls::Session>)>> {
        if self.failed || self.closing || create && !self.handshaking {
            return Ok(None);
        }
        if self.session_ready() {
            return Ok(Some((jca::SESSION_ESTABLISHED, Arc::clone(&self.session))));
        }
        if !create && self.handshake_session.is_none() {
            return Ok(None);
        }
        if let Some(worker) = &self.verification {
            self.handshake_session = worker.session().cloned();
        } else if let Some(stream) = self.stream.as_ref().filter(|_| self.handshaking) {
            self.handshake_session = tls::Session::observe(
                stream.ssl(),
                self.peer.as_deref(),
                self.peer_port,
                self.handshake_session.as_ref(),
            )?;
        }
        Ok(self
            .handshake_session
            .clone()
            .map(|session| (jca::SESSION_PENDING, session)))
    }

    #[cfg(test)]
    fn session(&self) -> (&'static str, &'static str) {
        (self.session.protocol, self.session.cipher)
    }
}

fn handshake_result(result: Result<(), Error>) -> i32 {
    match result {
        Err(error) if !retry(&error) => jca::TLS_HANDSHAKE_FAILURE,
        _ => jca::ENGINE_OK,
    }
}

fn retry(error: &Error) -> bool {
    matches!(
        error.code(),
        ErrorCode::WANT_READ | ErrorCode::WANT_WRITE | ErrorCode::WANT_CLIENT_HELLO_CB
    ) || tls::identity::paused(error.code())
        || tls::verification::paused(error.code())
}

fn handshake_task_waiting(ssl: &openssl::ssl::SslRef) -> bool {
    tls::matcher::waiting(ssl) || tls::identity::waiting(ssl) || tls::verification::waiting(ssl)
}

fn record_size(source: &[u8]) -> Option<usize> {
    let header = source.get(..RECORD_HEADER)?;
    Some(RECORD_HEADER + u16::from_be_bytes([header[3], header[4]]) as usize)
}

fn drain(queue: &mut VecDeque<u8>, target: &mut [u8]) -> usize {
    let length = target.len().min(queue.len());
    target[..length].copy_from_slice(&queue.make_contiguous()[..length]);
    queue.drain(..length);
    length
}

struct Transfer {
    status: i32,
    handshake: i32,
    consumed: usize,
    produced: usize,
}

impl Transfer {
    fn status(status: i32) -> Self {
        Self {
            status,
            handshake: jca::NOT_HANDSHAKING,
            consumed: 0,
            produced: 0,
        }
    }
}

fn open<T>(
    mut caller: Caller<'_, T>,
    context: Handle,
    peer: Option<GuestArray>,
    port: i32,
) -> Result<(i32, Option<Handle>)> {
    let state = state::<Tls, _>(&caller, &context)?;
    let tls = state.lock_unpoisoned();
    let Some(context) = tls.context.as_deref().cloned() else {
        return Ok((jca::TLS_STATE_ERROR, None));
    };
    let peer = peer.map(|chars| string(&mut caller, &chars)).transpose()?;
    let mut engine = Engine::new(context, tls.protocol.protocols(), peer);
    engine.settings.policy = tls.policy.clone();
    engine.settings.platform_trust = tls.platform_trust;
    engine.settings.caller_records = true;
    #[cfg(any(windows, target_os = "macos"))]
    {
        engine.default_client = tls.platform_client || tls.record_anchors.is_some();
        engine.settings.record_anchors = tls.record_anchors.clone();
    }
    engine.settings.prefer_local_cipher_order = tls.prefer_local_cipher_order;
    engine.peer_port = port;
    Ok((
        jca::ENGINE_OK,
        Some(ExternRef::new(&mut caller, Arc::new(Mutex::new(engine)))?),
    ))
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngine.name(),
        |caller: Caller<'_, T>, context: Handle, peer: Option<GuestArray>| {
            open(caller, context, peer, -1)
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::TlsEngineWithPeer.name(), open::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineControl.name(),
        |caller: Caller<'_, T>, handle: Handle, operation: i32| {
            let state = state::<Engine, _>(&caller, &handle)?;
            let result = state.lock_unpoisoned().control(operation);
            Ok(result)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEnginePeerKey.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let state = state::<Engine, _>(&caller, &handle)?;
            let key = state
                .lock_unpoisoned()
                .pending_key
                .clone()
                .context("missing TLS peer key")?;
            ExternRef::new(&mut caller, key)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineTransfer.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         wrap: i32,
         source: GuestArray,
         start: i32,
         length: i32,
         target: GuestArray,
         offset: i32,
         capacity: i32| {
            let state = state::<Engine, _>(&caller, &handle)?;
            let source = GuestBytes::new(&caller, &source, start, length)?;
            let target = GuestBytes::new(&caller, &target, offset, capacity)?;
            let wrap = wrap != 0;
            let mut input = [0; PACKET];
            let limit = if wrap { APPLICATION } else { PACKET };
            let input = &mut input[..source.len().min(limit)];
            source.copy_to(&mut caller, 0, input)?;
            let mut output = [0; PACKET];
            let output = &mut output[..target.len().min(PACKET)];
            let result = state.lock_unpoisoned().transfer(wrap, input, output);
            target.copy_from(&mut caller, 0, &output[..result.produced])?;
            Ok((
                result.status,
                result.handshake,
                result.consumed as i32,
                result.produced as i32,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineSessionCertificates.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let state = state::<Engine, _>(&caller, &handle)?;
            let session = Arc::clone(&state.lock_unpoisoned().session);
            ExternRef::new(&mut caller, session).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineOptions.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         protocols: i32,
         parameters: i32,
         endpoint: Option<GuestArray>,
         ciphers: Option<GuestArray>,
         alpn: Option<GuestArray>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let Some(update) = Update::decode(&mut caller, parameters, endpoint, ciphers, alpn)?
            else {
                return Ok(jca::TLS_STATE_ERROR);
            };
            let mut engine = engine.lock_unpoisoned();
            Ok(if parameters == jca::OPTIONS_CONSTRAINED {
                update.constrain(&mut engine.settings, protocols)
            } else {
                update.apply(&mut engine.settings, protocols)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineParameters.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         protocols: i32,
         parameters: Rooted<StructRef>| {
            let Some(update) = Update::from_parameters(&mut caller, &parameters)? else {
                return Ok(jca::TLS_STATE_ERROR);
            };
            let engine = state::<Engine, _>(&caller, &handle)?;
            let status = update.apply(&mut engine.lock_unpoisoned().settings, protocols);
            Ok(status)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineDefaultName.name(),
        |mut caller: Caller<'_, T>, handle: Handle, host: Rooted<StructRef>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let peer = engine.lock_unpoisoned().peer.clone();
            super::session::sni::default_name(&mut caller, peer.as_deref(), &host)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineSniTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         raw: Rooted<StructRef>,
         host: Rooted<StructRef>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let task = engine
                .lock_unpoisoned()
                .stream
                .as_ref()
                .and_then(|stream| tls::matcher::claim(stream.ssl()));
            super::session::sni::guest_task(&mut caller, task, array, raw, host)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineAlpnTask.name(),
        |mut caller: Caller<'_, T>, handle: Handle, array: GuestArray, text: Rooted<StructRef>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let task = engine
                .lock_unpoisoned()
                .stream
                .as_ref()
                .and_then(|stream| tls::alpn::claim(stream.ssl()));
            super::alpn::guest_task(&mut caller, task, array, text)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineKeyTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         types: GuestArray,
         text: Rooted<StructRef>,
         issuers: GuestArray,
         principal: Rooted<StructRef>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let task = engine.lock_unpoisoned().claim_key();
            super::key_selection::guest_task(&mut caller, task, types, text, issuers, principal)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineTrustTask.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         certificate: Rooted<StructRef>,
         text: Rooted<StructRef>| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let task = engine.lock_unpoisoned().claim_verification();
            super::verification::guest_task(&mut caller, task, array, certificate, text)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsCipherSuites.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         source: i32,
         array: GuestArray,
         empty: Rooted<StructRef>| {
            let suites = if matches!(
                source,
                jca::CIPHERS_ENGINE_ENABLED | jca::CIPHERS_ENGINE_SUPPORTED
            ) {
                state::<Engine, _>(&caller, &handle)?
                    .lock_unpoisoned()
                    .settings
                    .suites(source == jca::CIPHERS_ENGINE_SUPPORTED)?
            } else {
                let context = state::<Tls, _>(&caller, &handle)?;
                let context = context.lock_unpoisoned();
                let native = context
                    .context
                    .as_ref()
                    .context("uninitialized TLS context")?;
                let supported = source == jca::CIPHERS_CONTEXT_SUPPORTED;
                let versions = if supported {
                    jca::TLS_1_2 | jca::TLS_1_3
                } else {
                    context.protocol.protocols()
                };
                CipherSuites::available(native, versions, supported)?
            };
            java_names(&mut caller, &array, &empty, suites.names())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineAlpn.name(),
        |mut caller: Caller<'_, T>, handle: Handle, handshake: i32, template: GuestArray| {
            let state = state::<Engine, _>(&caller, &handle)?;
            let state = state.lock_unpoisoned();
            state
                .application_protocol(handshake != 0)
                .map(|value| {
                    char_array(&mut caller, &template, value.iter().copied().map(u16::from))
                })
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsEngineHandshakeSession.name(),
        |mut caller: Caller<'_, T>, handle: Handle, create: i32| {
            let engine = state::<Engine, _>(&caller, &handle)?;
            let view = engine.lock_unpoisoned().observe_session(create != 0)?;
            super::session::observation(&mut caller, view)
        },
    )?;
    Ok(())
}

pub(super) fn java_names<'a, T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    empty: &Rooted<StructRef>,
    names: impl IntoIterator<Item = &'a str>,
) -> Result<GuestArray> {
    let field = empty.payload_field(&mut *caller, 0)?;
    let chars = field
        .anyref()
        .flatten()
        .context("Java string characters")?
        .rooted_array(&mut *caller)?
        .context("Java character array")?;
    let ty = empty.ty(&*caller)?;
    let string_allocator = PayloadAllocator::new(&mut *caller, ty);
    let mut result = Vec::new();
    for name in names {
        let chars =
            crate::runtime_cli::archive::http::string_storage(caller, &chars, name.encode_utf16())?;
        let value = PayloadAllocator::allocate(
            &mut *caller,
            &string_allocator,
            &[Val::AnyRef(Some(chars.to_anyref().into()))],
        )?;
        result.push(Val::AnyRef(Some(value.to_anyref().into())));
    }
    let ty = array.ty(&*caller)?;
    let array_allocator = ArrayRefPre::new(&mut *caller, ty);
    ArrayRef::new_fixed(caller, &array_allocator, &result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exchanges_tls_records_and_rejects_the_wrong_hostname() {
        let (client, server) = tls::test_contexts();
        for (protocol, name) in [(jca::TLS_1_2, "TLSv1.2"), (jca::TLS_1_3, "TLSv1.3")] {
            exchange(client.clone(), server.clone(), protocol, name);
        }
    }

    #[test]
    fn packet_size_limits_each_application_record() {
        let (client, server) = tls::test_contexts();
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let (mut sender, mut receiver) =
                pair(client.clone(), server.clone(), protocol, "test.unjw");
            sender.settings.packet_size = 1024;
            assert_eq!(handshake(&mut sender, &mut receiver), jca::ENGINE_OK);
            let message = vec![0x73; 5000];
            let mut offset = 0;
            let mut packet = [0; 1024];
            while offset < message.len() {
                let wrapped = sender.transfer(true, &message[offset..], &mut packet);
                assert_eq!(wrapped.status, jca::ENGINE_OK);
                assert!(wrapped.consumed > 0);
                assert_eq!(record_size(&packet), Some(wrapped.produced));
                let mut decoded = [0; APPLICATION];
                let read = receiver.transfer(false, &packet[..wrapped.produced], &mut decoded);
                assert_eq!(read.status, jca::ENGINE_OK);
                assert_eq!(read.produced, wrapped.consumed);
                assert_eq!(
                    &decoded[..read.produced],
                    &message[offset..offset + read.produced]
                );
                offset += read.produced;
            }
        }
    }

    #[test]
    fn tls_session_captures_the_client_offer_and_stapled_status() {
        use openssl::ocsp::{OcspResponse, OcspResponseStatus};

        let der = OcspResponse::create(OcspResponseStatus::TRY_LATER, None)
            .unwrap()
            .to_der()
            .unwrap();
        let stapled = der.clone();
        let (client, server) = tls::test_contexts_with(|context| {
            context
                .set_status_callback(move |ssl| {
                    ssl.set_ocsp_status(&stapled)?;
                    Ok(true)
                })
                .unwrap();
        });
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let (mut client, mut server) =
                pair(client.clone(), server.clone(), protocol, "test.unjw");
            assert_eq!(handshake(&mut client, &mut server), jca::ENGINE_OK);

            let offered = client.session.signature_algorithms(false);
            assert!(!offered.is_empty());
            assert_eq!(offered, server.session.signature_algorithms(true));
            assert!(client.session.signature_algorithms(true).is_empty());
            assert_eq!(
                client.session.requested_names(),
                server.session.requested_names()
            );
            assert_eq!(client.session.requested_names()[0].wire, b"test.unjw");
            assert_eq!(
                client.session.status_responses(),
                std::slice::from_ref(&der)
            );
            assert_eq!(
                server.session.status_responses(),
                std::slice::from_ref(&der)
            );
        }
    }

    #[test]
    fn server_cipher_order_is_per_engine() {
        let (client_context, server_context) = tls::test_contexts();
        for (protocols, protocol, suites) in [
            (
                jca::TLS_1_2,
                "TLSv1.2",
                [
                    "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256",
                    "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384",
                ],
            ),
            (
                jca::TLS_1_3,
                "TLSv1.3",
                ["TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384"],
            ),
        ] {
            for prefer_local in [true, false] {
                let mut client = Engine::new(client_context.clone(), protocols, None);
                let mut server = Engine::new(server_context.clone(), protocols, None);
                client.control(jca::ENGINE_SET_CLIENT);
                server.control(jca::ENGINE_SET_SERVER);
                server.settings.prefer_local_cipher_order = prefer_local;
                let names = |order: [usize; 2]| {
                    Some(
                        order
                            .into_iter()
                            .map(|index| Some(suites[index].into()))
                            .collect(),
                    )
                };
                assert_eq!(
                    client.set_options(-1, None, names([0, 1]), None),
                    jca::ENGINE_OK
                );
                assert_eq!(
                    server.set_options(-1, None, names([1, 0]), None),
                    jca::ENGINE_OK
                );
                assert_eq!(client.begin(), jca::ENGINE_OK);
                assert_eq!(server.begin(), jca::ENGINE_OK);
                assert_eq!(handshake(&mut client, &mut server), jca::ENGINE_OK);
                assert_eq!(
                    server.session(),
                    (protocol, suites[usize::from(prefer_local)])
                );
            }
        }
    }

    #[test]
    fn applies_cipher_suites_and_server_alpn_order_to_tls12_and_tls13() {
        let (client_context, server_context) = tls::test_contexts();
        let enabled = jca::TLS_1_2 | jca::TLS_1_3;
        for (cipher, protocol) in [
            ("TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256", "TLSv1.2"),
            ("TLS_AES_128_GCM_SHA256", "TLSv1.3"),
        ] {
            let mut client = Engine::new(client_context.clone(), enabled, Some("test.unjw".into()));
            let mut server = Engine::new(server_context.clone(), enabled, None);
            assert_eq!(client.control(jca::ENGINE_SET_CLIENT), jca::ENGINE_OK);
            assert_eq!(server.control(jca::ENGINE_SET_SERVER), jca::ENGINE_OK);
            assert_eq!(
                client.set_options(jca::TLS_1_2, None, Some(vec![Some("ALL".into())]), None),
                jca::TLS_STATE_ERROR
            );
            assert_eq!(client.settings.protocols, enabled);
            assert_eq!(
                client.set_options(
                    -1,
                    Some(Some("HTTPS")),
                    Some(vec![Some(cipher.into())]),
                    Some(vec!["h2".into(), "proto-é".into()])
                ),
                jca::ENGINE_OK
            );
            assert_eq!(
                server.set_options(-1, None, None, Some(vec!["proto-é".into(), "h2".into()])),
                jca::ENGINE_OK
            );
            assert_eq!(client.application_protocol(false), None);
            assert_eq!(server.application_protocol(true), None);
            assert_eq!(client.begin(), jca::ENGINE_OK);
            assert_eq!(server.begin(), jca::ENGINE_OK);
            assert_eq!(handshake(&mut client, &mut server), jca::ENGINE_OK);
            for engine in [&client, &server] {
                assert_eq!(engine.session(), (protocol, cipher));
                assert_eq!(engine.application_protocol(false), Some(&b"proto-\xe9"[..]));
                assert_eq!(engine.application_protocol(true), None);
            }
        }

        let mut client = Engine::new(client_context, enabled, None);
        let mut server = Engine::new(server_context, enabled, None);
        client.control(jca::ENGINE_SET_CLIENT);
        server.control(jca::ENGINE_SET_SERVER);
        client.settings.application_protocols = tls::ApplicationProtocols::new(vec!["h2".into()]);
        server.settings.application_protocols =
            tls::ApplicationProtocols::new(vec!["http/1.1".into()]);
        assert_eq!(client.begin(), jca::ENGINE_OK);
        assert_eq!(server.begin(), jca::ENGINE_OK);
        assert_eq!(
            handshake(&mut client, &mut server),
            jca::TLS_HANDSHAKE_FAILURE
        );
        assert_eq!(server.handshake_status(), jca::NEED_WRAP);
        let mut alert = [0; PACKET];
        let flushed = server.transfer(true, b"", &mut alert);
        assert_eq!(flushed.status, jca::CLOSED);
        assert!(flushed.produced > 0);
        assert_eq!(
            client
                .transfer(false, &alert[..flushed.produced], &mut [])
                .status,
            jca::TLS_HANDSHAKE_FAILURE
        );
    }

    fn handshake(client: &mut Engine, server: &mut Engine) -> i32 {
        drive_handshake(client, server, |_| {})
    }

    fn drive_handshake(
        client: &mut Engine,
        server: &mut Engine,
        mut work: impl FnMut(&mut Engine),
    ) -> i32 {
        let mut client_records = Vec::new();
        let mut server_records = Vec::new();
        for _ in 0..40 {
            for result in [
                step(client, &mut server_records, &mut client_records),
                step(server, &mut client_records, &mut server_records),
            ] {
                if result < 0 {
                    return result;
                }
            }
            work(client);
            work(server);
            if !client.handshaking && !server.handshaking {
                return jca::ENGINE_OK;
            }
        }
        panic!("TLS handshake did not finish");
    }

    #[test]
    fn pauses_both_sides_for_java_key_selection_during_mutual_tls() {
        let (_, credential) = tls::test_contexts();
        let certificate = credential.certificate().unwrap().to_owned();
        let identity = tls::Identity {
            key: credential.private_key().unwrap().to_owned(),
            certificates: vec![certificate.clone()],
        };
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let sessions = tls::SessionContexts::default();
            let context = tls::context_with_java_keys(
                protocol,
                Some(std::slice::from_ref(&certificate)),
                &sessions,
            )
            .unwrap();
            let mut client = Engine::new(context.clone(), protocol, Some("test.unjw".into()));
            let mut server = Engine::new(context, protocol, None);
            client.control(jca::ENGINE_SET_CLIENT);
            server.control(jca::ENGINE_SET_SERVER);
            server.control(jca::ENGINE_SET_CLIENT_AUTH + jca::CLIENT_AUTH_NEED);
            assert_eq!(client.begin(), jca::ENGINE_OK);
            assert_eq!(server.begin(), jca::ENGINE_OK);
            let mut callbacks = [0; 2];
            let mut observed: [Option<Arc<tls::Session>>; 2] = [None, None];
            assert!(client.observe_session(true).unwrap().is_none());
            assert!(server.observe_session(true).unwrap().is_none());
            let result = drive_handshake(&mut client, &mut server, |engine| {
                if engine.handshake_status() != jca::NEED_TASK {
                    return;
                }
                let (stage, view) = engine.observe_session(true).unwrap().unwrap();
                assert_eq!(stage, jca::SESSION_PENDING);
                assert!(view.is_valid());
                assert_eq!(view.id().len(), 32);
                let ssl = engine.stream.as_ref().unwrap().ssl();
                let (task, request) = tls::identity::claim(ssl).unwrap();
                assert!(request.types.contains(&"RSA"));
                let side = usize::from(ssl.is_server());
                callbacks[side] += 1;
                assert_eq!(view.chain(true).is_empty(), ssl.is_server());
                assert!(view.chain(false).is_empty());
                observed[side] = Some(view);
                assert_eq!(request.issuers.is_empty(), ssl.is_server());
                assert!(tls::identity::claim(ssl).is_none());
                assert!(!task.select(identity.clone(), Some("EC")));
                assert!(task.select(identity.clone(), Some("RSA")));
                assert_eq!(engine.handshake_status(), jca::NEED_WRAP);
            });
            assert_eq!(result, jca::ENGINE_OK);
            assert_eq!(callbacks, [1, 1]);
            for (engine, view) in [(&mut client, &observed[0]), (&mut server, &observed[1])] {
                assert!(engine.observe_session(true).unwrap().is_none());
                let (stage, established) = engine.observe_session(false).unwrap().unwrap();
                assert_eq!(stage, jca::SESSION_ESTABLISHED);
                let observed = view.as_ref().unwrap();
                assert_eq!(established.id(), observed.id());
                assert_eq!(established.created_ms, observed.created_ms);
                assert!(!established.chain(false).is_empty());
            }
            assert_eq!(
                client.session.chain(true),
                std::slice::from_ref(&certificate)
            );
            assert_eq!(
                server.session.chain(true),
                std::slice::from_ref(&certificate)
            );
        }
    }

    #[test]
    fn resumes_client_verification_only_after_the_java_trust_verdict() {
        let (_, servers) = tls::test_contexts();
        let leaf = servers.certificate().unwrap();
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            for (host, verdict, accepted) in [
                ("test.unjw", verification::Verdict::Accept, true),
                ("test.unjw", verification::Verdict::Reject, false),
                ("other.unjw", verification::Verdict::Accept, false),
                ("other.unjw", verification::Verdict::AcceptVerified, true),
            ] {
                let sessions = tls::SessionContexts::default();
                let context = tls::context_with_java_trust(
                    protocol,
                    Some(&[]),
                    &sessions,
                    verification::Roles::Client,
                )
                .unwrap();
                let mut client = Engine::new(context, protocol, Some(host.into()));
                assert_eq!(client.configure(-1, Some(Some("HTTPS"))), jca::ENGINE_OK);
                let mut server = Engine::new(servers.clone(), protocol, None);
                client.control(jca::ENGINE_SET_CLIENT);
                server.control(jca::ENGINE_SET_SERVER);
                assert_eq!(client.begin(), jca::ENGINE_OK);
                assert_eq!(server.begin(), jca::ENGINE_OK);
                let mut callbacks = 0;
                let result = drive_handshake(&mut client, &mut server, |engine| {
                    if engine.handshake_status() != jca::NEED_TASK {
                        return;
                    }
                    let (stage, session) = engine.observe_session(true).unwrap().unwrap();
                    assert_eq!(stage, jca::SESSION_PENDING);
                    assert!(!engine.session_ready());
                    let ssl = engine.stream.as_ref().unwrap().ssl();
                    assert!(!ssl.is_server());
                    let (
                        task,
                        verification::Request::Peer {
                            chain,
                            authentication,
                        },
                    ) = tls::verification::claim(ssl).unwrap()
                    else {
                        panic!("server certificate chain");
                    };
                    assert!(&*chain[0] == leaf);
                    assert!(!authentication.is_empty());
                    assert!(!session.cipher.is_empty());
                    assert!(tls::verification::claim(ssl).is_none());
                    callbacks += 1;
                    task.complete(verdict);
                    assert_eq!(engine.handshake_status(), jca::NEED_WRAP);
                });
                assert_eq!(callbacks, 1);
                assert_eq!(client.session_ready(), accepted);
                assert!(!tls::verification::ready(
                    client.stream.as_ref().unwrap().ssl()
                ));
                let expected = if accepted {
                    jca::ENGINE_OK
                } else {
                    jca::TLS_HANDSHAKE_FAILURE
                };
                assert_eq!(result, expected);
            }
        }
    }

    #[test]
    fn verifies_client_certificates_with_the_java_trust_manager() {
        let (_, credential) = tls::test_contexts();
        let certificate = credential.certificate().unwrap().to_owned();
        let identity = tls::Identity {
            key: credential.private_key().unwrap().to_owned(),
            certificates: vec![certificate.clone()],
        };
        for protocol in [jca::TLS_1_2, jca::TLS_1_3] {
            let sessions = tls::SessionContexts::default();
            let context = tls::context_with_java_trust(
                protocol,
                Some(std::slice::from_ref(&identity)),
                &sessions,
                verification::Roles::Both,
            )
            .unwrap();
            for (auth, has_certificate, accepted, expected_callbacks, status) in [
                (jca::CLIENT_AUTH_NEED, true, true, 1, jca::ENGINE_OK),
                (
                    jca::CLIENT_AUTH_WANT,
                    true,
                    false,
                    1,
                    jca::TLS_HANDSHAKE_FAILURE,
                ),
                (jca::CLIENT_AUTH_WANT, false, false, 0, jca::ENGINE_OK),
                (
                    jca::CLIENT_AUTH_NEED,
                    false,
                    false,
                    0,
                    jca::TLS_HANDSHAKE_FAILURE,
                ),
                (jca::CLIENT_AUTH_NONE, true, false, 0, jca::ENGINE_OK),
            ] {
                let identities = if has_certificate {
                    std::slice::from_ref(&identity)
                } else {
                    &[]
                };
                let client = tls::context_with_managers(
                    protocol,
                    Some(std::slice::from_ref(&certificate)),
                    identities,
                )
                .unwrap();
                let mut client = Engine::new(client, protocol, Some("test.unjw".into()));
                let mut server = Engine::new(context.clone(), protocol, Some("client.unjw".into()));
                client.control(jca::ENGINE_SET_CLIENT);
                server.control(jca::ENGINE_SET_SERVER);
                server.control(jca::ENGINE_SET_CLIENT_AUTH + auth);
                for engine in [&mut client, &mut server] {
                    engine.settings.application_protocols =
                        tls::ApplicationProtocols::new(vec!["h2".into()]);
                    assert_eq!(engine.begin(), jca::ENGINE_OK);
                }
                let mut callbacks = 0;
                let mut issuer_requests = 0;
                let mut observed = None;
                let result = drive_handshake(&mut client, &mut server, |engine| {
                    if engine.handshake_status() == jca::NEED_TASK {
                        assert_eq!(engine.client, Some(false));
                        assert!(!engine.session_ready());
                        let (task, request) = engine.claim_verification().unwrap();
                        let verification::Request::Peer {
                            chain,
                            authentication,
                        } = request
                        else {
                            issuer_requests += 1;
                            task.submit_authorities(Some(vec![certificate.clone()]));
                            assert_eq!(engine.handshake_status(), jca::NEED_WRAP);
                            return;
                        };
                        assert_eq!(authentication, "RSA");
                        assert_eq!(chain, [certificate.clone()]);
                        assert!(engine.claim_verification().is_none());
                        assert_eq!(engine.application_protocol(true), Some(&b"h2"[..]));
                        let (phase, session) = engine.observe_session(true).unwrap().unwrap();
                        assert_eq!(phase, jca::SESSION_PENDING);
                        assert_eq!(session.host.as_deref(), Some("client.unjw"));
                        assert!(!session.cipher.is_empty());
                        observed = Some(session);
                        callbacks += 1;
                        task.decide(accepted);
                        assert_eq!(engine.handshake_status(), jca::NEED_WRAP);
                    }
                });
                assert_eq!(result, status);
                assert_eq!(callbacks, expected_callbacks);
                assert_eq!(issuer_requests, i32::from(auth != jca::CLIENT_AUTH_NONE));
                if let Some(session) = observed {
                    if accepted {
                        assert_eq!(server.session.id(), session.id());
                        assert_eq!(
                            server.session.chain(true),
                            std::slice::from_ref(&certificate)
                        );
                    } else {
                        assert!(!session.is_valid());
                        assert!(!server.session_ready());
                    }
                }
            }
        }
    }

    #[test]
    fn closes_the_engine_while_client_certificate_verification_is_pending() {
        let (_, credential) = tls::test_contexts();
        let certificate = credential.certificate().unwrap().to_owned();
        let identities = [tls::Identity {
            key: credential.private_key().unwrap().to_owned(),
            certificates: vec![certificate.clone()],
        }];
        let protocol = jca::TLS_1_3;
        let sessions = tls::SessionContexts::default();
        let client =
            tls::context_with_managers(protocol, Some(&[certificate]), &identities).unwrap();
        let server = tls::context_with_java_trust(
            protocol,
            Some(&identities),
            &sessions,
            verification::Roles::Both,
        )
        .unwrap();
        let mut client = Engine::new(client, protocol, Some("test.unjw".into()));
        let mut server = Engine::new(server, protocol, None);
        client.control(jca::ENGINE_SET_CLIENT);
        server.control(jca::ENGINE_SET_SERVER);
        server.control(jca::ENGINE_SET_CLIENT_AUTH + jca::CLIENT_AUTH_NEED);
        assert_eq!(client.begin(), jca::ENGINE_OK);
        assert_eq!(server.begin(), jca::ENGINE_OK);
        let mut from_client = Vec::new();
        let mut from_server = Vec::new();
        let task = (0..40)
            .find_map(|_| {
                assert!(step(&mut client, &mut from_server, &mut from_client) >= 0);
                assert!(step(&mut server, &mut from_client, &mut from_server) >= 0);
                let (task, request) = server.claim_verification()?;
                match request {
                    verification::Request::Issuers => {
                        task.submit_authorities(Some(Vec::new()));
                        None
                    }
                    verification::Request::Peer { .. } => Some(task),
                }
            })
            .unwrap();
        let (_, session) = server.observe_session(true).unwrap().unwrap();
        assert!(session.is_valid());
        assert_eq!(server.control(jca::ENGINE_CLOSE_OUTBOUND), jca::ENGINE_OK);
        task.decide(true);
        assert_eq!(server.handshake_status(), jca::NOT_HANDSHAKING);
        assert_eq!(server.transfer(true, b"", &mut []).status, jca::CLOSED);
        assert!(!session.is_valid());
        assert!(!server.session_ready());
    }

    #[test]
    fn tls_engine_enforces_required_client_authentication() {
        let (_, credential) = tls::test_contexts();
        let certificate = credential.certificate().unwrap().to_owned();
        let roots = [certificate.clone()];
        let identities = [tls::Identity {
            key: credential.private_key().unwrap().to_owned(),
            certificates: vec![certificate.clone()],
        }];
        let protocol = jca::TLS_1_2;
        let server = tls::context_with_managers(protocol, Some(&roots), &identities).unwrap();
        for (mode, supply_identity, status) in [
            (jca::CLIENT_AUTH_NEED, true, jca::ENGINE_OK),
            (jca::CLIENT_AUTH_NONE, true, jca::ENGINE_OK),
            (jca::CLIENT_AUTH_WANT, false, jca::ENGINE_OK),
            (jca::CLIENT_AUTH_NEED, false, jca::TLS_HANDSHAKE_FAILURE),
        ] {
            let supplied = if supply_identity {
                identities.as_slice()
            } else {
                &[]
            };
            let context = tls::context_with_managers(protocol, Some(&roots), supplied).unwrap();
            let mut client = Engine::new(context, protocol, Some("test.unjw".into()));
            let mut server = Engine::new(server.clone(), protocol, None);
            client.control(jca::ENGINE_SET_CLIENT);
            server.control(jca::ENGINE_SET_SERVER);
            server.control(jca::ENGINE_SET_CLIENT_AUTH + mode);
            assert_eq!(client.begin(), jca::ENGINE_OK);
            assert_eq!(server.begin(), jca::ENGINE_OK);
            assert_eq!(handshake(&mut client, &mut server), status);
            if status == jca::ENGINE_OK {
                let server = &server.session;
                let client = &client.session;
                let asserted = if mode == jca::CLIENT_AUTH_NEED && supply_identity {
                    roots.as_slice()
                } else {
                    &[]
                };
                assert_eq!(server.chain(true), asserted);
                assert_eq!(client.chain(false), asserted);
                assert_eq!(server.chain(false), &roots);
                assert_eq!(client.chain(true), &roots);
            }
        }
    }

    fn exchange(client: SslContext, server: SslContext, protocol: i32, name: &str) {
        let (mut client_engine, mut server_engine) =
            pair(client.clone(), server.clone(), protocol, "test.unjw");
        let mut client_records = Vec::new();
        let mut server_records = Vec::new();
        let mut plaintext = [0; APPLICATION];
        let overflow = client_engine.transfer(true, b"", &mut [0; 1]);
        assert_eq!(overflow.status, jca::OVERFLOW);
        assert_eq!(overflow.handshake, jca::NEED_WRAP);

        for _ in 0..40 {
            assert!(step(&mut client_engine, &mut server_records, &mut client_records) >= 0);
            assert!(step(&mut server_engine, &mut client_records, &mut server_records) >= 0);
            if !client_engine.handshaking
                && !server_engine.handshaking
                && client_records.is_empty()
                && server_records.is_empty()
            {
                break;
            }
        }
        assert!(!client_engine.handshaking && !server_engine.handshaking);
        assert_eq!(client_engine.session().0, name);
        assert_eq!(server_engine.session().0, name);

        let mut encrypted = [0; PACKET];
        let message = b"application data";
        assert_eq!(
            client_engine
                .transfer(true, message, &mut encrypted[..8])
                .status,
            jca::OVERFLOW
        );
        let wrapped = client_engine.transfer(true, message, &mut encrypted);
        assert_eq!(wrapped.consumed, message.len());
        assert!(
            !encrypted[..wrapped.produced]
                .windows(message.len())
                .any(|w| w == message)
        );
        let fragment =
            server_engine.transfer(false, &encrypted[..wrapped.produced - 1], &mut plaintext);
        assert_eq!(fragment.status, jca::UNDERFLOW);
        assert_eq!(fragment.consumed, 0);
        let overflow = server_engine.transfer(false, &encrypted[..wrapped.produced], &mut [0; 1]);
        assert_eq!(overflow.status, jca::OVERFLOW);
        assert_eq!(overflow.consumed, wrapped.produced);
        assert_eq!(overflow.produced, 0);
        let received = server_engine.transfer(false, b"", &mut plaintext);
        assert_eq!(&plaintext[..received.produced], message);

        assert_eq!(
            client_engine.control(jca::ENGINE_CLOSE_OUTBOUND),
            jca::ENGINE_OK
        );
        let closed = client_engine.transfer(true, b"", &mut encrypted);
        assert_eq!(closed.status, jca::CLOSED);
        assert!(closed.produced > 0);
        assert_eq!(
            server_engine
                .transfer(false, &encrypted[..closed.produced], &mut plaintext)
                .status,
            jca::CLOSED
        );
        assert_eq!(server_engine.control(jca::ENGINE_INBOUND_DONE), 1);

        let (mut client, mut server) = pair(client, server, protocol, "wrong.unjw");
        let failure = (0..20).find_map(|_| {
            let status = step(&mut client, &mut server_records, &mut client_records);
            if status < 0 {
                return Some(status);
            }
            assert!(step(&mut server, &mut client_records, &mut server_records) >= 0);
            None
        });
        assert_eq!(failure, Some(jca::TLS_HANDSHAKE_FAILURE));
    }

    fn pair(
        client: SslContext,
        server: SslContext,
        protocol: i32,
        hostname: &str,
    ) -> (Engine, Engine) {
        let mut client = Engine::new(client, protocol, Some(hostname.into()));
        let mut server = Engine::new(server, protocol, None);
        assert_eq!(client.configure(-1, Some(Some("HTTPS"))), jca::ENGINE_OK);
        assert_eq!(client.control(jca::ENGINE_SET_CLIENT), jca::ENGINE_OK);
        assert_eq!(server.control(jca::ENGINE_SET_SERVER), jca::ENGINE_OK);
        assert_eq!(client.begin(), jca::ENGINE_OK);
        assert_eq!(server.begin(), jca::ENGINE_OK);
        (client, server)
    }

    fn step(engine: &mut Engine, inbound: &mut Vec<u8>, outbound: &mut Vec<u8>) -> i32 {
        if engine.handshake_status() == jca::NEED_WRAP {
            let mut buffer = [0; PACKET];
            let result = engine.transfer(true, b"", &mut buffer);
            outbound.extend_from_slice(&buffer[..result.produced]);
            result.status
        } else if !inbound.is_empty() {
            let mut buffer = [0; APPLICATION];
            let result = engine.transfer(false, inbound, &mut buffer);
            inbound.drain(..result.consumed);
            result.status
        } else {
            jca::ENGINE_OK
        }
    }
}
