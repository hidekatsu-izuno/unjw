//! Structural comparison with the number rules of each JSON patch format.

pub(crate) mod retained;

use unjw::wasm::archive_runtime::document as doc;

use super::{Json, number};

pub(super) fn equal(left: &Json, right: &Json, ignore_scale: bool) -> bool {
    let mut pending = vec![(left.clone(), right.clone())];
    while let Some((left, right)) = pending.pop() {
        let kind = left.kind();
        if kind != right.kind() {
            return false;
        }
        match kind {
            doc::OBJECT => {
                let left = left.object_members();
                let right = right.object_members();
                if left.len() != right.len() {
                    return false;
                }
                for (name, value) in left {
                    let Some(other) = right.get(&name) else {
                        return false;
                    };
                    pending.push((value, other.clone()));
                }
            }
            doc::ARRAY => {
                let count = left.size();
                if count != right.size() {
                    return false;
                }
                for index in 0..count {
                    pending.push((left.item(index).unwrap(), right.item(index).unwrap()));
                }
            }
            doc::STRING if left.string() != right.string() => return false,
            doc::NUMBER
                if !number::equal(&number_text(&left), &number_text(&right), ignore_scale) =>
            {
                return false;
            }
            _ => {}
        }
    }
    true
}

fn number_text(value: &Json) -> String {
    value.raw_number().map_or_else(
        || value.integer().expect("JSON number").to_string(),
        |raw| raw.as_str().to_owned(),
    )
}
