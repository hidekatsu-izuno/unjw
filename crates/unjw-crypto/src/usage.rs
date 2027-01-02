//! X.509 usage checks on an already decoded certificate. Trust and
//! chain validation are separate from end-entity purpose (RFC 5280 §4.2).
use crate::der::{Extension, canonical_field, checked_extensions};

pub const DIGITAL_SIGNATURE: u8 = 0x80;
pub const KEY_ENCIPHERMENT: u8 = 0x20;
pub const KEY_AGREEMENT: u8 = 0x08;
pub const CERT_SIGN: u8 = 0x04;
pub const CRL_SIGN: u8 = 0x02;

const USAGE: &[u8] = b"\x55\x1d\x0f";
const EXTENDED: &[u8] = b"\x55\x1d\x25";
const NETSCAPE: &[u8] = b"\x60\x86\x48\x01\x86\xf8\x42\x01\x01";

fn bits(mut der: &[u8]) -> Option<u8> {
    let (&unused, value) = canonical_field(&mut der, 3)?.split_first()?;
    if !der.is_empty() || unused > 7 || value.last()? & ((1u8 << unused) - 1) != 0 {
        return None;
    }
    value.first().copied()
}

fn extended(mut der: &[u8], client: bool) -> Option<bool> {
    let mut list = canonical_field(&mut der, 0x30)?;
    if !der.is_empty() || list.is_empty() {
        return None;
    }
    let mut found = false;
    while !list.is_empty() {
        let purpose = canonical_field(&mut list, 6)?;
        found |= match purpose {
            b"\x55\x1d\x25\x00" => true, // anyExtendedKeyUsage
            b"\x2b\x06\x01\x05\x05\x07\x03\x02" => client,
            b"\x2b\x06\x01\x05\x05\x07\x03\x01"
            | b"\x2b\x06\x01\x04\x01\x82\x37\x0a\x03\x03"
            | b"\x60\x86\x48\x01\x86\xf8\x42\x04\x01" => !client,
            _ => false,
        };
    }
    Some(found)
}

#[derive(Default)]
struct Uses {
    key: Option<(u8, bool)>,
    extended: Option<bool>,
    netscape: Option<u8>,
}

fn parse(mut list: &[u8], tls_client: Option<bool>) -> Option<Uses> {
    let mut uses = Uses::default();
    while !list.is_empty() {
        let ext = Extension::next(&mut list)?;
        match ext.oid {
            USAGE => {
                if uses.key.is_some() {
                    return None;
                }
                uses.key = Some((bits(ext.value)?, ext.critical));
            }
            EXTENDED if tls_client.is_some() => {
                if uses.extended.is_some() {
                    return None;
                }
                uses.extended = Some(extended(ext.value, tls_client?)?);
            }
            NETSCAPE if tls_client.is_some() => {
                if uses.netscape.is_some() {
                    return None;
                }
                uses.netscape = Some(bits(ext.value)?);
            }
            _ => {}
        }
    }
    Some(uses)
}

pub fn can_verify(der: &[u8]) -> bool {
    checked_extensions(der)
        .and_then(|list| parse(list, None))
        .is_some_and(|usage| {
            usage
                .key
                .is_none_or(|(flags, critical)| !critical || flags & DIGITAL_SIGNATURE != 0)
        })
}

pub fn allows_key(der: &[u8], mask: u8, absent: bool) -> bool {
    checked_extensions(der)
        .and_then(|list| parse(list, None))
        .is_some_and(|usage| usage.key.map_or(absent, |(flags, _)| flags & mask != 0))
}

pub fn tls_peer(der: &[u8], auth: &str, client: bool) -> bool {
    let required = if client {
        DIGITAL_SIGNATURE
    } else {
        match auth {
            "RSA" => KEY_ENCIPHERMENT,
            "DH_DSS" | "DH_RSA" | "ECDH_ECDSA" | "ECDH_RSA" => KEY_AGREEMENT,
            "DHE_DSS" | "DHE_RSA" | "ECDHE_ECDSA" | "ECDHE_RSA" | "RSA_EXPORT" | "UNKNOWN" => {
                DIGITAL_SIGNATURE
            }
            _ => return false,
        }
    };
    let Some(usage) = checked_extensions(der).and_then(|list| parse(list, Some(client))) else {
        return false;
    };
    usage.key.is_none_or(|(flags, _)| flags & required != 0)
        && usage.extended != Some(false)
        && usage
            .netscape
            .is_none_or(|flags| flags & (if client { 0x80 } else { 0x40 }) != 0)
}

/// Only route ordinary PKIX paths through the platform shortcut. Policy
/// processing, name constraints, and unfamiliar extensions stay on the
/// detailed validator. Duplicate extension identifiers are never eligible.
pub fn ordinary_path_certificate(der: &[u8]) -> bool {
    let Some(mut list) = checked_extensions(der) else {
        return false;
    };
    let mut seen = 0u64;
    while !list.is_empty() {
        let Some(ext) = Extension::next(&mut list) else {
            return false;
        };
        let [85, 29, id @ (14 | 15 | 17 | 19 | 35 | 37)] = ext.oid else {
            return false;
        };
        let bit = 1u64 << *id;
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
    }
    true
}

/// Java X509Certificate metadata follows the extension types registered by
/// OpenJDK's OIDMap. Path validation still enforces its own supported set.
pub fn unsupported_critical(der: &[u8]) -> bool {
    let Some(mut list) = checked_extensions(der) else {
        return true;
    };
    while !list.is_empty() {
        let Some(ext) = Extension::next(&mut list) else {
            return true;
        };
        if ext.critical
            && !matches!(ext.oid,
                [85,29,14..=21 | 27..=33 | 35..=37 | 46 | 54]
                | NETSCAPE
                | [43,6,1,5,5,7,1,1 | 11] // authority/subject info access
                | [43,6,1,5,5,7,48,1,5] // OCSP no-check
            )
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::der::der;

    fn ext(oid: &[u8], value: &[u8]) -> Vec<u8> {
        der(0x30, &[der(6, oid), der(1, &[255]), der(4, value)].concat())
    }
    fn cert(list: &[u8]) -> Vec<u8> {
        let mut fields = vec![2, 1, 1, 48, 0, 48, 0, 48, 0, 48, 0, 48, 0];
        if !list.is_empty() {
            fields.extend(der(0xa3, &der(48, list)));
        }
        der(48, &der(48, &fields))
    }

    #[test]
    fn ordinary_path_excludes_policy_constraints_and_duplicates() {
        let usage = ext(USAGE, &[3, 2, 7, 128]);
        assert!(ordinary_path_certificate(&cert(&usage)));
        assert!(!ordinary_path_certificate(&cert(&usage.repeat(2))));
        for id in [30, 32, 33, 36, 54, 99] {
            assert!(!ordinary_path_certificate(&cert(&ext(
                &[85, 29, id],
                &[48, 0]
            ))));
        }
        assert!(!ordinary_path_certificate(&[48, 0]));
    }

    #[test]
    fn critical_extension_metadata() {
        assert!(!unsupported_critical(&cert(&ext(USAGE, &[3, 2, 7, 128]))));
        assert!(unsupported_critical(&cert(&ext(&[42, 3, 4], &[5, 0]))));
        assert!(!unsupported_critical(&cert(&[])));
    }

    #[test]
    fn absent_duplicate_and_invalid_usage() {
        let absent = cert(&[]);
        assert!(can_verify(&absent));
        assert!(allows_key(&absent, CERT_SIGN, true));
        assert!(!allows_key(&absent, CRL_SIGN, false));
        let ku = ext(USAGE, &[3, 2, 1, CRL_SIGN]);
        assert!(allows_key(&cert(&ku), CRL_SIGN, false));
        assert!(!can_verify(&cert(&ku)));
        assert!(!can_verify(&cert(&ku.repeat(2))));
        assert!(!can_verify(&cert(&ext(USAGE, &[3, 2, 7, 129]))));
        assert!(!can_verify(&absent[..5]));
    }

    #[test]
    fn tls_requires_matching_key_and_extended_purposes() {
        let key = ext(USAGE, &[3, 2, 7, DIGITAL_SIGNATURE]);
        let server = ext(EXTENDED, &[48, 10, 6, 8, 43, 6, 1, 5, 5, 7, 3, 1]);
        let leaf = cert(&[key, server].concat());
        assert!(tls_peer(&leaf, "ECDHE_RSA", false));
        assert!(!tls_peer(&leaf, "RSA", false));
        assert!(!tls_peer(&leaf, "RSA", true));
        let client = cert(&ext(EXTENDED, &[48, 10, 6, 8, 43, 6, 1, 5, 5, 7, 3, 2]));
        assert!(tls_peer(&client, "RSA", true));
        assert!(!tls_peer(&client, "ECDHE_RSA", false));
        let ns = cert(&ext(NETSCAPE, &[3, 2, 6, 64]));
        assert!(tls_peer(&ns, "RSA", false));
        assert!(!tls_peer(&ns, "RSA", true));
    }
}
