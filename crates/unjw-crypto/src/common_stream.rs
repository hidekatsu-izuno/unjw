//! CommonCryptor.h stream modes. Java CFB128/OFB update emits whole
//! blocks; CommonCrypto also accepts partial input at the end.
use super::{BLOCK, Bytes, jce};
use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[repr(u32)]
#[derive(Clone, Copy)]
pub enum Mode {
    Cfb = 3,
    Ctr = 4,
    Ofb = 7,
    Cfb8 = 10,
}

unsafe extern "C" {
    fn CCCryptorCreateWithMode(
        op: u32,
        mode: u32,
        alg: u32,
        padding: u32,
        iv: *const u8,
        key: *const u8,
        key_len: usize,
        tweak: *const u8,
        tweak_len: usize,
        rounds: i32,
        options: u32,
        ctx: *mut *mut c_void,
    ) -> i32;
    fn CCCryptorUpdate(
        ctx: *mut c_void,
        input: *const u8,
        len: usize,
        out: *mut u8,
        capacity: usize,
        written: *mut usize,
    ) -> i32;
    fn CCCryptorFinal(ctx: *mut c_void, out: *mut u8, capacity: usize, written: *mut usize) -> i32;
    fn CCCryptorRelease(ctx: *mut c_void) -> i32;
}
struct Context(*mut c_void);
// SAFETY: CommonCrypto permits sequential use by different threads.
// Only the owning Stream accesses this cryptor, under an exclusive borrow.
unsafe impl Send for Context {}
impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: only successful creation constructs this unique owner.
        unsafe {
            CCCryptorRelease(self.0);
        }
    }
}

pub struct Stream {
    mode: Mode,
    encrypt: bool,
    iv: [u8; BLOCK],
    active: Option<Context>,
    tail: Bytes,
}
impl Stream {
    pub fn new(mode: Mode, encrypt: bool, iv: [u8; BLOCK]) -> Self {
        Self {
            mode,
            encrypt,
            iv,
            active: None,
            tail: Bytes::default(),
        }
    }
    pub fn buffered(&self) -> usize {
        self.tail.len()
    }
    fn open(&self, key: &[u8]) -> Result<Context, i32> {
        let mut ctx = null_mut();
        let options = if matches!(self.mode, Mode::Ctr) { 2 } else { 0 }; // kCCModeOptionCTR_BE
        // SAFETY: valid AES key and IV, no padding or tweak. CommonCrypto
        // owns its state and copies the key schedule during this call.
        let status = unsafe {
            CCCryptorCreateWithMode(
                u32::from(!self.encrypt),
                self.mode as u32,
                0,
                0,
                self.iv.as_ptr(),
                key.as_ptr(),
                key.len(),
                null(),
                0,
                0,
                options,
                &mut ctx,
            )
        };
        if status != 0 || ctx.is_null() {
            return Err(jce::PROVIDER);
        }
        Ok(Context(ctx))
    }
    pub fn transfer(
        &mut self,
        key: &[u8],
        input: &[u8],
        last: bool,
        capacity: usize,
        nio: bool,
    ) -> Result<Bytes, i32> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(jce::KEY);
        }
        let total = input
            .len()
            .checked_add(self.tail.len())
            .filter(|&n| n <= i32::MAX as usize - BLOCK)
            .ok_or(jce::PROVIDER)?;
        let n = if !last && matches!(self.mode, Mode::Cfb | Mode::Ofb) {
            total / BLOCK * BLOCK
        } else {
            total
        };
        if capacity < n || nio && capacity < total {
            return Err(jce::BUFFER);
        }
        if !last && n == 0 {
            self.tail.extend_from_slice(input);
            return Ok(Bytes::default());
        }
        let ctx = match self.active.take() {
            Some(c) => c,
            None => self.open(key)?,
        };
        let mut data = std::mem::take(&mut self.tail);
        let source = if data.is_empty() {
            input
        } else {
            data.extend_from_slice(input);
            &data[..]
        };
        let mut out = Bytes::new(vec![0; n + BLOCK]);
        let mut written = 0;
        // SAFETY: n is bounded by source length, output has a spare block
        // and the unique context is discarded if the provider fails.
        if n != 0
            && unsafe {
                CCCryptorUpdate(
                    ctx.0,
                    source.as_ptr(),
                    n,
                    out.as_mut_ptr(),
                    out.len(),
                    &mut written,
                )
            } != 0
        {
            return Err(jce::PROVIDER);
        }
        if written > n {
            return Err(jce::PROVIDER);
        }
        if last {
            let mut extra = 0;
            let tail = &mut out[written..];
            // SAFETY: remaining capacity includes a block and the handle is live.
            if unsafe { CCCryptorFinal(ctx.0, tail.as_mut_ptr(), tail.len(), &mut extra) } != 0
                || extra != n - written
            {
                return Err(jce::PROVIDER);
            }
        } else {
            if written != n {
                return Err(jce::PROVIDER);
            }
            self.tail.extend_from_slice(&source[n..]);
            self.active = Some(ctx);
        }
        out.truncate(n);
        Ok(out)
    }
}
