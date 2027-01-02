//! RSA public keys backed by one canonical SubjectPublicKeyInfo.
//! Keep PSS keys on their separate path to preserve parameter restrictions.
use super::*;
use std::ops::Range;
use unjw_crypto::{java_keys, rsa};

pub(in crate::runtime_cli::archive::crypto) struct RsaPublic {
    pub encoded: std::sync::Arc<[u8]>,
    pkcs1: Range<usize>,
    components: [Range<usize>; 2],
    bits: u32,
}

impl RsaPublic {
    pub(in crate::runtime_cli::archive::crypto::signature) fn decode(
        encoded: &[u8],
    ) -> Option<Self> {
        let (java_keys::Kind::Rsa, key) = java_keys::public(encoded)? else {
            return None;
        };
        let (n, e) = rsa::public_components(key)?;
        let bits = u32::try_from(n.len())
            .ok()?
            .checked_mul(8)?
            .checked_sub(n.first()?.leading_zeros())?;
        // All three slices borrow the input. Store offsets, never raw pointers.
        let range = |part: &[u8]| {
            let start = part.as_ptr() as usize - encoded.as_ptr() as usize;
            start..start + part.len()
        };
        Some(Self {
            encoded: encoded.into(),
            pkcs1: range(key),
            components: [range(n), range(e)],
            bits,
        })
    }

    pub(in crate::runtime_cli::archive::crypto) fn get<'a, T>(
        caller: &'a Caller<'_, T>,
        handle: &Handle,
    ) -> Result<Option<&'a Self>> {
        crate::runtime_cli::archive::host_ref_opt(caller, handle)
    }

    pub(super) fn component_bytes(&self, index: i32) -> Option<&[u8]> {
        self.encoded
            .get(self.components.get(index as usize)?.clone())
    }

    pub(super) fn component(&self, index: i32) -> Option<num_bigint::BigInt> {
        let bytes = self.component_bytes(index)?;
        Some(num_bigint::BigInt::from_bytes_be(
            num_bigint::Sign::Plus,
            bytes,
        ))
    }

    pub(in crate::runtime_cli::archive::crypto::signature) fn verification(&self) -> Key {
        Key::Public(VerificationKey {
            id: Id::RSA,
            bits: self.bits,
            bytes: self.encoded[self.pkcs1.clone()].to_vec(),
            pss_spki: None,
        })
    }
}
