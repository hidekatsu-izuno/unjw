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
    pub(crate) revision: u64,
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
    pub(crate) fn update(
        &mut self,
        anchor: Option<usize>,
        lead: Option<usize>,
        next: BTreeSet<usize>,
    ) {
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
        self.revision = self.revision.wrapping_add(1);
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

impl DefaultListSelectionModel {
    pub fn insert_index_interval(&mut self, index: usize, length: usize, before: bool) {
        if length == 0 {
            return;
        }
        let Some(at) = index.checked_add(usize::from(!before)) else {
            return;
        };
        let shift = |i: usize| if i >= at { i.saturating_add(length) } else { i };
        let mut next: BTreeSet<_> = self.selected.iter().copied().map(shift).collect();
        if self.mode != SelectionMode::Single && self.selected.contains(&index) {
            next.extend(at..at.saturating_add(length))
        }
        self.update(self.anchor.map(shift), self.lead.map(shift), next)
    }
    pub fn remove_index_interval(&mut self, a: usize, b: usize) {
        let (lo, hi) = (a.min(b), a.max(b));
        let shift = |i: usize| {
            if i > hi {
                Some(i - (hi - lo) - 1)
            } else if i >= lo && i != 0 {
                lo.checked_sub(1)
            } else {
                Some(i)
            }
        };
        let next = self
            .selected
            .iter()
            .copied()
            .filter(|&i| i < lo || i > hi)
            .filter_map(shift)
            .collect();
        self.update(self.anchor.and_then(shift), self.lead.and_then(shift), next)
    }
    pub fn set_anchor_selection_index(&mut self, anchor: Option<usize>) {
        self.update(anchor, self.lead, self.selected.clone())
    }
    pub fn move_lead_selection_index(&mut self, lead: Option<usize>) {
        if self.anchor.is_some() == lead.is_some() {
            self.update(self.anchor, lead, self.selected.clone())
        }
    }
    pub fn set_lead_selection_index(&mut self, lead: Option<usize>) {
        let (Some(anchor), Some(to)) = (self.anchor, lead) else {
            return self.move_lead_selection_index(lead);
        };
        let from = self.lead.unwrap_or(to);
        let select = self.mode == SelectionMode::Single || self.selected.contains(&anchor);
        let mut next = self.selected.clone();
        let old = anchor.min(from)..=anchor.max(from);
        if select {
            next.retain(|v| !old.contains(v))
        } else {
            next.extend(old)
        }
        let anchor = if self.mode == SelectionMode::Single {
            to
        } else {
            anchor
        };
        let new = anchor.min(to)..=anchor.max(to);
        if select {
            next.extend(new)
        } else {
            next.retain(|v| !new.contains(v))
        }
        self.update(Some(anchor), lead, next)
    }
}
pub trait SingleSelectionModel {
    fn selected_index(&self) -> i32;
    fn set_selected_index(&mut self, index: i32);
    fn clear_selection(&mut self) {
        self.set_selected_index(-1)
    }
    fn is_selected(&self) -> bool {
        self.selected_index() != -1
    }
    fn listeners(&self) -> &EventListenerList<i32>;
}
impl SingleSelectionModel for DefaultSingleSelectionModel {
    fn selected_index(&self) -> i32 {
        self.index
    }
    fn set_selected_index(&mut self, index: i32) {
        DefaultSingleSelectionModel::set_selected_index(self, index)
    }
    fn listeners(&self) -> &EventListenerList<i32> {
        &self.changes
    }
}
pub trait ListSelectionModel {
    fn selected(&self) -> &BTreeSet<usize>;
    fn mode(&self) -> SelectionMode;
    fn set_mode(&mut self, mode: SelectionMode);
    fn anchor(&self) -> Option<usize>;
    fn lead(&self) -> Option<usize>;
    fn adjusting(&self) -> bool;
    fn set_adjusting(&mut self, value: bool);
    fn set_interval(&mut self, a: usize, b: usize);
    fn add_interval(&mut self, a: usize, b: usize);
    fn remove_interval(&mut self, a: usize, b: usize);
    fn insert_index_interval(&mut self, index: usize, length: usize, before: bool);
    fn remove_index_interval(&mut self, a: usize, b: usize);
    fn clear(&mut self);
    fn listeners(&self) -> &EventListenerList<ListSelectionEvent>;
    fn selected_indices(&self) -> Vec<usize> {
        self.selected().iter().copied().collect()
    }
    fn selected_items_count(&self) -> usize {
        self.selected().len()
    }
    fn min_selection_index(&self) -> Option<usize> {
        self.selected().first().copied()
    }
    fn max_selection_index(&self) -> Option<usize> {
        self.selected().last().copied()
    }
    fn is_selected_index(&self, i: usize) -> bool {
        self.selected().contains(&i)
    }
}
impl ListSelectionModel for DefaultListSelectionModel {
    fn selected(&self) -> &BTreeSet<usize> {
        &self.selected
    }
    fn mode(&self) -> SelectionMode {
        self.mode
    }
    fn set_mode(&mut self, mode: SelectionMode) {
        self.set_mode(mode)
    }
    fn anchor(&self) -> Option<usize> {
        self.anchor
    }
    fn lead(&self) -> Option<usize> {
        self.lead
    }
    fn adjusting(&self) -> bool {
        self.adjusting
    }
    fn set_adjusting(&mut self, value: bool) {
        self.set_adjusting(value)
    }
    fn set_interval(&mut self, a: usize, b: usize) {
        self.set_interval(a, b)
    }
    fn add_interval(&mut self, a: usize, b: usize) {
        self.add_interval(a, b)
    }
    fn remove_interval(&mut self, a: usize, b: usize) {
        self.remove_interval(a, b)
    }
    fn insert_index_interval(&mut self, index: usize, length: usize, before: bool) {
        self.insert_index_interval(index, length, before)
    }
    fn remove_index_interval(&mut self, a: usize, b: usize) {
        self.remove_index_interval(a, b)
    }
    fn clear(&mut self) {
        self.clear()
    }
    fn listeners(&self) -> &EventListenerList<ListSelectionEvent> {
        &self.events
    }
}

impl DefaultListSelectionModel {
    pub(crate) fn select_all_preserving_lead(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        let anchor = self.anchor.filter(|&i| i < count);
        let lead = self.lead.filter(|&i| i < count);
        let adjusting = self.adjusting;
        self.set_adjusting(true);
        self.set_interval(0, count - 1);
        self.update(anchor, lead, self.selected.clone());
        self.set_adjusting(adjusting);
    }
}
