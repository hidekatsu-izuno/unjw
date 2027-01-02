#![cfg(any(windows, target_os = "macos"))]

#[test]
#[ignore = "requires the OpenJDK PBES2 fixture"]
fn java_pbes2() {
    use unjw_crypto::pbes2::{decrypt, encrypt};
    use unjw_crypto::pfx;
    let store = std::fs::read("../../java.p12").unwrap();
    assert!(pfx::matches(&store));
    assert!(!pfx::matches(&store[..store.len() - 1]));
    assert!(!pfx::matches(&[store.as_slice(), &[0]].concat()));
    assert!(!pfx::matches(&[0x30, 3, 2, 1, 3]));
    let pass = Some("test-only");
    let bags = pfx::read(&store, pass).unwrap();
    assert_eq!(bags.len(), 2);
    assert!(matches!(
        pfx::read(&store, Some("wrong")),
        Err(pfx::Error::Password)
    ));
    let keys = unjw_crypto::read_element(&mut bags[0].as_slice(), 0x30).unwrap();
    let certs = unjw_crypto::read_element(&mut bags[1].as_slice(), 0x30).unwrap();
    let key = pfx::bags::Bag::next(&mut &*keys).unwrap();
    assert_eq!(key.kind, 2);
    assert!(!key.attributes.is_empty());
    let pkcs8 = decrypt(key.value, b"test-only").unwrap();
    let wrapped = encrypt(&pkcs8, b"test-only").unwrap();
    let new_key = pfx::bags::encode(2, &wrapped, key.attributes);
    let cert = pfx::bags::Bag::next(&mut &*certs).unwrap();
    let new_cert = pfx::bags::certificate(cert.certificate().unwrap(), cert.attributes);
    assert_eq!(new_cert, certs);
    let encoded = pfx::write(&new_key, &new_cert, pass).unwrap();
    assert!(pfx::read(&encoded, pass).unwrap()[1] == bags[1]);
    std::fs::write("../../native.p12", &encoded).unwrap();
    let encoded = std::fs::read("../../java.pbe").unwrap();
    let data = decrypt(&encoded, b"test-only").unwrap();
    assert_eq!(data.as_slice(), &[42; 81]);
    std::fs::write("../../native.pbe", encrypt(&data, b"test-only").unwrap()).unwrap();
}
