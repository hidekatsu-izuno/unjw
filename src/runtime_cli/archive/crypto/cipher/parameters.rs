//! ASN.1 parameter encodings used by AES, AES-GCM and RSA-PSS certificate signatures.

use super::*;
use unjw_crypto::{pss, read_element};

fn element(tag: u8, value: &[u8], output: &mut Vec<u8>) {
    output.push(tag);
    if value.len() < 128 {
        output.push(value.len() as u8);
    } else {
        let length = value.len().to_be_bytes();
        let start = length.iter().take_while(|&&byte| byte == 0).count();
        output.push(0x80 | (length.len() - start) as u8);
        output.extend_from_slice(&length[start..]);
    }
    output.extend_from_slice(value);
}

fn encode(kind: i32, iv: &[u8], tag: i32) -> Vec<u8> {
    if kind == jce::PARAM_CERT_PSS {
        return iv.to_vec();
    }
    let mut octets = Vec::new();
    element(0x04, iv, &mut octets);
    if kind == jce::PARAM_AES {
        return octets;
    }
    if tag != 96 {
        element(0x02, &[(tag / 8) as u8], &mut octets);
    }
    let mut sequence = Vec::new();
    element(0x30, &octets, &mut sequence);
    sequence
}

fn decode(kind: i32, mut input: &[u8]) -> Option<(i32, &[u8])> {
    if kind == jce::PARAM_CERT_PSS {
        pss(input)?;
        return Some((0, input));
    }
    let mut tag = 0;
    if kind == jce::PARAM_GCM {
        let sequence = read_element(&mut input, 0x30)?;
        if !input.is_empty() {
            return None;
        }
        input = sequence;
        tag = 96;
    }
    let iv = read_element(&mut input, 0x04)?;
    if kind == jce::PARAM_AES && iv.len() != AES_BLOCK {
        return None;
    }
    if kind == jce::PARAM_GCM && !input.is_empty() {
        let integer = read_element(&mut input, 0x02)?;
        if let [bytes @ 12..=16] = integer {
            tag = i32::from(*bytes) * 8;
        } else {
            return None;
        }
    }
    input.is_empty().then_some((tag, iv))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePssSpec.name(),
        |mut caller: Caller<'_, T>, data: GuestArray, template: GuestArray| {
            use crate::runtime_cli::archive::http::char_array;
            let len = data.len(&caller)? as i32;
            let value = read_bytes(&mut caller, &data, 0, len)?;
            let (hash, mask, salt) =
                pss(&value).ok_or_else(|| wasmtime::format_err!("invalid PSS parameters"))?;
            Ok((
                char_array(&mut caller, &template, hash.encode_utf16())?,
                char_array(&mut caller, &template, mask.encode_utf16())?,
                salt,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherParametersText.name(),
        |mut caller: Caller<'_, T>, data: GuestArray, bits: i32, template: GuestArray| {
            use crate::runtime_cli::archive::http::char_array;
            use std::fmt::Write;
            let len = data.len(&caller)? as i32;
            let bytes = read_bytes(&mut caller, &data, 0, len)?;
            let mut text = String::from("\n    iv:\n[");
            for (i, row) in bytes.chunks(16).enumerate() {
                write!(text, "{:04X}: ", (i * 16) & 65535)?;
                for j in 0..16 {
                    if let Some(byte) = row.get(j) {
                        write!(text, "{byte:02X} ")?;
                    } else {
                        text.push_str("   ");
                    }
                    if j == 7 {
                        text.push_str("  ");
                    }
                }
                text.push(' ');
                for &byte in row {
                    text.push(if (b' '..=b'z').contains(&byte) {
                        char::from(byte)
                    } else {
                        '.'
                    });
                }
                text.push('\n');
            }
            text.push_str("]\n");
            if bits != 0 {
                writeln!(text, "tLen(bits):\n{bits}")?;
            }
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherParametersName.name(),
        |mut caller: Caller<'_, T>, name: GuestArray, provider: Option<GuestArray>| {
            if let Some(provider) = provider
                && string(&mut caller, &provider)? != "SunJCE"
            {
                return Ok((jce::NO_PROVIDER, 0));
            }
            let name = string(&mut caller, &name)?;
            Ok(if name.eq_ignore_ascii_case("AES") {
                (jce::OK, jce::PARAM_AES)
            } else if name.eq_ignore_ascii_case("GCM") {
                (jce::OK, jce::PARAM_GCM)
            } else {
                (jce::ALGORITHM, 0)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherParametersDer.name(),
        |mut caller: Caller<'_, T>,
         kind: i32,
         tag: i32,
         decoding: i32,
         data: GuestArray,
         format: Option<GuestArray>| {
            let len = data.len(&caller)? as i32;
            let value = read_bytes(&mut caller, &data, 0, len)?;
            if decoding == 0 {
                let output = encode(kind, &value, tag);
                return Ok((
                    jce::OK,
                    tag,
                    Some(bytes_array(&mut caller, &data, &output)?),
                ));
            }
            if kind == jce::PARAM_AES
                && let Some(format) = format
                && !string(&mut caller, &format)?.eq_ignore_ascii_case("ASN.1")
            {
                return Ok((jce::ALGORITHM, 0, None));
            }
            Ok(match decode(kind, &value) {
                Some((tag, iv)) => (jce::OK, tag, Some(bytes_array(&mut caller, &data, iv)?)),
                None => (jce::PARAMETERS, 0, None),
            })
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameter_encodings_round_trip_and_reject_trailing_data() {
        let iv = [5; 16];
        let aes = encode(jce::PARAM_AES, &iv, 0);
        assert_eq!(&aes[..2], &[4, 16]);
        assert_eq!(decode(jce::PARAM_AES, &aes), Some((0, iv.as_slice())));
        let gcm_iv = [7; 130];
        for tag in [96, 104, 112, 120, 128] {
            let mut encoded = encode(jce::PARAM_GCM, &gcm_iv, tag);
            assert_eq!(
                decode(jce::PARAM_GCM, &encoded),
                Some((tag, gcm_iv.as_slice()))
            );
            encoded.push(0);
            assert_eq!(decode(jce::PARAM_GCM, &encoded), None);
        }
    }
}
