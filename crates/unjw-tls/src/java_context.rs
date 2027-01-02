//! Shared JSSE configuration. Ordinary clients on Windows and macOS need
//! no SSL_CTX. Materialize the callback/server backend only when selected.
use super::{CipherSuites, Identity, SessionContexts, context_with_sessions};
use openssl::{error::ErrorStack, ssl::SslContext, x509::X509};
use std::{io, sync::Arc};

#[derive(Clone)]
pub struct JavaContext(Arc<Source>);

enum Source {
    Ready(SslContext),
    #[cfg(any(windows, target_os = "macos"))]
    Native {
        protocols: i32,
        anchors: Option<Vec<X509>>,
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
        anchors: Option<&[X509]>,
        identities: &[Identity],
        sessions: Option<&SessionContexts>,
    ) -> io::Result<Self> {
        #[cfg(any(windows, target_os = "macos"))]
        if identities.is_empty() {
            return Ok(Self(Arc::new(Source::Native {
                protocols,
                anchors: anchors.map(<[X509]>::to_vec),
                sessions: sessions.cloned(),
                backend: Default::default(),
            })));
        }
        context_with_sessions(protocols, anchors, identities, sessions).map(Self::from)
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
                    context_with_sessions(*protocols, anchors.as_deref(), &[], sessions.as_ref())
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
