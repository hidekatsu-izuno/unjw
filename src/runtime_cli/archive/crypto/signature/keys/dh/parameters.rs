//! SunJCE DH parameter generation uses the p and g of a fresh DSA domain.
//! Key generation with a standard group is a separate operation.
use super::*;

#[cfg(any(windows, target_os = "macos"))]
fn generate(_: i32, _: i32) -> Option<Parameters> { None }

#[cfg(not(any(windows, target_os = "macos")))]
fn generate(bits: i32, length: i32) -> Option<Parameters> {
    if !((512..=1024).contains(&bits) && bits % 64 == 0 || matches!(bits, 2048 | 3072))
        || !(0..=bits).contains(&length)
    {
        return None;
    }
    let group = Dsa::generate_params(bits as u32).ok()?;
    if group.p().num_bits() != bits {
        return None;
    }
    Some(Parameters {
        p: group.p().to_owned().ok()?,
        g: group.g().to_owned().ok()?,
        bits: length,
    })
}

fn decode(bytes: &[u8]) -> Option<Parameters> {
    let group = Dh::params_from_der(bytes).ok()?;
    // d2i accepts a prefix. Check the complete DER, including the optional length.
    if group.params_to_der().ok()? != bytes {
        return None;
    }
    let bits = exponent_length(&group).try_into().ok()?;
    Some(Parameters {
        p: group.prime_p().to_owned().ok()?,
        g: group.generator().to_owned().ok()?,
        bits,
    })
}

fn encode(p: &BigNum, g: &BigNum, length: i32) -> Option<Vec<u8>> {
    let mut group = Dh::from_pqg(
        openssl::bn::BigNumRef::to_owned(p).ok()?,
        None,
        openssl::bn::BigNumRef::to_owned(g).ok()?,
    )
    .ok()?;
    if length > 0 {
        set_exponent_length(&mut group, length).ok()?;
    }
    group.params_to_der().ok()
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DhParameters.name(),
        |mut caller: Caller<'_, T>, size: i32, length: i32, input: Option<GuestArray>| {
            let params = if let Some(input) = input {
                let len = input.len(&caller)? as usize;
                input.with_i8_range(&mut caller, 0, len, decode)?
            } else {
                generate(size, length)
            };
            match params {
                Some(params) => Ok((
                    Some(ExternRef::new(&mut caller, java_integer(&params.p))?),
                    Some(ExternRef::new(&mut caller, java_integer(&params.g))?),
                    params.bits,
                )),
                None => Ok((None, None, 0)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhParameterDer.name(),
        |mut caller: Caller<'_, T>, p: Handle, g: Handle, length: i32, template: GuestArray| {
            let result = encode(&provider_integer(&caller, &p)?, &provider_integer(&caller, &g)?, length);
            result
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhParameterText.name(),
        |mut caller: Caller<'_, T>, p: Handle, g: Handle, length: i32, template: GuestArray| {
            let mut text = format!(
                "SunJCE Diffie-Hellman Parameters:\np:\n{}\ng:\n{}",
                parameter_hex(&provider_integer(&caller, &p)?),
                parameter_hex(&provider_integer(&caller, &g)?)
            );
            if length != 0 {
                text.push_str(&format!("\nl:\n    {length}"));
            }
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    Ok(())
}
