//! Shared JSSE configuration. Ordinary clients on Windows and macOS need
//! no SSL_CTX. Materialize the callback/server backend only when selected.
use super::{CipherSuites, Identity, SessionContexts, context_with_sessions};
use openssl::{error::ErrorStack, ssl::SslContext, x509::X509};
use std::{io, sync::Arc};

/// One immutable root set shared by the manager, record engine and HTTP
/// client. None selects OS roots, while an empty set trusts no issuer.
#[cfg(any(windows, target_os = "macos"))]
pub type JavaAnchors = Arc<[Vec<u8>]>;
#[cfg(not(any(windows, target_os = "macos")))]
pub type JavaAnchors = Arc<[X509]>;

#[cfg(any(windows, target_os = "macos"))]
fn legacy_anchors(anchors: Option<&[Vec<u8>]>) -> io::Result<Option<Vec<X509>>> {
    anchors
        .map(|roots| {
            roots
                .iter()
                .map(|der| X509::from_der(der).map_err(io::Error::other))
                .collect()
        })
        .transpose()
}

#[derive(Clone)]
pub struct JavaContext(Arc<Source>);

enum Source {
    Ready(SslContext),
    #[cfg(any(windows, target_os = "macos"))]
    Native {
        protocols: i32,
        anchors: Option<JavaAnchors>,
        sessions: Option<SessionContexts>,
        backend: std::sync::OnceLock<io::Result<SslContext>>,
    },
}

impl From<SslContext> for JavaContext {
    fn from(context: SslContext) -> Self {
        Self(Arc::new(Source::Ready(context)))
    }
}

impl JavaContext {
    pub fn new(
        protocols: i32,
        anchors: Option<JavaAnchors>,
        identities: &[Identity],
        sessions: Option<&SessionContexts>,
    ) -> io::Result<Self> {
        #[cfg(any(windows, target_os = "macos"))]
        if identities.is_empty() {
            return Ok(Self(Arc::new(Source::Native {
                protocols,
                anchors,
                sessions: sessions.cloned(),
                backend: Default::default(),
            })));
        }
        #[cfg(any(windows, target_os = "macos"))]
        let anchors = legacy_anchors(anchors.as_deref())?;
        context_with_sessions(protocols, anchors.as_deref(), identities, sessions).map(Self::from)
    }

    pub fn with_java_keys(
        protocols: i32,
        anchors: Option<JavaAnchors>,
        sessions: &SessionContexts,
    ) -> io::Result<Self> {
        #[cfg(any(windows, target_os = "macos"))]
        let anchors = legacy_anchors(anchors.as_deref())?;
        super::context_with_java_keys(protocols, anchors.as_deref(), sessions).map(Self::from)
    }

    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn backend(&self) -> io::Result<&SslContext> {
        match self.0.as_ref() {
            Source::Ready(context) => Ok(context),
            #[cfg(any(windows, target_os = "macos"))]
            Source::Native {
                protocols,
                anchors,
                sessions,
                backend,
            } => backend
                .get_or_init(|| {
                    let roots = legacy_anchors(anchors.as_deref())?;
                    context_with_sessions(*protocols, roots.as_deref(), &[], sessions.as_ref())
                })
                .as_ref()
                .map_err(|err| io::Error::new(err.kind(), err.to_string())),
        }
    }

    pub fn suites(&self, protocols: i32, supported: bool) -> Result<CipherSuites, ErrorStack> {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let _ = supported;
            Ok(CipherSuites::native(protocols))
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let Source::Ready(context) = self.0.as_ref();
            CipherSuites::available(context, protocols, supported)
        }
    }
}

#[cfg(all(test, any(windows, target_os = "macos")))]
#[test]
fn native_suites_do_not_initialize_callback_backend() {
    use unjw::wasm::archive_runtime::crypto as jca;
    let context = JavaContext::new(jca::TLS_1_2, None, &[], None).unwrap();
    let clone = context.clone();
    assert!(
        !clone
            .suites(jca::TLS_1_2, false)
            .unwrap()
            .names()
            .collect::<Vec<_>>()
            .is_empty()
    );
    let Source::Native { backend, .. } = context.0.as_ref() else {
        panic!()
    };
    assert!(backend.get().is_none());
    assert!(std::ptr::eq(
        context.backend().unwrap(),
        clone.backend().unwrap()
    ));
}

#[cfg(all(test, any(windows, target_os = "macos")))]
#[test]
fn native_suites_keep_explicit_empty_anchors_distinct_from_default_trust() {
    use unjw::wasm::archive_runtime::crypto as jca;
    let roots = JavaAnchors::default();
    let context = JavaContext::new(jca::TLS_1_2, Some(roots.clone()), &[], None).unwrap();
    let Source::Native {
        anchors: Some(shared),
        ..
    } = context.0.as_ref()
    else {
        panic!("explicit empty root set was lost")
    };
    assert!(Arc::ptr_eq(&roots, shared));
    assert_eq!(legacy_anchors(Some(shared)).unwrap().unwrap().len(), 0);
    assert!(legacy_anchors(None).unwrap().is_none());
    assert!(legacy_anchors(Some(&[vec![0]])).is_err());
}
