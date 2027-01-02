//! Asymmetric key generation and standard Java key encodings.

use openssl::{
    dsa::Dsa,
    ec::{EcGroup, EcKey},
    nid::Nid,
    pkey::{Id, Public},
    pkey_ctx::PkeyCtx,
    rsa::Rsa,
};
use openssl_sys as ffi;

use super::*;
mod components;
#[cfg(any(windows, target_os = "macos"))]
mod rsa_public;
#[cfg(any(windows, target_os = "macos"))]
mod rsa_private;
#[cfg(any(windows, target_os = "macos"))]
pub(in crate::runtime_cli::archive::crypto) use rsa_private::RsaPrivate;
#[cfg(any(windows, target_os = "macos"))]
pub(in crate::runtime_cli::archive::crypto) use rsa_public::RsaPublic;
mod dh;
mod dsa;
mod specs;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Algorithm {
    Rsa,
    RsaPss,
    Ec,
    Dsa,
    Ed,
    Ed25519,
    Ed448,
    Xdh,
    X25519,
    X448,
    Dh,
}

impl Algorithm {
    const ALL: [Self; 11] = [
        Self::Rsa,
        Self::RsaPss,
        Self::Ec,
        Self::Dsa,
        Self::Ed,
        Self::Ed25519,
        Self::Ed448,
        Self::Xdh,
        Self::X25519,
        Self::X448,
        Self::Dh,
    ];

    fn open(name: &str, release: i32) -> Option<Self> {
        let name = name.to_ascii_uppercase();
        match name.as_str() {
            #[cfg(any(windows, target_os = "macos"))]
            "ED448" | "X448" => return None,
            #[cfg(windows)]
            "EDDSA" | "ED25519" | "XDH" | "X25519" => return None,
            _ => {}
        }
        Some(match name.as_str() {
            "RSA" | "1.2.840.113549.1.1.1" | "OID.1.2.840.113549.1.1.1" => Self::Rsa,
            "RSASSA-PSS" | "1.2.840.113549.1.1.10" | "OID.1.2.840.113549.1.1.10"
                if release >= 11 =>
            {
                Self::RsaPss
            }
            "DH" | "DIFFIEHELLMAN" | "1.2.840.113549.1.3.1" | "OID.1.2.840.113549.1.3.1" => {
                Self::Dh
            }
            "EC" => Self::Ec,
            "DSA" => Self::Dsa,
            "EDDSA" if release >= 17 => Self::Ed,
            "ED25519" if release >= 17 => Self::Ed25519,
            "ED448" if release >= 17 => Self::Ed448,
            "XDH" if release >= 11 => Self::Xdh,
            "X25519" if release >= 11 => Self::X25519,
            "X448" if release >= 11 => Self::X448,
            _ => return None,
        })
    }

    fn from_index(index: i32) -> Result<Self> {
        Self::ALL
            .get(index as usize)
            .copied()
            .context("invalid asymmetric key algorithm")
    }

    fn provider(self) -> &'static str {
        match self {
            Self::Rsa | Self::RsaPss => "SunRsaSign",
            Self::Dsa => "SUN",
            Self::Dh => "SunJCE",
            _ => "SunEC",
        }
    }

    fn accepts(self, id: Id) -> bool {
        match self {
            Self::Rsa => id == Id::RSA,
            Self::RsaPss => id == Id::RSA_PSS,
            Self::Ec => id == Id::EC,
            Self::Dsa => id == Id::DSA,
            Self::Dh => id == Id::DH,
            Self::Ed => id == Id::ED25519 || (cfg!(not(any(windows, target_os = "macos"))) && id == Id::ED448),
            Self::Ed25519 => id == Id::ED25519,
            Self::Ed448 => id == Id::ED448,
            Self::Xdh => id == Id::X25519 || (cfg!(not(any(windows, target_os = "macos"))) && id == Id::X448),
            Self::X25519 => id == Id::X25519,
            Self::X448 => id == Id::X448,
        }
    }

    fn default_config(self, release: i32) -> u32 {
        match self {
            Self::Rsa | Self::RsaPss if release >= 21 => 3072,
            Self::Rsa | Self::RsaPss => 2048,
            Self::Ec if release >= 21 => 384,
            Self::Ec => 256,
            Self::Dh if release >= 21 => 3072,
            Self::Dh | Self::Dsa => 2048,
            Self::Ed | Self::Ed25519 | Self::Xdh | Self::X25519 => 255,
            Self::Ed448 | Self::X448 => 448,
        }
    }

    fn config(self, size: i32, name: Option<&str>, release: i32) -> Option<u32> {
        let (size, named) = match name {
            None => (size, false),
            Some(name) => (
                match (self, name.to_ascii_lowercase().as_str()) {
                    (Self::Ec, "secp256r1" | "p-256" | "prime256v1" | "1.2.840.10045.3.1.7") => 256,
                    (Self::Ec, "secp384r1" | "p-384" | "1.3.132.0.34") => 384,
                    (Self::Ec, "secp521r1" | "p-521" | "1.3.132.0.35") => 521,
                    (Self::Ed | Self::Ed25519, "ed25519") => 255,
                    (Self::Ed | Self::Ed448, "ed448") => 448,
                    (Self::Xdh | Self::X25519, "x25519") => 255,
                    (Self::Xdh | Self::X448, "x448") => 448,
                    _ => return None,
                },
                true,
            ),
        };
        let valid = match self {
            Self::Rsa | Self::RsaPss => !named && (512..=16384).contains(&size),
            Self::Dh => matches!(size, 512 | 768 | 1024 | 1536 | 2048 | 3072 | 4096 | 6144 | 8192),
            Self::Dsa => {
                !named
                    && ((512..=1024).contains(&size) && size % 64 == 0
                        || size == 2048
                        || size == 3072 && release >= 11)
            }
            Self::Ec => matches!(size, 256 | 384 | 521),
            Self::Ed | Self::Xdh => size == 255 || (size == 448 && cfg!(not(any(windows, target_os = "macos")))),
            Self::Ed25519 | Self::X25519 => size == 255,
            Self::Ed448 | Self::X448 => size == 448,
        };
        valid.then_some(size as u32)
    }

    fn generate(self, config: u32, release: i32) -> std::io::Result<PKey<Private>> {
        let size = if config == 0 {
            self.default_config(release)
        } else {
            config
        };
        match self {
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Rsa => PKey::from_rsa(Rsa::generate(size)?),
            #[cfg(any(windows, target_os = "macos"))]
            Self::RsaPss => {
                let pair = unjw_crypto::rsa::generate(size)
                    .ok_or_else(|| std::io::Error::other("RSA key generation unavailable"))?;
                let key = unjw_crypto::java_keys::pss_pkcs8(&pair.private);
                PKey::private_key_from_pkcs8(&key)
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::RsaPss => {
                let mut ctx = PkeyCtx::new_id(Id::RSA_PSS)?;
                ctx.keygen_init()?;
                ctx.set_rsa_keygen_bits(size)?;
                ctx.keygen()
            }
            Self::Dh => return dh::generate(size),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Dsa => PKey::from_dsa(Dsa::generate(size)?),
            #[cfg(any(windows, target_os = "macos"))]
            Self::Dsa => return Err(std::io::ErrorKind::Unsupported.into()),
            Self::Ec => {
                let curve = match size {
                    384 => Nid::SECP384R1,
                    521 => Nid::SECP521R1,
                    _ => Nid::X9_62_PRIME256V1,
                };
                let group = EcGroup::from_curve_name(curve)?;
                #[cfg(not(any(windows, target_os = "macos")))]
                let ec = EcKey::generate(&group)?;
                #[cfg(any(windows, target_os = "macos"))]
                let ec = {
                    let material = unjw_crypto::ec::generate(size)
                        .ok_or_else(|| std::io::Error::other("EC key generation unavailable"))?;
                    let mut ctx = openssl::bn::BigNumContext::new()?;
                    let (point, scalar) = material.split_at(1 + 2 * (size as usize).div_ceil(8));
                    let public = openssl::ec::EcPoint::from_bytes(&group, point, &mut ctx)?;
                    let scalar = BigNum::from_slice(scalar)?;
                    EcKey::from_private_components(&group, &scalar, &public)?
                };
                PKey::from_ec_key(ec)
            }
            #[cfg(target_os = "macos")]
            Self::Ed | Self::Ed25519 | Self::Xdh | Self::X25519 if size == 255 => {
                let signing = matches!(self, Self::Ed | Self::Ed25519);
                let (secret, public) = unjw_crypto::curve25519::generate(signing);
                let id = if signing { Id::ED25519 } else { Id::X25519 };
                let key = PKey::private_key_from_raw_bytes(&secret[..], id)?;
                if key.raw_public_key()? != public {
                    return Err(std::io::Error::other("Curve25519 key encoding mismatch"));
                }
                Ok(key)
            }
            #[cfg(any(windows, target_os = "macos"))]
            _ => return Err(std::io::Error::other("unsupported OS key algorithm")),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Ed25519 => PKey::generate_ed25519(),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Ed | Self::Ed448 if size == 448 => PKey::generate_ed448(),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Ed | Self::Ed448 => PKey::generate_ed25519(),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::X25519 => PKey::generate_x25519(),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Xdh | Self::X448 if size == 448 => PKey::generate_x448(),
            #[cfg(not(any(windows, target_os = "macos")))]
            Self::Xdh | Self::X448 => PKey::generate_x25519(),
        }
        .map_err(Into::into)
    }
}

pub(in crate::runtime_cli::archive::crypto) fn key_name(id: Id) -> &'static str {
    match id {
        Id::RSA => "RSA",
        Id::RSA_PSS => "RSASSA-PSS",
        Id::DSA => "DSA",
        Id::EC => "EC",
        Id::ED25519 | Id::ED448 => "EdDSA",
        Id::X25519 | Id::X448 => "XDH",
        Id::DH => "DH",
        _ => "Unknown",
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn ec_public<T: HasPublic>(key: &PKeyRef<T>) -> Option<Vec<u8>> {
    let key = key.ec_key().ok()?;
    let group = key.group();
    if !matches!(group.curve_name()?, Nid::X9_62_PRIME256V1 | Nid::SECP384R1 | Nid::SECP521R1) {
        return None;
    }
    let mut ctx = openssl::bn::BigNumContext::new().ok()?;
    key.public_key().to_bytes(group, openssl::ec::PointConversionForm::UNCOMPRESSED, &mut ctx).ok()
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn ec_private(key: &PKeyRef<Private>) -> Option<Zeroizing<Vec<u8>>> {
    let public = ec_public(key)?;
    let n = (public.len() - 1) / 2;
    let scalar = Zeroizing::new(key.ec_key().ok()?.private_key().to_vec_padded(n as i32).ok()?);
    let mut encoded = Zeroizing::new(Vec::with_capacity(public.len() + n));
    encoded.extend_from_slice(&public);
    encoded.extend_from_slice(&scalar);
    Some(encoded)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    dh::link(linker)?;
    dsa::link(linker)?;
    specs::link(linker)?;
    components::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::AsymmetricAvailable.name(),
        |op: i32, kind: i32| {
            use unjw::wasm::archive_runtime::crypto::asymmetric;
            let available = match op {
                asymmetric::KEY_PAIR => match Algorithm::from_index(kind) {
                    Ok(Algorithm::Dsa) => !cfg!(any(windows, target_os = "macos")),
                    Ok(Algorithm::Dh) => !cfg!(target_os = "macos"),
                    Ok(_) => true, // AsymmetricOpen already filtered the curve.
                    Err(_) => false,
                },
                asymmetric::AGREEMENT => match kind {
                    0 => !cfg!(target_os = "macos"),
                    1 => true,
                    2 | 3 => !cfg!(windows),
                    4 => !cfg!(any(windows, target_os = "macos")),
                    _ => false,
                },
                asymmetric::PARAMETERS => !cfg!(any(windows, target_os = "macos")),
                _ => false,
            };
            i32::from(available)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AgreementAccepts.name(),
        |caller: Caller<'_, T>, private: Handle, kind: i32| {
            let Ok(private) = object::<PKey<Private>, _>(&caller, &private) else { return Ok(0i32) };
            let id = private.id();
            Ok(i32::from(match kind {
                0 => !cfg!(target_os = "macos") && id == Id::DH,
                1 => id == Id::EC,
                2 => matches!(id, Id::X25519 | Id::X448),
                3 => id == Id::X25519,
                4 => id == Id::X448,
                _ => false,
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AgreementDerive.name(),
        |mut caller: Caller<'_, T>, private: Handle, public: Handle, template: GuestArray| {
            let key = object::<PKey<Private>, _>(&caller, &private)?;
            #[cfg(any(windows, target_os = "macos"))]
            if RsaPublic::get(&caller, &public)?.is_some() {
                return Ok(None);
            }
            let peer = object::<PKey<Public>, _>(&caller, &public)?;
            if key.id() != peer.id() || !matches!(key.id(), Id::DH | Id::EC | Id::X25519 | Id::X448) {
                return Ok(None);
            }
            #[cfg(any(windows, target_os = "macos"))]
            if key.id() == Id::EC {
                let secret = ec_private(key).zip(ec_public(peer))
                    .and_then(|(sk, pk)| unjw_crypto::ec::agree(&sk, &pk));
                return secret.map(|bytes| bytes_array(&mut caller, &template, &bytes)).transpose();
            }
            #[cfg(any(windows, target_os = "macos"))]
            if matches!(key.id(), Id::X25519 | Id::X448) {
                #[cfg(target_os = "macos")]
                if key.id() == Id::X25519 {
                    let secret = key.raw_private_key().ok().map(Zeroizing::new)
                        .zip(peer.raw_public_key().ok())
                        .and_then(|(sk, pk)| unjw_crypto::curve25519::agree(&sk, &pk));
                    return secret.map(|bytes| bytes_array(&mut caller, &template, &bytes[..])).transpose();
                }
                return Ok(None);
            }
            #[cfg(windows)]
            if key.id() == Id::DH {
                let secret = key.dh().ok().zip(peer.dh().ok()).and_then(|(local,remote)| {
                    if local.prime_p() != remote.prime_p() || local.generator() != remote.generator() {
                        return None;
                    }
                    let x = Zeroizing::new(local.private_key().to_vec());
                    unjw_crypto::dh::agree(
                        &local.prime_p().to_vec(), &local.generator().to_vec(),
                        &local.public_key().to_vec(), &x, &remote.public_key().to_vec(),
                    )
                });
                return secret.map(|bytes| bytes_array(&mut caller, &template, &bytes)).transpose();
            }
            #[cfg(any(windows, target_os = "macos"))]
            { Ok(None) }
            #[cfg(not(any(windows, target_os = "macos")))]
            {
                let result = (|| {
                    let mut deriver = openssl::derive::Deriver::new(key)?;
                    deriver.set_peer(peer)?;
                    let width = deriver.len()?;
                    let mut bytes = zeroize::Zeroizing::new(vec![0u8; width]);
                    let used = deriver.derive(&mut bytes)?;
                    // JCE DH secrets occupy the modulus width, including leading zeroes.
                    if key.id() == Id::DH && used < width {
                        bytes.copy_within(..used, width - used);
                        bytes[..width - used].fill(0);
                    } else {
                        bytes.truncate(used);
                    }
                    Ok::<_, ErrorStack>(bytes)
                })();
                match result {
                    Ok(bytes) if !bytes.is_empty() => bytes_array(&mut caller, &template, &bytes).map(Some),
                    _ => Ok(None),
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AsymmetricOpen.name(),
        |mut caller: Caller<'_, T>,
         name: GuestArray,
         provider: Option<GuestArray>,
         release: i32| {
            let provider = provider
                .map(|value| string(&mut caller, &value))
                .transpose()?;
            if provider
                .as_deref()
                .is_some_and(|value| !known_provider(value))
            {
                return Ok((sig::NO_PROVIDER, 0));
            }
            let name = string(&mut caller, &name)?;
            let algorithm = Algorithm::open(&name, release).filter(|value| {
                provider
                    .as_deref()
                    .is_none_or(|provider| value.provider() == provider)
            });
            Ok(match algorithm {
                Some(algorithm) => (sig::OK, algorithm as i32),
                None => (sig::ALGORITHM, 0),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AsymmetricParams.name(),
        |mut caller: Caller<'_, T>,
         algorithm: i32,
         size: i32,
         name: Option<GuestArray>,
         release: i32| {
            let name = name.map(|value| string(&mut caller, &value)).transpose()?;
            let config = Algorithm::from_index(algorithm)?.config(size, name.as_deref(), release);
            Ok(config.unwrap_or(0) as i32)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AsymmetricGenerate.name(),
        |mut caller: Caller<'_, T>, algorithm: i32, config: i32, release: i32| {
            let algorithm = Algorithm::from_index(algorithm)?;
            #[cfg(any(windows, target_os = "macos"))]
            if algorithm == Algorithm::Rsa {
                let size = if config == 0 { algorithm.default_config(release) } else { config as u32 };
                let Some((private, public)) = RsaPrivate::pair(size) else { return Ok((None, None)) };
                return Ok((
                    Some(ExternRef::new(&mut caller, private)?),
                    Some(ExternRef::new(&mut caller, public)?),
                ));
            }
            let keys = algorithm.generate(config as u32, release)
                .and_then(|private| {
                    let public = PKey::public_key_from_der(&private.public_key_to_der()?)?;
                    Ok((private, public))
                });
            match keys {
                Ok((private, public)) => Ok((
                    Some(ExternRef::new(&mut caller, private)?),
                    Some(ExternRef::new(&mut caller, public)?),
                )),
                Err(_) => Ok((None, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AsymmetricDecode.name(),
        |mut caller: Caller<'_, T>, algorithm: i32, kind: i32, encoded: GuestArray| {
            let algorithm = Algorithm::from_index(algorithm)?;
            let len = encoded.len(&caller)? as i32;
            let data = read_bytes(&mut caller, &encoded, 0, len)?;
            if kind == sig::PRIVATE {
                #[cfg(any(windows, target_os = "macos"))]
                if algorithm == Algorithm::Rsa {
                    match RsaPrivate::decode(&data) {
                        Ok(Some(key)) => return Ok(Some(ExternRef::new(&mut caller, key)?)),
                        Err(()) => return Ok(None),
                        Ok(None) => {}
                    }
                }
                let key = PKey::private_key_from_pkcs8(&data)
                    .ok()
                    .filter(|key| algorithm.accepts(key.id()));
                key.map(|key| ExternRef::new(&mut caller, key)).transpose()
            } else {
                #[cfg(any(windows, target_os = "macos"))]
                if algorithm == Algorithm::Rsa {
                    return RsaPublic::decode(&data)
                        .map(|key| ExternRef::new(&mut caller, key)).transpose();
                }
                let key = PKey::public_key_from_der(&data)
                    .ok()
                    .filter(|key| algorithm.accepts(key.id()));
                key.map(|key| ExternRef::new(&mut caller, key)).transpose()
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PublicKeyAlgorithm.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            #[cfg(any(windows, target_os = "macos"))]
            if RsaPublic::get(&caller, &handle)?.is_some() {
                return char_array(&mut caller, &template, "RSA".encode_utf16());
            }
            let key = object::<PKey<Public>, _>(&caller, &handle)?;
            let name = key_name(key.id());
            char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PublicKeyEncode.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(key) = RsaPublic::get(&caller, &handle)? {
                let bytes = key.encoded.clone();
                return bytes_array(&mut caller, &template, &bytes);
            }
            let bytes = object::<PKey<Public>, _>(&caller, &handle)?.public_key_to_der()?;
            bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePublicKey.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(cert) = super::super::trust::certificate_fields(&caller, &handle)? {
                if let Some(key) = RsaPublic::decode(cert.subject_public_key_info) {
                    return Ok(Some(ExternRef::new(&mut caller, key)?));
                }
                let key = PKey::public_key_from_der(cert.subject_public_key_info).ok();
                return key.map(|key| ExternRef::new(&mut caller, key)).transpose();
            }
            let certificate = super::super::trust::decoded_certificate(&caller, &handle)?;
            let key = certificate.public_key().ok();
            key.map(|key| ExternRef::new(&mut caller, key)).transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateCanVerify.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let cert = super::super::trust::encoded_certificate(&caller, &handle)?;
            let permitted = unjw_crypto::usage::can_verify(&cert);
            Ok(i32::from(permitted))
        },
    )?;
    Ok(())
}

fn parameter_hex(n: &BigNum) -> String {
    use std::fmt::Write;
    let mut text = String::from(if n.is_negative() { "   -" } else { "    " });
    if n.num_bits() == 0 {
        text.push_str("00");
    }
    for (i, b) in n.to_vec().into_iter().enumerate() {
        if i > 0 && i % 32 == 0 {
            text.push_str("\n    ");
        } else if i > 0 && i % 4 == 0 {
            text.push(' ');
        }
        write!(text, "{b:02x}").unwrap();
    }
    text
}
