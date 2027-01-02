//! DER encoding of java.security.PKCS12Attribute values.

use num_bigint::{BigInt, BigUint};
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, Linker, Result};

use super::{
    GuestArray, bytes_array,
    cert_algorithm::checked_oid,
    cert_path::{der, next_element},
};
use crate::runtime_cli::archive::{
    Runtime, date_format,
    http::{char_array, units},
};

const OID_LIMIT: usize = 4_096;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GssOid.name(),
        |mut caller: Caller<'_, T>, op: i32, data: GuestArray, template: GuestArray| {
            // RFC 2743 section 3.2 exported name token for Kerberos V5.
            const HEADER: &[u8] = &[4, 1, 0, 11, 6, 9, 42, 134, 72, 134, 247, 18, 1, 2, 2];
            if op == 0 || op == 2 {
                let Ok(text) = String::from_utf16(&units(&mut caller, &data)?) else {
                    return Ok(None);
                };
                let encoded = if op == 0 {
                    let Some(body) = oid_bytes(&text) else {
                        return Ok(None);
                    };
                    der(6, &body)
                } else {
                    let mut token = HEADER.to_vec();
                    token.extend_from_slice(&u32::try_from(text.len())?.to_be_bytes());
                    token.extend_from_slice(text.as_bytes());
                    token
                };
                return Ok(Some(bytes_array(&mut caller, &template, &encoded)?));
            }
            let length = i32::try_from(data.len(&caller)?)?;
            let bytes = super::super::read_bytes(&mut caller, &data, 0, length)?;
            let text = (|| match op {
                1 => {
                    let mut tail = bytes.as_slice();
                    let (6, body) = next_element(&mut tail)? else {
                        return None;
                    };
                    if !tail.is_empty() {
                        return None;
                    }
                    decode_oid(body)
                }
                3 => {
                    let rest = bytes.strip_prefix(HEADER)?;
                    let (len, rest) = rest.split_at_checked(4)?;
                    if u32::from_be_bytes(len.try_into().ok()?) as usize != rest.len() {
                        return None;
                    }
                    String::from_utf8(rest.to_vec()).ok()
                }
                4 => std::str::from_utf8(&bytes).ok().map(str::to_owned),
                _ => None,
            })();
            text.map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::Pkcs12AttributeEncode.name(),
        |mut caller: Caller<'_, T>, name: GuestArray, value: GuestArray, template: GuestArray| {
            let name = String::from_utf16_lossy(&units(&mut caller, &name)?);
            let value: String = char::decode_utf16(units(&mut caller, &value)?)
                .map(|character| character.unwrap_or('?'))
                .collect();
            encode(&name, &value)
                .map(|encoded| bytes_array(&mut caller, &template, &encoded))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::Pkcs12AttributeDecode.name(),
        move |mut caller: Caller<'_, T>,
              encoded: GuestArray,
              template: GuestArray,
              release: i32| {
            let length = i32::try_from(encoded.len(&caller)?)?;
            let encoded = super::super::read_bytes(&mut caller, &encoded, 0, length)?;
            let decoded = decode(&encoded, |millis| {
                date_format::describe(runtime(caller.data_mut()), release, millis)
            });
            let (name, value) = match decoded {
                Ok(value) => value,
                Err(error) => return Ok((error as i32, None, None)),
            };
            let name = char_array(&mut caller, &template, name.encode_utf16())?;
            let value = char_array(&mut caller, &template, value.encode_utf16())?;
            Ok((0, Some(name), Some(value)))
        },
    )?;
    Ok(())
}

pub(super) fn encode(name: &str, value: &str) -> Option<Vec<u8>> {
    let mut attribute = der(0x06, &oid_bytes(name)?);
    let mut members = Vec::new();
    if let Some(list) = value
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
    {
        let trimmed = list.trim_end_matches(", ");
        if list.is_empty() || !trimmed.is_empty() {
            for value in trimmed.split(", ") {
                append_value(&mut members, value);
            }
        }
    } else {
        append_value(&mut members, value);
    }
    attribute.extend(der(0x31, &members));
    Some(der(0x30, &attribute))
}

fn append_value(target: &mut Vec<u8>, value: &str) {
    if let Some(bytes) = hex_octets(value) {
        let first = bytes
            .iter()
            .position(|&byte| byte != 0)
            .unwrap_or(bytes.len());
        target.extend(der(0x04, &bytes[first..]));
    } else {
        target.extend(der(0x0c, value.as_bytes()));
    }
}

fn hex_octets(value: &str) -> Option<Vec<u8>> {
    let mut pairs = value.split(':');
    let first = pairs.next()?;
    let second = pairs.next()?;
    std::iter::once(first)
        .chain(std::iter::once(second))
        .chain(pairs)
        .map(|pair| {
            (pair.len() == 2 && pair.bytes().all(|byte| byte.is_ascii_hexdigit()))
                .then(|| u8::from_str_radix(pair, 16).ok())?
        })
        .collect()
}

pub(super) fn oid_bytes(name: &str) -> Option<Vec<u8>> {
    let mut parts = name.split('.');
    let first = parts.next()?.parse::<u32>().ok()?;
    if first > 2 {
        return None;
    }
    let mut second = oid_part(parts.next()?)?;
    if first < 2 && second >= BigUint::from(40u32) {
        return None;
    }
    second += first * 40;
    let mut bytes = Vec::new();
    append_oid_part(second, &mut bytes)?;
    for part in parts {
        append_oid_part(oid_part(part)?, &mut bytes)?;
    }
    Some(bytes)
}

fn oid_part(part: &str) -> Option<BigUint> {
    let part = part.strip_prefix('+').unwrap_or(part);
    if part.is_empty()
        || part.len() > OID_LIMIT * 3
        || !part.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    BigUint::parse_bytes(part.as_bytes(), 10)
}

fn append_oid_part(part: BigUint, bytes: &mut Vec<u8>) -> Option<()> {
    let digits = part.to_radix_be(128);
    if bytes.len().checked_add(digits.len())? > OID_LIMIT {
        return None;
    }
    let (&last, prefix) = digits.split_last()?;
    bytes.extend(prefix.iter().map(|digit| digit | 0x80));
    bytes.push(last);
    Some(())
}

#[derive(Clone, Copy)]
#[repr(i32)]
enum DecodeError {
    Invalid = 1,
    Truncated = abi::crypto::ATTRIBUTE_TRUNCATED,
}

fn read_element<'a>(bytes: &mut &'a [u8]) -> std::result::Result<(u8, &'a [u8]), DecodeError> {
    let input = *bytes;
    next_element(bytes).ok_or_else(|| {
        if input.get(1).is_some_and(|length| *length >= 0x80) {
            DecodeError::Invalid
        } else {
            DecodeError::Truncated
        }
    })
}

fn decode(
    mut encoded: &[u8],
    mut describe_date: impl FnMut(i64) -> Vec<u16>,
) -> std::result::Result<(String, String), DecodeError> {
    let (0x30, mut attribute) = read_element(&mut encoded)? else {
        return Err(DecodeError::Invalid);
    };
    let (0x06, name) = read_element(&mut attribute)? else {
        return Err(DecodeError::Invalid);
    };
    let (0x31, mut values) = read_element(&mut attribute)? else {
        return Err(DecodeError::Invalid);
    };
    if !attribute.is_empty() {
        return Err(DecodeError::Invalid);
    }

    let name = decode_oid(name).ok_or(DecodeError::Invalid)?;
    let mut text = Vec::new();
    while !values.is_empty() {
        let (tag, value) = read_element(&mut values)?;
        text.push(decode_value(tag, value, &mut describe_date).ok_or(DecodeError::Invalid)?);
    }
    let value = if text.len() == 1 {
        text.pop().unwrap()
    } else {
        format!("[{}]", text.join(", "))
    };
    Ok((name, value))
}

fn decode_oid(oid: &[u8]) -> Option<String> {
    checked_oid(oid, OID_LIMIT)
}

fn decode_value(
    tag: u8,
    bytes: &[u8],
    describe_date: &mut impl FnMut(i64) -> Vec<u16>,
) -> Option<String> {
    Some(match tag {
        0x01 => {
            let [value] = bytes else { return None };
            (*value != 0).to_string()
        }
        0x02 => integer(bytes)?.to_string(),
        0x06 => decode_oid(bytes)?,
        0x0c => String::from_utf8_lossy(bytes).into_owned(),
        0x13 | 0x16 => bytes
            .iter()
            .map(|&byte| {
                if byte.is_ascii() {
                    char::from(byte)
                } else {
                    char::REPLACEMENT_CHARACTER
                }
            })
            .collect(),
        0x14 | 0x1b => bytes.iter().copied().map(char::from).collect(),
        0x17 | 0x18 => String::from_utf16_lossy(&describe_date(time_millis(tag, bytes)?)),
        0x1e => {
            let (words, tail) = bytes.as_chunks::<2>();
            let words: Vec<_> = words
                .iter()
                .copied()
                .map(u16::from_be_bytes)
                .chain(tail.first().map(|_| 0xfffd))
                .collect();
            String::from_utf16_lossy(&words)
        }
        _ => hex_string(bytes),
    })
}

pub(super) fn hex_string(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(bytes.len().saturating_mul(3));
    for byte in bytes {
        if !text.is_empty() {
            text.push(':');
        }
        write!(text, "{byte:02x}").unwrap();
    }
    text
}

fn integer(bytes: &[u8]) -> Option<BigInt> {
    (!bytes.is_empty()).then(|| BigInt::from_signed_bytes_be(bytes))
}

fn time_millis(tag: u8, bytes: &[u8]) -> Option<i64> {
    use jiff::{civil::DateTime, tz::Offset};

    let text = std::str::from_utf8(bytes).ok()?;
    let zone_start = text.find(['Z', '+', '-'])?;
    let (local, zone) = text.split_at(zone_start);
    let offset = match zone.as_bytes() {
        b"Z" => Offset::UTC,
        [sign @ (b'+' | b'-'), h1, h2, m1, m2] => {
            let hours = decimal(&[*h1, *h2])?;
            let minutes = decimal(&[*m1, *m2])?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            let seconds = hours * 3600 + minutes * 60;
            Offset::from_seconds(if *sign == b'-' { -seconds } else { seconds }).ok()?
        }
        _ => return None,
    };
    let (time, fraction) = local
        .split_once(['.', ','])
        .map_or((local, ""), |pair| pair);
    if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let year_len = if tag == 0x17 { 2 } else { 4 };
    let (year, rest) = time.as_bytes().split_at_checked(year_len)?;
    let year = decimal(year)?;
    let year = if tag == 0x17 {
        year + if year < 50 { 2_000 } else { 1_900 }
    } else {
        year
    };
    let (month, day, hour, minute, second) = match rest {
        [a, b, c, d, e, f, g, h] => ([*a, *b], [*c, *d], [*e, *f], [*g, *h], *b"00"),
        [a, b, c, d, e, f, g, h, i, j] => ([*a, *b], [*c, *d], [*e, *f], [*g, *h], [*i, *j]),
        _ => return None,
    };
    let local = DateTime::new(
        year as i16,
        decimal(&month)? as i8,
        decimal(&day)? as i8,
        decimal(&hour)? as i8,
        decimal(&minute)? as i8,
        decimal(&second)? as i8,
        0,
    )
    .ok()?;
    Some(offset.to_timestamp(local).ok()?.as_millisecond())
}

fn decimal(bytes: &[u8]) -> Option<i32> {
    bytes.iter().try_fold(0, |value, byte| {
        byte.is_ascii_digit()
            .then(|| value * 10 + i32::from(byte - b'0'))
    })
}

#[cfg(test)]
mod native_metadata_tests {
    use super::*;
    #[test]
    fn wide_oid_arcs_and_signed_values() {
        for name in [
            "0.0",
            "1.39.0",
            "2.40.127.128",
            "2.18446744073709551616.340282366920938463463374607431768211456",
        ] {
            let bytes = oid_bytes(name).unwrap();
            assert_eq!(decode_oid(&bytes).as_deref(), Some(name));
        }
        assert!(oid_bytes("1.40").is_none());
        assert!(integer(&[]).is_none());
        assert_eq!(integer(&[0xff, 0x7f]).unwrap().to_string(), "-129");
        assert_eq!(integer(&[0, 0x80]).unwrap().to_string(), "128");
    }
}
