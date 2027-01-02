#![cfg(target_os = "macos")]

use unjw_crypto::certificate::Certificate;

#[test]
#[ignore = "requires an ephemeral self-signed OpenJDK Ed25519 certificate"]
fn verify_ed25519_certificate() {
    let mut der = std::fs::read("../../ed.cer").unwrap();
    let cert = Certificate::parse(&der).unwrap();
    assert!(cert.issued_by(&cert));
    assert_eq!(cert.java_version(), Some(3));
    assert_eq!(cert.verify_spki(cert.subject_public_key_info), Some(true));
    *der.last_mut().unwrap() ^= 1;
    let changed = Certificate::parse(&der).unwrap();
    assert!(!changed.issued_by(&changed));
}
