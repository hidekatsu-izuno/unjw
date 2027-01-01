//! Transfer a complete painted tile in one VM call.
use super::super::*;
use unjw_swing::{panes::Dimension, plaf::nimbus::NimbusDefaults};
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn pixels<T: 'static>(
    mut caller: Caller<'_, T>,
    id: i32,
    w: i32,
    h: i32,
    state: i32,
    bg: i32,
    has_color: i32,
    scale: f32,
    out: Rooted<ArrayRef>,
) -> Result<()> {
    let Some(size) = w.checked_mul(h).filter(|&n| n > 0) else {
        return Ok(());
    };
    if size as u32 != out.len(&caller)? {
        return Err(wasmtime::Error::msg("invalid Nimbus image dimensions"));
    }
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(size as usize)
        .map_err(|_| wasmtime::Error::msg("Nimbus image dimensions are too large"))?;
    pixels.resize(size as usize, 0);
    if NimbusDefaults::render(
        &mut pixels,
        id,
        Dimension::new(w, h),
        state as u32,
        (has_color != 0).then_some(bg as u32),
        scale,
    ) {
        for (i, color) in pixels.into_iter().enumerate() {
            out.set(&mut caller, i as u32, wasmtime::Val::I32(color as i32))?;
        }
    }
    Ok(())
}
