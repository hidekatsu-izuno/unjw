//! Table mouse selection and editor lifecycle. All callbacks run against the
//! current view so an editor can change selection, replace the model or veto
//! the click by refusing to stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Action {
    Accept,
    Editing,
    Stop,
    FocusEditor,
    FocusTable,
    Row,
    Column,
    FileList,
    Outside,
    SingleSelection,
    ClearSelection,
    DragEnabled,
    Adjusting,
    Edit,
    Target,
    Repost,
    ShouldSelect,
    Change,
    Modifiers,
    Remember,
    SameCell,
    Release,
}
pub const PRESS: i32 = 501;
pub const RELEASE: i32 = 502;
pub const DRAG: i32 = 506;
const SHIFT: i32 = 64;

pub fn input<E>(
    event: i32,
    mut apply: impl FnMut(Action, i32, i32, i32) -> Result<i32, E>,
) -> Result<(), E> {
    use Action::*;
    if apply(Accept, 0, 0, 0)? == 0 {
        return Ok(());
    }
    match event {
        PRESS => {
            if apply(Editing, 0, 0, 0)? != 0 && apply(Stop, 0, 0, 0)? == 0 {
                apply(FocusEditor, 0, 0, 0)?;
                return Ok(());
            }
            let row = apply(Row, 0, 0, 0)?;
            let col = apply(Column, 0, 0, 0)?;
            let file = apply(FileList, 0, 0, 0)? != 0;
            let drag = apply(DragEnabled, 0, 0, 0)? != 0;
            let mods = apply(Modifiers, 0, 0, 0)?;
            if drag {
                apply(Remember, row, col, 0)?;
            }
            apply(FocusTable, 0, 0, 0)?;
            if !file {
                apply(Adjusting, 0, 0, 1)?;
            }
            if file && (row < 0 || col < 0 || apply(Outside, row, col, 0)? != 0) {
                if mods & SHIFT == 0 || apply(SingleSelection, 0, 0, 0)? != 0 {
                    apply(ClearSelection, 0, 0, 0)?;
                    apply(Stop, 0, 0, 0)?;
                }
                return Ok(());
            }
            if row < 0 || col < 0 {
                return Ok(());
            }
            let editing = !drag && !file && apply(Edit, row, col, 0)? != 0;
            let defer = editing && apply(Target, row, col, 0)? != 0;
            if editing && !defer {
                apply(Repost, 0, 0, 0)?;
            }
            if drag || apply(ShouldSelect, 0, 0, 0)? != 0 {
                apply(Change, row, col, mods)?;
            }
            if defer {
                apply(Repost, 0, 0, 0)?;
            }
        }
        DRAG => {
            apply(Repost, 0, 0, 0)?;
            if apply(FileList, 0, 0, 0)? != 0 || apply(Editing, 0, 0, 0)? != 0 {
                return Ok(());
            }
            let row = apply(Row, 0, 0, 0)?;
            let col = apply(Column, 0, 0, 0)?;
            if row >= 0 && col >= 0 {
                let mods = apply(Modifiers, 0, 0, 0)?;
                apply(Change, row, col, mods | SHIFT)?;
            }
        }
        RELEASE => {
            if apply(DragEnabled, 0, 0, 0)? != 0 && apply(FileList, 0, 0, 0)? == 0 {
                let row = apply(Row, 0, 0, 0)?;
                let col = apply(Column, 0, 0, 0)?;
                if row >= 0
                    && col >= 0
                    && apply(SameCell, row, col, 0)? != 0
                    && apply(Edit, row, col, 1)? != 0
                {
                    apply(Target, row, col, 1)?;
                    apply(Repost, 0, 0, 1)?;
                    apply(ShouldSelect, 0, 0, 1)?;
                }
            }
            apply(Repost, 0, 0, 0)?;
            apply(Release, 0, 0, 0)?;
            apply(Adjusting, 0, 0, 0)?;
        }
        _ => {}
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    #[test]
    fn selection_and_drag_extend_only_after_press() {
        let mut changes = vec![];
        let mut adjusting = vec![];
        for event in [PRESS, DRAG, RELEASE] {
            input::<()>(event, |action, row, col, mode| {
                Ok(match action {
                    Accept | ShouldSelect => 1,
                    Row => {
                        if event == PRESS {
                            2
                        } else {
                            5
                        }
                    }
                    Column => 1,
                    Modifiers => 128,
                    Change => {
                        changes.push((row, col, mode));
                        0
                    }
                    Adjusting => {
                        adjusting.push(mode);
                        0
                    }
                    _ => 0,
                })
            })
            .unwrap();
        }
        assert_eq!(changes, [(2, 1, 128), (5, 1, 128 | SHIFT)]);
        assert_eq!(adjusting, [1, 0]);
    }
    #[test]
    fn active_editor_can_veto_press() {
        let mut actions = vec![];
        input::<()>(PRESS, |action, _, _, _| {
            actions.push(action);
            Ok(i32::from(matches!(action, Accept | Editing)))
        })
        .unwrap();
        assert_eq!(actions, [Accept, Editing, Stop, FocusEditor]);
    }
    #[test]
    fn combo_press_waits_for_scroll() {
        let mut actions = vec![];
        input::<()>(PRESS, |action, _, _, _| {
            if matches!(action, Target | Repost | Change | ShouldSelect) {
                actions.push(action);
            }
            Ok(i32::from(matches!(
                action,
                Accept | Edit | Target | ShouldSelect
            )))
        })
        .unwrap();
        assert_eq!(actions, [Target, ShouldSelect, Change, Repost]);
    }
}
