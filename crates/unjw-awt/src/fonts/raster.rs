//! Stream runs of equal coverage to the Java surface compositor. The Java
//! image remains the owner of its raster, including shared subimage storage.
use super::drawing;
use super::*;

struct Mask {
    width: usize,
    pixels: Vec<u8>,
}

impl Mask {
    fn span(&self, start: usize) -> (i32, i32, i32, i32, i32) {
        let Some(offset) = self
            .pixels
            .get(start..)
            .and_then(|row| row.iter().position(|&a| a != 0))
        else {
            return (0, 0, 0, 0, 0);
        };
        let pos = start + offset;
        let x = pos % self.width;
        let y = pos / self.width;
        let alpha = self.pixels[pos];
        let row = &self.pixels[pos..(y + 1) * self.width];
        let len = row.iter().position(|&a| a != alpha).unwrap_or(row.len());
        (
            x as i32,
            y as i32,
            len as i32,
            alpha as i32,
            (pos + len) as i32,
        )
    }
}

fn mask<T>(
    c: &mut Caller<'_, T>,
    width: i32,
    height: i32,
    bytes: Option<Vec<u8>>,
) -> Result<Option<Handle>> {
    let Some(pixels) = bytes else { return Ok(None) };
    if width <= 0
        || height <= 0
        || width.checked_mul(height).map(|n| n as usize) != Some(pixels.len())
    {
        return Ok(None);
    }
    ExternRef::new(
        c,
        Mask {
            width: width as usize,
            pixels,
        },
    )
    .map(Some)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsPath.name(),
        |mut c: Caller<'_, T>,
         width: i32,
         height: i32,
         tx: Option<Handle>,
         flags: i32,
         handle: Handle,
         dx: i32,
         dy: i32,
         fill: i32|
         -> Result<Option<Handle>> {
            use skia_rs::prelude::Style;
            let shape = get::<clip::Clip, _>(&c, &handle)?;
            // Cancel large translations before narrowing coordinates to
            // Skia floats, otherwise adjacent edges may coincide.
            let matrix = affine::load(&c, tx)?;
            let device = matrix.filter(|m| {
                m[4].abs().max(m[5].abs()) >= 1_048_576.
                    || (fill == 0 && flags & 1 == 0 && m[1] == 0. && m[2] == 0.
                        && m[0].abs().max(m[3].abs()) < 1. && m[0] * m[3] != 0.)
            });
            let pixels = drawing::mask(
                width,
                height,
                if device.is_some() { None } else { matrix },
                flags & 1 != 0,
                |canvas, paint| {
                    if shape.vertices.len() < 2 {
                        return;
                    }
                    if fill == 0 && flags & 1 == 0 && matrix.is_none()
                        && drawing::ellipse_outline(canvas, paint, shape, dx, dy)
                    {
                        return;
                    }
                    let path = match device {
                        Some(m) => shape.device_path(m, dx, dy),
                        None => shape.draw_path(dx, dy),
                    };
                    if fill == 0 {
                        paint.set_style(Style::Stroke);
                    }
                    canvas.draw_path(&path, paint);
                },
            );
            mask(&mut c, width, height, pixels)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsCurve.name(),
        |mut c: Caller<'_, T>,
         width: i32,
         height: i32,
         transform: Option<Handle>,
         flags: i32,
         op: i32,
         x: i32,
         y: i32,
         w: i32,
         h: i32,
         a: i32,
         b: i32| {
            use skia_rs::prelude::{Rect, Style};
            let fill = op & 1 != 0;
            let matrix = affine::load(&c, transform)?;
            let pixels = drawing::mask(
                width,
                height,
                matrix,
                flags & 1 != 0,
                |canvas, paint| {
                    if op == 2 && flags & 1 == 0 && matrix.is_none()
                        && w >= 0 && h >= 0 && w.min(h) <= 1
                    {
                        canvas.draw_rect(
                            &Rect::from_xywh(x as f32, y as f32, w as f32 + 1., h as f32 + 1.),
                            paint,
                        );
                        return;
                    }
                    if w <= 0 || h <= 0 {
                        return;
                    }
                    if !fill {
                        paint.set_style(Style::Stroke);
                    }
                    let shift = if fill { 0. } else { 0.5 };
                    let r = Rect::from_xywh(x as f32 + shift, y as f32 + shift, w as f32, h as f32);
                    if op < 2 {
                        // Java angles increase counterclockwise in screen space.
                        canvas.draw_arc(
                            &r,
                            -((a % 360) as f32),
                            -(b.clamp(-360, 360) as f32),
                            fill,
                            paint,
                        );
                    } else {
                        canvas.draw_round_rect(
                            &r,
                            a.saturating_abs().min(w) as f32 / 2.,
                            b.saturating_abs().min(h) as f32 / 2.,
                            paint,
                        );
                    }
                },
            );
            mask(&mut c, width, height, pixels)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsPolygon.name(),
        |mut c: Caller<'_, T>,
         width: i32,
         height: i32,
         transform: Option<Handle>,
         flags: i32,
         kind: i32,
         xs: GuestArray,
         ys: GuestArray,
         n: i32,
         dx: i32,
         dy: i32| {
            use skia_rs::prelude::{FillType, PathBuilder, Style};
            let mut path = PathBuilder::with_fill_type(FillType::EvenOdd);
            let mut x = [0; 1024];
            let mut y = [0; 1024];
            // Integer outlines use the same endpoint and tie rules as
            // drawLine. Composite the union once, even at shared vertices.
            let integer_outline = kind != 2 && transform.is_none() && flags & 1 == 0;
            let mut coverage = if integer_outline {
                let Some(len) = width.checked_mul(height)
                    .filter(|&n| width > 0 && height > 0 && n <= 64 * 1024 * 1024)
                else { return Ok(None) };
                Some(vec![0; len as usize])
            } else {
                None
            };
            let mut first = None;
            let mut previous = None;
            let mut offset = 0;
            while offset < n {
                let count = (n - offset).min(x.len() as i32) as usize;
                xs.copy_i32_range_to_slice(&mut c, offset as u32, &mut x[..count])?;
                ys.copy_i32_range_to_slice(&mut c, offset as u32, &mut y[..count])?;
                for i in 0..count {
                    if let Some(pixels) = coverage.as_mut() {
                        let point = (x[i].wrapping_add(dx), y[i].wrapping_add(dy));
                        first.get_or_insert(point);
                        if let Some(start) = previous.replace(point) {
                            drawing::polygon_edge(pixels, width, height, start, point);
                        }
                        continue;
                    }
                    let shift = if kind == 2 { 0. } else { 0.5 };
                    let px = x[i].wrapping_add(dx) as f32 + shift;
                    let py = y[i].wrapping_add(dy) as f32 + shift;
                    if offset == 0 && i == 0 {
                        path.move_to(px, py);
                    } else {
                        path.line_to(px, py);
                    }
                }
                offset += count as i32;
            }
            if kind != 0 {
                path.close();
            }
            if let Some(mut pixels) = coverage {
                if let (1, Some(start), Some(end)) = (kind, previous, first) {
                    drawing::polygon_edge(&mut pixels, width, height, start, end);
                }
                return mask(&mut c, width, height, Some(pixels));
            }
            let pixels = drawing::mask(
                width,
                height,
                affine::load(&c, transform)?,
                flags & 1 != 0,
                |canvas, paint| {
                    if kind != 2 {
                        paint.set_style(Style::Stroke);
                    }
                    canvas.draw_path(&path.build(), paint);
                },
            );
            mask(&mut c, width, height, pixels)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsShape.name(),
        |mut c: Caller<'_, T>,
         width: i32,
         height: i32,
         transform: Option<Handle>,
         flags: i32,
         op: i32,
         x: i32,
         y: i32,
         a: i32,
         b: i32| {
            let matrix = affine::load(&c, transform)?;
            mask(
                &mut c,
                width,
                height,
                drawing::shape(width, height, matrix, flags & 1 != 0, op, [x, y, a, b]),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsGlyphs.name(),
        |mut c: Caller<'_, T>,
         width: i32,
         height: i32,
         transform: Option<Handle>,
         flags: i32,
         h: Handle,
         size: f32,
         vector: Option<Handle>,
         text: Option<GuestArray>,
         x: f32,
         y: f32| {
            let face = get::<Arc<Face>, _>(&c, &h)?.clone();
            let pixels = if let Some(vector) = vector {
                let run = vector::read(&c, &vector)?;
                if let Some((matrix, glyphs)) = run.rotated(x, y) {
                    let combined = affine::load(&c, transform)?
                        .map_or(matrix, |outer| affine::multiply(outer, matrix));
                    drawing::glyphs(
                        width, height, Some(combined), flags & 2 != 0, &face,
                        run.size, glyphs, 0., 0.,
                    )
                } else if run.transformed() || run.has_font_matrix() {
                    let path = run.geometry(-1, false, x, y, true).draw_path(0, 0);
                    drawing::mask(
                        width,
                        height,
                        affine::load(&c, transform)?,
                        flags & 2 != 0,
                        |canvas, paint| {
                            canvas.draw_path(&path, paint);
                        },
                    )
                } else {
                    drawing::glyphs(
                        width,
                        height,
                        affine::load(&c, transform)?,
                        flags & 2 != 0,
                        &face,
                        run.size,
                        &run.glyphs,
                        x,
                        y,
                    )
                }
            } else {
                let units =
                    unjw_host_wasmtime::units(&mut c, &text.context("missing glyph input")?)?;
                let (mut glyphs, _, _) = face.layout(&units, size);
                let mut advances = face.advances(size, flags & 4 != 0);
                let mut shift = 0.;
                for glyph in &mut glyphs {
                    glyph.x += shift;
                    shift += advances.adjust(glyph.id, glyph.advance) - glyph.advance;
                }
                drawing::glyphs(
                    width,
                    height,
                    affine::load(&c, transform)?,
                    flags & 2 != 0,
                    &face,
                    size,
                    &glyphs,
                    x,
                    y,
                )
            };
            mask(&mut c, width, height, pixels)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsSpan.name(),
        |c: Caller<'_, T>, h: Handle, start: i32| -> Result<_> {
            Ok(get::<Mask, _>(&c, &h)?.span(start as usize))
        },
    )?;
    Ok(())
}
