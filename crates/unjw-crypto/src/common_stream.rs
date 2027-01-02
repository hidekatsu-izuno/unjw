use super::{BLOCK, Bytes, Mode, jce};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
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
pub(super) struct Context(*mut c_void);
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

impl Context {
    pub(super) fn open(
        mode: Mode,
        encrypt: bool,
        iv: [u8; BLOCK],
        key: &[u8],
    ) -> Result<Context, i32> {
        let mut ctx = null_mut();
        let options = if matches!(mode, Mode::Ctr) { 2 } else { 0 }; // kCCModeOptionCTR_BE
        // SAFETY: valid AES key and IV, no padding or tweak. CommonCrypto
        // owns its state and copies the key schedule during this call.
        let status = unsafe {
            CCCryptorCreateWithMode(
                u32::from(!encrypt),
                mode as u32,
                0,
                0,
                iv.as_ptr(),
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

    pub(super) fn process(&mut self, source: &[u8], last: bool) -> Result<Bytes, i32> {
        let n = source.len();
        let mut out = Bytes::new(vec![0; n + BLOCK]);
        let mut written = 0;
        // SAFETY: n is bounded by source length, output has a spare block
        // and the unique context is discarded if the provider fails.
        if n != 0
            && unsafe {
                CCCryptorUpdate(
                    self.0,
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
            if unsafe { CCCryptorFinal(self.0, tail.as_mut_ptr(), tail.len(), &mut extra) } != 0
                || extra != n - written
            {
                return Err(jce::PROVIDER);
            }
        } else {
            if written != n {
                return Err(jce::PROVIDER);
            }
        }
        out.truncate(n);
        Ok(out)
    }
}
