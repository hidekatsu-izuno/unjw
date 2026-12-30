use super::EventListenerList;
use std::collections::BTreeSet;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    Single,
    SingleInterval,
    #[default]
    MultipleIntervals,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ListSelectionEvent {
    pub first: usize,
    pub last: usize,
    pub adjusting: bool,
}

#[derive(Default)]
pub struct DefaultListSelectionModel {
    mode: SelectionMode,
    selected: BTreeSet<usize>,
    anchor: Option<usize>,
    lead: Option<usize>,
    adjusting: bool,
    pending: Option<(usize, usize)>,
    pub events: EventListenerList<ListSelectionEvent>,
}
impl DefaultListSelectionModel {
    pub fn selected(&self) -> &BTreeSet<usize> {
        &self.selected
    }
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }
    pub fn lead(&self) -> Option<usize> {
        self.lead
    }
    pub fn set_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
        if mode != SelectionMode::MultipleIntervals
            && let Some(&first) = self.selected.first()
        {
            let mut last = first;
            if mode == SelectionMode::SingleInterval {
                for &i in self.selected.iter().skip(1) {
                    if i != last + 1 {
                        break;
                    }
                    last = i;
                }
            }
            if Some(&last) != self.selected.last() {
                self.set_interval(first, last);
            }
        }
    }
    pub fn set_adjusting(&mut self, adjusting: bool) {
        self.adjusting = adjusting;
        if !adjusting && let Some((first, last)) = self.pending.take() {
            self.events.fire(ListSelectionEvent {
                first,
                last,
                adjusting,
            });
        }
    }
    fn update(&mut self, anchor: Option<usize>, lead: Option<usize>, next: BTreeSet<usize>) {
        let mut changes = self
            .selected
            .symmetric_difference(&next)
            .copied()
            .chain(
                [self.anchor, anchor]
                    .into_iter()
                    .flatten()
                    .filter(|_| self.anchor != anchor),
            )
            .chain(
                [self.lead, lead]
                    .into_iter()
                    .flatten()
                    .filter(|_| self.lead != lead),
            );
        let Some(start) = changes.next() else {
            return;
        };
        let (first, last) = changes.fold((start, start), |(lo, hi), i| (lo.min(i), hi.max(i)));
        self.selected = next;
        self.anchor = anchor;
        self.lead = lead;
        if self.adjusting {
            let (lo, hi) = self.pending.unwrap_or((first, last));
            self.pending = Some((lo.min(first), hi.max(last)));
        }
        self.events.fire(ListSelectionEvent {
            first,
            last,
            adjusting: self.adjusting,
        });
    }
    pub fn clear(&mut self) {
        self.update(self.anchor, self.lead, BTreeSet::new());
    }
    pub fn set_interval(&mut self, a: usize, b: usize) {
        let a = if self.mode == SelectionMode::Single {
            b
        } else {
            a
        };
        self.update(Some(a), Some(b), (a.min(b)..=a.max(b)).collect());
    }
    pub fn add_interval(&mut self, a: usize, b: usize) {
        let (lo, hi) = (a.min(b), a.max(b));
        if self.mode == SelectionMode::Single
            || (self.mode == SelectionMode::SingleInterval
                && (self
                    .selected
                    .first()
                    .is_some_and(|&x| x > hi.saturating_add(1))
                    || self
                        .selected
                        .last()
                        .is_some_and(|&x| x.saturating_add(1) < lo)))
        {
            return self.set_interval(a, b);
        }
        let mut next = self.selected.clone();
        next.extend(lo..=hi);
        self.update(Some(a), Some(b), next);
    }
    pub fn remove_interval(&mut self, a: usize, b: usize) {
        let (lo, mut hi) = (a.min(b), a.max(b));
        if self.mode != SelectionMode::MultipleIntervals
            && self.selected.first().is_some_and(|&x| x < lo)
        {
            hi = usize::MAX;
        }
        let mut next = self.selected.clone();
        next.retain(|i| !(lo..=hi).contains(i));
        self.update(Some(a), Some(b), next);
    }
}

/// SingleSelectionModel uses -1 as its only sentinel. In particular, the
/// local implementation accepts other negative values as selected indices.
pub struct DefaultSingleSelectionModel {
    index: i32,
    pub changes: EventListenerList<i32>,
}

impl Default for DefaultSingleSelectionModel {
    fn default() -> Self {
        Self {
            index: -1,
            changes: Default::default(),
        }
    }
}

impl DefaultSingleSelectionModel {
    pub fn selected_index(&self) -> i32 {
        self.index
    }
    pub fn is_selected(&self) -> bool {
        self.index != -1
    }
    pub fn clear_selection(&mut self) {
        self.set_selected_index(-1);
    }
    pub fn set_selected_index(&mut self, index: i32) {
        if self.index != index {
            self.index = index;
            self.changes.fire(index);
        }
    }
}

/// The VM owns listener references. Return the updated value and notify flag.
pub fn update_single_selection(old: i32, next: i32) -> (i32, i32) {
    let mut model = DefaultSingleSelectionModel {
        index: old,
        changes: Default::default(),
    };
    model.set_selected_index(next);
    (model.index, i32::from(model.index != old))
}
