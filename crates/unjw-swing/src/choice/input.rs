//! List input policy shared by BasicListUI and SynthListUI. The adapter calls
//! back into the actual ListSelectionModel for every change and notification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Select,
    Extend,
    Lead,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Row(i32),
    Column(i32),
    End(i32),
    Page(i32),
    Current,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Move(Target, Mode),
    All,
    Clear,
    Add,
    Toggle,
}
pub struct Binding {
    pub name: String,
    pub keys: Vec<String>,
    pub command: Command,
}
pub fn bindings(rtl: bool) -> Vec<Binding> {
    use Command::*;
    use Mode::*;
    use Target::*;
    let mut bindings = Vec::with_capacity(30);
    for (name, target, key) in [
        ("selectPreviousRow", Row(-1), "UP"),
        ("selectNextRow", Row(1), "DOWN"),
        (
            "selectPreviousColumn",
            Column(-1),
            if rtl { "RIGHT" } else { "LEFT" },
        ),
        (
            "selectNextColumn",
            Column(1),
            if rtl { "LEFT" } else { "RIGHT" },
        ),
        ("selectFirstRow", End(-1), "HOME"),
        ("selectLastRow", End(1), "END"),
        ("scrollUp", Page(-1), "PAGE_UP"),
        ("scrollDown", Page(1), "PAGE_DOWN"),
    ] {
        for (suffix, mode, prefixes) in [
            ("", Select, &[""][..]),
            ("ExtendSelection", Extend, &["shift ", "ctrl shift "][..]),
            ("ChangeLead", Lead, &["ctrl "][..]),
        ] {
            let mut keys = vec![];
            for prefix in prefixes {
                keys.push(format!("{prefix}{key}"));
                if matches!(target, Row(_) | Column(_)) {
                    keys.push(format!("{prefix}KP_{key}"));
                }
            }
            bindings.push(Binding {
                name: format!("{name}{suffix}"),
                keys,
                command: Move(target, mode),
            });
        }
    }
    for (name, command, keys) in [
        ("selectAll", All, &["ctrl A", "ctrl SLASH"][..]),
        ("clearSelection", Clear, &["ctrl BACK_SLASH"][..]),
        ("addToSelection", Add, &["SPACE"][..]),
        ("toggleAndAnchor", Toggle, &["ctrl SPACE"][..]),
        ("extendTo", Move(Current, Extend), &["shift SPACE"][..]),
        (
            "moveSelectionTo",
            Move(Current, Select),
            &["ctrl shift SPACE"][..],
        ),
    ] {
        bindings.push(Binding {
            name: name.into(),
            keys: keys.iter().map(|k| k.to_string()).collect(),
            command,
        });
    }
    bindings
}
pub const PRESS: i32 = -1;
pub const RELEASE: i32 = -2;
pub const DRAG: i32 = -3;
pub const TYPED: i32 = -4;
pub const KEY_DOWN: i32 = -5;
pub const SELECT_NEXT: i32 = -6;
pub const SELECT_PREV: i32 = -7;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Op {
    Size,
    Lead,
    Anchor,
    Mode,
    Layout,
    VisibleRows,
    Columns,

    Minimum,
    Selected,
    Set,
    Interval,
    Add,
    Remove,
    SetAnchor,
    MoveLead,
    SetLead,
    Clear,
    Adjust,
    Scroll,
    ScrollRect,
    MouseOK,
    Focus,
    Hit,
    File,
    Shift,
    Shortcut,
    DragEnabled,
    Alt,
    Navigation,
    Reset,
    Prefix,
    Search,
    CellX,
    CellY,
    CellWidth,
    CellHeight,
    VisibleX,
    VisibleY,
    VisibleWidth,
    VisibleHeight,
    Location,
    RightToLeft,
}
pub fn input<E>(id: i32, mut apply: impl FnMut(Op, i32, i32) -> Result<i32, E>) -> Result<(), E> {
    use Op::*;
    macro_rules! run {
        ($op:ident) => {
            apply($op, 0, 0)?
        };
        ($op:ident,$a:expr) => {
            apply($op, $a, 0)?
        };
        ($op:ident,$a:expr,$b:expr) => {
            apply($op, $a, $b)?
        };
    }
    if matches!(id, PRESS | RELEASE | DRAG) {
        if run!(MouseOK) == 0 {
            return Ok(());
        }
        let drag = run!(DragEnabled) != 0;
        if id == RELEASE {
            if !drag {
                run!(Adjust, 0);
            }
            return Ok(());
        }
        if id == DRAG {
            if drag || run!(Shift) != 0 || run!(Shortcut) != 0 || run!(File) != 0 {
                return Ok(());
            }
            let row = run!(Hit);
            if row >= 0 {
                run!(Scroll, row);
                run!(Interval, row, row);
            }
            return Ok(());
        }
        if !drag {
            run!(Adjust, 1);
        }
        run!(Focus);
        let file = run!(File) != 0;
        let row = run!(Hit, file as i32);
        let shift = run!(Shift) != 0;
        if row < 0 {
            if file && (!shift || run!(Mode) == 0) {
                run!(Clear);
            }
            return Ok(());
        }
        let n = run!(Size);
        let anchor = run!(Anchor);
        let valid = (0..n).contains(&anchor);
        let anchor = if valid { anchor } else { 0 };
        if run!(Shortcut) != 0 {
            if shift {
                if valid && run!(Selected, anchor) != 0 {
                    run!(Add, anchor, row);
                } else {
                    run!(Remove, anchor, row);
                    if file {
                        run!(Add, row, row);
                        run!(SetAnchor, anchor);
                    }
                }
            } else if run!(Selected, row) != 0 {
                run!(Remove, row, row);
            } else {
                run!(Add, row, row);
            }
        } else {
            run!(Interval, if shift { anchor } else { row }, row);
        }
        return Ok(());
    }
    if id == KEY_DOWN {
        if run!(Navigation) != 0 {
            run!(Reset);
        }
        return Ok(());
    }
    let n = run!(Size);
    if n <= 0 {
        return Ok(());
    }
    let valid = |i: i32| if (0..n).contains(&i) { i } else { -1 };
    let lead = valid(run!(Lead));
    if id == TYPED {
        if run!(Alt) != 0 || run!(Shortcut) != 0 || run!(Navigation) != 0 {
            return Ok(());
        }
        let start = lead + run!(Prefix);
        let start = valid(start).max(0);
        let mut index = run!(Search, start);
        if index < 0 && start != 0 {
            index = run!(Search, 0);
        }
        if index >= 0 {
            run!(Set, index);
            run!(Scroll, index);
        }
        return Ok(());
    }
    if matches!(id, SELECT_NEXT | SELECT_PREV) {
        let index = run!(Minimum);
        let next = if id == SELECT_NEXT {
            index + 1
        } else {
            index - 1
        };
        if valid(next) >= 0 {
            run!(Set, next);
            run!(Scroll, next);
        }
        return Ok(());
    }
    static COMMANDS: std::sync::OnceLock<Vec<Command>> = std::sync::OnceLock::new();
    let commands =
        COMMANDS.get_or_init(|| bindings(false).into_iter().map(|b| b.command).collect());
    let Some(&binding) = commands.get(id as usize) else {
        return Ok(());
    };
    match binding {
        Command::Clear => {
            run!(Clear);
        }
        Command::All => {
            if run!(Mode) == 0 {
                let i = if lead == -1 {
                    valid(run!(Minimum)).max(0)
                } else {
                    lead
                };
                run!(Interval, i, i);
                run!(Scroll, i);
            } else {
                run!(Adjust, 1);
                let anchor = valid(run!(Anchor));
                run!(Interval, 0, n - 1);
                // This is the argument order used by the Java selectAll action.
                if anchor == -1 {
                    run!(SetAnchor, -1);
                    run!(SetLead, -1);
                } else {
                    run!(Add, anchor, anchor);
                    run!(SetAnchor, if lead < 0 { anchor } else { lead });
                }
                run!(Adjust, 0);
            }
        }
        Command::Add => {
            if lead >= 0 && run!(Selected, lead) == 0 {
                let anchor = run!(Anchor);
                run!(Adjust, 1);
                run!(Add, lead, lead);
                run!(SetAnchor, anchor);
                run!(Adjust, 0);
            }
        }
        Command::Toggle => {
            if lead >= 0 {
                if run!(Selected, lead) != 0 {
                    run!(Remove, lead, lead);
                } else {
                    run!(Add, lead, lead);
                }
            }
        }
        Command::Move(target, mode) => {
            use Target::*;
            let row = match target {
                Current => lead,
                End(d) => {
                    if d < 0 {
                        0
                    } else {
                        n - 1
                    }
                }
                Row(d) if lead < 0 => {
                    if d < 0 {
                        n - 1
                    } else {
                        0
                    }
                }
                Row(_) if n == 1 => 0,
                Row(d) => {
                    if run!(Layout) == 2 {
                        // A newly installed delegate starts with one column.
                        // Moving the lead must not force an early layout.
                        lead.saturating_add(run!(Columns) * d)
                    } else {
                        lead + d
                    }
                }
                Column(d) => match run!(Layout) {
                    0 => -1,
                    _ if lead < 0 || n == 1 => 0,
                    _ if run!(Columns) <= 1 => -1,
                    1 => lead.saturating_add(wrap_span(n, false, &mut apply)? * d),
                    _ => {
                        let columns = run!(Columns);
                        let i = lead + d;
                        if i >= 0 && i / columns == lead / columns {
                            i
                        } else {
                            -1
                        }
                    }
                },
                Page(d) => page::next(lead, d, &mut apply)?,
            };
            if valid(row) < 0 {
                return Ok(());
            }
            if let Target::Row(direction)
            | Target::Page(direction)
            | Target::Column(direction)
            | Target::End(direction) = target
            {
                run!(Scroll, row, direction);
            }
            match mode {
                self::Mode::Extend => {
                    let a = valid(run!(Anchor)).max(0);
                    run!(Interval, a, row);
                }
                self::Mode::Lead if run!(Mode) == 2 => {
                    run!(MoveLead, row);
                }
                _ => {
                    run!(Set, row);
                }
            }
        }
    }
    Ok(())
}
// The first coordinate change from cell 0 determines the number of cells in
// a wrap line, including custom renderers, insets and right-to-left layout.
fn wrap_span<E>(
    n: i32,
    horizontal: bool,
    apply: &mut impl FnMut(Op, i32, i32) -> Result<i32, E>,
) -> Result<i32, E> {
    let axis = if horizontal { Op::CellY } else { Op::CellX };
    let first = apply(axis, 0, 0)?;
    let mut lo = 1;
    let mut hi = n;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if apply(axis, mid, 0)? == first {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

#[cfg(test)]
mod tests;

mod page;
pub mod scroll;
