use super::*;
use unjw_swing::{
    border::Insets,
    group_layout::{ComponentPlacement, GapComponent, GapKind, component_gap},
};
pub(super) fn gap<T: 'static>(
    mut c: Caller<'_, T>,
    data: Rooted<ArrayRef>,
    metal: i32,
    placement: i32,
    position: i32,
    group: i32,
) -> Result<i32> {
    let mut read = |index: u32| -> Result<GapComponent> {
        let mut int = |i: u32| -> Result<i32> { Ok(data.get(&mut c, index + i)?.unwrap_i32()) };
        Ok(GapComponent {
            kind: match int(0)? {
                1 => GapKind::Label,
                2 => GapKind::Toggle,
                3 => GapKind::Check,
                4 => GapKind::Radio,
                _ => GapKind::Other,
            },
            insets: Insets {
                left: int(1)?,
                top: int(2)?,
                right: int(3)?,
                bottom: int(4)?,
            },
            border_hidden: int(5)? != 0,
            icon_width: int(6)?,
            icon_gap: int(7)?,
            alignment: int(8)?,
            rtl: int(9)? != 0,
        })
    };
    let source = read(0)?;
    let target = if placement < 0 { None } else { Some(read(10)?) };
    let placement = match placement {
        1 => ComponentPlacement::Unrelated,
        2 => ComponentPlacement::Indent,
        _ => ComponentPlacement::Related,
    };
    Ok(component_gap(metal != 0, source, target, placement, position, group != 0).unwrap_or(-1))
}
