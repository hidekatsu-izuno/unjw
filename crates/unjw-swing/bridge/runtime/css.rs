use super::super::http::{char_array, string};
use super::*;
mod format;
pub(super) use format::format;
use unjw_swing::text::html::css::guest;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn method(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing stylesheet callback"))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn parse<T: 'static>(
    mut c: Caller<'_, T>,
    source: Rooted<ArrayRef>,
    arg: Rooted<ArrayRef>,
    mode: i32,
    target: Object,
    text: Option<Func>,
    key: Option<Func>,
    add: Option<Func>,
) -> Result<i32> {
    let attrs = guest::parse(&string(&mut c, &source)?, &string(&mut c, &arg)?, mode);
    let text = method(text)?.typed::<Object, Object>(&c)?;
    let key = method(key)?.typed::<Object, Object>(&c)?;
    let add = method(add)?.typed::<(Object, Object, Object), ()>(&c)?;
    let mut count = 0;
    for (name, value) in attrs {
        let chars = char_array(&mut c, &source, name.encode_utf16())?;
        let name = text.call(&mut c, Some(chars.to_eqref()))?;
        let Some(attr) = key.call(&mut c, name)? else {
            continue;
        };
        let chars = char_array(&mut c, &source, value.encode_utf16())?;
        let value = text.call(&mut c, Some(chars.to_eqref()))?;
        add.call(&mut c, (target, Some(attr), value))?;
        count += 1;
    }
    Ok(count)
}
pub(super) fn number<T: 'static>(
    mut c: Caller<'_, T>,
    text: Rooted<ArrayRef>,
    mode: i32,
    base: i32,
    points: f32,
) -> Result<i32> {
    Ok(guest::number(&string(&mut c, &text)?, mode, base, points))
}
