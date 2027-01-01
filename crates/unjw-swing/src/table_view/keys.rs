//! BasicTableUI actions. Commands operate on view indices so hidden and
//! reordered model columns never participate in keyboard navigation.
use super::selection::adjusted;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Step,
    Extend,
    Lead,
    Cell,
    Limit,
    LimitExtend,
    Page,
    PageExtend,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Move(usize, i32, Motion),
    All,
    Clear,
    Cancel,
    Start,
    Add,
    Toggle,
    ExtendTo,
    MoveTo,
    Header,
}
use Key::*;
use Motion::*;
pub type Binding = (&'static str, Key, &'static [&'static str]);
pub const BINDINGS: &[Binding] = &[
    ("selectNextColumn", Move(1, 1, Step), &["RIGHT", "KP_RIGHT"]),
    (
        "selectPreviousColumn",
        Move(1, -1, Step),
        &["LEFT", "KP_LEFT"],
    ),
    ("selectNextRow", Move(0, 1, Step), &["DOWN", "KP_DOWN"]),
    ("selectPreviousRow", Move(0, -1, Step), &["UP", "KP_UP"]),
    (
        "selectNextColumnExtendSelection",
        Move(1, 1, Extend),
        &[
            "shift RIGHT",
            "shift KP_RIGHT",
            "ctrl shift RIGHT",
            "ctrl shift KP_RIGHT",
        ],
    ),
    (
        "selectPreviousColumnExtendSelection",
        Move(1, -1, Extend),
        &[
            "shift LEFT",
            "shift KP_LEFT",
            "ctrl shift LEFT",
            "ctrl shift KP_LEFT",
        ],
    ),
    (
        "selectNextRowExtendSelection",
        Move(0, 1, Extend),
        &["shift DOWN", "shift KP_DOWN", "ctrl shift KP_DOWN"],
    ),
    (
        "selectPreviousRowExtendSelection",
        Move(0, -1, Extend),
        &["shift UP", "shift KP_UP", "ctrl shift KP_UP"],
    ),
    (
        "selectNextColumnChangeLead",
        Move(1, 1, Lead),
        &["ctrl RIGHT", "ctrl KP_RIGHT"],
    ),
    (
        "selectPreviousColumnChangeLead",
        Move(1, -1, Lead),
        &["ctrl LEFT", "ctrl KP_LEFT"],
    ),
    (
        "selectNextRowChangeLead",
        Move(0, 1, Lead),
        &["ctrl DOWN", "ctrl KP_DOWN"],
    ),
    (
        "selectPreviousRowChangeLead",
        Move(0, -1, Lead),
        &["ctrl UP", "ctrl KP_UP"],
    ),
    ("selectFirstColumn", Move(1, -1, Limit), &["HOME"]),
    ("selectLastColumn", Move(1, 1, Limit), &["END"]),
    (
        "selectFirstColumnExtendSelection",
        Move(1, -1, LimitExtend),
        &["shift HOME"],
    ),
    (
        "selectLastColumnExtendSelection",
        Move(1, 1, LimitExtend),
        &["shift END"],
    ),
    ("selectFirstRow", Move(0, -1, Limit), &["ctrl HOME"]),
    ("selectLastRow", Move(0, 1, Limit), &["ctrl END"]),
    (
        "selectFirstRowExtendSelection",
        Move(0, -1, LimitExtend),
        &["ctrl shift HOME", "ctrl shift UP"],
    ),
    (
        "selectLastRowExtendSelection",
        Move(0, 1, LimitExtend),
        &["ctrl shift END", "ctrl shift DOWN"],
    ),
    ("selectNextColumnCell", Move(1, 1, Cell), &["TAB"]),
    (
        "selectPreviousColumnCell",
        Move(1, -1, Cell),
        &["shift TAB"],
    ),
    ("selectNextRowCell", Move(0, 1, Cell), &["ENTER"]),
    ("selectPreviousRowCell", Move(0, -1, Cell), &["shift ENTER"]),
    (
        "scrollLeftChangeSelection",
        Move(1, -1, Page),
        &["ctrl PAGE_UP"],
    ),
    (
        "scrollRightChangeSelection",
        Move(1, 1, Page),
        &["ctrl PAGE_DOWN"],
    ),
    ("scrollUpChangeSelection", Move(0, -1, Page), &["PAGE_UP"]),
    (
        "scrollDownChangeSelection",
        Move(0, 1, Page),
        &["PAGE_DOWN"],
    ),
    (
        "scrollLeftExtendSelection",
        Move(1, -1, PageExtend),
        &["ctrl shift PAGE_UP"],
    ),
    (
        "scrollRightExtendSelection",
        Move(1, 1, PageExtend),
        &["ctrl shift PAGE_DOWN"],
    ),
    (
        "scrollUpExtendSelection",
        Move(0, -1, PageExtend),
        &["shift PAGE_UP"],
    ),
    (
        "scrollDownExtendSelection",
        Move(0, 1, PageExtend),
        &["shift PAGE_DOWN"],
    ),
    ("selectAll", All, &["ctrl A", "ctrl SLASH"]),
    ("clearSelection", Clear, &["ctrl BACK_SLASH"]),
    ("cancel", Cancel, &["ESCAPE"]),
    ("startEditing", Start, &["F2"]),
    ("addToSelection", Add, &["SPACE"]),
    ("toggleAndAnchor", Toggle, &["ctrl SPACE"]),
    ("extendTo", ExtendTo, &["shift SPACE"]),
    ("moveSelectionTo", MoveTo, &["ctrl shift SPACE"]),
    ("focusHeader", Header, &["F8"]),
];
pub const TRANSFERS: &[(&str, &[&str])] = &[
    ("copy", &["ctrl C", "COPY", "control INSERT"]),
    ("paste", &["ctrl V", "PASTE", "shift INSERT"]),
    ("cut", &["ctrl X", "CUT", "shift DELETE"]),
];
pub fn key(index: i32) -> Option<Key> {
    BINDINGS.get(index as usize).map(|&(_, key, _)| key)
}
pub fn name_of(k: Key) -> Option<&'static str> {
    BINDINGS
        .iter()
        .find_map(|&(name, key, _)| (key == k).then_some(name))
}
pub fn rtl(k: Key) -> Option<&'static str> {
    match k {
        Move(1, dir, motion @ (Step | Extend | Lead | Page | PageExtend)) => {
            name_of(Move(1, -dir, motion))
        }
        _ => None,
    }
}
pub fn accept(
    id: i32,
    file_list: i32,
    editing: i32,
    selected: i32,
    default_rows: i32,
    default_cols: i32,
    header: i32,
) -> i32 {
    let Some(k) = key(id) else {
        return 0;
    };
    if file_list != 0 && matches!(k, Move(1, ..) | Move(_, _, Cell)) {
        return 0;
    }
    i32::from(match k {
        Cancel => editing != 0,
        Move(0, _, Lead) => default_rows != 0,
        Move(1, _, Lead) => default_cols != 0,
        Add => editing == 0 && selected == 0,
        Header => header != 0,
        _ => true,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn page(
    vertical: i32,
    direction: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    vw: i32,
    vh: i32,
) -> (i32, i32) {
    if vertical != 0 {
        let delta = vh.max(h);
        (
            x,
            if direction > 0 {
                y.wrapping_add(delta)
            } else {
                y.wrapping_add(h).wrapping_sub(1).wrapping_sub(delta)
            },
        )
    } else {
        (
            if direction > 0 {
                x.wrapping_add(vw.max(w))
            } else {
                x.wrapping_sub(vw)
            },
            y,
        )
    }
}

/// An unrestricted axis participates in tabbing without allocating one entry
/// for every row of an application model.
struct Axis<'a> {
    count: i32,
    selected: Option<&'a [i32]>,
}
impl Axis<'_> {
    fn contains(&self, i: i32) -> bool {
        (0..self.count).contains(&i) && self.selected.is_none_or(|s| s.binary_search(&i).is_ok())
    }
    fn edge(&self, dir: i32) -> i32 {
        if let Some(s) = self.selected {
            if dir > 0 { s[0] } else { s[s.len() - 1] }
        } else if dir > 0 {
            0
        } else {
            self.count - 1
        }
    }
    fn next(&self, i: i32, dir: i32) -> (i32, bool) {
        let candidate = if let Some(s) = self.selected {
            let at = s.partition_point(|&v| if dir > 0 { v <= i } else { v < i });
            if dir > 0 {
                s.get(at).copied()
            } else {
                at.checked_sub(1).map(|k| s[k])
            }
        } else {
            i.checked_add(dir).filter(|&v| self.contains(v))
        };
        candidate.map_or((self.edge(dir), true), |v| (v, false))
    }
}
pub fn next_cell(
    counts: [i32; 2],
    mut lead: [i32; 2],
    axis: usize,
    dir: i32,
    selected: [Option<&[i32]>; 2],
) -> ([i32; 2], bool) {
    let other = 1 - axis;
    let n = selected
        .iter()
        .flatten()
        .map(|s| s.len())
        .fold(1usize, usize::saturating_mul);
    let mut axes = [
        Axis {
            count: counts[0],
            selected: selected[0],
        },
        Axis {
            count: counts[1],
            selected: selected[1],
        },
    ];
    let preserve = selected.iter().any(Option::is_some)
        && n != 0
        && (n != 1 || !axes.iter().zip(lead).all(|(a, k)| a.contains(k)));
    if !preserve {
        for a in &mut axes {
            a.selected = None;
        }
    }
    if lead[other] == -1 {
        lead[other] = axes[other].edge(dir);
        lead[axis] = axes[axis].edge(dir);
    } else if preserve && !axes[other].contains(lead[other]) {
        lead[axis] = axes[axis].edge(dir);
        lead[other] = axes[other].next(lead[other], dir).0;
    } else {
        let (new, wrapped) = axes[axis].next(lead[axis], dir);
        lead[axis] = new;
        if wrapped {
            lead[other] = axes[other].next(lead[other], dir).0;
        }
    }
    (lead, preserve)
}
pub trait Navigation {
    type Error;
    fn count(&mut self, axis: usize) -> Result<i32, Self::Error>;
    fn lead(&mut self, axis: usize) -> Result<i32, Self::Error>;
    fn page(&mut self, axis: usize, dir: i32, lead: i32) -> Result<Option<i32>, Self::Error>;
    fn stop(&mut self) -> Result<bool, Self::Error>;
    fn selection(&mut self, axis: usize) -> Result<Option<Vec<i32>>, Self::Error>;
    fn multiple(&mut self, axis: usize) -> Result<bool, Self::Error>;
    fn change(&mut self, target: [i32; 2], extend: bool) -> Result<(), Self::Error>;
    fn move_lead(&mut self, axis: usize, i: i32) -> Result<(), Self::Error>;
    fn preserve(&mut self, axis: usize, i: i32) -> Result<(), Self::Error>;
    fn scroll(&mut self, target: [i32; 2]) -> Result<(), Self::Error>;
    fn navigate(&mut self, k: Key) -> Result<(), Self::Error> {
        let Move(axis, dir, mode) = k else {
            return Ok(());
        };
        let counts = [self.count(0)?, self.count(1)?];
        if counts.iter().any(|&n| n <= 0) {
            return Ok(());
        }
        let lead = [
            adjusted(self.lead(0)?, counts[0]),
            adjusted(self.lead(1)?, counts[1]),
        ];
        let mut target = lead;
        if matches!(mode, Page | PageExtend) {
            let Some(index) = self.page(axis, dir, lead[axis])? else {
                return Ok(());
            };
            target[axis] = index;
        }
        if !self.stop()? {
            return Ok(());
        }
        match mode {
            Cell => {
                let rows = self.selection(0)?;
                let cols = self.selection(1)?;
                let (cell, preserve) =
                    next_cell(counts, lead, axis, dir, [rows.as_deref(), cols.as_deref()]);
                if preserve {
                    self.preserve(0, cell[0])?;
                    self.preserve(1, cell[1])?;
                    return self.scroll(cell);
                }
                return self.change(cell, false);
            }
            Limit | LimitExtend => target[axis] = if dir < 0 { 0 } else { counts[axis] - 1 },
            Page | PageExtend => {}
            _ => target[axis] = target[axis].saturating_add(dir),
        }
        for i in 0..2 {
            target[i] = target[i].clamp(0, counts[i] - 1);
        }
        if mode == Lead && self.multiple(axis)? {
            self.move_lead(axis, target[axis])?;
            if lead[1 - axis] == -1 {
                self.move_lead(1 - axis, 0)?;
            }
            return self.scroll(target);
        }
        self.change(target, matches!(mode, Extend | LimitExtend | PageExtend))
    }
}
pub trait Command {
    type Error;
    fn lead(&mut self, axis: usize) -> Result<i32, Self::Error>;
    fn selected(&mut self, cell: [i32; 2]) -> Result<bool, Self::Error>;
    fn change(&mut self, cell: [i32; 2], toggle: bool, extend: bool) -> Result<(), Self::Error>;
    fn anchor(&mut self, axis: usize) -> Result<i32, Self::Error>;
    fn set_anchor(&mut self, axis: usize, i: i32) -> Result<(), Self::Error>;
    fn adjusting(&mut self, axis: usize, b: bool) -> Result<(), Self::Error>;
    fn all(&mut self) -> Result<(), Self::Error>;
    fn clear(&mut self) -> Result<(), Self::Error>;
    fn cancel(&mut self) -> Result<(), Self::Error>;
    fn start(&mut self, cell: [i32; 2]) -> Result<(), Self::Error>;
    fn header(&mut self) -> Result<(), Self::Error>;
    fn command(&mut self, k: Key) -> Result<(), Self::Error> {
        match k {
            All => return self.all(),
            Clear => return self.clear(),
            Cancel => return self.cancel(),
            Header => return self.header(),
            _ => {}
        }
        let cell = [self.lead(0)?, self.lead(1)?];
        if k == Start {
            return self.start(cell);
        }
        if k == Add {
            if !self.selected(cell)? {
                let anchors = [self.anchor(0)?, self.anchor(1)?];
                self.adjusting(0, true)?;
                self.adjusting(1, true)?;
                self.change(cell, true, false)?;
                self.set_anchor(0, anchors[0])?;
                self.set_anchor(1, anchors[1])?;
                self.adjusting(0, false)?;
                self.adjusting(1, false)?;
            }
            return Ok(());
        }
        self.change(cell, k == Toggle, k == ExtendTo)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tab_cycles_sparse_selection() {
        let s = [Some(&[0, 3][..]), Some(&[1, 4][..])];
        assert_eq!(next_cell([4, 5], [0, 4], 1, 1, s), ([3, 1], true));
        assert_eq!(next_cell([4, 5], [0, 1], 0, -1, s), ([3, 4], true));
        assert_eq!(
            next_cell([4, 5], [0, 1], 1, 1, [Some(&[0]), Some(&[1])]),
            ([0, 2], false)
        );
        assert_eq!(
            next_cell([4, 5], [-1, -1], 1, -1, [None, None]),
            ([3, 4], false)
        );
    }
    #[test]
    fn rtl_reverses_screen_directions_but_not_tab() {
        assert_eq!(
            rtl(Move(1, 1, Lead)),
            Some("selectPreviousColumnChangeLead")
        );
        assert_eq!(rtl(Move(1, 1, Cell)), None);
        assert_eq!(page(1, -1, 8, 40, 15, 16, 20, 30), (8, 25));
    }
}
