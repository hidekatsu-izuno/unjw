//! CNG finite-field key agreement for Java DH keys.
use crate::cng::{self, Key};
use std::ptr::null_mut;
use windows_sys::Win32::Security::Cryptography::*;
use zeroize::Zeroizing;

fn append(blob: &mut Vec<u8>, integer: &[u8], width: usize) -> Option<()> {
    let start = integer.iter().position(|&b| b != 0)?;
    let value = &integer[start..];
    blob.resize(blob.len() + width.checked_sub(value.len())?, 0);
    blob.extend_from_slice(value);
    Some(())
}

fn import(p: &[u8], g: &[u8], y: &[u8], x: Option<&[u8]>) -> Option<Key> {
    let (kind, magic) = if x.is_some() {
        (BCRYPT_DH_PRIVATE_BLOB, BCRYPT_DH_PRIVATE_MAGIC)
    } else {
        (BCRYPT_DH_PUBLIC_BLOB, BCRYPT_DH_PUBLIC_MAGIC)
    };
    let n = p.len();
    if !(64..=512).contains(&n) || n % 8 != 0 {
        return None;
    }
    let mut blob = Zeroizing::new(Vec::with_capacity(8 + 4 * n));
    blob.extend(magic.to_le_bytes());
    blob.extend((n as u32).to_le_bytes());
    for value in [p, g, y].into_iter().chain(x) {
        append(&mut blob, value, n)?;
    }
    let mut key = null_mut();
    // SAFETY: Fixed-width big-endian fields follow the checked CNG header.
    // The provider validates the input and retains no pointers to the blob.
    let status = unsafe {
        BCryptImportKeyPair(
            BCRYPT_DH_ALG_HANDLE,
            null_mut(),
            kind,
            &mut key,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        )
    };
    (status >= 0).then(|| Key(key))
}

pub fn agree(p: &[u8], g: &[u8], y: &[u8], x: &[u8], peer: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let private = import(p, g, y, Some(x))?;
    let public = import(p, g, peer, None)?;
    cng::agree(private, public, p.len())
}

/// CNG owns the choice of private exponent. Only use this when the caller
/// did not supply an exponent length or a custom SecureRandom.
pub fn generate(p: &[u8], g: &[u8]) -> Option<(Vec<u8>, Zeroizing<Vec<u8>>)> {
    let n = p.len();
    if !(64..=512).contains(&n) || n % 8 != 0 {
        return None;
    }
    let size = (12 + 2 * n) as u32;
    let mut params = Vec::with_capacity(size as usize);
    params.extend(size.to_le_bytes());
    params.extend(BCRYPT_DH_PARAMETERS_MAGIC.to_le_bytes());
    params.extend((n as u32).to_le_bytes());
    append(&mut params, p, n)?;
    append(&mut params, g, n)?;
    let mut raw = null_mut();
    // SAFETY: Supported pseudo-handle and checked key width. The guard
    // takes ownership immediately after successful generation.
    if unsafe { BCryptGenerateKeyPair(BCRYPT_DH_ALG_HANDLE, &mut raw, (n * 8) as u32, 0) } < 0 {
        return None;
    }
    let key = Key(raw);
    let mut blob = Zeroizing::new(vec![0; 8 + 4 * n]);
    let mut written = 0;
    // SAFETY: The parameters contain the exact two fields following the
    // header. The export buffer holds the header and all four components.
    unsafe {
        if BCryptSetProperty(key.0, BCRYPT_DH_PARAMETERS, params.as_ptr(), size, 0) < 0
            || BCryptFinalizeKeyPair(key.0, 0) < 0
            || BCryptExportKey(
                key.0,
                null_mut(),
                BCRYPT_DH_PRIVATE_BLOB,
                blob.as_mut_ptr(),
                blob.len() as u32,
                &mut written,
                0,
            ) < 0
        {
            return None;
        }
    }
    if written as usize != blob.len()
        || blob[..4] != BCRYPT_DH_PRIVATE_MAGIC.to_le_bytes()
        || blob[4..8] != (n as u32).to_le_bytes()
        || blob[8..8 + 2 * n] != params[12..]
    {
        return None;
    }
    let (y, x) = blob[8 + 2 * n..].split_at(n);
    Some((y.to_vec(), Zeroizing::new(x.to_vec())))
}
