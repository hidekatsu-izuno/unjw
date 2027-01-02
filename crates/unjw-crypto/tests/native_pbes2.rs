#![cfg(any(windows, target_os = "macos"))]

#[test]
#[ignore = "requires the OpenJDK PBES2 fixture"]
fn java_pbes2() {
    use unjw_crypto::pbes2::{decrypt, encrypt};
    let encoded = std::fs::read("../../java.pbe").unwrap();
    let data = decrypt(&encoded, b"test-only").unwrap();
    assert_eq!(data.as_slice(), &[42; 81]);
    std::fs::write("../../native.pbe", encrypt(&data, b"test-only").unwrap()).unwrap();
}
