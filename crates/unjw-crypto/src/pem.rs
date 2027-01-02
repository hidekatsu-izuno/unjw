//! Explicit trust bundles. An incomplete or unexpected block invalidates the
//! entire input so a configuration error cannot silently change the CA set.
pub fn certificates(text: &str) -> Option<Vec<Vec<u8>>> {
    let mut certs = Vec::new();
    let mut encoded = String::new();
    let mut reading = false;
    for line in text.lines().map(str::trim) {
        match line {
            "" => continue,
            "-----BEGIN CERTIFICATE-----" if !reading => reading = true,
            "-----END CERTIFICATE-----" if reading && !encoded.is_empty() => {
                let der = crate::base64::decode_block(&encoded).ok()?;
                crate::only(&der, 0x30)?;
                certs.push(der);
                encoded.clear();
                reading = false;
            }
            value if reading => encoded.push_str(value),
            comment if comment.starts_with('#') => continue,
            _ => return None,
        }
    }
    (!reading && !certs.is_empty()).then_some(certs)
}

#[cfg(test)]
#[test]
fn require_complete_pem_certificate_bundles() {
    // Framing only. The OS validates each certificate when creating its store.
    let block = "-----BEGIN CERTIFICATE-----\r\nMAA=\r\n-----END CERTIFICATE-----\r\n";
    assert_eq!(
        certificates(&block.repeat(2)).unwrap(),
        vec![vec![48, 0]; 2]
    );
    for invalid in [
        "",
        "-----BEGIN CERTIFICATE-----",
        "-----END CERTIFICATE-----",
        "MAA=",
    ] {
        assert!(certificates(invalid).is_none());
        if !invalid.is_empty() {
            assert!(certificates(&format!("{block}{invalid}")).is_none());
        }
    }
}
