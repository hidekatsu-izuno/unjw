#![cfg(any(windows, target_os = "macos"))]
use unjw_crypto::aes::Blocks;
use unjw_host_abi::crypto::cipher as jce;

#[test]
fn aes_nist_blocks() {
    for (iv, expected) in [
        (
            None,
            [
                0x66, 0xe9, 0x4b, 0xd4, 0xef, 0x8a, 0x2c, 0x3b, 0x88, 0x4c, 0xfa, 0x59, 0xca, 0x34,
                0x2b, 0x2e,
            ],
        ),
        (
            Some([0; 16]),
            [
                0x66, 0xe9, 0x4b, 0xd4, 0xef, 0x8a, 0x2c, 0x3b, 0x88, 0x4c, 0xfa, 0x59, 0xca, 0x34,
                0x2b, 0x2e,
            ],
        ),
    ] {
        let mut cipher = Blocks::new(iv, true, false);
        assert_eq!(
            cipher
                .transfer(&[0; 16], &[0; 16], true, 16, false)
                .unwrap()
                .as_slice(),
            expected
        );
        assert_eq!(
            cipher
                .transfer(&[0; 16], &[0; 15], true, 16, false)
                .unwrap_err(),
            jce::BLOCK
        );
    }
}
#[test]
fn aes_split_padding_retry_and_reuse() {
    for iv in [Some([9; 16]), None] {
        for key_len in [16, 24, 32] {
            let key = vec![3; key_len];
            let mut enc = Blocks::new(iv, true, true);
            let mut dec = Blocks::new(iv, false, true);
            for len in [0, 1, 15, 16, 17, 31, 32, 37, 4097] {
                let msg = vec![7; len];
                let expected = enc.transfer(&key, &msg, true, len + 16, false).unwrap();
                let mut ciphertext = Vec::new();
                for chunk in msg.chunks(13) {
                    ciphertext
                        .extend_from_slice(&enc.transfer(&key, chunk, false, 32, false).unwrap());
                }
                ciphertext.extend_from_slice(&enc.transfer(&key, &[], true, 16, false).unwrap());
                assert_eq!(ciphertext, expected.as_slice());
                let mut output = Vec::new();
                for chunk in ciphertext.chunks(17) {
                    output.extend_from_slice(&dec.transfer(&key, chunk, false, 32, false).unwrap());
                }
                let remaining = len - output.len();
                if remaining > 0 {
                    assert_eq!(
                        dec.transfer(&key, &[], true, remaining - 1, false)
                            .unwrap_err(),
                        jce::BUFFER
                    );
                }
                output.extend_from_slice(&dec.transfer(&key, &[], true, remaining, false).unwrap());
                assert_eq!(output, msg);
            }
        }
    }
}
#[test]
fn invalid_padding_is_distinct_from_provider_failure() {
    let key = [0; 16];
    for iv in [None, Some([0; 16])] {
        for count in [0, 2, 15, 16, 17, 127, 255] {
            let mut input = [0; 16];
            input[15] = count;
            let invalid = Blocks::new(iv, true, false)
                .transfer(&key, &input, true, 16, false)
                .unwrap();
            assert_eq!(
                Blocks::new(iv, false, true)
                    .transfer(&key, &invalid, true, 16, false)
                    .unwrap_err(),
                jce::BAD_PADDING
            );
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn common_crypto_streams() {
    use unjw_crypto::aes::stream::{Mode, Stream};
    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }
    let key = bytes("2b7e151628aed2a6abf7158809cf4f3c");
    let plain = bytes("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51");
    let iv = "000102030405060708090a0b0c0d0e0f";
    for (mode, initial, ciphertext) in [
        (
            Mode::Ctr,
            "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            "874d6191b620e3261bef6864990db6ce9806f66b7970fdff8617187bb9fffdff",
        ),
        (
            Mode::Cfb,
            iv,
            "3b3fd92eb72dad20333449f8e83cfb4ac8a64537a0b3a93fcde3cdad9f1ce58b",
        ),
        (
            Mode::Cfb8,
            iv,
            "3b79424c9c0dd436bace9e0ed4586a4f32b9ded50ae3ba69d472e88267fb5052",
        ),
        (
            Mode::Ofb,
            iv,
            "3b3fd92eb72dad20333449f8e83cfb4a7789508d16918f03f53c52dac54ed825",
        ),
    ] {
        let encrypted = bytes(ciphertext);
        for (encrypt, source, expected) in [(true, &plain, &encrypted), (false, &encrypted, &plain)]
        {
            let mut state = Stream::new(mode, encrypt, bytes(initial).try_into().unwrap());
            for len in [32, 31, 0, 1, 16, 17] {
                let mut result = Vec::new();
                for chunk in source[..len].chunks(5) {
                    assert_eq!(
                        state.transfer(&key, chunk, false, 0, true).unwrap_err(),
                        jce::BUFFER
                    );
                    result
                        .extend_from_slice(&state.transfer(&key, chunk, false, 32, false).unwrap());
                }
                result.extend_from_slice(&state.transfer(&key, &[], true, 32, false).unwrap());
                assert_eq!(
                    result,
                    &expected[..len],
                    "{ciphertext} encrypt={encrypt} len={len}"
                );
            }
        }
    }
}

#[test]
fn authenticated_gcm() {
    use unjw_crypto::aes::gcm::Gcm;
    let key = [0; 16];
    let iv = [0; 12];
    assert!(matches!(Gcm::new(true, 11, 16), Err(jce::PARAMETERS)));
    #[cfg(target_os = "macos")]
    assert!(matches!(Gcm::new(true, 12, 12), Err(jce::PARAMETERS)));
    let mut enc = Gcm::new(true, 12, 16).unwrap();
    assert!(
        enc.transfer(&key, &iv, jce::UPDATE, &[0; 8], 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        enc.transfer(&key, &iv, jce::AAD, b"x", 0).unwrap_err(),
        jce::STATE
    );
    assert_eq!(
        enc.transfer(&key, &iv, jce::FINAL, &[0; 8], 31)
            .unwrap_err(),
        jce::BUFFER
    );
    let ciphertext = enc.transfer(&key, &iv, jce::FINAL, &[0; 8], 32).unwrap();
    assert_eq!(
        ciphertext.as_slice(),
        [
            0x03, 0x88, 0xda, 0xce, 0x60, 0xb6, 0xa3, 0x92, 0xf3, 0x28, 0xc2, 0xb9, 0x71, 0xb2,
            0xfe, 0x78, 0xab, 0x6e, 0x47, 0xd4, 0x2c, 0xec, 0x13, 0xbd, 0xf5, 0x3a, 0x67, 0xb2,
            0x12, 0x57, 0xbd, 0xdf
        ]
    );
    assert_eq!(
        enc.transfer(&key, &iv, jce::FINAL, &[], 16).unwrap_err(),
        jce::STATE
    );
    let mut dec = Gcm::new(false, 12, 16).unwrap();
    assert!(
        dec.transfer(&key, &iv, jce::UPDATE, &ciphertext[..20], 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        dec.transfer(&key, &iv, jce::FINAL, &ciphertext[20..], 16)
            .unwrap()
            .as_slice(),
        [0; 16]
    );
    dec.transfer(&key, &iv, jce::AAD, b"different", 0).unwrap();
    assert_eq!(
        dec.transfer(&key, &iv, jce::FINAL, &ciphertext, 16)
            .unwrap_err(),
        jce::BAD_TAG
    );
    let empty = Gcm::new(true, 12, 16)
        .unwrap()
        .transfer(&key, &iv, jce::FINAL, &[], 16)
        .unwrap();
    assert!(
        dec.transfer(&key, &iv, jce::FINAL, &empty, 0)
            .unwrap()
            .is_empty()
    );
}

#[cfg(windows)]
#[test]
fn cng_gcm_tag_sizes_and_aad() {
    use unjw_crypto::aes::gcm::Gcm;
    let iv = [1; 12];
    let key = [2; 32];
    assert!(matches!(Gcm::new(true, 13, 16), Err(jce::PARAMETERS)));
    assert!(matches!(Gcm::new(true, 12, 11), Err(jce::PARAMETERS)));
    for size in 12..=16 {
        let mut enc = Gcm::new(true, 12, size).unwrap();
        enc.transfer(&key, &iv, jce::AAD, b"header", 0).unwrap();
        let mut sealed = enc
            .transfer(&key, &iv, jce::FINAL, b"abc", size + 3)
            .unwrap();
        let mut dec = Gcm::new(false, 12, size).unwrap();
        dec.transfer(&key, &iv, jce::AAD, b"header", 0).unwrap();
        assert_eq!(
            dec.transfer(&key, &iv, jce::FINAL, &sealed, 3)
                .unwrap()
                .as_slice(),
            b"abc"
        );
        sealed[3] ^= 1;
        dec.transfer(&key, &iv, jce::AAD, b"header", 0).unwrap();
        assert_eq!(
            dec.transfer(&key, &iv, jce::FINAL, &sealed, 3).unwrap_err(),
            jce::BAD_TAG
        );
    }
}
