//! Verify direct, complete CRLs supplied by Java CertStores.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::sync::Arc;

use openssl::x509::{CrlStatus, ReasonCode, X509Crl, X509CrlRef, X509KeyUsage};
use wasmtime::{Rooted, StructRef};

use super::*;
use crate::runtime_cli::archive::{crypto::read_bytes, object::Payload as _};

#[cfg(not(any(windows, target_os = "macos")))]
unsafe extern "C" {
    fn X509_CRL_get_signature_nid(crl: *const ffi::X509_CRL) -> std::ffi::c_int;
}

type GuestResult = (i32, i32, i64, i32, Option<Handle>);

struct Revoked {
    time: i64,
    reason: i32,
    issuer: Vec<u8>,
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathCheckCrls.name(),
        |mut caller: Caller<'_, T>,
         path: GuestArray,
         certificates: GuestArray,
         named: GuestArray,
         anchor_index: i32,
         sources: GuestArray,
         millis: i64|
         -> Result<GuestResult> {
            let mut chain = Vec::new();
            for index in 0..path.len(&caller)? {
                let Some(value) = certificate(&mut caller, &path, index)? else {
                    return Ok((status::REVOCATION_UNKNOWN, index as i32, 0, 0, None));
                };
                chain.push(value);
            }
            let Some(index) = u32::try_from(anchor_index).ok() else {
                return Ok((status::REVOCATION_UNKNOWN, -1, 0, 0, None));
            };
            let anchor = match certificate(&mut caller, &certificates, index)? {
                Some(cert) => Some(Anchor::Certificate(cert)),
                None => named::read(&mut caller, &named, index)?,
            };
            let Some(anchor) = anchor else {
                return Ok((
                    status::REVOCATION_UNKNOWN,
                    chain.len() as i32 - 1,
                    0,
                    0,
                    None,
                ));
            };
            let mut crls = Vec::new();
            for index in 0..sources.len(&caller)? {
                let value = sources.get(&mut caller, index)?;
                let Some(value) = value.anyref().flatten() else {
                    continue;
                };
                if let Some(native) = value.rooted_struct(&mut caller)? {
                    if let Some(crl) = from_struct(&mut caller, &native)? {
                        crls.push(crl);
                    }
                } else if let Some(array) = value.rooted_array(&mut caller)? {
                    let length = array.len(&caller)? as i32;
                    let bytes = read_bytes(&mut caller, &array, 0, length)?;
                    if let Ok(crl) = X509Crl::from_der(&bytes) {
                        crls.push(Arc::new(crl));
                    }
                }
            }
            match check(&chain, &anchor, &crls, millis)? {
                Ok(()) => Ok((status::OK, -1, 0, 0, None)),
                Err((index, None)) => Ok((status::REVOCATION_UNKNOWN, index, 0, 0, None)),
                Err((index, Some(entry))) => {
                    let authority = super::super::principal::from_der(&mut caller, &entry.issuer)?;
                    Ok((
                        status::REVOKED,
                        index,
                        entry.time,
                        entry.reason,
                        Some(authority),
                    ))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateInvalidityDate.name(),
        |mut caller: Caller<'_, T>, array: GuestArray| -> Result<i64> {
            let len = array.len(&caller)? as i32;
            let value = read_bytes(&mut caller, &array, 0, len)?;
            Ok(parse_invalidity_date(&value).unwrap_or(i64::MIN))
        },
    )?;
    Ok(())
}

fn parse_invalidity_date(mut value: &[u8]) -> Option<i64> {
    let (tag, contents) = cert_path::next_element(&mut value)?;
    if tag != 0x18 || !value.is_empty() {
        return None;
    }
    let zone = contents
        .iter()
        .position(|byte| matches!(byte, b'Z' | b'+' | b'-'))?;
    let (clock, zone) = contents.split_at(zone);
    let offset = match zone {
        b"Z" => 0,
        [sign @ (b'+' | b'-'), hours @ .., minute_tens, minute_ones] if hours.len() == 2 => {
            let hour = decimal(hours)?;
            let minute = decimal(&[*minute_tens, *minute_ones])?;
            if hour >= 24 || minute >= 60 {
                return None;
            }
            i64::from(hour * 60 + minute) * 60_000 * if *sign == b'+' { 1 } else { -1 }
        }
        _ => return None,
    };
    let (clock, millis) =
        if let Some(point) = clock.iter().position(|byte| matches!(byte, b'.' | b',')) {
            let digits = &clock[point + 1..];
            if point != 14 || digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
                return None;
            }
            let millis = digits
                .iter()
                .zip([100, 10, 1])
                .map(|(digit, place)| i32::from(digit - b'0') * place)
                .sum();
            (&clock[..point], millis)
        } else {
            (clock, 0)
        };
    if !matches!(clock.len(), 12 | 14) {
        return None;
    }
    let day = decimal(&clock[6..8])?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let second = if clock.len() == 14 {
        decimal(&clock[12..14])? as i8
    } else {
        0
    };
    let date = jiff::civil::DateTime::new(
        decimal(&clock[..4])? as i16,
        decimal(&clock[4..6])? as i8,
        1,
        decimal(&clock[8..10])? as i8,
        decimal(&clock[10..12])? as i8,
        second,
        millis * 1_000_000,
    )
    .ok()?
    .checked_add(jiff::Span::new().days(day - 1))
    .ok()?;
    let timestamp = jiff::tz::TimeZone::UTC.to_timestamp(date).ok()?;
    Some(timestamp.as_millisecond() - offset)
}

fn decimal(digits: &[u8]) -> Option<i32> {
    if digits.iter().all(u8::is_ascii_digit) {
        Some(
            digits
                .iter()
                .fold(0, |number, digit| number * 10 + i32::from(digit - b'0')),
        )
    } else {
        None
    }
}

fn from_struct<T>(
    caller: &mut Caller<'_, T>,
    value: &Rooted<StructRef>,
) -> Result<Option<Arc<X509Crl>>> {
    let handle = value.payload_field(&mut *caller, 0)?;
    let Some(handle) = handle.externref().flatten() else {
        return Ok(None);
    };
    let handle = handle.to_rooted(&mut *caller)?;
    Ok(crate::runtime_cli::archive::host_ref_opt::<Arc<X509Crl>, _>(&*caller, &handle)?
        .cloned())
}

fn check(
    chain: &[X509],
    anchor: &Anchor,
    crls: &[Arc<X509Crl>],
    millis: i64,
) -> std::result::Result<std::result::Result<(), (i32, Option<Revoked>)>, ErrorStack> {
    let epoch = Asn1Time::from_unix(0)?;
    let (mut name, mut key) = match anchor {
        Anchor::Certificate(cert) => (cert.subject_name(), cert.public_key()?),
        Anchor::NameKey(name, key) => (name.as_ref(), key.clone()),
    };
    let mut can_sign = true;
    for (index, cert) in chain.iter().enumerate().rev() {
        let mut covered = false;
        if can_sign {
            for crl in crls {
                if !current_direct_crl(crl, &epoch, millis, name, &key)? {
                    continue;
                }
                match crl.get_by_cert(cert) {
                    CrlStatus::NotRevoked => covered = true,
                    CrlStatus::Revoked(entry) => {
                        let time = time_millis(&epoch, entry.revocation_date())?;
                        if time < millis {
                            let reason = entry
                                .extension::<ReasonCode>()?
                                .map(|(critical, value)| {
                                    value.get_i64().map(|reason| {
                                        (reason as i32 & 255) | (i32::from(critical) << 8)
                                    })
                                })
                                .transpose()?
                                .unwrap_or(-1);
                            let issuer = crl.issuer_name().to_der()?;
                            return Ok(Err((
                                index as i32,
                                Some(Revoked {
                                    time,
                                    reason,
                                    issuer,
                                }),
                            )));
                        }
                        covered = true;
                    }
                    CrlStatus::RemoveFromCrl(_) => {}
                }
            }
        }
        if !covered {
            return Ok(Err((index as i32, None)));
        }
        name = cert.subject_name();
        key = cert.public_key()?;
        can_sign = cert
            .key_usage()
            .is_some_and(|usage| usage.contains(X509KeyUsage::CRL_SIGN));
    }
    Ok(Ok(()))
}

fn current_direct_crl(
    crl: &X509CrlRef,
    epoch: &Asn1TimeRef,
    millis: i64,
    name: &X509NameRef,
    key: &PKeyRef<Public>,
) -> std::result::Result<bool, ErrorStack> {
    // The SUN PKIX selector tolerates a 15 minute clock skew for CRL validity.
    const SKEW_MS: i64 = 15 * 60 * 1000;
    let Some(end) = crl.next_update() else {
        return Ok(false);
    };
    if millis.saturating_add(SKEW_MS) < time_millis(epoch, crl.last_update())?
        || millis.saturating_sub(SKEW_MS) > time_millis(epoch, end)?
        || !crl.issuer_name().try_cmp(name)?.is_eq()
        || !complete_crl(crl)
    {
        return Ok(false);
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        // The native signature allowlist excludes MD2 and MD5.
        Ok(unjw_crypto::certificate::verify_crl(&crl.to_der()?, &key.public_key_to_der()?)
            == Some(true))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        // SAFETY: the CRL remains alive throughout the call.
        let signature = Nid::from_raw(unsafe { X509_CRL_get_signature_nid(crl.as_ptr()) });
        let weak_signature = signature
            .signature_algorithms()
            .is_some_and(|algorithm| matches!(algorithm.digest, Nid::MD2 | Nid::MD5));
        Ok(!weak_signature && crl.verify(key).unwrap_or(false))
    }
}

fn complete_crl(crl: &X509CrlRef) -> bool {
    // SAFETY: extension pointers are borrowed during inspection of a live CRL.
    unsafe {
        (0..ffi::X509_CRL_get_ext_count(crl.as_ptr())).all(|index| {
            let extension = ffi::X509_CRL_get_ext(crl.as_ptr(), index);
            if extension.is_null() {
                return false;
            }
            let oid = ffi::X509_EXTENSION_get_object(extension);
            if oid.is_null() {
                return false;
            }
            let nid = ffi::OBJ_obj2nid(oid);
            !matches!(
                nid,
                ffi::NID_issuing_distribution_point | ffi::NID_delta_crl
            ) && ffi::X509_EXTENSION_get_critical(extension) == 0
        })
    }
}
