//! Snapshot the ancestry needed by this region, then resolve in Rust.
use super::super::super::{
    http::{char_array_from_slice, units},
    object::RootedGcExt,
};
use super::super::*;
use unjw_swing::plaf::nimbus::selectors::{ComponentPath, max_depth, resolve};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
pub(in super::super) fn prefix<T: 'static>(
    mut c: Caller<'_, T>,
    mut component: Obj,
    registrations: Obj,
    region: Rooted<ArrayRef>,
    callback: Option<Func>,
) -> Result<Obj> {
    let visit = callback
        .ok_or_else(|| wasmtime::Error::msg("missing Nimbus selector accessor"))?
        .typed::<(i32, Obj), Obj>(&c)?;
    let name = String::from_utf16_lossy(&units(&mut c, &region)?);
    let read = |c: &mut Caller<'_, T>, op: i32, value: Obj| -> Result<Option<String>> {
        let Some(value) = visit.call(&mut *c, (op, value))? else {
            return Ok(None);
        };
        let data = value.to_anyref().unwrap_rooted_array(&mut *c)?;
        Ok(Some(String::from_utf16_lossy(&units(&mut *c, &data)?)))
    };
    let mut custom = Vec::new();
    if registrations.is_some() {
        while let Some(value) = read(&mut c, custom.len() as i32, registrations)? {
            custom.push(value);
        }
    }
    let mut ancestry = Vec::new();
    let depth = max_depth(&name, &custom);
    while component.is_some() && ancestry.len() < depth {
        let ui = read(&mut c, -3, component)?.unwrap_or_default();
        ancestry.push(ComponentPath {
            class: read(&mut c, -2, component)?.unwrap_or_default(),
            name: read(&mut c, -1, component)?,
            region: ui.strip_suffix("UI").unwrap_or(&ui).to_owned(),
        });
        if ancestry.len() < depth {
            component = visit.call(&mut c, (-4, component))?;
        }
    }
    let prefix = resolve(&name, &custom, &ancestry);
    if prefix == name {
        return Ok(None);
    }
    let chars = char_array_from_slice(&mut c, &region, &prefix.encode_utf16().collect::<Vec<_>>())?;
    visit.call(&mut c, (-5, Some(chars.to_eqref())))
}
