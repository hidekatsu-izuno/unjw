use std::collections::{HashMap, HashSet};

use anyhow::{Result, ensure};

use super::{Assignment, BodyEmitter, ControlFlow, Label};
use crate::java::compiler::emit::body::{FinalField, Local, LocalUse};

// A local declaration has its own ID even if its JVM slot is reused later.
// Most methods only need one word. Later declaration ids can be sparse
// after leaving nested scopes, so only allocate words with live entries.
#[derive(Clone, Default)]
pub(in crate::java::compiler::emit::body) struct Assignments {
    first: Word,
    more: HashMap<usize, Word>,
}

#[derive(Clone, Copy, Default)]
struct Word {
    present: u64,
    assigned: u64,
    // Inverted so zero-initialized entries are definitely unassigned.
    may_be_written: u64,
}

impl Word {
    fn merge(&mut self, other: Self) {
        self.present |= other.present;
        self.assigned &= other.assigned;
        self.may_be_written |= other.may_be_written;
    }
}

impl FromIterator<(usize, Assignment)> for Assignments {
    fn from_iter<T: IntoIterator<Item = (usize, Assignment)>>(iter: T) -> Self {
        let mut states = Self::default();
        for (id, state) in iter {
            let word = if id < 64 {
                &mut states.first
            } else {
                states.more.entry(id / 64).or_default()
            };
            let mask = 1u64 << (id % 64);
            word.present |= mask;
            word.assigned =
                (word.assigned & !mask) | (u64::from(state.definitely_assigned()) << (id % 64));
            word.may_be_written = (word.may_be_written & !mask)
                | (u64::from(!state.definitely_unassigned()) << (id % 64));
        }
        states
    }
}

impl Assignments {
    pub(in crate::java::compiler::emit::body) fn get(&self, id: &usize) -> Option<Assignment> {
        let word = if *id < 64 {
            &self.first
        } else {
            self.more.get(&(id / 64))?
        };
        let mask = 1u64 << (id % 64);
        if word.present & mask == 0 {
            return None;
        }
        Some(
            match (word.assigned & mask != 0, word.may_be_written & mask != 0) {
                (false, false) => Assignment::Unassigned,
                (false, true) => Assignment::MaybeAssigned,
                (true, false) => Assignment::Vacuous,
                (true, true) => Assignment::Assigned,
            },
        )
    }

    fn merge_write(&mut self, id: usize) {
        let word = if id < 64 {
            &mut self.first
        } else if let Some(word) = self.more.get_mut(&(id / 64)) {
            word
        } else {
            return;
        };
        word.may_be_written |= word.present & (1u64 << (id % 64));
    }
}

#[derive(Default)]
pub(super) struct LoopEntry {
    unassigned: HashSet<usize>,
    repeated_assignments: Vec<usize>,
    writes_start: usize,
}

fn merge(left: &mut Assignments, right: &Assignments) {
    left.first.merge(right.first);
    for (index, word) in &mut left.more {
        word.merge(right.more.get(index).copied().unwrap_or_default());
    }
    for (&index, &word) in &right.more {
        left.more.entry(index).or_insert_with(|| {
            let mut added = Word::default();
            added.merge(word);
            added
        });
    }
}

fn merge_state(left: Assignment, right: Assignment) -> Assignment {
    match (left, right) {
        (Assignment::Vacuous, other) | (other, Assignment::Vacuous) => other,
        (left, right) if left == right => left,
        _ => Assignment::MaybeAssigned,
    }
}

impl Local {
    fn note_reassignment(&self, name: &str) -> Result<()> {
        ensure!(!self.is_final, "assignment to a final variable {name}");
        ensure!(
            self.usage.get() != LocalUse::Captured,
            "assignment to a captured variable: {name}"
        );
        ensure!(
            self.usage.get() != LocalUse::Resource,
            "assignment to a variable used as a try-with-resources resource: {name}"
        );
        self.usage.set(LocalUse::Written);
        Ok(())
    }
}

impl ControlFlow {
    pub(in crate::java::compiler::emit::body) fn assignment_id(&mut self) -> usize {
        let id = self.next_assignment_id;
        self.next_assignment_id += 1;
        id
    }
}

impl BodyEmitter<'_, '_, '_> {
    pub(in crate::java::compiler::emit) fn track_blank_finals(
        &mut self,
        is_static: bool,
        assigned: bool,
    ) {
        self.initializing_finals = true;
        for (name, &static_field) in &self.class.blank_finals {
            if is_static == static_field {
                self.final_fields.insert(
                    name.clone(),
                    FinalField {
                        id: self.flow.assignment_id(),
                        assignment: if assigned {
                            Assignment::Assigned
                        } else {
                            Assignment::Unassigned
                        },
                    },
                );
            }
        }
    }

    pub(in crate::java::compiler::emit::body) fn assign_final(&mut self, name: &str) -> Result<()> {
        let field = self
            .final_fields
            .get_mut(name)
            .expect("tracked blank final field");
        ensure!(
            field.assignment.definitely_unassigned(),
            "final field {name} may already have been assigned"
        );
        self.flow.writes.push((field.id, field.assignment));
        field.assignment = Assignment::Assigned;
        Ok(())
    }

    pub(in crate::java::compiler::emit::body) fn assign_local(
        &mut self,
        name: Option<&str>,
        update: bool,
    ) -> Result<()> {
        let Some(name) = name else {
            return Ok(());
        };
        let local = self
            .locals
            .get_mut(name)
            .expect("assignment target in scope");
        let first_assignment = !update
            && local.assignment.definitely_unassigned()
            && (local.blank || (local.assignment == Assignment::Vacuous && !local.is_final));
        if !first_assignment {
            local.note_reassignment(name)?;
        }
        if let Some(id) = local.assignment_id {
            self.flow.writes.push((id, local.assignment));
        }
        local.assignment = Assignment::Assigned;
        Ok(())
    }

    pub(in crate::java::compiler::emit::body) fn assignments(&self) -> Assignments {
        self.locals
            .values()
            .filter_map(|local| local.assignment_id.map(|id| (id, local.assignment)))
            .chain(
                self.final_fields
                    .values()
                    .map(|field| (field.id, field.assignment)),
            )
            .collect()
    }

    pub(in crate::java::compiler::emit::body) fn restore_assignments(
        &mut self,
        state: &Assignments,
    ) {
        for local in self.locals.values_mut() {
            if let Some(id) = local.assignment_id {
                local.assignment = state.get(&id).unwrap_or_default();
            }
        }
        for field in self.final_fields.values_mut() {
            field.assignment = state.get(&field.id).unwrap_or_default();
        }
    }

    pub(super) fn branch_assignments(&mut self, label: Label) -> Result<()> {
        if let Some(entry) = &mut self.flow.labels[label.0].loop_entry {
            // Analyze unassignment on the loop's first pass, then check
            // whether any writes can reach a later iteration.
            // An impossible condition makes a blank final definitely
            // unassigned at that write on every pass, even if the loop
            // head loses definite unassignment after merging the branches.
            let writes = &self.flow.writes[entry.writes_start..];
            let can_repeat = |id| writes.iter().any(|&(written, before)| {
                written == id && before != Assignment::Vacuous
            });
            for (name, local) in &self.locals {
                if let Some(id) = local.assignment_id
                    && !local.assignment.definitely_unassigned()
                    && entry.unassigned.contains(&id)
                {
                    if can_repeat(id) {
                        local.note_reassignment(name)?;
                        entry.unassigned.remove(&id);
                    }
                    if !entry.repeated_assignments.contains(&id) {
                        entry.repeated_assignments.push(id);
                    }
                }
            }
            for (name, field) in &self.final_fields {
                ensure!(
                    field.assignment.definitely_unassigned()
                        || !entry.unassigned.contains(&field.id)
                        || !can_repeat(field.id),
                    "final field {name} may be assigned again in the loop"
                );
            }
        } else if self.flow.labels[label.0].offset.is_none() {
            let current = self.assignments();
            let target = &mut self.flow.labels[label.0];
            target.last_predecessor = self.code.position();
            if let Some(incoming) = &mut target.assignments {
                merge(incoming, &current);
            } else {
                target.assignments = Some(current);
            }
        }
        Ok(())
    }

    pub(super) fn join_assignments(&mut self, label: Label) {
        if let Some(mut incoming) = self.flow.labels[label.0].assignments.take() {
            if self.reachable {
                merge(&mut incoming, &self.assignments());
            }
            self.restore_assignments(&incoming);
        }
    }

    pub(super) fn mark_loop_head(&mut self, label: Label) -> Result<()> {
        self.mark(label)?;
        let unassigned = self
            .locals
            .values()
            .filter(|local| local.assignment.definitely_unassigned())
            .filter_map(|local| local.assignment_id)
            .chain(
                self.final_fields
                    .values()
                    .filter(|field| field.assignment.definitely_unassigned())
                    .map(|field| field.id),
            )
            .collect();
        self.flow.labels[label.0].loop_entry = Some(LoopEntry {
            unassigned,
            writes_start: self.flow.writes.len(),
            ..LoopEntry::default()
        });
        Ok(())
    }

    pub(super) fn close_loop(&mut self, head: Label) {
        let start = self.flow.labels[head.0].offset.unwrap();
        let entry = self.flow.labels[head.0].loop_entry.take().unwrap();
        for id in entry.repeated_assignments {
            // Exit edges emitted before the back edge may also be taken
            // after a repeating iteration.
            for label in &mut self.flow.labels {
                if label.offset.is_none()
                    && label.last_predecessor >= start
                    && let Some(states) = label.assignments.as_mut()
                {
                    states.merge_write(id);
                }
            }
            if let Some(local) = self
                .locals
                .values_mut()
                .find(|local| local.assignment_id == Some(id))
            {
                local.assignment = merge_state(local.assignment, Assignment::Assigned);
            }
        }
    }

    pub(in crate::java::compiler::emit::body) fn write_count(&self) -> usize {
        self.flow.writes.len()
    }

    pub(in crate::java::compiler::emit::body) fn catch_assignments(
        &self,
        mut entry: Assignments,
        writes_start: usize,
    ) -> Assignments {
        // The handler can run before any instruction in the protected range
        // has completed, or after a write in that range.
        for &(id, _) in &self.flow.writes[writes_start..] {
            entry.merge_write(id);
        }
        entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_joins_preserve_all_states_and_missing_declarations() {
        use Assignment::*;
        let states = [
            None,
            Some(Assigned),
            Some(Unassigned),
            Some(MaybeAssigned),
            Some(Vacuous),
        ];
        for id in [0, 1, 63, 64, 65, 127, 128, 65535] {
            let neighbor = id ^ 1;
            for left in states {
                for right in states {
                    let mut actual: Assignments = left
                        .map(|s| (id, s))
                        .into_iter()
                        .chain([(neighbor, Assigned)])
                        .collect();
                    let incoming = right
                        .map(|s| (id, s))
                        .into_iter()
                        .chain([(neighbor, Assigned)])
                        .collect();
                    merge(&mut actual, &incoming);
                    let expected = left
                        .or(right)
                        .map(|_| merge_state(left.unwrap_or_default(), right.unwrap_or_default()));
                    assert!(actual.get(&id) == expected);
                    assert!(actual.get(&neighbor) == Some(Assigned));
                    actual.merge_write(id);
                    assert!(actual.get(&id) == expected.map(|s| merge_state(s, Assigned)));
                    assert!(actual.get(&neighbor) == Some(Assigned));
                }
            }
        }
    }
}
