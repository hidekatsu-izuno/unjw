//! Shared OpenJDK property fragments. Keep only the version-dependent
//! additions separate. No JDK installation is consulted at runtime.
use super::{Settings, certificates, policy};
use unjw::java::jar_signing::DISABLED_CURVES;

pub(super) const CURVES: &str = "jdk.disabled.namedCurves";

pub(super) fn install(settings: &mut Settings, release: i32) {
    let mut tls = String::from("SSLv3, TLSv1, TLSv1.1, ");
    if release != 8 {
        tls.push_str("DTLSv1.0, ");
    }
    tls.push_str(
        "RC4, DES, MD5withRSA, DH keySize < 1024, EC keySize < 224, 3DES_EDE_CBC, anon, NULL, ECDH",
    );
    if matches!(release, 11 | 17 | 25) {
        tls.push_str(", TLS_RSA_*, rsa_pkcs1_sha1 usage HandshakeSignature, ecdsa_sha1 usage HandshakeSignature, dsa_sha1 usage HandshakeSignature");
    }
    let named = release <= 11;
    if named {
        settings.values.insert(
            CURVES.encode_utf16().collect(),
            DISABLED_CURVES.encode_utf16().collect(),
        );
    }
    for (key, value) in [
        (policy::PROPERTY, tls.as_str()),
        (
            certificates::PROPERTY,
            "MD2, MD5, SHA1 jdkCA & usage TLSServer, RSA keySize < 1024, DSA keySize < 1024, EC keySize < 224, SHA1 usage SignedJAR & denyAfter 2019-01-01",
        ),
        (
            certificates::JAR_PROPERTY,
            "MD2, MD5, RSA keySize < 1024, DSA keySize < 1024, SHA1 denyAfter 2019-01-01",
        ),
    ] {
        let suffix = if named {
            ", include jdk.disabled.namedCurves"
        } else {
            ""
        };
        settings.values.insert(
            key.encode_utf16().collect(),
            value.encode_utf16().chain(suffix.encode_utf16()).collect(),
        );
    }
}
