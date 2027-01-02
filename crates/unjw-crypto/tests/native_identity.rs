#![cfg(any(windows, target_os = "macos"))]
use unjw_crypto::{
    certificate::{Certificate, PublicKey},
    identity::SigningIdentity,
    rsa::Scheme,
    sha256,
};

/// Provisioned only by the dedicated CI step in a disposable account.
#[test]
#[ignore = "requires a temporary OS identity"]
fn sign_with_test_identity() {
    let cert = std::fs::read("../../identity.cer").unwrap();
    let identity = SigningIdentity::open(&cert).unwrap();
    assert_eq!(identity.algorithm(), "RSA");
    assert_eq!(identity.bits(), 2048);
    assert!(identity.sign_p1363(&[0; 32]).is_none());
    assert_eq!(identity.certificate(), cert);
    let PublicKey::Rsa(public, _, false) = Certificate::parse(&cert).unwrap().key().unwrap() else {
        panic!("expected RSA")
    };
    let spki = unjw_crypto::java_keys::Kind::Rsa.spki(public).unwrap();
    check_certificate(&cert, spki);
    assert!(identity.sign(None, &[0; 32]).is_none());
    let mut trailing = cert.clone();
    trailing.push(0);
    assert!(SigningIdentity::open(&trailing).is_none());
    let hash = sha256(b"native identity").unwrap();
    for salt in [None, Some(32)] {
        let scheme = Scheme::new("SHA256", salt).unwrap();
        let signature = identity.sign(Some(scheme), &hash).unwrap();
        assert_eq!(scheme.verify(public, &hash, &signature), Some(true));
    }
}

#[test]
#[ignore = "requires a temporary OS EC identity"]
fn sign_ec_with_test_identity() {
    let cert = std::fs::read("../../identity-ec.cer").unwrap();
    let identity = SigningIdentity::open(&cert).unwrap();
    assert_eq!(identity.algorithm(), "EC");
    let PublicKey::Ec(public, 256) = Certificate::parse(&cert).unwrap().key().unwrap() else {
        panic!("expected EC P-256");
    };
    let spki = unjw_crypto::java_keys::Kind::Ec(32).spki(public).unwrap();
    check_certificate(&cert, spki);
    let hash = sha256(b"native EC identity").unwrap();
    assert!(
        identity
            .sign(Some(Scheme::new("SHA256", None).unwrap()), &hash)
            .is_none()
    );
    assert_eq!(identity.bits(), 256);
    assert_eq!(identity.sign_p1363(&hash).unwrap().len(), 64);
    let signature = identity.sign(None, &hash).unwrap();
    assert_eq!(
        unjw_crypto::ec::verify(public, &hash, &signature),
        Some(true)
    );
}

fn check_certificate(cert: &[u8], mut spki: Vec<u8>) {
    let original = Certificate::parse(cert).unwrap();
    use unjw_host_abi::crypto::certificate_verify as status;
    assert_eq!(original.verify_spki(&spki), Some(true));
    assert_eq!(original.verify_java(&spki), status::OK);
    let mut modified = cert.to_vec();
    *modified.last_mut().unwrap() ^= 1;
    assert_ne!(
        Certificate::parse(&modified).unwrap().verify_spki(&spki),
        Some(true)
    );
    spki.push(0);
    assert_eq!(original.verify_spki(&spki), None);
    assert_eq!(original.verify_java(&spki), status::KEY);
}
