//! Resolve arbitrary guest values without translating colors, icons or painters.
//! Only state names and property keys cross the bridge as UTF-16 strings.
use super::super::super::{
    http::{char_array_from_slice, units},
    object::RootedGcExt,
};
use super::super::*;
use unjw_swing::{
    controls::JComponent,
    defaults::{UIDefaults, Value},
    plaf::nimbus::{NimbusStyle, State},
};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn overrides<T: 'static>(
    mut c: Caller<'_, T>,
    table: Obj,
    component: Obj,
    prefix: Rooted<ArrayRef>,
    key: Rooted<ArrayRef>,
    forced: Option<Rooted<ArrayRef>>,
    state: i32,
    callback: Option<Func>,
) -> Result<Obj> {
    let callback = callback
        .ok_or_else(|| wasmtime::Error::msg("missing Nimbus override lookup"))?
        .typed::<(i32, Obj, Obj, Obj, Obj), Obj>(&c)?;
    let property = String::from_utf16_lossy(&units(&mut c, &key)?);
    let name = String::from_utf16_lossy(&units(&mut c, &prefix)?);
    let forced = match forced {
        Some(v) => Some(String::from_utf16_lossy(&units(&mut c, &v)?)),
        None => None,
    };
    let mut defaults = UIDefaults::default();
    // Merge application keys and local keys before ranking matching states.
    // UIManager's local layer enumerates developer entries; standard Nimbus
    // defaults are supplied separately by the native palette.
    let application = callback.call(&mut c, (5, table, component, None, None))?;
    let layers = [table, application];
    let call = |c: &mut Caller<'_, T>, op: i32, iterator: Obj, key: Option<&str>| -> Result<Obj> {
        let arg = if let Some(key) = key {
            Some(
                char_array_from_slice(&mut *c, &prefix, &key.encode_utf16().collect::<Vec<_>>())?
                    .to_eqref(),
            )
        } else {
            None
        };
        for layer in layers.into_iter().flatten() {
            if op == 3
                && callback
                    .call(&mut *c, (4, Some(layer), component, None, arg))?
                    .is_none()
            {
                continue;
            }
            let value = callback.call(&mut *c, (op, Some(layer), component, iterator, arg))?;
            if op == 1 || op == 3 || value.is_some() {
                return Ok(value);
            }
        }
        Ok(None)
    };
    let names_key = format!("{name}.States");
    let mut active = forced;
    if let Some(names) = call(&mut c, 2, None, Some(&names_key))? {
        let arr = names.to_anyref().unwrap_rooted_array(&mut c)?;
        let names = String::from_utf16_lossy(&units(&mut c, &arr)?);
        let mut known = Vec::new();
        let mut matching = Vec::new();
        for key in names.split(',').map(str::trim).take(32) {
            let matches = if let Some(mask) = State::standard(key) {
                state as u32 & mask != 0
            } else {
                let qualified = format!("{name}.{key}");
                if call(&mut c, 4, None, Some(&qualified))?.is_none() {
                    continue;
                }
                active.is_none() && call(&mut c, 3, None, Some(&qualified))?.is_some()
            };
            known.push(key);
            if matches {
                matching.push(key);
            }
        }
        if !known.is_empty() {
            defaults.put(&names_key, Some(Value::Text(known.join(","))));
            active.get_or_insert_with(|| matching.join("+"));
        }
    }
    for layer in layers.into_iter().flatten() {
        let enumeration = callback.call(&mut c, (0, Some(layer), component, None, None))?;
        while let Some(value) = call(&mut c, 1, enumeration, None)? {
            let array = value.to_anyref().unwrap_rooted_array(&mut c)?;
            let key = String::from_utf16_lossy(&units(&mut c, &array)?);
            let Some(suffix) = key.strip_prefix(&name) else {
                continue;
            };
            if suffix.contains(':') || suffix.contains('"') || key == names_key {
                continue;
            }
            // Nimbus ranks whole states before checking the requested property.
            // Each fallback starts below the previous mask, so even a state
            // defining only other properties can change the next candidate.
            if suffix.strip_prefix('.') == Some(property.as_str()) || suffix.starts_with('[') {
                defaults.put(&key, Some(Value::Text(key.clone())));
            }
        }
    }
    let style = NimbusStyle::new(&name, &mut defaults);
    let mut widget = JComponent::default();
    if active.is_some() {
        widget.put_client_property("Nimbus.State".into(), active);
    }
    let mask = style.extended_state(
        &widget,
        &State {
            synth: state as u32,
            ..State::default()
        },
    );
    let Some(Value::Text(key)) = style.get(mask, &property) else {
        return Ok(None);
    };
    call(&mut c, 4, None, Some(key))
}
