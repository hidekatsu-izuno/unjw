#![cfg(any(windows, target_os = "macos"))]
use unjw_crypto::{ec, hash};
#[test]
fn ec_uses_x963_and_fixed_width_shared_secrets() {
    for (bits, hash_name) in [(256, "SHA256"), (384, "SHA384"), (521, "SHA512")] {
        let n = ec::width(bits).unwrap();
        let one = ec::generate(bits).unwrap();
        let two = ec::generate(bits).unwrap();
        let a = &one[..1 + 2 * n];
        let b = &two[..1 + 2 * n];
        assert!(ec::accepts_public(a));
        assert!(!ec::accepts_public(&a[1..]));
        assert!(!ec::accepts_public(&one));
        let shared = ec::agree(&one, b).unwrap();
        assert_eq!(shared.len(), n);
        assert_eq!(shared, ec::agree(&two, a).unwrap());
        let digest = hash(hash_name, &[b"native EC"]).unwrap();
        let raw = ec::sign_p1363(&one, &digest).unwrap();
        assert_eq!(raw.len(), 2 * n);
        assert_eq!(ec::verify_p1363(a, &digest, &raw), Some(true));
        assert_eq!(ec::verify_p1363(b, &digest, &raw), Some(false));
        assert_eq!(ec::verify_p1363(a, &digest, &raw[1..]), Some(false));
        assert_eq!(ec::verify_p1363(a, &digest, &vec![0; n * 2]), Some(false));
        let signature = ec::sign(&one, &digest).unwrap();
        assert_eq!(ec::verify(a, &digest, &signature), Some(true));
        assert_eq!(ec::verify(b, &digest, &signature), Some(false));
        assert!(ec::agree(&one, &b[1..]).is_none());
        assert!(ec::sign(a, &digest).is_none());
    }
}

// RFC 5903 section 8.1. Agreement round trips alone cannot detect byte order.
#[test]
fn ecdh_matches_rfc5903() {
    fn bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|n| u8::from_str_radix(&text[n..n + 2], 16).unwrap())
            .collect()
    }
    let initiator = bytes(concat!(
        "04",
        "DAD0B65394221CF9B051E1FECA5787D098DFE637FC90B9EF945D0C3772581180",
        "5271A0461CDB8252D61F1C456FA3E59AB1F45B33ACCF5F58389E0577B8990BB3",
        "C88F01F510D9AC3F70A292DAA2316DE544E9AAB8AFE84049C62A9C57862D1433"
    ));
    let peer = bytes(concat!(
        "04",
        "D12DFB5289C8D4F81208B70270398C342296970A0BCCB74C736FC7554494BF63",
        "56FBF3CA366CC23E8157854C13C58D6AAC23F046ADA30F8353E74F33039872AB"
    ));
    let expected = bytes("D6840F6B42F6EDAFD13116E0E12565202FEF8E9ECE7DCE03812464D04B9442DE");
    assert_eq!(ec::agree(&initiator, &peer).unwrap().as_slice(), expected);
}
