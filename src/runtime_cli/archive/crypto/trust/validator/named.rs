//! Decode a Java TrustAnchor supplied as an issuer name and public key.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use openssl::pkey::{PKey, Public};
use wasmtime::{Caller, Result};

use super::{Anchor, GuestArray};
use crate::runtime_cli::archive::{crypto::read_bytes, object::Payload as _};

pub(super) fn read<T>(
    caller: &mut Caller<'_, T>,
    anchors: &GuestArray,
    index: u32,
) -> Result<Option<Anchor>> {
    let value = anchors.get(&mut *caller, index)?;
    let Some(value) = value.anyref().flatten() else {
        return Ok(None);
    };
    let Some(anchor) = value.rooted_struct(&mut *caller)? else {
        return Ok(None);
    };
    let name = anchor.payload_field(&mut *caller, 0)?;
    let Some(name) = name.externref().flatten() else {
        return Ok(None);
    };
    let name = name.to_rooted(&mut *caller)?;
    let Some(name) = super::super::principal::from_handle(&*caller, &name)? else {
        return Ok(None);
    };
    let native_key = anchor.payload_field(&mut *caller, 1)?;
    if let Some(key) = native_key.externref().flatten() {
        let key = key.to_rooted(&mut *caller)?;
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(rsa) = crate::runtime_cli::archive::crypto::signature::keys::RsaPublic::get(caller, &key)? {
            return Ok(PKey::public_key_from_der(&rsa.encoded).ok().map(|key| Anchor::NameKey(name, key)));
        }
        if let Some(key) = crate::runtime_cli::archive::host_ref_opt::<PKey<Public>, _>(&*caller, &key)?
        {
            return Ok(Some(Anchor::NameKey(name, key.clone())));
        }
    }
    let encoded = anchor.payload_field(&mut *caller, 2)?;
    let Some(encoded) = encoded.anyref().flatten() else {
        return Ok(None);
    };
    let Some(encoded) = encoded.rooted_array(&mut *caller)? else {
        return Ok(None);
    };
    let length = encoded.len(&*caller)? as i32;
    let bytes = read_bytes(caller, &encoded, 0, length)?;
    Ok(PKey::public_key_from_der(&bytes)
        .ok()
        .map(|key| Anchor::NameKey(name, key)))
}
