//! SunJCE distinguishes named safe groups from caller-supplied parameters
//! even when their primes agree. PKCS #3 stores the selected exponent length.
use super::*;
use foreign_types::ForeignType;
use openssl::{bn::BigNumContext, dh::Dh};
use std::ffi::c_long;

unsafe extern "C" {
    fn DH_set_length(dh: *mut ffi::DH, length: c_long) -> i32;
    fn DH_get_length(dh: *const ffi::DH) -> c_long;
}

fn exponent_length<T>(dh: &Dh<T>) -> c_long {
    // SAFETY: The owner keeps the OpenSSL handle live during this query.
    unsafe { DH_get_length(dh.as_ptr()) }
}

fn set_exponent_length<T>(dh: &mut Dh<T>, bits: i32) -> Result<(), ErrorStack> {
    // SAFETY: Both callers own a newly constructed DH, before sharing it
    // with any EVP_PKEY. OpenSSL copies the integer and keeps no borrow.
    if unsafe { DH_set_length(dh.as_ptr(), bits.into()) } != 1 {
        return Err(ErrorStack::get());
    }
    Ok(())
}

struct Parameters {
    p: BigNum,
    g: BigNum,
    bits: i32,
}

impl Parameters {
    fn standard(size: u32) -> std::result::Result<Self, ErrorStack> {
        #[cfg(windows)]
        if size > 4096 {
            return Err(ErrorStack::get());
        }
        let (p, bits) = match size {
            // OpenJDK ParameterCache.dhP512, for legacy Java compatibility.
            512 => (
                BigNum::from_hex_str(concat!(
                    "ffffffffffffffff8b479b3a6e8de86c294188f0bf2cd86cdb950adb36d0f61f",
                    "d51e46f69c99ed95abe5a7bbb230a6ed1d0b4506b5317284ffffffffffffffff"
                )),
                160,
            ),
            768 => (BigNum::get_rfc2409_prime_768(), 160),
            1024 => (BigNum::get_rfc2409_prime_1024(), 160),
            1536 => (BigNum::get_rfc3526_prime_1536(), 160),
            2048 => (BigNum::get_rfc3526_prime_2048(), 224),
            3072 => (BigNum::get_rfc3526_prime_3072(), 256),
            4096 => (BigNum::get_rfc3526_prime_4096(), 304),
            6144 => (BigNum::get_rfc3526_prime_6144(), 352),
            8192 => (BigNum::get_rfc3526_prime_8192(), 400),
            _ => return Err(ErrorStack::get()),
        };
        Ok(Self {
            p: p?,
            g: BigNum::from_u32(2)?,
            bits,
        })
    }

    fn explicit(p: &BigNum, g: &BigNum, length: i32) -> Result<Option<Self>> {
        // BCrypt chooses the exponent length. Reject explicit lengths
        // before installing a configuration we cannot honor.
        #[cfg(windows)]
        if length != 0 || p.num_bits() > 4096 {
            return Ok(None);
        }
        let size = p.num_bits();
        if !(512..=8192).contains(&size)
            || size % 64 != 0
            || !(0..=size).contains(&length)
            || p.is_negative()
            || !p.is_odd()
            || g.is_negative()
            || g.num_bits() == 0
        {
            return Ok(None);
        }
        let bits = if length == 0 {
            (size / 2).clamp(384, 1024)
        } else {
            length
        };
        Ok(Some(Self {
            p: openssl::bn::BigNumRef::to_owned(p)?,
            g: openssl::bn::BigNumRef::to_owned(g)?,
            bits,
        }))
    }

    #[cfg(windows)]
    fn generate(&self, supplied: Option<&mut [u8]>) -> std::io::Result<Option<PKey<Private>>> {
        if supplied.is_some() {
            return Err(std::io::ErrorKind::Unsupported.into());
        }
        let (public, private) = unjw_crypto::dh::generate(&self.p.to_vec(), &self.g.to_vec())
            .ok_or(std::io::ErrorKind::Unsupported)?;
        let mut exponent = BigNum::new_secure()?;
        exponent.copy_from_slice(&private)?;
        exponent.set_const_time();
        let dh = Dh::from_pqg(self.p.to_owned()?, None, self.g.to_owned()?)?
            .set_key(BigNum::from_slice(&public)?, exponent)?;
        Ok(Some(PKey::from_dh(dh)?))
    }

    #[cfg(target_os = "macos")]
    fn generate(&self, _: Option<&mut [u8]>) -> std::io::Result<Option<PKey<Private>>> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn generate(&self, supplied: Option<&mut [u8]>) -> std::io::Result<Option<PKey<Private>>> {
        let n = (self.bits as usize).div_ceil(8);
        let mut local = Zeroizing::new(Vec::new());
        let custom = supplied.is_some();
        let bytes = match supplied {
            Some(data) if data.len() == n => data,
            Some(_) => return Err(ErrorStack::get().into()),
            None => {
                local.resize(n, 0);
                &mut local[..]
            }
        };
        let mut upper = self.p.to_owned()?;
        upper.sub_word(2)?;
        if upper.num_bits() < self.bits {
            return Err(ErrorStack::get().into());
        }
        let mut x = BigNum::new_secure()?;
        // Match BigInteger(bitLength, random): mask unused bits and draw
        // again for a shorter exponent or a value above p - 2.
        for _ in 0..256 {
            if !custom {
                crate::runtime_cli::entropy::private_bytes(bytes)?;
            }
            bytes[0] &= 0xff >> (8 * n - self.bits as usize);
            x.copy_from_slice(bytes)?;
            if x.num_bits() != self.bits || x > upper {
                if custom {
                    return Ok(None);
                }
                continue;
            }
            x.set_const_time();
            let mut y = BigNum::new()?;
            let mut ctx = BigNumContext::new_secure()?;
            y.mod_exp(&self.g, &x, &self.p, &mut ctx)?;
            let mut dh =
                Dh::from_pqg(self.p.to_owned()?, None, self.g.to_owned()?)?.set_key(y, x)?;
            set_exponent_length(&mut dh, self.bits)?;
            return Ok(Some(PKey::from_dh(dh)?));
        }
        Err(ErrorStack::get().into())
    }
}

pub(super) fn generate(size: u32) -> std::io::Result<PKey<Private>> {
    Parameters::standard(size)?
        .generate(None)?
        .ok_or_else(|| ErrorStack::get().into())
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    parameters::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhConfigure.name(),
        |mut caller: Caller<'_, T>, p: Option<Handle>, g: Option<Handle>, length: i32| {
            let params = match (p, g) {
                (Some(p), Some(g)) => {
                    Parameters::explicit(&provider_integer(&caller, &p)?, &provider_integer(&caller, &g)?, length)?
                }
                (None, None) => Parameters::standard(length as u32).ok(),
                _ => None,
            };
            let Some(params) = params else {
                return Ok((None, 0));
            };
            let bits = params.bits;
            Ok((Some(ExternRef::new(&mut caller, params)?), bits))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhGenerate.name(),
        |mut caller: Caller<'_, T>, params: Handle, random: Option<GuestArray>| {
            let mut random = random
                .map(|bytes| {
                    let len = bytes.len(&caller)? as i32;
                    read_bytes(&mut caller, &bytes, 0, len)
                })
                .transpose()?;
            let params = object::<Parameters, _>(&caller, &params)?;
            let keys = params
                .generate(random.as_mut().map(|bytes| bytes.as_mut_slice()))
                .and_then(|key| {
                    let Some(private) = key else { return Ok(None) };
                    let public = PKey::public_key_from_der(&private.public_key_to_der()?)?;
                    Ok(Some((private, public)))
                });
            match keys {
                Ok(Some((private, public))) => Ok((
                    Some(ExternRef::new(&mut caller, private)?),
                    Some(ExternRef::new(&mut caller, public)?),
                    0,
                )),
                Ok(None) => Ok((None, None, 1)),
                Err(_) => Ok((None, None, 0)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhLength.name(),
        |caller: Caller<'_, T>, key: Handle, private: i32| {
            // The DH handle owns a live reference for the whole accessor call.
            let length = if private != 0 {
                let dh = object::<PKey<Private>, _>(&caller, &key)?.dh()?;
                exponent_length(&dh)
            } else {
                let dh = object::<PKey<Public>, _>(&caller, &key)?.dh()?;
                exponent_length(&dh)
            };
            Ok(length as i32)
        },
    )?;
    Ok(())
}

mod parameters;
