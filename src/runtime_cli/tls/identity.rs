use std::{
    ffi::{c_int, c_void},
    ptr,
    sync::{Arc, LazyLock},
};

use foreign_types::{ForeignType, ForeignTypeRef};
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    pkey::{Id, PKey, Private},
    ssl::{ErrorCode, SslContext, SslContextBuilder, SslRef},
    stack::{Stack, StackRef},
    x509::{X509, X509Name, X509NameRef},
};
use openssl_sys as ffi;

mod selection;
pub(in crate::runtime_cli) use selection::{Request, Task, claim, prepare, ready, waiting};

pub(in crate::runtime_cli) fn paused(error: ErrorCode) -> bool {
    error.as_raw() == ffi::SSL_ERROR_WANT_X509_LOOKUP
}

#[derive(Clone)]
pub(in crate::runtime_cli) struct Identity {
    pub(in crate::runtime_cli) key: PKey<Private>,
    pub(in crate::runtime_cli) certificates: Vec<X509>,
}

struct Credential {
    identity: Identity,
    chain: Stack<X509>,
}

pub(super) enum Source<'a> {
    Native(&'a [Identity]),
    Java,
}

enum Credentials {
    Native(Vec<Credential>),
    Java,
}

static IDENTITIES: LazyLock<Result<Index<SslContext, Arc<Credentials>>, ErrorStack>> =
    LazyLock::new(SslContext::new_ex_index);
const CERT_PKEY_VALID: c_int = 1;
// SSL_set1_chain is an OpenSSL macro around SSL_ctrl.
const SSL_CTRL_CHAIN: c_int = 88;

unsafe extern "C" {
    fn SSL_CTX_set_cert_cb(
        ctx: *mut ffi::SSL_CTX,
        callback: Option<unsafe extern "C" fn(*mut ffi::SSL, *mut c_void) -> c_int>,
        argument: *mut c_void,
    );
    fn SSL_check_chain(
        ssl: *mut ffi::SSL,
        certificate: *mut ffi::X509,
        key: *mut ffi::EVP_PKEY,
        chain: *mut ffi::stack_st_X509,
    ) -> c_int;
    fn SSL_get0_peer_CA_list(ssl: *const ffi::SSL) -> *const ffi::stack_st_X509_NAME;
}

pub(super) fn configure(
    context: &mut SslContextBuilder,
    source: Source<'_>,
) -> Result<(), ErrorStack> {
    let credentials = match source {
        Source::Native([]) => return Ok(()),
        Source::Native(identities) => Credentials::Native(
            identities
                .iter()
                .cloned()
                .map(Credential::new)
                .collect::<Result<_, _>>()?,
        ),
        Source::Java => Credentials::Java,
    };
    let index = *IDENTITIES.as_ref().map_err(Clone::clone)?;
    context.set_ex_data(index, Arc::new(credentials));
    // SAFETY: The callback reads owned credentials from the SSL_CTX's ex-data.
    unsafe { SSL_CTX_set_cert_cb(context.as_ptr(), Some(select_certificate), ptr::null_mut()) };
    Ok(())
}

/// With a single server identity, use OpenSSL's normal fixed-certificate
/// negotiation. SSL_check_chain is for choosing among candidate chains and
/// can exclude an RSA key for TLS 1.2 when the certificate's own signature
/// differs from the requested ServerKeyExchange signature. OpenSSL still
/// enforces the peer's explicit signature_algorithms_cert list during
/// negotiation, even for a single self-signed certificate.
pub(in crate::runtime_cli) fn prepare_server(ssl: &mut SslRef) -> Result<(), ErrorStack> {
    let index = *IDENTITIES.as_ref().map_err(Clone::clone)?;
    if let Some(credentials) = ssl.ssl_context().ex_data(index).cloned()
        && let Credentials::Native(credentials) = credentials.as_ref()
        && let [only] = credentials.as_slice()
    {
        only.apply(ssl)?;
    }
    Ok(())
}

/// # Safety
/// OpenSSL must lend a non-null SSL exclusively to this synchronous callback.
unsafe extern "C" fn select_certificate(raw: *mut ffi::SSL, _argument: *mut c_void) -> c_int {
    if raw.is_null() {
        return 0;
    }
    // SAFETY: OpenSSL supplies an exclusive, live SSL for this synchronous callback.
    let ssl = unsafe { SslRef::from_ptr_mut(raw) };
    match select(ssl) {
        Ok(1) if ssl.is_server() && ssl.certificate().is_some() => {
            super::verification::configure_authorities(ssl)
        }
        Ok(status) => status,
        Err(_) => 0,
    }
}

fn select(ssl: &mut SslRef) -> Result<c_int, ErrorStack> {
    if ssl.is_server() && super::resumption::required(ssl) && !ssl.session_reused() {
        return Ok(0);
    }
    let index = *IDENTITIES.as_ref().map_err(Clone::clone)?;
    let Some(credentials) = ssl.ssl_context().ex_data(index).cloned() else {
        return Ok(1);
    };
    let Credentials::Native(credentials) = credentials.as_ref() else {
        return selection::select(ssl);
    };
    if ssl.is_server() && credentials.len() == 1 && ssl.certificate().is_some() {
        return Ok(1);
    }
    let authorities = peer_authorities(ssl);
    let credential = credentials.iter().find(|credential| {
        let identity = &credential.identity;
        let Some(leaf) = identity.certificates.first() else {
            return false;
        };
        if authorities.is_some_and(|ca| {
            !ca.is_empty()
                && !ca
                    .iter()
                    .any(|name| issuer_matches(&identity.certificates, name))
        }) {
            return false;
        }
        credential.compatible(ssl, leaf)
    });
    if let Some(credential) = credential {
        credential.apply(ssl)?;
    }
    Ok(1)
}

impl Credential {
    fn new(identity: Identity) -> Result<Self, ErrorStack> {
        let mut chain = Stack::new()?;
        for certificate in identity.certificates.iter().skip(1) {
            chain.push(certificate.clone())?;
        }
        Ok(Self { identity, chain })
    }

    fn compatible(&self, ssl: &SslRef, leaf: &X509) -> bool {
        // SAFETY: The live SSL, leaf, key and chain are borrowed for this check.
        let compatible = unsafe {
            SSL_check_chain(
                ssl.as_ptr(),
                leaf.as_ptr(),
                self.identity.key.as_ptr(),
                self.chain.as_ptr(),
            )
        };
        compatible & CERT_PKEY_VALID != 0
    }

    fn apply(&self, ssl: &mut SslRef) -> Result<(), ErrorStack> {
        ssl.set_certificate(&self.identity.certificates[0])?;
        ssl.set_private_key(&self.identity.key)?;
        // SAFETY: SSL_set1_chain retains the certificates independently of the configured manager.
        if unsafe { ffi::SSL_ctrl(ssl.as_ptr(), SSL_CTRL_CHAIN, 1, self.chain.as_ptr().cast()) }
            != 1
        {
            return Err(ErrorStack::get());
        }
        Ok(())
    }
}

fn peer_authorities(ssl: &SslRef) -> Option<&StackRef<X509Name>> {
    // SAFETY: The peer authority list is borrowed from this handshake.
    let list = unsafe { SSL_get0_peer_CA_list(ssl.as_ptr()) };
    if list.is_null() {
        return None;
    }
    // SAFETY: The stack stays valid until OpenSSL resumes the current handshake.
    Some(unsafe { StackRef::from_ptr(list.cast_mut()) })
}

pub(in crate::runtime_cli) fn issuer_matches(chain: &[X509], name: &X509NameRef) -> bool {
    chain.iter().any(|cert| {
        cert.issuer_name()
            .try_cmp(name)
            .is_ok_and(|order| order.is_eq())
    })
}

pub(in crate::runtime_cli) fn key_type(id: Id) -> Option<&'static str> {
    Some(match id {
        Id::RSA => "RSA",
        Id::RSA_PSS => "RSASSA-PSS",
        Id::EC => "EC",
        Id::DSA => "DSA",
        Id::ED25519 | Id::ED448 => "EdDSA",
        _ => return None,
    })
}
