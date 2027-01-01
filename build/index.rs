//! Common release order and deterministic dictionaries for generated JDK tables.

use std::{collections::HashMap, hash::Hash};

pub(crate) const RELEASES: [i32; 5] = [8, 11, 17, 21, 25];

// Assign IDs in input order. Never use the randomized hash iteration order
// when emitting the tables.
pub(crate) struct Pool<T> {
    ids: HashMap<T, u16>,
    pub(crate) values: Vec<T>,
}

impl<T: Clone + Eq + Hash> Pool<T> {
    pub(crate) fn new() -> Self {
        Self {
            ids: HashMap::new(),
            values: Vec::new(),
        }
    }

    pub(crate) fn intern(&mut self, value: T) -> u16 {
        *self.ids.entry(value).or_insert_with_key(|value| {
            let id = u16::try_from(self.values.len()).expect("JDK data index exceeds 16 bits");
            self.values.push(value.clone());
            id
        })
    }
}
