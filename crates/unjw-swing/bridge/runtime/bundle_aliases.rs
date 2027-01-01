//! Expand derived keys only after all explicit resource entries are present.
use super::super::{
    http::{char_array, units},
    object::RootedGcExt,
};
use super::*;
use std::collections::BTreeMap;
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn expand<T: 'static>(
    mut c: Caller<'_, T>,
    map: Obj,
    iter: Obj,
    has: Option<Func>,
    next: Option<Func>,
    get: Option<Func>,
    put: Option<Func>,
    chars: Option<Func>,
    string: Option<Func>,
    display: Option<Func>,
) -> Result<()> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing resource callback"));
    let has = cb(has)?.typed::<Obj, i32>(&c)?;
    let next = cb(next)?.typed::<Obj, Obj>(&c)?;
    let get = cb(get)?.typed::<(Obj, Obj), Obj>(&c)?;
    let put = cb(put)?.typed::<(Obj, Obj, Obj), Obj>(&c)?;
    let chars = cb(chars)?.typed::<Obj, Obj>(&c)?;
    let string = cb(string)?.typed::<Obj, Obj>(&c)?;
    let display = cb(display)?.typed::<Obj, Obj>(&c)?;
    let mut source = BTreeMap::new();
    let mut prototype = None;
    while has.call(&mut c, iter)? != 0 {
        let key = next.call(&mut c, iter)?;
        let Some(array) = chars.call(&mut c, key)? else {
            continue;
        };
        let array = array.unwrap_rooted_array(&mut c)?;
        let name = String::from_utf16_lossy(&units(&mut c, &array)?);
        if !name.ends_with("AndMnemonic") {
            continue;
        }
        let value = get.call(&mut c, (map, key))?;
        let text = display.call(&mut c, value)?;
        if let Some(raw) = chars.call(&mut c, text)? {
            let raw = raw.unwrap_rooted_array(&mut c)?;
            source.insert(name, String::from_utf16_lossy(&units(&mut c, &raw)?));
            prototype = Some(array);
        }
    }
    let Some(prototype) = prototype else {
        return Ok(());
    };
    for (name, value) in unjw_swing::bundle_aliases::expand(&source) {
        let key = char_array(&mut c, &prototype, name.encode_utf16())?;
        let key = string.call(&mut c, Some(key.to_eqref()))?;
        if get.call(&mut c, (map, key))?.is_none() {
            let value = char_array(&mut c, &prototype, value.encode_utf16())?;
            let value = string.call(&mut c, Some(value.to_eqref()))?;
            put.call(&mut c, (map, key, value))?;
        }
    }
    Ok(())
}
