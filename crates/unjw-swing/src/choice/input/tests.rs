use super::{Command, Op, PRESS, TYPED, Target, bindings, input};
use Op::*;
fn command(name: &str) -> i32 {
    bindings(false).iter().position(|b| b.name == name).unwrap() as i32
}
#[test]
fn rtl_reverses_only_the_horizontal_bindings() {
    for (ltr, rtl) in bindings(false).into_iter().zip(bindings(true)) {
        assert_eq!(ltr.command, rtl.command);
        assert_eq!(
            ltr.keys != rtl.keys,
            matches!(ltr.command, Command::Move(Target::Column(_), _))
        );
    }
}
#[test]
fn horizontal_wrap_uses_the_rendered_column_count() {
    let mut selection = None;
    input::<()>(command("selectNextRowExtendSelection"), |op, a, b| {
        Ok(match op {
            Size => 7,
            Lead => 1,
            Anchor => 0,
            Layout => 2,
            Columns => 3,
            Interval => {
                selection = Some((a, b));
                0
            }
            _ => 0,
        })
    })
    .unwrap();
    assert_eq!(selection, Some((0, 4)));
}
#[test]
fn shift_shortcut_click_respects_deselected_anchor() {
    let mut calls = Vec::new();
    input::<()>(PRESS, |op, a, b| {
        calls.push((op, a, b));
        Ok(match op {
            MouseOK | Shift | Shortcut => 1,
            Hit => 4,
            Size => 7,
            Anchor => 2,
            _ => 0,
        })
    })
    .unwrap();
    assert!(calls.contains(&(Adjust, 1, 0)));
    assert!(calls.contains(&(Remove, 2, 4)));
}
#[test]
fn lead_only_requires_multiple_interval_selection() {
    for (mode, expected) in [(0, Set), (1, Set), (2, MoveLead)] {
        let mut selection = None;
        input::<()>(command("selectNextRowChangeLead"), |op, a, _| {
            Ok(match op {
                Size => 4,
                Lead => 1,
                Mode => mode,
                Set | MoveLead => {
                    selection = Some((op, a));
                    0
                }
                _ => 0,
            })
        })
        .unwrap();
        assert_eq!(selection, Some((expected, 2)));
    }
}
#[test]
fn typed_prefix_wraps_if_match_precedes_the_lead() {
    let mut searches = Vec::new();
    let mut selection = None;
    input::<()>(TYPED, |op, a, _| {
        Ok(match op {
            Size => 5,
            Lead => 2,
            Prefix => 1,
            Search => {
                searches.push(a);
                if a == 0 { 1 } else { -1 }
            }
            Set => {
                selection = Some(a);
                0
            }
            _ => 0,
        })
    })
    .unwrap();
    assert_eq!(searches, [3, 0]);
    assert_eq!(selection, Some(1));
}

#[test]
fn page_down_respects_partial_rows_and_current_lead() {
    let mut lead = 0;
    let action = command("scrollDown");
    for expected in [1, 2] {
        input::<()>(action, |op, a, b| {
            Ok(match op {
                Size => 10,
                Lead => lead,
                CellX => 0,
                CellWidth | VisibleWidth => 90,
                CellY => a * 12,
                CellHeight => 12,
                VisibleY => 0,
                VisibleHeight => 30,
                Location => (b / 12).clamp(0, 9),
                Set => {
                    lead = a;
                    0
                }
                _ => 0,
            })
        })
        .unwrap();
        assert_eq!(lead, expected);
    }
}

#[test]
fn newly_installed_delegate_starts_with_one_column_until_layout() {
    let mut selection = None;
    input::<()>(command("selectPreviousRow"), |op, a, _| {
        Ok(match op {
            Size => 6,
            Lead => 4,
            Layout => 2,
            Columns => 1,
            Set => {
                selection = Some(a);
                0
            }
            _ => 0,
        })
    })
    .unwrap();
    assert_eq!(selection, Some(3));
}
