//! Exportable ephemeral RSA key pairs from CNG or Security.framework.
//! Registered host identities never enter this path.
use super::*;
use std::sync::Arc;
use unjw_crypto::{java_keys::Kind, rsa};

#[derive(Clone)]
pub(in crate::runtime_cli::archive::crypto) struct RsaPrivate {
    pub bits: u32,
    pub der: Arc<Zeroizing<Vec<u8>>>,
}

impl RsaPrivate {
    // None denotes a different key representation (including non-CRT RSA).
    // Once a complete RSA CRT key is recognized, OS rejection is final.
    pub(in crate::runtime_cli::archive::crypto::signature) fn decode(
        pkcs8: &[u8],
    ) -> std::result::Result<Option<Self>, ()> {
        let Some((Kind::Rsa, der)) = unjw_crypto::java_keys::private_payload(pkcs8) else {
            return Ok(None);
        };
        if rsa::private_component(der, 0).is_none() {
            return Ok(None);
        }
        let bits = rsa::private_bits(der).ok_or(())?;
        Ok(Some(Self {
            bits,
            der: Arc::new(Zeroizing::new(der.to_vec())),
        }))
    }

    pub(super) fn pair(bits: u32) -> Option<(Self, RsaPublic)> {
        let pair = rsa::generate(bits)?;
        let public = RsaPublic::decode(&Kind::Rsa.spki(&pair.public)?)?;
        if rsa::private_component(&pair.private, 0)? != public.component_bytes(0)?
            || rsa::private_component(&pair.private, 1)? != public.component_bytes(1)?
        {
            return None;
        }
        Some((
            Self {
                bits,
                der: Arc::new(pair.private),
            },
            public,
        ))
    }

    pub(in crate::runtime_cli::archive::crypto) fn get<'a, T>(
        caller: &'a Caller<'_, T>,
        handle: &Handle,
    ) -> Result<Option<&'a Self>> {
        crate::runtime_cli::archive::host_ref_opt(caller, handle)
    }

    pub(in crate::runtime_cli::archive::crypto) fn pkcs8(&self) -> Option<Zeroizing<Vec<u8>>> {
        Kind::Rsa.pkcs8(&self.der)
    }

    pub(super) fn component(&self, index: i32) -> Option<num_bigint::BigInt> {
        let bytes = rsa::private_component(&self.der, index as usize)?;
        Some(num_bigint::BigInt::from_bytes_be(
            num_bigint::Sign::Plus,
            bytes,
        ))
    }
}
