#![cfg(windows)]

#[test]
#[ignore = "requires temporary OpenJDK DH test data"]
fn java_dh_secret() {
    use unjw_crypto::dh;
    let data = zeroize::Zeroizing::new(
        std::fs::read(std::env::var_os("UNJW_DH_FIXTURE").unwrap()).unwrap(),
    );
    let mut input = data.as_slice();
    let mut next = || {
        let n = u16::from_be_bytes(input[..2].try_into().unwrap()) as usize;
        let (part, rest) = input[2..].split_at(n);
        input = rest;
        part
    };
    let (p, g, y, x, peer) = (next(), next(), next(), next(), next());
    let result = dh::agree(p, g, y, x, peer).unwrap();
    assert!(result.len() == 256 && result.as_slice() == input);
    assert!(dh::agree(p, g, y, x, &[0]).is_none());
    let (other, secret) = dh::generate(p, g).unwrap();
    let left = dh::agree(p, g, y, x, &other).unwrap();
    let right = dh::agree(p, g, &other, &secret, y).unwrap();
    assert!(left == right);
}
