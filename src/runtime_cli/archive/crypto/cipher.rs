//! Stateful JCE ciphers backed by OS providers.

use crate::runtime_cli::MutexExt;
mod parameters;

use super::*;
use crate::runtime_cli::entropy::rand_bytes;
use unjw::wasm::archive_runtime::{self as abi, Import, crypto::cipher as jce};
use unjw_crypto::cipher::{AES_BLOCK, State};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CipherOpen.name(),
        |mut caller: Caller<'_, T>, name: GuestArray, provider: Option<GuestArray>| {
            if let Some(provider) = &provider
                && string(&mut caller, provider)? != "SunJCE"
            {
                return Ok((jce::NO_PROVIDER, None));
            }
            match State::open(&string(&mut caller, &name)?) {
                Ok(state) => Ok((
                    jce::OK,
                    Some(ExternRef::new(&mut caller, Arc::new(Mutex::new(state)))?),
                )),
                Err(jce::PADDING) if provider.is_none() => Ok((jce::ALGORITHM, None)),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherInit.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         operation: i32,
         algorithm: GuestArray,
         key: GuestArray,
         iv: Option<GuestArray>,
         parameters: i32,
         tag: i32| {
            let state = state::<State, _>(&caller, &handle)?;
            let algorithm = string(&mut caller, &algorithm)?;
            let key_len = key.len(&caller)? as i32;
            let key = read_bytes(&mut caller, &key, 0, key_len)?;
            let iv = iv
                .map(|iv| {
                    let len = iv.len(&caller)? as i32;
                    with_bytes(&mut caller, &iv, 0, len, <[u8]>::to_vec)
                })
                .transpose()?;
            let result = state
                .lock_unpoisoned()
                .initialize(operation, &algorithm, key, iv, parameters, tag);
            Ok(result.err().unwrap_or(jce::OK))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherSize.name(),
        |caller: Caller<'_, T>, handle: Handle, input: i32| {
            let state = state::<State, _>(&caller, &handle)?;
            let result = state.lock_unpoisoned().size(input);
            Ok(match result {
                Ok(size) => (jce::OK, size),
                Err(status) => (status, 0),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherIv.name(),
        |mut caller: Caller<'_, T>, handle: Handle, parameters: i32, template: GuestArray| {
            let state = state::<State, _>(&caller, &handle)?;
            let state = state.lock_unpoisoned();
            if let Some((iv, tag_size)) = state.iv() {
                Ok((
                    jce::OK,
                    (tag_size * 8) as i32,
                    Some(bytes_array(&mut caller, &template, iv)?),
                ))
            } else if parameters != 0 && state.iv_size() != 0 {
                let mut iv = vec![0; state.iv_size()];
                if rand_bytes(&mut iv).is_err() {
                    return Ok((jce::PROVIDER, 0, None));
                }
                let tag = if state.authenticated() { 128 } else { 0 };
                Ok((
                    jce::OK,
                    tag,
                    Some(bytes_array(&mut caller, &template, &iv)?),
                ))
            } else {
                Ok((jce::OK, 0, None))
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CipherTransfer.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         action: i32,
         input: Option<GuestArray>,
         start: i32,
         len: i32,
         target: Option<GuestArray>,
         offset: i32,
         capacity: i32,
         nio: i32,
         template: GuestArray| {
            let state = state::<State, _>(&caller, &handle)?;
            let capacity = if target.is_some() {
                capacity as usize
            } else {
                i32::MAX as usize
            };
            // transfer owns its output. Release the input before writing back,
            // including when the Java input and output ranges overlap.
            let transfer = |bytes: &[u8]| {
                let mut state = state.lock_unpoisoned();
                let len = state.plaintext_size(bytes.len());
                let result = state.transfer(action, bytes, capacity, nio != 0);
                let clear = if matches!(result, Err(jce::BAD_TAG)) && action == jce::FINAL {
                    len
                } else {
                    None
                };
                (result, clear)
            };
            let (result, clear) = match &input {
                Some(array) => with_bytes(&mut caller, array, start, len, transfer)?,
                None => transfer(&[]),
            };
            // SunJCE uses a temporary destination for read-only heap input
            // with heap output (NIO mode 2). Never publish tentative plaintext
            // or erase ciphertext when the same array backs both ranges.
            if let (Some(clear), Some(dest)) = (clear, &target)
                && nio != 2
            {
                let aliased = match &input {
                    Some(src) => Rooted::ref_eq(&caller, src, dest)?,
                    None => false,
                };
                if !aliased {
                    // SunJCE wipes direct buffers from the start of the view,
                    // including the prefix before position, but not before a slice.
                    let prefix = if nio < 0 { !nio } else { 0 };
                    let begin = offset.checked_sub(prefix).context("GCM output offset")?;
                    let count = i32::try_from(clear + prefix as usize)?;
                    let range = GuestBytes::new(&caller, dest, begin, count)?;
                    static ZEROES: [u8; 4096] = [0; 4096];
                    for pos in (0..range.len()).step_by(ZEROES.len()) {
                        let n = (range.len() - pos).min(ZEROES.len());
                        range.copy_from(&mut caller, pos, &ZEROES[..n])?;
                    }
                }
            }
            let output = match result {
                Ok(output) => output,
                Err(jce::BLOCK | jce::BAD_PADDING | jce::BAD_TAG) if action == jce::UNWRAP => {
                    return Ok((jce::KEY, 0, None));
                }
                Err(status) => return Ok((status, 0, None)),
            };
            let len = output.len() as i32;
            if let Some(target) = target {
                GuestBytes::new(&caller, &target, offset, len)?.copy_from(
                    &mut caller,
                    0,
                    &output,
                )?;
                Ok((jce::OK, len, None))
            } else if action == jce::AAD {
                Ok((jce::OK, len, None))
            } else {
                Ok((
                    jce::OK,
                    len,
                    Some(bytes_array(&mut caller, &template, &output)?),
                ))
            }
        },
    )?;
    parameters::link(linker)
}
