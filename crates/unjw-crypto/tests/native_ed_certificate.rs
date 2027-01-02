#![cfg(target_os = "macos")]

use unjw_crypto::certificate::Certificate;

#[test]
#[ignore = "requires an ephemeral self-signed OpenJDK Ed25519 certificate"]
fn verify_ed25519_certificate() {
    let mut der = std::fs::read("../../ed.cer").unwrap();
    let cert = Certificate::parse(&der).unwrap();
    assert!(cert.issued_by(&cert));
    *der.last_mut().unwrap() ^= 1;
    let changed = Certificate::parse(&der).unwrap();
    assert!(!changed.issued_by(&changed));
}
