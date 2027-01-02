use unjw_crypto::pbkdf2::Prf;

#[test]
fn native_password_derivation() {
    // RFC 6070 test vector and independently computed multi-block values.
    let mut short = [0; 16];
    Prf::open("SHA-1")
        .unwrap()
        .derive(b"pass\0word", b"sa\0lt", 4096, &mut short)
        .unwrap();
    assert_eq!(
        short,
        [
            0x56, 0xfa, 0x6a, 0xa7, 0x55, 0x48, 0x09, 0x9d, 0xcc, 0x37, 0xd7, 0xf0, 0x34, 0x25,
            0xe0, 0xc3
        ]
    );
    for (name, expected) in [
        (
            "SHA1",
            "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957cae93136266537a8d7bf4b76c51094cc1ae010b19923ddc4395cd064acb023ffd1edd5ef4be8ffe61426c28efa",
        ),
        (
            "SHA224",
            "93200ffa96c5776d38fa10abdf8f5bfc0054b9718513df472d2331d2d1e66a3f97b510224f700ce72581ffb10a1c99ec99a8cc1b951851a71f30d9265fccf912bc",
        ),
        (
            "SHA256",
            "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43830651afcb5c862f0b249bd031f7a67520d136470f5ec271ece91c07773253d93e",
        ),
        (
            "SHA384",
            "54f775c6d790f21930459162fc535dbf04a939185127016a04176a0730c6f1f4fb48832ad1261baadd2cedd50814b1c806ad1bbf43ebdc9d047904bf7ceafe1ebe",
        ),
        (
            "SHA512",
            "e1d9c16aa681708a45f5c7c4e215ceb66e011a2e9f0040713f18aefdb866d53cf76cab2868a39b9f7840edce4fef5a82be67335c77a6068e04112754f27ccf4e47",
        ),
    ] {
        let Some(prf) = Prf::open(name) else {
            assert!(cfg!(windows) && name == "SHA224");
            continue;
        };
        let mut out = [0; 65];
        prf.derive(b"password", b"salt", 2, &mut out).unwrap();
        assert_eq!(
            out.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            expected,
            "{name}"
        );
        assert!(prf.derive(b"password", b"salt", 0, &mut out).is_none());
    }
    assert!(Prf::open("unknown").is_none());
}
