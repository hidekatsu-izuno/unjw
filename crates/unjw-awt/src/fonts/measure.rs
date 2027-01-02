//! UTF-16 character coverage and baseline-relative font bounds.
use super::*;

// Script detection excludes surrogate pairs. Measuring their glyphs still
// requires decoding them as a single Unicode scalar.
fn complex(unit: u16) -> bool {
    matches!(unit,0x0300..=0x036f|0x0590..=0x06ff|0x0900..=0x0e7f|0x0f00..=0x109f|
        0x1100..=0x11ff|0x1780..=0x17ff|0x200c..=0x200d|0x202a..=0x202e|0x206a..=0x206f)
}

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::FontCodesTracked.name(),
        font_codes::<T>,
    )?;
    for (import, prefer_cmap) in [(Import::FontCoverage, false), (Import::FontCoverageCmap, true)] {
        l.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut c: Caller<'_, T>,
             h: Option<Handle>,
             array: GuestArray,
             start: i32,
             len: i32|
             -> Result<i32> {
                let text = unjw_host_wasmtime::char_range(&mut c, &array, start, len)?;
                if let Some(h) = h {
                    let face = get::<Arc<Face>, _>(&c, &h)?;
                    let mut i = start;
                    for ch in char::decode_utf16(text) {
                        let Ok(ch) = ch else { return Ok(i) };
                        if face.direct_glyph(ch as u32, prefer_cmap) == 0 {
                            return Ok(i);
                        }
                        i += ch.len_utf16() as i32;
                    }
                    Ok(-1)
                } else {
                    Ok(i32::from(text.into_iter().any(complex)))
                }
            },
        )?;
    }
    l.func_wrap(
        abi::MODULE,
        Import::FontBoundsTracked.name(),
        font_bounds::<T>,
    )?;
    Ok(())
}

fn font_codes<T>(
    mut c: Caller<'_, T>,
    h: Handle,
    array: GuestArray,
    size: f32,
    fractional: i32,
    tracking: f32,
) -> Result<Handle> {
    let mut codes = vec![0; array.len(&mut c)? as usize];
    array.copy_i32_range_to_slice(&mut c, 0, &mut codes)?;
    let (strike, size) = Strike::load(&c, &h, size)?;
    let face = &strike.face;
    let mut advances = face.advances(size, fractional != 0);
    let mut x = 0.;
    let mut glyphs = Vec::with_capacity(codes.len());
    for (i, id) in codes.into_iter().enumerate() {
        // The guest retains the original codes for queries. All strike,
        // outline, equality and rendering operations use validated IDs.
        let id = if matches!(id, 0xfffe | 0xffff) || (0..face.count()).contains(&id) {
            id
        } else {
            0
        };
        let advance = advances.adjust(id, face.advance(id as u32, size));
        glyphs.push(Glyph {
            id,
            x,
            y: 0.,
            cluster: i as i32,
            advance,
        });
        x += advance;
    }
    let run = vector::with_matrix(
        face,
        glyphs,
        x,
        size,
        0,
        &strike,
        fractional != 0,
        tracking,
        false,
    );
    ExternRef::new(&mut c, run)
}

fn font_bounds<T>(
    mut c: Caller<'_, T>,
    h: Handle,
    array: GuestArray,
    start: i32,
    len: i32,
    size: f32,
    fractional: i32,
    tracking: f32,
) -> Result<(f32, f32, f32)> {
    let text = unjw_host_wasmtime::char_range(&mut c, &array, start, len.max(0))?;
    let (strike, size) = Strike::load(&c, &h, size)?;
    let face = &strike.face;
    let [ascent, descent, leading] = face.line_metrics(size);
    let mut advances = face.advances(size, len <= 0 || fractional & 1 != 0);
    let (sx, sy) = strike.axes();
    let delta = tracking_delta(tracking, size);
    let width = if len == 0 {
        // An empty Java text range starts at positive zero.
        0.
    } else if len < 0 {
        (0..face.count())
            .map(|id| face.advance(id as u32, size).round())
            .fold(0.0, f32::max)
    } else if delta != 0.
        || fractional & !(1 | abi::font_features::SPACE_FOR_IGNORABLES) != 0
        || text
            .iter()
            .copied()
            .any(|u| complex(u) || (0xd800..=0xdfff).contains(&u))
    {
        face.layout_with_features(&text, size, fractional)
            .0
            .iter()
            .map(|g| {
                strike::project(advances.adjust(g.id, g.advance), sx, fractional & 1 != 0)
                    + delta * sx
            })
            .sum()
    } else {
        text.iter()
            .map(|ch| {
                let id = face.direct_glyph(
                    *ch as u32,
                    fractional & abi::font_features::SPACE_FOR_IGNORABLES != 0,
                );
                strike::project(
                    advances.adjust(id as i32, face.advance(id, size)),
                    sx,
                    fractional & 1 != 0,
                )
            })
            .sum()
    };
    // Maximum bounds keep the signed projections of the two strike axes.
    let (width, sy) = if len < 0 {
        (width * strike.matrix[0] as f32, strike.matrix[3] as f32)
    } else {
        (width, sy)
    };
    Ok((
        if sy == 0. { 0. } else { -ascent * sy },
        width,
        (ascent + descent + leading) * sy,
    ))
}
