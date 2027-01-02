//! Read Java certificate metadata from verified DER or library handles.

use openssl::asn1::Asn1Time;
use wasmtime::{Caller, Linker, Result};

use super::{GuestArray, Handle, Import, abi, bytes_array, object};

mod alternate_names;
mod selector;
mod usage;
pub(super) use usage::extension;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateVersion.name(),
        |caller: Caller<'_, T>, certificate: Handle| {
            Ok(super::decoded_certificate(&caller, &certificate)?.version() + 1)
        },
    )?;
    let epoch = Asn1Time::from_unix(0)?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateDate.name(),
        move |caller: Caller<'_, T>, certificate: Handle, after: i32| {
            let value = super::decoded_certificate(&caller, &certificate)?;
            let time = if after != 0 {
                value.not_after()
            } else {
                value.not_before()
            };
            let span = epoch.diff(time)?;
            Ok((i64::from(span.days) * 86_400 + i64::from(span.secs)) * 1_000)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBinary.name(),
        |mut caller: Caller<'_, T>, certificate: Handle, tbs: i32, template: GuestArray| {
            let encoded = super::encoded_certificate(&caller, &certificate)?;
            let (_, start, end) = super::cert_path::element(&encoded)
                .ok_or_else(|| wasmtime::format_err!("invalid certificate DER"))?;
            let body = &encoded[start..end];
            let (_, _, end) = super::cert_path::element(body)
                .ok_or_else(|| wasmtime::format_err!("invalid certificate TBS data"))?;
            if tbs == 0 {
                let mut rest = &body[end..];
                let Some((0x30, _)) = unjw_crypto::der::next_element(&mut rest) else {
                    return Err(wasmtime::format_err!("invalid certificate algorithm"));
                };
                let Some((3, [_, signature @ ..])) = unjw_crypto::der::next_element(&mut rest) else {
                    return Err(wasmtime::format_err!("invalid certificate signature"));
                };
                return bytes_array(&mut caller, &template, signature);
            }
            bytes_array(&mut caller, &template, &body[..end])
        },
    )?;
    usage::link(linker)?;
    selector::link(linker)?;
    alternate_names::link(linker)
}
