//! Java MessageDigest and XML digest operations share one RustCrypto
//! implementation on every target. Only the keyed MAC uses a platform API.
use super::{Mac, hash_name, jca};
use sha2::Digest as _;

macro_rules! hashes {
    ($($name:literal => $variant:ident($ty:ty)),+ $(,)?) => {
        #[derive(Clone)]
        enum Hash { $($variant($ty)),+ }

        impl Hash {
            fn open(name: &str) -> Option<(i32, Self)> {
                Some(match name {
                    $($name => (<$ty>::output_size() as i32, Self::$variant(<$ty>::new())),)+
                    _ => return None,
                })
            }

            fn update(&mut self, input: &[u8]) {
                match self { $(Self::$variant(h) => h.update(input)),+ }
            }

            fn finish(&mut self) -> Vec<u8> {
                match self { $(Self::$variant(h) => h.finalize_reset().to_vec()),+ }
            }

            fn reset(&mut self) {
                match self { $(Self::$variant(h) => h.reset()),+ }
            }
        }
    };
}

hashes! {
    "MD2" => Md2(md2::Md2),
    "MD5" => Md5(md5::Md5),
    "SHA1" => Sha1(sha1::Sha1),
    "SHA224" => Sha224(sha2::Sha224),
    "SHA256" => Sha256(sha2::Sha256),
    "SHA384" => Sha384(sha2::Sha384),
    "SHA512" => Sha512(sha2::Sha512),
    "SHA512-224" => Sha512_224(sha2::Sha512_224),
    "SHA512-256" => Sha512_256(sha2::Sha512_256),
    "SHA3-224" => Sha3_224(sha3::Sha3_224),
    "SHA3-256" => Sha3_256(sha3::Sha3_256),
    "SHA3-384" => Sha3_384(sha3::Sha3_384),
    "SHA3-512" => Sha3_512(sha3::Sha3_512),
    "RIPEMD160" => Ripemd160(ripemd::Ripemd160),
}

pub struct Digest(State);
enum State {
    Hash(Hash),
    Mac(Mac),
}

impl Digest {
    pub fn open(
        family: i32,
        algorithm: &str,
        xml_hash_name: fn(&str) -> Option<&'static str>,
    ) -> Option<(i32, Self)> {
        let name = match family {
            jca::HASH => hash_name(&algorithm.to_ascii_uppercase())?,
            jca::HMAC => {
                let name = hash_name(algorithm.to_ascii_uppercase().strip_prefix("HMAC")?)?;
                let (len, mac) = Mac::open(name)?;
                return Some((len, Self(State::Mac(mac))));
            }
            jca::XML_DIGEST => xml_hash_name(algorithm)?,
            _ => return None,
        };
        let (len, hash) = Hash::open(name)?;
        Some((len, Self(State::Hash(hash))))
    }

    pub fn try_clone_hash(&self) -> Option<Self> {
        match &self.0 {
            State::Hash(h) => Some(Self(State::Hash(h.clone()))),
            State::Mac(_) => None,
        }
    }

    pub fn init(&mut self, key: &[u8]) -> i32 {
        let State::Mac(mac) = &mut self.0 else {
            return jca::FAILED;
        };
        // HMAC pads both the empty key and a single zero byte identically.
        mac.init(if key.is_empty() { &[0] } else { key })
    }

    pub fn update(&mut self, input: &[u8]) -> i32 {
        match &mut self.0 {
            State::Hash(h) => {
                h.update(input);
                jca::OK
            }
            State::Mac(m) => m.update(input),
        }
    }

    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        match &mut self.0 {
            State::Hash(h) => (jca::OK, Some(h.finish())),
            State::Mac(m) => m.finish(),
        }
    }

    pub fn reset(&mut self) -> i32 {
        match &mut self.0 {
            State::Hash(h) => {
                h.reset();
                jca::OK
            }
            State::Mac(m) => m.reset(),
        }
    }
}
