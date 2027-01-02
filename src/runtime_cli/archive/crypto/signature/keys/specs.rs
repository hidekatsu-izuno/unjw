//! PKCS #3 key material and PBKDF2 for SunJCE-compatible factories.

use super::*;
use openssl::dh::Dh;

use crate::runtime_cli::archive::http::units;

const DIGESTS: &[&str] = &[
    "PBKDF2WithHmacSHA1",
    "PBKDF2WithHmacSHA224",
    "PBKDF2WithHmacSHA256",
    "PBKDF2WithHmacSHA384",
    "PBKDF2WithHmacSHA512",
    "PBKDF2WithHmacSHA512/224",
    "PBKDF2WithHmacSHA512/256",
];

const PASSWORDS: &[&str] = &[
    "PBEWithMD5AndDES",
    "PBEWithMD5AndTripleDES",
    "PBEWithSHA1AndDESede",
    "PBEWithSHA1AndRC2_40",
    "PBEWithSHA1AndRC2_128",
    "PBEWithSHA1AndRC4_40",
    "PBEWithSHA1AndRC4_128",
    "PBEWithHmacSHA1AndAES_128",
    "PBEWithHmacSHA224AndAES_128",
    "PBEWithHmacSHA256AndAES_128",
    "PBEWithHmacSHA384AndAES_128",
    "PBEWithHmacSHA512AndAES_128",
    "PBEWithHmacSHA512/224AndAES_128",
    "PBEWithHmacSHA512/256AndAES_128",
    "PBEWithHmacSHA1AndAES_256",
    "PBEWithHmacSHA224AndAES_256",
    "PBEWithHmacSHA256AndAES_256",
    "PBEWithHmacSHA384AndAES_256",
    "PBEWithHmacSHA512AndAES_256",
    "PBEWithHmacSHA512/224AndAES_256",
    "PBEWithHmacSHA512/256AndAES_256",
];

fn lookup(names: &[&str], name: &str, release: i32) -> Option<i32> {
    names
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name) && (release >= 21 || !n.contains('/')))
        .map(|i| i as i32)
}

fn utf8_password<T>(
    caller: &mut Caller<'_, T>,
    password: &GuestArray,
) -> Result<Zeroizing<String>> {
    let chars = Zeroizing::new(units(caller, password)?);
    // StandardCharsets.UTF_8 replaces unpaired surrogates with '?'.
    let mut out = Zeroizing::new(String::with_capacity(chars.len() * 3));
    out.extend(char::decode_utf16(chars.iter().copied()).map(|ch| ch.unwrap_or('?')));
    Ok(out)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DhComponent.name(),
        |mut caller: Caller<'_, T>, key: Handle, private: i32, component: i32| {
            let value = if private != 0 {
                let dh = object::<PKey<Private>, _>(&caller, &key)?.dh()?;
                match component {
                    0 => dh.prime_p(),
                    1 => dh.generator(),
                    _ => dh.private_key(),
                }
                .to_owned()?
            } else {
                let dh = object::<PKey<Public>, _>(&caller, &key)?.dh()?;
                match component {
                    0 => dh.prime_p(),
                    1 => dh.generator(),
                    _ => dh.public_key(),
                }
                .to_owned()?
            };
            ExternRef::new(&mut caller, java_integer(&value))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DhImport.name(),
        |mut caller: Caller<'_, T>, private: i32, value: Handle, p: Handle, g: Handle| {
            let p = provider_integer(&caller, &p)?;
            let g = provider_integer(&caller, &g)?;
            let value = provider_integer(&caller, &value)?;
            if p.is_negative()
                || !p.is_odd()
                || p.num_bits() > 8192
                || g.is_negative()
                || value.is_negative()
                || value.num_bits() > 8192
                || g >= p
            {
                return Ok(None);
            }
            let dh = Dh::from_pqg(p, None, g);
            if private != 0 {
                dh.and_then(|dh| dh.set_private_key(value))
                    .and_then(PKey::from_dh)
                    .ok()
                    .map(|key| ExternRef::new(&mut caller, key))
                    .transpose()
            } else {
                dh.and_then(|dh| dh.set_public_key(value))
                    .and_then(PKey::from_dh)
                    .ok()
                    .map(|key| ExternRef::new(&mut caller, key))
                    .transpose()
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DesMaterial.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, offset: i32, size: i32, op: i32| {
            if !matches!(size, 8 | 24) || offset < 0 || offset > input.len(&caller)? as i32 - size {
                return Ok((None, -1));
            }
            let mut bytes = read_bytes(&mut caller, &input, offset, size)?;
            match op {
                jca::DES_PARITY => {
                    return Ok((None, bytes.iter().all(|b| b.count_ones() % 2 == 1) as i32));
                }
                jca::DES_WEAK if size == 8 => {
                    // DESKeySpec compares the original bytes, including the parity bits.
                    let value = u64::from_be_bytes(bytes[..].try_into()?);
                    return Ok((None, WEAK_KEYS.contains(&value) as i32));
                }
                jca::DES_ADJUST => {
                    for byte in bytes.iter_mut() {
                        *byte ^= (byte.count_ones() as u8 & 1) ^ 1;
                    }
                }
                jca::DES_COPY => {}
                _ => return Ok((None, -1)),
            }
            Ok((Some(bytes_array(&mut caller, &input, &bytes)?), 0))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PbkdfOpen.name(),
        |mut caller: Caller<'_, T>,
         name: GuestArray,
         provider: Option<GuestArray>,
         release: i32| {
            if let Some(provider) = provider {
                let name = string(&mut caller, &provider)?;
                if !known_provider(&name) {
                    return Ok((sig::NO_PROVIDER, 0));
                }
                if name != "SunJCE" {
                    return Ok((sig::ALGORITHM, 0));
                }
            }
            let name = string(&mut caller, &name)?;
            let upper = name.to_ascii_uppercase();
            let name = match upper
                .strip_prefix("OID.")
                .filter(|n| n.starts_with("1."))
                .unwrap_or(&upper)
            {
                "DES" => return Ok((sig::OK, jca::DES_FACTORY)),
                "DESEDE" | "TRIPLEDES" => return Ok((sig::OK, jca::DESEDE_FACTORY)),
                "PBE" => PASSWORDS[0],
                "1.2.840.113549.1.5.12" => DIGESTS[0],
                "1.2.840.113549.1.5.3" => PASSWORDS[0],
                "1.2.840.113549.1.12.1.3" => PASSWORDS[2],
                "1.2.840.113549.1.12.1.6" => PASSWORDS[3],
                "1.2.840.113549.1.12.1.5" => PASSWORDS[4],
                "1.2.840.113549.1.12.1.2" => PASSWORDS[5],
                "1.2.840.113549.1.12.1.1" => PASSWORDS[6],
                _ => &name,
            };
            Ok(
                match lookup(DIGESTS, name, release)
                    .or_else(|| lookup(PASSWORDS, name, release).map(|i| jca::PBE_FACTORY + i))
                {
                    Some(i) => (sig::OK, i),
                    None => (sig::ALGORITHM, 0),
                },
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SecretKeyName.name(),
        |mut caller: Caller<'_, T>, kind: i32, template: GuestArray| {
            let name = if kind >= jca::PBE_FACTORY {
                PASSWORDS.get((kind - jca::PBE_FACTORY) as usize)
            } else {
                DIGESTS.get(kind as usize)
            }
            .context("unknown secret key algorithm")?;
            char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PbePassword.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, template: GuestArray, release: i32| {
            if release < 25 {
                let units = Zeroizing::new(units(&mut caller, &chars)?);
                if units.as_slice() != [0] && !units.iter().all(|c| (32..=126).contains(c)) {
                    return Ok(None);
                }
                let bytes = Zeroizing::new(units.iter().map(|&c| c as u8).collect::<Vec<_>>());
                return Ok(Some(bytes_array(&mut caller, &template, &bytes)?));
            }
            let password = utf8_password(&mut caller, &chars)?;
            Ok(Some(bytes_array(
                &mut caller,
                &template,
                password.as_bytes(),
            )?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PbeRecover.name(),
        |mut caller: Caller<'_, T>,
         algorithm: GuestArray,
         format: GuestArray,
         bytes: GuestArray,
         template: GuestArray,
         release: i32| {
            if lookup(PASSWORDS, &string(&mut caller, &algorithm)?, release).is_none()
                || !string(&mut caller, &format)?.eq_ignore_ascii_case("RAW")
            {
                return Ok(None);
            }
            let len = bytes.len(&caller)? as i32;
            let data = read_bytes(&mut caller, &bytes, 0, len)?;
            Ok(Some(char_array(
                &mut caller,
                &template,
                data.iter().map(|b| u16::from(b & 127)),
            )?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PbkdfDerive.name(),
        |mut caller: Caller<'_, T>,
         kind: i32,
         password: GuestArray,
         salt: GuestArray,
         iterations: i32,
         bits: i32,
         template: GuestArray| {
            let Some(digest) = DIGESTS
                .get(kind as usize)
                .and_then(|n| n.strip_prefix("PBKDF2WithHmac"))
                .and_then(hash_name)
                .and_then(MessageDigest::from_name)
            else {
                return Ok(None);
            };
            if iterations <= 0 || bits <= 0 {
                return Ok(None);
            }
            let password = utf8_password(&mut caller, &password)?;
            let len = salt.len(&caller)? as i32;
            let salt = read_bytes(&mut caller, &salt, 0, len)?;
            let mut derived = Zeroizing::new(vec![0u8; (bits / 8) as usize]);
            if openssl::pkcs5::pbkdf2_hmac(
                password.as_bytes(),
                &salt,
                iterations as usize,
                digest,
                &mut derived,
            )
            .is_err()
            {
                return Ok(None);
            }
            Ok(Some(bytes_array(&mut caller, &template, &derived)?))
        },
    )?;
    Ok(())
}

// Four weak keys and six semi-weak pairs from DESKeySpec.
const WEAK_KEYS: [u64; 16] = [
    0x0101010101010101,
    0xfefefefefefefefe,
    0x1f1f1f1f0e0e0e0e,
    0xe0e0e0e0f1f1f1f1,
    0x01fe01fe01fe01fe,
    0x1fe01fe00ef10ef1,
    0x01e001e001f101f1,
    0x1ffe1ffe0efe0efe,
    0x011f011f010e010e,
    0xe0fee0fef1fef1fe,
    0xfe01fe01fe01fe01,
    0xe01fe01ff10ef10e,
    0xe001e001f101f101,
    0xfe1ffe1ffe0efe0e,
    0x1f011f010e010e01,
    0xfee0fee0fef1fef1,
];
