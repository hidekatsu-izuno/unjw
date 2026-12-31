//! Compact list selection state for a guest model. Each run is inclusive.
//! A snapshot is an ordinary int[] so clones and GC need no host handle.
type Run = (i32, i32);
#[derive(Clone, Default, Debug, PartialEq)]
struct Runs(Vec<Run>);
impl Runs {
    fn contains(&self, i: i32) -> bool {
        let k = self.0.partition_point(|&(_, end)| end < i);
        self.0.get(k).is_some_and(|&(first, _)| first <= i)
    }
    fn from_unsorted(mut runs: Vec<Run>) -> Self {
        runs.sort_unstable();
        let mut out: Vec<Run> = vec![];
        for (a, b) in runs {
            if a > b {
                continue;
            }
            if let Some(last) = out.last_mut()
                && a <= last.1.saturating_add(1)
            {
                last.1 = last.1.max(b);
            } else {
                out.push((a, b));
            }
        }
        Self(out)
    }
    fn assign(&mut self, (a, b): Run, on: bool) {
        if on {
            self.0.push((a, b));
            *self = Self::from_unsorted(std::mem::take(&mut self.0));
        } else {
            let mut out = vec![];
            for &(x, y) in &self.0 {
                if y < a || x > b {
                    out.push((x, y));
                    continue;
                }
                if x < a {
                    out.push((x, a - 1));
                }
                if y > b {
                    out.push((b + 1, y));
                }
            }
            self.0 = out;
        }
    }
    // The first and last changed index must be a boundary of either set
    // or immediately adjacent to one.
    fn changes<'a>(&'a self, next: &'a Self) -> impl Iterator<Item = i32> + 'a {
        self.0
            .iter()
            .chain(&next.0)
            .flat_map(|&(a, b)| [a - 1, a, b, b.saturating_add(1)])
            .filter(move |&i| self.contains(i) != next.contains(i))
    }
}

pub const SELECTION_METHODS: &[(&str, &str)] = &[
    ("<init>", "()V"),
    ("getMinSelectionIndex", "()I"),
    ("getMaxSelectionIndex", "()I"),
    ("getSelectionMode", "()I"),
    ("getValueIsAdjusting", "()Z"),
    ("getAnchorSelectionIndex", "()I"),
    ("getLeadSelectionIndex", "()I"),
    ("isSelectionEmpty", "()Z"),
    ("isSelectedIndex", "(I)Z"),
    ("setSelectionMode", "(I)V"),
    ("setValueIsAdjusting", "(Z)V"),
    ("clearSelection", "()V"),
    ("setSelectionInterval", "(II)V"),
    ("addSelectionInterval", "(II)V"),
    ("removeSelectionInterval", "(II)V"),
    ("insertIndexInterval", "(IIZ)V"),
    ("removeIndexInterval", "(II)V"),
    ("setAnchorSelectionIndex", "(I)V"),
    ("setLeadSelectionIndex", "(I)V"),
    ("getSelectedItemsCount", "()I"),
    ("getSelectedIndices", "()[I"),
    ("moveLeadSelectionIndex", "(I)V"),
    ("isLeadAnchorNotificationEnabled", "()Z"),
    ("setLeadAnchorNotificationEnabled", "(Z)V"),
];

#[derive(Debug)]
pub struct SelectionUpdate {
    pub state: Vec<i32>,
    pub indices: Option<Vec<(i32, i32)>>,
    pub result: i32,
    pub first: i32,
    pub last: i32,
    pub adjusting: i32,
}

fn bounds(a: i32, b: i32) -> Run {
    (a.min(b), a.max(b))
}
/// Negative first indices distinguish no event (-1), bad mode (-2), and
/// invalid bounds (-3). The returned state replaces the old one atomically.
pub fn selection_update(state: &[i32], op: i32, a: i32, b: i32, c: i32) -> Option<SelectionUpdate> {
    let name = SELECTION_METHODS.get(op as usize)?.0;
    let mut out = SelectionUpdate {
        state: vec![],
        indices: None,
        result: 0,
        first: -1,
        last: -1,
        adjusting: 0,
    };
    if name == "<init>" {
        out.state = vec![2, -1, -1, 0, 1, -1, -1];
        return Some(out);
    }
    let &[
        mut mode,
        mut anchor,
        mut lead,
        mut adjusting,
        mut notify,
        mut low,
        mut high,
        ref data @ ..,
    ] = state
    else {
        return None;
    };
    if data.len() % 2 != 0 {
        return None;
    }
    let mut runs = vec![];
    for pair in data.chunks_exact(2) {
        let (x, y) = (pair[0], pair[1]);
        if x < 0 || x > y || runs.last().is_some_and(|&(_, end)| x <= end) {
            return None;
        }
        runs.push((x, y));
    }
    let old = Runs(runs);
    let mut next = old.clone();
    let min = old.0.first().map_or(-1, |r| r.0);
    let max = old.0.last().map_or(-1, |r| r.1);
    let (lo, hi) = bounds(a, b);
    let old_markers = (anchor, lead);
    match name {
        "getMinSelectionIndex" => out.result = min,
        "getMaxSelectionIndex" => out.result = max,
        "getSelectionMode" => out.result = mode,
        "getValueIsAdjusting" => out.result = adjusting,
        "getAnchorSelectionIndex" => out.result = anchor,
        "getLeadSelectionIndex" => out.result = lead,
        "isSelectionEmpty" => out.result = i32::from(min == -1),
        "isSelectedIndex" => out.result = i32::from(old.contains(a)),
        "isLeadAnchorNotificationEnabled" => out.result = notify,
        "setLeadAnchorNotificationEnabled" => notify = a,
        "getSelectedItemsCount" => {
            out.result = old
                .0
                .iter()
                .map(|&(x, y)| i64::from(y - x) + 1)
                .sum::<i64>() as i32
        }
        "getSelectedIndices" => {
            // Keep the intervals compressed across the host boundary. Only
            // the caller's result array needs one entry per selected item.
            out.result = i32::try_from(
                old.0
                    .iter()
                    .map(|&(x, y)| i64::from(y - x) + 1)
                    .sum::<i64>(),
            )
            .ok()?;
            out.indices = Some(old.0);
            return Some(out);
        }
        "setSelectionMode" => {
            if !(0..=2).contains(&a) {
                out.first = -2;
                return Some(out);
            }
            if a < mode && min != -1 {
                anchor = min;
                lead = if a == 0 { min } else { old.0[0].1 };
                next = Runs(vec![(anchor, lead)]);
            }
            mode = a;
        }
        "setValueIsAdjusting" => {
            if adjusting != a && a == 0 {
                out.first = low;
                out.last = high;
                low = -1;
                high = -1;
            }
            adjusting = a;
        }
        "clearSelection" => next.0.clear(),
        "setSelectionInterval" | "addSelectionInterval" | "removeSelectionInterval" => {
            if a != -1 && b != -1 {
                if lo < 0 {
                    out.first = -3;
                    return Some(out);
                }
                anchor = a;
                lead = b;
                if name == "removeSelectionInterval" {
                    next.assign(
                        (
                            lo,
                            if mode != 2 && min < lo {
                                hi.max(max)
                            } else {
                                hi
                            },
                        ),
                        false,
                    );
                } else if mode == 0 {
                    anchor = b;
                    next = Runs(vec![(b, b)]);
                } else if name == "setSelectionInterval"
                    || mode == 1 && (min > hi.saturating_add(1) || lo > max.saturating_add(1))
                {
                    next = Runs(vec![(lo, hi)]);
                } else {
                    next.assign((lo, hi), true);
                }
            }
        }
        "insertIndexInterval" => {
            if lo < 0 {
                out.first = -3;
                return Some(out);
            }
            if b != 0 && a != i32::MAX {
                let at = if c != 0 { a } else { a + 1 };
                let mut pieces = vec![];
                for &(x, y) in &old.0 {
                    if x < at {
                        pieces.push((x, y.min(at - 1)));
                    }
                    if y >= at
                        && let Some(start) = x.max(at).checked_add(b)
                    {
                        pieces.push((start, y.saturating_add(b)));
                    }
                }
                if mode != 0 && old.contains(a) {
                    pieces.push((at, at.saturating_add(b - 1)));
                }
                next = Runs::from_unsorted(pieces);
                for i in [&mut anchor, &mut lead] {
                    if *i >= at {
                        *i = i.saturating_add(b);
                    }
                }
            }
        }
        "removeIndexInterval" => {
            if lo < 0 {
                out.first = -3;
                return Some(out);
            }
            let mut pieces = vec![];
            for &(x, y) in &old.0 {
                if x < lo {
                    pieces.push((x, y.min(lo - 1)));
                }
                if y > hi {
                    pieces.push((lo + (x - hi - 1).max(0), lo + (y - hi - 1)));
                }
            }
            next = Runs::from_unsorted(pieces);
            for i in [&mut anchor, &mut lead] {
                if *i > hi {
                    *i -= hi - lo + 1;
                } else if *i >= lo && *i != 0 {
                    *i = lo - 1;
                }
            }
        }
        "setAnchorSelectionIndex" => anchor = a,
        "moveLeadSelectionIndex" | "setLeadSelectionIndex" => {
            if (a == -1) == (anchor == -1) {
                if name == "setLeadSelectionIndex" && a != -1 {
                    if anchor < 0 || a < 0 {
                        out.first = -3;
                        return Some(out);
                    }
                    let select = mode == 0 || old.contains(anchor);
                    next.assign(bounds(anchor, if lead < 0 { a } else { lead }), !select);
                    if mode == 0 {
                        anchor = a;
                    }
                    next.assign(bounds(anchor, a), select);
                }
                lead = a;
            }
        }
        _ => return None,
    }
    let markers = [(old_markers.0, anchor), (old_markers.1, lead)]
        .into_iter()
        .filter(|&(x, y)| notify != 0 && x != y)
        .flat_map(|(x, y)| [x, y])
        .filter(|&i| i >= 0);
    for i in old.changes(&next).chain(markers) {
        out.first = if out.first < 0 { i } else { out.first.min(i) };
        out.last = out.last.max(i);
    }
    if adjusting != 0 && out.first >= 0 {
        low = if low < 0 {
            out.first
        } else {
            low.min(out.first)
        };
        high = high.max(out.last);
    }
    out.adjusting = adjusting;
    out.state
        .extend([mode, anchor, lead, adjusting, notify, low, high]);
    for (x, y) in next.0 {
        out.state.extend([x, y]);
    }
    Some(out)
}
