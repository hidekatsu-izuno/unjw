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
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(version) =
                super::certificate_fields(&caller, &certificate)?.and_then(|cert| cert.java_version())
            {
                return Ok(version);
            }
            Ok(super::decoded_certificate(&caller, &certificate)?.version() + 1)
        },
    )?;
    let epoch = Asn1Time::from_unix(0)?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateDate.name(),
        move |caller: Caller<'_, T>, certificate: Handle, after: i32| {
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(time) = super::certificate_fields(&caller, &certificate)?
                .and_then(|cert| validity_millis(cert.validity, after != 0))
            {
                return Ok(time);
            }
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
                let Some((3, [_, signature @ ..])) = unjw_crypto::der::next_element(&mut rest)
                else {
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

// RFC 5280 section 4.1.2.5. Leave non-profile date forms to the existing decoder.
#[cfg(any(test, windows, target_os = "macos"))]
fn validity_millis(mut validity: &[u8], after: bool) -> Option<i64> {
    use unjw_crypto::der::next_element;
    let first = next_element(&mut validity)?;
    let second = next_element(&mut validity)?;
    if !validity.is_empty() {
        return None;
    }
    let (tag, time) = if after { second } else { first };
    let digits = time.strip_suffix(b"Z")?;
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let pair = |i: usize| (digits[i] - b'0') * 10 + digits[i + 1] - b'0';
    let (year, pos) = match (tag, digits.len()) {
        (0x17, 12) => {
            let year = i16::from(pair(0));
            (if year < 50 { 2000 + year } else { 1900 + year }, 2)
        }
        (0x18, 14) => (100 * i16::from(pair(0)) + i16::from(pair(2)), 4),
        _ => return None,
    };
    let civil = jiff::civil::DateTime::new(
        year,
        pair(pos) as i8,
        pair(pos + 2) as i8,
        pair(pos + 4) as i8,
        pair(pos + 6) as i8,
        pair(pos + 8) as i8,
        0,
    )
    .ok()?;
    Some(
        jiff::tz::TimeZone::UTC
            .to_timestamp(civil)
            .ok()?
            .as_millisecond(),
    )
}

#[test]
fn native_metadata_tests_validity() {
    let cycle = b"\x17\x0d500101000000Z\x17\x0d491231235959Z";
    assert_eq!(validity_millis(cycle, false), Some(-631152000000));
    assert_eq!(validity_millis(cycle, true), Some(2524607999000));
    let general = b"\x17\x0d700101000000Z\x18\x0f20500101000000Z";
    assert_eq!(validity_millis(general, false), Some(0));
    assert_eq!(validity_millis(general, true), Some(2524608000000));
    assert_eq!(validity_millis(&general[..31], true), None);
    assert_eq!(
        validity_millis(b"\x17\x0d700101000000Z\x17\x0d010229000000Z", true),
        None
    );
}
