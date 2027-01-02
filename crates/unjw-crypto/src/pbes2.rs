//! RFC 8018 PBES2 for PKCS#8 and PKCS#12, using OS PBKDF2 and AES-CBC.
//! The containing keystore is responsible for checking the integrity MAC.
use crate::{aes::Blocks, der::der, entropy, only, pbkdf2::Prf, read_element as field};
use zeroize::Zeroizing;

const PBES2: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x05\x0d";
const PBKDF2: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x05\x0c";
const HMAC: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x02";
const AES: &[u8] = b"\x60\x86\x48\x01\x65\x03\x04\x01";

pub(crate) fn number(data: &mut &[u8]) -> Option<u32> {
    let bytes = field(data, 2)?;
    if *bytes.first()? >= 128 || (bytes.len() > 1 && bytes[0] == 0 && bytes[1] < 128) {
        return None;
    }
    bytes
        .iter()
        .try_fold(0u32, |n, &b| n.checked_mul(256)?.checked_add(b.into()))
}

struct Params<'a> {
    salt: &'a [u8],
    rounds: u32,
    hash: &'static str,
    width: usize,
    iv: [u8; 16],
}

impl<'a> Params<'a> {
    fn parse(mut alg: &'a [u8]) -> Option<Self> {
        if field(&mut alg, 6)? != PBES2 {
            return None;
        }
        let mut params = only(alg, 0x30)?;
        let mut kdf = field(&mut params, 0x30)?;
        let mut cipher = only(params, 0x30)?;
        let width = match field(&mut cipher, 6)?.strip_prefix(AES)? {
            [2] => 16,
            [22] => 24,
            [42] => 32,
            _ => return None,
        };
        let iv = only(cipher, 4)?.try_into().ok()?;
        if field(&mut kdf, 6)? != PBKDF2 {
            return None;
        }
        let mut args = only(kdf, 0x30)?;
        let salt = field(&mut args, 4)?;
        let rounds = number(&mut args)?;
        // Same iteration ceiling as OpenJDK PKCS12KeyStore.
        if salt.is_empty() || !(1..=5_000_000).contains(&rounds) {
            return None;
        }
        if args.first() == Some(&2) && number(&mut args)? as usize != width {
            return None;
        }
        let hash = if args.is_empty() {
            "SHA1"
        } else {
            let mut prf = only(args, 0x30)?;
            let oid = field(&mut prf, 6)?;
            if !prf.is_empty() && prf != [5, 0] {
                return None;
            }
            match oid.strip_prefix(HMAC)? {
                [7] => "SHA1",
                [8] => "SHA224",
                [9] => "SHA256",
                [10] => "SHA384",
                [11] => "SHA512",
                [12] => "SHA512/224",
                [13] => "SHA512/256",
                _ => return None,
            }
        };
        Some(Self {
            salt,
            rounds,
            hash,
            width,
            iv,
        })
    }

    fn apply(&self, pass: &[u8], input: &[u8], encrypt: bool) -> Option<Zeroizing<Vec<u8>>> {
        if !encrypt && (input.is_empty() || input.len() % 16 != 0) {
            return None;
        }
        let mut key = Zeroizing::new(vec![0; self.width]);
        Prf::open(self.hash)?.derive(pass, self.salt, self.rounds, &mut key)?;
        Blocks::new(Some(self.iv), encrypt, true)
            .transfer(&key, input, true, input.len().checked_add(16)?, false)
            .ok()
    }
}

pub fn decrypt(input: &[u8], pass: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let mut info = only(input, 0x30)?;
    let alg = field(&mut info, 0x30)?;
    Params::parse(alg)?.apply(pass, only(info, 4)?, false)
}

fn sequence(fields: &[Vec<u8>]) -> Vec<u8> {
    der(0x30, &fields.concat())
}

pub fn encrypt(input: &[u8], pass: &[u8]) -> Option<Vec<u8>> {
    let mut salt = [0; 20];
    let mut iv = [0; 16];
    entropy::rand_bytes(&mut salt).ok()?;
    entropy::rand_bytes(&mut iv).ok()?;
    const ROUNDS: u16 = 10_000;
    let params = Params {
        salt: &salt,
        rounds: ROUNDS.into(),
        hash: "SHA256",
        width: 32,
        iv,
    };
    let encrypted = params.apply(pass, input, true)?;
    let prf = sequence(&[der(6, &[HMAC, &[9]].concat()), der(5, &[])]);
    let args = sequence(&[
        der(4, &salt),
        der(2, &ROUNDS.to_be_bytes()),
        der(2, &[32]),
        prf,
    ]);
    let kdf = sequence(&[der(6, PBKDF2), args]);
    let cipher = sequence(&[der(6, &[AES, &[42]].concat()), der(4, &iv)]);
    let alg = sequence(&[der(6, PBES2), sequence(&[kdf, cipher])]);
    Some(sequence(&[alg, der(4, &encrypted)]))
}

#[test]
fn pbes2_roundtrip() {
    for n in [0, 1, 15, 16, 17, 255, 1024] {
        let msg = vec![0x42; n];
        let password = b"pass\x00word";
        let blob = encrypt(&msg, password).unwrap();
        assert_eq!(&*decrypt(&blob, password).unwrap(), &msg);
        assert_ne!(blob, encrypt(&msg, password).unwrap());
        assert!(decrypt(&blob[..blob.len() - 1], password).is_none());
        let mut malformed = blob.clone();
        let at = malformed
            .windows(4)
            .position(|w| w == [2, 2, 0x27, 0x10])
            .unwrap();
        malformed[at + 2] = 0xff;
        assert!(decrypt(&malformed, password).is_none());
    }
}
