//! X.509 certification path encodings over OpenSSL certificate objects.

use crate::runtime_cli::MutexExt;
mod block;
mod native;

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use openssl::x509::X509;
#[cfg(not(any(windows, target_os = "macos")))]
use openssl::pkcs7::Pkcs7;
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef};

pub(super) use super::super::der::{der, element, next_element};
use super::super::read_bytes;
use super::{GuestArray, Handle, Import, abi, bytes_array, certificate_array, certificates, state};
use block::Block;

const PKI_PATH: i32 = 0;
const PKCS7: i32 = 1;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    native::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBlockStart.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, Arc::new(Mutex::new(Block::new()))),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBlockFeed.name(),
        |mut caller: Caller<'_, T>, block: Handle, input: GuestArray, count: i32| {
            let bytes = read_bytes(&mut caller, &input, 0, count.max(0))?;
            let block = state::<Block, _>(&caller, &block)?;
            Ok(block.lock_unpoisoned().feed(&bytes))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathEncode.name(),
        |mut caller: Caller<'_, T>, chain: GuestArray, encoding: i32, template: GuestArray| {
            let Some(chain) = certificates(&mut caller, &chain)? else {
                return Ok((2i32, None));
            };
            let mut certs = chain
                .iter()
                .map(|cert| cert.to_der())
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let encoded = match encoding {
                PKI_PATH => {
                    let mut unique = HashSet::new();
                    if certs.iter().any(|cert| !unique.insert(cert)) {
                        return Ok((1, None));
                    }
                    let body = certs.into_iter().rev().flatten().collect::<Vec<_>>();
                    der(0x30, &body)
                }
                PKCS7 => {
                    certs.sort();
                    encode_pkcs7(certs)
                }
                _ => return Ok((2, None)),
            };
            Ok((0, Some(bytes_array(&mut caller, &template, &encoded)?)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathDecode.name(),
        |mut caller: Caller<'_, T>,
         input: Handle,
         encoding: i32,
         array: GuestArray,
         prototype: Rooted<StructRef>| {
            let block = state::<Block, _>(&caller, &input)?;
            let bytes = block.lock_unpoisoned().take();
            let path = match encoding {
                PKI_PATH => parse_pki_path(&bytes),
                PKCS7 => parse_pkcs7(&bytes),
                _ => None,
            };
            path.map(|certs| certificate_array(&mut caller, &array, &prototype, certs))
                .transpose()
        },
    )?;
    Ok(())
}

fn encode_pkcs7(certs: Vec<Vec<u8>>) -> Vec<u8> {
    const CONTENT_DATA: &[u8] = &[
        0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x01,
    ];
    const CONTENT_SIGNED: &[u8] = &[
        0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x02,
    ];

    let mut signed = vec![0x02, 0x01, 0x01, 0x31, 0x00]; // version, empty digest algorithms
    signed.extend(der(0x30, CONTENT_DATA));
    if !certs.is_empty() {
        let certificates = certs.into_iter().flatten().collect::<Vec<_>>();
        signed.extend(der(0xa0, &certificates));
    }
    signed.extend([0x31, 0x00]); // empty signer information

    let mut content = CONTENT_SIGNED.to_vec();
    content.extend(der(0xa0, &der(0x30, &signed)));
    der(0x30, &content)
}

#[cfg(any(windows, target_os = "macos"))]
fn parse_pkcs7(bytes: &[u8]) -> Option<Vec<X509>> {
    use unjw_crypto::signed_data::SignedData;
    let decoded;
    let der = if bytes.first() == Some(&0x30) {
        bytes
    } else {
        let text = std::str::from_utf8(bytes).ok()?.trim();
        let body = text.strip_prefix("-----BEGIN PKCS7-----")?
            .strip_suffix("-----END PKCS7-----")?;
        decoded = unjw_crypto::base64::decode_block(&body.split_ascii_whitespace().collect::<String>()).ok()?;
        decoded.as_slice()
    };
    let signed = SignedData::parse(der)?;
    SignedData::entries(signed.certificates.unwrap_or_default(), |item| X509::from_der(item).ok())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn parse_pkcs7(bytes: &[u8]) -> Option<Vec<X509>> {
    let signed = Pkcs7::from_der(bytes)
        .or_else(|_| Pkcs7::from_pem(bytes))
        .ok()?;
    let signed = signed.signed()?;
    Some(match signed.certificates() {
        Some(certs) => certs.iter().map(|cert| cert.to_owned()).collect(),
        None => Vec::new(),
    })
}

fn parse_pki_path(bytes: &[u8]) -> Option<Vec<X509>> {
    let mut body = if let Some(rest) = bytes.strip_prefix(&[0x30, 0x80]) {
        rest.strip_suffix(&[0, 0])?
    } else {
        let (start, end) = sequence(bytes)?;
        &bytes[start..end]
    };
    let mut certificates = Vec::new();
    while !body.is_empty() {
        let (_, end) = sequence(body)?;
        certificates.push(X509::from_der(&body[..end]).ok()?);
        body = &body[end..];
    }
    certificates.reverse();
    Some(certificates)
}

fn sequence(bytes: &[u8]) -> Option<(usize, usize)> {
    let (tag, start, end) = element(bytes)?;
    (tag == 0x30).then_some((start, end))
}

pub(super) fn basic_constraints(certificate: &X509) -> i32 {
    let Ok(encoded) = certificate.to_der() else {
        return -1;
    };
    constraints(&encoded).unwrap_or(-1)
}

fn constraints(encoded: &[u8]) -> Option<i32> {
    const BASIC_CONSTRAINTS_OID: &[u8] = &[0x55, 0x1d, 0x13];
    let (start, end) = sequence(encoded)?;
    let certificate = &encoded[start..end];
    let (start, end) = sequence(certificate)?;
    let mut body = &certificate[start..end];
    while let Some((tag, value)) = next_element(&mut body) {
        if tag != 0xa3 {
            continue;
        }
        let (start, end) = sequence(value)?;
        let mut extensions = &value[start..end];
        while let Some((0x30, mut extension)) = next_element(&mut extensions) {
            if next_element(&mut extension) != Some((0x06, BASIC_CONSTRAINTS_OID)) {
                continue;
            }
            let mut field = next_element(&mut extension)?;
            if field.0 == 0x01 {
                field = next_element(&mut extension)?;
            }
            if field.0 != 0x04 {
                return None;
            }
            let (start, end) = sequence(field.1)?;
            let mut constraint = &field.1[start..end];
            let (0x01, [ca]) = next_element(&mut constraint)? else {
                return None;
            };
            if *ca == 0 {
                return None;
            }
            return match next_element(&mut constraint) {
                Some((0x02, path)) => path.iter().try_fold(0i32, |length, &byte| {
                    length.checked_mul(256)?.checked_add(i32::from(byte))
                }),
                _ => Some(i32::MAX),
            };
        }
    }
    None
}
