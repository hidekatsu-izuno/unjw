//! JCA key interfaces expose the actual provider key, including the concrete
//! EdDSA/XDH curve chosen by a generic key generator or encoded key factory.
use super::*;
use openssl::bn::BigNumContext;

fn kind(id: Id) -> i32 {
    (match id {
        Id::RSA => Algorithm::Rsa,
        Id::RSA_PSS => Algorithm::RsaPss,
        Id::EC => Algorithm::Ec,
        Id::DSA => Algorithm::Dsa,
        Id::ED25519 => Algorithm::Ed25519,
        Id::ED448 => Algorithm::Ed448,
        Id::X25519 => Algorithm::X25519,
        Id::X448 => Algorithm::X448,
        Id::DH => Algorithm::Dh,
        _ => return -1,
    }) as i32
}

fn private_kind(key: &PKeyRef<Private>) -> i32 {
    if matches!(key.id(), Id::RSA | Id::RSA_PSS) {
        let Ok(rsa) = key.rsa() else { return -1 };
        // A non-CRT PKCS #8 key can encode absent CRT values as zero.
        if [
            Some(rsa.e()),
            rsa.p(),
            rsa.q(),
            rsa.dmp1(),
            rsa.dmq1(),
            rsa.iqmp(),
        ]
        .iter()
        .any(|part| part.is_none_or(|v| v.num_bits() == 0))
        {
            return 11;
        }
    }
    kind(key.id())
}

// EC components: p, a, b, G.x, G.y, order, cofactor, W.x, W.y.
// The private scalar s is available only through private_component.
fn ec_component<K: HasPublic>(key: &PKeyRef<K>, index: i32) -> Result<Option<BigNum>> {
    let ec = key.ec_key()?;
    let group = ec.group();
    let mut ctx = BigNumContext::new()?;
    let mut value = BigNum::new()?;
    match index {
        0..=2 => {
            let mut a = BigNum::new()?;
            let mut b = BigNum::new()?;
            group.components_gfp(&mut value, &mut a, &mut b, &mut ctx)?;
            if index == 1 {
                value = a;
            }
            if index == 2 {
                value = b;
            }
        }
        3 | 4 | 7 | 8 => {
            let point = if index < 5 {
                group.generator_opt().context("missing EC generator")?
            } else {
                ec.public_key()
            };
            let mut y = BigNum::new()?;
            point.affine_coordinates_gfp(group, &mut value, &mut y, &mut ctx)?;
            if index == 4 || index == 8 {
                value = y;
            }
        }
        5 => group.order(&mut value, &mut ctx)?,
        6 => group.cofactor(&mut value, &mut ctx)?,
        _ => return Ok(None),
    }
    Ok(Some(value))
}

// RFC 8032 encodes y in little-endian order, with the parity of x in the
// top bit. RFC 7748 encodes u in little-endian order without a sign bit.
fn modern_component<K: HasPublic>(key: &PKeyRef<K>, index: i32) -> Result<Option<BigNum>> {
    let mut bytes = key.raw_public_key()?;
    let high = bytes.last_mut().context("empty public key")?;
    if index == 1 && matches!(key.id(), Id::ED25519 | Id::ED448) {
        return Ok(Some(BigNum::from_u32(u32::from(*high >> 7))?));
    }
    if index != 0 {
        return Ok(None);
    }
    if key.id() != Id::X448 {
        *high &= 0x7f;
    }
    bytes.reverse();
    Ok(Some(BigNum::from_slice(&bytes)?))
}

fn public_component<K: HasPublic>(key: &PKeyRef<K>, index: i32) -> Result<Option<BigNum>> {
    let value = match key.id() {
        Id::RSA | Id::RSA_PSS => {
            let rsa = key.rsa()?;
            match index {
                0 => rsa.n(),
                1 => rsa.e(),
                _ => return Ok(None),
            }
            .to_owned()?
        }
        Id::DSA => {
            let dsa = key.dsa()?;
            match index {
                0 => dsa.p(),
                1 => dsa.q(),
                2 => dsa.g(),
                3 => dsa.pub_key(),
                _ => return Ok(None),
            }
            .to_owned()?
        }
        Id::DH => {
            let dh = key.dh()?;
            match index {
                0 => dh.prime_p(),
                1 => return Ok(dh.prime_q().map(|q| q.to_owned()).transpose()?),
                2 => dh.generator(),
                3 => dh.public_key(),
                _ => return Ok(None),
            }
            .to_owned()?
        }
        Id::EC => return ec_component(key, index),
        Id::ED25519 | Id::ED448 | Id::X25519 | Id::X448 => return modern_component(key, index),
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn private_component(key: &PKeyRef<Private>, index: i32) -> Result<Option<BigNum>> {
    let value = match (key.id(), index) {
        (Id::RSA | Id::RSA_PSS, 2..=7) => {
            let rsa = key.rsa()?;
            let part = match index {
                2 => Some(rsa.d()),
                3 => rsa.p(),
                4 => rsa.q(),
                5 => rsa.dmp1(),
                6 => rsa.dmq1(),
                _ => rsa.iqmp(),
            };
            return Ok(part.map(|v| v.to_owned()).transpose()?);
        }
        (Id::DSA, 4) => key.dsa()?.priv_key().to_owned()?,
        (Id::DH, 4) => key.dh()?.private_key().to_owned()?,
        (Id::EC, 9) => key.ec_key()?.private_key().to_owned()?,
        _ => return public_component(key, index),
    };
    Ok(Some(value))
}

fn curve_name(id: Id) -> Option<&'static str> {
    Some(match id {
        Id::ED25519 => "Ed25519",
        Id::ED448 => "Ed448",
        Id::X25519 => "X25519",
        Id::X448 => "X448",
        _ => return None,
    })
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityKeyKind.name(),
        |caller: Caller<'_, T>, handle: Handle, private: i32| {
            Ok(if private != 0 {
                #[cfg(any(windows, target_os = "macos"))]
                if object::<crate::runtime_cli::signing::Identity, _>(&caller, &handle).is_ok() {
                    return Ok(unjw::wasm::archive_runtime::crypto::OPAQUE_SIGNING_KEY);
                }
                #[cfg(any(windows, target_os = "macos"))]
                if GeneratedRsa::get(&caller, &handle)?.is_some() { return Ok(Algorithm::Rsa as i32); }
                private_kind(object::<PKey<Private>, _>(&caller, &handle)?)
            } else {
                #[cfg(any(windows, target_os = "macos"))]
                if RsaPublic::get(&caller, &handle)?.is_some() { return Ok(Algorithm::Rsa as i32); }
                kind(object::<PKey<Public>, _>(&caller, &handle)?.id())
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityKeyComponent.name(),
        |mut caller: Caller<'_, T>, handle: Handle, private: i32, index: i32| {
            let component = if private != 0 {
                #[cfg(any(windows, target_os = "macos"))]
                if let Some(key) = GeneratedRsa::get(&caller, &handle)? {
                    return key.component(index).map(|n| ExternRef::new(&mut caller, n)).transpose();
                }
                private_component(object::<PKey<Private>, _>(&caller, &handle)?, index)?
            } else {
                #[cfg(any(windows, target_os = "macos"))]
                if let Some(key) = RsaPublic::get(&caller, &handle)? {
                    return key.component(index).map(|n| ExternRef::new(&mut caller, n)).transpose();
                }
                public_component(object::<PKey<Public>, _>(&caller, &handle)?, index)?
            };
            component
                .map(|n| ExternRef::new(&mut caller, java_integer(&n)))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityKeyBytes.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         private: i32,
         index: i32,
         template: GuestArray| {
            let bytes = if private != 0 {
                #[cfg(any(windows, target_os = "macos"))]
                if GeneratedRsa::get(&caller, &handle)?.is_some() { return Ok(None); }
                let key = object::<PKey<Private>, _>(&caller, &handle)?;
                match (index, curve_name(key.id())) {
                    (0, Some(_)) => key.raw_private_key()?,
                    (1, Some(name)) => {
                        return char_array(&mut caller, &template, name.encode_utf16()).map(Some);
                    }
                    _ => return Ok(None),
                }
            } else {
                #[cfg(any(windows, target_os = "macos"))]
                if RsaPublic::get(&caller, &handle)?.is_some() { return Ok(None); }
                let key = object::<PKey<Public>, _>(&caller, &handle)?;
                match (index, curve_name(key.id())) {
                    (0, Some(_)) => key.raw_public_key()?,
                    (1, Some(name)) => {
                        return char_array(&mut caller, &template, name.encode_utf16()).map(Some);
                    }
                    _ => return Ok(None),
                }
            };
            let bytes = Zeroizing::new(bytes);
            Ok(Some(bytes_array(&mut caller, &template, &bytes)?))
        },
    )?;
    Ok(())
}
