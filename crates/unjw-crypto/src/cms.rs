//! JAR signature block verification. The caller separately applies algorithm,
//! certificate and timestamp policies. Match every signer in metadata order.
#[cfg(windows)]
use windows_sys::Win32::Security::Cryptography::*;

pub fn verify(block: &[u8], data: &[u8], signers: &[Vec<u8>]) -> bool {
    if signers.is_empty() || signers.iter().any(Vec::is_empty) {
        return false;
    }
    let Some(attached) = content(block, data) else {
        return false;
    };
    platform(block, data, signers, attached) == Some(())
}

// Distinguish signedData eContent from a detached .SF. Only accept id-data,
// and never substitute embedded bytes for a different archive member.
fn content(mut input: &[u8], data: &[u8]) -> Option<bool> {
    use crate::read_element as field;
    let mut info = field(&mut input, 0x30)?;
    if !input.is_empty() || field(&mut info, 6)? != b"\x2a\x86\x48\x86\xf7\x0d\x01\x07\x02" {
        return None;
    }
    let mut explicit = field(&mut info, 0xa0)?;
    let mut signed = field(&mut explicit, 0x30)?;
    if !info.is_empty() || !explicit.is_empty() {
        return None;
    }
    field(&mut signed, 2)?;
    field(&mut signed, 0x31)?;
    let mut content = field(&mut signed, 0x30)?;
    if field(&mut content, 6)? != b"\x2a\x86\x48\x86\xf7\x0d\x01\x07\x01" {
        return None;
    }
    if content.is_empty() {
        return Some(false);
    }
    let mut octets = field(&mut content, 0xa0)?;
    (field(&mut octets, 4)? == data && octets.is_empty() && content.is_empty()).then_some(true)
}

#[cfg(windows)]
fn platform(block: &[u8], data: &[u8], signers: &[Vec<u8>], attached: bool) -> Option<()> {
    let options = CRYPT_VERIFY_MESSAGE_PARA {
        cbSize: size_of::<CRYPT_VERIFY_MESSAGE_PARA>() as u32,
        dwMsgAndCertEncodingType: X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
        ..Default::default()
    };
    let len = u32::try_from(block.len()).ok()?;
    let size = u32::try_from(data.len()).ok()?;
    // SAFETY: the block pointer stays live with its checked length.
    let count = unsafe {
        CryptGetMessageSignerCount(options.dwMsgAndCertEncodingType, block.as_ptr(), len)
    };
    if usize::try_from(count).ok()? != signers.len() {
        return None;
    }
    for (index, expected) in signers.iter().enumerate() {
        let mut cert = std::ptr::null_mut();
        let mut decoded = if attached {
            vec![0; data.len()]
        } else {
            Vec::new()
        };
        let mut written = size;
        // SAFETY: synchronous calls with one counted input or a writable output
        // of exactly the advertised size. Crypt32 returns an owned context.
        let ok = unsafe {
            if attached {
                CryptVerifyMessageSignature(
                    &options,
                    index as u32,
                    block.as_ptr(),
                    len,
                    decoded.as_mut_ptr(),
                    &mut written,
                    &mut cert,
                )
            } else {
                CryptVerifyDetachedMessageSignature(
                    &options,
                    index as u32,
                    block.as_ptr(),
                    len,
                    1,
                    &data.as_ptr(),
                    &size,
                    &mut cert,
                )
            }
        };
        if ok == 0 || cert.is_null() {
            return None;
        }
        // SAFETY: read the encoding while the referenced certificate is live,
        // and release the returned reference once, even on a mismatch.
        let matches = unsafe {
            let same =
                std::slice::from_raw_parts((*cert).pbCertEncoded, (*cert).cbCertEncoded as usize)
                    == expected.as_slice();
            CertFreeCertificateContext(cert);
            same
        };
        if !matches || (attached && (written != size || decoded != data)) {
            return None;
        }
    }
    Some(())
}

#[cfg(target_os = "macos")]
fn platform(block: &[u8], data: &[u8], signers: &[Vec<u8>], attached: bool) -> Option<()> {
    unsafe extern "C" {
        fn unjw_verify_cms(
            block: *const u8,
            length: usize,
            data: *const u8,
            size: usize,
            attached: i32,
            certs: *const *const u8,
            lengths: *const usize,
            count: usize,
        ) -> i32;
    }
    let certs: Vec<_> = signers.iter().map(|s| s.as_ptr()).collect();
    let lengths: Vec<_> = signers.iter().map(Vec::len).collect();
    // SAFETY: both parallel arrays contain count elements. Swift only reads
    // these slices during this synchronous call.
    let ok = unsafe {
        unjw_verify_cms(
            block.as_ptr(),
            block.len(),
            data.as_ptr(),
            data.len(),
            attached.into(),
            certs.as_ptr(),
            lengths.as_ptr(),
            certs.len(),
        )
    };
    (ok == 1).then_some(())
}
