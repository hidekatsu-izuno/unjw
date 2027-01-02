use super::{Pair, Scheme};
use crate::der::{append, canonical_field, der};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::STATUS_INVALID_SIGNATURE, Security::Cryptography::*};
use zeroize::Zeroizing;

struct Key(BCRYPT_KEY_HANDLE);
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: only generated or imported owned key handles are wrapped.
        unsafe {
            BCryptDestroyKey(self.0);
        }
    }
}
fn integer(out: &mut Vec<u8>, value: &[u8]) -> Option<()> {
    let value = &value[value.iter().position(|&v| v != 0)?..];
    if value[0] & 128 == 0 {
        append(2, value, out)
    } else {
        let mut positive = Zeroizing::new(Vec::with_capacity(value.len() + 1));
        positive.push(0);
        positive.extend_from_slice(value);
        append(2, &positive, out)
    }
    Some(())
}
fn word(bytes: &[u8], n: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(n..n + 4)?.try_into().ok()?) as usize)
}
fn decode(blob: &[u8]) -> Option<Pair> {
    if word(blob, 0)? != BCRYPT_RSAFULLPRIVATE_MAGIC as usize {
        return None;
    }
    let (e, n, p, q) = (
        word(blob, 8)?,
        word(blob, 12)?,
        word(blob, 16)?,
        word(blob, 20)?,
    );
    let mut data = blob.get(24..)?;
    let mut fields = [&[][..]; 8];
    for (field, size) in fields.iter_mut().zip([e, n, p, q, p, q, p, n]) {
        (*field, data) = data.split_at_checked(size)?;
    }
    if !data.is_empty() {
        return None;
    }
    let mut body = Zeroizing::new(Vec::with_capacity(blob.len() + 80));
    integer(&mut body, fields[1])?;
    integer(&mut body, fields[0])?;
    let public = der(0x30, &body);
    body.splice(0..0, [2, 1, 0]);
    for idx in [7, 2, 3, 4, 5, 6] {
        integer(&mut body, fields[idx])?;
    }
    Some(Pair {
        private: Zeroizing::new(der(0x30, &body)),
        public,
    })
}
fn positive<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let bytes = canonical_field(rest, 2)?;
    match bytes {
        [0, first, ..] if first & 128 != 0 => Some(&bytes[1..]),
        [first, ..] if (1..=127).contains(first) => Some(bytes),
        _ => None,
    }
}
fn import(mut bytes: &[u8], private: bool) -> Option<(Key, usize)> {
    let mut seq = canonical_field(&mut bytes, 0x30)?;
    if !bytes.is_empty() || private && canonical_field(&mut seq, 2)? != [0] {
        return None;
    }
    let n = positive(&mut seq)?;
    let e = positive(&mut seq)?;
    if !(64..=2048).contains(&n.len()) || n[0] & 128 == 0 || e.len() > 8 {
        return None;
    }
    let mut blob = Zeroizing::new(Vec::with_capacity(24 + e.len() + 5 * n.len()));
    let (magic, kind) = if private {
        (BCRYPT_RSAFULLPRIVATE_MAGIC, BCRYPT_RSAFULLPRIVATE_BLOB)
    } else {
        (BCRYPT_RSAPUBLIC_MAGIC, BCRYPT_RSAPUBLIC_BLOB)
    };
    let half = if private { n.len() / 2 } else { 0 };
    for word in [
        magic,
        (8 * n.len()) as u32,
        e.len() as u32,
        n.len() as u32,
        half as u32,
        half as u32,
    ] {
        blob.extend(word.to_le_bytes())
    }
    blob.extend_from_slice(e);
    blob.extend_from_slice(n);
    if private {
        let d = positive(&mut seq)?;
        for field in [
            positive(&mut seq)?,
            positive(&mut seq)?,
            positive(&mut seq)?,
            positive(&mut seq)?,
            positive(&mut seq)?,
            d,
        ]
        .into_iter()
        .zip([half, half, half, half, half, n.len()])
        {
            let (value, len) = field;
            let end = blob.len() + len.checked_sub(value.len())?;
            blob.resize(end, 0);
            blob.extend_from_slice(value);
        }
    }
    if !seq.is_empty() {
        return None;
    }
    let mut handle = null_mut();
    // SAFETY: full bounded key blob with matching type. No validation bypass.
    let status = unsafe {
        BCryptImportKeyPair(
            BCRYPT_RSA_ALG_HANDLE,
            null_mut(),
            kind,
            &mut handle,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        )
    };
    if status < 0 {
        return None;
    }
    Some((Key(handle), n.len()))
}
pub(super) fn generate(bits: u32) -> Option<Pair> {
    let mut handle = null_mut();
    // SAFETY: provider pseudo-handle and writable result slot, no persisted key.
    if unsafe { BCryptGenerateKeyPair(BCRYPT_RSA_ALG_HANDLE, &mut handle, bits, 0) } < 0 {
        return None;
    }
    let key = Key(handle);
    let mut blob = Zeroizing::new(vec![0; bits as usize + 128]);
    let mut used = 0;
    // SAFETY: owned key is finalized before export into a bounded writable slice.
    unsafe {
        if BCryptFinalizeKeyPair(key.0, 0) < 0
            || BCryptExportKey(
                key.0,
                null_mut(),
                BCRYPT_RSAFULLPRIVATE_BLOB,
                blob.as_mut_ptr(),
                blob.len() as u32,
                &mut used,
                0,
            ) < 0
        {
            return None;
        }
    }
    decode(blob.get(..used as usize)?)
}
fn with_padding<T>(scheme: Scheme, call: impl FnOnce(*const std::ffi::c_void, u32) -> T) -> T {
    let name: Vec<u16> = scheme.hash.encode_utf16().chain([0]).collect();
    if let Some(salt) = scheme.salt {
        let padding = BCRYPT_PSS_PADDING_INFO {
            pszAlgId: name.as_ptr(),
            cbSalt: salt,
        };
        call(std::ptr::from_ref(&padding).cast(), BCRYPT_PAD_PSS)
    } else {
        let padding = BCRYPT_PKCS1_PADDING_INFO {
            pszAlgId: name.as_ptr(),
        };
        call(std::ptr::from_ref(&padding).cast(), BCRYPT_PAD_PKCS1)
    }
}
pub(super) fn sign(s: Scheme, private: &[u8], digest: &[u8]) -> Option<Vec<u8>> {
    let (key, width) = import(private, true)?;
    let mut out = vec![0; width];
    let mut used = 0;
    // SAFETY: padding and algorithm name remain live throughout the synchronous
    // call, digest size was checked and output covers the modulus width.
    let status = with_padding(s, |padding, flags| unsafe {
        BCryptSignHash(
            key.0,
            padding,
            digest.as_ptr(),
            digest.len() as u32,
            out.as_mut_ptr(),
            width as u32,
            &mut used,
            flags,
        )
    });
    (status >= 0 && used as usize == width).then_some(out)
}
pub(super) fn verify(s: Scheme, public: &[u8], digest: &[u8], sig: &[u8]) -> Option<bool> {
    let (key, width) = import(public, false)?;
    if sig.len() != width {
        return Some(false);
    }
    // SAFETY: the padding type matches flags; both counted inputs are live.
    let status = with_padding(s, |padding, flags| unsafe {
        BCryptVerifySignature(
            key.0,
            padding,
            digest.as_ptr(),
            digest.len() as u32,
            sig.as_ptr(),
            sig.len() as u32,
            flags,
        )
    });
    match status {
        0 => Some(true),
        STATUS_INVALID_SIGNATURE => Some(false),
        _ => None,
    }
}
