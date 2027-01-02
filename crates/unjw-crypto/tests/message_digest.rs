use unjw_crypto::Digest;
use unjw_host_abi::crypto as jca;

#[test]
fn java_algorithms_chunk_clone_and_reset() {
    for (name, expected) in [
        ("MD2", "da853b0d3f88d99b30283a69e6ded6bb"),
        ("MD5", "900150983cd24fb0d6963f7d28e17f72"),
        ("SHA-1", "a9993e364706816aba3e25717850c26c9cd0d89d"),
        (
            "SHA-224",
            "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7",
        ),
        (
            "SHA-256",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            "SHA-384",
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7",
        ),
        (
            "SHA-512",
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
        ),
        (
            "SHA-512/224",
            "4634270f707b6a54daae7530460842e20e37ed265ceee9a43e8924aa",
        ),
        (
            "SHA-512/256",
            "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23",
        ),
        (
            "SHA3-224",
            "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf",
        ),
        (
            "SHA3-256",
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532",
        ),
        (
            "SHA3-384",
            "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25",
        ),
        (
            "SHA3-512",
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0",
        ),
    ] {
        let Some((size, mut hash)) = Digest::open(jca::HASH, name, |_| None) else {
            let optional = match name {
                "MD2" => !cfg!(target_os = "macos"),
                "SHA-224" => cfg!(windows),
                "SHA-512/224" | "SHA-512/256" => cfg!(any(windows, target_os = "macos")),
                n if n.starts_with("SHA3-") => cfg!(any(windows, target_os = "macos")),
                _ => false,
            };
            assert!(optional, "missing required native digest {name}");
            eprintln!("{name} unavailable on this host");
            continue;
        };
        assert_eq!(size as usize * 2, expected.len());
        assert_eq!(hash.update(b"a"), jca::OK);
        let mut copy = hash.try_clone_hash().unwrap();
        assert_eq!(hash.update(b"discard"), jca::OK);
        assert_eq!(hash.reset(), jca::OK);
        assert_eq!(hash.update(b"abc"), jca::OK);
        assert_eq!(copy.update(b""), jca::OK);
        assert_eq!(copy.update(b"bc"), jca::OK);
        let (status, bytes) = hash.finish();
        assert_eq!(status, jca::OK);
        let bytes = bytes.unwrap();
        assert_eq!(
            bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            expected,
            "{name}"
        );
        assert_eq!(copy.finish(), (jca::OK, Some(bytes.clone())));
        assert_eq!(hash.update(b"abc"), jca::OK);
        assert_eq!(hash.finish(), (jca::OK, Some(bytes)));
    }
}

#[test]
fn java_aliases_and_xml_names_stay_separate() {
    for name in ["SHA", "sha1", "Sha-1"] {
        assert_eq!(Digest::open(jca::HASH, name, |_| None).unwrap().0, 20);
    }
    assert!(Digest::open(jca::HASH, "RIPEMD160", |_| Some("RIPEMD160")).is_none());
    assert_eq!(
        Digest::open(jca::XML_DIGEST, "uri", |_| Some("SHA256"))
            .unwrap()
            .0,
        32
    );
    if let Some((size, _)) = Digest::open(jca::XML_DIGEST, "uri", |_| Some("RIPEMD160")) {
        assert_eq!(size, 20);
    }
    #[cfg(any(windows, target_os = "macos"))]
    assert!(Digest::open(jca::HASH, "SHA-512/224", |_| None).is_none());
    assert!(Digest::open(jca::HASH, "unsupported", |_| None).is_none());
}
