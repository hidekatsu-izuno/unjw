//! JAR algorithm policy and code-signer metadata on Windows and macOS.
use super::{Error, VerifiedSigner, curve_id};
use std::sync::Arc;
use unjw_crypto::{certificate::PublicKey, cms};

pub(super) fn verify_block(
    data: &[u8],
    signature: &[u8],
    release: u16,
) -> Result<Option<Vec<VerifiedSigner>>, Error> {
    let block = cms::Metadata::parse(signature).ok_or(Error::Metadata)?;
    let mut verified = Vec::new();
    let mut expected = Vec::new();
    for info in &block.signers {
        // Stable metadata bits are SHA-224/256/384/512, then SHA3-224/256/384/512.
        let hash = match info.sha2_or_sha3 {
            Some(4) => 1,
            Some(n @ 1..=3) => 1u8 << n,
            Some(n @ 7..=10) if release >= 17 => 1u8 << (n - 3),
            _ => return Ok(None),
        };
        let leaf = &block.certs[info.leaf];
        let (key, bits) = match leaf.key().ok_or(Error::Metadata)? {
            PublicKey::Rsa(_, n, restricted) if n >= 1024 => {
                (if restricted || info.pss { 4 } else { 1 }, n)
            }
            PublicKey::Dsa(n) if n >= 1024 => (2, n),
            PublicKey::Ec(_, n) => {
                let id = curve_id(&format!("secp{n}r1")).ok_or(Error::Metadata)?;
                (0x80 | id, n)
            }
            PublicKey::Ed25519(_) => (5, 256),
            PublicKey::Ed448 => (6, 456),
            _ => return Ok(None),
        };
        let timestamp = info.timestamp.and_then(|(sig, token)| {
            let mut bytes = u32::try_from(sig.len()).ok()?.to_le_bytes().to_vec();
            bytes.extend_from_slice(sig);
            bytes.extend_from_slice(token);
            Some(Arc::from(bytes))
        });
        expected.push(leaf.der.to_vec());
        verified.push(VerifiedSigner {
            hash,
            key,
            bits,
            timestamp,
            chain: Vec::new(),
        });
    }
    if !cms::verify(signature, data, &expected) {
        return Err(Error::Metadata);
    }

    // A JAR code signer is not a TLS trust anchor. Follow only cryptographically
    // verified issuer links inside the supplied block, without network lookups.
    let certs: Vec<Arc<[u8]>> = block.certs.iter().map(|c| Arc::from(c.der)).collect();
    for (signer, info) in verified.iter_mut().zip(&block.signers) {
        let mut seen = std::collections::HashSet::new();
        let mut index = info.leaf;
        while seen.insert(index) {
            signer.chain.push(certs[index].clone());
            let child = &block.certs[index];
            if child.issuer == child.subject {
                break;
            }
            let Some((parent, _)) = block
                .certs
                .iter()
                .enumerate()
                .find(|(i, c)| !seen.contains(i) && child.issued_by(c))
            else {
                break;
            };
            index = parent;
        }
    }
    Ok(Some(verified))
}
