use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    border::Insets,
    controls::Orientation,
    panes::{
        Dimension,
        split::{Side, SplitLayout},
    },
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;

#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    op: i32,
    info: Rooted<ArrayRef>,
    weight: f64,
    first: Object,
    second: Object,
    divider: Object,
    visible: Option<Func>,
    minimum: Option<Func>,
    preferred: Option<Func>,
    place: Option<Func>,
) -> Result<(i32, i32)> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing split pane callback"));
    let visible = f(visible)?.typed::<Object, i32>(&c)?;
    let minimum = f(minimum)?.typed::<Object, Object>(&c)?;
    let preferred = f(preferred)?.typed::<Object, Object>(&c)?;
    let place = f(place)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let mut values = [0; 11];
    for (i, n) in values.iter_mut().enumerate() {
        *n = info.get(&mut c, i as u32)?.unwrap_i32();
    }
    let [
        orientation,
        width,
        height,
        top,
        left,
        bottom,
        right,
        location,
        bar,
        w,
        h,
    ] = values;
    let horizontal = orientation == 1;
    let mut layout = SplitLayout {
        orientation: if horizontal {
            Orientation::Horizontal
        } else {
            Orientation::Vertical
        },
        size: Dimension::new(width, height),
        insets: Insets {
            top,
            left,
            bottom,
            right,
        },
        divider: if horizontal {
            Dimension::new(bar, 1)
        } else {
            Dimension::new(1, bar)
        },
        sides: [None, None],
        weight,
    };
    let measure = |c: &mut Caller<'_, T>, dim: Object| -> Result<Dimension> {
        let Some(dim) = dim else {
            return Ok(Dimension::default());
        };
        let obj = dim.unwrap_rooted_struct(&mut *c)?;
        Ok(Dimension::new(
            obj.payload_field(&mut *c, w as usize)?.unwrap_i32(),
            obj.payload_field(c, h as usize)?.unwrap_i32(),
        ))
    };
    for (i, child) in [first, second].into_iter().enumerate() {
        if child.is_none() {
            continue;
        }
        let mut side = Side {
            visible: visible.call(&mut c, child)? != 0,
            ..Default::default()
        };
        if side.visible {
            if op != 1 && (op != 2 || location < 0) {
                let dim = minimum.call(&mut c, child)?;
                side.minimum = measure(&mut c, dim)?;
            }
            if op == 1 || (op == 2 && location < 0) {
                let dim = preferred.call(&mut c, child)?;
                side.preferred = measure(&mut c, dim)?;
            }
        }
        layout.sides[i] = Some(side);
    }
    match op {
        0 | 1 => {
            let size = layout.measured(op == 1);
            Ok((size.width, size.height))
        }
        2 => {
            if width > 0 && height > 0 {
                let [a, d, b] = layout.bounds(location);
                for (child, rect, show) in [
                    (first, a, layout.sides[0].is_some_and(|v| v.visible)),
                    (divider, d, divider.is_some()),
                    (second, b, layout.sides[1].is_some_and(|v| v.visible)),
                ] {
                    if show {
                        place.call(&mut c, (child, rect.x, rect.y, rect.width, rect.height))?;
                    }
                }
            }
            Ok((0, 0))
        }
        _ => Ok(layout.limits()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    g: Object,
    info: Rooted<ArrayRef>,
    bg: Object,
    highlight: Object,
    shadow: Object,
    set: Option<Func>,
    rect: Option<Func>,
    line: Option<Func>,
) -> Result<()> {
    let f =
        |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing split border callback"));
    let set = f(set)?.typed::<(Object, Object), ()>(&c)?;
    let rect = f(rect)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let line = f(line)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let mut values = [0; 15];
    for (i, n) in values.iter_mut().enumerate() {
        *n = info.get(&mut c, i as u32)?.unwrap_i32();
    }
    let area = |i: usize| {
        (values[i] != 0).then(|| {
            unjw_swing::Rectangle::new(values[i + 1], values[i + 2], values[i + 3], values[i + 4])
        })
    };
    set.call(&mut c, (g, bg))?;
    rect.call(
        &mut c,
        (g, values[0], values[1], values[2] - 1, values[3] - 1),
    )?;
    let mut last = None;
    for (light, [x, y, u, v]) in
        unjw_swing::panes::split::border_lines(values[4] != 0, area(5), area(10))
    {
        if last != Some(light) {
            set.call(&mut c, (g, if light { highlight } else { shadow }))?;
            last = Some(light);
        }
        line.call(&mut c, (g, x, y, u, v))?;
    }
    Ok(())
}
