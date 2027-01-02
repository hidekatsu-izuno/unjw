//! Per-runtime JSSE limits. A connection takes one immutable snapshot before
//! negotiating or consulting the session cache.
use super::HandshakeAlgorithms;
use super::{CipherSuites, certificates};
use openssl::ssl::SslContextRef;
use std::ffi::CString;
use std::{
    io,
    sync::{Arc, RwLock},
};
use unjw::wasm::archive_runtime::{
    crypto as jca,
    tls_algorithms::{GROUPS, LEGACY_SCHEMES, SCHEMES},
};

pub const PROPERTY: &str = "jdk.tls.disabledAlgorithms";

#[derive(Clone, Default)]
pub struct Policy(Arc<RwLock<Arc<Rules>>>);

impl Policy {
    pub fn update(&self, value: &[u16]) {
        let parsed = String::from_utf16(value)
            .ok()
            .and_then(|s| Rules::parse(&s));
        let mut next = parsed.unwrap_or_else(|| Rules {
            invalid: true,
            ..Rules::default()
        });
        let mut current = self.0.write().unwrap_or_else(|e| e.into_inner());
        next.path_checks = current.path_checks.clone();
        next.certificates = Arc::new(next.path_checks.with_tls(&next.tls_checks));
        *current = Arc::new(next);
    }

    pub fn update_certificates(&self, value: &[u16]) {
        let checks = certificates::Checks::parse(value);
        let mut current = self.0.write().unwrap_or_else(|e| e.into_inner());
        let rules = Arc::make_mut(&mut *current);
        rules.certificates = Arc::new(checks.with_tls(&rules.tls_checks));
        rules.path_checks = checks;
    }

    pub fn snapshot(&self) -> Arc<Rules> {
        self.0.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Rules {
    pub certificates: Arc<certificates::Checks>,
    path_checks: certificates::Checks,
    tls_checks: certificates::Checks,
    restrict_groups: bool,
    invalid: bool,
    denied: i32,
    suites: Vec<String>,
    excluded_schemes: Vec<String>,
}

impl Rules {
    fn parse(value: &str) -> Option<Self> {
        let mut result = Self::default();
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(value);
        for entry in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            // OpenJDK 25 treats only '*' specially and preserves the case of
            // literal fragments. Never pass a property to a regex engine.
            if result.tls_checks.add_curve(entry) {
                result.restrict_groups = true;
                continue;
            }
            if entry.contains('*') {
                if !entry.starts_with("TLS_") {
                    return None;
                }
                result.suites.push(entry.to_owned());
                continue;
            }
            let name = entry.to_ascii_uppercase();
            match name.as_str() {
                "TLSV1.2" => result.denied |= jca::TLS_1_2,
                "TLSV1.3" => result.denied |= jca::TLS_1_3,
                // These protocol versions cannot be enabled on this backend.
                "SSLV2" | "SSLV2HELLO" | "SSLV3" | "TLSV1" | "TLSV1.1" | "DTLSV1.0"
                | "DTLSV1.2" => {}
                "ECDH" => result.suites.push("TLS_ECDH_*".to_owned()),
                "MD5WITHRSA" => {
                    result.tls_checks.tls_condition(entry)?;
                    result.excluded_schemes.push("rsa_pkcs1_md5".to_owned());
                }
                s if s.starts_with("DH KEYSIZE ")
                    || s.starts_with("EC KEYSIZE ")
                    || s.starts_with("RSA KEYSIZE ")
                    || s.starts_with("DSA KEYSIZE ") =>
                {
                    if s.contains('&') {
                        return None;
                    }
                    result.tls_checks.tls_condition(entry)?;
                    result.restrict_groups |= s.starts_with("DH ") || s.starts_with("EC ");
                }
                "AES" | "AES_128" | "AES_256" | "GCM" | "CBC" | "CCM" | "CHACHA20" | "POLY1305"
                | "CHACHA20-POLY1305" | "3DES_EDE_CBC" | "RC4" | "DES" | "NULL" | "ANON" => {
                    result.suites.push(name)
                }
                s if s.starts_with("TLS_")
                    && s.len() > 4
                    && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
                {
                    result.suites.push(name)
                }
                s if s.ends_with(" HANDSHAKESIGNATURE") => {
                    let mut terms = s.split_ascii_whitespace();
                    let scheme = terms.next()?;
                    if terms.next()? != "USAGE"
                        || terms.next()? != "HANDSHAKESIGNATURE"
                        || terms.next().is_some()
                    {
                        return None;
                    }
                    if !SCHEMES
                        .iter()
                        .chain(LEGACY_SCHEMES)
                        .any(|item| item.name.eq_ignore_ascii_case(scheme))
                        && scheme != "DSA_SHA1"
                    {
                        return None;
                    }
                    result.excluded_schemes.push(scheme.to_ascii_lowercase());
                }
                // Never silently accept a condition the backend cannot enforce.
                _ => return None,
            }
        }
        Some(result)
    }

    fn allows(&self, suite: &str) -> bool {
        !self.suites.iter().any(|rule| match rule.as_str() {
            "CHACHA20-POLY1305" => suite.contains("_CHACHA20_POLY1305_"),
            "3DES_EDE_CBC" => suite.contains("_3DES_EDE_CBC_"),
            "AES_128" => suite.contains("_AES_128_"),
            "AES_256" => suite.contains("_AES_256_"),
            "RC4" => suite.contains("_RC4_"),
            s if s.starts_with("TLS_") => suite_matches(s, suite),
            s => suite.split('_').any(|part| part.eq_ignore_ascii_case(s)),
        })
    }

    pub fn algorithms(&self, requested: &HandshakeAlgorithms) -> Option<HandshakeAlgorithms> {
        if !self.restrict_groups && self.excluded_schemes.is_empty() {
            return None;
        }
        let mut result = requested.clone();
        if self.restrict_groups {
            let allowed = |token: &str| {
                let (kind, size) = match token {
                    "P-256" | "SecP256r1MLKEM768" => ("EC", 256),
                    "P-384" | "SecP384r1MLKEM1024" => ("EC", 384),
                    "P-521" => ("EC", 521),
                    _ if token.starts_with("ffdhe") => ("DH", token[5..].parse().unwrap_or(0)),
                    _ => return true,
                };
                let curve = match token {
                    "SecP256r1MLKEM768" => "P-256",
                    "SecP384r1MLKEM1024" => "P-384",
                    other => other,
                };
                self.tls_checks.permits_group(kind, size)
                    && (kind != "EC"
                        || self
                            .tls_checks
                            .permits_curve(unjw::java::jar_signing::curve_id(curve)))
            };
            let groups = match &requested.groups {
                Some(names) => names
                    .to_str()
                    .expect("known group names")
                    .split(':')
                    .filter(|name| allowed(name))
                    .collect::<Vec<_>>()
                    .join(":"),
                None => GROUPS
                    .iter()
                    .map(|g| g.openssl)
                    .filter(|name| allowed(name))
                    .collect::<Vec<_>>()
                    .join(":"),
            };
            result.groups = Some(CString::new(groups).expect("known group names").into());
        }
        if self.excluded_schemes.is_empty() {
            return Some(result);
        }
        let allowed = |s: &str| !self.excluded_schemes.iter().any(|x| x == s);
        let schemes = if let Some(schemes) = &requested.schemes {
            schemes
                .to_str()
                .expect("known JSSE names")
                .split(':')
                .filter(|s| allowed(s))
                .collect::<Vec<_>>()
                .join(":")
        } else {
            SCHEMES
                .iter()
                .map(|s| s.name)
                .filter(|s| allowed(s))
                .collect::<Vec<_>>()
                .join(":")
        };
        result.schemes = Some(CString::new(schemes).expect("known JSSE names").into());
        Some(result)
    }

    // Do not widen either the application's choices or the platform defaults.
    pub fn restrict(
        &self,
        context: &SslContextRef,
        enabled: &mut i32,
        ciphers: Option<&CipherSuites>,
    ) -> io::Result<Option<CipherSuites>> {
        self.restrict_using(enabled,ciphers, |mask| Ok(CipherSuites::available(context,mask,false)?))
    }

    #[cfg(any(windows,target_os="macos"))]
    pub fn restrict_native(&self,enabled:&mut i32,ciphers:Option<&CipherSuites>) -> io::Result<Option<CipherSuites>> {
        self.restrict_using(enabled,ciphers, |mask| Ok(CipherSuites::native(mask)))
    }

    fn restrict_using(&self, enabled:&mut i32, ciphers: Option<&CipherSuites>,
        available: impl FnOnce(i32) -> io::Result<CipherSuites>,
    ) -> io::Result<Option<CipherSuites>> {
        if self.invalid {
            return Err(io::Error::other(
                "unsupported jdk.tls.disabledAlgorithms condition",
            ));
        }
        *enabled &= !self.denied;
        if self.suites.is_empty() || *enabled == 0 {
            return Ok(None);
        }
        let mut selected = match ciphers {
            Some(list) => list.clone(),
            None => available(*enabled)?,
        };
        selected.retain(|name| self.allows(name));
        Ok(Some(selected))
    }
}

// Full-name glob match. Consume disjoint literal segments from left to right;
// a wildcard cannot turn a suffix into an unanchored substring.
fn suite_matches(rule: &str, suite: &str) -> bool {
    let Some((prefix, rest)) = rule.split_once('*') else {
        return rule == suite;
    };
    let Some(mut tail) = suite.strip_prefix(prefix) else {
        return false;
    };
    let mut parts = rest.split('*');
    let suffix = parts.next_back().unwrap();
    let Some(body) = tail.strip_suffix(suffix) else {
        return false;
    };
    tail = body;
    for part in parts.filter(|s| !s.is_empty()) {
        let Some((_, remaining)) = tail.split_once(part) else {
            return false;
        };
        tail = remaining;
    }
    true
}

impl Rules {
    // Only legacy signature bans can be verified for both versions. TLS 1.3
    // forbids those signatures. TLS 1.2 needs the actual ServerKeyExchange.
    pub fn supports_native_handshake(&self) -> bool {
        !self.invalid
            && self.excluded_schemes.iter().all(|s| {
                matches!(
                    s.as_str(),
                    "rsa_pkcs1_md5" | "rsa_pkcs1_sha1" | "ecdsa_sha1" | "dsa_sha1"
                )
            })
            && (!self.restrict_groups
                || ([(256, "P-256"), (384, "P-384"), (521, "P-521")]
                    .into_iter()
                    .all(|(size, name)| {
                        self.tls_checks.permits_group("EC", size)
                            && self
                                .tls_checks
                                .permits_curve(unjw::java::jar_signing::curve_id(name))
                    })
                    && [2048, 3072, 4096, 6144, 8192]
                        .into_iter()
                        .all(|size| self.tls_checks.permits_group("DH", size))))
    }

    pub fn native_protocols(&self, requested: i32) -> i32 {
        requested & !self.denied
    }

    #[cfg(any(windows, target_os = "macos", test))]
    pub(crate) fn native_permitted(
        &self,
        protocol: &str,
        suite: &str,
        exchange: Option<(u16, u16)>,
    ) -> bool {
        if !self.supports_native_handshake() || !self.allows(suite) {
            return false;
        }
        match protocol {
            "TLSv1.3" => self.denied & jca::TLS_1_3 == 0,
            "TLSv1.2" if self.denied & jca::TLS_1_2 == 0 => {
                if !self.restrict_groups && self.excluded_schemes.is_empty() {
                    return true;
                }
                let Some((group, scheme)) = exchange else {
                    return false;
                };
                if !suite.starts_with("TLS_ECDHE_") || !matches!(group, 23..=25 | 29 | 30) {
                    return false;
                }
                let name = match scheme {
                    0x0101 => "rsa_pkcs1_md5",
                    0x0201 => "rsa_pkcs1_sha1",
                    0x0203 => "ecdsa_sha1",
                    0x0401 | 0x0501 | 0x0601 | 0x0403 | 0x0503 | 0x0603 | 0x0804..=0x080b => {
                        return true;
                    }
                    _ => return false,
                };
                !self.excluded_schemes.iter().any(|s| s == name)
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn negotiated_suite_and_signature_follow_java_rules() {
        let rules=Rules::parse("MD5withRSA, EC keySize < 224, DH keySize < 1024, TLS_RSA_*, rsa_pkcs1_sha1 usage HandshakeSignature").unwrap();
        let suite = "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256";
        assert!(rules.native_permitted("TLSv1.2", suite, Some((23, 0x0401))));
        assert!(!rules.native_permitted("TLSv1.2", suite, Some((23, 0x0201))));
        assert!(!rules.native_permitted("TLSv1.2", suite, None));
        assert!(!rules.native_permitted("TLSv1.2", suite, Some((19, 0x0401))));
        assert!(rules.native_permitted("TLSv1.3", "TLS_AES_128_GCM_SHA256", None));
        assert!(!Rules::parse("TLS_AES_*").unwrap().native_permitted(
            "TLSv1.3",
            "TLS_AES_128_GCM_SHA256",
            None
        ));
        assert!(
            !Rules::parse("EC keySize < 384")
                .unwrap()
                .supports_native_handshake()
        );
        assert!(!Rules::parse("TLSv1.3").unwrap().native_permitted(
            "TLSv1.3",
            "TLS_AES_128_GCM_SHA256",
            None
        ));
    }
}
