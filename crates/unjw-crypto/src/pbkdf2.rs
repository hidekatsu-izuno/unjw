//! PBKDF2 with the platform HMAC provider. Java passes UTF-8 password bytes.
#[cfg(windows)]
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_ALG_HANDLE_HMAC_FLAG, BCryptDeriveKeyPBKDF2,
};

pub struct Prf(
    #[cfg(windows)] crate::cng::Algorithm,
    #[cfg(target_os = "macos")] u32,
    #[cfg(not(any(windows, target_os = "macos")))] openssl::hash::MessageDigest,
);
impl Prf {
    pub fn open(name: &str) -> Option<Self> {
        let name = crate::hash_name(name)?;
        if !matches!(
            name,
            "SHA1" | "SHA224" | "SHA256" | "SHA384" | "SHA512" | "SHA512-224" | "SHA512-256"
        ) {
            return None;
        }
        #[cfg(windows)]
        let alg = crate::cng::Algorithm::open(name, BCRYPT_ALG_HANDLE_HMAC_FLAG)?;
        #[cfg(target_os = "macos")]
        let alg = match name {
            "SHA1" => 1,
            "SHA224" => 2,
            "SHA256" => 3,
            "SHA384" => 4,
            "SHA512" => 5,
            _ => return None,
        };
        #[cfg(not(any(windows, target_os = "macos")))]
        let alg = openssl::hash::MessageDigest::from_name(name)?;
        Some(Self(alg))
    }

    pub fn derive(&self, password: &[u8], salt: &[u8], rounds: u32, out: &mut [u8]) -> Option<()> {
        if rounds == 0
            || out.is_empty()
            || [password.len(), salt.len(), out.len(), rounds as usize]
                .iter()
                .any(|&n| n > i32::MAX as usize)
        {
            return None;
        }
        #[cfg(windows)]
        {
            // SAFETY: live HMAC handle and disjoint buffers; sizes checked above.
            let status = unsafe {
                BCryptDeriveKeyPBKDF2(
                    self.0.0,
                    password.as_ptr(),
                    password.len() as u32,
                    salt.as_ptr(),
                    salt.len() as u32,
                    u64::from(rounds),
                    out.as_mut_ptr(),
                    out.len() as u32,
                    0,
                )
            };
            (status >= 0).then_some(())
        }
        #[cfg(target_os = "macos")]
        {
            unsafe extern "C" {
                fn CCKeyDerivationPBKDF(
                    algorithm: u32,
                    password: *const u8,
                    password_len: usize,
                    salt: *const u8,
                    salt_len: usize,
                    prf: u32,
                    rounds: u32,
                    out: *mut u8,
                    len: usize,
                ) -> i32;
            }
            // SAFETY: kCCPBKDF2 = 2. CommonCrypto uses explicit lengths for
            // both inputs, even when a Java password contains embedded NULs.
            let status = unsafe {
                CCKeyDerivationPBKDF(
                    2,
                    password.as_ptr(),
                    password.len(),
                    salt.as_ptr(),
                    salt.len(),
                    self.0,
                    rounds,
                    out.as_mut_ptr(),
                    out.len(),
                )
            };
            (status == 0).then_some(())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        openssl::pkcs5::pbkdf2_hmac(password, salt, rounds as usize, self.0, out).ok()
    }
}
