use std::sync::LazyLock;

#[cfg(not(any(windows, target_os = "macos")))]
use foreign_types::ForeignType;
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{AlpnError, Ssl, SslContextBuilder, SslContextRef, SslRef},
};
#[cfg(not(any(windows, target_os = "macos")))]
use openssl::{ssl::SslCipher, stack::Stack};
use unjw::wasm::archive_runtime::crypto as jca;

#[cfg(not(any(windows, target_os = "macos")))]
unsafe extern "C" {
    fn SSL_get1_supported_ciphers(
        ssl: *mut openssl_sys::SSL,
    ) -> *mut openssl_sys::stack_st_SSL_CIPHER;
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CipherSuites(Vec<CipherSuite>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CipherSuite {
    standard: &'static str,
    openssl: &'static str,
    version: i32,
}

impl CipherSuites {
    #[cfg(any(windows, target_os = "macos"))]
    pub fn available(
        _context: &SslContextRef,
        enabled: i32,
        _supported: bool,
    ) -> Result<Self, ErrorStack> {
        Ok(Self::native(enabled))
    }

    // Only expose suites whose negotiated metadata the native record and HTTP
    // adapters can represent. OS policy and Java constraints may narrow this set.
    #[cfg(any(windows, target_os = "macos"))]
    pub fn native(enabled: i32) -> Self {
        const SUITES: &[(u16, &str, i32)] = &[
            (0x1302, "", jca::TLS_1_3),
            (0x1301, "", jca::TLS_1_3),
            (0x1303, "", jca::TLS_1_3),
            (0xc02c, "ECDHE-ECDSA-AES256-GCM-SHA384", jca::TLS_1_2),
            (0xc030, "ECDHE-RSA-AES256-GCM-SHA384", jca::TLS_1_2),
            (0xc02b, "ECDHE-ECDSA-AES128-GCM-SHA256", jca::TLS_1_2),
            (0xc02f, "ECDHE-RSA-AES128-GCM-SHA256", jca::TLS_1_2),
            #[cfg(windows)]
            (0xcca9, "ECDHE-ECDSA-CHACHA20-POLY1305", jca::TLS_1_2),
            #[cfg(windows)]
            (0xcca8, "ECDHE-RSA-CHACHA20-POLY1305", jca::TLS_1_2),
        ];
        Self(
            SUITES
                .iter()
                .filter_map(|&(id, legacy, version)| {
                    if enabled & version == 0 {
                        return None;
                    }
                    let standard = unjw_net::records::suite_name(id).ok()?;
                    Some(CipherSuite {
                        standard,
                        openssl: if legacy.is_empty() { standard } else { legacy },
                        version,
                    })
                })
                .collect(),
        )
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn available(
        context: &SslContextRef,
        enabled: i32,
        supported: bool,
    ) -> Result<Self, ErrorStack> {
        if enabled == 0 {
            return Ok(Self(Vec::new()));
        }
        let mut ssl = Ssl::new(context)?;
        ssl.set_connect_state();
        super::protocols(&mut ssl, enabled)?;
        if supported {
            ssl.set_cipher_list("ALL:!aNULL:!eNULL:!PSK:!SRP")?;
            ssl.set_ciphersuites(concat!(
                "TLS_AES_256_GCM_SHA384:TLS_AES_128_GCM_SHA256:",
                "TLS_CHACHA20_POLY1305_SHA256:TLS_AES_128_CCM_SHA256:TLS_AES_128_CCM_8_SHA256"
            ))?;
        }
        // SAFETY: OpenSSL returns an owned stack of borrowed, immutable cipher descriptors.
        // Stack<SslCipher> frees the container. SslCipher has no element destructor.
        let ciphers = unsafe { SSL_get1_supported_ciphers(ssl.as_ptr()) };
        if ciphers.is_null() {
            return Ok(Self(Vec::new()));
        }
        // SAFETY: The checked stack is owned and cipher elements have no destructor.
        let ciphers = unsafe { Stack::<SslCipher>::from_ptr(ciphers) };
        Ok(Self(
            ciphers
                .iter()
                .filter_map(|cipher| {
                    Some(CipherSuite {
                        standard: cipher.standard_name()?,
                        openssl: cipher.name(),
                        version: if cipher.version() == "TLSv1.3" {
                            jca::TLS_1_3
                        } else {
                            jca::TLS_1_2
                        },
                    })
                })
                .collect(),
        ))
    }

    pub fn select(&self, names: &[Option<String>]) -> Option<Self> {
        names
            .iter()
            .map(|name| {
                let name = name.as_deref()?;
                self.0
                    .iter()
                    .find(|cipher| cipher.standard == name)
                    .copied()
            })
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.iter().map(|cipher| cipher.standard)
    }

    pub(super) fn retain(&mut self, mut allowed: impl FnMut(&str) -> bool) {
        self.0.retain(|suite| allowed(suite.standard));
    }

    pub fn disable_dhe(&mut self) {
        self.0
            .retain(|suite| !suite.standard.starts_with("TLS_DHE_"));
    }

    pub fn protocols(&self) -> i32 {
        self.0
            .iter()
            .fold(0, |versions, suite| versions | suite.version)
    }

    pub fn apply(&self, ssl: &mut SslRef, protocols: i32) -> Result<(), ErrorStack> {
        let list = |version| {
            self.0
                .iter()
                .filter(|suite| suite.version == version)
                .map(|suite| suite.openssl)
                .collect::<Vec<_>>()
                .join(":")
        };
        if protocols & jca::TLS_1_2 != 0 {
            ssl.set_cipher_list(&list(jca::TLS_1_2))?;
        }
        if protocols & jca::TLS_1_3 != 0 {
            ssl.set_ciphersuites(&list(jca::TLS_1_3))?;
        }
        Ok(())
    }
}

static ALPN: LazyLock<Result<Index<Ssl, Vec<u8>>, ErrorStack>> = LazyLock::new(Ssl::new_ex_index);

#[derive(Clone, Default)]
pub struct ApplicationProtocols(Vec<String>);

impl ApplicationProtocols {
    pub fn new(values: Vec<String>) -> Self {
        Self(values)
    }

    pub fn encode(&self) -> Option<Vec<u8>> {
        let mut wire = Vec::new();
        for value in &self.0 {
            let start = wire.len();
            wire.push(0);
            wire.extend(
                value
                    .chars()
                    .map(|unit| u8::try_from(u32::from(unit)).unwrap_or(b'?')),
            );
            let count = wire.len() - start - 1;
            if count == 0 || wire.len() > u16::MAX as usize - 2 {
                return None;
            }
            wire[start] = u8::try_from(count).ok()?;
        }
        Some(wire)
    }

    pub fn configure(ssl: &mut SslRef, client: bool, wire: Vec<u8>) -> Result<(), ErrorStack> {
        if wire.is_empty() {
            return Ok(());
        }
        if client {
            ssl.set_alpn_protos(&wire)?;
        } else {
            ssl.set_ex_data(*ALPN.as_ref().map_err(Clone::clone)?, wire);
        }
        Ok(())
    }
}

pub(super) fn configure_server_alpn(context: &mut SslContextBuilder) -> Result<(), ErrorStack> {
    let index = *ALPN.as_ref().map_err(Clone::clone)?;
    context.set_alpn_select_callback(move |ssl, offered| {
        if let Some(selection) = super::alpn::select(ssl, offered) {
            return selection;
        }
        let Some(protocols) = ssl.ex_data(index) else {
            return Err(AlpnError::NOACK);
        };
        for candidate in protocols_in(protocols) {
            if let Some(selected) = protocols_in(offered).find(|protocol| *protocol == candidate) {
                return Ok(selected);
            }
        }
        Err(AlpnError::ALERT_FATAL)
    });
    Ok(())
}

pub(super) fn protocols_in(mut wire: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        let (&length, rest) = wire.split_first()?;
        let (protocol, remaining) = rest.split_at_checked(usize::from(length))?;
        wire = remaining;
        Some(protocol)
    })
}

#[cfg(all(test, any(windows, target_os = "macos")))]
#[test]
fn native_suites_exclude_unavailable_protocols() {
    let tls12 = CipherSuites::native(jca::TLS_1_2);
    let tls13 = CipherSuites::native(jca::TLS_1_3);
    assert!(
        tls12
            .names()
            .any(|n| n == "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256")
    );
    assert!(tls13.names().any(|n| n == "TLS_AES_128_GCM_SHA256"));
    assert_eq!(tls12.protocols(), jca::TLS_1_2);
    assert_eq!(tls13.protocols(), jca::TLS_1_3);
    assert!(!tls12.names().any(|n| tls13.names().any(|other| n == other)));
    assert_eq!(CipherSuites::native(0).names().count(), 0);
}
