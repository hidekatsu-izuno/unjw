//! Chooser panel arrays and calls to application-defined panels.
use super::super::object::RootedGcExt;
use super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn element<T: 'static>(
    caller: &mut Caller<'_, T>,
    array: &Rooted<ArrayRef>,
    index: u32,
) -> Result<Object> {
    match array.get(&mut *caller, index)?.anyref().flatten() {
        None => Ok(None),
        Some(v) => v.rooted_eqref(caller),
    }
}
pub(super) fn panels<T: 'static>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    op: i32,
    panel: Object,
) -> Result<Object> {
    let mut values = Vec::new();
    let mut removed = false;
    for i in 0..array.len(&caller)? {
        if op == 2 && !removed {
            let existing = element(&mut caller, &array, i)?;
            removed = match (existing, panel) {
                (None, None) => true,
                (Some(a), Some(b)) => Rooted::ref_eq(&caller, &a, &b)?,
                _ => false,
            };
            if removed {
                continue;
            }
        }
        let mut value = array.get(&mut caller, i)?;
        value.ensure_rooted(&mut caller)?;
        values.push(value);
    }
    if op == 2 && !removed {
        return Ok(None);
    }
    if op == 1 {
        values.push(Val::AnyRef(panel.map(|o| o.to_anyref().into())));
    }
    let ty = array.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    Ok(Some(
        ArrayRef::new_fixed(&mut caller, &pre, &values)?.to_eqref(),
    ))
}
pub(super) fn notify<T: 'static>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    chooser: Object,
    action: Option<Func>,
) -> Result<()> {
    let action = action.ok_or_else(|| wasmtime::Error::msg("missing chooser callback"))?;
    if chooser.is_some() {
        let invoke = action.typed::<(Object, Object), ()>(&caller)?;
        for i in 0..array.len(&caller)? {
            let panel = element(&mut caller, &array, i)?;
            invoke.call(&mut caller, (panel, chooser))?;
        }
    } else {
        let invoke = action.typed::<Object, ()>(&caller)?;
        for i in 0..array.len(&caller)? {
            let panel = element(&mut caller, &array, i)?;
            if panel.is_some() {
                invoke.call(&mut caller, panel)?
            }
        }
    }
    Ok(())
}

pub(super) fn preview_size(w: i32, h: i32) -> (i32, i32) {
    let d = unjw_swing::colorchooser::DefaultPreviewPanel::measured_size(w, h);
    (d.width, d.height)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn preview<T: 'static>(
    mut caller: Caller<'_, T>,
    g: Object,
    sample: Object,
    w: i32,
    h: i32,
    tw: i32,
    th: i32,
    ascent: i32,
    ltr: i32,
    bg: Object,
    old: Object,
    current: Object,
    white: Object,
    black: Object,
    set: Option<Func>,
    fill: Option<Func>,
    label: Option<Func>,
) -> Result<()> {
    use unjw_swing::{Rectangle, colorchooser::DefaultPreviewPanel, panes::Dimension};
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing preview operation"));
    let set = callback(set)?.typed::<(Object, Object), ()>(&caller)?;
    let fill = callback(fill)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let label = callback(label)?.typed::<(Object, Object, i32, i32), ()>(&caller)?;
    let mut ops = Vec::with_capacity(22);
    DefaultPreviewPanel::draw(
        Rectangle::new(0, 0, w, h),
        Dimension::new(tw, th),
        ltr != 0,
        [bg, old, current, white, black],
        |text, color, r| ops.push((text, color, r)),
    );
    for (text, color, r) in ops {
        set.call(&mut caller, (g, color))?;
        if text {
            label.call(&mut caller, (g, sample, r.x, r.y + ascent))?;
        } else {
            fill.call(&mut caller, (g, r.x, r.y, r.width, r.height))?;
        }
    }
    Ok(())
}
