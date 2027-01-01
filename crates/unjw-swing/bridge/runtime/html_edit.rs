//! Keep guest tag and attribute identities when combining two callback streams.
use super::super::{
    http::{char_array_from_slice, units},
    object::RootedGcExt,
};
use super::*;
use unjw_swing::text::html::edit::{Token, changed, edit};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn splice<T: 'static>(
    mut c: Caller<'_, T>,
    records: Obj,
    fragment: Obj,
    output: Obj,
    target: Rooted<ArrayRef>,
    old: Rooted<ArrayRef>,
    op: i32,
    start: i32,
    end: i32,
    size: Option<Func>,
    at: Option<Func>,
    integer: Option<Func>,
    name: Option<Func>,
    chars: Option<Func>,
    replay: Option<Func>,
    content: Option<Func>,
) -> Result<(i32, i32, Rooted<ArrayRef>)> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing HTML edit callback"));
    let size = cb(size)?.typed::<Obj, i32>(&c)?;
    let at = cb(at)?.typed::<(Obj, i32), Obj>(&c)?;
    let integer = cb(integer)?.typed::<Obj, i32>(&c)?;
    let name = cb(name)?.typed::<Obj, Obj>(&c)?;
    let chars = cb(chars)?.typed::<Obj, Obj>(&c)?;
    let replay = cb(replay)?.typed::<(Obj, i32, Obj, Obj), ()>(&c)?;
    let content = cb(content)?.typed::<Obj, Obj>(&c)?;
    let mut read = |list: Obj| -> Result<Vec<Token<(Obj, Obj)>>> {
        let mut events = vec![];
        if list.is_none() {
            return Ok(events);
        }
        for i in (0..size.call(&mut c, list)?).step_by(4) {
            let code = at.call(&mut c, (list, i))?;
            let kind = integer.call(&mut c, code)?;
            let key = at.call(&mut c, (list, i + 1))?;
            let attrs = at.call(&mut c, (list, i + 2))?;
            let pos = at.call(&mut c, (list, i + 3))?;
            let end = integer.call(&mut c, pos)?;
            let tag = if kind == 0 {
                String::new()
            } else {
                let value = name.call(&mut c, key)?;
                let raw = chars
                    .call(&mut c, value)?
                    .ok_or_else(|| wasmtime::Error::msg("missing HTML tag"))?
                    .unwrap_rooted_array(&mut c)?;
                String::from_utf16_lossy(&units(&mut c, &raw)?)
            };
            events.push(Token {
                kind,
                tag,
                end,
                value: (key, attrs),
            });
        }
        Ok(events)
    };
    let mut events = read(records)?;
    let inserted = read(fragment)?;
    let label = String::from_utf16_lossy(&units(&mut c, &target)?);
    let original = units(&mut c, &old)?;
    let modified = if op >= 6 {
        unjw_swing::text::html::insert::insert(
            &mut events,
            &inserted,
            &label,
            start,
            (op - 6) as usize,
            end.max(0) as usize,
            |(key, attrs), tail| {
                let text = key
                    .ok_or_else(|| wasmtime::Error::msg("missing HTML text run"))?
                    .unwrap_rooted_array(&mut c)?;
                let data = units(&mut c, &text)?;
                let at = data.len().saturating_sub(tail as usize);
                if at == 0 {
                    return Ok::<_, wasmtime::Error>((None, Some((key, attrs))));
                }
                if at == data.len() {
                    return Ok((Some((key, attrs)), None));
                }
                let left = char_array_from_slice(&mut c, &old, &data[..at])?;
                let right = char_array_from_slice(&mut c, &old, &data[at..])?;
                Ok((
                    Some((Some(left.to_eqref()), attrs)),
                    Some((Some(right.to_eqref()), attrs)),
                ))
            },
        )?
    } else {
        edit(
            &mut events,
            &inserted,
            op,
            &label,
            start,
            end,
            original.len() as i32,
        )
    };
    if !modified {
        return Ok((-1, 0, old));
    }
    for e in events {
        replay.call(&mut c, (output, e.kind, e.value.0, e.value.1))?;
    }
    let updated = content
        .call(&mut c, output)?
        .ok_or_else(|| wasmtime::Error::msg("missing HTML text"))?
        .unwrap_rooted_array(&mut c)?;
    let new = units(&mut c, &updated)?;
    let (before, after) = changed(&original, &new);
    Ok((
        before.start as i32,
        before.len() as i32,
        char_array_from_slice(&mut c, &old, &new[after])?,
    ))
}
