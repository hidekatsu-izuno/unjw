//! Java form encoding and release-specific percent escape decoding.

use unjw::{
    java::identifier::digit_value,
    wasm::archive_runtime::{Import, MODULE, form_url as abi},
};
use wasmtime::{Caller, Linker, Result};

use super::{
    Runtime, decoder,
    http::{GuestArray, char_array, units},
    structured::Encoding,
};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(MODULE, Import::JstlUrl.name(), jstl_url::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::FormUrlDecode.name(),
        move |mut caller: Caller<'_, T>,
              input: Option<GuestArray>,
              label: Option<GuestArray>,
              mode: i32,
              release: i32,
              template: GuestArray|
              -> Result<(i32, Option<GuestArray>)> {
            let label = label.map(|label| units(&mut caller, &label)).transpose()?;
            let encoding = match mode {
                abi::DEFAULT => {
                    let Some(encoding) = default_encoding(runtime(caller.data_mut()), release) else {
                        return finish(&mut caller, &template, abi::UNSUPPORTED_ENCODING, None);
                    };
                    Some(encoding)
                }
                abi::CHARSET | abi::NAME => {
                    let Some(label) = label.as_deref() else {
                        let message = if mode == abi::CHARSET {
                            Some("Charset")
                        } else if release >= 21 {
                            Some("Cannot invoke \"String.isEmpty()\" because \"enc\" is null")
                        } else if release >= 17 {
                            Some("Cannot invoke \"String.isEmpty()\" because \"<parameter2>\" is null")
                        } else {
                            None
                        };
                        return finish(
                            &mut caller,
                            &template,
                            abi::NULL_ARGUMENT,
                            message.map(utf16),
                        );
                    };
                    if label.is_empty() {
                        return finish(
                            &mut caller,
                            &template,
                            abi::UNSUPPORTED_ENCODING,
                            Some(utf16("URLDecoder: empty string enc parameter")),
                        );
                    }
                    let encoding = Encoding::open(&String::from_utf16_lossy(label));
                    if encoding.is_none() && release > 8 {
                        return finish(
                            &mut caller,
                            &template,
                            abi::UNSUPPORTED_ENCODING,
                            Some(label.to_vec()),
                        );
                    }
                    encoding
                }
                _ => unreachable!("invalid URLDecoder mode"),
            };
            let Some(input) = input else {
                return finish(&mut caller, &template, abi::NULL_ARGUMENT, missing_input(release));
            };
            let input = units(&mut caller, &input)?;
            let result = match decode(&input, encoding, release)? {
                Ok(None) => (abi::UNCHANGED, None),
                Ok(Some(decoded)) => (abi::CHANGED, Some(decoded)),
                Err(Failure::MissingEncoding) => (abi::UNSUPPORTED_ENCODING, label),
                Err(error) => (abi::ILLEGAL_ESCAPE, Some(error.message(release))),
            };
            finish(&mut caller, &template, result.0, result.1)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormUrlEncode.name(),
        move |mut caller: Caller<'_, T>,
              input: Option<GuestArray>,
              label: Option<GuestArray>,
              mode: i32,
              release: i32,
              template: GuestArray|
              -> Result<(i32, Option<GuestArray>)> {
            if release == 8 && input.is_none() {
                return finish(&mut caller, &template, abi::NULL_ARGUMENT, None);
            }
            let encoding = if mode == abi::DEFAULT {
                let Some(encoding) = default_encoding(runtime(caller.data_mut()), release) else {
                    return finish(&mut caller, &template, abi::UNSUPPORTED_ENCODING, None);
                };
                encoding
            } else {
                let Some(label) = label else {
                    let message = if mode == abi::CHARSET {
                        "charset"
                    } else {
                        "charsetName"
                    };
                    return finish(
                        &mut caller,
                        &template,
                        abi::NULL_ARGUMENT,
                        Some(utf16(message)),
                    );
                };
                let label = units(&mut caller, &label)?;
                let Some(encoding) = Encoding::open(&String::from_utf16_lossy(&label)) else {
                    return finish(
                        &mut caller,
                        &template,
                        abi::UNSUPPORTED_ENCODING,
                        Some(label),
                    );
                };
                encoding
            };
            let Some(input) = input else {
                return finish(
                    &mut caller,
                    &template,
                    abi::NULL_ARGUMENT,
                    missing_input(release),
                );
            };
            let input = units(&mut caller, &input)?;
            let output = encode::<false>(&input, encoding);
            let status = if output.is_some() {
                abi::CHANGED
            } else {
                abi::UNCHANGED
            };
            finish(&mut caller, &template, status, output)
        },
    )?;
    Ok(())
}

// Java 21 uses the startup encoding name, including an unsupported
// explicit name. COMPAT selects the native UTF-8 encoding of the guest.
fn default_encoding(runtime: &Runtime, release: i32) -> Option<Encoding> {
    if release == 21 && runtime.startup_charset.is_none() {
        let key = format!("{}file.encoding", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
        if runtime
            .environment
            .get(&key)
            .is_some_and(|name| name != "COMPAT")
        {
            return None;
        }
    }
    Some(runtime.startup_charset.unwrap_or(Encoding::Utf8))
}

fn missing_input(release: i32) -> Option<Vec<u16>> {
    match release {
        21.. => Some(utf16(
            "Cannot invoke \"String.length()\" because \"s\" is null",
        )),
        17.. => Some(utf16(
            "Cannot invoke \"String.length()\" because \"<parameter1>\" is null",
        )),
        _ => None,
    }
}

fn finish<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    status: i32,
    units: Option<Vec<u16>>,
) -> Result<(i32, Option<GuestArray>)> {
    let units = units
        .map(|units| char_array(caller, template, units))
        .transpose()?;
    Ok((status, units))
}

const PLUS: u16 = b'+' as u16;
const MINUS: u16 = b'-' as u16;
const PERCENT: u16 = b'%' as u16;

fn encode<const JSTL: bool>(input: &[u16], encoding: Encoding) -> Option<Vec<u16>> {
    let hex = if JSTL {
        b"0123456789abcdef"
    } else {
        b"0123456789ABCDEF"
    };
    let safe =
        |unit| safe(unit) || (JSTL && u8::try_from(unit).is_ok_and(|b| b"!~'()".contains(&b)));
    const SPACE: u16 = b' ' as u16;
    let untouched = input.iter().position(|&unit| !safe(unit))?;
    let mut output = Vec::with_capacity(input.len());
    output.extend_from_slice(&input[..untouched]);
    let mut remaining = &input[untouched..];
    while let Some((&unit, rest)) = remaining.split_first() {
        if safe(unit) {
            output.push(unit);
        } else if unit == SPACE {
            output.push(PLUS);
        } else {
            // The Java encoder starts a fresh charset conversion after every safe character.
            let length = rest
                .iter()
                .take_while(|&&next| next != SPACE && !safe(next))
                .count()
                + 1;
            for byte in super::structured::encode_string(encoding,&remaining[..length]) {
                output.extend([
                    PERCENT,
                    u16::from(hex[usize::from(byte >> 4)]),
                    u16::from(hex[usize::from(byte & 15)]),
                ]);
            }
            remaining = &remaining[length..];
            continue;
        }
        remaining = rest;
    }
    Some(output)
}

fn safe(unit: u16) -> bool {
    u8::try_from(unit).is_ok_and(|unit| unit.is_ascii_alphanumeric() || b"-_.*".contains(&unit))
}

enum Failure {
    Incomplete,
    InvalidDigit([u16; 2], usize),
    Negative,
    MissingEncoding,
}

impl Failure {
    fn message(self, release: i32) -> Vec<u16> {
        const INVALID: &str = "URLDecoder: Illegal hex characters in escape (%) pattern - ";
        match self {
            Self::Incomplete => utf16("URLDecoder: Incomplete trailing escape (%) pattern"),
            Self::Negative => utf16(&format!("{INVALID}negative value")),
            Self::InvalidDigit(pair, index) => {
                let mut message = utf16(INVALID);
                match release {
                    25.. => {
                        message.extend("not a hexadecimal digit: \"".encode_utf16());
                        message.push(pair[index]);
                        message.extend(format!("\" = {}", pair[index]).encode_utf16());
                    }
                    8 => {
                        message.extend("For input string: \"".encode_utf16());
                        message.extend(pair);
                        message.push(b'\"' as u16);
                    }
                    _ => {
                        message.extend(format!("Error at index {index} in: \"").encode_utf16());
                        message.extend(pair);
                        message.push(b'\"' as u16);
                    }
                }
                message
            }
            Self::MissingEncoding => unreachable!("checked encoding failure uses the input label"),
        }
    }
}

fn decode(
    input: &[u16],
    encoding: Option<Encoding>,
    release: i32,
) -> Result<std::result::Result<Option<Vec<u16>>, Failure>> {
    let Some(mut position) = input
        .iter()
        .position(|&unit| matches!(unit, PLUS | PERCENT))
    else {
        return Ok(Ok(None));
    };
    let mut result = Vec::with_capacity(input.len());
    result.extend_from_slice(&input[..position]);
    let mut bytes = Vec::new();
    while let Some(&unit) = input.get(position) {
        match unit {
            PLUS => {
                result.push(b' ' as u16);
                position += 1;
            }
            PERCENT => {
                bytes.clear();
                while input.get(position) == Some(&PERCENT) {
                    let Some(&[high, low]) = input.get(position + 1..position + 3) else {
                        return Ok(Err(Failure::Incomplete));
                    };
                    match byte([high, low], release) {
                        Ok(value) => bytes.push(value),
                        Err(error) => return Ok(Err(error)),
                    }
                    position += 3;
                }
                let Some(encoding) = encoding else {
                    return Ok(Err(Failure::MissingEncoding));
                };
                decoder::decode_replacing(encoding, &bytes, release <= 11, &mut result)?;
            }
            _ => {
                result.push(unit);
                position += 1;
            }
        }
    }
    Ok(Ok(Some(result)))
}

fn byte(pair: [u16; 2], release: i32) -> std::result::Result<u8, Failure> {
    let digit = |index: usize| {
        let unit = pair[index];
        let digit = if release >= 25 {
            u8::try_from(unit)
                .ok()
                .and_then(|unit| char::from(unit).to_digit(16))
        } else {
            digit_value(i32::from(unit), release, 16)
        };
        digit.ok_or(Failure::InvalidDigit(pair, index))
    };
    if release < 25 && matches!(pair[0], PLUS | MINUS) {
        let value = digit(1)? as u8;
        if pair[0] == MINUS && value != 0 {
            return Err(Failure::Negative);
        }
        return Ok(value);
    }
    Ok((digit(0)? * 16 + digit(1)?) as u8)
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn absolute_url(first: &[u16]) -> bool {
    first
        .iter()
        .position(|&c| c == b':' as u16)
        .is_some_and(|end| {
            first[..end].iter().all(|&c| {
                u8::try_from(c).is_ok_and(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
            })
        })
}

// Parameters start with '&' so a loop can append them without a separator
// branch. Insert the whole sequence before any existing query exactly once.
fn jstl_url<T>(
    mut caller: Caller<'_, T>,
    first: Option<GuestArray>,
    second: Option<GuestArray>,
    third: Option<GuestArray>,
    mode: i32,
) -> Result<(i32, Option<GuestArray>)> {
    let Some(template) = first else {
        return Ok((abi::BAD_CONTEXT, None));
    };
    let first = units(&mut caller, &template)?;
    if mode == abi::JSTL_ABSOLUTE {
        return Ok((i32::from(absolute_url(&first)), None));
    }
    if mode == abi::JSTL_CHARSET {
        let explicit = String::from_utf16_lossy(&first);
        let content_type = if explicit.is_empty() {
            second
                .map(|a| units(&mut caller, &a))
                .transpose()?
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let content_type = String::from_utf16_lossy(&content_type);
        let name = if explicit.is_empty() {
            super::http::charset_parameter(&content_type).unwrap_or("")
        } else {
            explicit.as_str()
        };
        let valid = Encoding::open(name).is_some();
        if !explicit.is_empty() && valid {
            return Ok((abi::RELATIVE, None));
        }
        let charset = if valid { name } else { "ISO-8859-1" };
        return finish(&mut caller, &template, abi::RELATIVE, Some(utf16(charset)));
    }
    let Some(second) = second else {
        return Ok((abi::BAD_CONTEXT, None));
    };
    let second = units(&mut caller, &second)?;
    let third = third
        .map(|a| units(&mut caller, &a))
        .transpose()?
        .unwrap_or_default();
    if mode == abi::JSTL_PARAM {
        if first.is_empty() {
            return Ok((abi::RELATIVE, None));
        }
        let charset = Encoding::open(&String::from_utf16_lossy(&third)).unwrap_or(Encoding::Utf8);
        let name = encode::<true>(&first, charset);
        let value = encode::<true>(&second, charset);
        let mut out = vec![b'&' as u16];
        out.extend_from_slice(name.as_deref().unwrap_or(&first));
        out.push(b'=' as u16);
        out.extend_from_slice(value.as_deref().unwrap_or(&second));
        return finish(&mut caller, &template, abi::RELATIVE, Some(out));
    }
    let absolute = absolute_url(&first);
    let slash = b'/' as u16;
    let status = if absolute {
        abi::ABSOLUTE
    } else {
        abi::RELATIVE
    };
    if !absolute
        && mode == abi::JSTL_EXPLICIT
        && (!first.starts_with(&[slash]) || !second.starts_with(&[slash]))
    {
        return Ok((abi::BAD_CONTEXT, None));
    }
    let prefix = if !absolute && first.starts_with(&[slash]) && second != [slash] {
        second.as_slice()
    } else {
        &[]
    };
    if prefix.is_empty() && third.is_empty() {
        return Ok((status, None));
    }
    let mut url = Vec::with_capacity(prefix.len() + first.len() + third.len());
    url.extend_from_slice(prefix);
    if third.is_empty() {
        url.extend_from_slice(&first);
    } else if let Some(mark) = first.iter().position(|&c| c == b'?' as u16) {
        url.extend_from_slice(&first[..=mark]);
        url.extend_from_slice(&third[1..]);
        url.push(b'&' as u16);
        url.extend_from_slice(&first[mark + 1..]);
    } else {
        url.extend_from_slice(&first);
        url.push(b'?' as u16);
        url.extend_from_slice(&third[1..]);
    }
    finish(&mut caller, &template, status, Some(url))
}
