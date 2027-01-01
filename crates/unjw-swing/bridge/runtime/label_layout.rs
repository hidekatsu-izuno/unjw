use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{Rectangle, utilities::LabelPlacement};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut caller: Caller<'_, T>,
    data: Rooted<ArrayRef>,
    fm: Object,
    mut text: Object,
    dots: Object,
    chars: Rooted<ArrayRef>,
    view: Object,
    icon: Object,
    label: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    width: Option<Func>,
    height: Option<Func>,
    advance: Option<Func>,
    prefix: Option<Func>,
) -> Result<Object> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing label callback"));
    let width = required(width)?.typed::<(Object, Object), i32>(&caller)?;
    let height = required(height)?.typed::<Object, i32>(&caller)?;
    let advance = required(advance)?.typed::<(Object, i32), i32>(&caller)?;
    let prefix = required(prefix)?.typed::<(Object, i32), Object>(&caller)?;
    let mut args = [0; 12];
    for (i, a) in args.iter_mut().enumerate() {
        *a = data
            .get(&mut caller, i as u32)?
            .i32()
            .ok_or_else(|| wasmtime::Error::msg("invalid label parameter"))?;
    }
    let [
        va,
        ha,
        vt,
        ht,
        gap,
        orientation,
        has_icon,
        iw,
        ih,
        html,
        preferred,
        wrapped_height,
    ] = args;
    let units = super::super::http::units(&mut caller, &chars)?;
    let gap = if units.is_empty() || has_icon == 0 {
        0
    } else {
        gap
    };
    let placement = LabelPlacement::from_constants(
        va,
        ha,
        vt,
        ht,
        gap,
        (orientation != 0).then_some(orientation > 0),
    );
    let mut read = |obj: Object| -> Result<Rectangle> {
        let rect = obj
            .ok_or_else(|| wasmtime::Error::msg("missing label rectangle"))?
            .unwrap_rooted_struct(&mut caller)?;
        let mut coord = |index: i32| {
            rect.payload_field(&mut caller, index as usize)?
                .i32()
                .ok_or_else(|| wasmtime::Error::msg("invalid label rectangle"))
        };
        Ok(Rectangle::new(coord(x)?, coord(y)?, coord(w)?, coord(h)?))
    };
    let view = read(view)?;
    let mut image = read(icon)?;
    image.width = iw;
    image.height = ih;
    let mut t = Rectangle::default();
    if !units.is_empty() && html != 0 {
        t.width = placement.available(view.width, iw).min(preferred);
        t.height = wrapped_height;
    } else if !units.is_empty() {
        let available = placement.available(view.width, iw);
        t.width = width.call(&mut caller, (fm, text))?;
        if t.width > available {
            let ellipsis = width.call(&mut caller, (fm, dots))?;
            let count = placement.clip_units(&units, available, ellipsis, |u| {
                advance.call(&mut caller, (fm, i32::from(u)))
            })?;
            text = if count == 0 {
                dots
            } else {
                prefix.call(&mut caller, (text, count as i32))?
            };
            t.width = width.call(&mut caller, (fm, text))?;
        }
        t.height = height.call(&mut caller, fm)?;
    }
    placement.position(view, &mut image, &mut t, 0);
    for (obj, bounds) in [(icon, image), (label, t)] {
        let target = obj
            .ok_or_else(|| wasmtime::Error::msg("missing label rectangle"))?
            .unwrap_rooted_struct(&mut caller)?;
        for (slot, value) in [
            (x, bounds.x),
            (y, bounds.y),
            (w, bounds.width),
            (h, bounds.height),
        ] {
            target.set_payload_field(&mut caller, slot as usize, Val::I32(value))?;
        }
    }
    Ok(text)
}
