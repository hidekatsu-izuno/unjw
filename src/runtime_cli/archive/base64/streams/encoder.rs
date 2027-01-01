use unjw::wasm::archive_runtime::base64::{
    self,
    stream::{FINISH, WRITE, output as abi},
};
use wasmtime::{Caller, Func, Result, Rooted, StructRef, TypedFunc};

use super::{
    GuestArray, GuestObject, Outcome, Reply, array, bounds, number, require_callback, set_number,
    source, valid_range,
};
use unjw_base64 as codec;
use unjw_host_wasmtime::GuestBytes;

struct Encoder {
    url: bool,
    padding: bool,
    width: usize,
    column: usize,
    tail: [u8; 4],
    newline: Option<GuestArray>,
    buffer: Option<GuestArray>,
}

struct Output {
    receiver: GuestObject,
    byte: TypedFunc<(GuestObject, i32), ()>,
    array: TypedFunc<(GuestObject, GuestObject), ()>,
    range: TypedFunc<(GuestObject, GuestObject, i32, i32), ()>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn write<T: 'static>(
    mut caller: Caller<'_, T>,
    wrapper: Rooted<StructRef>,
    input: Option<GuestArray>,
    offset: i32,
    length: i32,
    operation: i32,
    byte: Option<Func>,
    array: Option<Func>,
    range: Option<Func>,
    chars: GuestArray,
) -> Result<Reply> {
    let release = number(&mut caller, &wrapper, abi::RELEASE + 1)?;
    let input = match operation {
        WRITE => {
            if number(&mut caller, &wrapper, abi::CLOSED + 1)? != 0 {
                return Outcome::Io("Stream is closed".into()).reply(&mut caller, &chars);
            }
            if release <= 17 && (offset < 0 || length < 0) {
                return Outcome::Bounds(None).reply(&mut caller, &chars);
            }
            let Some(input) = input.as_ref() else {
                return Outcome::Null.reply(&mut caller, &chars);
            };
            let capacity = input.len(&caller)?;
            if !valid_range(offset, length, capacity) {
                return bounds(offset, length, capacity, release >= 21).reply(&mut caller, &chars);
            }
            if length == 0 {
                return Ok((0, None));
            }
            Some(GuestBytes::new(&caller, input, offset, length)?)
        }
        FINISH => None,
        _ => wasmtime::bail!("unknown Base64 stream write operation"),
    };
    let output = Output {
        receiver: source(&mut caller, &wrapper)?,
        byte: require_callback(byte)?.typed(&caller)?,
        array: require_callback(array)?.typed(&caller)?,
        range: require_callback(range)?.typed(&caller)?,
    };
    let mut encoder = Encoder::load(&mut caller, &wrapper)?;
    let result = match input {
        Some(input) => encoder.write(&mut caller, &input, &output),
        None => encoder.finish(&mut caller, &output),
    };
    encoder.store(&mut caller, &wrapper)?;
    result?;
    Ok((0, None))
}

impl Encoder {
    fn load<T: 'static>(caller: &mut Caller<'_, T>, wrapper: &Rooted<StructRef>) -> Result<Self> {
        Ok(Self {
            url: number(&mut *caller, wrapper, abi::DIALECT + 1)? == base64::URL,
            padding: number(&mut *caller, wrapper, abi::PADDING + 1)? != 0,
            width: usize::try_from(number(&mut *caller, wrapper, abi::WIDTH + 1)?)?,
            column: usize::try_from(number(&mut *caller, wrapper, abi::COLUMN + 1)?)?,
            tail: number(&mut *caller, wrapper, abi::TAIL + 1)?.to_be_bytes(),
            newline: array(&mut *caller, wrapper, abi::NEWLINE + 1)?,
            buffer: array(caller, wrapper, abi::BUFFER + 1)?,
        })
    }

    fn store<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        wrapper: &Rooted<StructRef>,
    ) -> Result<()> {
        set_number(&mut *caller, wrapper, abi::COLUMN + 1, self.column as i32)?;
        set_number(
            caller,
            wrapper,
            abi::TAIL + 1,
            i32::from_be_bytes(self.tail),
        )
    }

    fn wrap_line<T: 'static>(&mut self, caller: &mut Caller<'_, T>, output: &Output) -> Result<()> {
        if self.width != 0 && self.column == self.width {
            let newline = self.newline.map(|newline| newline.to_eqref());
            output.array.call(caller, (output.receiver, newline))?;
            self.column = 0;
        }
        Ok(())
    }

    fn write<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        input: &GuestBytes<'_>,
        output: &Output,
    ) -> Result<()> {
        let alphabet = codec::alphabet(self.url);
        let mut offset = 0;
        let previous = usize::from(self.tail[0]);
        if previous != 0 {
            let added = (3 - previous).min(input.len());
            input.copy_to(
                &mut *caller,
                0,
                &mut self.tail[1 + previous..1 + previous + added],
            )?;
            if previous + added < 3 {
                self.tail[0] += added as u8;
                return Ok(());
            }
            self.wrap_line(caller, output)?;
            let (encoded, _) = codec::quantum(&self.tail[1..], alphabet, true);
            self.emit(caller, output, &encoded)?;
            offset = added;
        }

        let tail = (input.len() - offset) % 3;
        let complete = input.len() - tail;
        self.tail[0] = tail as u8;
        // Keep one scratch buffer per write. Borrow each input range only
        // after wrap_line and release it before emit can call guest code.
        let mut encoded = Vec::new();
        while offset < complete {
            self.wrap_line(caller, output)?;
            let remaining = complete - offset;
            if let Some(buffer) = self.buffer {
                let room = if self.width == 0 {
                    buffer.len(&*caller)? as usize
                } else {
                    self.width - self.column
                };
                let length = (room / 4 * 3).min(remaining);
                wasmtime::ensure!(length != 0, "invalid Base64 stream buffer");
                encoded.clear();
                encoded.reserve(length / 3 * 4);
                input.with_range(&mut *caller, offset, length, |source| {
                    codec::encode(source, self.url, true, 0, &[], &mut encoded);
                })?;
                self.emit(caller, output, &encoded)?;
                offset += length;
            } else {
                let mut source = [0; 3];
                input.copy_to(&mut *caller, offset, &mut source)?;
                let (encoded, _) = codec::quantum(&source, alphabet, true);
                self.emit(caller, output, &encoded)?;
                offset += 3;
            }
        }
        input.copy_to(caller, offset, &mut self.tail[1..1 + tail])
    }

    fn emit<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        output: &Output,
        bytes: &[u8],
    ) -> Result<()> {
        if let Some(buffer) = self.buffer {
            let length = i32::try_from(bytes.len())?;
            GuestBytes::new(&*caller, &buffer, 0, length)?.copy_from(&mut *caller, 0, bytes)?;
            output.range.call(
                caller,
                (output.receiver, Some(buffer.to_eqref()), 0, length),
            )?;
        } else {
            output.bytes(caller, bytes)?;
        }
        if self.width != 0 {
            self.column += bytes.len();
        }
        Ok(())
    }

    fn finish<T: 'static>(&mut self, caller: &mut Caller<'_, T>, output: &Output) -> Result<()> {
        let tail = usize::from(self.tail[0]);
        if tail != 0 {
            self.wrap_line(caller, output)?;
            let (encoded, count) = codec::quantum(
                &self.tail[1..1 + tail],
                codec::alphabet(self.url),
                self.padding,
            );
            output.bytes(caller, &encoded[..count])?;
            self.tail[0] = 0;
        }
        Ok(())
    }
}

impl Output {
    fn bytes<T: 'static>(&self, caller: &mut Caller<'_, T>, bytes: &[u8]) -> Result<()> {
        for &byte in bytes {
            self.byte
                .call(&mut *caller, (self.receiver, i32::from(byte)))?;
        }
        Ok(())
    }
}
