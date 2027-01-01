//! WasmGC adapters for ICC conversions.
use super::*;
pub(super) mod plan;
pub(super) mod profile;
use unjw::wasm::archive_runtime::image_storage::{LINEAR8, RGB8, XYZ8};
use unjw_image_color::{ColorPlan, GRAY, LINEAR, Layout, SRGB, XYZ};
pub(super) fn pixel(value: i32, kind: i32, store: i32) -> i32 {
    use unjw::wasm::archive_runtime::image_storage::BMP_LINEAR;
    if kind & BMP_LINEAR != 0 {
        return unjw_image_color::linear_bmp(value, kind & !BMP_LINEAR, store != 0);
    }
    let [alpha, r, g, b] = value.to_be_bytes();
    let space = match kind {
        XYZ8.. => XYZ,
        LINEAR8.. => LINEAR,
        _ => SRGB,
    };
    let (src, dst) = if store != 0 {
        (SRGB, space)
    } else {
        (space, SRGB)
    };
    let [r, g, b] = unjw_image_color::rgb8(src, dst, [r, g, b]);
    let a = if kind.wrapping_sub(RGB8) & 1 != 0 {
        alpha
    } else if store != 0 {
        0
    } else {
        255
    };
    i32::from_be_bytes([a, r, g, b])
}

fn read_layout<T>(
    c: &mut Caller<'_, T>,
    sizes: GuestArray,
    space: i32,
    flags: i32,
) -> Result<Option<Layout>> {
    let colors = if space == GRAY { 1 } else { 3 };
    let n = sizes.len(&*c)?;
    if n != colors + ((flags & 1) as u32) {
        return Ok(None);
    }
    let mut bits = [0; 4];
    for i in 0..n {
        let Val::I32(value) = sizes.get(&mut *c, i)? else {
            return Ok(None);
        };
        bits[i as usize] = value;
    }
    Ok(Layout::new(
        &bits[..n as usize],
        colors as usize,
        flags & 2 != 0,
    ))
}
fn apply<T>(
    mut c: Caller<'_, T>,
    input: GuestArray,
    output: GuestArray,
    plan: &ColorPlan,
) -> Result<i32> {
    let (source, target) = plan.channels();
    let width = input.len(&c)? / source;
    if output.len(&c)? / target != width {
        return Ok(0);
    }
    for x in 0..width {
        let mut samples = [0; 4];
        for i in 0..source {
            let Val::I32(value) = input.get(&mut c, x * source + i)? else {
                return Ok(0);
            };
            samples[i as usize] = value;
        }
        let Some(result) = plan.pixel(samples) else {
            return Ok(0);
        };
        for i in 0..target {
            output.set(&mut c, x * target + i, Val::I32(result[i as usize]))?;
        }
    }
    Ok(1)
}
