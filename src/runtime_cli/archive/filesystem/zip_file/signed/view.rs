//! Materialize signer certificate chains for an authenticated JarFile entry.

use crate::runtime_cli::MutexExt;
use wasmtime::{ArrayRef, ArrayRefPre, Rooted, StructRef, Val};
use openssl::x509::X509;

use super::super::*;
use crate::runtime_cli::archive::crypto::certificate_array;

pub(in crate::runtime_cli::archive::filesystem::zip_file) fn chains<T: 'static>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    name: GuestArray,
    outer: GuestArray,
    inner: GuestArray,
    certificate: Rooted<StructRef>,
) -> Result<Option<GuestArray>> {
    let units = units(&mut caller, &name)?;
    let Ok(name) = String::from_utf16(&units) else {
        return Ok(None);
    };
    let archive = archive(&caller, &handle)?;
    if !archive.verified.lock_unpoisoned().contains(&name) {
        return Ok(None);
    }
    let Some(Ok(plan)) = archive.signing.get() else {
        return Ok(None);
    };
    let Some(entry) = plan.entry(&name) else {
        return Ok(None);
    };
    let signers = entry.chains();
    materialize(&mut caller, outer, &inner, &certificate, signers).map(Some)
}

pub(super) fn materialize<T>(
    caller: &mut Caller<'_, T>,
    outer: GuestArray,
    inner: &GuestArray,
    certificate: &Rooted<StructRef>,
    signers: Vec<Vec<std::sync::Arc<[u8]>>>,
) -> Result<GuestArray> {
    let ty = outer.ty(&*caller)?;
    let array = ArrayRefPre::new(&mut *caller, ty);
    let mut values = Vec::with_capacity(signers.len());
    for signer in signers {
        let signer = signer.iter().map(|der| X509::from_der(der))
            .collect::<std::result::Result<Vec<_>,_>>()?;
        let chain = certificate_array(caller, inner, certificate, signer)?;
        values.push(Val::AnyRef(Some(chain.to_anyref().into())));
    }
    ArrayRef::new_fixed(caller, &array, &values)
}
