use super::{Error, VerifiedSigner, curve_id};
use openssl::{
    pkcs7::{Pkcs7, Pkcs7Flags},
    stack::Stack,
    x509::X509,
};
use std::sync::Arc;

fn key_curve(key: &openssl::pkey::PKeyRef<openssl::pkey::Public>) -> Option<u8> {
    let ec = key.ec_key().ok()?;
    curve_id(ec.group().curve_name()?.short_name().ok()?)
}

fn digest_bit(nid: openssl::nid::Nid) -> u8 {
    use openssl_sys as ffi;
    match nid.as_raw() {
        ffi::NID_sha224 => 1,
        ffi::NID_sha256 => 2,
        ffi::NID_sha384 => 4,
        ffi::NID_sha512 => 8,
        ffi::NID_sha3_224 => 16,
        ffi::NID_sha3_256 => 32,
        ffi::NID_sha3_384 => 64,
        ffi::NID_sha3_512 => 128,
        _ => 0,
    }
}

pub(super) fn verify_block(
    data: &[u8],
    signature: &[u8],
    release: u16,
) -> Result<Option<Vec<VerifiedSigner>>, Error> {
    let block = Pkcs7::from_der(signature).map_err(|_| Error::Metadata)?;
    let signed = block.signed().ok_or(Error::Metadata)?;
    let Some(algorithms) = supported_signer_digests(&block, release)? else {
        return Ok(None);
    };
    let certificates = Stack::new().map_err(|_| Error::Metadata)?;
    let signers = block
        .signers(&certificates, Pkcs7Flags::empty())
        .map_err(|_| Error::Metadata)?;
    if signers.is_empty() || signers.len() != algorithms.len() {
        return Err(Error::Metadata);
    }
    for signer in &signers {
        if !permitted_key(signer)? {
            return Ok(None);
        }
    }
    {
        let trust = openssl::x509::store::X509StoreBuilder::new()
            .map_err(|_| Error::Metadata)?
            .build();
        let mut verified = Vec::new();
        block
            .verify(
                &certificates,
                &trust,
                Some(data),
                Some(&mut verified),
                Pkcs7Flags::BINARY | Pkcs7Flags::NOVERIFY,
            )
            .map_err(|_| Error::Metadata)?;
        if verified != data {
            return Err(Error::Metadata);
        }
    }
    let mut verified_signers = Vec::with_capacity(signers.len());
    for (signer, (hash, pss, timestamp)) in signers.iter().zip(algorithms) {
        use openssl::pkey::Id;
        let key = signer.public_key().map_err(|_| Error::Metadata)?;
        let family = match key.id() {
            Id::RSA if !pss => 1,
            Id::DSA => 2,
            Id::EC => key_curve(&key).map_or(3, |curve| 0x80 | curve),
            Id::RSA | Id::RSA_PSS => 4,
            Id::ED25519 => 5,
            Id::ED448 => 6,
            _ => 0,
        };
        verified_signers.push(VerifiedSigner {
            timestamp,
            chain: chain(signer, signed.certificates())
                .iter()
                .map(|cert| cert.to_der().map(Arc::<[u8]>::from))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| Error::Metadata)?,
            hash,
            key: family,
            bits: key.bits(),
        });
    }
    Ok(Some(verified_signers))
}

fn permitted_key(signer: &openssl::x509::X509Ref) -> Result<bool, Error> {
    use openssl::pkey::Id;
    let key = signer.public_key().map_err(|_| Error::Metadata)?;
    let minimum = match key.id() {
        Id::RSA | Id::RSA_PSS | Id::DSA => 1024,
        Id::EC => 224,
        _ => 0,
    };
    Ok(key.bits() >= minimum)
}

fn chain(
    signer: &openssl::x509::X509Ref,
    certificates: Option<&openssl::stack::StackRef<X509>>,
) -> Vec<X509> {
    let mut chain = vec![signer.to_owned()];
    if let Some(certificates) = certificates {
        while let Some(current) = chain.last() {
            let issuer = current.issuer_name();
            if issuer
                .try_cmp(current.subject_name())
                .is_ok_and(|order| order.is_eq())
            {
                break;
            }
            let parent = certificates.iter().find(|cert| {
                !chain.iter().any(|present| present.as_ref() == *cert)
                    && issuer
                        .try_cmp(cert.subject_name())
                        .is_ok_and(|order| order.is_eq())
                    && cert
                        .public_key()
                        .is_ok_and(|key| current.verify(&key).unwrap_or(false))
            });
            match parent {
                Some(cert) => chain.push(cert.to_owned()),
                None => break,
            }
        }
    }
    chain
}

// Copy only the timestamp token and the exact signature it must cover.
// They are untrusted until verified against the runtime OS trust store.
fn timestamp_evidence(info: &openssl_sys::PKCS7_SIGNER_INFO) -> Option<Arc<[u8]>> {
    use foreign_types::ForeignTypeRef;
    use openssl::asn1::{Asn1OctetStringRef, Asn1StringRef};
    use openssl_sys as ffi;
    let attrs = info.unauth_attr.cast::<ffi::OPENSSL_STACK>();
    if attrs.is_null() || info.enc_digest.is_null() {
        return None;
    }
    // SAFETY: the signer, attribute stack and ASN.1 values are borrowed
    // from the live PKCS#7 block. get0_data checks the type before access.
    unsafe {
        let mut found = None;
        for i in 0..ffi::OPENSSL_sk_num(attrs) {
            let attr = ffi::OPENSSL_sk_value(attrs, i).cast::<ffi::X509_ATTRIBUTE>();
            if attr.is_null() {
                return None;
            }
            let oid = ffi::X509_ATTRIBUTE_get0_object(attr);
            if oid.is_null() || ffi::OBJ_obj2nid(oid) != ffi::NID_id_smime_aa_timeStampToken {
                continue;
            }
            if found.is_some() || ffi::X509_ATTRIBUTE_count(attr) != 1 {
                return None;
            }
            let data =
                ffi::X509_ATTRIBUTE_get0_data(attr, 0, ffi::V_ASN1_SEQUENCE, std::ptr::null_mut());
            if data.is_null() {
                return None;
            }
            found = Some(Asn1StringRef::from_ptr(data.cast()).as_slice());
        }
        let token = found?;
        let signature = Asn1OctetStringRef::from_ptr(info.enc_digest).as_slice();
        if token.is_empty() || signature.is_empty() {
            return None;
        }
        let mut buf = u32::try_from(signature.len()).ok()?.to_le_bytes().to_vec();
        buf.extend_from_slice(signature);
        buf.extend_from_slice(token);
        Some(buf.into())
    }
}

type SignerAlgorithm = (u8, bool, Option<Arc<[u8]>>);

fn supported_signer_digests(
    block: &openssl::pkcs7::Pkcs7Ref,
    release: u16,
) -> Result<Option<Vec<SignerAlgorithm>>, Error> {
    use foreign_types::ForeignTypeRef;
    use openssl_sys as ffi;
    use std::ptr::{null, null_mut};

    // SAFETY: OpenSSL's signer infos and their algorithm identifiers borrow
    // the live PKCS#7 object throughout this query.
    unsafe {
        let infos = ffi::PKCS7_get_signer_info(block.as_ptr()).cast::<ffi::OPENSSL_STACK>();
        if infos.is_null() {
            return Err(Error::Metadata);
        }
        let count = ffi::OPENSSL_sk_num(infos);
        if count <= 0 {
            return Err(Error::Metadata);
        }
        let mut algorithms = Vec::new();
        for index in 0..count {
            let info = ffi::OPENSSL_sk_value(infos, index);
            if info.is_null() {
                return Err(Error::Metadata);
            }
            let mut digest = null_mut();
            let mut signature = null_mut();
            ffi::PKCS7_SIGNER_INFO_get0_algs(info.cast(), null_mut(), &mut digest, &mut signature);
            if digest.is_null() || signature.is_null() {
                return Err(Error::Metadata);
            }
            let mut oid = null();
            ffi::X509_ALGOR_get0(&mut oid, null_mut(), null_mut(), digest);
            if oid.is_null() {
                return Err(Error::Metadata);
            }
            let hash = digest_bit(openssl::nid::Nid::from_raw(ffi::OBJ_obj2nid(oid)));
            if hash == 0 || (hash >= 16 && release < 17) {
                return Ok(None);
            }
            let mut signature_oid = null();
            ffi::X509_ALGOR_get0(&mut signature_oid, null_mut(), null_mut(), signature);
            if signature_oid.is_null() {
                return Err(Error::Metadata);
            }
            algorithms.push((
                hash,
                ffi::OBJ_obj2nid(signature_oid) == ffi::NID_rsassaPss,
                timestamp_evidence(&*info.cast::<ffi::PKCS7_SIGNER_INFO>()),
            ));
        }
        Ok(Some(algorithms))
    }
}
