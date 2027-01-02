//! Capture positions for live NFA threads. The match start travels on the
//! thread, so no row is needed until a subgroup actually captures something.
#[cfg(test)]
use super::super::measure;

#[derive(Default)]
pub(super) struct Captures {
    width: usize,
    positions: Vec<i32>,
    users: Vec<usize>,
    free: Vec<usize>,
}

// Intentionally not Copy. A fork shares its row until either branch writes.
pub(super) struct Row(usize);
impl Row {
    pub(super) const EMPTY: Self = Self(usize::MAX);
}

impl Captures {
    pub(super) fn reset(&mut self, groups: usize) {
        self.width = 2 * groups;
        self.positions.clear();
        self.users.clear();
        self.free.clear();
    }

    pub(super) fn bytes(&self) -> usize {
        self.positions.capacity() * size_of::<i32>()
            + (self.users.capacity() + self.free.capacity()) * size_of::<usize>()
    }

    pub(super) fn share(&mut self, row: &Row) -> Row {
        if row.0 != Row::EMPTY.0 {
            self.users[row.0] += 1;
        }
        Row(row.0)
    }

    pub(super) fn release(&mut self, row: Row) {
        if row.0 != Row::EMPTY.0 {
            let count = &mut self.users[row.0];
            *count -= 1;
            if *count == 0 {
                #[cfg(test)]
                measure::grow(measure::Buffer::Captures, &self.free, self.free.len() + 1);
                self.free.push(row.0);
            }
        }
    }

    fn allocate(&mut self) -> usize {
        if let Some(i) = self.free.pop() {
            self.users[i] = 1;
            i
        } else {
            let i = self.users.len();
            #[cfg(test)]
            measure::grow(measure::Buffer::Captures, &self.users, self.users.len() + 1);
            self.users.push(1);
            #[cfg(test)]
            measure::grow(
                measure::Buffer::Captures,
                &self.positions,
                self.positions.len() + self.width,
            );
            self.positions.resize(self.positions.len() + self.width, -1);
            i
        }
    }

    pub(super) fn save(&mut self, row: &mut Row, slot: usize, at: i32) {
        if row.0 == Row::EMPTY.0 {
            row.0 = self.allocate();
            let start = row.0 * self.width;
            self.positions[start..start + self.width].fill(-1);
        } else if self.users[row.0] > 1 {
            let start = row.0 * self.width;
            self.users[row.0] -= 1;
            row.0 = self.allocate();
            self.positions
                .copy_within(start..start + self.width, row.0 * self.width);
        }
        self.positions[row.0 * self.width + (slot - 2)] = at;
    }

    pub(super) fn append(&self, row: &Row, output: &mut Vec<i32>) {
        if row.0 == Row::EMPTY.0 {
            output.resize(2 + self.width, -1);
        } else {
            let start = row.0 * self.width;
            output.extend_from_slice(&self.positions[start..start + self.width]);
        }
    }
}
