use super::super::{
    http::{char_array, units},
    object::RootedGcExt,
};
use super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing event callback"))
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingEventString.name(), describe::<T>)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn describe<T: 'static>(
    mut caller: Caller<'_, T>,
    class: Rooted<ArrayRef>,
    kind: i32,
    first: i32,
    last: i32,
    flag: i32,
    source: Object,
    indices: Object,
    children: Object,
    string: Option<Func>,
    chars: Option<Func>,
) -> Result<Rooted<ArrayRef>> {
    use unjw_swing::event::EventDescription;
    let name = units(&mut caller, &class)?;
    let string = callback(string)?.typed::<Object, Object>(&caller)?;
    let chars = callback(chars)?.typed::<Object, Object>(&caller)?;
    let describe = |caller: &mut Caller<'_, T>, object: Object| -> Result<Vec<u16>> {
        if object.is_some()
            && let Some(text) = string.call(&mut *caller, object)?
        {
            let chars = chars
                .call(&mut *caller, Some(text))?
                .ok_or_else(|| wasmtime::Error::msg("missing event text"))?
                .unwrap_rooted_array(&mut *caller)?;
            return units(&mut *caller, &chars);
        }
        Ok("null".encode_utf16().collect())
    };
    let output = match kind {
        0 => EventDescription::List {
            kind: flag,
            first,
            last,
        }
        .describe(&name),
        1 => EventDescription::Selection {
            source: &describe(&mut caller, source)?,
            first,
            last,
            adjusting: flag != 0,
        }
        .describe(&name),
        _ => {
            let path = source.map(|v| describe(&mut caller, Some(v))).transpose()?;
            let mut numbers = None;
            if let Some(indices) = indices {
                let array = indices.unwrap_rooted_array(&mut caller)?;
                let mut data = Vec::new();
                for i in 0..array.len(&caller)? {
                    data.push(array.get(&mut caller, i)?.unwrap_i32());
                }
                numbers = Some(data)
            }
            let mut names = None;
            if let Some(children) = children {
                let array = children.unwrap_rooted_array(&mut caller)?;
                let mut data = Vec::new();
                for i in 0..array.len(&caller)? {
                    let obj = match array.get(&mut caller, i)?.anyref().flatten() {
                        None => None,
                        Some(obj) => obj.rooted_eqref(&mut caller)?,
                    };
                    data.push(describe(&mut caller, obj)?);
                }
                names = Some(data)
            }
            EventDescription::Tree {
                hash: flag,
                path: path.as_deref(),
                indices: numbers.as_deref(),
                children: names.as_deref(),
            }
            .describe(&name)
        }
    };
    char_array(&mut caller, &class, output)
}
