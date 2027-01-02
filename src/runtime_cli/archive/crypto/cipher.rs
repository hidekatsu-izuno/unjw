//! Stateful JCE ciphers backed by OS providers.

use crate::runtime_cli::MutexExt;
mod parameters;

use unjw::wasm::archive_runtime::{self as abi, Import, crypto::cipher as jce};
use crate::runtime_cli::entropy::rand_bytes;
use openssl::{
    cipher::{Cipher, CipherRef},
    cipher_ctx::{CipherCtx, CipherCtxRef},
};

use super::*;

const AES_BLOCK: usize = 16;
type CipherResult<T> = std::result::Result<T, i32>;
type Bytes = Zeroizing<Vec<u8>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Ecb,
    Cbc,
    Ctr,
    Cfb,
    Cfb8,
    Ofb,
    Gcm,
}

struct Transformation {
    mode: Mode,
    key_size: Option<usize>,
    padding: bool,
}

impl Transformation {
    fn open(name: &str) -> CipherResult<Self> {
        let name = name.to_ascii_uppercase();
        let parts: Vec<_> = name.split('/').map(str::trim).collect();
        let (algorithm, mode, padding) = match parts.as_slice() {
            [algorithm] => (*algorithm, "ECB", "PKCS5PADDING"),
            [algorithm, mode, padding] if !mode.is_empty() => (*algorithm, *mode, *padding),
            _ => return Err(jce::ALGORITHM),
        };
        let key_size = match algorithm {
            "AES" => None,
            "AES_128" => Some(16),
            "AES_192" => Some(24),
            "AES_256" => Some(32),
            _ => return Err(jce::ALGORITHM),
        };
        let mode = match mode {
            "ECB" => Mode::Ecb,
            "CBC" => Mode::Cbc,
            "CTR" => Mode::Ctr,
            "CFB" | "CFB128" => Mode::Cfb,
            "CFB8" => Mode::Cfb8,
            "OFB" | "OFB128" => Mode::Ofb,
            "GCM" => Mode::Gcm,
            _ => return Err(jce::ALGORITHM),
        };
        if key_size.is_some() && mode == Mode::Ctr {
            return Err(jce::ALGORITHM);
        }
        let padding = match padding {
            "NOPADDING" => false,
            "PKCS5PADDING" if matches!(mode, Mode::Ecb | Mode::Cbc) && key_size.is_none() => true,
            // These transformations have no matching provider service.
            "PKCS5PADDING" if mode == Mode::Gcm || key_size.is_some() => {
                return Err(jce::ALGORITHM);
            }
            _ => return Err(jce::PADDING),
        };
        Ok(Self {
            mode,
            key_size,
            padding,
        })
    }

    fn implementation(&self, key_len: usize) -> CipherResult<&'static CipherRef> {
        if self.key_size.is_some_and(|required| key_len != required) {
            return Err(jce::KEY);
        }
        let variants: [fn() -> &'static CipherRef; 3] = match self.mode {
            Mode::Ecb => [
                Cipher::aes_128_ecb,
                Cipher::aes_192_ecb,
                Cipher::aes_256_ecb,
            ],
            Mode::Cbc => [
                Cipher::aes_128_cbc,
                Cipher::aes_192_cbc,
                Cipher::aes_256_cbc,
            ],
            Mode::Ctr => [
                Cipher::aes_128_ctr,
                Cipher::aes_192_ctr,
                Cipher::aes_256_ctr,
            ],
            Mode::Cfb => [
                Cipher::aes_128_cfb128,
                Cipher::aes_192_cfb128,
                Cipher::aes_256_cfb128,
            ],
            Mode::Cfb8 => [
                Cipher::aes_128_cfb8,
                Cipher::aes_192_cfb8,
                Cipher::aes_256_cfb8,
            ],
            Mode::Ofb => [
                Cipher::aes_128_ofb,
                Cipher::aes_192_ofb,
                Cipher::aes_256_ofb,
            ],
            Mode::Gcm => [
                Cipher::aes_128_gcm,
                Cipher::aes_192_gcm,
                Cipher::aes_256_gcm,
            ],
        };
        let index = match key_len {
            16 => 0,
            24 => 1,
            32 => 2,
            _ => return Err(jce::KEY),
        };
        Ok(variants[index]())
    }

    fn iv_size(&self) -> usize {
        match self.mode {
            Mode::Ecb => 0,
            Mode::Gcm => 12,
            _ => AES_BLOCK,
        }
    }

    fn unit(&self) -> usize {
        match self.mode {
            Mode::Ecb | Mode::Cbc | Mode::Cfb | Mode::Ofb | Mode::Gcm => AES_BLOCK,
            Mode::Ctr | Mode::Cfb8 => 1,
        }
    }

    fn output_size(&self, config: &Configuration, total: usize) -> usize {
        match (self.mode == Mode::Gcm, config.encrypting()) {
            (true, true) => total + config.tag_size,
            (true, false) => total.saturating_sub(config.tag_size),
            (false, true) if self.padding => (total / AES_BLOCK + 1) * AES_BLOCK,
            _ => total,
        }
    }
}

struct Configuration {
    operation: i32,
    key: Bytes,
    iv: Vec<u8>,
    tag_size: usize,
    implementation: Option<&'static CipherRef>,
    #[cfg(any(windows, target_os = "macos"))]
    blocks: Option<unjw_crypto::aes::Blocks>,
    #[cfg(any(windows, target_os = "macos"))]
    stream: Option<unjw_crypto::aes::stream::Stream>,
    #[cfg(any(windows, target_os = "macos"))]
    gcm: Option<unjw_crypto::aes::gcm::Gcm>,
}

impl Configuration {
    fn encrypting(&self) -> bool {
        matches!(self.operation, 1 | 3)
    }

    fn context(&self, transformation: &Transformation) -> CipherResult<CipherCtx> {
        let mut ctx = CipherCtx::new().map_err(|_| jce::PROVIDER)?;
        let init = if self.encrypting() {
            CipherCtxRef::encrypt_init
        } else {
            CipherCtxRef::decrypt_init
        };
        init(&mut ctx, Some(self.implementation.ok_or(jce::PROVIDER)?), None, None).map_err(|_| jce::PROVIDER)?;
        if transformation.mode == Mode::Gcm {
            ctx.set_iv_length(self.iv.len())
                .map_err(|_| jce::PARAMETERS)?;
        }
        let iv = (!self.iv.is_empty()).then_some(self.iv.as_slice());
        init(&mut ctx, None, Some(&self.key), iv).map_err(|_| jce::PROVIDER)?;
        ctx.set_padding(transformation.padding);
        Ok(ctx)
    }
}

struct Operation {
    ctx: CipherCtx,
    tail: Bytes,
    buffered: usize,
    data_started: bool,
}

impl Operation {
    fn new(ctx: CipherCtx) -> Self {
        Self {
            ctx,
            tail: Bytes::default(),
            buffered: 0,
            data_started: false,
        }
    }

    fn snapshot(&self) -> CipherResult<Self> {
        let mut ctx = CipherCtx::new().map_err(|_| jce::PROVIDER)?;
        ctx.copy(&self.ctx).map_err(|_| jce::PROVIDER)?;
        Ok(Self {
            ctx,
            tail: self.tail.clone(),
            buffered: self.buffered,
            data_started: self.data_started,
        })
    }

    fn update(&mut self, input: &[u8], unit: usize) -> CipherResult<Bytes> {
        let mut output = Bytes::default();
        let mut remainder = input;
        if !self.tail.is_empty() {
            let from_input = (unit - self.tail.len()).min(remainder.len());
            let (prefix, suffix) = remainder.split_at(from_input);
            self.tail.extend_from_slice(prefix);
            remainder = suffix;
            if self.tail.len() == unit {
                self.ctx
                    .cipher_update_vec(&self.tail, &mut output)
                    .map_err(|_| jce::PROVIDER)?;
                self.tail.clear();
            }
        }
        let split = remainder.len() / unit * unit;
        let (whole, partial) = remainder.split_at(split);
        if !whole.is_empty() {
            self.ctx
                .cipher_update_vec(whole, &mut output)
                .map_err(|_| jce::PROVIDER)?;
        }
        self.tail.extend_from_slice(partial);
        self.buffered = self.buffered + input.len() - output.len();
        Ok(output)
    }

    fn final_output(
        &mut self,
        input: &[u8],
        transformation: &Transformation,
        config: &Configuration,
    ) -> CipherResult<Bytes> {
        let auth = transformation.mode == Mode::Gcm;
        // transfer checked the combined length. Leave room for EVP's final
        // block or the GCM tag without growing a nearly full output buffer.
        let mut output = Bytes::new(Vec::with_capacity(self.buffered + input.len() + AES_BLOCK));
        if auth && !config.encrypting() {
            self.tail.extend_from_slice(input);
            let end = self
                .tail
                .len()
                .checked_sub(config.tag_size)
                .ok_or(jce::BAD_TAG)?;
            let (ciphertext, tag) = self.tail.split_at(end);
            self.ctx.set_tag(tag).map_err(|_| jce::PROVIDER)?;
            self.ctx
                .cipher_update_vec(ciphertext, &mut output)
                .map_err(|_| jce::PROVIDER)?;
        } else {
            if !self.tail.is_empty() {
                self.ctx
                    .cipher_update_vec(&self.tail, &mut output)
                    .map_err(|_| jce::PROVIDER)?;
            }
            if !input.is_empty() {
                self.ctx
                    .cipher_update_vec(input, &mut output)
                    .map_err(|_| jce::PROVIDER)?;
            }
        }
        let final_error = match (auth, config.encrypting(), transformation.padding) {
            (true, false, _) => jce::BAD_TAG,
            (false, false, true) => jce::BAD_PADDING,
            _ => jce::BLOCK,
        };
        self.ctx
            .cipher_final_vec(&mut output)
            .map_err(|_| final_error)?;
        if auth && config.encrypting() {
            let end = output.len();
            output.resize(end + config.tag_size, 0);
            self.ctx
                .tag(&mut output[end..])
                .map_err(|_| jce::PROVIDER)?;
        }
        Ok(output)
    }
}

struct State {
    transformation: Transformation,
    config: Option<Configuration>,
    active: Option<Operation>,
    last_gcm_encryption: Option<(Zeroizing<[u8; 32]>, Vec<u8>)>,
}

impl State {
    fn open(name: &str) -> CipherResult<Self> {
        Ok(Self {
            transformation: Transformation::open(name)?,
            config: None,
            active: None,
            last_gcm_encryption: None,
        })
    }

    fn initialize(
        &mut self,
        operation: i32,
        algorithm: &str,
        key: Bytes,
        iv: Option<Vec<u8>>,
        parameters: i32,
        tag_bits: i32,
    ) -> CipherResult<()> {
        self.config = None;
        self.active = None;
        if !matches!(operation, 1..=4) {
            return Err(jce::STATE);
        }
        if !algorithm.eq_ignore_ascii_case("AES") && !algorithm.eq_ignore_ascii_case("Rijndael") {
            return Err(jce::KEY);
        }
        let transformation = &self.transformation;
        #[cfg(any(windows, target_os = "macos"))]
        let native = matches!(transformation.mode, Mode::Ecb | Mode::Cbc | Mode::Gcm);
        #[cfg(not(any(windows, target_os = "macos")))]
        let native = false;
        #[cfg(any(windows, target_os = "macos"))]
        let stream_mode = {
            use unjw_crypto::aes::stream::Mode as Native;
            match transformation.mode {
                Mode::Ctr => Some(Native::Ctr),
                Mode::Cfb => Some(Native::Cfb),
                Mode::Cfb8 => Some(Native::Cfb8),
                Mode::Ofb => Some(Native::Ofb),
                _ => None,
            }
        };
        #[cfg(any(windows, target_os = "macos"))]
        let native = native || stream_mode.is_some();
        let implementation = if native {
            if !matches!(key.len(), 16 | 24 | 32)
                || transformation.key_size.is_some_and(|size| size != key.len())
            {
                return Err(jce::KEY);
            }
            None
        } else {
            Some(transformation.implementation(key.len())?)
        };
        let auth = transformation.mode == Mode::Gcm;
        let encrypt = matches!(operation, 1 | 3);
        let iv_size = transformation.iv_size();
        if parameters == jce::SPEC_GCM && (!auth || iv.is_none())
            || parameters == jce::SPEC_IV && (auth || iv.is_none())
        {
            return Err(jce::PARAMETERS);
        }
        let iv = match iv {
            Some(iv) if iv_size != 0 => iv,
            Some(_) => return Err(jce::PARAMETERS),
            None if iv_size == 0 => Vec::new(),
            None if encrypt => {
                let mut iv = vec![0; iv_size];
                rand_bytes(&mut iv).map_err(|_| jce::PROVIDER)?;
                iv
            }
            None if parameters == jce::KEY_ONLY => return Err(jce::KEY),
            None => return Err(jce::PARAMETERS),
        };
        if auth && iv.is_empty() || !auth && iv.len() != iv_size {
            return Err(jce::PARAMETERS);
        }
        let tag_size = match (auth, tag_bits) {
            (false, _) => 0,
            (true, 96 | 104 | 112 | 120 | 128) => (tag_bits / 8) as usize,
            _ => return Err(jce::PARAMETERS),
        };
        let fingerprint = if auth && encrypt {
            let (_, mut digest) = Digest::open(jca::HASH, "SHA256", |_| None).ok_or(jce::PROVIDER)?;
            if digest.update(&key) != jca::OK {
                return Err(jce::PROVIDER);
            }
            let bytes = Zeroizing::new(digest.finish().1.ok_or(jce::PROVIDER)?);
            let hash: [u8; 32] = bytes.as_slice().try_into().map_err(|_| jce::PROVIDER)?;
            Some(Zeroizing::new(hash))
        } else {
            None
        };
        if let Some(current) = &fingerprint
            && self
                .last_gcm_encryption
                .as_ref()
                .is_some_and(|(previous, nonce)| {
                    openssl::memcmp::eq(&current[..], &previous[..]) && *nonce == iv
                })
        {
            return Err(jce::PARAMETERS);
        }
        #[cfg(any(windows, target_os = "macos"))]
        let blocks = if matches!(transformation.mode, Mode::Ecb | Mode::Cbc) {
            let initial = if transformation.mode == Mode::Cbc {
                Some(iv.as_slice().try_into().map_err(|_| jce::PARAMETERS)?)
            } else {
                None
            };
            Some(unjw_crypto::aes::Blocks::new(initial, encrypt, transformation.padding))
        } else {
            None
        };
        #[cfg(any(windows, target_os = "macos"))]
        let stream = if let Some(mode) = stream_mode {
            let initial = iv.as_slice().try_into().map_err(|_| jce::PARAMETERS)?;
            Some(unjw_crypto::aes::stream::Stream::new(mode, encrypt, initial))
        } else {
            None
        };
        #[cfg(any(windows, target_os = "macos"))]
        let gcm = if auth {
            Some(unjw_crypto::aes::gcm::Gcm::new(encrypt, iv.len(), tag_size)?)
        } else {
            None
        };
        let config = Configuration {
            #[cfg(any(windows, target_os = "macos"))]
            gcm,
            #[cfg(any(windows, target_os = "macos"))]
            stream,
            #[cfg(any(windows, target_os = "macos"))]
            blocks,
            operation,
            key,
            iv,
            tag_size,
            implementation,
        };
        let active = if native {
            None
        } else {
            Some(Operation::new(config.context(transformation)?))
        };
        if let Some(fingerprint) = fingerprint {
            self.last_gcm_encryption = Some((fingerprint, config.iv.clone()));
        }
        self.config = Some(config);
        self.active = active;
        Ok(())
    }

    fn size(&mut self, input: i32) -> CipherResult<i32> {
        let value = match input {
            jce::CLEAR => {
                self.config = None;
                self.active = None;
                return Ok(0);
            }
            jce::BLOCK_SIZE => return Ok(AES_BLOCK as i32),
            jce::DEFAULT_IV_SIZE => return Ok(self.transformation.iv_size() as i32),
            jce::READY => {
                return self
                    .config
                    .as_ref()
                    .map(|config| config.operation)
                    .ok_or(jce::STATE);
            }
            _ => {
                let config = self.config.as_ref().ok_or(jce::STATE)?;
                let buffered = self.active.as_ref().map_or(0, |active| active.buffered);
                #[cfg(any(windows, target_os = "macos"))]
                let buffered = config.blocks.as_ref().map_or(buffered, |blocks| blocks.buffered());
                #[cfg(any(windows, target_os = "macos"))]
                let buffered = config.stream.as_ref().map_or(buffered, |stream| stream.buffered());
                #[cfg(any(windows, target_os = "macos"))]
                let buffered = config.gcm.as_ref().map_or(buffered, |gcm| gcm.buffered());
                self.transformation
                    .output_size(config, buffered + input as usize)
            }
        };
        i32::try_from(value).map_err(|_| jce::PROVIDER)
    }

    fn transfer(
        &mut self,
        action: i32,
        input: &[u8],
        capacity: usize,
        nio: bool,
    ) -> CipherResult<Bytes> {
        let config = self.config.as_mut().ok_or(jce::STATE)?;
        match (action, config.operation) {
            (jce::UPDATE | jce::FINAL | jce::AAD, 1 | 2) | (jce::WRAP, 3) | (jce::UNWRAP, 4) => (),
            _ => return Err(jce::STATE),
        }
        let auth = self.transformation.mode == Mode::Gcm;
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(blocks) = &mut config.blocks {
            if action == jce::AAD {
                return Err(jce::ALGORITHM);
            }
            return blocks.transfer(&config.key, input, action != jce::UPDATE, capacity, nio);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(stream) = &mut config.stream {
            if action == jce::AAD {
                return Err(jce::ALGORITHM);
            }
            return stream.transfer(&config.key, input, action != jce::UPDATE, capacity, nio);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(gcm) = &mut config.gcm {
            return gcm.transfer(&config.key, &config.iv, action, input, capacity);
        }
        let unit = self.transformation.unit();
        let active = self.active.as_mut().ok_or(jce::STATE)?;
        if action == jce::AAD {
            if !auth {
                return Err(jce::ALGORITHM);
            }
            if active.data_started {
                return Err(jce::STATE);
            }
            if !input.is_empty() {
                active
                    .ctx
                    .cipher_update(input, None)
                    .map_err(|_| jce::PROVIDER)?;
            }
            return Ok(Bytes::default());
        }

        let total = active.buffered + input.len();
        if total > i32::MAX as usize - AES_BLOCK {
            return Err(jce::PROVIDER);
        }
        let max_output = self.transformation.output_size(config, total);
        if nio && !auth && max_output > capacity {
            return Err(jce::BUFFER);
        }
        let padded_decrypt = self.transformation.padding && !config.encrypting();
        if action == jce::UPDATE {
            if auth && !config.encrypting() {
                active.tail.extend_from_slice(input);
                active.buffered = total;
                active.data_started |= !input.is_empty();
                return Ok(Bytes::default());
            }
            let reserved = if padded_decrypt { AES_BLOCK } else { 0 };
            if total.saturating_sub(reserved) / unit * unit > capacity {
                return Err(jce::BUFFER);
            }
            let output = active.update(input, unit)?;
            active.data_started |= !input.is_empty();
            return Ok(output);
        }
        if matches!(self.transformation.mode, Mode::Ecb | Mode::Cbc)
            && (!config.encrypting() || !self.transformation.padding)
            && total % AES_BLOCK != 0
        {
            return Err(jce::BLOCK);
        }
        let output = if padded_decrypt && total == 0 {
            Bytes::default()
        } else if capacity < max_output {
            if !padded_decrypt || max_output.saturating_sub(AES_BLOCK) > capacity {
                return Err(jce::BUFFER);
            }
            let output = active
                .snapshot()?
                .final_output(input, &self.transformation, config)?;
            if capacity < output.len() {
                return Err(jce::BUFFER);
            }
            output
        } else {
            active.final_output(input, &self.transformation, config)?
        };
        self.active = if auth && config.encrypting() {
            None
        } else {
            Some(Operation::new(config.context(&self.transformation)?))
        };
        Ok(output)
    }
}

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
            if let Some(config) = &state.config
                && !config.iv.is_empty()
            {
                Ok((
                    jce::OK,
                    (config.tag_size * 8) as i32,
                    Some(bytes_array(&mut caller, &template, &config.iv)?),
                ))
            } else if parameters != 0 && state.transformation.iv_size() != 0 {
                let mut iv = vec![0; state.transformation.iv_size()];
                if rand_bytes(&mut iv).is_err() {
                    return Ok((jce::PROVIDER, 0, None));
                }
                let tag = if state.transformation.mode == Mode::Gcm {
                    128
                } else {
                    0
                };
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
                #[cfg(any(windows, target_os = "macos"))]
                let native_clear = state.config.as_ref().and_then(|config| {
                    let buffered = config.gcm.as_ref()?.buffered();
                    (buffered + bytes.len()).checked_sub(config.tag_size)
                });
                let result = state.transfer(action, bytes, capacity, nio != 0);
                // On a failed final, buffered still counts only prior updates.
                // The tail may already include this input, so do not count it twice.
                let clear = match (&result, &state.active, &state.config) {
                    #[cfg(any(windows, target_os = "macos"))]
                    (Err(jce::BAD_TAG), None, Some(_)) if action == jce::FINAL => native_clear,
                    (Err(jce::BAD_TAG), Some(active), Some(config)) if action == jce::FINAL => {
                        (active.buffered + bytes.len()).checked_sub(config.tag_size)
                    }
                    _ => None,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn initialized(name: &str, direction: i32, parameters: i32, iv: &[u8]) -> State {
        let mut state = State::open(name).unwrap();
        state
            .initialize(
                direction,
                "AES",
                Bytes::new(vec![0; 16]),
                Some(iv.to_vec()),
                parameters,
                128,
            )
            .unwrap();
        state
    }

    #[test]
    fn padded_decryption_retries_a_short_final_buffer_with_pending_data() {
        let name = "AES/CBC/PKCS5Padding";
        let input = [7; 37];
        let mut encrypt = initialized(name, 1, jce::SPEC_IV, &[0; 16]);
        let ciphertext = encrypt.transfer(jce::FINAL, &input, 48, false).unwrap();
        let mut decrypt = initialized(name, 2, jce::SPEC_IV, &[0; 16]);
        assert!(
            decrypt
                .transfer(jce::UPDATE, &ciphertext[..17], 0, false)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            &*decrypt
                .transfer(jce::UPDATE, &ciphertext[17..32], 16, false)
                .unwrap(),
            &input[..16]
        );
        assert_eq!(
            decrypt
                .transfer(jce::FINAL, &ciphertext[32..], 20, false)
                .unwrap_err(),
            jce::BUFFER
        );
        assert_eq!(
            &*decrypt
                .transfer(jce::FINAL, &ciphertext[32..], 21, false)
                .unwrap(),
            &input[16..]
        );
        assert_eq!(
            &*decrypt
                .transfer(jce::FINAL, &ciphertext, 37, false)
                .unwrap(),
            &input
        );
    }

    #[test]
    fn final_buffer_fits_large_stream_and_gcm_outputs() {
        let data = vec![3; 65_536];
        for (name, spec, iv) in [
            ("AES/CTR/NoPadding", jce::SPEC_IV, &[0; 16][..]),
            ("AES/GCM/NoPadding", jce::SPEC_GCM, &[0; 12][..]),
        ] {
            let mut encrypt = initialized(name, 1, spec, iv);
            let limit = data.len() + AES_BLOCK;
            let ciphertext = encrypt.transfer(jce::FINAL, &data, limit, false).unwrap();
            assert!(ciphertext.capacity() <= limit);
            let mut decrypt = initialized(name, 2, spec, iv);
            let plaintext = decrypt
                .transfer(jce::FINAL, &ciphertext, data.len(), false)
                .unwrap();
            assert_eq!(*plaintext, data);
            assert!(plaintext.capacity() <= ciphertext.len() + AES_BLOCK);
        }
    }

    #[test]
    fn gcm_releases_plaintext_only_after_tag_verification_and_rejects_nonce_reuse() {
        let name = "AES/GCM/NoPadding";
        let nonce = [0; 12];
        let input = [5; 19];
        let mut encrypt = initialized(name, 1, jce::SPEC_GCM, &nonce);
        encrypt.transfer(jce::AAD, b"header", 0, false).unwrap();
        let ciphertext = encrypt.transfer(jce::FINAL, &input, 35, false).unwrap();
        assert_eq!(
            encrypt.transfer(jce::FINAL, &input, 35, false).unwrap_err(),
            jce::STATE
        );
        assert_eq!(
            encrypt.initialize(
                1,
                "AES",
                Bytes::new(vec![0; 16]),
                Some(nonce.to_vec()),
                jce::SPEC_GCM,
                128
            ),
            Err(jce::PARAMETERS)
        );

        let mut decrypt = initialized(name, 2, jce::SPEC_GCM, &nonce);
        decrypt.transfer(jce::AAD, b"header", 0, false).unwrap();
        assert!(
            decrypt
                .transfer(jce::UPDATE, &ciphertext[..20], 0, false)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            &*decrypt
                .transfer(jce::FINAL, &ciphertext[20..], 19, false)
                .unwrap(),
            &input
        );

        decrypt
            .transfer(jce::AAD, b"tampered header", 0, false)
            .unwrap();
        assert!(
            decrypt
                .transfer(jce::UPDATE, &ciphertext[..34], 0, false)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            decrypt
                .transfer(jce::FINAL, &ciphertext[34..], 19, false)
                .unwrap_err(),
            jce::BAD_TAG
        );
    }
}
