//! SUN AlgorithmParameters backed by OpenSSL DSA domains.
use super::*;
use crate::runtime_cli::archive::crypto::der;
use foreign_types::ForeignType;
use openssl::pkey::Params;
use std::ffi::c_char;

// openssl-rs does not expose the subprime length control or parameter check.
#[cfg(not(any(windows, target_os = "macos")))]
unsafe extern "C" {
    fn EVP_PKEY_CTX_ctrl_str(
        ctx: *mut ffi::EVP_PKEY_CTX,
        name: *const c_char,
        value: *const c_char,
    ) -> i32;
    fn EVP_PKEY_param_check(ctx: *mut ffi::EVP_PKEY_CTX) -> i32;
}

#[cfg(any(windows, target_os = "macos"))]
fn generate(_: i32, _: i32) -> Option<Dsa<Params>> { None }

#[cfg(not(any(windows, target_os = "macos")))]
fn generate(bits: i32, qbits: i32) -> Option<Dsa<Params>> {
    let qbits = match (bits, qbits) {
        (512..=1024, 0 | 160) if bits % 64 == 0 => 160,
        (2048, 0 | 224) => 224,
        (2048 | 3072, 256) | (3072, 0) => 256,
        _ => return None,
    };
    let domain = if qbits == 160 {
        Dsa::generate_params(bits as u32).ok()?
    } else {
        let mut ctx = PkeyCtx::new_id(Id::DSA).ok()?;
        ctx.paramgen_init().ok()?;
        ctx.set_dsa_paramgen_bits(bits as u32).ok()?;
        let value = if qbits == 224 { c"224" } else { c"256" };
        // SAFETY: The context is exclusively owned and the arguments are static C strings.
        if unsafe {
            EVP_PKEY_CTX_ctrl_str(
                ctx.as_ptr(),
                c"dsa_paramgen_q_bits".as_ptr(),
                value.as_ptr(),
            )
        } <= 0
        {
            let _ = ErrorStack::get();
            return None;
        }
        ctx.paramgen().ok()?.dsa().ok()?
    };
    (domain.p().num_bits() == bits && domain.q().num_bits() == qbits).then_some(domain)
}

fn decode(bytes: &[u8]) -> Option<Dsa<Params>> {
    let mut tail = bytes;
    let mut body = der::canonical_field(&mut tail, 0x30)?;
    if !tail.is_empty() {
        return None;
    }
    let mut integer = || {
        let value = der::canonical_field(&mut body, 2)?;
        // Match OpenSSL's unsigned BIGNUM fields, including the mandatory
        // sign octet for values whose most significant bit is set.
        if *value.first()? >= 128 || (value.len() > 1 && value[0] == 0 && value[1] < 128) {
            return None;
        }
        BigNum::from_slice(value).ok()
    };
    let (p, q, g) = (integer()?, integer()?, integer()?);
    if !body.is_empty() {
        return None;
    }
    Dsa::from_pqg(p, q, g).ok()
}

fn domain(p: &BigNum, q: &BigNum, g: &BigNum) -> Option<Dsa<Params>> {
    use openssl::bn::BigNumRef;
    Dsa::from_pqg(
        BigNumRef::to_owned(p).ok()?,
        BigNumRef::to_owned(q).ok()?,
        BigNumRef::to_owned(g).ok()?,
    )
    .ok()
}

fn encode(p: &BigNum, q: &BigNum, g: &BigNum) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    for value in [p, q, g] {
        // One leading zero for zero itself or an octet-aligned magnitude.
        let width = value.num_bits() / 8 + 1;
        let bytes = value.to_vec_padded(width).ok()?;
        der::append(2, &bytes, &mut body);
    }
    Some(der::der(0x30, &body))
}

#[cfg(any(windows, target_os = "macos"))]
fn configure(_: &BigNum, _: &BigNum, _: &BigNum) -> Option<PKey<Params>> { None }

#[cfg(not(any(windows, target_os = "macos")))]
fn configure(p: &BigNum, q: &BigNum, g: &BigNum) -> Option<PKey<Params>> {
    let bits = p.num_bits();
    if !matches!(
        (bits, q.num_bits()),
        (512..=1024, 160) | (2048, 224 | 256) | (3072, 256)
    ) || bits % 64 != 0
        || p.is_negative()
        || q.is_negative()
        || g.is_negative()
        || g.num_bits() > bits
    {
        return None;
    }
    let key = PKey::from_dsa(domain(p, q, g)?).ok()?;
    let ctx = PkeyCtx::new(&key).ok()?;
    // SAFETY: The context borrows a live EVP_PKEY containing the caller's domain.
    if unsafe { EVP_PKEY_param_check(ctx.as_ptr()) } != 1 {
        let _ = ErrorStack::get();
        return None;
    }
    Some(key)
}

#[cfg(any(windows, target_os = "macos"))]
fn pair(_: &PKey<Params>) -> std::io::Result<(PKey<Private>, PKey<Public>)> { Err(std::io::ErrorKind::Unsupported.into()) }

#[cfg(not(any(windows, target_os = "macos")))]
fn pair(params: &PKey<Params>) -> std::result::Result<(PKey<Private>, PKey<Public>), ErrorStack> {
    let mut ctx = PkeyCtx::new(params)?;
    ctx.keygen_init()?;
    let private = ctx.keygen()?;
    let public = PKey::public_key_from_der(&private.public_key_to_der()?)?;
    Ok((private, public))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DsaConfigure.name(),
        |mut caller: Caller<'_, T>, p: Handle, q: Handle, g: Handle| {
            let configured = configure(
                &provider_integer(&caller, &p)?,
                &provider_integer(&caller, &q)?,
                &provider_integer(&caller, &g)?,
            );
            configured
                .map(|params| ExternRef::new(&mut caller, params))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DsaGenerate.name(),
        |mut caller: Caller<'_, T>, params: Handle| match pair(object(&caller, &params)?) {
            Ok((private, public)) => Ok((
                Some(ExternRef::new(&mut caller, private)?),
                Some(ExternRef::new(&mut caller, public)?),
            )),
            Err(_) => Ok((None, None)),
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DsaParameters.name(),
        |mut caller: Caller<'_, T>, size: i32, subprime: i32, input: Option<GuestArray>| {
            let domain = if let Some(input) = input {
                let n = input.len(&caller)? as usize;
                input.with_i8_range(&mut caller, 0, n, decode)?
            } else {
                generate(size, subprime)
            };
            let Some(domain) = domain else {
                return Ok((None, None, None));
            };
            Ok((
                Some(ExternRef::new(&mut caller, java_integer(domain.p()))?),
                Some(ExternRef::new(&mut caller, java_integer(domain.q()))?),
                Some(ExternRef::new(&mut caller, java_integer(domain.g()))?),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DsaParameterDer.name(),
        |mut caller: Caller<'_, T>, p: Handle, q: Handle, g: Handle, template: GuestArray| {
            encode(
                &provider_integer(&caller, &p)?,
                &provider_integer(&caller, &q)?,
                &provider_integer(&caller, &g)?,
            )
            .map(|bytes| bytes_array(&mut caller, &template, &bytes))
            .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DsaParameterText.name(),
        |mut caller: Caller<'_, T>, p: Handle, q: Handle, g: Handle, template: GuestArray| {
            let text = format!(
                "\n\tp: {}\n\tq: {}\n\tg: {}\n",
                parameter_hex(&provider_integer(&caller, &p)?),
                parameter_hex(&provider_integer(&caller, &q)?),
                parameter_hex(&provider_integer(&caller, &g)?)
            );
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsa_parameter_der_preserves_unsigned_fields_and_requires_exact_encoding() {
        let bytes = [0x30, 10, 2, 2, 0, 128, 2, 1, 0, 2, 1, 127];
        let numbers = [128, 0, 127].map(|n| BigNum::from_u32(n).unwrap());
        assert_eq!(
            encode(&numbers[0], &numbers[1], &numbers[2]).unwrap(),
            bytes
        );
        let domain = decode(&bytes).unwrap();
        assert_eq!(domain.p().to_vec(), [128]);
        assert_eq!(domain.q().num_bits(), 0);
        assert_eq!(domain.g().to_vec(), [127]);
        for n in 0..bytes.len() {
            assert!(decode(&bytes[..n]).is_none());
        }
        let mut trailing = bytes.to_vec();
        trailing.push(0);
        assert!(decode(&trailing).is_none());
        let mut nonminimal = bytes.to_vec();
        nonminimal.insert(1, 0x81);
        assert!(decode(&nonminimal).is_none());
        let mut redundant = bytes;
        redundant[5] = 127;
        assert!(decode(&redundant).is_none());
        assert!(decode(&[0x30, 9, 2, 1, 128, 2, 1, 0, 2, 1, 127]).is_none());
    }
}
