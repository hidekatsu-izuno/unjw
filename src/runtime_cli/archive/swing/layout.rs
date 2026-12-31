//! Store each child's measured dimensions and alignments in the guest's
//! invalidatable cache. References never outlive the layout call.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Axis, BoxLayout, LayoutChild, OverlayLayout, SizeRequirements, border::Insets, panes::Dimension,
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing layout callback"))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn measure<T: 'static>(
    mut caller: Caller<'_, T>,
    target: Object,
    cache: Rooted<ArrayRef>,
    axis: i32,
    width: i32,
    height: i32,
    component: Option<Func>,
    visible: Option<Func>,
    minimum: Option<Func>,
    preferred: Option<Func>,
    maximum: Option<Func>,
    align_x: Option<Func>,
    align_y: Option<Func>,
) -> Result<()> {
    let component = callback(component)?.typed::<(Object, i32), Object>(&caller)?;
    let visible = callback(visible)?.typed::<Object, i32>(&caller)?;
    let size = |f| callback(f)?.typed::<Object, Object>(&caller);
    let sizes = [size(minimum)?, size(preferred)?, size(maximum)?];
    let x = callback(align_x)?.typed::<Object, f32>(&caller)?;
    let y = callback(align_y)?.typed::<Object, f32>(&caller)?;
    for i in 0..cache.len(&caller)? / 8 {
        let child = component.call(&mut caller, (target, i as i32))?;
        let request = unjw_swing::layout_child(
            &mut caller,
            child,
            axis < 0,
            |c, v| Ok::<_, wasmtime::Error>(visible.call(c, v)? != 0),
            |c, v, k| {
                let d = sizes[k]
                    .call(&mut *c, v)?
                    .ok_or_else(|| wasmtime::Error::msg("missing layout dimension"))?
                    .unwrap_rooted_struct(&mut *c)?;
                Ok(Dimension::new(
                    d.payload_field(&mut *c, width as usize)?.unwrap_i32(),
                    d.payload_field(c, height as usize)?.unwrap_i32(),
                ))
            },
            |c, v, vertical| if vertical { y.call(c, v) } else { x.call(c, v) },
        )?;
        for (offset, r) in [(0, request.x), (4, request.y)] {
            for (j, n) in [
                r.minimum,
                r.preferred,
                r.maximum,
                r.alignment.to_bits() as i32,
            ]
            .into_iter()
            .enumerate()
            {
                cache.set(&mut caller, 8 * i + offset + j as u32, Val::I32(n))?;
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply<T: 'static>(
    mut caller: Caller<'_, T>,
    target: Object,
    cache: Rooted<ArrayRef>,
    axis: i32,
    op: i32,
    horizontal: i32,
    ltr: i32,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    width: i32,
    height: i32,
    component: Option<Func>,
    bounds: Option<Func>,
) -> Result<(i32, i32)> {
    let mut children = Vec::new();
    for i in 0..cache.len(&caller)? / 8 {
        let mut read = |j: u32| -> Result<SizeRequirements> {
            let mut n =
                |k: u32| -> Result<i32> { Ok(cache.get(&mut caller, i * 8 + j + k)?.unwrap_i32()) };
            Ok(SizeRequirements::new(
                n(0)?,
                n(1)?,
                n(2)?,
                f32::from_bits(n(3)? as u32),
            ))
        };
        children.push(LayoutChild {
            x: read(0)?,
            y: read(4)?,
            visible: true,
        });
    }
    let requests = if axis < 0 {
        OverlayLayout.requests(&children)
    } else {
        BoxLayout {
            axis: match axis {
                0 => Axis::X,
                1 => Axis::Y,
                2 => Axis::Line,
                _ => Axis::Page,
            },
        }
        .requests(&children, horizontal != 0, ltr != 0)
    };
    let insets = Insets {
        top,
        left,
        bottom,
        right,
    };
    match op {
        0..=2 => {
            let size = requests.sizes(insets)[op as usize];
            Ok((size.width, size.height))
        }
        3 | 4 => Ok((
            (if op == 3 { requests.x } else { requests.y })
                .alignment
                .to_bits() as i32,
            0,
        )),
        _ => {
            let child = callback(component)?.typed::<(Object, i32), Object>(&caller)?;
            let bounds = callback(bounds)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
            for (index, r) in requests
                .layout(Dimension::new(width, height), insets)
                .into_iter()
                .enumerate()
            {
                let v = child.call(&mut caller, (target, index as i32))?;
                bounds.call(&mut caller, (v, r.x, r.y, r.width, r.height))?;
            }
            Ok((0, 0))
        }
    }
}

pub(super) fn filler(kind: i32, extent: i32) -> (i32, i32, i32, i32, i32, i32) {
    let child = match kind {
        0 => LayoutChild::horizontal_strut(extent),
        1 => LayoutChild::vertical_strut(extent),
        2 => LayoutChild::horizontal_glue(),
        3 => LayoutChild::vertical_glue(),
        _ => LayoutChild::glue(),
    };
    (
        child.x.minimum,
        child.y.minimum,
        child.x.preferred,
        child.y.preferred,
        child.x.maximum,
        child.y.maximum,
    )
}
