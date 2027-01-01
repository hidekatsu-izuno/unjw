use super::super::super::object::RootedGcExt;
use super::super::*;
use super::basic::{Object, function, output, render};
use unjw_swing::transfer::basic::Text;
use wasmtime::Func;

pub(in super::super) fn list<T: 'static>(
    mut c: Caller<'_, T>,
    values: Object,
    chars: Rooted<ArrayRef>,
    string: Option<Func>,
    to_chars: Option<Func>,
) -> Result<(Object, Object)> {
    let Some(values) = values else {
        return Ok((None, None));
    };
    let values = values.unwrap_rooted_array(&mut c)?;
    let string = function(string)?.typed::<Object, Object>(&c)?;
    let to_chars = function(to_chars)?.typed::<Object, Object>(&c)?;
    let items = (0..values.len(&c)?).map(|index| {
        let object = match values.get(&mut c, index)?.anyref().flatten() {
            None => None,
            Some(object) => object.rooted_eqref(&mut c)?,
        };
        render(&mut c, object, &string, &to_chars)
    });
    let text = Text::rows(items, true)?;
    output(&mut c, &chars, text)
}
