//! BasicTreeUI action semantics. Selection, lead and anchor may move
//! independently, so capture the old paths before firing selection events.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Motion {
    Step(i32),
    Edge(i32),
    Traverse(i32),
    Page(i32),
    Across(i32),
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Style {
    Select,
    Lead,
    Extend,
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Move(Motion, Style),
    Toggle,
    Cancel,
    Start,
    All,
    Clear,
    Scroll(i32),
    Expand,
    Collapse,
    Parent,
    Add,
    ToggleAnchor,
    ExtendTo,
    MoveTo,
}
use Key::*;
use Motion::*;
use Style::*;
pub type Binding = (&'static str, Key, &'static [&'static str]);
pub const BINDINGS: &[Binding] = &[
    ("selectPrevious", Move(Step(-1), Select), &["UP", "KP_UP"]),
    (
        "selectPreviousChangeLead",
        Move(Step(-1), Lead),
        &["ctrl UP", "ctrl KP_UP"],
    ),
    (
        "selectPreviousExtendSelection",
        Move(Step(-1), Extend),
        &[
            "shift UP",
            "shift KP_UP",
            "ctrl shift UP",
            "ctrl shift KP_UP",
        ],
    ),
    ("selectNext", Move(Step(1), Select), &["DOWN", "KP_DOWN"]),
    (
        "selectNextChangeLead",
        Move(Step(1), Lead),
        &["ctrl DOWN", "ctrl KP_DOWN"],
    ),
    (
        "selectNextExtendSelection",
        Move(Step(1), Extend),
        &[
            "shift DOWN",
            "shift KP_DOWN",
            "ctrl shift DOWN",
            "ctrl shift KP_DOWN",
        ],
    ),
    (
        "selectChild",
        Move(Traverse(1), Select),
        &["RIGHT", "KP_RIGHT"],
    ),
    ("selectChildChangeLead", Move(Traverse(1), Lead), &[]),
    (
        "selectParent",
        Move(Traverse(-1), Select),
        &["LEFT", "KP_LEFT"],
    ),
    ("selectParentChangeLead", Move(Traverse(-1), Lead), &[]),
    (
        "scrollUpChangeSelection",
        Move(Page(-1), Select),
        &["PAGE_UP"],
    ),
    (
        "scrollUpChangeLead",
        Move(Page(-1), Lead),
        &["ctrl PAGE_UP"],
    ),
    (
        "scrollUpExtendSelection",
        Move(Page(-1), Extend),
        &["shift PAGE_UP", "ctrl shift PAGE_UP"],
    ),
    (
        "scrollDownChangeSelection",
        Move(Page(1), Select),
        &["PAGE_DOWN"],
    ),
    (
        "scrollDownChangeLead",
        Move(Page(1), Lead),
        &["ctrl PAGE_DOWN"],
    ),
    (
        "scrollDownExtendSelection",
        Move(Page(1), Extend),
        &["shift PAGE_DOWN", "ctrl shift PAGE_DOWN"],
    ),
    ("selectFirst", Move(Edge(-1), Select), &["HOME"]),
    (
        "selectFirstChangeLead",
        Move(Edge(-1), Lead),
        &["ctrl HOME"],
    ),
    (
        "selectFirstExtendSelection",
        Move(Edge(-1), Extend),
        &["shift HOME", "ctrl shift HOME"],
    ),
    ("selectLast", Move(Edge(1), Select), &["END"]),
    ("selectLastChangeLead", Move(Edge(1), Lead), &["ctrl END"]),
    (
        "selectLastExtendSelection",
        Move(Edge(1), Extend),
        &["shift END", "ctrl shift END"],
    ),
    ("toggle", Toggle, &[]),
    ("cancel", Cancel, &[]),
    ("startEditing", Start, &["F2"]),
    ("selectAll", All, &["ctrl A", "ctrl SLASH"]),
    ("clearSelection", Clear, &["ctrl BACK_SLASH"]),
    ("scrollLeft", Scroll(-10), &["ctrl LEFT", "ctrl KP_LEFT"]),
    ("scrollRight", Scroll(10), &["ctrl RIGHT", "ctrl KP_RIGHT"]),
    ("scrollLeftExtendSelection", Move(Across(-1), Extend), &[]),
    ("scrollRightExtendSelection", Move(Across(1), Extend), &[]),
    ("scrollRightChangeLead", Move(Across(1), Lead), &[]),
    ("scrollLeftChangeLead", Move(Across(-1), Lead), &[]),
    ("expand", Expand, &[]),
    ("collapse", Collapse, &[]),
    ("moveSelectionToParent", Parent, &[]),
    ("addToSelection", Add, &["SPACE"]),
    ("toggleAndAnchor", ToggleAnchor, &["ctrl SPACE"]),
    ("extendTo", ExtendTo, &["shift SPACE"]),
    ("moveSelectionTo", MoveTo, &["ctrl shift SPACE"]),
];
pub const TRANSFERS: &[(&str, &[&str])] = &[
    ("copy", &["ctrl C", "COPY", "control INSERT"]),
    ("cut", &["ctrl X", "CUT", "shift DELETE"]),
    ("paste", &["ctrl V", "PASTE", "shift INSERT"]),
];
#[repr(i32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Query {
    Count,
    LeadRow,
    AnchorRow,
    Mode,
    Minimum,
    ParentRow,
    Leaf,
    Children,
    Expanded,
    Selected,
    X,
    Y,
    Width,
    Height,
    TreeWidth,
    TreeHeight,
    RowY,
    RowHeight,
}
pub const LEAD: i32 = -1;
pub const ANCHOR: i32 = -2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect<P> {
    Interval(i32, i32),
    LeadPath(P),
    AnchorPath(P),
    Open(i32),
    Close(i32),
    AddRow(i32),
    RemoveRow(i32),
    ClearRows,
    Reveal(i32),
    Edit(P),
    CancelEdit,
    ScrollRect(i32, i32, i32, i32),
}
pub trait Tree {
    type Path: Copy;
    type Error;
    fn query(&mut self, what: Query, row: i32) -> Result<i32, Self::Error>;
    fn path(&mut self, row: i32) -> Result<Self::Path, Self::Error>;
    fn closest(&mut self, x: i32, y: i32) -> Result<i32, Self::Error>;
    fn apply(&mut self, e: Effect<Self::Path>) -> Result<(), Self::Error>;
}
use Effect::*;
use Query::*;
fn navigate<T: Tree>(t: &mut T, style: Style, target: i32, mode: i32) -> Result<(), T::Error> {
    if target < 0 {
        return Ok(());
    }
    if style == Lead && mode == 4 {
        let p = t.path(target)?;
        return t.apply(LeadPath(p));
    }
    if style == Extend {
        let a = t.query(AnchorRow, 0)?;
        if a >= 0 {
            let anchor = t.path(ANCHOR)?;
            let lead = t.path(target)?;
            t.apply(Interval(target.min(a), target.max(a)))?;
            t.apply(AnchorPath(anchor))?;
            return t.apply(LeadPath(lead));
        }
    }
    t.apply(Interval(target, target))
}
pub fn perform<T: Tree>(t: &mut T, key: Key) -> Result<(), T::Error> {
    if key == Cancel {
        return t.apply(CancelEdit);
    }
    if let Scroll(dx) = key {
        let w = t.query(Width, 0)?;
        let x = t
            .query(X, 0)?
            .saturating_add(dx)
            .clamp(0, (t.query(TreeWidth, 0)? - w).max(0));
        let y = t.query(Y, 0)?;
        let h = t.query(Height, 0)?;
        return t.apply(ScrollRect(x, y, w, h));
    }
    let count = t.query(Count, 0)?;
    if count < 1 {
        return Ok(());
    }
    let lead = t.query(LeadRow, 0)?;
    let mode = t.query(Mode, 0)?;
    match key {
        Cancel | Scroll(_) => unreachable!(),
        Move(motion, mut style) => {
            let mut rect = None;
            let target = match motion {
                Step(dx) => {
                    if mode == 1 && style == Extend {
                        style = Select;
                    }
                    if lead < 0 {
                        if dx < 0 { count - 1 } else { 0 }
                    } else {
                        (lead + dx).clamp(0, count - 1)
                    }
                }
                Edge(dir) => {
                    if dir < 0 {
                        0
                    } else {
                        count - 1
                    }
                }
                Traverse(_) if lead < 0 => 0,
                Traverse(dir) => {
                    let leaf = t.query(Leaf, lead)? != 0;
                    let open = !leaf && t.query(Expanded, lead)? != 0;
                    if dir > 0 {
                        if leaf {
                            return Ok(());
                        }
                        if !open {
                            return t.apply(Open(lead));
                        }
                        if t.query(Children, lead)? == 0 {
                            return Ok(());
                        }
                        (lead + 1).min(count - 1)
                    } else {
                        if open {
                            return t.apply(Close(lead));
                        }
                        t.query(ParentRow, lead)?
                    }
                }
                Page(dir) | Across(dir) => {
                    let x = t.query(X, 0)?;
                    let y = t.query(Y, 0)?;
                    let w = t.query(Width, 0)?;
                    let h = t.query(Height, 0)?;
                    if matches!(motion, Across(_)) {
                        let nx = x
                            .saturating_add(dir * w)
                            .clamp(0, (t.query(TreeWidth, 0)? - w).max(0));
                        let target = t.closest(
                            if dir < 0 { x } else { nx },
                            if dir < 0 { y } else { y.saturating_add(h) },
                        )?;
                        t.apply(ScrollRect(nx, y, w, h))?;
                        target
                    } else {
                        let height = t.query(TreeHeight, 0)?;
                        let step = |y: i32| y.saturating_add(h).saturating_sub(1).min(height);
                        let edge = if dir < 0 { y } else { step(y) };
                        let mut target = t.closest(x, edge)?;
                        if target == lead {
                            target =
                                t.closest(x, if dir < 0 { (y - h).max(0) } else { step(edge) })?;
                        }
                        if target < 0 {
                            return Ok(());
                        }
                        let mut top = t.query(RowY, target)?;
                        if dir > 0 {
                            top -= h - t.query(RowHeight, target)?;
                        }
                        rect = Some(ScrollRect(x, top, w, h));
                        target
                    }
                }
            };
            if target < 0 {
                return Ok(());
            }
            if matches!(motion, Edge(_)) {
                t.apply(Reveal(target))?;
            }
            navigate(t, style, target, mode)?;
            if let Some(r) = rect {
                t.apply(r)?;
            }
            if matches!(motion, Step(_) | Traverse(_)) {
                t.apply(Reveal(target))?;
            }
        }
        Parent if lead >= 0 => {
            let row = t.query(ParentRow, lead)?;
            if row >= 0 {
                t.apply(Interval(row, row))?;
                t.apply(Reveal(row))?;
            }
        }
        All if mode == 1 => {
            if lead >= 0 {
                t.apply(Interval(lead, lead))?;
            } else if t.query(Minimum, 0)? < 0 {
                t.apply(Interval(0, 0))?;
                t.apply(Reveal(0))?;
            }
        }
        All | Clear => {
            let l = t.path(LEAD)?;
            let a = t.path(ANCHOR)?;
            if key == Clear {
                t.apply(ClearRows)?;
                t.apply(AnchorPath(a))?;
                t.apply(LeadPath(l))?;
            } else {
                let anchor = t.query(AnchorRow, 0)?;
                t.apply(Interval(0, count - 1))?;
                if lead >= 0 {
                    t.apply(LeadPath(l))?;
                }
                if anchor >= 0 {
                    t.apply(AnchorPath(a))?;
                }
            }
        }
        _ if lead < 0 => {}
        Add if t.query(Selected, lead)? == 0 => {
            let a = t.path(ANCHOR)?;
            t.apply(AddRow(lead))?;
            t.apply(AnchorPath(a))?;
        }
        ToggleAnchor => {
            let p = t.path(LEAD)?;
            if t.query(Selected, lead)? == 0 {
                t.apply(AddRow(lead))?;
            } else {
                t.apply(RemoveRow(lead))?;
                t.apply(LeadPath(p))?;
            }
            t.apply(AnchorPath(p))?;
        }
        Toggle if t.query(Leaf, lead)? == 0 => {
            let p = t.path(LEAD)?;
            let a = t.path(ANCHOR)?;
            let open = t.query(Expanded, lead)? != 0;
            t.apply(if open { Close(lead) } else { Open(lead) })?;
            t.apply(AnchorPath(a))?;
            t.apply(LeadPath(p))?;
        }
        Expand => t.apply(Open(lead))?,
        Collapse => t.apply(Close(lead))?,
        Start => {
            let p = t.path(LEAD)?;
            t.apply(Edit(p))?;
        }
        ExtendTo => {
            let p = t.path(LEAD)?;
            let a = t.path(ANCHOR)?;
            let row = t.query(AnchorRow, 0)?.max(0);
            t.apply(Interval(row, lead))?;
            t.apply(LeadPath(p))?;
            t.apply(AnchorPath(a))?;
        }
        MoveTo => t.apply(Interval(lead, lead))?,
        Parent | Toggle | Add => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake {
        mode: i32,
        lead: i32,
        anchor: i32,
        effects: Vec<Effect<i32>>,
    }
    impl Tree for Fake {
        type Path = i32;
        type Error = ();
        fn query(&mut self, q: Query, _: i32) -> Result<i32, ()> {
            Ok(match q {
                Count => 5,
                LeadRow => self.lead,
                AnchorRow => self.anchor,
                Mode => self.mode,
                Leaf | Expanded => 0,
                _ => panic!("unexpected query {q:?}"),
            })
        }
        fn path(&mut self, i: i32) -> Result<i32, ()> {
            Ok(match i {
                ANCHOR => self.anchor,
                LEAD => self.lead,
                _ => i,
            })
        }
        fn closest(&mut self, _: i32, _: i32) -> Result<i32, ()> {
            unreachable!()
        }
        fn apply(&mut self, e: Effect<i32>) -> Result<(), ()> {
            self.effects.push(e);
            Ok(())
        }
    }
    #[test]
    fn keyboard_selection_modes_and_expansion() {
        let mut t = Fake {
            mode: 4,
            lead: 1,
            anchor: 3,
            effects: vec![],
        };
        perform(&mut t, Move(Step(-1), Extend)).unwrap();
        assert_eq!(
            t.effects,
            [Interval(0, 3), AnchorPath(3), LeadPath(0), Reveal(0)]
        );
        t.effects.clear();
        perform(&mut t, Move(Step(1), Lead)).unwrap();
        assert_eq!(t.effects, [LeadPath(2), Reveal(2)]);
        t.mode = 1;
        t.effects.clear();
        perform(&mut t, Move(Step(1), Lead)).unwrap();
        assert_eq!(t.effects, [Interval(2, 2), Reveal(2)]);
        t.effects.clear();
        perform(&mut t, Move(Traverse(1), Select)).unwrap();
        assert_eq!(t.effects, [Open(1)]);
    }
}
