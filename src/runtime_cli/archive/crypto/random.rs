//! Host entropy and the seeded Java SHA1PRNG sequence.

use crate::runtime_cli::MutexExt;
use unjw::wasm::archive_runtime::{Import, MODULE, crypto::cipher as jce};
use crate::runtime_cli::entropy::rand_bytes;
use unjw_crypto::sha1;
use wasmtime::{Caller, ExternRef, Linker, Result};
use zeroize::{Zeroize, Zeroizing};

use crate::runtime_cli::{archive::http::GuestArray, http_io::GuestBytes};

const BLOCK: usize = 20;
use crate::runtime_cli::archive::Handle;

struct Sha1Prng {
    state: Option<Zeroizing<[u8; BLOCK]>>,
    remainder: Zeroizing<[u8; BLOCK]>,
    consumed: usize,
    preserve_remainder: bool,
}

impl Sha1Prng {
    fn new(preserve_remainder: bool) -> Self {
        Self {
            state: None,
            remainder: Zeroizing::new([0; BLOCK]),
            consumed: BLOCK,
            preserve_remainder,
        }
    }

    fn seed(&mut self, seed: &[u8]) -> std::io::Result<()> {
        let previous = self.state.as_ref().map_or(&[][..], |bytes| bytes.as_slice());
        self.state = Some(Zeroizing::new(sha1(&[previous, seed])?));
        if !self.preserve_remainder {
            self.remainder.zeroize();
            self.consumed = BLOCK;
        }
        Ok(())
    }

    fn fill(&mut self, mut output: &mut [u8]) -> std::io::Result<()> {
        if self.state.is_none() {
            let mut seed = Zeroizing::new([0; BLOCK]);
            rand_bytes(seed.as_mut_slice())?;
            self.seed(seed.as_slice())?;
        }
        let state = self.state.as_mut().ok_or_else(|| std::io::Error::other("SHA1PRNG state"))?;
        while !output.is_empty() {
            if self.consumed == BLOCK {
                self.remainder = Zeroizing::new(sha1(&[state.as_slice()])?);
                update_state(state, &self.remainder);
                self.consumed = 0;
            }
            let count = output.len().min(BLOCK - self.consumed);
            let bytes = &mut self.remainder[self.consumed..self.consumed + count];
            output[..count].copy_from_slice(bytes);
            bytes.zeroize();
            self.consumed += count;
            output = &mut output[count..];
        }
        Ok(())
    }
}

fn update_state(state: &mut [u8; BLOCK], output: &[u8; BLOCK]) {
    let mut carry = 1;
    let mut changed = false;
    for (previous, byte) in state.iter_mut().zip(output) {
        let sum = i32::from(*previous as i8) + i32::from(*byte as i8) + carry;
        let next = sum as u8;
        changed |= *previous != next;
        *previous = next;
        carry = sum >> 8;
    }
    if !changed {
        state[0] = state[0].wrapping_add(1);
    }
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::CryptoRandomBytes.name(),
        |mut caller: Caller<'_, T>, bytes: GuestArray| output(&mut caller, None, bytes),
    )?;
    linker.func_wrap(
        MODULE,
        Import::SecureRandomSha1.name(),
        |mut caller: Caller<'_, T>, preserve_remainder: i32| {
            let state = Sha1Prng::new(preserve_remainder != 0);
            ExternRef::new(&mut caller, std::sync::Mutex::new(state))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SecureRandomBytes.name(),
        |mut caller: Caller<'_, T>, handle: Option<Handle>, bytes: GuestArray| {
            output(&mut caller, handle.as_ref(), bytes)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SecureRandomSeed.name(),
        |mut caller: Caller<'_, T>,
         handle: Option<Handle>,
         bytes: Option<GuestArray>,
         bits: i64| {
            if let Some(bytes) = bytes {
                let length = bytes.len(&caller)? as i32;
                let mut seed = Zeroizing::new(vec![0; length as usize]);
                GuestBytes::new(&caller, &bytes, 0, length)?.copy_to(&mut caller, 0, &mut seed)?;
                add_seed(&caller, handle.as_ref(), seed.as_slice())?;
            } else if bits != 0 {
                add_seed(&caller, handle.as_ref(), &bits.to_le_bytes())?;
            }
            Ok(())
        },
    )?;
    Ok(())
}

fn state<'a, T>(
    caller: &'a Caller<'_, T>,
    handle: &'a Handle,
) -> Result<&'a std::sync::Mutex<Sha1Prng>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid SecureRandom handle")
}

fn add_seed<T>(caller: &Caller<'_, T>, handle: Option<&Handle>, seed: &[u8]) -> Result<()> {
    if let Some(handle) = handle {
        state(caller, handle)?.lock_unpoisoned().seed(seed)?;
        return Ok(());
    }
    // BCryptGenRandom and SecRandomCopyBytes manage their own entropy.
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        // Credit entropy only to the operating system, even for a predictable Java seed.
        let length = i32::try_from(seed.len())?;
        // SAFETY: RAND_add reads only the checked length during this call.
        unsafe { openssl_sys::RAND_add(seed.as_ptr().cast(), length, 0.0) };
    }
    Ok(())
}

fn output<T>(
    caller: &mut Caller<'_, T>,
    handle: Option<&Handle>,
    bytes: GuestArray,
) -> Result<i32> {
    let length = bytes.len(&*caller)? as i32;
    let mut output = Zeroizing::new(vec![0; length as usize]);
    let result = if let Some(handle) = handle {
        state(caller, handle)?
            .lock_unpoisoned()
            .fill(output.as_mut_slice())
    } else {
        rand_bytes(output.as_mut_slice())
    };
    if result.is_err() {
        return Ok(jce::PROVIDER);
    }
    GuestBytes::new(&*caller, &bytes, 0, length)?.copy_from(caller, 0, output.as_slice())?;
    Ok(jce::OK)
}
