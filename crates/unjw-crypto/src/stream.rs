//! Common JCE streaming, capacity checks and partial-block handling.
use super::{BLOCK, Bytes, jce};
#[cfg(target_os = "macos")]
#[path = "common_stream.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows_stream.rs"]
mod platform;
use platform::Context;

#[repr(u32)]
#[derive(Clone, Copy)]
pub enum Mode {
    Cfb = 3,
    Ctr = 4,
    Ofb = 7,
    Cfb8 = 10,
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
        let mut ctx = match self.active.take() {
            Some(c) => c,
            None => Context::open(self.mode, self.encrypt, self.iv, key)?,
        };
        let mut data = std::mem::take(&mut self.tail);
        let source = if data.is_empty() {
            input
        } else {
            data.extend_from_slice(input);
            &data[..]
        };

        let out = ctx.process(&source[..n], last)?;
        if !last {
            self.tail.extend_from_slice(&source[n..]);
            self.active = Some(ctx);
        }
        Ok(out)
    }
}
