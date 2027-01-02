//! JSSE algorithm preferences belong to a single SSL, never to its shared SSL_CTX.
use std::{
    ffi::{CStr, CString},
    io,
    sync::{Arc, LazyLock},
};

use foreign_types::ForeignTypeRef;
use unjw::wasm::archive_runtime::tls_algorithms::{FFDHE, GROUPS, LEGACY_SCHEMES, SCHEMES};
use openssl::{
    dh::Dh,
    error::ErrorStack,
    ex_data::Index,
    ssl::{Ssl, SslRef},
};
use openssl_sys as ffi;

static GROUP_POLICY: LazyLock<Result<Index<Ssl, Arc<CStr>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

// For TLS 1.2 the server sends explicit p and g. Match both before
// publishing a session or delivering application data. Resumed sessions
// have already been checked and are scoped by the full algorithm policy.
pub(super) fn verify_dhe(ssl: &SslRef) -> Result<(), ErrorStack> {
    if ssl.is_server()
        || ssl.session_reused()
        || !super::session_names(ssl).1.starts_with("TLS_DHE_")
    {
        return Ok(());
    }
    let index = *GROUP_POLICY.as_ref().map_err(Clone::clone)?;
    let Some(groups) = ssl.ex_data(index) else {
        return Ok(());
    };
    let peer = ssl.peer_tmp_key()?.dh()?;
    for token in groups.to_bytes().split(|&b| b == b':') {
        if let Some((_, pem)) = FFDHE.iter().find(|(name, _)| name.as_bytes() == token) {
            let allowed = Dh::params_from_pem(pem)?;
            if peer.prime_p() == allowed.prime_p() && peer.generator() == allowed.generator() {
                return Ok(());
            }
        }
    }
    Err(ErrorStack::get())
}

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct HandshakeAlgorithms {
    pub groups: Option<Arc<CStr>>,
    pub schemes: Option<Arc<CStr>>,
}

impl HandshakeAlgorithms {
    pub fn groups(mut names: Vec<Option<String>>) -> Arc<CStr> {
        for name in names.iter_mut().flatten() {
            name.make_ascii_lowercase();
        }
        // Accept individual JSSE names only. OpenSSL's list grammar also
        // accepts separators and policy directives that are not Java names.
        Self::list(names, |name| {
            Some(match name {
                "x25519mlkem768" => "X25519MLKEM768",
                "secp256r1mlkem768" => "SecP256r1MLKEM768",
                "secp384r1mlkem1024" => "SecP384r1MLKEM1024",
                _ => GROUPS.iter().find(|group| group.name == name)?.openssl,
            })
        })
    }

    pub fn schemes(names: Vec<Option<String>>) -> Arc<CStr> {
        Self::list(names, |name| {
            SCHEMES
                .iter()
                .chain(LEGACY_SCHEMES)
                .find(|scheme| scheme.name == name)
                .map(|scheme| scheme.name)
        })
    }

    fn list(names: Vec<Option<String>>, translate: fn(&str) -> Option<&str>) -> Arc<CStr> {
        let mut selected = Vec::new();
        for name in names.iter().flatten() {
            if let Some(token) = translate(name)
                && !selected.contains(&token)
            {
                selected.push(token);
            }
        }
        CString::new(selected.join(":"))
            .expect("known algorithm names")
            .into()
    }

    // OpenSSL uses the groups list for TLS 1.3. TLS 1.2 DHE also needs
    // explicit temporary DH parameters on the server SSL object.
    pub fn finite_field(&self) -> Option<&'static [u8]> {
        match self.groups.as_deref() {
            None => Some(FFDHE[0].1),
            Some(groups) => groups.to_bytes().split(|&b| b == b':').find_map(|token| {
                FFDHE
                    .iter()
                    .find(|(name, _)| name.as_bytes() == token)
                    .map(|g| g.1)
            }),
        }
    }

    pub fn apply(&self, ssl: &mut SslRef) -> io::Result<()> {
        if let Some(groups) = &self.groups {
            ssl.set_ex_data(
                *GROUP_POLICY.as_ref().map_err(Clone::clone)?,
                Arc::clone(groups),
            );
        }
        for (command, list) in [
            (ffi::SSL_CTRL_SET_GROUPS_LIST, self.groups.as_deref()),
            (ffi::SSL_CTRL_SET_SIGALGS_LIST, self.schemes.as_deref()),
        ] {
            let Some(list) = list else { continue };
            if list.is_empty() {
                return Err(io::Error::other("no enabled TLS algorithms"));
            }
            // SAFETY: SSL_set1_groups_list and SSL_set1_sigalgs_list are SSL_ctrl
            // macros. Both borrow the NUL-terminated list only during the call.
            let set = |value: &CStr| unsafe {
                ffi::SSL_ctrl(ssl.as_ptr(), command, 0, value.as_ptr().cast_mut().cast()) > 0
            };
            if set(list) {
                continue;
            }
            // Older OpenSSL releases can lack individual groups (e.g. ML-KEM).
            // Retain the supported subset in order, never fall back to defaults.
            ErrorStack::get();
            let mut supported = Vec::new();
            for token in list.to_bytes().split(|&b| b == b':') {
                if set(&CString::new(token).unwrap()) {
                    supported.push(token);
                } else {
                    ErrorStack::get();
                }
            }
            if supported.is_empty() || !set(&CString::new(supported.join(&b':')).unwrap()) {
                ErrorStack::get();
                return Err(io::Error::other("no usable TLS algorithms"));
            }
        }
        Ok(())
    }
}
