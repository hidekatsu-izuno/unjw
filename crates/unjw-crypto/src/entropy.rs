//! Host entropy for the runtime. Do not substitute a deterministic seed
//! or a different provider when the selected system generator fails.
use std::io;

#[cfg(windows)]
pub fn rand_bytes(out: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{
        BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
    };
    fill_cng(out, |bytes| {
        // SAFETY: The system-preferred flag requires a null handle. Each
        // nonempty chunk is exclusively borrowed and fits the ULONG length.
        // BCryptGenRandom writes synchronously and retains no pointer.
        unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        }
    })
}

// Keep the provider boundary testable even on non-Windows hosts.
#[cfg(any(windows, test))]
fn fill_cng(out: &mut [u8], mut generate: impl FnMut(&mut [u8]) -> i32) -> io::Result<()> {
    for bytes in out.chunks_mut(u32::MAX as usize) {
        let status = generate(bytes);
        if status != 0 {
            return Err(io::Error::other(format!(
                "BCryptGenRandom failed (NTSTATUS {status:#010x})"
            )));
        }
    }
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn rand_bytes(out: &mut [u8]) -> io::Result<()> {
    fill_openssl(out, openssl::rand::rand_bytes)
}

#[cfg(target_os = "macos")]
pub fn rand_bytes(out: &mut [u8]) -> io::Result<()> {
    unsafe extern "C" {
        fn CCRandomGenerateBytes(bytes: *mut u8, count: usize) -> i32;
    }
    if out.is_empty() {
        return Ok(());
    }
    // SAFETY: out is exclusively writable for the entire synchronous call.
    let result = unsafe { CCRandomGenerateBytes(out.as_mut_ptr(), out.len()) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "CCRandomGenerateBytes failed ({result})"
        )))
    }
}

// Preserve OpenSSL's private DRBG on platforms using that provider.
// CNG and CommonCrypto use their system generator for both purposes.
#[cfg(any(windows, target_os = "macos"))]
pub use rand_bytes as private_bytes;

#[cfg(not(any(windows, target_os = "macos")))]
pub fn private_bytes(out: &mut [u8]) -> io::Result<()> {
    fill_openssl(out, openssl::rand::rand_priv_bytes)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn fill_openssl(
    out: &mut [u8],
    fill: fn(&mut [u8]) -> Result<(), openssl::error::ErrorStack>,
) -> io::Result<()> {
    // Both OpenSSL entry points accept a signed int length.
    for bytes in out.chunks_mut(i32::MAX as usize) {
        fill(bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{private_bytes, rand_bytes};

    #[test]
    fn cng_failure_preserves_status_and_stops() {
        super::fill_cng(&mut [], |_| panic!("empty buffer")).unwrap();
        let mut calls = 0;
        let failure = super::fill_cng(&mut [0; 32], |_| {
            calls += 1;
            0xc000000d_u32 as i32
        })
        .unwrap_err();
        assert_eq!(calls, 1);
        assert!(failure.to_string().contains("0xc000000d"));
    }

    #[test]
    fn accepts_empty_and_unaligned_output() {
        for fill in [rand_bytes, private_bytes] {
            fill(&mut []).unwrap();
            let mut block = [0x5a; 67];
            fill(&mut block[1..66]).unwrap();
            assert_eq!(block[0], 0x5a);
            assert_eq!(block[66], 0x5a);
        }
    }
}
