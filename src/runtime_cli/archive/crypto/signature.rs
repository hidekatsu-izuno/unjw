//! Signing state for guest JCA objects.

use crate::runtime_cli::MutexExt;
pub(super) mod keys;
pub(in crate::runtime_cli::archive) mod xml_keys;

use foreign_types::ForeignTypeRef;
use openssl::{
    bn::BigNum,
    dsa::DsaSig,
    ecdsa::EcdsaSig,
    pkey::{HasPublic, Id, PKeyRef, Public},
    pkey_ctx::PkeyCtxRef,
    rsa::Padding,
    sign::RsaPssSaltlen,
};
use openssl_sys as ffi;
use zeroize::Zeroize;

use super::trust::object;
use super::*;
use crate::runtime_cli::archive::http::char_array;
use unjw::wasm::archive_runtime::crypto::signature as sig;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Rsa,
    RsaPss,
    Ec,
    Dsa,
    Ed,
    Ed25519,
    Ed448,
}

#[cfg(any(windows, target_os = "macos"))]
type SignatureDigest = &'static str;
#[cfg(not(any(windows, target_os = "macos")))]
type SignatureDigest = &'static MdRef;

struct Algorithm {
    family: Family,
    digest: Option<SignatureDigest>,
    p1363: bool,
}

type SignatureResult<T> = std::result::Result<T, i32>;

#[derive(Clone, Copy)]
struct Pss {
    digest: SignatureDigest,
    mgf_digest: SignatureDigest,
    salt: i32,
}

impl Pss {
    fn new(digest: &str, mask: &str, mgf_digest: &str, salt: i32, trailer: i32) -> Option<Self> {
        if !mask.eq_ignore_ascii_case("MGF1") && mask != "1.2.840.113549.1.1.8"
            || salt < 0
            || trailer != 1
        {
            return None;
        }
        let lookup = |name: &str| {
            let normalized = hash_name(&name.to_ascii_uppercase())?;
            if !normalized.starts_with("SHA") {
                return None;
            }
            #[cfg(any(windows, target_os = "macos"))]
            return Some(normalized);
            #[cfg(not(any(windows, target_os = "macos")))]
            Md::from_nid(MessageDigest::from_name(normalized)?.type_())
        };
        Some(Self {
            digest: lookup(digest)?,
            mgf_digest: lookup(mgf_digest)?,
            salt,
        })
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn configure<T: HasPublic>(
        &self,
        context: &mut PkeyCtxRef<T>,
        key: &PKeyRef<T>,
    ) -> SignatureResult<()> {
        let encoded_size = (key.bits() as usize).saturating_sub(1).div_ceil(8);
        if encoded_size < self.digest.size() + self.salt as usize + 2 {
            return Err(sig::KEY);
        }
        context
            .set_rsa_padding(Padding::PKCS1_PSS)
            .map_err(|_| sig::KEY)?;
        context
            .set_rsa_mgf1_md(self.mgf_digest)
            .map_err(|_| sig::KEY)?;
        context
            .set_rsa_pss_saltlen(RsaPssSaltlen::custom(self.salt))
            .map_err(|_| sig::KEY)
    }
}

fn known_provider(name: &str) -> bool {
    matches!(name, "SunRsaSign" | "SunEC" | "SUN" | "SunJCE")
}

impl Algorithm {
    fn open(name: &str, release: i32) -> Option<Self> {
        let name = name.to_ascii_uppercase();
        let (name, p1363) = name
            .strip_suffix("INP1363FORMAT")
            .map_or((name.as_str(), false), |name| (name, true));
        if p1363 && release < 11 {
            return None;
        }
        let ed = match name {
            "EDDSA" => Some(Family::Ed),
            "ED25519" | "1.3.101.112" | "OID.1.3.101.112" => Some(Family::Ed25519),
            "ED448" | "1.3.101.113" | "OID.1.3.101.113" => Some(Family::Ed448),
            _ => None,
        };
        if let Some(family) = ed {
            if cfg!(windows) || (cfg!(target_os = "macos") && family == Family::Ed448) {
                return None;
            }
            return (release >= 17 && !p1363).then_some(Self {
                family,
                digest: None,
                p1363,
            });
        }
        let alias = name.strip_prefix("OID.").unwrap_or(name);
        if matches!(alias, "RSASSA-PSS" | "1.2.840.113549.1.1.10") && !p1363 {
            return (release >= 11).then_some(Self {
                family: Family::RsaPss,
                digest: None,
                p1363,
            });
        }
        let (digest, family) = match alias {
            "1.2.840.113549.1.1.5" => ("SHA1", "RSA"),
            "1.2.840.113549.1.1.11" => ("SHA256", "RSA"),
            "1.2.840.113549.1.1.12" => ("SHA384", "RSA"),
            "1.2.840.113549.1.1.13" => ("SHA512", "RSA"),
            "1.2.840.10045.4.3.2" => ("SHA256", "ECDSA"),
            "1.2.840.10045.4.3.3" => ("SHA384", "ECDSA"),
            "1.2.840.10045.4.3.4" => ("SHA512", "ECDSA"),
            "DSA" => ("SHA1", "DSA"),
            _ => name.split_once("WITH")?,
        };
        let family = match family {
            "RSA" if !p1363 => Family::Rsa,
            "ECDSA" => Family::Ec,
            "DSA" => Family::Dsa,
            _ => return None,
        };
        #[cfg(any(windows, target_os = "macos"))]
        let digest = {
            if family == Family::Dsa {
                return None;
            }
            let name = match digest {
                "MD5" if family == Family::Rsa => "MD5",
                "SHA" | "SHA1" | "SHA224" | "SHA256" | "SHA384" | "SHA512" => hash_name(digest)?,
                _ => return None,
            };
            if family == Family::Rsa {
                unjw_crypto::rsa::Scheme::new(name, None)?;
            }
            #[cfg(windows)]
            if name == "SHA224" {
                return None;
            }
            name
        };
        #[cfg(not(any(windows, target_os = "macos")))]
        let digest = match digest {
            "MD5" if family == Family::Rsa => Md::md5(),
            "SHA" | "SHA1" => Md::sha1(),
            "SHA224" => Md::sha224(),
            "SHA256" => Md::sha256(),
            "SHA384" => Md::sha384(),
            "SHA512" => Md::sha512(),
            "SHA512/224" if family == Family::Rsa && release >= 11 => {
                Md::from_nid(MessageDigest::from_name("SHA512-224")?.type_())?
            }
            "SHA512/256" if family == Family::Rsa && release >= 11 => {
                Md::from_nid(MessageDigest::from_name("SHA512-256")?.type_())?
            }
            "SHA3-224" if release >= 11 => Md::sha3_224(),
            "SHA3-256" if release >= 11 => Md::sha3_256(),
            "SHA3-384" if release >= 11 => Md::sha3_384(),
            "SHA3-512" if release >= 11 => Md::sha3_512(),
            _ => return None,
        };
        Some(Self {
            family,
            digest: Some(digest),
            p1363,
        })
    }

    fn provider(&self) -> &'static str {
        match self.family {
            Family::Rsa | Family::RsaPss => "SunRsaSign",
            Family::Dsa => "SUN",
            _ => "SunEC",
        }
    }

    fn accepts(&self, id: Id) -> bool {
        match self.family {
            Family::Rsa => id == Id::RSA,
            Family::RsaPss => matches!(id, Id::RSA | Id::RSA_PSS),
            Family::Ec => id == Id::EC,
            Family::Dsa => id == Id::DSA,
            Family::Ed => id == Id::ED25519 || (cfg!(not(target_os = "macos")) && id == Id::ED448),
            Family::Ed25519 => id == Id::ED25519,
            Family::Ed448 => id == Id::ED448,
        }
    }

    #[cfg(not(windows))]
    fn one_shot(&self) -> bool {
        matches!(self.family, Family::Ed | Family::Ed25519 | Family::Ed448)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn parts_width<T: HasPublic>(&self, key: &PKeyRef<T>) -> SignatureResult<usize> {
        let bits = match self.family {
            Family::Ec => key.ec_key().map_err(|_| sig::KEY)?.group().order_bits() as usize,
            Family::Dsa => key.dsa().map_err(|_| sig::KEY)?.q().num_bits() as usize,
            _ => return Err(sig::KEY),
        };
        Ok(bits.div_ceil(8))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn sign_encoding<T: HasPublic>(
        &self,
        key: &PKeyRef<T>,
        data: Vec<u8>,
    ) -> SignatureResult<Vec<u8>> {
        if !self.p1363 {
            return Ok(data);
        }
        let width = self.parts_width(key)? as i32;
        let pad =
            |r: &openssl::bn::BigNumRef, s: &openssl::bn::BigNumRef| -> SignatureResult<Vec<u8>> {
                let mut result = r.to_vec_padded(width).map_err(|_| sig::FAILED)?;
                result.extend(s.to_vec_padded(width).map_err(|_| sig::FAILED)?);
                Ok(result)
            };
        match self.family {
            Family::Ec => {
                let signature = EcdsaSig::from_der(&data).map_err(|_| sig::FAILED)?;
                pad(signature.r(), signature.s())
            }
            Family::Dsa => {
                let signature = DsaSig::from_der(&data).map_err(|_| sig::FAILED)?;
                pad(signature.r(), signature.s())
            }
            _ => Err(sig::FAILED),
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn verification_encoding<'a>(
        &self,
        key: &PKeyRef<Public>,
        data: &'a [u8],
    ) -> SignatureResult<std::borrow::Cow<'a, [u8]>> {
        if !self.p1363 {
            if matches!(
                self.family,
                Family::Rsa | Family::RsaPss | Family::Ed | Family::Ed25519 | Family::Ed448
            ) && data.len() != key.size()
            {
                return Err(sig::FAILED);
            }
            let canonical = match self.family {
                Family::Ec => Some(EcdsaSig::from_der(data).and_then(|sig| sig.to_der())),
                Family::Dsa => Some(DsaSig::from_der(data).and_then(|sig| sig.to_der())),
                _ => None,
            };
            if canonical.is_some_and(|encoding| encoding.as_deref().ok() != Some(data)) {
                return Err(sig::FAILED);
            }
            return Ok(data.into());
        }
        let width = self.parts_width(key)?;
        if data.len() != width * 2 {
            return Err(sig::FAILED);
        }
        let (r, s) = data.split_at(width);
        let r = BigNum::from_slice(r).map_err(|_| sig::FAILED)?;
        let s = BigNum::from_slice(s).map_err(|_| sig::FAILED)?;
        match self.family {
            Family::Ec => EcdsaSig::from_private_components(r, s).and_then(|sig| sig.to_der()),
            Family::Dsa => DsaSig::from_private_components(r, s).and_then(|sig| sig.to_der()),
            _ => return Err(sig::FAILED),
        }
        .map(Into::into)
        .map_err(|_| sig::FAILED)
    }
}

enum Key {
    #[cfg(any(windows, target_os = "macos"))]
    Identity(unjw_crypto::identity::SigningIdentity),
    #[cfg(any(windows, target_os = "macos"))]
    RsaPrivate(keys::RsaPrivate),
    Private(PKey<Private>),
    #[cfg(not(any(windows, target_os = "macos")))]
    Public(PKey<Public>),
    #[cfg(any(windows, target_os = "macos"))]
    Public(VerificationKey),
}

// Java Signature resets its digest after verify(), but keeps the same key.
// Prepare the provider representation once per initVerify, without retaining
// an OpenSSL key object or duplicating private key material.
#[cfg(any(windows, target_os = "macos"))]
struct VerificationKey {
    id: Id,
    bits: u32,
    bytes: Vec<u8>,
    pss_spki: Option<Vec<u8>>,
}

impl Key {
    fn verification(key: &PKey<Public>) -> Option<Self> {
        #[cfg(not(any(windows, target_os = "macos")))]
        return Some(Self::Public(key.clone()));
        #[cfg(any(windows, target_os = "macos"))]
        {
            let id = key.id();
            let bytes = match id {
                Id::RSA | Id::RSA_PSS => key.rsa().ok()?.public_key_to_der_pkcs1().ok()?,
                Id::EC => keys::ec_public(key)?,
                #[cfg(target_os = "macos")]
                Id::ED25519 => key.raw_public_key().ok()?,
                _ => return None,
            };
            let pss_spki = (id == Id::RSA_PSS)
                .then(|| key.public_key_to_der()).transpose().ok()?;
            Some(Self::Public(VerificationKey { id, bits: key.bits(), bytes, pss_spki }))
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
impl Key {
    fn context(&self, algorithm: &Algorithm, pss: Option<Pss>) -> SignatureResult<Option<MdCtx>> {
        let id = match self {
            #[cfg(any(windows, target_os = "macos"))]
            Self::Identity(_) => return Err(sig::KEY),
            Self::Private(key) => key.id(),
            Self::Public(key) => key.id(),
        };
        if !algorithm.accepts(id) {
            return Err(sig::KEY);
        }
        if algorithm.family == Family::RsaPss && pss.is_none() {
            return Ok(None);
        }
        let digest = pss.map(|value| value.digest).or(algorithm.digest);
        let mut context = MdCtx::new().map_err(|_| sig::FAILED)?;
        match self {
            #[cfg(any(windows, target_os = "macos"))]
            Self::Identity(_) => return Err(sig::KEY),
            Self::Private(key) => {
                if key.id() == Id::DSA
                    && let Some(digest) = digest
                    && key.dsa().map_err(|_| sig::KEY)?.q().num_bits() as usize > digest.size() * 8
                {
                    return Err(sig::KEY);
                }
                let inner = context
                    .digest_sign_init(digest, key)
                    .map_err(|_| sig::KEY)?;
                if let Some(pss) = pss {
                    pss.configure(inner, key)?;
                }
            }
            Self::Public(key) => {
                let inner = context
                    .digest_verify_init(digest, key)
                    .map_err(|_| sig::KEY)?;
                if let Some(pss) = pss {
                    pss.configure(inner, key)?;
                }
            }
        }
        Ok(Some(context))
    }
}

#[cfg(any(windows, target_os = "macos"))]
struct NativeSignature {
    rsa: Option<unjw_crypto::rsa::Scheme>,
    digest: Digest,
}

#[cfg(any(windows, target_os = "macos"))]
impl NativeSignature {
    fn new(algorithm: &Algorithm, params: Option<Pss>) -> SignatureResult<Option<Self>> {
        let (digest, salt) = match (algorithm.family, params) {
            (Family::Rsa | Family::Ec, _) => (algorithm.digest.ok_or(sig::ALGORITHM)?, None),
            (Family::RsaPss, Some(p)) => {
                if p.digest != p.mgf_digest {
                    return Err(sig::PARAMETERS);
                }
                (p.digest, Some(p.salt as u32))
            }
            _ => return Ok(None),
        };
        let name = digest;
        let rsa = if algorithm.family == Family::Ec {
            None
        } else {
            Some(unjw_crypto::rsa::Scheme::new(name, salt).ok_or(sig::PARAMETERS)?)
        };
        let (_, digest) = Digest::open(jca::HASH, name, |_| None).ok_or(sig::ALGORITHM)?;
        Ok(Some(Self { rsa, digest }))
    }

    // PKCS #1 represents key components only. Check the PSS restrictions
    // in the original SubjectPublicKeyInfo before passing a key to the OS.
    fn validate_key(key: &Key, params: Option<Pss>) -> SignatureResult<()> {
        let Some(params) = params else { return Ok(()) };
        let (bits, restricted) = match key {
            Key::Identity(identity) => (identity.bits(), false),
            Key::RsaPrivate(k) => (k.bits, false),
            Key::Private(k) => (k.bits(), k.id() == Id::RSA_PSS),
            Key::Public(k) => (k.bits, k.id == Id::RSA_PSS),
        };
        if (bits as usize).saturating_sub(1).div_ceil(8)
            < unjw_crypto::rsa::Scheme::new(params.digest, Some(params.salt as u32))
                .ok_or(sig::PARAMETERS)?
                .digest_len()
                + params.salt as usize
                + 2
        {
            return Err(sig::KEY);
        }
        if !restricted {
            return Ok(());
        }
        let encoded;
        let mut input = match key {
            Key::Identity(_) | Key::RsaPrivate(_) => return Err(sig::KEY),
            Key::Private(k) => {
                encoded = k.public_key_to_der().map_err(|_| sig::KEY)?;
                encoded.as_slice()
            }
            Key::Public(k) => k.pss_spki.as_deref().ok_or(sig::KEY)?,
        };
        let mut spki = unjw_crypto::read_element(&mut input, 0x30).ok_or(sig::KEY)?;
        let mut alg = unjw_crypto::read_element(&mut spki, 0x30).ok_or(sig::KEY)?;
        let oid = unjw_crypto::read_element(&mut alg, 6).ok_or(sig::KEY)?;
        if oid != [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 1, 10] {
            return Err(sig::KEY);
        }
        if !alg.is_empty() {
            let (digest, mask, min_salt) = unjw_crypto::pss(alg).ok_or(sig::KEY)?;
            let limits = Pss::new(digest, "MGF1", mask, min_salt, 1).ok_or(sig::KEY)?;
            if params.digest != limits.digest
                || params.mgf_digest != limits.mgf_digest
                || params.salt < min_salt
            {
                return Err(sig::KEY);
            }
        }
        Ok(())
    }

    fn snapshot(&self) -> SignatureResult<Vec<u8>> {
        self.digest
            .try_clone_hash()
            .ok_or(sig::FAILED)?
            .finish()
            .1
            .ok_or(sig::FAILED)
    }
}

struct Active {
    #[cfg(any(windows, target_os = "macos"))]
    native: Option<NativeSignature>,
    key: Key,
    #[cfg(not(any(windows, target_os = "macos")))]
    context: Option<MdCtx>,
    #[cfg(not(windows))]
    message: Zeroizing<Vec<u8>>,
    started: bool,
}

struct State {
    algorithm: Algorithm,
    active: Option<Active>,
    pss: Option<Pss>,
}

impl State {
    fn initialize(&mut self, key: Key) -> SignatureResult<()> {
        #[cfg(any(windows, target_os = "macos"))]
        let native = NativeSignature::new(&self.algorithm, self.pss)?;
        #[cfg(any(windows, target_os = "macos"))]
        {
            let id = match &key {
                Key::Identity(identity) => {
                    if identity.algorithm() == "RSA" {
                        Id::RSA
                    } else {
                        Id::EC
                    }
                }
                Key::RsaPrivate(_) => Id::RSA,
                Key::Private(k) => k.id(),
                Key::Public(k) => k.id,
            };
            if !self.algorithm.accepts(id) {
                return Err(sig::KEY);
            }
            NativeSignature::validate_key(&key, self.pss)?;
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let context = key.context(&self.algorithm, self.pss)?;
        self.active = Some(Active {
            #[cfg(any(windows, target_os = "macos"))]
            native,
            key,
            #[cfg(not(any(windows, target_os = "macos")))]
            context,
            #[cfg(not(windows))]
            message: Zeroizing::new(Vec::new()),
            started: false,
        });
        Ok(())
    }

    fn set_pss(&mut self, params: Pss) -> SignatureResult<()> {
        if self.algorithm.family != Family::RsaPss {
            return Err(sig::ALGORITHM);
        }
        #[cfg(any(windows, target_os = "macos"))]
        let native = NativeSignature::new(&self.algorithm, Some(params))?;
        if let Some(active) = &mut self.active {
            if active.started {
                return Err(sig::STATE);
            }
            #[cfg(any(windows, target_os = "macos"))]
            {
                NativeSignature::validate_key(&active.key, Some(params))
                    .map_err(|_| sig::PARAMETERS)?;
                active.native = native;
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            {
                active.context = active
                    .key
                    .context(&self.algorithm, Some(params))
                    .map_err(|_| sig::PARAMETERS)?;
            }
        }
        self.pss = Some(params);
        Ok(())
    }

    fn update(&mut self, data: &[u8]) -> SignatureResult<()> {
        let active = self.active.as_mut().ok_or(sig::STATE)?;
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(native) = &mut active.native {
            if native.digest.update(data) != jca::OK {
                return Err(sig::FAILED);
            }
            active.started = true;
            return Ok(());
        }
        #[cfg(target_os = "macos")]
        if self.algorithm.one_shot() {
            active.message.try_reserve(data.len()).map_err(|_| sig::FAILED)?;
            active.message.extend_from_slice(data);
            active.started = true;
            return Ok(());
        }
        #[cfg(any(windows, target_os = "macos"))]
        return Err(sig::FAILED);
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let context = active.context.as_mut().ok_or(sig::FAILED)?;
            if self.algorithm.one_shot() {
                active
                    .message
                    .try_reserve(data.len())
                    .map_err(|_| sig::FAILED)?;
                active.message.extend_from_slice(data);
            } else {
                match active.key {
                    #[cfg(any(windows, target_os = "macos"))]
                    Key::Identity(_) => return Err(sig::PARAMETERS),
                    Key::Private(_) => context.digest_sign_update(data),
                    Key::Public(_) => context.digest_verify_update(data),
                }
                .map_err(|_| sig::FAILED)?;
            }
            active.started = true;
            Ok(())
        }
    }

    fn sign(&mut self, capacity: usize) -> SignatureResult<Vec<u8>> {
        let active = self.active.as_mut().ok_or(sig::STATE)?;
        #[cfg(any(windows, target_os = "macos"))]
        if let Key::RsaPrivate(key) = &active.key {
            let native = active.native.as_ref().ok_or(sig::PARAMETERS)?;
            let scheme = native.rsa.ok_or(sig::KEY)?;
            if capacity < (key.bits as usize).div_ceil(8) {
                return Err(sig::FAILED);
            }
            let output = scheme.sign(&key.der, &native.snapshot()?).ok_or(sig::FAILED)?;
            self.reset()?;
            return Ok(output);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Key::Identity(identity) = &active.key {
            let native = active.native.as_ref().ok_or(sig::PARAMETERS)?;
            let digest = native.snapshot()?;
            let output = if self.algorithm.p1363 {
                identity.sign_p1363(&digest)
            } else {
                identity.sign(native.rsa, &digest)
            }
            .ok_or(sig::FAILED)?;
            if output.len() > capacity {
                return Err(sig::FAILED);
            }
            self.reset()?;
            return Ok(output);
        }
        let Key::Private(key) = &active.key else {
            return Err(sig::STATE);
        };
        #[cfg(target_os = "macos")]
        if self.algorithm.one_shot() {
            if capacity < 64 {
                return Err(sig::FAILED);
            }
            let raw = Zeroizing::new(key.raw_private_key().map_err(|_| sig::KEY)?);
            let signature = unjw_crypto::curve25519::sign(&raw, &active.message).ok_or(sig::FAILED)?;
            self.reset()?;
            return Ok(signature);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(native) = &active.native {
            let digest = native.snapshot()?;
            let signature = if let Some(scheme) = native.rsa {
                let rsa = key.rsa().map_err(|_| sig::KEY)?;
                if capacity < rsa.size() as usize {
                    return Err(sig::FAILED);
                }
                let der = Zeroizing::new(rsa.private_key_to_der().map_err(|_| sig::KEY)?);
                scheme.sign(&der, &digest).ok_or(sig::FAILED)?
            } else {
                let sk = keys::ec_private(key).ok_or(sig::KEY)?;
                if self.algorithm.p1363 {
                    unjw_crypto::ec::sign_p1363(&sk, &digest)
                } else {
                    unjw_crypto::ec::sign(&sk, &digest)
                }
                .ok_or(sig::FAILED)?
            };
            if signature.len() > capacity {
                return Err(sig::FAILED);
            }
            self.reset()?;
            return Ok(signature);
        }
        #[cfg(any(windows, target_os = "macos"))]
        return Err(sig::FAILED);
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let mut output = Vec::new();
            if self.algorithm.one_shot() {
                let mut context = active
                    .key
                    .context(&self.algorithm, self.pss)?
                    .ok_or(sig::FAILED)?;
                context
                    .digest_sign_to_vec(&active.message, &mut output)
                    .map_err(|_| sig::FAILED)?;
            } else {
                active
                    .context
                    .as_mut()
                    .ok_or(sig::FAILED)?
                    .digest_sign_final_to_vec(&mut output)
                    .map_err(|_| sig::FAILED)?;
            }
            let output = self.algorithm.sign_encoding(key, output)?;
            if output.len() > capacity {
                return Err(sig::FAILED);
            }
            self.reset()?;
            Ok(output)
        }
    }

    fn verify(&mut self, data: &[u8]) -> SignatureResult<bool> {
        let active = self.active.as_mut().ok_or(sig::STATE)?;
        let Key::Public(key) = &active.key else {
            return Err(sig::STATE);
        };
        #[cfg(target_os = "macos")]
        if self.algorithm.one_shot() {
            let valid = unjw_crypto::curve25519::verify(&key.bytes, &active.message, data).ok_or(sig::FAILED)?;
            self.reset()?;
            return Ok(valid);
        }
        #[cfg(any(windows, target_os = "macos"))]
        {
            let native = active.native.as_ref().ok_or(sig::FAILED)?;
            let digest = native.snapshot()?;
            let valid = if let Some(scheme) = native.rsa {
                if data.len() != key.bits.div_ceil(8) as usize {
                    return Err(sig::FAILED);
                }
                scheme.verify(&key.bytes, &digest, data)
            } else {
                let public = key.bytes.as_slice();
                if self.algorithm.p1363 {
                    unjw_crypto::ec::verify_p1363(public, &digest, data)
                } else {
                    if !unjw_crypto::ec::canonical_signature(data) {
                        return Err(sig::FAILED);
                    }
                    unjw_crypto::ec::verify(public, &digest, data)
                }
            }
            .ok_or(sig::FAILED)?;
            self.reset()?;
            return Ok(valid);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            if self.algorithm.family == Family::Ec
                && self.algorithm.p1363
                && data.len() != self.algorithm.parts_width(key)? * 2
            {
                self.reset()?;
                return Ok(false);
            }
            let data = self.algorithm.verification_encoding(key, data)?;
            let context = active.context.as_mut().ok_or(sig::FAILED)?;
            // OpenSSL can queue errors for an invalid RSA signature. Its result
            // code distinguishes an invalid signature from a failed operation.
            // SAFETY: The verification context and both counted byte slices are live.
            let result = unsafe {
                if self.algorithm.one_shot() {
                    ffi::EVP_DigestVerify(
                        context.as_ptr(),
                        data.as_ptr(),
                        data.len(),
                        active.message.as_ptr(),
                        active.message.len(),
                    )
                } else {
                    ffi::EVP_DigestVerifyFinal(
                        context.as_ptr(),
                        data.as_ptr().cast_mut(),
                        data.len(),
                    )
                }
            };
            if result != 1 {
                ErrorStack::get();
            }
            if result < 0 {
                return Err(sig::FAILED);
            }
            self.reset()?;
            Ok(result == 1)
        }
    }

    fn reset(&mut self) -> SignatureResult<()> {
        let active = self.active.as_mut().ok_or(sig::STATE)?;
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(native) = &mut active.native {
            if native.digest.reset() != jca::OK {
                return Err(sig::FAILED);
            }
            active.started = false;
            return Ok(());
        }
        #[cfg(target_os = "macos")]
        if self.algorithm.one_shot() {
            active.message.zeroize();
            active.started = false;
            return Ok(());
        }
        #[cfg(any(windows, target_os = "macos"))]
        return Err(sig::FAILED);
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            active.context = active.key.context(&self.algorithm, self.pss)?;
            active.message.zeroize();
            active.started = false;
            Ok(())
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    use sig::OK;

    linker.func_wrap(
        abi::MODULE,
        Import::SignatureOpen.name(),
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
                return Ok((sig::NO_PROVIDER, None));
            }
            let name = string(&mut caller, &name)?;
            let algorithm = Algorithm::open(&name, release).filter(|algorithm| {
                provider
                    .as_deref()
                    .is_none_or(|provider| algorithm.provider() == provider)
            });
            let Some(algorithm) = algorithm else {
                return Ok((sig::ALGORITHM, None));
            };
            let handle = ExternRef::new(
                &mut caller,
                Arc::new(Mutex::new(State {
                    algorithm,
                    active: None,
                    pss: None,
                })),
            )?;
            Ok((OK, Some(handle)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureInit.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         direction: i32,
         key: Option<Handle>,
         encoded: Option<GuestArray>| {
            let state = state::<State, _>(&caller, &handle)?;
            let key = if let Some(key) = key {
                #[cfg(any(windows, target_os = "macos"))]
                if direction == sig::SIGN
                    && let Ok(identity) =
                        object::<crate::runtime_cli::signing::Identity, _>(&caller, &key)
                {
                    let mut state = state.lock_unpoisoned();
                    if !matches!(
                        state.algorithm.family,
                        Family::Rsa | Family::RsaPss | Family::Ec
                    ) {
                        return Ok(sig::KEY);
                    }
                    if let Err(status) = state.initialize(Key::Identity(identity.clone())) {
                        return Ok(status);
                    }
                    return Ok(OK);
                }
                if direction == sig::SIGN {
                    #[cfg(any(windows, target_os = "macos"))]
                    if let Some(rsa) = keys::RsaPrivate::get(&caller, &key)? {
                        return Ok(state.lock_unpoisoned().initialize(Key::RsaPrivate(rsa.clone()))
                            .err().unwrap_or(OK));
                    }
                    Some(Key::Private(object::<PKey<Private>, _>(&caller, &key)?.clone()))
                } else {
                    #[cfg(any(windows, target_os = "macos"))]
                    let rsa = keys::RsaPublic::get(&caller, &key)?.map(keys::RsaPublic::verification);
                    #[cfg(not(any(windows, target_os = "macos")))]
                    let rsa = None;
                    match rsa {
                        Some(key) => Some(key),
                        None => Key::verification(object::<PKey<Public>, _>(&caller, &key)?),
                    }
                }
            } else if let Some(encoded) = encoded {
                let len = encoded.len(&caller)? as i32;
                with_bytes(&mut caller, &encoded, 0, len, |bytes| {
                    if direction == sig::SIGN {
                        #[cfg(any(windows, target_os = "macos"))]
                        if let Some(key) = keys::RsaPrivate::decode(bytes).ok()? {
                            return Some(Key::RsaPrivate(key));
                        }
                        PKey::private_key_from_pkcs8(bytes).ok().map(Key::Private)
                    } else {
                        #[cfg(any(windows, target_os = "macos"))]
                        if let Some(key) = keys::RsaPublic::decode(bytes) {
                            return Some(key.verification());
                        }
                        PKey::public_key_from_der(bytes).ok().as_ref().and_then(Key::verification)
                    }
                })?
            } else {
                None
            };
            let Some(key) = key else { return Ok(sig::KEY) };
            let result = state.lock_unpoisoned().initialize(key);
            Ok(result.err().unwrap_or(OK))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureParams.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         digest: GuestArray,
         mask: GuestArray,
         mgf_digest: GuestArray,
         salt: i32,
         trailer: i32| {
            let digest = string(&mut caller, &digest)?;
            let mask = string(&mut caller, &mask)?;
            let mgf_digest = string(&mut caller, &mgf_digest)?;
            let Some(parameters) = Pss::new(&digest, &mask, &mgf_digest, salt, trailer) else {
                return Ok(sig::PARAMETERS);
            };
            let state = state::<State, _>(&caller, &handle)?;
            let result = state.lock_unpoisoned().set_pss(parameters);
            Ok(result.err().unwrap_or(OK))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureLegacyJsse.name(),
        |caller: Caller<'_, T>, handle: Handle, release: i32| {
            #[cfg(not(any(windows, target_os = "macos")))]
            use openssl::nid::Nid;
            let state = state::<State, _>(&caller, &handle)?;
            let state = state.lock_unpoisoned();
            let algorithm = &state.algorithm;
            #[cfg(any(windows, target_os = "macos"))]
            let available = match (algorithm.family, algorithm.digest) {
                (Family::Rsa, Some("MD5" | "SHA1")) => release <= 11,
                (Family::Rsa | Family::RsaPss, _) => release == 11,
                _ => false,
            };
            #[cfg(not(any(windows, target_os = "macos")))]
            let available = match (algorithm.family, algorithm.digest.map(MdRef::type_)) {
                (Family::Rsa, Some(Nid::MD5 | Nid::SHA1)) => release <= 11,
                (
                    Family::Rsa,
                    Some(Nid::SHA3_224 | Nid::SHA3_256 | Nid::SHA3_384 | Nid::SHA3_512),
                ) => false,
                (Family::Rsa | Family::RsaPss, _) => release == 11,
                _ => false,
            };
            Ok(i32::from(available))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureNeedsDigest.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = state::<State, _>(&caller, &handle)?;
            let required = state.lock_unpoisoned().algorithm.digest.is_some();
            Ok(i32::from(required))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureProvider.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = state::<State, _>(&caller, &handle)?;
            let provider = state.lock_unpoisoned().algorithm.provider();
            Ok(match provider {
                "SunRsaSign" => 1,
                "SunEC" => 2,
                _ => 0,
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureUpdate.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         input: Option<GuestArray>,
         start: i32,
         count: i32| {
            let state = state::<State, _>(&caller, &handle)?;
            let mut state = state.lock_unpoisoned();
            let Some(input) = input else {
                return Ok(state.update(&[start as u8]).err().unwrap_or(OK));
            };
            with_bytes(&mut caller, &input, start, count, |bytes| {
                state.update(bytes).err().unwrap_or(OK)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SignatureFinish.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         direction: i32,
         array: Option<GuestArray>,
         start: i32,
         size: i32,
         template: GuestArray| {
            let state = state::<State, _>(&caller, &handle)?;
            let mut state = state.lock_unpoisoned();
            if direction == sig::VERIFY {
                let Some(array) = array else {
                    return Ok((sig::FAILED, 0, None));
                };
                let verified =
                    with_bytes(&mut caller, &array, start, size, |data| state.verify(data))?;
                return Ok(match verified {
                    Ok(valid) => (OK, i32::from(valid), None),
                    Err(status) => (status, 0, None),
                });
            }
            let capacity = array.as_ref().map_or(usize::MAX, |_| size as usize);
            let output = match state.sign(capacity) {
                Ok(output) => output,
                Err(status) => return Ok((status, 0, None)),
            };
            let len = output.len() as i32;
            if let Some(array) = array {
                GuestBytes::new(&caller, &array, start, len)?.copy_from(&mut caller, 0, &output)?;
                Ok((OK, len, None))
            } else {
                Ok((OK, len, Some(bytes_array(&mut caller, &template, &output)?)))
            }
        },
    )?;
    keys::link(linker)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::rsa::Rsa;

    fn operation(algorithm: &str, key: Key) -> State {
        let mut state = State {
            algorithm: Algorithm::open(algorithm, 25).unwrap(),
            active: None,
            pss: None,
        };
        state.initialize(key).unwrap();
        state
    }

    #[test]
    fn rejects_a_signature_for_a_different_message_and_resets_the_operation() {
        let private = PKey::from_rsa(Rsa::generate(1024).unwrap()).unwrap();
        let public = PKey::public_key_from_der(&private.public_key_to_der().unwrap()).unwrap();
        let mut sign = operation("SHA256withRSA", Key::Private(private));
        sign.update(b"original").unwrap();
        assert_eq!(sign.sign(1), Err(sig::FAILED));
        let bytes = sign.sign(128).unwrap();
        let mut verify = operation("SHA256withRSA", Key::verification(&public).unwrap());
        verify.update(b"other").unwrap();
        assert!(!verify.verify(&bytes).unwrap());
        drop(public);
        for _ in 0..2 {
            verify.update(b"original").unwrap();
            assert!(verify.verify(&bytes).unwrap());
        }
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn pss_never_substitutes_a_different_mask_digest() {
        let private = PKey::from_rsa(Rsa::generate(1024).unwrap()).unwrap();
        let mut sign = operation("RSASSA-PSS", Key::Private(private));
        let params = Pss::new("SHA-256", "MGF1", "SHA-384", 32, 1).unwrap();
        assert_eq!(sign.set_pss(params), Err(sig::PARAMETERS));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn pss_applies_independent_message_and_mask_digests() {
        let private = PKey::from_rsa(Rsa::generate(1024).unwrap()).unwrap();
        let public = PKey::public_key_from_der(&private.public_key_to_der().unwrap()).unwrap();
        let params = Pss::new("SHA-256", "MGF1", "SHA-384", 32, 1).unwrap();
        let mut sign = operation("RSASSA-PSS", Key::Private(private));
        assert_eq!(sign.update(b"test"), Err(sig::FAILED));
        sign.set_pss(params).unwrap();
        sign.update(b"test").unwrap();
        assert_eq!(sign.set_pss(params), Err(sig::STATE));
        let bytes = sign.sign(128).unwrap();
        let mut verify = operation("RSASSA-PSS", Key::Public(public));
        verify.set_pss(params).unwrap();
        verify.update(b"test").unwrap();
        assert!(verify.verify(&bytes).unwrap());
    }
}

pub(in crate::runtime_cli::archive) fn sign_xml(
    name: &str,
    encoded: &[u8],
    data: &[u8],
) -> Option<Vec<u8>> {
    #[cfg(any(windows, target_os = "macos"))]
    return unjw_crypto::java_keys::sign(name, encoded, data);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let algorithm = Algorithm::open(name, 25)?;
        let key = PKey::private_key_from_pkcs8(encoded).ok()?;
        let mut state = State {
            algorithm,
            active: None,
            pss: None,
        };
        state.initialize(Key::Private(key)).ok()?;
        state.update(data).ok()?;
        state.sign(usize::MAX).ok()
    }
}

pub(in crate::runtime_cli::archive) fn verify_xml(
    name: &str,
    encoded: &[u8],
    data: &[u8],
    signature: &[u8],
) -> Option<bool> {
    #[cfg(any(windows, target_os = "macos"))]
    return unjw_crypto::java_keys::verify(name, encoded, data, signature);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let algorithm = Algorithm::open(name, 25)?;
        let key = PKey::public_key_from_der(encoded).ok()?;
        let mut state = State {
            algorithm,
            active: None,
            pss: None,
        };
        state.initialize(Key::Public(key)).ok()?;
        state.update(data).ok()?;
        state.verify(signature).ok()
    }
}
