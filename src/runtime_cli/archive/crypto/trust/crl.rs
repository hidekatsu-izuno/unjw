//! Read CRL and revoked-entry metadata from the same OpenSSL objects used by PKIX.
use super::cert_path::{element, next_element};
use super::*;
use crate::runtime_cli::archive::crypto::read_bytes;
use crate::runtime_cli::archive::http::char_array;
use openssl::{asn1::Asn1Time, bn::BigNum, x509::X509Revoked};
use wasmtime::format_err;

fn body(der: &[u8]) -> Option<&[u8]> {
    let mut data = der;
    let (0x30, seq) = next_element(&mut data)? else {
        return None;
    };
    Some(seq)
}

fn extensions(der: &[u8], entry: bool) -> Option<&[u8]> {
    let mut tbs = body(der)?;
    if entry {
        next_element(&mut tbs)?;
        next_element(&mut tbs)?;
        return body(tbs);
    }
    tbs = body(tbs)?;
    while !tbs.is_empty() {
        let (tag, value) = next_element(&mut tbs)?;
        if tag == 0xa0 {
            return body(value);
        }
    }
    None
}

fn extension<'a>(der: &'a [u8], entry: bool, oid: &str) -> Option<&'a [u8]> {
    let mut list = extensions(der, entry)?;
    while !list.is_empty() {
        let (_, mut ext) = next_element(&mut list)?;
        let (_, id) = next_element(&mut ext)?;
        if cert_algorithm::oid_string(id).ok()? == oid {
            if ext.first() == Some(&1) {
                next_element(&mut ext)?;
            }
            return Some(ext);
        }
    }
    None
}

fn number(mut data: &[u8]) -> Option<BigNum> {
    let (4, mut contents) = next_element(&mut data)? else {
        return None;
    };
    let (2, bytes) = next_element(&mut contents)? else {
        return None;
    };
    if !data.is_empty() || !contents.is_empty() || bytes.first()? & 128 != 0 {
        return None;
    }
    BigNum::from_slice(bytes).ok()
}

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    let epoch = Asn1Time::from_unix(0)?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlDate.name(),
        move |caller: Caller<'_, T>, h: Handle, mode: i32| {
            let t = if mode == 2 {
                object::<X509Revoked, _>(&caller, &h)?.revocation_date()
            } else {
                let crl = object::<Arc<X509Crl>, _>(&caller, &h)?;
                if mode == 0 {
                    crl.last_update()
                } else if let Some(next) = crl.next_update() {
                    next
                } else {
                    return Ok(i64::MIN);
                }
            };
            let diff = epoch.diff(t)?;
            Ok((diff.days as i64 * 86400 + diff.secs as i64) * 1000)
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlInteger.name(),
        |caller: Caller<'_, T>, h: Handle, mode: i32| {
            if mode == 2 {
                return Ok(i32::from(
                    extensions(&object::<X509Revoked, _>(&caller, &h)?.to_der()?, true).is_some(),
                ));
            }
            let crl = object::<Arc<X509Crl>, _>(&caller, &h)?;
            if mode == 1 {
                return Ok(crl.get_revoked().map_or(0, |v| v.len() as i32));
            }
            let der = crl.to_der()?;
            Ok(
                if body(&der).and_then(body).and_then(|s| s.first()) == Some(&2) {
                    2
                } else {
                    1
                },
            )
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlBinary.name(),
        |mut caller: Caller<'_, T>, h: Handle, mode: i32, template: GuestArray| {
            let der = if mode == 3 {
                object::<X509Revoked, _>(&caller, &h)?.to_der()?
            } else {
                object::<Arc<X509Crl>, _>(&caller, &h)?.to_der()?
            };
            let mut seq = body(&der).ok_or_else(|| format_err!("invalid CRL"))?;
            let data = match mode {
                0 => &seq[..element(seq).ok_or_else(|| format_err!("invalid TBS"))?.2],
                1 => {
                    next_element(&mut seq);
                    next_element(&mut seq);
                    next_element(&mut seq)
                        .and_then(|(_, v)| v.get(1..))
                        .ok_or_else(|| format_err!("invalid signature"))?
                }
                2 => {
                    let (_, params) = cert_algorithm::algorithm(&der)
                        .ok_or_else(|| format_err!("invalid CRL algorithm"))?;
                    if params.is_empty() || params == [5, 0] {
                        return Ok(None);
                    }
                    params
                }
                _ => &der[..],
            };
            bytes_array(&mut caller, &template, data).map(Some)
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlAlgorithm.name(),
        |mut caller: Caller<'_, T>, h: Handle, oid: i32, template: GuestArray| {
            let der = object::<Arc<X509Crl>, _>(&caller, &h)?.to_der()?;
            let (id, _) = cert_algorithm::algorithm(&der)
                .ok_or_else(|| format_err!("invalid CRL algorithm"))?;
            let id = cert_algorithm::oid_string(id)?;
            let text = if oid != 0 {
                &id
            } else {
                cert_algorithm::name(&id)
            };
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlEntryAt.name(),
        |mut caller: Caller<'_, T>, h: Handle, i: i32| {
            let crl = object::<Arc<X509Crl>, _>(&caller, &h)?;
            let entry = crl
                .get_revoked()
                .and_then(|s| s.get(i as usize))
                .ok_or_else(|| format_err!("invalid entry"))?
                .to_owned()?;
            ExternRef::new(&mut caller, entry)
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlSerial.name(),
        |mut caller: Caller<'_, T>, h: Handle| {
            let serial = object::<X509Revoked, _>(&caller, &h)?
                .serial_number()
                .to_bn()?;
            ExternRef::new(&mut caller, crate::runtime_cli::archive::crypto::java_integer(&serial))
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlNumber.name(),
        |mut caller: Caller<'_, T>, bytes: GuestArray| {
            let len = bytes.len(&caller)? as i32;
            let der = read_bytes(&mut caller, &bytes, 0, len)?;
            number(&der)
                .map(|v| ExternRef::new(&mut caller, crate::runtime_cli::archive::crypto::java_integer(&v)))
                .transpose()
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::CrlExtension.name(),
        |mut caller: Caller<'_, T>,
         h: Handle,
         entry: i32,
         oid: GuestArray,
         template: GuestArray| {
            let oid = string(&mut caller, &oid)?;
            let der = if entry != 0 {
                object::<X509Revoked, _>(&caller, &h)?.to_der()?
            } else {
                object::<Arc<X509Crl>, _>(&caller, &h)?.to_der()?
            };
            extension(&der, entry != 0, &oid)
                .map(|v| bytes_array(&mut caller, &template, v))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn oids<T: 'static>(
    caller: &Caller<'_, T>,
    h: &Handle,
    mode: i32,
) -> Result<Option<Vec<String>>> {
    let entry = mode >= 20;
    let der = if entry {
        object::<X509Revoked, _>(caller, h)?.to_der()?
    } else {
        object::<Arc<X509Crl>, _>(caller, h)?.to_der()?
    };
    let Some(mut list) = extensions(&der, entry) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    while !list.is_empty() {
        let (_, mut ext) =
            next_element(&mut list).ok_or_else(|| format_err!("invalid CRL extension"))?;
        let (_, id) = next_element(&mut ext).ok_or_else(|| format_err!("invalid CRL OID"))?;
        let critical = ext.first() == Some(&1);
        if critical == (mode % 10 != 0) {
            let id = cert_algorithm::oid_string(id)?;
            if mode % 10 == 3
                && matches!(
                    id.as_str(),
                    "2.5.29.20"
                        | "2.5.29.21"
                        | "2.5.29.24"
                        | "2.5.29.27"
                        | "2.5.29.28"
                        | "2.5.29.29"
                        | "2.5.29.35"
                        | "2.5.29.46"
                )
            {
                continue;
            }
            out.push(id);
        }
    }
    Ok(Some(out))
}
