#![cfg(any(windows, target_os = "macos"))]
use unjw_crypto::{identity::SigningIdentity, read_element, rsa::Scheme, sha256};

/// Provisioned only by the dedicated CI step in a disposable account.
#[test]
#[ignore = "requires a temporary OS identity"]
fn sign_with_test_identity() {
    let cert = std::fs::read("../../identity.cer").unwrap();
    let identity = SigningIdentity::open(&cert).unwrap();
    let mut outer = read_element(&mut cert.as_slice(), 0x30).unwrap();
    let mut tbs = read_element(&mut outer, 0x30).unwrap();
    if tbs.first() == Some(&0xa0) {
        read_element(&mut tbs, 0xa0).unwrap();
    }
    for tag in [2, 0x30, 0x30, 0x30, 0x30] {
        read_element(&mut tbs, tag).unwrap();
    }
    let mut spki = read_element(&mut tbs, 0x30).unwrap();
    read_element(&mut spki, 0x30).unwrap();
    let public = read_element(&mut spki, 3)
        .unwrap()
        .strip_prefix(&[0])
        .unwrap();
    let hash = sha256(b"native identity").unwrap();
    for salt in [None, Some(32)] {
        let scheme = Scheme::new("SHA256", salt).unwrap();
        let signature = identity.sign(Some(scheme), &hash).unwrap();
        assert_eq!(scheme.verify(public, &hash, &signature), Some(true));
    }
}
