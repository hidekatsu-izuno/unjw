//! Connection-specific TLS exporter state and OpenSSL-backed derivation.

use openssl::{
    error::ErrorStack,
    hash::{MessageDigest, hash},
    md::{Md, MdRef},
    pkey::{Id, PKey, PKeyRef, Private},
    pkey_ctx::{HkdfMode, PkeyCtx},
    sign::Signer,
    ssl::{SslRef, SslSession, SslVersion},
};
use zeroize::Zeroizing;

const TLS_RANDOM_SIZE: usize = 32;
const TLS12_MASTER_SIZE: usize = 48;
const DIGEST_MAX: usize = openssl_sys::EVP_MAX_MD_SIZE as usize;
const TLS13_PREFIX: &[u8] = b"tls13 ";

pub(super) struct Exporter {
    digest: MessageDigest,
    source: Secret,
}

enum Secret {
    Tls12 {
        session: SslSession,
        randoms: [u8; TLS_RANDOM_SIZE * 2],
    },
    Tls13(Zeroizing<Vec<u8>>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportError {
    Label,
    Context,
    Length,
    Missing,
    Unsupported,
    ExtendedMasterRequired,
    ReservedLabel,
}

pub struct ExportRequest<'a> {
    exporter: &'a Exporter,
    label: &'a [u8],
    context: Option<&'a [u8]>,
    length: usize,
}

impl Exporter {
    pub(super) fn capture(
        ssl: &SslRef,
        secret: Option<Zeroizing<Vec<u8>>>,
    ) -> Result<Self, ExportError> {
        let version = ssl.version2().ok_or(ExportError::Unsupported)?;
        let digest = ssl
            .current_cipher()
            .and_then(|cipher| cipher.handshake_digest())
            .ok_or(ExportError::Missing)?;
        let source = match version {
            SslVersion::TLS1_2 => {
                if ssl.extms_support() != Some(true) {
                    return Err(ExportError::ExtendedMasterRequired);
                }
                let session = ssl.session().ok_or(ExportError::Missing)?;
                if session.master_key_len() != TLS12_MASTER_SIZE {
                    return Err(ExportError::Missing);
                }
                let mut randoms = [0; TLS_RANDOM_SIZE * 2];
                let (client, server) = randoms.split_at_mut(TLS_RANDOM_SIZE);
                if ssl.client_random(client) != TLS_RANDOM_SIZE
                    || ssl.server_random(server) != TLS_RANDOM_SIZE
                {
                    return Err(ExportError::Missing);
                }
                Secret::Tls12 {
                    session: session.to_owned(),
                    randoms,
                }
            }
            SslVersion::TLS1_3 => {
                let secret = secret
                    .filter(|secret| secret.len() == digest.size())
                    .ok_or(ExportError::Missing)?;
                Secret::Tls13(secret)
            }
            _ => return Err(ExportError::Unsupported),
        };
        Ok(Self { digest, source })
    }

    pub(super) fn request<'a>(
        &'a self,
        label: &'a [u8],
        context: Option<&'a [u8]>,
        length: usize,
    ) -> Result<ExportRequest<'a>, ExportError> {
        if length == 0 {
            return Err(ExportError::Length);
        }
        match &self.source {
            Secret::Tls12 { .. } => {
                if label.is_empty() {
                    return Err(ExportError::Label);
                }
                if context.is_some_and(|context| context.len() > usize::from(u16::MAX)) {
                    return Err(ExportError::Context);
                }
                // Keep RFC 5705 exporter inputs disjoint from the TLS PRF's internal labels.
                const RESERVED: &[&[u8]] = &[
                    b"client finished",
                    b"server finished",
                    b"master secret",
                    b"extended master secret",
                    b"key expansion",
                ];
                if RESERVED
                    .iter()
                    .any(|reserved| label.starts_with(reserved) || reserved.starts_with(label))
                {
                    return Err(ExportError::ReservedLabel);
                }
            }
            Secret::Tls13(_) => {
                if length > 255 * self.digest.size() {
                    return Err(ExportError::Length);
                }
                if label.is_empty() || label.len() > 255 - TLS13_PREFIX.len() {
                    return Err(ExportError::Label);
                }
                if context.is_some_and(|context| context.len() > 255) {
                    return Err(ExportError::Context);
                }
            }
        }
        Ok(ExportRequest {
            exporter: self,
            label,
            context,
            length,
        })
    }
}

impl ExportRequest<'_> {
    pub fn generate<E: From<ErrorStack>>(
        &self,
        mut output: impl FnMut(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        let digest = self.exporter.digest;
        match &self.exporter.source {
            Secret::Tls12 { session, randoms } => {
                let mut master = Zeroizing::new([0; TLS12_MASTER_SIZE]);
                session.master_key(&mut *master);
                let (context_length, context) = if let Some(context) = self.context {
                    ((context.len() as u16).to_be_bytes(), context)
                } else {
                    ([0; 2], &[][..])
                };
                let length = &context_length[..if self.context.is_some() { 2 } else { 0 }];
                let seed = [self.label, randoms, length, context];
                tls12_prf(digest, master.as_ref(), &seed, self.length, output)
            }
            Secret::Tls13(secret) => {
                let md = Md::from_nid(digest.type_()).ok_or_else(ErrorStack::get)?;
                let empty_hash = hash(digest, &[])?;
                let mut intermediate = Zeroizing::new([0; DIGEST_MAX]);
                let intermediate = &mut intermediate[..digest.size()];
                hkdf_expand(md, secret, self.label, &empty_hash, intermediate)?;
                let context_hash = hash(digest, self.context.unwrap_or_default())?;
                let mut bytes = Zeroizing::new(vec![0; self.length]);
                hkdf_expand(md, intermediate, b"exporter", &context_hash, &mut bytes)?;
                output(&bytes)
            }
        }
    }
}

fn tls12_prf<E: From<ErrorStack>>(
    digest: MessageDigest,
    secret: &[u8],
    seed: &[&[u8]],
    mut remaining: usize,
    mut output: impl FnMut(&[u8]) -> Result<(), E>,
) -> Result<(), E> {
    // P_hash uses OpenSSL HMAC. Streaming each block handles the full 16-bit
    // context and keeps native allocations independent of the requested length.
    let key = PKey::hmac(secret)?;
    let mut a = Zeroizing::new([0; DIGEST_MAX]);
    let size = hmac(digest, &key, seed, &mut *a)?;
    let mut block = Zeroizing::new([0; DIGEST_MAX]);
    while remaining != 0 {
        let mut hmac_output = Signer::new(digest, &key)?;
        hmac_output.update(&a[..size])?;
        for part in seed {
            hmac_output.update(part)?;
        }
        let sent = hmac_output.sign(&mut *block)?.min(remaining);
        output(&block[..sent])?;
        remaining -= sent;
        if remaining != 0 {
            hmac(digest, &key, &[&a[..size]], &mut *block)?;
            a[..size].copy_from_slice(&block[..size]);
        }
    }
    Ok(())
}

fn hmac(
    digest: MessageDigest,
    key: &PKeyRef<Private>,
    input: &[&[u8]],
    output: &mut [u8],
) -> Result<usize, ErrorStack> {
    let mut signer = Signer::new(digest, key)?;
    for part in input {
        signer.update(part)?;
    }
    signer.sign(output)
}

fn hkdf_expand(
    digest: &MdRef,
    key: &[u8],
    label: &[u8],
    context: &[u8],
    output: &mut [u8],
) -> Result<(), ErrorStack> {
    let mut info = Vec::with_capacity(4 + TLS13_PREFIX.len() + label.len() + context.len());
    info.extend_from_slice(&(output.len() as u16).to_be_bytes());
    info.push((TLS13_PREFIX.len() + label.len()) as u8);
    info.extend_from_slice(TLS13_PREFIX);
    info.extend_from_slice(label);
    info.push(context.len() as u8);
    info.extend_from_slice(context);
    let mut context = PkeyCtx::new_id(Id::HKDF)?;
    context.derive_init()?;
    context.set_hkdf_mode(HkdfMode::EXPAND_ONLY)?;
    context.set_hkdf_md(digest)?;
    context.set_hkdf_key(key)?;
    context.add_hkdf_info(&info)?;
    context.derive(Some(output))?;
    Ok(())
}

pub(super) fn decode_exporter_secret(line: &str) -> Option<Zeroizing<Vec<u8>>> {
    let mut parts = line.split_ascii_whitespace();
    if parts.next()? != "EXPORTER_SECRET" {
        return None;
    }
    let random = parts.next()?;
    let encoded = parts.next()?.as_bytes();
    if parts.next().is_some()
        || random.len() != 2 * TLS_RANDOM_SIZE
        || encoded.is_empty()
        || encoded.len() > 2 * DIGEST_MAX
    {
        return None;
    }
    let (pairs, trailing) = encoded.as_chunks::<2>();
    if !trailing.is_empty() {
        return None;
    }
    let mut secret = Zeroizing::new(Vec::with_capacity(pairs.len()));
    for &[hi, lo] in pairs {
        secret.push((char::from(hi).to_digit(16)? as u8) << 4 | char::from(lo).to_digit(16)? as u8);
    }
    Some(secret)
}

#[cfg(test)]
mod tests {
    use std::pin::Pin;

    use openssl::ssl::Ssl;
    use tokio::io::duplex;
    use tokio_openssl::SslStream;

    use super::*;
    use crate::{metadata, protocols, test_contexts};
    use unjw::wasm::archive_runtime::crypto as jca;

    #[tokio::test]
    async fn tls_exporter_matches_openssl_across_versions_and_digests() {
        let (client_context, server_context) = test_contexts();
        for (version, suite) in [
            (jca::TLS_1_2, "ECDHE-RSA-AES128-GCM-SHA256"),
            (jca::TLS_1_2, "ECDHE-RSA-AES256-GCM-SHA384"),
            (jca::TLS_1_3, "TLS_AES_128_GCM_SHA256"),
            (jca::TLS_1_3, "TLS_AES_256_GCM_SHA384"),
        ] {
            let (client, server) = duplex(65536);
            let mut client_ssl = Ssl::new(&client_context).unwrap();
            let mut server_ssl = Ssl::new(&server_context).unwrap();
            for ssl in [&mut client_ssl, &mut server_ssl] {
                protocols(ssl, version).unwrap();
                if version == jca::TLS_1_2 {
                    ssl.set_cipher_list(suite).unwrap();
                } else {
                    ssl.set_ciphersuites(suite).unwrap();
                }
            }
            metadata::prepare(&mut client_ssl, true).unwrap();
            metadata::prepare(&mut server_ssl, false).unwrap();
            let mut client = SslStream::new(client_ssl, client).unwrap();
            let mut server = SslStream::new(server_ssl, server).unwrap();
            let (connected, accepted) = tokio::join!(
                Pin::new(&mut client).connect(),
                Pin::new(&mut server).accept()
            );
            connected.unwrap();
            accepted.unwrap();

            let client_keys = metadata::SessionMetadata::capture(client.ssl()).1.unwrap();
            let server_keys = metadata::SessionMetadata::capture(server.ssl()).1.unwrap();
            for context in [None, Some(&[][..]), Some(&[0, 1, 0xff, 2][..])] {
                let label = "EXPERIMENTAL-unjw-export";
                let mut expected = Zeroizing::new([0; 100]);
                client
                    .ssl()
                    .export_keying_material(&mut *expected, label, context)
                    .unwrap();
                for exporter in [&client_keys, &server_keys] {
                    let request = exporter
                        .request(label.as_bytes(), context, expected.len())
                        .unwrap();
                    let mut actual = Zeroizing::new(Vec::new());
                    request
                        .generate::<ErrorStack>(|bytes| {
                            actual.extend_from_slice(bytes);
                            Ok(())
                        })
                        .unwrap();
                    assert!(
                        *actual == *expected,
                        "exported key material differs for {suite}"
                    );
                }
            }
            if version == jca::TLS_1_2 {
                assert!(matches!(
                    client_keys.request(b"key expansion", None, 16),
                    Err(ExportError::ReservedLabel)
                ));
            }
        }
    }
}
