//! Reads are bounded. After every insertion a DocumentFilter may have
//! changed the amount inserted, so measure the actual document length.
use super::super::http::char_array_from_slice;
use super::*;
use unjw_swing::text::editor::{LineEnding, stream::ReaderState};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn read<T: 'static>(
    mut c: Caller<'_, T>,
    reader: Obj,
    doc: Obj,
    mut pos: i32,
    attrs: Obj,
    buf: Rooted<ArrayRef>,
    read: Option<Func>,
    length: Option<Func>,
    string: Option<Func>,
    append: Option<Func>,
) -> Result<i32> {
    let cb =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing text reader callback"));
    let read = cb(read)?.typed::<(Obj, Obj, i32, i32), i32>(&c)?;
    let length = cb(length)?.typed::<Obj, i32>(&c)?;
    let string = cb(string)?.typed::<Obj, Obj>(&c)?;
    let append = cb(append)?.typed::<(Obj, i32, Obj, Obj), ()>(&c)?;
    let initial = length.call(&mut c, doc)?;
    let trailing = initial.wrapping_sub(pos);
    let mut state = ReaderState::default();
    let mut data = vec![0u16; buf.len(&c)? as usize];
    loop {
        let n = read.call(&mut c, (reader, Some(buf.to_eqref()), 0, data.len() as i32))?;
        if n > data.len() as i32 {
            return Err(wasmtime::Error::msg("Reader returned too many characters"));
        }
        if n > 0 {
            buf.copy_i16_range_to_slice(&mut c, 0, &mut data[..n as usize])?;
        }
        let mut insert = |s: &[u16]| -> Result<()> {
            let array = char_array_from_slice(&mut c, &buf, s)?;
            let text = string.call(&mut c, Some(array.to_eqref()))?;
            append.call(&mut c, (doc, pos, text, attrs))?;
            pos = length.call(&mut c, doc)?.wrapping_sub(trailing);
            Ok(())
        };
        if n < 0 {
            let ending = state.finish(insert)?;
            return Ok(if initial != 0 {
                -1
            } else {
                match ending {
                    LineEnding::Lf => 0,
                    LineEnding::Cr => 1,
                    LineEnding::CrLf => 2,
                }
            });
        }
        state.push(&mut data[..n as usize], &mut insert)?;
    }
}
