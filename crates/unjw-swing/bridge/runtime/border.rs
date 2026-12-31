//! Public AWT operations and application-supplied borders.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    Rectangle,
    border::{Insets, LineBorder},
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDashPattern.name(),
        unjw_swing::border::dash_pattern,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingStrokeBounds.name(),
        unjw_swing::border::stroke_bounds,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTitleGeometry.name(),
        title_geometry,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingScrollBorder.name(),
        scroll_border::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingLoweredBorder.name(), lowered::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingRelief.name(), relief::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingMatte.name(), matte::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingTile.name(), tile::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingLinePaint.name(), line::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCompoundEdge.name(), compound::<T>)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn scroll_border<T: 'static>(
    mut c: Caller<'_, T>,
    g: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    row: i32,
    column: i32,
    shadow: Object,
    highlight: Object,
    control: Object,
    set: Option<Func>,
    rect: Option<Func>,
    line: Option<Func>,
) -> Result<()> {
    use unjw_swing::plaf::metal::ScrollPaneBorder;
    let set = callback(set)?.typed::<(Object, Object), ()>(&c)?;
    let rect = callback(rect)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let line = callback(line)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    for (i, [a, b, u, v]) in ScrollPaneBorder::strokes(Rectangle::new(x, y, w, h), row, column)
        .into_iter()
        .enumerate()
    {
        match i {
            0 => set.call(&mut c, (g, shadow))?,
            1 => set.call(&mut c, (g, highlight))?,
            3 => set.call(&mut c, (g, control))?,
            _ => (),
        }
        let draw = if i == 0 { &rect } else { &line };
        draw.call(&mut c, (g, a, b, u, v))?;
    }
    Ok(())
}
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing Swing border callback"))
}
#[allow(clippy::too_many_arguments)]
fn line<T: 'static>(
    mut caller: Caller<'_, T>,
    g: Object,
    color: Object,
    thickness: i32,
    rounded: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    path: Object,
    outer: Object,
    inner: Object,
    shape: Option<Func>,
    append: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
    fill: Option<Func>,
) -> Result<()> {
    if thickness <= 0 {
        return Ok(());
    }
    let border = LineBorder {
        thickness,
        rounded: rounded != 0,
        color: 0,
    };
    let shape = callback(shape)?.typed::<(Object, f32, f32, f32, f32, f32, f32), ()>(&caller)?;
    let append = callback(append)?.typed::<(Object, Object, i32), ()>(&caller)?;
    let get = callback(get)?.typed::<Object, Object>(&caller)?;
    let set = callback(set)?.typed::<(Object, Object), ()>(&caller)?;
    let fill = callback(fill)?.typed::<(Object, Object), ()>(&caller)?;
    for (obj, [a, b, c, d, e, f]) in [outer, inner]
        .into_iter()
        .zip(border.contours(Rectangle::new(x, y, w, h)))
    {
        shape.call(&mut caller, (obj, a, b, c, d, e, f))?;
        append.call(&mut caller, (path, obj, 0))?;
    }
    let saved = get.call(&mut caller, g)?;
    set.call(&mut caller, (g, color))?;
    fill.call(&mut caller, (g, path))?;
    set.call(&mut caller, (g, saved))
}
#[allow(clippy::too_many_arguments)]
fn compound<T: 'static>(
    mut caller: Caller<'_, T>,
    outer: Object,
    inner: Object,
    component: Object,
    graphics: Object,
    out: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    read: Option<Func>,
    draw: Option<Func>,
) -> Result<()> {
    let get = callback(read)?.typed::<(Object, Object), Object>(&caller)?;
    let paint =
        callback(draw)?.typed::<(Object, Object, Object, i32, i32, i32, i32), ()>(&caller)?;
    let mut bounds = Rectangle::new(x, y, w, h);
    let mut edges = Insets::default();
    let slots = [top, left, bottom, right];
    let write = |caller: &mut Caller<'_, T>, edges: Insets| -> Result<()> {
        if let Some(target) = out {
            let target = target.unwrap_rooted_struct(&mut *caller)?;
            for (slot, v) in
                slots
                    .into_iter()
                    .zip([edges.top, edges.left, edges.bottom, edges.right])
            {
                target.set_payload_field(&mut *caller, slot as usize, Val::I32(v))?;
            }
        }
        Ok(())
    };
    write(&mut caller, edges)?;
    for (index, border) in [outer, inner].into_iter().enumerate() {
        if border.is_none() {
            continue;
        }
        if out.is_none() {
            paint.call(
                &mut caller,
                (
                    border,
                    component,
                    graphics,
                    bounds.x,
                    bounds.y,
                    bounds.width,
                    bounds.height,
                ),
            )?;
            if index == 1 {
                break;
            }
        }
        let value = get
            .call(&mut caller, (border, component))?
            .ok_or_else(|| wasmtime::Error::msg("null border insets"))?
            .unwrap_rooted_struct(&mut caller)?;
        let mut read = |slot: i32| -> Result<i32> {
            Ok(value
                .payload_field(&mut caller, slot as usize)?
                .unwrap_i32())
        };
        let padding = Insets {
            top: read(top)?,
            left: read(left)?,
            bottom: read(bottom)?,
            right: read(right)?,
        };
        if out.is_none() {
            bounds = padding.interior(bounds)
        } else {
            edges = edges + padding;
            write(&mut caller, edges)?;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn matte<T: 'static>(
    mut caller: Caller<'_, T>,
    graphics: Object,
    color: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    get: Option<Func>,
    set: Option<Func>,
    fill: Option<Func>,
) -> Result<()> {
    use unjw_swing::border::matte_edges;
    let saved = callback(get)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, graphics)?;
    let set = callback(set)?.typed::<(Object, Object), ()>(&caller)?;
    let fill = callback(fill)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    set.call(&mut caller, (graphics, color))?;
    for r in matte_edges(
        Rectangle::new(x, y, w, h),
        Insets {
            top,
            left,
            bottom,
            right,
        },
    ) {
        fill.call(&mut caller, (graphics, r.x, r.y, r.width, r.height))?;
    }
    set.call(&mut caller, (graphics, saved))
}
#[allow(clippy::too_many_arguments)]
fn tile<T: 'static>(
    mut caller: Caller<'_, T>,
    g: Object,
    component: Object,
    icon: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    tw: i32,
    th: i32,
    clip: Option<Func>,
    draw: Option<Func>,
    dispose: Option<Func>,
) -> Result<()> {
    use unjw_swing::border::{matte_edges, tile_origins};
    let clip = callback(clip)?.typed::<(Object, i32, i32, i32, i32), Object>(&caller)?;
    let draw = callback(draw)?.typed::<(Object, Object, Object, i32, i32), ()>(&caller)?;
    let dispose = callback(dispose)?.typed::<Object, ()>(&caller)?;
    for r in matte_edges(
        Rectangle::new(0, 0, w, h),
        Insets {
            top,
            left,
            bottom,
            right,
        },
    ) {
        let sub = clip.call(
            &mut caller,
            (
                g,
                x.wrapping_add(r.x),
                y.wrapping_add(r.y),
                r.width,
                r.height,
            ),
        )?;
        for (a, b) in tile_origins(r, tw, th) {
            draw.call(&mut caller, (icon, component, sub, a, b))?;
        }
        dispose.call(&mut caller, sub)?;
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn relief<T: 'static>(
    mut caller: Caller<'_, T>,
    kind: i32,
    lowered: i32,
    graphics: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    a: Object,
    b: Object,
    c: Object,
    d: Object,
    get: Option<Func>,
    set: Option<Func>,
    line: Option<Func>,
) -> Result<()> {
    use unjw_swing::border::{Relief, relief_lines};
    let kind = match kind {
        0 => Relief::Bevel,
        1 => Relief::Soft,
        _ => Relief::Etched,
    };
    let saved = callback(get)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, graphics)?;
    let set = callback(set)?.typed::<(Object, Object), ()>(&caller)?;
    let line = callback(line)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let mut previous = None;
    for (index, x, y, u, v) in relief_lines(kind, lowered != 1, Rectangle::new(x, y, w, h)) {
        if previous != Some(index) {
            set.call(&mut caller, (graphics, [a, b, c, d][index]))?;
            previous = Some(index);
        }
        line.call(&mut caller, (graphics, x, y, u, v))?;
    }
    if kind != Relief::Etched {
        set.call(&mut caller, (graphics, saved))?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn title_geometry(
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    nested: i32,
    position: i32,
    justification: i32,
    ltr: i32,
    tw: i32,
    th: i32,
    ascent: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    paint: i32,
) -> (i32, i32, i32, i32, i32, i32, i32, i32) {
    use unjw_swing::border::{Justification, TitleMetrics, TitlePosition};
    let metrics = TitleMetrics {
        inner: Insets {
            top,
            left,
            bottom,
            right,
        },
        nested: nested != 0,
        has_title: th >= 0,
        position: TitlePosition::from_swing(position).unwrap_or(TitlePosition::Top),
        justification: Justification::from_swing(justification).unwrap_or(Justification::Leading),
        left_to_right: ltr != 0,
        text_size: (tw, th),
    };
    if paint != 0 {
        let (b, t) = metrics.layout(Rectangle::new(x, y, width, height));
        (b.x, b.y, b.width, b.height, t.x, t.y, t.width, t.height)
    } else {
        let i = metrics.insets();
        let min = metrics.minimum_size();
        (
            i.top,
            i.left,
            i.bottom,
            i.right,
            min.width,
            min.height,
            metrics.baseline(height, ascent),
            i32::from(metrics.position.constant_ascent()),
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn lowered<T: 'static>(
    mut caller: Caller<'_, T>,
    graphics: Object,
    background: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    image: Object,
    pixels: Rooted<ArrayRef>,
    upload: Option<Func>,
    draw: Option<Func>,
) -> Result<()> {
    use unjw_swing::plaf::nimbus::LoweredBorder;
    const SIZE: i32 = LoweredBorder::SIDE;
    let painter = LoweredBorder {
        background: background as u32,
    };
    for (i, pixel) in painter.shadow_pixels().into_iter().enumerate() {
        pixels.set(&mut caller, i as u32, Val::I32(pixel as i32))?;
    }
    callback(upload)?
        .typed::<(Object, i32, i32, i32, i32, Rooted<ArrayRef>, i32, i32), ()>(&caller)?
        .call(&mut caller, (image, 0, 0, SIZE, SIZE, pixels, 0, SIZE))?;
    let draw = callback(draw)?.typed::<(
        Object,
        Object,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        Object,
    ), i32>(&caller)?;
    let mut parts = Vec::with_capacity(9);
    LoweredBorder::sections(Rectangle::new(x, y, width, height), |src, dst| {
        parts.push((src, dst))
    });
    for (s, d) in parts {
        draw.call(
            &mut caller,
            (
                graphics,
                image,
                d.x,
                d.y,
                d.x.wrapping_add(d.width),
                d.y.wrapping_add(d.height),
                s.x,
                s.y,
                s.x + s.width,
                s.y + s.height,
                None,
            ),
        )?;
    }
    Ok(())
}
