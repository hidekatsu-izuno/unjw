//! Thai dictionary trie and segmentation of runs identified by the rule table.

use std::collections::HashSet;

use super::{
    point_at,
    rules::{Rules, category},
};

struct Trie {
    bmp_index: &'static [[u8; 2]],
    bmp: &'static [u8],
    supplementary: &'static [[u8; 4]],
    columns: usize,
    rows: &'static [[u8; 2]],
    bitmap_index: &'static [[u8; 2]],
    bitmap: &'static [[u8; 4]],
    shifts: &'static [u8],
    states: &'static [[u8; 2]],
}

const DATA: &[u8] = include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/thai-dictionary.bin"));

pub(super) fn available() -> bool {
    !DATA.is_empty() && crate::runtime_cli::locale_data::selection().is_none_or(|s| s.retains_tag("th"))
}

impl Trie {
    fn load() -> Self {
        let (version, data) = DATA.split_first_chunk::<4>().unwrap();
        assert_eq!(u32::from_be_bytes(*version), 1, "Thai dictionary version");
        let (length, mut data) = data.split_first_chunk::<4>().unwrap();
        assert_eq!(u32::from_be_bytes(*length) as usize, data.len());
        let bmp_index = table(&mut data);
        let bmp = table::<1>(&mut data).as_flattened();
        let (dimensions, reminder) = data.split_first_chunk::<8>().unwrap();
        let columns = u32::from_be_bytes(dimensions.as_chunks::<4>().0[0]) as usize;
        data = reminder;
        Self {
            bmp_index,
            bmp,
            columns,
            rows: table(&mut data),
            bitmap_index: table(&mut data),
            bitmap: table(&mut data),
            shifts: table::<1>(&mut data).as_flattened(),
            states: table(&mut data),
            supplementary: table(&mut data),
        }
    }

    fn next_state(&self, row: usize, column: usize) -> i16 {
        let bitmap_index = i16::from_be_bytes(self.bitmap_index[row]);
        let present = if bitmap_index < 0 {
            column == usize::from(bitmap_index.unsigned_abs())
        } else {
            let bits = u32::from_be_bytes(self.bitmap[bitmap_index as usize + column / 32]);
            bits & (1 << (column % 32)) != 0
        };
        if !present {
            return 0;
        }
        let physical = usize::from(u16::from_be_bytes(self.rows[row])) * self.columns;
        let shifted = column.wrapping_add_signed(isize::from(self.shifts[row] as i8));
        i16::from_be_bytes(self.states[physical + shifted])
    }
}

// The best path shares its prefix with the current output. Save only the
// positions actually removed while trying a different segmentation.
#[derive(Default)]
struct Checkpoint {
    shared: Option<usize>,
    removed: Vec<i32>,
}

impl Checkpoint {
    fn save(&mut self, len: usize) {
        self.shared = Some(len);
        self.removed.clear();
    }

    fn popped(&mut self, len: usize, position: i32) {
        if let Some(shared) = &mut self.shared
            && len < *shared
        {
            *shared = len;
            self.removed.push(position);
        }
    }

    fn restore(&mut self, output: &mut Vec<i32>) {
        let shared = self.shared.expect("saved Thai boundary path");
        output.truncate(shared);
        output.extend(self.removed.drain(..).rev());
        self.shared = Some(output.len());
    }
}

pub(super) struct Dictionary {
    trie: Trie,
    choices: Vec<i32>,
    rejected: HashSet<i32>,
    best: Checkpoint,
}

impl Dictionary {
    pub fn load() -> Self {
        Self {
            trie: Trie::load(),
            choices: Vec::new(),
            rejected: HashSet::new(),
            best: Checkpoint::default(),
        }
    }

    pub fn subdivide(
        &mut self,
        rules: &Rules,
        text: &[u16],
        start: usize,
        end: usize,
        output: &mut Vec<i32>,
    ) {
        let mut cursor = start;
        while cursor < end {
            let (point, width) = point_at(text, cursor);
            if rules.is_dictionary_character(point) {
                break;
            }
            cursor += width;
        }
        // Append directly to the caller's buffer, preserving earlier runs.
        let base = output.len();
        let Self {
            trie,
            choices,
            rejected,
            best,
        } = self;
        choices.clear();
        rejected.clear();
        best.shared = None;
        best.removed.clear();
        let mut farthest = cursor;
        let mut state = 0;
        loop {
            if trie.next_state(state, 0) == -1 {
                choices.push(cursor as i32);
            }
            let (point, width) = if cursor < text.len() {
                point_at(text, cursor)
            } else {
                (0xffff, 0)
            };
            let column = category(trie.bmp_index, trie.bmp, trie.supplementary, point);
            let next = trie.next_state(state, usize::from(column));
            if next == -1 {
                output.push(cursor as i32);
                break;
            }
            state = next as usize;
            if state != 0 && cursor < end {
                cursor += width;
                continue;
            }
            if cursor > farthest {
                farthest = cursor;
                best.save(output.len());
            }
            while choices
                .last()
                .is_some_and(|position| rejected.contains(position))
            {
                choices.pop();
            }
            if let Some(retry) = choices.pop() {
                while output[base..]
                    .last()
                    .is_some_and(|&position| position > retry)
                {
                    let position = output.pop().unwrap();
                    best.popped(output.len(), position);
                    rejected.insert(position);
                }
                output.push(retry);
                cursor = retry as usize;
            } else if best.shared.is_some() {
                if farthest >= end {
                    break;
                }
                best.restore(output);
                cursor = farthest + 1;
            } else {
                if cursor != start && output[base..].last() != Some(&(cursor as i32)) {
                    output.push(cursor as i32);
                }
                cursor += width;
                output.push(cursor as i32);
            }
            if cursor >= end {
                break;
            }
        }
        if output.len() > base {
            output.pop();
        }
        output.push(end as i32);
    }
}

fn table<const WIDTH: usize>(bytes: &mut &'static [u8]) -> &'static [[u8; WIDTH]] {
    let (length, data) = bytes.split_first_chunk::<4>().unwrap();
    let (table, rest) = data.split_at(u32::from_be_bytes(*length) as usize * WIDTH);
    *bytes = rest;
    table.as_chunks().0
}

#[cfg(test)]
mod tests {
    use super::*;
    use unjw::wasm::archive_runtime::break_iterator as abi;

    #[test]
    fn checkpoint_restores_only_the_discarded_suffix() {
        let mut path = vec![0, 4, 7, 12];
        let mut best = Checkpoint::default();
        best.save(path.len());
        assert_eq!(best.removed.capacity(), 0);
        for _ in 0..2 {
            let pos = path.pop().unwrap();
            best.popped(path.len(), pos);
        }
        path.push(10);
        let alternate = path.pop().unwrap();
        best.popped(path.len(), alternate);
        path.push(9);
        best.restore(&mut path);
        assert_eq!(path, [0, 4, 7, 12]);
        let pos = path.pop().unwrap();
        best.popped(path.len(), pos);
        best.restore(&mut path);
        assert_eq!(path, [0, 4, 7, 12]);
    }

    #[test]
    fn successive_thai_runs_preserve_previous_boundaries() {
        let mut dictionary = Dictionary::load();
        let text: Vec<u16> = "ภาษาไทยยินดีต้อนรับ ภาษาไทยยินดีต้อนรับ".encode_utf16().collect();
        for version in 0..5 {
            let rules = Rules::load(version, abi::WORD, true);
            let mut positions = vec![0];
            dictionary.subdivide(&rules, &text, 0, 19, &mut positions);
            positions.push(20);
            dictionary.subdivide(&rules, &text, 20, text.len(), &mut positions);
            assert_eq!(positions, [0, 4, 7, 12, 19, 20, 24, 27, 32, 39]);
        }
    }
}
