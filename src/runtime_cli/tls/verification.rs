//! Suspend OpenSSL peer verification until the Java trust manager returns.

use crate::runtime_cli::MutexExt;
mod server;

pub(in crate::runtime_cli) use server::{Worker, server_gate};

use std::{
    ffi::{c_int, c_void},
    net::IpAddr,
    ptr,
    sync::{Arc, LazyLock, Mutex},
};

use foreign_types::ForeignTypeRef;
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{ErrorCode, NameType, Ssl, SslContext, SslContextBuilder, SslRef},
    stack::StackRef,
    x509::{X509, X509Ref, X509StoreContext, X509StoreContextRef},
};
use openssl_sys as ffi;

use super::{ascii_host, certificate_name, host_name, metadata::pending_cipher};

const RETRY_VERIFY: c_int = 12;
const SET_RETRY_VERIFY: c_int = 136;
static JAVA: LazyLock<Result<Index<SslContext, Roles>, ErrorStack>> =
    LazyLock::new(SslContext::new_ex_index);
static VERIFY: LazyLock<Result<Index<Ssl, Arc<Gate>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

unsafe extern "C" {
    pub(super) fn SSL_CTX_set_cert_verify_callback(
        ctx: *mut ffi::SSL_CTX,
        verify: Option<unsafe extern "C" fn(*mut ffi::X509_STORE_CTX, *mut c_void) -> c_int>,
        argument: *mut c_void,
    );
    pub(super) fn X509_STORE_CTX_get0_cert(ctx: *const ffi::X509_STORE_CTX) -> *mut ffi::X509;
    pub(super) fn X509_STORE_CTX_get0_untrusted(
        ctx: *const ffi::X509_STORE_CTX,
    ) -> *mut ffi::stack_st_X509;
}

struct Gate {
    state: Mutex<State>,
    endpoint: Option<Endpoint>,
    server: Option<server::Server>,
}

enum State {
    New,
    Pending(Request),
    Issued,
    Decided { verdict: Verdict, resume: bool },
    Cancelled,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::runtime_cli) enum Verdict {
    Reject,
    // Existing artifacts request the OpenSSL-side endpoint check by returning this verdict.
    Accept,
    AcceptVerified,
}

struct Endpoint {
    host: String,
    address: Option<IpAddr>,
    sni: Option<String>,
}

#[derive(Clone, Copy)]
pub(in crate::runtime_cli) enum Roles {
    #[cfg(test)]
    Client,
    Both,
}

pub(in crate::runtime_cli) enum Request {
    Peer {
        chain: Vec<X509>,
        authentication: &'static str,
    },
    Issuers,
}

pub(in crate::runtime_cli) struct Task {
    gate: Arc<Gate>,
    issuers: bool,
}

pub(super) fn install(context: &mut SslContextBuilder, roles: Roles) -> Result<(), ErrorStack> {
    context.set_ex_data(*JAVA.as_ref().map_err(Clone::clone)?, roles);
    // SAFETY: The context owns the configured data and the callback is static.
    unsafe {
        SSL_CTX_set_cert_verify_callback(context.as_ptr(), Some(verify), ptr::null_mut());
    }
    Ok(())
}

pub(in crate::runtime_cli) fn prepare(
    ssl: &mut SslRef,
    host: Option<&str>,
    verify_endpoint: bool,
) -> Result<(), ErrorStack> {
    prepare_role(ssl, host, verify_endpoint, None)
}

pub(in crate::runtime_cli) fn prepare_server(
    ssl: &mut SslRef,
    host: Option<&str>,
    port: i32,
) -> Result<(), ErrorStack> {
    prepare_role(ssl, host, false, Some(port))
}

fn prepare_role(
    ssl: &mut SslRef,
    host: Option<&str>,
    verify_endpoint: bool,
    server_port: Option<i32>,
) -> Result<(), ErrorStack> {
    let index = *JAVA.as_ref().map_err(Clone::clone)?;
    let roles = ssl.ssl_context().ex_data(index);
    if roles.is_none() || server_port.is_some() && !matches!(roles, Some(Roles::Both)) {
        return Ok(());
    }
    let endpoint = verify_endpoint.then(|| {
        let sni = ssl
            .servername_raw(NameType::HOST_NAME)
            .and_then(|name| std::str::from_utf8(name).ok())
            .and_then(ascii_host);
        let host = host
            .filter(|host| !host.is_empty())
            .map(host_name)
            .or(sni.as_deref())
            .unwrap_or_default()
            .to_owned();
        Endpoint {
            address: host.parse().ok(),
            host,
            sni,
        }
    });
    let index = *VERIFY.as_ref().map_err(Clone::clone)?;
    ssl.set_ex_data(
        index,
        Arc::new(Gate {
            state: Mutex::new(State::New),
            endpoint,
            server: server_port.map(|port| server::Server::new(host, port)),
        }),
    );
    Ok(())
}

fn gate(ssl: &SslRef) -> Option<&Arc<Gate>> {
    ssl.ex_data(*VERIFY.as_ref().ok()?)
}

pub(in crate::runtime_cli) fn paused(error: ErrorCode) -> bool {
    error.as_raw() == RETRY_VERIFY
}

pub(in crate::runtime_cli) fn waiting(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        gate.waiting()
            || gate
                .server
                .as_ref()
                .is_some_and(server::Server::waiting_for_authorities)
    })
}

impl Gate {
    fn waiting(&self) -> bool {
        matches!(
            *self.state.lock_unpoisoned(),
            State::Pending(_) | State::Issued
        )
    }
}

pub(in crate::runtime_cli) fn ready(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        matches!(
            *gate.state.lock_unpoisoned(),
            State::Decided { resume: true, .. }
        ) || gate
            .server
            .as_ref()
            .is_some_and(server::Server::authorities_ready)
    })
}

pub(super) fn configure_authorities(ssl: &mut SslRef) -> c_int {
    let Some(gate) = gate(ssl).cloned() else {
        return 1;
    };
    gate.server
        .as_ref()
        .map_or(1, |server| server.configure_authorities(ssl))
}

pub(in crate::runtime_cli) fn claim(ssl: &SslRef) -> Option<(Task, Request)> {
    let gate = gate(ssl)?;
    if gate
        .server
        .as_ref()
        .is_some_and(server::Server::claim_authorities)
    {
        return Some((
            Task {
                gate: Arc::clone(gate),
                issuers: true,
            },
            Request::Issuers,
        ));
    }
    claim_gate(gate)
}

fn claim_gate(gate: &Arc<Gate>) -> Option<(Task, Request)> {
    let mut state = gate.state.lock_unpoisoned();
    if !matches!(*state, State::Pending(_)) {
        return None;
    }
    let State::Pending(request) = std::mem::replace(&mut *state, State::Issued) else {
        unreachable!("pending certificate verification");
    };
    Some((
        Task {
            gate: Arc::clone(gate),
            issuers: false,
        },
        request,
    ))
}

impl Task {
    pub(in crate::runtime_cli) fn decide(&self, accepted: bool) {
        self.complete(if accepted {
            Verdict::Accept
        } else {
            Verdict::Reject
        });
    }

    pub(in crate::runtime_cli) fn complete(&self, verdict: Verdict) {
        if self.issuers {
            self.submit_authorities(None);
            return;
        }
        let mut state = self.gate.state.lock_unpoisoned();
        if matches!(*state, State::Issued) {
            *state = State::Decided {
                verdict,
                resume: true,
            };
            if let Some(server) = &self.gate.server {
                server.resume();
            }
        }
    }

    pub(in crate::runtime_cli) fn submit_authorities(&self, certificates: Option<Vec<X509>>) {
        if self.issuers {
            self.gate
                .server
                .as_ref()
                .expect("client certificate authorities")
                .submit_authorities(certificates);
        }
    }
}

/// # Safety
/// OpenSSL must supply a live verification context with its SSL association
/// and permit the result to be written before this callback returns.
unsafe extern "C" fn verify(store: *mut ffi::X509_STORE_CTX, _: *mut c_void) -> c_int {
    if store.is_null() {
        return 0;
    }
    // SAFETY: OpenSSL owns the store context and its SSL object for the duration of this callback.
    let result = verify_peer(unsafe { X509StoreContextRef::from_ptr(store) });
    // SAFETY: The callback still holds the live store context.
    unsafe { ffi::X509_STORE_CTX_set_error(store, result) };
    c_int::from(result == ffi::X509_V_OK)
}

pub(super) fn handshake(store: &X509StoreContextRef) -> Option<&SslRef> {
    store.ex_data(X509StoreContext::ssl_idx().ok()?)
}

pub(super) fn peer_leaf(store: &X509StoreContextRef) -> Option<&X509Ref> {
    // SAFETY: get0_cert borrows the certificate from this live context.
    // current_cert() instead refers to the current chain verification step.
    unsafe {
        let leaf = X509_STORE_CTX_get0_cert(store.as_ptr());
        (!leaf.is_null()).then(|| X509Ref::from_ptr(leaf))
    }
}

fn verify_peer(store: &X509StoreContextRef) -> c_int {
    const REJECTED: c_int = ffi::X509_V_ERR_APPLICATION_VERIFICATION;
    let Some(ssl) = handshake(store) else {
        return REJECTED;
    };
    if !ssl.is_server() && super::resumption::required(ssl) {
        return REJECTED;
    }
    let Some(gate) = gate(ssl) else {
        return REJECTED;
    };
    let Some(leaf) = peer_leaf(store) else {
        return REJECTED;
    };
    if let Some(server) = &gate.server {
        let authentication = leaf
            .public_key()
            .ok()
            .and_then(|key| super::identity::key_type(key.id()))
            .filter(|kind| *kind != "EdDSA")
            .unwrap_or("UNKNOWN");
        let request = Request::Peer {
            chain: certificate_chain(store, leaf),
            authentication,
        };
        return if server.verify(gate, ssl, request) {
            ffi::X509_V_OK
        } else {
            REJECTED
        };
    }
    let mut state = gate.state.lock_unpoisoned();
    match &mut *state {
        State::Decided { verdict, resume } => {
            *resume = false;
            return match verdict {
                Verdict::Reject => REJECTED,
                Verdict::Accept
                    if gate
                        .endpoint
                        .as_ref()
                        .is_some_and(|endpoint| !endpoint.matches(leaf)) =>
                {
                    ffi::X509_V_ERR_HOSTNAME_MISMATCH
                }
                Verdict::Accept | Verdict::AcceptVerified => ffi::X509_V_OK,
            };
        }
        State::New => {
            *state = State::Pending(Request::Peer {
                chain: certificate_chain(store, leaf),
                authentication: authentication(ssl),
            });
        }
        State::Pending(_) | State::Issued => {}
        State::Cancelled => return REJECTED,
    }
    // SAFETY: This control takes no pointer argument and ssl is live.
    if unsafe { ffi::SSL_ctrl(ssl.as_ptr(), SET_RETRY_VERIFY, 0, ptr::null_mut()) } > 0 {
        ffi::X509_V_OK
    } else {
        *state = State::Decided {
            verdict: Verdict::Reject,
            resume: false,
        };
        REJECTED
    }
}

impl Endpoint {
    fn matches(&self, certificate: &X509Ref) -> bool {
        if self
            .sni
            .as_deref()
            .is_some_and(|name| certificate_name(certificate, name, None))
        {
            return true;
        }
        if let Some(address) = self.address {
            return certificate_name(certificate, &self.host, Some(address));
        }
        let host = self.host.strip_suffix('.').unwrap_or(&self.host);
        ascii_host(host).is_some_and(|name| certificate_name(certificate, &name, None))
    }
}

pub(in crate::runtime_cli) fn matches_endpoint(
    certificate: &X509Ref,
    peer: Option<&str>,
    sni: Option<String>,
) -> bool {
    let host = peer.map(host_name).unwrap_or_default();
    Endpoint {
        host: host.to_owned(),
        address: host.parse().ok(),
        sni,
    }
    .matches(certificate)
}

pub(super) fn certificate_chain(store: &X509StoreContextRef, leaf: &X509Ref) -> Vec<X509> {
    let mut chain = vec![leaf.to_owned()];
    // SAFETY: The caller keeps the verification context alive.
    let untrusted = unsafe { X509_STORE_CTX_get0_untrusted(store.as_ptr()) };
    if !untrusted.is_null() {
        // SAFETY: The checked chain remains owned by the context.
        let untrusted = unsafe { StackRef::<X509>::from_ptr(untrusted) };
        let includes_leaf = untrusted.get(0).is_some_and(|first| first == leaf);
        chain.extend(
            untrusted
                .iter()
                .skip(usize::from(includes_leaf))
                .map(ToOwned::to_owned),
        );
    }
    chain
}

fn authentication(ssl: &SslRef) -> &'static str {
    if ssl.version_str() == "TLSv1.3" {
        return "UNKNOWN";
    }
    pending_cipher(ssl)
        .or_else(|| ssl.current_cipher())
        .and_then(|cipher| cipher.standard_name())
        .and_then(|name| {
            name.strip_prefix("TLS_")?
                .split_once("_WITH_")
                .map(|(exchange, _)| exchange)
        })
        .unwrap_or("UNKNOWN")
}
