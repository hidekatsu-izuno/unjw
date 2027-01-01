//! Index selection for text View updates and line-relative caret movement.
use std::ops::Range;

/// Newly inserted views already describe the updated document.
pub fn affected(first: i32, last: i32, inserted: Range<i32>) -> impl Iterator<Item = i32> {
    (first.max(0)..=last).filter(move |i| !inserted.contains(i))
}

/// Scan the adjacent row in the direction of motion. A tie keeps the first
/// position reached, as in Utilities.getPositionAbove/getPositionBelow.
pub fn vertical<E>(
    offset: i32,
    length: i32,
    above: bool,
    magic_x: Option<i32>,
    mut xy: impl FnMut(i32) -> Result<Option<(i32, i32)>, E>,
) -> Result<i32, E> {
    let Some((origin, y)) = xy(offset)? else {
        return Ok(-1);
    };
    let x = magic_x.unwrap_or(origin);
    let step = if above { -1 } else { 1 };
    let mut row = None;
    let mut pos = offset;
    let mut nearest = offset;
    let mut span = u32::MAX;
    while let Some(next) = pos.checked_add(step) {
        if !(0..=length).contains(&next) {
            break;
        }
        pos = next;
        let Some((px, py)) = xy(pos)? else { break };
        match row {
            None if py == y => continue,
            None => row = Some(py),
            Some(r) if py != r => break,
            _ => {}
        }
        let dx = px.abs_diff(x);
        if dx < span {
            span = dx;
            nearest = pos;
        }
    }
    Ok(if above && row.is_none() { -1 } else { nearest })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_avoids_new_children() {
        assert_eq!(affected(-1, 5, 2..4).collect::<Vec<_>>(), [0, 1, 4, 5]);
        assert_eq!(affected(2, 1, 0..0).count(), 0);
    }
    #[test]
    fn vertical_preserves_column_and_tracks_magic_x() {
        let xy = |n: i32| Ok::<_, ()>(Some((5 * (n % 4), 9 * (n / 4))));
        assert_eq!(vertical(1, 10, false, None, xy), Ok(5));
        assert_eq!(vertical(7, 10, false, None, xy), Ok(10));
        assert_eq!(vertical(8, 10, true, Some(5), xy), Ok(5));
        assert_eq!(vertical(0, 10, true, None, xy), Ok(-1));
        assert_eq!(vertical(9, 10, false, None, xy), Ok(9));
    }
}

/// Advance a glyph run in UTF-16 offsets using AWT for actual glyph widths.
/// A bounded query stops before the first glyph exceeding the available span.
pub fn span<E>(
    text: &[u16],
    offset: i32,
    x: f32,
    limit: Option<f32>,
    nearest: bool,
    mut measure: impl FnMut(i32, i32) -> Result<i32, E>,
    mut tab: impl FnMut(f32, i32) -> Result<f32, E>,
) -> Result<(f32, i32), E> {
    let mut current = x;
    let mut origin = x;
    let mut from = 0;
    for (i, &ch) in text.iter().enumerate() {
        let next = match ch {
            9 => tab(current, offset.wrapping_add(i as i32))?,
            10 | 13 => current,
            _ => origin + measure(from as i32, (i + 1 - from) as i32)? as f32,
        };
        if let Some(limit) = limit
            && next - x > limit
        {
            if nearest && limit - (current - x) > (next - current) * 0.5 {
                return Ok((next - x, offset.wrapping_add(i as i32 + 1)));
            }
            return Ok((current - x, offset.wrapping_add(i as i32)));
        }
        current = next;
        if matches!(ch, 9 | 10 | 13) {
            origin = next;
            from = i + 1;
        }
    }
    Ok((current - x, offset.wrapping_add(text.len() as i32)))
}

/// Back up to an available word boundary while preserving terminal newlines.
pub fn word_break(text: &[u16], fit: usize) -> usize {
    if fit >= text.len().saturating_sub(1) {
        return text.len();
    }
    for i in (0..=fit).rev() {
        match text[i] {
            9..=13
            | 28..=32
            | 0x1680
            | 0x2000..=0x2006
            | 0x2008..=0x200a
            | 0x2028
            | 0x2029
            | 0x205f
            | 0x3000 => return i + 1,
            0x3040..=0x30ff | 0x3400..=0x9fff | 0xac00..=0xd7af if i > 0 => return i,
            _ => {}
        }
    }
    fit
}
