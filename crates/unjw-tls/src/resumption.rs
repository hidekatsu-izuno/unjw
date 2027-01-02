//! Native OpenSSL sessions tied to a Java SSLContext and its negotiation policy.

use std::{
    ffi::{c_int, c_long, c_uint},
    sync::{
        Arc, LazyLock, Mutex, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

use foreign_types::ForeignTypeRef;
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{
        Ssl, SslContext, SslContextBuilder, SslOptions, SslRef, SslSession, SslSessionCacheMode,
        SslSessionRef,
    },
};
use openssl_sys as ffi;

use super::{CipherSuites, HandshakeAlgorithms, Session, SessionContext, SessionContexts};

pub(super) const TICKET_LIMIT: usize = 8;
static GENERATION: AtomicU64 = AtomicU64::new(0);
static CONTEXT: LazyLock<Result<Index<SslContext, NativeContext>, ErrorStack>> =
    LazyLock::new(SslContext::new_ex_index);
static CONNECTION: LazyLock<Result<Index<Ssl, Mutex<Connection>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

unsafe extern "C" {
    fn SSL_CTX_set_timeout(context: *mut ffi::SSL_CTX, seconds: c_long) -> c_long;
    fn SSL_SESSION_is_resumable(session: *const ffi::SSL_SESSION) -> c_int;
}

pub(super) fn is_resumable(session: &SslSessionRef) -> bool {
    // OpenSSL can revoke a session, for example when a connection is not shut down cleanly.
    // SAFETY: The caller keeps the borrowed session alive.
    unsafe { SSL_SESSION_is_resumable(session.as_ptr()) == 1 }
}

struct NativeContext {
    generation: u64,
    sessions: SessionContexts,
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) struct Key {
    certificates: Option<super::certificates::Scope>,
    generation: u64,
    protocols: i32,
    ciphers: Option<CipherSuites>,
    algorithms: HandshakeAlgorithms,
    alpn: Vec<u8>,
    endpoint: Endpoint,
}

#[derive(Clone, Eq, Hash, PartialEq)]
enum Endpoint {
    Client {
        host: String,
        port: i32,
        verify: bool,
        server_name: Option<Vec<u8>>,
    },
    Server {
        client_auth: i32,
        name: Option<[u8; 32]>,
        offered_alpn: Option<[u8; 32]>,
        selected_alpn: Option<Vec<u8>>,
    },
}

impl Key {
    pub(super) fn is_server(&self) -> bool {
        matches!(self.endpoint, Endpoint::Server { .. })
    }
}

struct Connection {
    key: Arc<Key>,
    candidate: Option<Arc<Session>>,
    require_resume: bool,
    attached: Option<Weak<Session>>,
    pending: Vec<SslSession>,
}

pub(super) fn install(
    context: &mut SslContextBuilder,
    sessions: &SessionContexts,
) -> std::io::Result<()> {
    let id = *CONTEXT.as_ref().map_err(Clone::clone)?;
    CONNECTION.as_ref().map_err(Clone::clone)?;
    let mut scope = [0; 32];
    unjw_crypto::entropy::rand_bytes(&mut scope)?;
    context.set_session_id_context(&scope)?;
    context.set_ex_data(
        id,
        NativeContext {
            generation: GENERATION.fetch_add(1, Ordering::Relaxed),
            sessions: sessions.clone(),
        },
    );
    context.set_session_cache_mode(SslSessionCacheMode::BOTH | SslSessionCacheMode::NO_INTERNAL);
    // Java enforces the cache timeout at lookup and TLS 1.3 caps ticket lifetime at seven days.
    const MAX_TICKET_LIFETIME: c_long = 7 * 24 * 60 * 60;
    // SAFETY: The builder owns this context and the constant fits c_long.
    unsafe { SSL_CTX_set_timeout(context.as_ptr(), MAX_TICKET_LIFETIME) };
    context.set_max_early_data(0)?;
    context.set_new_session_callback(save_ticket);
    // SAFETY: Lookup validates the native context generation before returning any session to OpenSSL.
    unsafe { context.set_get_session_callback(accept_ticket) };
    Ok(())
}

pub fn prepare_client(
    ssl: &mut SslRef,
    host: &str,
    port: i32,
    verify: bool,
    protocols: i32,
    ciphers: Option<&CipherSuites>,
    algorithms: &HandshakeAlgorithms,
    alpn: &[u8],
) {
    if host.is_empty() || !(0..=65535).contains(&port) {
        return;
    }
    prepare(
        ssl,
        protocols,
        ciphers,
        algorithms,
        alpn,
        Endpoint::Client {
            host: super::host_name(host).to_ascii_lowercase(),
            port,
            verify,
            server_name: ssl
                .servername_raw(openssl::ssl::NameType::HOST_NAME)
                .map(<[u8]>::to_vec),
        },
    );
}

pub fn prepare_server(
    ssl: &mut SslRef,
    client_auth: i32,
    protocols: i32,
    ciphers: Option<&CipherSuites>,
    algorithms: &HandshakeAlgorithms,
    alpn: &[u8],
) {
    prepare(
        ssl,
        protocols,
        ciphers,
        algorithms,
        alpn,
        Endpoint::Server {
            client_auth,
            name: None,
            offered_alpn: None,
            selected_alpn: None,
        },
    );
}

fn prepare(
    ssl: &mut SslRef,
    protocols: i32,
    ciphers: Option<&CipherSuites>,
    algorithms: &HandshakeAlgorithms,
    alpn: &[u8],
    endpoint: Endpoint,
) {
    let Some(native) = native_context(ssl) else {
        return;
    };
    let key = Arc::new(Key {
        certificates: super::certificates::scope(ssl),
        generation: native.generation,
        protocols,
        ciphers: ciphers.cloned(),
        algorithms: algorithms.clone(),
        alpn: alpn.to_vec(),
        endpoint,
    });
    let candidate = if key.is_server() {
        // Servers use stateful TLS 1.3 tickets and TLS 1.2 session IDs.
        // Clients can still accept a remote server's TLS 1.2 stateless tickets.
        super::set_option(ssl, SslOptions::NO_TICKET, true);
        None
    } else {
        native
            .sessions
            .get(false)
            .offer(&key)
            .and_then(|(session, ticket)| {
                // SAFETY: The key includes the generation of this exact immutable OpenSSL context.
                // This SSL has yet to start negotiating, and its verification settings match.
                unsafe { ssl.set_session(&ticket) }.ok().map(|()| session)
            })
    };
    let Ok(index) = CONNECTION.as_ref() else {
        return;
    };
    ssl.set_ex_data(
        *index,
        Mutex::new(Connection {
            key,
            candidate,
            require_resume: false,
            attached: None,
            pending: Vec::new(),
        }),
    );
}

pub(super) fn record_client_hello(ssl: &SslRef, selection: Option<Vec<u8>>) -> std::io::Result<()> {
    if let Some(mut connection) = connection(ssl).and_then(|state| state.lock().ok())
        && let Endpoint::Server {
            name,
            offered_alpn,
            selected_alpn,
            ..
        } = &mut Arc::make_mut(&mut connection.key).endpoint
    {
        const SERVER_NAME: c_uint = 0;
        const APPLICATION_PROTOCOL: c_uint = 16;
        let host = extension_hash(ssl, SERVER_NAME)?;
        let protocols = extension_hash(ssl, APPLICATION_PROTOCOL)?;
        *name = host;
        *offered_alpn = protocols;
        *selected_alpn = selection;
    }
    Ok(())
}

fn extension_hash(ssl: &SslRef, extension: c_uint) -> std::io::Result<Option<[u8; 32]>> {
    super::matcher::extension(ssl, extension).map(unjw_crypto::sha256).transpose()
}

fn native_context(ssl: &SslRef) -> Option<&NativeContext> {
    ssl.ssl_context().ex_data(*CONTEXT.as_ref().ok()?)
}

fn connection(ssl: &SslRef) -> Option<&Mutex<Connection>> {
    ssl.ex_data(*CONNECTION.as_ref().ok()?)
}

// A resume-only connection must still match tickets created with creation enabled.
pub fn require_resumption(ssl: &mut SslRef) -> std::io::Result<()> {
    let client = !ssl.is_server();
    {
        let mut state = connection(ssl)
            .and_then(|conn| conn.lock().ok())
            .ok_or_else(|| std::io::Error::other("missing TLS session cache"))?;
        if client && state.candidate.is_none() {
            return Err(std::io::Error::other("no resumable TLS session"));
        }
        state.require_resume = true;
    }
    if client {
        // A peer certificate means the server declined the offered session.
        ssl.set_verify_callback(openssl::ssl::SslVerifyMode::PEER, |_, _| false);
    }
    Ok(())
}

pub(super) fn required(ssl: &SslRef) -> bool {
    connection(ssl).is_some_and(|conn| conn.lock().map_or(true, |state| state.require_resume))
}

pub(super) fn context(ssl: &SslRef) -> Option<&Arc<SessionContext>> {
    Some(native_context(ssl)?.sessions.get(ssl.is_server()))
}

pub(super) fn resumed(ssl: &SslRef) -> Option<Arc<Session>> {
    if !ssl.session_reused() {
        return None;
    }
    connection(ssl)?.lock().ok()?.candidate.take()
}

pub(super) fn publish(ssl: &SslRef, session: &Arc<Session>, fresh: bool) {
    let cache = context(ssl);
    let state = connection(ssl).and_then(|connection| {
        let mut connection = connection.lock().ok()?;
        connection.candidate = None;
        connection.attached = Some(Arc::downgrade(session));
        Some((
            Arc::clone(&connection.key),
            std::mem::take(&mut connection.pending),
        ))
    });
    if let Some(cache) = cache {
        if fresh {
            cache.insert_with_policy(session, state.as_ref().map(|(key, _)| Arc::clone(key)));
        } else {
            cache.refresh(session, state.as_ref().map(|(key, _)| key));
        }
        if let Some((key, pending)) = state {
            for ticket in pending {
                cache.save(session, &key, ticket);
            }
        }
    }
}

fn save_ticket(ssl: &mut SslRef, ticket: SslSession) {
    let Some(mut connection) = connection(ssl).and_then(|connection| connection.lock().ok()) else {
        return;
    };
    if let Some(attached) = &connection.attached {
        let session = attached.upgrade();
        let key = Arc::clone(&connection.key);
        drop(connection);
        if let Some(session) = session
            && let Some(cache) = context(ssl)
        {
            cache.save(&session, &key, ticket);
        }
    } else if connection.pending.len() < TICKET_LIMIT {
        connection.pending.push(ticket);
    }
}

fn accept_ticket(ssl: &mut SslRef, id: &[u8]) -> Option<SslSession> {
    let connection = connection(ssl)?;
    let key = Arc::clone(&connection.lock().ok()?.key);
    let (session, ticket) = context(ssl)?.accept(&key, id)?;
    connection.lock().ok()?.candidate = Some(session);
    Some(ticket)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ServerName, SniMode, client_name, context_with_sessions};
    use unjw::wasm::archive_runtime::crypto as jca;

    #[test]
    fn tls_resumption_separates_jsse_algorithm_preferences() {
        let protocols = jca::TLS_1_2 | jca::TLS_1_3;
        let context =
            context_with_sessions(protocols, None, &[], Some(&SessionContexts::default())).unwrap();
        for client in [true, false] {
            let key = |group: &str, scheme: &str| {
                let mut ssl = Ssl::new(&context).unwrap();
                let algorithms = HandshakeAlgorithms {
                    groups: Some(HandshakeAlgorithms::groups(vec![Some(group.into())])),
                    schemes: Some(HandshakeAlgorithms::schemes(vec![Some(scheme.into())])),
                };
                algorithms.apply(&mut ssl).unwrap();
                if client {
                    prepare_client(
                        &mut ssl,
                        "example.test",
                        443,
                        true,
                        protocols,
                        None,
                        &algorithms,
                        &[],
                    );
                } else {
                    prepare_server(&mut ssl, 0, protocols, None, &algorithms, &[]);
                }
                Arc::clone(&connection(&ssl).unwrap().lock().unwrap().key)
            };
            let original = key("x25519", "rsa_pss_rsae_sha256");
            assert!(original == key("X25519", "rsa_pss_rsae_sha256"));
            assert!(original != key("secp256r1", "rsa_pss_rsae_sha256"));
            assert!(original != key("x25519", "rsa_pss_rsae_sha384"));
        }
    }

    #[test]
    fn tls_client_resumption_is_scoped_to_the_wire_server_name() {
        let protocols = jca::TLS_1_2 | jca::TLS_1_3;
        let context =
            context_with_sessions(protocols, None, &[], Some(&SessionContexts::default())).unwrap();
        let key = |configured: Option<&[ServerName]>| {
            let mut ssl = Ssl::new(&context).unwrap();
            ssl.set_connect_state();
            client_name(
                &mut ssl,
                Some("origin.example.test"),
                true,
                SniMode::Jsse,
                configured,
            )
            .unwrap();
            prepare_client(
                &mut ssl,
                "origin.example.test",
                443,
                true,
                protocols,
                None,
                &HandshakeAlgorithms::default(),
                &[],
            );
            Arc::clone(&connection(&ssl).unwrap().lock().unwrap().key)
        };
        let explicit = [ServerName {
            kind: 0,
            wire: b"other.example.test".to_vec(),
        }];
        let implicit = [ServerName {
            kind: 0,
            wire: b"origin.example.test".to_vec(),
        }];
        assert!(key(None) == key(Some(&implicit)));
        assert!(key(None) != key(Some(&explicit)));
        assert!(key(None) != key(Some(&[])));
        assert!(key(Some(&explicit)) != key(Some(&[])));
    }
}
