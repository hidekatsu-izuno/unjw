//! SASL wire encodings. Java callbacks and protocol state live in WasmGC.
use super::http::{GuestArray, char_array, string, units};
use crate::runtime_cli::http_io::bytes_array;
use unjw::wasm::archive_runtime::{self as abi, Import};
use crate::runtime_cli::entropy::rand_bytes;
use openssl::{hash::MessageDigest, memcmp, pkey::PKey, sign::Signer};
use wasmtime::{Caller, Linker, Result};
use zeroize::Zeroizing;

fn response(user: &str, password: &[u8], challenge: &[u8]) -> Option<Vec<u8>> {
    let key = PKey::hmac(password).ok()?;
    let mut signer = Signer::new(MessageDigest::md5(), &key).ok()?;
    signer.update(challenge).ok()?;
    let mac = Zeroizing::new(signer.sign_to_vec().ok()?);
    let mut reply = user.as_bytes().to_vec();
    reply.push(b' ');
    for &byte in mac.iter() {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        reply.extend([HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
    }
    Some(reply)
}

fn read<T>(caller: &mut Caller<'_, T>, array: &GuestArray) -> Result<Vec<u8>> {
    let len = array.len(&*caller)? as usize;
    array.with_i8_range(caller, 0, len, |b| b.to_vec())
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SaslExchange.name(),
        |mut caller: Caller<'_, T>,
         op: i32,
         template: GuestArray,
         user: Option<GuestArray>,
         authorization: Option<GuestArray>,
         secret: Option<GuestArray>,
         challenge: Option<GuestArray>,
         reply: Option<GuestArray>| {
            let user = user
                .map(|a| string(&mut caller, &a))
                .transpose()?
                .unwrap_or_default();
            let output = match op {
                0 => Zeroizing::new(user.into_bytes()),
                3 => {
                    let mut random = [0u8; 16];
                    if rand_bytes(&mut random).is_err() {
                        return Ok(None);
                    }
                    let nonce = u128::from_be_bytes(random);
                    Zeroizing::new(format!("<{nonce}@{user}>").into_bytes())
                }
                4 => {
                    let Some(reply) = reply else { return Ok(None) };
                    let bytes = read(&mut caller, &reply)?;
                    let Some(i) = bytes.iter().position(|&v| v == b' ').filter(|&i| i > 0) else {
                        return Ok(None);
                    };
                    let Ok(name) = std::str::from_utf8(&bytes[..i]) else {
                        return Ok(None);
                    };
                    return Ok(Some(char_array(
                        &mut caller,
                        &template,
                        name.encode_utf16(),
                    )?));
                }
                1 | 2 | 5 => {
                    let Some(secret) = secret else {
                        return Ok(None);
                    };
                    let raw = Zeroizing::new(units(&mut caller, &secret)?);
                    let password = Zeroizing::new(
                        char::decode_utf16(raw.iter().copied())
                            .map(|u| u.unwrap_or('?'))
                            .collect::<String>(),
                    );
                    if op == 1 {
                        let authz = authorization
                            .map(|a| string(&mut caller, &a))
                            .transpose()?
                            .unwrap_or_default();
                        let mut output = Zeroizing::new(Vec::with_capacity(
                            authz.len() + user.len() + password.len() + 2,
                        ));
                        output.extend_from_slice(authz.as_bytes());
                        output.push(0);
                        output.extend_from_slice(user.as_bytes());
                        output.push(0);
                        output.extend_from_slice(password.as_bytes());
                        output
                    } else {
                        let Some(challenge) = challenge else {
                            return Ok(None);
                        };
                        let Some(expected) =
                            response(&user, password.as_bytes(), &read(&mut caller, &challenge)?)
                        else {
                            return Ok(None);
                        };
                        let expected = Zeroizing::new(expected);
                        if op == 2 {
                            expected
                        } else {
                            let Some(reply) = reply else { return Ok(None) };
                            let actual = read(&mut caller, &reply)?;
                            if password.is_empty()
                                || actual.len() != expected.len()
                                || !memcmp::eq(&actual, &expected)
                            {
                                return Ok(None);
                            }
                            Zeroizing::new(Vec::new())
                        }
                    }
                }
                _ => return Ok(None),
            };
            Ok(Some(bytes_array(&mut caller, &template, &output)?))
        },
    )?;
    Ok(())
}
