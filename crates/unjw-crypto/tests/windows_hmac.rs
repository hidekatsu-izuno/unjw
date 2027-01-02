#![cfg(windows)]
use unjw_crypto::Digest;
use unjw_host_abi::crypto as jca;

#[test]
fn hmac_rfc4231_reuse_reset_and_rekey() {
    let (len, mut mac) = Digest::open(jca::HMAC, "HmacSHA256", |_| None).unwrap();
    assert_eq!(len, 32);
    assert_eq!(mac.update(b"x"), jca::UNINITIALIZED);
    assert_eq!(mac.finish(), (jca::UNINITIALIZED, None));
    assert_eq!(mac.init(&[0x0b; 20]), jca::OK);
    assert!(mac.try_clone_hash().is_none());
    for _ in 0..2 {
        assert_eq!(mac.update(b"discard"), jca::OK);
        assert_eq!(mac.reset(), jca::OK);
        assert_eq!(mac.update(b"Hi "), jca::OK);
        assert_eq!(mac.update(b"There"), jca::OK);
        let (status, bytes) = mac.finish();
        assert_eq!(status, jca::OK);
        assert_eq!(
            bytes
                .unwrap()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }
    assert_eq!(mac.init(b"Jefe"), jca::OK);
    assert_eq!(mac.update(b"what do ya want for nothing?"), jca::OK);
    assert_eq!(
        mac.finish()
            .1
            .unwrap()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    assert!(Digest::open(jca::HMAC, "HmacUnknown", |_| None).is_none());
}
