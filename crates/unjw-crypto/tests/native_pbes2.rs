#![cfg(any(windows, target_os = "macos"))]

#[test]
#[ignore = "requires the OpenJDK PBES2 fixture"]
fn java_pbes2() {
    use unjw_crypto::pbes2::{decrypt, encrypt};
    use unjw_crypto::pfx;
    let store = std::fs::read("../../java.p12").unwrap();
    let pass = Some("test-only");
    let bags = pfx::read(&store, pass).unwrap();
    assert_eq!(bags.len(), 2);
    assert!(matches!(
        pfx::read(&store, Some("wrong")),
        Err(pfx::Error::Password)
    ));
    let keys = unjw_crypto::read_element(&mut bags[0].as_slice(), 0x30).unwrap();
    let certs = unjw_crypto::read_element(&mut bags[1].as_slice(), 0x30).unwrap();
    let encoded = pfx::write(keys, certs, pass).unwrap();
    assert!(pfx::read(&encoded, pass).unwrap() == bags);
    std::fs::write("../../native.p12", &encoded).unwrap();
    let encoded = std::fs::read("../../java.pbe").unwrap();
    let data = decrypt(&encoded, b"test-only").unwrap();
    assert_eq!(data.as_slice(), &[42; 81]);
    std::fs::write("../../native.pbe", encrypt(&data, b"test-only").unwrap()).unwrap();
}
