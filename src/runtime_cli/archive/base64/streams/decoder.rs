use unjw::wasm::archive_runtime::base64::{
    self,
    stream::{EOF, input as abi},
};
use wasmtime::{Caller, Func, Result, Rooted, StructRef, TypedFunc};

use super::{
    GuestArray, GuestObject, Outcome, Reply, bounds, number, require_callback, set_number, source,
    valid_range,
};
use unjw_base64 as codec;
use unjw_host_wasmtime::GuestBytes;

struct Decoder {
    dialect: i32,
    release: i32,
    eof: bool,
    bits: u32,
    digits: u32,
    // The first byte counts the remaining decoded bytes in this quantum.
    pending: [u8; 4],
}

pub(super) fn read<T: 'static>(
    mut caller: Caller<'_, T>,
    wrapper: Rooted<StructRef>,
    target: Option<GuestArray>,
    offset: i32,
    length: i32,
    callback: Option<Func>,
    chars: GuestArray,
) -> Result<Reply> {
    if number(&mut caller, &wrapper, abi::CLOSED)? != 0 {
        return Outcome::Io("Stream is closed".into()).reply(&mut caller, &chars);
    }
    let mut decoder = Decoder::load(&mut caller, &wrapper)?;
    if decoder.legacy() {
        if decoder.eof && decoder.pending[0] == 0 {
            return Ok((EOF, None));
        }
        if offset < 0 || length < 0 {
            return Outcome::Bounds(None).reply(&mut caller, &chars);
        }
    }
    let Some(target) = target else {
        return Outcome::Null.reply(&mut caller, &chars);
    };
    let capacity = target.len(&caller)?;
    if !valid_range(offset, length, capacity) {
        return bounds(offset, length, capacity, !decoder.legacy()).reply(&mut caller, &chars);
    }
    if length == 0 {
        return Ok((0, None));
    }
    let target = GuestBytes::new(&caller, &target, offset, length)?;
    let input = source(&mut caller, &wrapper)?;
    let next = require_callback(callback)?.typed(&caller)?;
    let result = decoder.read(&mut caller, &target, input, next);
    decoder.store(&mut caller, &wrapper)?;
    result?.reply(&mut caller, &chars)
}

impl Decoder {
    fn legacy(&self) -> bool {
        self.release <= 11
    }

    fn load<T: 'static>(caller: &mut Caller<'_, T>, wrapper: &Rooted<StructRef>) -> Result<Self> {
        Ok(Self {
            dialect: number(&mut *caller, wrapper, abi::DIALECT)?,
            release: number(&mut *caller, wrapper, abi::RELEASE)?,
            eof: number(&mut *caller, wrapper, abi::EOF)? != 0,
            bits: number(&mut *caller, wrapper, abi::BITS)? as u32,
            digits: number(&mut *caller, wrapper, abi::DIGITS)? as u32,
            pending: number(caller, wrapper, abi::PENDING)?.to_be_bytes(),
        })
    }

    fn store<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        wrapper: &Rooted<StructRef>,
    ) -> Result<()> {
        for (field, value) in [
            (abi::EOF, i32::from(self.eof)),
            (abi::BITS, self.bits as i32),
            (abi::DIGITS, self.digits as i32),
            (abi::PENDING, i32::from_be_bytes(self.pending)),
        ] {
            set_number(&mut *caller, wrapper, field, value)?;
        }
        Ok(())
    }

    fn read<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        target: &GuestBytes<'_>,
        input: GuestObject,
        next: TypedFunc<GuestObject, i32>,
    ) -> Result<Outcome> {
        let mut count = 0;
        self.drain(caller, target, &mut count)?;
        // Java 11 clears the saved bits on a new read while retaining the input position.
        if self.release > 8 {
            self.bits = 0;
        }
        if !self.legacy() {
            self.digits = 0;
        }
        while count < target.len() && !self.eof {
            let byte = next.call(&mut *caller, input)?;
            if byte < 0 {
                self.eof = self.legacy() || self.digits != 1;
                if self.digits == 1 {
                    return Ok(Outcome::Io(
                        "Base64 stream has one un-decoded dangling byte.".into(),
                    ));
                }
                self.complete();
                self.drain(caller, target, &mut count)?;
                break;
            }
            if byte == i32::from(b'=') {
                let valid = match self.digits {
                    3 => true,
                    2 => loop {
                        let byte = next.call(&mut *caller, input)?;
                        if byte == i32::from(b'=') {
                            break true;
                        }
                        if byte < 0 || self.dialect != base64::MIME
                            || codec::digit(byte as u8, false).is_some()
                        {
                            break false;
                        }
                    },
                    _ => false,
                };
                if !valid {
                    let total = if self.legacy() { 18 } else { 24 };
                    return Ok(Outcome::Io(format!(
                        "Illegal base64 ending sequence:{}",
                        total - 6 * self.digits
                    )));
                }
                self.eof = true;
                self.complete();
                self.drain(caller, target, &mut count)?;
                break;
            }
            if let Some(digit) = u8::try_from(byte)
                .ok()
                .and_then(|byte| codec::digit(byte, self.dialect == base64::URL))
            {
                self.bits = self.bits << 6 | u32::from(digit);
                self.digits += 1;
                if self.digits == 4 {
                    self.complete();
                    self.drain(caller, target, &mut count)?;
                }
            } else if self.dialect != base64::MIME {
                let message = if self.legacy() {
                    "Illegal base64 character -1".into()
                } else {
                    format!("Illegal base64 character 0x{byte:x}")
                };
                return Ok(Outcome::Io(message));
            }
        }
        Ok(Outcome::Count(if count == 0 {
            EOF
        } else {
            i32::try_from(count)?
        }))
    }

    fn complete(&mut self) {
        self.pending = match self.digits {
            2 => [1, (self.bits >> 4) as u8, 0, 0],
            3 => [2, (self.bits >> 10) as u8, (self.bits >> 2) as u8, 0],
            4 => [
                3,
                (self.bits >> 16) as u8,
                (self.bits >> 8) as u8,
                self.bits as u8,
            ],
            _ => [0; 4],
        };
        self.bits = 0;
        self.digits = 0;
    }

    fn drain<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        target: &GuestBytes<'_>,
        count: &mut usize,
    ) -> Result<()> {
        let pending = usize::from(self.pending[0]);
        let length = pending.min(target.len() - *count);
        if length != 0 {
            target.copy_from(caller, *count, &self.pending[1..1 + length])?;
            self.pending.copy_within(1 + length..1 + pending, 1);
            self.pending[0] -= length as u8;
            *count += length;
        }
        Ok(())
    }
}
