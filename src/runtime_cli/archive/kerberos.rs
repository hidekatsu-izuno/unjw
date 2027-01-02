//! Kerberos name normalization and RFC 3962 AES string-to-key. Credentials
//! and default realm settings are never taken from the host environment.
mod keytab;
use super::http::{GuestArray, char_array, string, units};
use crate::runtime_cli::http_io::bytes_array;
use unjw::wasm::archive_runtime::{self as abi, Import};
pub(super) use keytab::KeyTabConfig;
#[cfg(not(any(windows, target_os = "macos")))]
use openssl::symm::{Cipher, Crypter, Mode};
use wasmtime::{Caller, Linker, Result};
use zeroize::Zeroizing;

fn principal(s: &str, kind: i32) -> Option<(&str, String)> {
    if !matches!(kind, 0..=5 | 10) {
        return None;
    }
    let mut escape = false;
    let split = s.char_indices().find_map(|(i, ch)| {
        if escape {
            escape = false;
            return None;
        }
        if ch == '\\' {
            escape = true
        }
        (ch == '@').then_some(i)
    })?;
    let (left, right) = s.split_at(split);
    let realm = &right[1..];
    if realm.is_empty() || realm.contains(['/', '\0']) || left.split('/').any(str::is_empty) {
        return None;
    }
    let mut parts = left.split('/').map(str::to_owned).collect::<Vec<_>>();
    if kind == 3 && parts.len() >= 2 {
        parts[1] = parts[1].trim_end_matches('.').to_lowercase();
    }
    Some((realm, parts.join("/")))
}
fn text(op: i32, s: &str, arg: i32) -> Option<String> {
    Some(match op {
        0 => {
            let (realm, name) = principal(s, arg)?;
            format!("{name}@{realm}")
        }
        1 => principal(s, arg)?.0.to_owned(),
        2 | 3 => {
            let x = s.strip_prefix('"')?;
            let (a, x) = x.split_once('"')?;
            if !x.starts_with(char::is_whitespace) {
                return None;
            }
            let b = x.trim_start().strip_prefix('"')?.strip_suffix('"')?;
            if a.is_empty() || b.is_empty() || b.contains('"') {
                return None;
            }
            if op == 2 { a.into() } else { b.into() }
        }
        4 => {
            let mut mask = 0;
            if s != "-" {
                for token in s.split(',') {
                    mask |= match token.trim().to_ascii_lowercase().as_str() {
                        "initiate" => 1,
                        "accept" => 2,
                        _ => return None,
                    }
                }
            }
            ["", "initiate", "accept", "initiate,accept"][mask].into()
        }
        5 => match arg {
            0 => "none",
            1 => "des-cbc-crc",
            3 => "des-cbc-md5",
            16 => "des3-cbc-sha1-kd",
            17 => "aes128-cts-hmac-sha1-96",
            18 => "aes256-cts-hmac-sha1-96",
            19 => "aes128-cts-hmac-sha256-128",
            20 => "aes256-cts-hmac-sha384-192",
            23 => "rc4-hmac",
            ..0 => "private",
            _ => "unknown",
        }
        .into(),
        6 => match s.to_ascii_lowercase().as_str() {
            "aes128" | "aes128-cts-hmac-sha1-96" => "17",
            "aes256" | "aes256-cts-hmac-sha1-96" => "18",
            "none" => "0",
            _ => return None,
        }
        .into(),
        _ => return None,
    })
}
fn derive(user: &str, password: &str, etype: i32) -> Option<Zeroizing<Vec<u8>>> {
    if etype == 0 {
        return Some(Zeroizing::new(vec![]));
    }
    let key_len = match etype {
        17 => 16,
        18 => 32,
        _ => return None,
    };
    let (realm, name) = principal(user, 1)?;
    let salt = format!("{realm}{}", name.replace('/', ""));
    let mut key = Zeroizing::new(vec![0; key_len]);
    unjw_crypto::pbkdf2::Prf::open("SHA1")?
        .derive(password.as_bytes(), salt.as_bytes(), 4096, &mut key)?;
    let mut block = Zeroizing::new([
        0x6b, 0x65, 0x72, 0x62, 0x65, 0x72, 0x6f, 0x73, 0x7b, 0x9b, 0x5b, 0x2b, 0x93, 0x13, 0x2b,
        0x93,
    ]); // n-fold("kerberos",128)
    let mut result = Zeroizing::new(vec![0; key_len]);
    #[cfg(any(windows, target_os = "macos"))]
    let mut aes = unjw_crypto::aes::Blocks::new(None, true, false);
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut aes = {
        let cipher = if key_len == 16 { Cipher::aes_128_ecb() } else { Cipher::aes_256_ecb() };
        let mut ctx = Crypter::new(cipher, Mode::Encrypt, &key, None).ok()?;
        ctx.pad(false);
        ctx
    };
    for chunk in result.chunks_mut(16) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let next = aes.transfer(&key, &block[..], true, 16, false).ok()?;
            block.copy_from_slice(&next);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let mut buf = Zeroizing::new([0u8; 32]);
            if aes.update(&block[..], &mut buf[..]).ok()? != 16 {
                return None;
            }
            block.copy_from_slice(&buf[..16]);
        }
        chunk.copy_from_slice(&block[..]);
    }
    Some(result)
}
pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    keytab::link(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::KerberosText.name(),
        |mut caller: Caller<'_, T>, op: i32, data: GuestArray, template: GuestArray, arg: i32| {
            let s = string(&mut caller, &data)?;
            text(op, &s, arg)
                .map(|v| char_array(&mut caller, &template, v.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KerberosDerive.name(),
        |mut caller: Caller<'_, T>,
         user: GuestArray,
         secret: GuestArray,
         etype: i32,
         template: GuestArray| {
            let user = string(&mut caller, &user)?;
            let units = Zeroizing::new(units(&mut caller, &secret)?);
            let password = Zeroizing::new(String::from_utf16_lossy(&units));
            derive(&user, &password, etype)
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()
        },
    )?;
    Ok(())
}
