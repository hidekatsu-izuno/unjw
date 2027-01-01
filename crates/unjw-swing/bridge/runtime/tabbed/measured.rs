use super::*;
use unjw_swing::{border::Insets, choice::tabs::layout::Measurements};
pub(super) fn read<T: 'static>(
    c: &mut Caller<'_, T>,
    data: Array,
    count: i32,
) -> Result<Measurements> {
    let mut idx = 18;
    let mut next = || -> Result<i32> {
        let n = data.get(&mut *c, idx)?.unwrap_i32();
        idx += 1;
        Ok(n)
    };
    let mut insets = || -> Result<Insets> {
        Ok(Insets {
            top: next()?,
            left: next()?,
            bottom: next()?,
            right: next()?,
        })
    };
    Ok(Measurements {
        area: insets()?,
        content: insets()?,
        selected: insets()?,
        overlay: next()?,
        cross: next()?,
        overlap: next()?,
        spans: (0..count).map(|_| next()).collect::<Result<Vec<_>>>()?,
    })
}
