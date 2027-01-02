#![cfg(any(windows, target_os = "macos"))]
use unjw_crypto::{
    hash,
    rsa::{Scheme, generate},
};
#[test]
fn rsa_pkcs1_and_pss() {
    let pair = generate(2048).unwrap();
    let (n, e) = unjw_crypto::rsa::public_components(&pair.public).unwrap();
    assert_eq!(unjw_crypto::rsa::public_der(n, e).unwrap(), pair.public);
    assert!(unjw_crypto::rsa::public_components(&pair.private).is_none());
    assert!(unjw_crypto::rsa::public_der(&[], e).is_none());
    for (name, size) in [("SHA256", 32), ("SHA384", 48), ("SHA512", 64)] {
        let digest = hash(name, &[b"native signature"]).unwrap();
        for salt in [None, Some(size)] {
            let scheme = Scheme::new(name, salt).unwrap();
            let mut sig = scheme.sign(&pair.private, &digest).unwrap();
            assert_eq!(sig.len(), 256);
            assert_eq!(scheme.verify(&pair.public, &digest, &sig), Some(true));
            sig[21] ^= 1;
            assert_eq!(scheme.verify(&pair.public, &digest, &sig), Some(false));
            assert!(scheme.sign(&pair.public, &digest).is_none());
            assert!(scheme.sign(&pair.private, &digest[..10]).is_none());
        }
    }
}
