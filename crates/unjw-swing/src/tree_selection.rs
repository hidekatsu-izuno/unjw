//! Selection over opaque tree path identities. Equality is supplied by the
//! caller, so application-defined TreePath components retain their semantics.
use std::collections::{BTreeSet, HashSet};
pub const SINGLE_TREE: i32 = 1;
pub const CONTIGUOUS_TREE: i32 = 2;
pub const DISCONTIGUOUS_TREE: i32 = 4;
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TreeSelectionEdit {
    Replace,
    Add,
    Remove,
    Clear,
    Reset,
}
#[derive(Debug, PartialEq, Eq)]
pub struct TreeSelectionChange {
    pub paths: Vec<usize>,
    pub lead: Option<usize>,
    pub changed: Vec<(usize, bool)>,
}
pub fn contiguous_paths(paths: &[usize], rows: Option<&[i32]>) -> bool {
    let Some(rows) = rows else { return true };
    let mut seen = BTreeSet::new();
    for &path in paths {
        let Some(&row) = rows.get(path) else {
            return false;
        };
        if row < 0 {
            return false;
        }
        seen.insert(row);
    }
    match (seen.first(), seen.last()) {
        (Some(&lo), Some(&hi)) => hi as usize - lo as usize + 1 == seen.len(),
        _ => true,
    }
}
/// Path numbers are indices in a caller-owned pool. Its prefix contains
/// the previous selection. A missing number represents a null argument.
pub fn tree_selection(
    edit: TreeSelectionEdit,
    mode: i32,
    old: usize,
    old_lead: Option<usize>,
    input: &[Option<usize>],
    rows: Option<&[i32]>,
) -> TreeSelectionChange {
    use TreeSelectionEdit::*;
    let mut paths: Vec<_> = (0..old).collect();
    let mut lead = old_lead;
    let mut changed = vec![];
    let mut seen = HashSet::new();
    let mut requested: Vec<_> = input
        .iter()
        .flatten()
        .copied()
        .filter(|p| seen.insert(*p))
        .collect();
    let continuous = mode == CONTIGUOUS_TREE;
    let mut op = edit;
    if op == Add && !input.is_empty() {
        if mode == SINGLE_TREE
            || continuous && !contiguous_paths(&[paths.as_slice(), &requested].concat(), rows)
        {
            op = Replace;
        }
    }
    if op == Reset {
        if mode == SINGLE_TREE && old > 1 {
            requested = vec![0];
            op = Replace;
        } else if continuous && let Some(mapping) = rows {
            let mut mapped: Vec<_> = mapping
                .iter()
                .copied()
                .take(old)
                .enumerate()
                .filter(|(_, r)| *r >= 0)
                .collect();
            mapped.sort_by_key(|&(_, r)| r);
            if let Some(i) = mapped.windows(2).position(|w| w[1].1 - w[0].1 > 1) {
                requested = mapped[..=i].iter().map(|&(p, _)| p).collect();
                op = Replace;
            }
        }
    }
    match op {
        Replace => {
            if (mode == SINGLE_TREE && edit != Reset)
                || (continuous && !contiguous_paths(&requested, rows))
            {
                requested = input.first().copied().flatten().into_iter().collect();
            }
            let keep: HashSet<_> = requested.iter().copied().collect();
            changed.extend(
                requested
                    .iter()
                    .copied()
                    .filter(|&p| p >= old)
                    .map(|p| (p, true)),
            );
            changed.extend((0..old).filter(|p| !keep.contains(p)).map(|p| (p, false)));
            paths = requested;
            lead = paths.last().copied();
        }
        Add => {
            for p in requested.into_iter().filter(|&p| p >= old) {
                changed.push((p, true));
                paths.push(p);
            }
            if !changed.is_empty() {
                lead = input.iter().rev().flatten().next().copied();
            }
        }
        Remove | Clear => {
            paths.retain(|p| !seen.contains(p));
            if op == Clear || continuous && !contiguous_paths(&paths, rows) {
                paths.clear();
                changed.extend((0..old).map(|p| (p, false)));
            } else {
                seen.clear();
                changed.extend(
                    input
                        .iter()
                        .rev()
                        .flatten()
                        .copied()
                        .filter(|&p| p < old && seen.insert(p))
                        .map(|p| (p, false)),
                );
            }
            if !changed.is_empty() {
                lead = paths.last().copied();
            }
        }
        Reset => {}
    }
    TreeSelectionChange {
        paths,
        lead,
        changed,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use TreeSelectionEdit::*;
    #[test]
    fn mode_changes_and_deltas() {
        let rows = Some(&[3, 4, 5, 7][..]);
        let r = tree_selection(
            Replace,
            4,
            2,
            Some(1),
            &[Some(1), None, Some(2), Some(2)],
            rows,
        );
        assert_eq!(r.paths, [1, 2]);
        assert_eq!(r.changed, [(2, true), (0, false)]);
        let r = tree_selection(Add, 2, 2, Some(1), &[Some(3)], rows);
        assert_eq!(r.paths, [3]);
        assert_eq!(r.lead, Some(3));
        let r = tree_selection(Remove, 2, 3, Some(2), &[Some(1)], rows);
        assert!(r.paths.is_empty());
        assert_eq!(r.changed, [(0, false), (1, false), (2, false)]);
        let r = tree_selection(Reset, 2, 4, Some(3), &[], rows);
        assert_eq!(r.paths, [0, 1, 2]);
        let r = tree_selection(Add, 1, 2, Some(1), &[None, Some(3)], rows);
        assert!(r.paths.is_empty());
    }
}
