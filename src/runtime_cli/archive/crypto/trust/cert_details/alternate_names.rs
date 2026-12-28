//! Decode the X.509 subject and issuer alternative-name extensions.

mod selector_names;

use std::net::{Ipv4Addr, Ipv6Addr};

use foreign_types::{ForeignType, ForeignTypeRef};
use openssl::{
    asn1::Asn1Object,
    x509::{X509, X509Ref},
};
use openssl_sys as ffi;
use wasmtime::{Caller, ExternRef, Linker, Result};

use crate::runtime_cli::{
    archive::http::{char_array, string},
    http_io::{GuestBytes, bytes_array},
};

use super::super::{
    cert_path::{self, der},
    principal::{self, der_oid as oid},
};
use super::{GuestArray, Handle, Import, abi, object, usage};

#[derive(Clone)]
enum Value {
    Text(String),
    Der(Vec<u8>),
}

#[derive(Clone)]
struct Name {
    kind: i32,
    value: Value,
    other: Option<(String, Value)>,
}

enum Names {
    Valid(Vec<Name>),
    Invalid(String),
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    selector_names::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateExtensionValue.name(),
        |mut caller: Caller<'_, T>,
         certificate: Handle,
         oid: Option<GuestArray>,
         template: GuestArray| {
            let Some(oid) = oid else { return Ok(None) };
            let oid = string(&mut caller, &oid)?;
            let value = extension_value(object::<X509, _>(&caller, &certificate)?, &oid)
                .map(|value| der(0x04, value));
            value
                .map(|value| bytes_array(&mut caller, &template, &value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateIdentifierMatch.name(),
        |mut caller: Caller<'_, T>, extension: Option<GuestArray>, criterion: GuestArray| {
            let Some(extension) = extension else {
                return Ok(0);
            };
            let read = |caller: &mut Caller<'_, T>, array: &GuestArray| -> Result<Vec<u8>> {
                let length = i32::try_from(array.len(&*caller)?)?;
                let mut value = vec![0; length as usize];
                GuestBytes::new(&*caller, array, 0, length)?.copy_to(caller, 0, &mut value)?;
                Ok(value)
            };
            let raw = read(&mut caller, &extension)?;
            let mut input = raw.as_slice();
            let Some((4, inner)) = cert_path::next_element(&mut input) else {
                return Ok(0);
            };
            Ok(i32::from(
                input.is_empty() && inner == read(&mut caller, &criterion)?,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateExtensionOids.name(),
        |mut caller: Caller<'_, T>,
         certificate: Option<Handle>,
         encoded: Option<GuestArray>,
         mode: i32| {
            let oids = if mode >= 10 {
                let Some(handle) = certificate else {
                    return Ok((None, -1));
                };
                let result = super::super::crl::oids(&caller, &handle, mode)?;
                if mode % 10 == 3 {
                    return Ok((None, i32::from(result.is_some_and(|v| !v.is_empty()))));
                }
                let Some(list) = result else {
                    return Ok((None, -1));
                };
                list
            } else if let Some(certificate) = certificate {
                let cert = object::<X509, _>(&caller, &certificate)?;
                if mode == 3 {
                    // SAFETY: the guest handle owns a live OpenSSL certificate.
                    let flags = unsafe { ffi::X509_get_extension_flags(cert.as_ptr()) };
                    return Ok((None, i32::from(flags & ffi::EXFLAG_CRITICAL != 0)));
                }
                let Some(oids) = extension_oids(cert, mode) else {
                    return Ok((None, -1));
                };
                oids
            } else {
                let Some(array) = encoded else {
                    return Ok((None, -1));
                };
                let length = i32::try_from(array.len(&caller)?)?;
                let mut raw = vec![0; length as usize];
                GuestBytes::new(&caller, &array, 0, length)?.copy_to(&mut caller, 0, &mut raw)?;
                let mut input = raw.as_slice();
                let Some((4, inner)) = cert_path::next_element(&mut input) else {
                    return Ok((None, -2));
                };
                if !input.is_empty() {
                    return Ok((None, -2));
                }
                let Some(oids) = eku(inner) else {
                    return Ok((None, -2));
                };
                oids
            };
            let count = i32::try_from(oids.len())?;
            let names = oids
                .into_iter()
                .map(|text| Name {
                    kind: 0,
                    value: Value::Text(text),
                    other: None,
                })
                .collect();
            Ok((
                Some(ExternRef::new(&mut caller, Names::Valid(names))?),
                count,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateAltNames.name(),
        |mut caller: Caller<'_, T>,
         certificate: Option<Handle>,
         encoded: Option<GuestArray>,
         issuer: i32,
         release: i32| {
            let names = if let Some(certificate) = certificate {
                let cert = object::<X509, _>(&caller, &certificate)?;
                let nid = if issuer == 0 {
                    ffi::NID_subject_alt_name
                } else {
                    ffi::NID_issuer_alt_name
                };
                let Some(value) = usage::extension(cert, nid) else {
                    return Ok((None, -1));
                };
                // The platform provider omits unparseable optional extensions.
                match names(value, release) {
                    Ok(names) => Ok(names),
                    Err(_) => return Ok((None, -1)),
                }
            } else {
                let Some(encoded) = encoded else {
                    return Ok((None, -1));
                };
                let length = i32::try_from(encoded.len(&caller)?)?;
                let mut value = vec![0; length as usize];
                GuestBytes::new(&caller, &encoded, 0, length)?.copy_to(
                    &mut caller,
                    0,
                    &mut value,
                )?;
                names_from_extension(&value, release)
            };
            let (names, count) = match names {
                Ok(names) => {
                    let count = i32::try_from(names.len())?;
                    (Names::Valid(names), count)
                }
                Err(message) => (Names::Invalid(message), -2),
            };
            Ok((Some(ExternRef::new(&mut caller, names)?), count))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateAltName.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         index: i32,
         bytes: GuestArray,
         chars: GuestArray| {
            let names = object::<Names, _>(&caller, &handle)?;
            let (kind, value, other) = match names {
                Names::Valid(all) => {
                    let name = all
                        .get(index as usize)
                        .ok_or_else(|| wasmtime::format_err!("invalid alternative name index"))?;
                    (name.kind, name.value.clone(), name.other.clone())
                }
                Names::Invalid(message) => (0, Value::Text(message.clone()), None),
            };
            let (text, value) = array(&mut caller, &bytes, &chars, value)?;
            let (oid, extra_text, extra) = match other {
                Some((oid, extra)) => {
                    let oid = char_array(&mut caller, &chars, oid.encode_utf16())?;
                    let (text, array) = array(&mut caller, &bytes, &chars, extra)?;
                    (Some(oid), text, Some(array))
                }
                None => (None, 0, None),
            };
            Ok((kind, text, value, oid, extra_text, extra))
        },
    )?;
    Ok(())
}

fn array<T>(
    caller: &mut Caller<'_, T>,
    bytes: &GuestArray,
    chars: &GuestArray,
    value: Value,
) -> Result<(i32, GuestArray)> {
    match value {
        Value::Text(value) => Ok((1, char_array(caller, chars, value.encode_utf16())?)),
        Value::Der(value) => Ok((0, bytes_array(caller, bytes, &value)?)),
    }
}

fn extension_value<'a>(certificate: &'a X509Ref, oid: &str) -> Option<&'a [u8]> {
    if !oid
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return None;
    }
    let oid = Asn1Object::from_str(oid).ok()?;
    // SAFETY: both pointers are borrowed from live OpenSSL references.
    let index = unsafe { ffi::X509_get_ext_by_OBJ(certificate.as_ptr(), oid.as_ptr(), -1) };
    usage::extension_at(certificate, index)
}

fn names_from_extension(value: &[u8], release: i32) -> std::result::Result<Vec<Name>, String> {
    let (tag, start, end) = cert_path::element(value).ok_or("Too short")?;
    if tag != 4 {
        return Err(format!(
            "DerValue.getOctetString, not an Octet String: {tag}"
        ));
    }
    if end != value.len() {
        return Err("extra data at the end".into());
    }
    names(&value[start..end], release)
}

fn names(value: &[u8], release: i32) -> std::result::Result<Vec<Name>, String> {
    let (tag, start, end) = cert_path::element(value).ok_or("Too short")?;
    if tag != 0x30 || end != value.len() {
        return Err("Invalid encoding for GeneralNames.".into());
    }
    let mut input = &value[start..end];
    if input.is_empty() {
        return Err("No data available in passed DER encoded value.".into());
    }
    let mut names = Vec::new();
    while !input.is_empty() {
        let (tag, contents) = cert_path::next_element(&mut input).ok_or("Invalid GeneralName")?;
        names.push(name(tag, contents, release)?);
    }
    Ok(names)
}

fn name(tag: u8, value: &[u8], release: i32) -> std::result::Result<Name, String> {
    let content = match tag {
        0xa0 => return other_name(value, release >= 21),
        // These GeneralName alternatives are IA5String. Lossy conversion
        // would make distinct invalid names compare equal.
        0x81 | 0x82 | 0x86 if value.is_ascii() => Value::Text(ascii(value)),
        0x81 | 0x82 | 0x86 => return Err("Invalid IA5String in GeneralName".into()),
        0xa3 if release >= 11 => Value::Der(der(0x16, value)),
        0xa4 => Value::Text(principal::rfc2253_der(value).map_err(|error| error.to_string())?),
        0xa5 => Value::Der(edi(value)?),
        0x87 => Value::Text(ip(value).ok_or("Invalid IPAddressName")?),
        0x88 => Value::Text(oid(&der(6, value)).ok_or("Invalid OID name")?),
        _ => return Err(format!("Unrecognized GeneralName tag, ({})", tag & 0x1f)),
    };
    Ok(Name {
        kind: i32::from(tag & 0x1f),
        value: content,
        other: None,
    })
}

fn other_name(value: &[u8], modern: bool) -> std::result::Result<Name, String> {
    let mut input = value;
    let (6, _) = cert_path::next_element(&mut input).ok_or("Invalid encoding of Other-Name")?
    else {
        return Err("Invalid encoding of Other-Name".into());
    };
    let encoded_oid = &value[..value.len() - input.len()];
    let identity = oid(encoded_oid).ok_or("Invalid OtherName OID")?;
    let explicit = input;
    let (0xa0, unwrapped) =
        cert_path::next_element(&mut input).ok_or("Invalid encoding of Other-Name")?
    else {
        return Err("Invalid encoding of Other-Name".into());
    };
    if !input.is_empty() {
        return Err("Invalid encoding of Other-Name".into());
    }
    let (encoded, other) = if modern {
        let decoded =
            der_string(unwrapped).map_or_else(|| Value::Der(unwrapped.to_vec()), Value::Text);
        (der(0x30, value), Some((identity, decoded)))
    } else {
        let mut body = encoded_oid.to_vec();
        body.extend(der(0xa0, explicit));
        (der(0x30, &body), None)
    };
    Ok(Name {
        kind: 0,
        value: Value::Der(encoded),
        other,
    })
}

fn edi(mut input: &[u8]) -> std::result::Result<Vec<u8>, String> {
    let mut components = [None, None];
    while !input.is_empty() {
        let (tag, bytes) =
            cert_path::next_element(&mut input).ok_or("Invalid encoding of EDIPartyName")?;
        let component = match tag {
            0x80 => &mut components[0],
            0x81 => &mut components[1],
            _ => return Err("Invalid encoding of EDIPartyName".into()),
        };
        if component
            .replace(der_string(bytes).ok_or("Invalid EDIPartyName string")?)
            .is_some()
        {
            return Err("Invalid encoding of EDIPartyName".into());
        }
    }
    if components[1].is_none() {
        return Err("party cannot be missing".into());
    }
    let mut output = Vec::new();
    for (tag, content) in [0x80, 0x81].into_iter().zip(components) {
        if let Some(content) = content {
            let printable = content
                .chars()
                .map(|ch| if ch.is_ascii() { ch as u8 } else { b'?' })
                .collect::<Vec<_>>();
            output.extend(der(tag, &der(0x13, &printable)));
        }
    }
    Ok(der(0x30, &output))
}

fn ascii(value: &[u8]) -> String {
    value
        .iter()
        .map(|&byte| {
            if byte.is_ascii() {
                char::from(byte)
            } else {
                '\u{fffd}'
            }
        })
        .collect()
}

fn der_string(mut value: &[u8]) -> Option<String> {
    let (tag, data) = cert_path::next_element(&mut value)?;
    if !value.is_empty() {
        return None;
    }
    match tag {
        0x0c => Some(String::from_utf8_lossy(data).into_owned()),
        0x13 | 0x16 | 0x1b => Some(ascii(data)),
        0x14 => Some(data.iter().copied().map(char::from).collect()),
        0x1c => Some(
            data.chunks_exact(4)
                .map(|chunk| {
                    let scalar = u32::from_be_bytes(chunk.try_into().unwrap());
                    char::from_u32(scalar).unwrap_or('\u{fffd}')
                })
                .collect(),
        ),
        0x1e => {
            let units = data
                .chunks_exact(2)
                .map(|chunk| u16::from_be_bytes(chunk.try_into().unwrap()))
                .collect::<Vec<_>>();
            Some(String::from_utf16_lossy(&units))
        }
        _ => None,
    }
}

fn ip(value: &[u8]) -> Option<String> {
    if let Ok(address) = <[u8; 4]>::try_from(value) {
        return Some(Ipv4Addr::from(address).to_string());
    }
    if value.len() == 8 {
        return Some(format!("{}/{}", ip(&value[..4])?, ip(&value[4..])?));
    }
    if value.len() == 32 {
        let prefix = value[16..]
            .iter()
            .flat_map(|&byte| (0..8).rev().map(move |bit| (byte >> bit) & 1));
        let mut length = 0;
        for (index, bit) in prefix.enumerate() {
            if bit != 0 {
                if index != length {
                    return None;
                }
                length += 1;
            }
        }
        return Some(format!("{}/{}", ip(&value[..16])?, length));
    }
    let address = Ipv6Addr::from(<[u8; 16]>::try_from(value).ok()?);
    if let Some(mapped) = address.to_ipv4_mapped() {
        return Some(mapped.to_string());
    }
    Some(
        address
            .segments()
            .map(|segment| format!("{segment:x}"))
            .join(":"),
    )
}

fn extension_oids(cert: &X509Ref, mode: i32) -> Option<Vec<String>> {
    let mut result = Vec::new();
    if mode == 2 {
        return eku(extension_value(cert, "2.5.29.37")?);
    } else {
        // SAFETY: the X509 owns its extension list and OIDs throughout this loop.
        unsafe {
            let count = ffi::X509_get_ext_count(cert.as_ptr());
            if count <= 0 {
                return None;
            }
            for i in 0..count {
                let ext = ffi::X509_get_ext(cert.as_ptr(), i);
                if ext.is_null() {
                    return None;
                }
                if ffi::X509_EXTENSION_get_critical(ext) != mode {
                    continue;
                }
                let obj = ffi::X509_EXTENSION_get_object(ext);
                if obj.is_null() {
                    return None;
                }
                result.push(
                    principal::numeric_oid(openssl::asn1::Asn1ObjectRef::from_ptr(obj)).ok()?,
                );
            }
        }
    }
    Some(result)
}

fn eku(mut bytes: &[u8]) -> Option<Vec<String>> {
    let mut result = Vec::new();
    let (0x30, mut seq) = cert_path::next_element(&mut bytes)? else {
        return None;
    };
    if !bytes.is_empty() {
        return None;
    }
    while !seq.is_empty() {
        let before = seq;
        let (6, _) = cert_path::next_element(&mut seq)? else {
            return None;
        };
        result.push(oid(&before[..before.len() - seq.len()])?);
    }
    Some(result)
}
