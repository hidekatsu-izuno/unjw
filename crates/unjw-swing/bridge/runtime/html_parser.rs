//! UTF-16 reader and callback transport. The parser itself has no VM handles.
use super::super::http::char_array_from_slice;
use super::*;
use unjw_swing::text::html::parser::callback::{Event, events};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;

pub(super) fn parse<T: 'static>(
    mut c: Caller<'_, T>,
    reader: Obj,
    callback: Obj,
    ignore: i32,
    buffer: Rooted<ArrayRef>,
    read: Option<Func>,
    dispatch: Option<Func>,
) -> Result<()> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing HTML parser callback"));
    let read = required(read)?.typed::<(Obj, Obj, i32, i32), i32>(&c)?;
    let dispatch = required(dispatch)?.typed::<(Obj, i32, i32, Obj, Obj, Obj), Obj>(&c)?;
    let size = buffer.len(&c)? as i32;
    let mut input = vec![];
    loop {
        let n = read.call(&mut c, (reader, Some(buffer.to_eqref()), 0, size))?;
        if n < 0 {
            break;
        }
        if n > size {
            return Err(wasmtime::Error::msg("invalid HTML reader count"));
        }
        let at = input.len();
        input.resize(at + n as usize, 0u16);
        buffer.copy_i16_range_to_slice(&mut c, 0, &mut input[at..])?;
    }
    let source = String::from_utf16_lossy(&input);
    let mut emit =
        |kind: i32, pos: usize, name: &str, value: Option<&str>, attrs: Obj| -> Result<Obj> {
            let mut chars = |s: &str| -> Result<Obj> {
                let units = s.encode_utf16().collect::<Vec<_>>();
                Ok(Some(
                    char_array_from_slice(&mut c, &buffer, &units)?.to_eqref(),
                ))
            };
            let key = chars(name)?;
            let value = if let Some(v) = value { chars(v)? } else { None };
            dispatch.call(&mut c, (callback, kind, pos as i32, key, value, attrs))
        };
    // The stateful parser exposes protected line, position and DOCTYPE hooks.
    let stateful = ignore & 2 != 0;
    let mut line = 1;
    let mut scanned = 0;
    if stateful {
        let trimmed = source.trim_start();
        if trimmed
            .get(..9)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("<!doctype"))
            && let Some((value, _)) = trimmed[9..].split_once('>')
        {
            emit(12, 0, value, None, None)?;
        }
    }
    for (event, mut pos) in events(&source, ignore & 1 != 0) {
        if stateful {
            if matches!(event, Event::Eol(_)) {
                pos = input.len();
            }
            let previous = line;
            while scanned < pos.min(input.len()) {
                if input[scanned] == 13
                    || input[scanned] == 10 && (scanned == 0 || input[scanned - 1] != 13)
                {
                    line += 1;
                }
                scanned += 1;
            }
            if line != previous {
                emit(11, line, "", None, None)?;
            }
        }
        let simple = matches!(event, Event::Simple(..));
        match event {
            Event::Text(s) => emit(1, pos, &s, None, None)?,
            Event::Comment(s) => emit(2, pos, &s, None, None)?,
            Event::Eol(s) => emit(3, pos, s, None, None)?,
            Event::Charset(s, key) => emit(4, usize::from(key), &s, None, None)?,
            Event::Error(s) => emit(5, pos, &s, None, None)?,
            Event::End(s) => emit(8, pos, &s, None, None)?,
            Event::Start(s, _, true) => {
                let attrs = emit(7, pos, "", None, None)?;
                emit(9, pos, &s, None, attrs)?
            }
            Event::Start(s, a, false) | Event::Simple(s, a) => {
                let mut attrs = None;
                for (k, v) in a {
                    attrs = emit(6, pos, &k, Some(&v), attrs)?;
                }
                emit(if simple { 10 } else { 9 }, pos, &s, None, attrs)?
            }
        };
    }
    Ok(())
}
