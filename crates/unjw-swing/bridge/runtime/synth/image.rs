//! XML resources stay relative to the application class supplied to load().
//! Decoding and drawing are performed by guest AWT through typed callbacks.
use super::*;
use unjw_swing::{
    border::Insets,
    plaf::nimbus::{ImageScalingHelper, PaintType},
};
pub(super) fn materialize(
    setting: Option<Setting>,
    parsed: &SynthLookAndFeel,
    paths: &Resources,
    base: Obj,
    send: &mut impl FnMut(Encoded, Obj, Obj) -> Result<Obj>,
) -> Result<Obj> {
    let mut icon = |id: usize| -> Result<Obj> {
        let name = paths
            .paths
            .borrow()
            .get(id)
            .cloned()
            .ok_or_else(|| wasmtime::Error::msg("unknown Synth image resource"))?;
        send(Encoded(10, Some(name), [0; 4]), None, base)
    };
    match setting {
        Some(Setting::Icon(id)) => icon(id),
        Some(Setting::Painter(id)) => {
            let Some(p) = parsed.painters.get(id) else {
                return Ok(None);
            };
            let image = icon(p.image)?;
            let src = p.source;
            let painter = send(
                Encoded(11, None, [src.top, src.left, src.bottom, src.right]),
                None,
                image,
            )?;
            let dst = p.destination;
            let flags = i32::from(p.center)
                | (i32::from(p.stretch) << 1)
                | (i32::from(p.paint_center) << 2);
            send(
                Encoded(12 + flags, None, [dst.top, dst.left, dst.bottom, dst.right]),
                None,
                painter,
            )
        }
        _ => match encode(setting) {
            Some(item) => send(item, None, None),
            None => Ok(None),
        },
    }
}
pub(in super::super) fn image<T: 'static>(
    mut c: Caller<'_, T>,
    data: Rooted<ArrayRef>,
    graphics: Obj,
    image: Obj,
    draw: Option<Func>,
) -> Result<()> {
    let draw = draw
        .ok_or_else(|| wasmtime::Error::msg("missing Synth image draw callback"))?
        .typed::<(Obj, Obj, i32, i32, i32, i32, i32, i32, i32, i32, Obj), i32>(&c)?;
    let mut params = [0; 15];
    for (index, value) in params.iter_mut().enumerate() {
        *value = data
            .get(&mut c, index as u32)?
            .i32()
            .ok_or_else(|| wasmtime::Error::msg("invalid Synth image parameters"))?;
    }
    let [st, sl, sb, sr, dt, dl, db, dr, flags, x, y, w, h, iw, ih] = params;
    if w <= 0 || h <= 0 || iw <= 0 || ih <= 0 {
        return Ok(());
    }
    let source = Insets {
        top: st,
        left: sl,
        bottom: sb,
        right: sr,
    };
    let dest = Insets {
        top: dt,
        left: dl,
        bottom: db,
        right: dr,
    };
    // Paint9Painter provides a complete mode and region mask. XML painters
    // instead encode center, stretch and include-center as three booleans.
    let explicit = flags & (1 << 16) != 0;
    let mode = if explicit {
        match (flags >> 10) & 3 {
            0 => PaintType::Center,
            1 => PaintType::Tile,
            2 => PaintType::Paint9Stretch,
            _ => PaintType::Paint9Tile,
        }
    } else if flags & 1 != 0 {
        PaintType::Center
    } else if flags & 2 != 0 {
        PaintType::Paint9Stretch
    } else {
        PaintType::Paint9Tile
    };
    let mask = if explicit {
        (flags & 1023) as u16
    } else {
        ImageScalingHelper::PAINT_ALL
            | if flags & 4 == 0 {
                ImageScalingHelper::PAINT_CENTER
            } else {
                0
            }
    };
    let mut result = Ok(());
    ImageScalingHelper::paint(
        Dimension::new(iw, ih),
        Rectangle::new(x, y, w, h),
        source,
        dest,
        mode,
        mask,
        |s, d| {
            if result.is_ok() {
                result = draw
                    .call(
                        &mut c,
                        (
                            graphics,
                            image,
                            d.x,
                            d.y,
                            d.x.wrapping_add(d.width),
                            d.y.wrapping_add(d.height),
                            s.x,
                            s.y,
                            s.x.wrapping_add(s.width),
                            s.y.wrapping_add(s.height),
                            None,
                        ),
                    )
                    .map(|_| ());
            }
        },
    );
    result
}
