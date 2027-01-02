//! OpenSSL decoding for certificates and revocation lists in framed streams.

use crate::runtime_cli::MutexExt;
#[cfg(not(any(windows, target_os = "macos")))]
use openssl::pkcs7::Pkcs7;
use openssl::x509::{X509, X509Crl};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef};

use super::{
    Arc, Block, GuestArray, Handle, Import, abi, certificate_array, next_element, parse_pkcs7,
    state,
};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBlockDecode.name(),
        |mut caller: Caller<'_, T>, handle: Handle, crl: i32| {
            let block = state::<Block, _>(&caller, &handle)?;
            let block = block.lock_unpoisoned();
            let bytes = block.bytes();
            if crl != 0 {
                X509Crl::from_der(bytes)
                    .ok()
                    .map(|value| ExternRef::new(&mut caller, Arc::new(value)))
                    .transpose()
            } else {
                X509::from_der(bytes)
                    .ok()
                    .map(|value| ExternRef::new(&mut caller, value))
                    .transpose()
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBlockPkcs7Crls.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         prototype: Rooted<StructRef>| {
            let block = state::<Block, _>(&caller, &handle)?;
            let values = parse_crls(block.lock_unpoisoned().bytes());
            values
                .map(|crls| certificate_array(&mut caller, &array, &prototype, crls))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBlockPkcs7.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         prototype: Rooted<StructRef>| {
            let block = state::<Block, _>(&caller, &handle)?;
            let values = parse_pkcs7(block.lock_unpoisoned().bytes());
            values
                .map(|certs| certificate_array(&mut caller, &array, &prototype, certs))
                .transpose()
        },
    )?;
    Ok(())
}

#[cfg(any(windows, target_os = "macos"))]
fn parse_crls(bytes: &[u8]) -> Option<Vec<Arc<X509Crl>>> {
    use unjw_crypto::signed_data::SignedData;
    let signed = SignedData::parse(bytes)?;
    SignedData::entries(signed.crls.unwrap_or_default(), |item| {
        X509Crl::from_der(item).ok().map(Arc::new)
    })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn parse_crls(bytes: &[u8]) -> Option<Vec<Arc<X509Crl>>> {
    let signed = Pkcs7::from_der(bytes).ok()?;
    signed.signed()?;
    let canonical = signed.to_der().ok()?;
    let mut outer = canonical.as_slice();
    let mut content = der_field(&mut outer, 0x30)?;
    der_field(&mut content, 0x06)?;
    let mut explicit = der_field(&mut content, 0xa0)?;
    let mut body = der_field(&mut explicit, 0x30)?;
    der_field(&mut body, 0x02)?;
    der_field(&mut body, 0x31)?;
    der_field(&mut body, 0x30)?;
    if body.first() == Some(&0xa0) {
        der_field(&mut body, 0xa0)?;
    }
    let mut crls = Vec::new();
    if body.first() == Some(&0xa1) {
        let mut entries = der_field(&mut body, 0xa1)?;
        while !entries.is_empty() {
            let before = entries;
            der_field(&mut entries, 0x30)?;
            let value = X509Crl::from_der(&before[..before.len() - entries.len()]).ok()?;
            crls.push(Arc::new(value));
        }
    }
    Some(crls)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn der_field<'a>(bytes: &mut &'a [u8], tag: u8) -> Option<&'a [u8]> {
    let (actual, value) = next_element(bytes)?;
    (actual == tag).then_some(value)
}
