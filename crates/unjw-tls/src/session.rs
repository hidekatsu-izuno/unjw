use std::{
    collections::{HashMap, VecDeque},
    ptr,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use unjw_host_wasmtime::MutexExt;

use super::{
    exporter::{ExportError, ExportRequest, Exporter},
    metadata::{ServerName, SessionMetadata},
    resumption::{self, Key, TICKET_LIMIT},
};
use foreign_types::ForeignTypeRef;
use hashlink::LinkedHashMap;
use openssl::{
    error::ErrorStack,
    ssl::{SslContextBuilder, SslRef, SslSession, SslVersion},
    stack::StackRef,
    x509::X509,
};
use openssl_sys as ffi;

const DEFAULT_SIZE: i32 = 20_480;
const DEFAULT_TIMEOUT: i32 = 86_400;

#[derive(Clone, Default)]
pub struct SessionContexts {
    client: Arc<SessionContext>,
    server: Arc<SessionContext>,
}

impl SessionContexts {
    pub(super) fn install(&self, context: &mut SslContextBuilder) -> std::io::Result<()> {
        resumption::install(context, self)
    }

    pub fn get(&self, server: bool) -> &Arc<SessionContext> {
        if server { &self.server } else { &self.client }
    }
}

pub struct SessionContext {
    cache: Mutex<Cache>,
}

struct Cache {
    sessions: LinkedHashMap<Vec<u8>, Entry>,
    clients: HashMap<Arc<Key>, Vec<u8>>,
    servers: HashMap<Vec<u8>, Vec<u8>>,
    size: i32,
    timeout: i32,
}

struct Entry {
    session: Arc<Session>,
    key: Option<Arc<Key>>,
    tickets: VecDeque<SslSession>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.session.indexed.store(false, Ordering::Relaxed);
        self.session
            .origin()
            .cache_entries
            .fetch_sub(1, Ordering::Relaxed);
    }
}

impl Default for SessionContext {
    fn default() -> Self {
        Self {
            cache: Mutex::new(Cache {
                sessions: LinkedHashMap::new(),
                clients: HashMap::new(),
                servers: HashMap::new(),
                size: DEFAULT_SIZE,
                timeout: DEFAULT_TIMEOUT,
            }),
        }
    }
}

impl SessionContext {
    pub fn size(&self) -> i32 {
        self.cache.lock_unpoisoned().size
    }

    pub fn set_size(&self, size: i32) {
        let mut cache = self.cache.lock_unpoisoned();
        cache.size = size;
        cache.prune();
        cache.trim();
    }

    pub fn timeout(&self) -> i32 {
        self.cache.lock_unpoisoned().timeout
    }

    pub fn set_timeout(&self, timeout: i32) {
        let mut cache = self.cache.lock_unpoisoned();
        cache.prune();
        cache.timeout = timeout;
        cache.prune();
    }

    pub fn lookup(&self, id: &[u8]) -> Option<Arc<Session>> {
        let mut cache = self.cache.lock_unpoisoned();
        let timeout = cache.timeout;
        let session = Arc::clone(&cache.sessions.to_back(id)?.session);
        if session.invalid_or_expired(timeout, Instant::now()) {
            cache.remove(id);
            return None;
        }
        Some(session)
    }

    pub fn ids(&self) -> Vec<Vec<u8>> {
        let mut cache = self.cache.lock_unpoisoned();
        cache.prune();
        cache.sessions.keys().cloned().collect()
    }

    pub(super) fn insert_with_policy(&self, session: &Arc<Session>, key: Option<Arc<Key>>) {
        let mut cache = self.cache.lock_unpoisoned();
        cache.remove(&session.id);
        session
            .origin()
            .cache_entries
            .fetch_add(1, Ordering::Relaxed);
        session.indexed.store(true, Ordering::Relaxed);
        cache.sessions.insert(
            session.id.clone(),
            Entry {
                session: Arc::clone(session),
                key,
                tickets: VecDeque::new(),
            },
        );
        cache.trim();
    }

    pub(super) fn refresh(&self, session: &Arc<Session>, key: Option<&Arc<Key>>) {
        let mut cache = self.cache.lock_unpoisoned();
        let timeout = cache.timeout;
        let Some(entry) = cache.sessions.get_mut(session.id()) else {
            return;
        };
        if entry.key.as_ref() != key
            || !ptr::eq(entry.session.origin(), session.origin())
            || session.invalid_or_expired(timeout, Instant::now())
        {
            return;
        }
        // Retain tickets and their indexes while lookup starts returning the newest handshake.
        entry.session.indexed.store(false, Ordering::Relaxed);
        session.indexed.store(true, Ordering::Relaxed);
        entry.session = Arc::clone(session);
    }

    fn remove(&self, session: &Session) {
        let mut cache = self.cache.lock_unpoisoned();
        if cache
            .sessions
            .get(&session.id)
            .is_some_and(|current| ptr::eq(current.session.origin(), session.origin()))
        {
            cache.remove(&session.id);
        }
    }

    pub(super) fn save(&self, session: &Arc<Session>, key: &Arc<Key>, ticket: SslSession) {
        let mut cache = self.cache.lock_unpoisoned();
        let timeout = cache.timeout;
        let Some(entry) = cache.sessions.get_mut(session.id()) else {
            return;
        };
        if !ptr::eq(entry.session.origin(), session.origin())
            || entry.key.as_ref() != Some(key)
            || session.invalid_or_expired(timeout, Instant::now())
        {
            return;
        }
        if key.is_server() && ticket.id().is_empty() {
            return;
        }
        let evicted = if entry.tickets.len() == TICKET_LIMIT {
            entry.tickets.pop_front()
        } else {
            None
        };
        let ticket_id = key.is_server().then(|| ticket.id().to_vec());
        entry.tickets.push_back(ticket);
        if let Some(ticket_id) = ticket_id {
            if let Some(evicted) = evicted {
                cache.servers.remove(evicted.id());
            }
            cache.servers.insert(ticket_id, session.id.clone());
        } else {
            cache.clients.insert(Arc::clone(key), session.id.clone());
        }
    }

    pub(super) fn offer(&self, key: &Arc<Key>) -> Option<(Arc<Session>, SslSession)> {
        let mut cache = self.cache.lock().ok()?;
        let id = cache.clients.get(key)?.clone();
        let entry = cache.active(&id, key)?;
        while let Some(ticket) = entry.tickets.back() {
            if !resumption::is_resumable(ticket) {
                entry.tickets.pop_back();
                continue;
            }
            // Consume TLS 1.3 tickets after one offer.
            let ticket = if ticket.protocol_version() == SslVersion::TLS1_3 {
                entry.tickets.pop_back()?
            } else {
                ticket.clone()
            };
            return Some((Arc::clone(&entry.session), ticket));
        }
        None
    }

    pub(super) fn accept(
        &self,
        key: &Arc<Key>,
        ticket_id: &[u8],
    ) -> Option<(Arc<Session>, SslSession)> {
        let mut cache = self.cache.lock().ok()?;
        let id = cache.servers.get(ticket_id)?.clone();
        let entry = cache.active(&id, key)?;
        let ticket = entry
            .tickets
            .iter()
            .find(|ticket| ticket.id() == ticket_id && resumption::is_resumable(ticket))?
            .clone();
        Some((Arc::clone(&entry.session), ticket))
    }
}

impl Cache {
    fn prune(&mut self) {
        let now = Instant::now();
        let timeout = self.timeout;
        let expired = self
            .sessions
            .iter()
            .filter(|(_, entry)| entry.session.invalid_or_expired(timeout, now))
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in expired {
            self.remove(&id);
        }
    }

    fn trim(&mut self) {
        while self.size > 0 && self.sessions.len() > self.size as usize {
            if let Some((id, entry)) = self.sessions.pop_front() {
                self.unindex(&id, entry);
            }
        }
    }

    fn active(&mut self, id: &[u8], key: &Arc<Key>) -> Option<&mut Entry> {
        let entry = self.sessions.get(id)?;
        if entry
            .session
            .invalid_or_expired(self.timeout, Instant::now())
        {
            self.remove(id);
            return None;
        }
        if entry.key.as_ref() != Some(key) {
            return None;
        }
        self.sessions.to_back(id)
    }

    fn remove(&mut self, id: &[u8]) {
        if let Some(entry) = self.sessions.remove(id) {
            self.unindex(id, entry);
        }
    }

    fn unindex(&mut self, id: &[u8], entry: Entry) {
        if let Some(key) = &entry.key {
            if key.is_server() {
                for ticket in &entry.tickets {
                    if self
                        .servers
                        .get(ticket.id())
                        .is_some_and(|owner| owner == id)
                    {
                        self.servers.remove(ticket.id());
                    }
                }
            } else if self.clients.get(key).is_some_and(|owner| owner == id) {
                self.clients.remove(key);
            }
        }
    }
}

pub struct Session {
    id: Vec<u8>,
    pub created_ms: i64,
    last_access_ms: AtomicI64,
    created: Instant,
    initial_timeout: i32,
    valid: AtomicBool,
    indexed: AtomicBool,
    cache_entries: AtomicUsize,
    predecessor: Option<Arc<Session>>,
    context: Weak<SessionContext>,
    pub protocol: &'static str,
    pub cipher: &'static str,
    pub host: Option<String>,
    pub port: i32,
    pub application: Vec<u8>,
    certificates: Arc<SessionCertificates>,
    metadata: Arc<SessionMetadata>,
    exporter: Result<Exporter, ExportError>,
}

impl Session {
    pub fn capture(ssl: &SslRef, host: Option<String>, port: i32) -> std::io::Result<Arc<Self>> {
        Self::complete(ssl, host, port, None)
    }

    pub fn complete(
        ssl: &SslRef,
        host: Option<String>,
        port: i32,
        handshake: Option<&Self>,
    ) -> std::io::Result<Arc<Self>> {
        let now = unjw_host_wasmtime::current_time_millis();
        super::algorithms::verify_dhe(ssl)?;
        let (protocol, cipher) = super::session_names(ssl);
        let application = ssl.selected_alpn_protocol().unwrap_or_default();
        let resumed = resumption::resumed(ssl);
        if resumed.is_none() && resumption::required(ssl) {
            return Err(ErrorStack::get().into());
        }
        if let Some(session) = &resumed {
            session
                .origin()
                .last_access_ms
                .fetch_max(now, Ordering::Relaxed);
        }
        let continuing = resumed.as_ref().filter(|session| {
            session.protocol == protocol
                && session.cipher == cipher
                && session.application == application
        });
        let id = match continuing
            .map(|session| session.id())
            .or_else(|| handshake.map(Self::id))
            .or_else(|| {
                ssl.session()
                    .map(|session| session.id())
                    .filter(|id| !id.is_empty())
            }) {
            Some(id) => id.to_vec(),
            None => session_id()?,
        };
        let context = resumption::context(ssl);
        // A peer can select a different ALPN or compatible TLS 1.3 cipher on
        // resumption. Preserve verification and lifetime without stale negotiation metadata.
        let predecessor = resumed
            .as_ref()
            .map(|session| Arc::clone(session.predecessor.as_ref().unwrap_or(session)));
        let (metadata, exporter) = SessionMetadata::capture(ssl);
        let session = Arc::new(Self {
            id,
            created_ms: predecessor
                .as_ref()
                .map(Arc::as_ref)
                .or(handshake)
                .map_or(now, |session| session.created_ms),
            last_access_ms: AtomicI64::new(now),
            created: handshake.map_or_else(Instant::now, |session| session.created),
            initial_timeout: context.map_or(0, |context| context.timeout()),
            valid: AtomicBool::new(true),
            indexed: AtomicBool::new(false),
            cache_entries: AtomicUsize::new(0),
            predecessor,
            context: context.map_or_else(Weak::new, Arc::downgrade),
            protocol,
            cipher,
            host,
            port,
            application: application.to_vec(),
            certificates: resumed.as_ref().map_or_else(
                || Arc::new(SessionCertificates::from_ssl(ssl)),
                |session| Arc::clone(&session.certificates),
            ),
            metadata: continuing.map_or_else(
                || Arc::new(metadata),
                |session| Arc::clone(&session.metadata),
            ),
            exporter,
        });
        if handshake.is_none_or(Self::is_valid) {
            resumption::publish(ssl, &session, continuing.is_none());
        } else {
            session.invalidate();
        }
        Ok(session)
    }

    pub fn observe(
        ssl: &SslRef,
        host: Option<&str>,
        port: i32,
        previous: Option<&Arc<Self>>,
    ) -> std::io::Result<Option<Arc<Self>>> {
        let Some(pending) = super::metadata::pending(ssl) else {
            return Ok(previous.cloned());
        };
        let certificates = SessionCertificates::from_ssl(ssl);
        if let Some(previous) = previous
            && previous.protocol == pending.protocol
            && previous.cipher == pending.cipher
            && previous.metadata.as_ref() == &pending.metadata
            && previous.certificates.as_ref() == &certificates
        {
            return Ok(Some(Arc::clone(previous)));
        }
        let now = unjw_host_wasmtime::current_time_millis();
        let context = if !ssl.is_server()
            && pending.protocol == "TLSv1.3"
            && !certificates.chain(true)?.is_empty()
        {
            resumption::context(ssl).map_or_else(Weak::new, Arc::downgrade)
        } else {
            Weak::new()
        };
        let id = match previous {
            Some(previous) => previous.id.clone(),
            None => session_id()?,
        };
        Ok(Some(Arc::new(Self {
            id,
            created_ms: previous.map_or(now, |session| session.created_ms),
            last_access_ms: AtomicI64::new(
                previous.map_or(now, |session| session.last_access_ms()),
            ),
            created: previous.map_or_else(Instant::now, |session| session.created),
            initial_timeout: 0,
            valid: AtomicBool::new(previous.is_none_or(|session| session.is_valid())),
            indexed: AtomicBool::new(false),
            cache_entries: AtomicUsize::new(0),
            predecessor: None,
            context,
            protocol: pending.protocol,
            cipher: pending.cipher,
            host: host.map(str::to_owned),
            port,
            application: Vec::new(),
            certificates: Arc::new(certificates),
            metadata: Arc::new(pending.metadata),
            exporter: Err(ExportError::Unsupported),
        })))
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub fn from_native_records(
        engine: &unjw_net::records::Engine,
        host: String,
        port: i32,
        rules: &super::policy::Rules,
    ) -> std::io::Result<Arc<Self>> {
        let (protocol, cipher) = engine.negotiated()?;
        if !rules.native_permitted(protocol, cipher, engine.key_exchange()) {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        let mut chain = engine.chain()?;
        // The evaluated chain ends at the trust anchor.
        if chain.len() > 1 {
            chain.pop();
        }
        Self::native_session(
            host,
            port,
            rules,
            chain,
            engine.platform_trust(),
            protocol,
            cipher,
            engine.alpn()?,
            {
                #[cfg(windows)]
                {
                    engine.session_id().ok()
                }
                #[cfg(target_os = "macos")]
                {
                    None
                }
            },
        )
    }

    #[cfg(target_os = "macos")]
    pub fn from_network(
        connection: &unjw_net::tls::Client,
        host: String,
        port: i32,
        rules: &super::policy::Rules,
    ) -> std::io::Result<Arc<Self>> {
        let (protocol, id) = connection.negotiated_cipher()?;
        let cipher = unjw_net::records::suite_name(id)?;
        if !rules.native_permitted(protocol, cipher, None) {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        // Network.framework exposes the peer's chain, not the local anchor.
        Self::native_session(
            host,
            port,
            rules,
            connection.peer_chain()?,
            connection.platform_trust(),
            protocol,
            cipher,
            connection.alpn()?,
            None,
        )
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn native_session(
        host: String,
        port: i32,
        rules: &super::policy::Rules,
        chain: Vec<Vec<u8>>,
        platform: bool,
        protocol: &'static str,
        cipher: &'static str,
        alpn: Option<Vec<u8>>,
        id: Option<Vec<u8>>,
    ) -> std::io::Result<Arc<Self>> {
        if chain.is_empty() {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let now = unjw_host_wasmtime::current_time_millis();
        if chain
            .iter()
            .any(|der| !rules.certificates.permits_native(der, now, super::certificates::Usage::Server, platform))
        {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        let mut result = Self::empty();
        let session = Arc::get_mut(&mut result).ok_or(std::io::ErrorKind::InvalidData)?;
        session.id = match id.filter(|id| !id.is_empty()) {
            Some(id) => id,
            None => session_id()?,
        };
        session.protocol = protocol;
        session.cipher = cipher;
        if let Some(name) = super::default_server_name(&host) {
            session.metadata = Arc::new(SessionMetadata {
                names: vec![ServerName { kind: 0, wire: name.into_bytes() }],
                ..SessionMetadata::default()
            });
        }
        session.host = Some(host);
        session.port = port;
        session.application = alpn.unwrap_or_default();
        session.certificates = Arc::new(SessionCertificates::Native {
            der: chain.into_iter().map(Arc::<[u8]>::from).collect(),
            objects: Default::default(),
        });
        session.valid.store(true, Ordering::Relaxed);
        Ok(result)
    }

    pub fn empty() -> Arc<Self> {
        let now = unjw_host_wasmtime::current_time_millis();
        Arc::new(Self {
            id: Vec::new(),
            created_ms: now,
            last_access_ms: AtomicI64::new(now),
            created: Instant::now(),
            initial_timeout: 0,
            valid: AtomicBool::new(false),
            indexed: AtomicBool::new(false),
            cache_entries: AtomicUsize::new(0),
            predecessor: None,
            context: Weak::new(),
            protocol: "NONE",
            cipher: "SSL_NULL_WITH_NULL_NULL",
            host: None,
            port: -1,
            application: Vec::new(),
            certificates: Arc::default(),
            metadata: Arc::default(),
            exporter: Err(ExportError::Unsupported),
        })
    }

    pub fn id(&self) -> &[u8] {
        &self.id
    }

    pub fn last_access_ms(&self) -> i64 {
        self.origin().last_access_ms.load(Ordering::Relaxed)
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub fn native_chain(&self, peer: bool) -> Option<&[Arc<[u8]>]> {
        self.certificates.native_chain(peer)
    }

    pub fn try_chain(&self, peer: bool) -> std::io::Result<&[X509]> {
        self.certificates.chain(peer)
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn chain(&self, peer: bool) -> &[X509] {
        self.try_chain(peer).expect("test certificate chain")
    }

    pub fn signature_algorithms(&self, peer: bool) -> &[&'static str] {
        if peer {
            &self.metadata.peer_signatures
        } else {
            &self.metadata.local_signatures
        }
    }

    pub fn requested_names(&self) -> &[ServerName] {
        &self.metadata.names
    }

    pub fn status_responses(&self) -> &[Vec<u8>] {
        &self.metadata.statuses
    }

    pub fn export<'a>(
        &'a self,
        label: &'a [u8],
        context: Option<&'a [u8]>,
        length: usize,
    ) -> Result<ExportRequest<'a>, ExportError> {
        self.exporter
            .as_ref()
            .map_err(|error| *error)?
            .request(label, context, length)
    }

    pub fn context(&self) -> Option<Arc<SessionContext>> {
        self.is_valid().then(|| self.context.upgrade()).flatten()
    }

    pub fn is_valid(&self) -> bool {
        let timeout = self
            .context
            .upgrade()
            .map_or(0, |context| context.timeout());
        !self.invalid_or_expired(timeout, Instant::now())
    }

    pub fn invalidate(&self) {
        self.origin().valid.store(false, Ordering::Relaxed);
        if let Some(context) = self.context.upgrade() {
            context.remove(self);
        }
    }

    fn invalid_or_expired(&self, timeout: i32, now: Instant) -> bool {
        let session = self.origin();
        let timeout = match (session.initial_timeout, timeout) {
            (0, other) | (other, 0) => other,
            (initial, current) => initial.min(current),
        };
        if timeout > 0 && now.duration_since(session.created) >= Duration::from_secs(timeout as u64)
        {
            session.valid.store(false, Ordering::Relaxed);
            true
        } else {
            !session.valid.load(Ordering::Relaxed)
        }
    }

    fn origin(&self) -> &Self {
        self.predecessor.as_deref().unwrap_or(self)
    }

    pub fn binding_origin(self: &Arc<Self>) -> &Arc<Self> {
        self.predecessor.as_ref().unwrap_or(self)
    }

    pub fn retains_bindings(&self) -> bool {
        self.origin().cache_entries.load(Ordering::Relaxed) != 0 && self.is_valid()
    }

    pub fn is_cached(&self) -> bool {
        self.indexed.load(Ordering::Relaxed)
    }
}

fn session_id() -> std::io::Result<Vec<u8>> {
    let mut id = vec![0; 32];
    unjw_crypto::entropy::rand_bytes(&mut id)?;
    Ok(id)
}

#[derive(Default)]
enum SessionCertificates {
    #[default]
    Empty,
    Parsed {
        peer: Vec<X509>,
        local: Vec<X509>,
    },
    #[cfg(any(windows, target_os = "macos"))]
    Native {
        der: Vec<Arc<[u8]>>,
        objects: std::sync::OnceLock<Option<Vec<X509>>>,
    },
}

impl PartialEq for SessionCertificates {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Empty, Self::Empty) => true,
            (Self::Parsed { peer, local }, Self::Parsed { peer: p, local: l }) => {
                peer == p && local == l
            }
            #[cfg(any(windows, target_os = "macos"))]
            (Self::Native { der, .. }, Self::Native { der: d, .. }) => der == d,
            _ => false,
        }
    }
}

impl SessionCertificates {
    pub(super) fn from_ssl(ssl: &SslRef) -> Self {
        let peer = match ssl.peer_certificate() {
            Some(leaf) => prepend_leaf(leaf, ssl.peer_cert_chain(), !ssl.is_server()),
            None => Vec::new(),
        };
        // Client credentials are installed on the individual SSL only when the peer requests one.
        let local = match ssl.certificate() {
            Some(leaf) => prepend_leaf(leaf.to_owned(), local_chain(ssl), false),
            None => Vec::new(),
        };
        Self::Parsed { peer, local }
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn native_chain(&self, peer: bool) -> Option<&[Arc<[u8]>]> {
        match self {
            Self::Native { der, .. } => Some(if peer { der } else { &[] }),
            _ => None,
        }
    }

    fn chain(&self, peer: bool) -> std::io::Result<&[X509]> {
        match self {
            Self::Empty => Ok(&[]),
            Self::Parsed {
                peer: remote,
                local,
            } => Ok(if peer { remote } else { local }),
            #[cfg(any(windows, target_os = "macos"))]
            Self::Native { .. } if !peer => Ok(&[]),
            // OS trust and Java policy were checked before establishing the session.
            // Java metadata uses native_chain. Only legacy X509 callers need this conversion.
            #[cfg(any(windows, target_os = "macos"))]
            Self::Native { der, objects } => objects
                .get_or_init(|| der.iter().map(|bytes| X509::from_der(bytes).ok()).collect())
                .as_deref()
                .ok_or_else(|| std::io::ErrorKind::InvalidData.into()),
        }
    }
}

#[cfg(all(test, any(windows, target_os = "macos")))]
#[test]
fn native_session_certificate_bridge_is_lazy_and_reports_conversion_errors() {
    let certs = SessionCertificates::Native {
        der: vec![Arc::from([0])],
        objects: Default::default(),
    };
    let SessionCertificates::Native { objects, .. } = &certs else {
        unreachable!()
    };
    assert!(certs.native_chain(false).unwrap().is_empty());
    assert_eq!(&*certs.native_chain(true).unwrap()[0], &[0]);
    assert!(certs.chain(false).unwrap().is_empty());
    assert!(objects.get().is_none());
    assert_eq!(
        certs.chain(true).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert!(matches!(objects.get(), Some(None)));
}

fn prepend_leaf(leaf: X509, chain: Option<&StackRef<X509>>, includes_leaf: bool) -> Vec<X509> {
    let mut result = vec![leaf];
    if let Some(chain) = chain {
        result.extend(
            chain
                .iter()
                .skip(usize::from(includes_leaf))
                .map(ToOwned::to_owned),
        );
    }
    result
}

fn local_chain(ssl: &SslRef) -> Option<&StackRef<X509>> {
    const SSL_CTRL_GET_CHAIN_CERTS: std::ffi::c_int = 115;
    let mut chain: *mut ffi::stack_st_X509 = ptr::null_mut();
    // SAFETY: SSL_get0_chain_certs is a macro. The returned stack is borrowed from this SSL.
    let found = unsafe {
        ffi::SSL_ctrl(
            ssl.as_ptr(),
            SSL_CTRL_GET_CHAIN_CERTS,
            0,
            (&raw mut chain).cast(),
        )
    };
    if found == 1 && !chain.is_null() {
        // SAFETY: The successful query returned a non-null stack borrowed from ssl.
        Some(unsafe { StackRef::from_ptr(chain) })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tls_session_cache_evicts_and_expires_sessions_independently() {
        let contexts = SessionContexts::default();
        let client = contexts.get(false);
        let server = contexts.get(true);
        client.set_size(2);
        client.set_timeout(0);
        let first = cache(client, 1, Duration::ZERO);
        let second = cache(client, 2, Duration::ZERO);
        assert!(Arc::ptr_eq(&client.lookup(&[1]).unwrap(), &first));
        let third = cache(client, 3, Duration::ZERO);
        assert!(client.lookup(&[2]).is_none());
        assert!(!second.is_cached());
        assert!(!second.retains_bindings());
        assert!(server.ids().is_empty());
        assert!(second.is_valid());
        first.invalidate();
        assert!(first.context().is_none());
        assert_eq!(client.ids(), vec![vec![3]]);
        assert!(third.is_valid());

        let stale = cache(client, 4, Duration::from_secs(2));
        client.set_timeout(1);
        client.set_timeout(0);
        assert!(client.lookup(stale.id()).is_none());
        assert!(!stale.is_valid());
        assert!(third.is_valid());
    }

    #[test]
    fn tls_resumed_variant_retains_bindings_after_origin_eviction() {
        let contexts = SessionContexts::default();
        let context = contexts.get(false);
        context.set_size(1);
        let origin = cache(context, 1, Duration::ZERO);
        let mut resumed = Session::empty();
        let fields = Arc::get_mut(&mut resumed).unwrap();
        fields.id.push(2);
        fields.context = Arc::downgrade(context);
        fields.predecessor = Some(Arc::clone(&origin));
        context.insert_with_policy(&resumed, None);
        assert!(!origin.is_cached());
        assert!(resumed.is_cached());
        assert!(origin.retains_bindings());
        assert!(Arc::ptr_eq(resumed.binding_origin(), &origin));

        resumed.invalidate();
        assert!(!resumed.is_cached());
        assert!(!origin.retains_bindings());
    }

    fn cache(context: &Arc<SessionContext>, id: u8, age: Duration) -> Arc<Session> {
        let mut session = Session::empty();
        let fields = Arc::get_mut(&mut session).unwrap();
        fields.id.push(id);
        fields.context = Arc::downgrade(context);
        fields.created -= age;
        fields.valid.store(true, Ordering::Relaxed);
        context.insert_with_policy(&session, None);
        session
    }
}
