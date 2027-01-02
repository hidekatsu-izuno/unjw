#![cfg(windows)]
#[test]
fn cng_rejects_unavailable_truncated_sha512() {
    assert!(
        unjw_crypto::Digest::open(unjw_host_abi::crypto::HMAC, "HmacSHA512/224", |_| None)
            .is_none()
    );
}
