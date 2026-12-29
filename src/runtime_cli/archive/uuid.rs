use crate::runtime_cli::entropy::rand_bytes;
use openssl::hash::{MessageDigest, hash};
use unjw::wasm::archive_runtime::{self as abi, Import, uuid as op};
use wasmtime::{Caller, Linker, Result};

use crate::runtime_cli::http_io::GuestBytes;

use super::http::{GuestArray, char_array, units};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::UuidGenerate.name(),
        |mut caller: Caller<'_, T>, input: Option<GuestArray>| {
            let mut value = [0; 16];
            let version = if let Some(input) = input {
                let source = GuestBytes::new(&caller, &input, 0, input.len(&caller)? as i32)?;
                let mut bytes = vec![0; source.len()];
                source.copy_to(&mut caller, 0, &mut bytes)?;
                let digest = hash(MessageDigest::md5(), &bytes)
                    .map_err(|error| wasmtime::format_err!("MD5 for UUID: {error}"))?;
                value.copy_from_slice(&digest);
                3
            } else {
                rand_bytes(&mut value)
                    .map_err(|error| wasmtime::format_err!("random bytes for UUID: {error}"))?;
                4
            };
            value[6] = (value[6] & 0x0f) | (version << 4);
            value[8] = (value[8] & 0x3f) | 0x80;
            let (most, least) = value.split_at(8);
            Ok((
                i64::from_be_bytes(most.try_into().unwrap()),
                i64::from_be_bytes(least.try_into().unwrap()),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UuidParse.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, release: i32| {
            let text = units(&mut caller, &input)?;
            match parse(&text, release) {
                Ok([most, least]) => Ok((most as i64, least as i64, 0, None)),
                Err((kind, message)) => {
                    let detail = char_array(&mut caller, &input, message)?;
                    Ok((0, 0, kind, Some(detail)))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UuidRender.name(),
        |mut caller: Caller<'_, T>, most: i64, least: i64, template: GuestArray| {
            char_array(
                &mut caller,
                &template,
                format_uuid(most as u64, least as u64),
            )
        },
    )?;
    Ok(())
}

fn format_uuid(most: u64, least: u64) -> [u16; 36] {
    let most = most.to_be_bytes();
    let least = least.to_be_bytes();
    let mut text = [u16::from(b'-'); 36];
    lower_hex(&most[..4], &mut text[..8]);
    lower_hex(&most[4..6], &mut text[9..13]);
    lower_hex(&most[6..], &mut text[14..18]);
    lower_hex(&least[..2], &mut text[19..23]);
    lower_hex(&least[2..], &mut text[24..]);
    text
}

fn lower_hex(bytes: &[u8], text: &mut [u16]) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for (&byte, [high, low]) in bytes.iter().zip(text.as_chunks_mut::<2>().0) {
        *high = u16::from(HEX[(byte >> 4) as usize]);
        *low = u16::from(HEX[(byte & 15) as usize]);
    }
}

fn parse(text: &[u16], release: i32) -> std::result::Result<[u64; 2], (i32, Vec<u16>)> {
    if let Ok(canonical) = <&[u16; 36]>::try_from(text)
        && let Some(bits) = parse_canonical(canonical)
    {
        return Ok(bits);
    }
    if release > 8 && text.len() > 36 {
        return Err((
            op::INVALID,
            "UUID string too large".encode_utf16().collect(),
        ));
    }
    Err((
        op::INVALID,
        "Invalid UUID string: "
            .encode_utf16()
            .chain(text.iter().copied())
            .collect(),
    ))
}

fn parse_canonical(text: &[u16; 36]) -> Option<[u64; 2]> {
    if [text[8], text[13], text[18], text[23]] != [u16::from(b'-'); 4] {
        return None;
    }
    let most =
        ascii_hex(&text[..8])? << 32 | ascii_hex(&text[9..13])? << 16 | ascii_hex(&text[14..18])?;
    let least = ascii_hex(&text[19..23])? << 48 | ascii_hex(&text[24..])?;
    Some([most, least])
}

fn ascii_hex(part: &[u16]) -> Option<u64> {
    let mut value = 0;
    for &unit in part {
        let digit = match unit {
            0x30..=0x39 => unit - 0x30,
            0x41..=0x46 => unit - (0x41 - 10),
            0x61..=0x66 => unit - (0x61 - 10),
            _ => return None,
        };
        value = (value << 4) | u64::from(digit);
    }
    Some(value)
}
