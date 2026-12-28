//! Stroke the private Path2D snapshot created by BasicStroke.
use super::*;
use skia_rs::path::{
    PathElement, StrokeCap, StrokeError, StrokeJoin, StrokeParams, StrokeRec, make_dash,
    stroke_to_fill_bounded,
};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PathStroke.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         width: f32,
         cap: i32,
         join: i32,
         miter_limit: f32,
         dash: Option<GuestArray>,
         phase: f32|
         -> Result<i32> {
            let params = StrokeParams {
                width,
                cap: match cap {
                    1 => StrokeCap::Round,
                    2 => StrokeCap::Square,
                    _ => StrokeCap::Butt,
                },
                join: match join {
                    1 => StrokeJoin::Round,
                    2 => StrokeJoin::Bevel,
                    _ => StrokeJoin::Miter,
                },
                miter_limit,
            };
            // Skia strokes in f32. Keep a translated path near zero when an
            // ulp at its origin would consume a significant part of the pen.
            let (mut path, [dx, dy]) = {
                let source = get::<Mutex<Path>, _>(&c, &h)?;
                let source = source.lock_unpoisoned();
                let [dx, dy] = source.commands.first().map_or([0, 0], |first| {
                    first.points[0].map(|v| {
                        if v.abs() * f32::EPSILON as f64 > width as f64 / 8.0 {
                            -v as i32
                        } else {
                            0
                        }
                    })
                });
                (source.draw_path(dx, dy), [dx, dy])
            };
            // A thin pen can be magnified by the transform applied after
            // stroking. Flatten curves to a fraction of the pen width.
            let resolution = width.recip().clamp(8., 1e5);
            if let Some(array) = dash {
                let mut intervals = vec![0.; array.len(&mut c)? as usize];
                array.copy_f32_range_to_slice(&mut c, 0, &mut intervals)?;
                if intervals.len() % 2 != 0 {
                    intervals.extend_from_within(..);
                }
                let Some(dashed) = make_dash(intervals, phase).and_then(|d| {
                    d.filter_path_culled(&path, &mut StrokeRec::Stroke(width), None, resolution)
                }) else {
                    return Ok(1);
                };
                path = dashed;
            }
            let mut target = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned();
            target.rule = 1;
            target.commands.clear();
            let outline = match stroke_to_fill_bounded(&path, &params, resolution, 1 << 20) {
                Ok(outline) => outline,
                Err(StrokeError::NothingToStroke) => return Ok(0),
                Err(_) => return Ok(1),
            };
            // Skia's bounded stroker emits closed polygons, including for round caps.
            for element in &outline {
                let (kind, point) = match element {
                    PathElement::Move(p) => (0, [p.x as f64 - dx as f64, p.y as f64 - dy as f64]),
                    PathElement::Line(p) => (1, [p.x as f64 - dx as f64, p.y as f64 - dy as f64]),
                    PathElement::Close => (4, [0.; 2]),
                    _ => return Ok(1),
                };
                target.commands.push(Segment {
                    kind,
                    points: [point, [0.; 2], [0.; 2]],
                });
            }
            Ok(0)
        },
    )?;
    Ok(())
}
