//! Guest Segment.array can outlive a call. Keep the original storage and
//! update it in place until a growth operation requires a fresh array.
use super::GapVector;
pub const FLAT: i32 = 0;
pub const GAP: i32 = 1;
pub const MOVE: i32 = 2;
pub const GROW: i32 = 3;
pub fn change(
    mut array: Vec<u16>,
    start: usize,
    end: usize,
    offset: usize,
    remove: usize,
    insert: &[u16],
    kind: i32,
) -> Option<(Vec<u16>, usize, usize)> {
    if offset > i32::MAX as usize || start > end || end > array.len() {
        return None;
    }
    let length = array.len() - (end - start);
    if kind != GROW && (offset > length || remove > length - offset) {
        return None;
    }
    if kind == FLAT {
        let count = length - remove + insert.len();
        if count >= array.len() {
            let mut next = vec![0; count.max(2 * array.len())];
            next[..offset].copy_from_slice(&array[..offset]);
            next[offset + insert.len()..count].copy_from_slice(&array[offset + remove..length]);
            array = next;
        } else {
            array.copy_within(offset + remove..length, offset + insert.len());
        }
        array[offset..offset + insert.len()].copy_from_slice(insert);
        let capacity = array.len();
        return Some((array, count, capacity));
    }
    let mut data = GapVector { array, start, end };
    match kind {
        GAP if !insert.is_empty() || remove > 0 => data.replace(offset, remove, insert),
        GAP => {}
        MOVE => data.shift_gap(offset),
        GROW => {
            let old = data.array.len();
            let capacity = if offset < 512 * 1024 {
                (offset + 1) * 2
            } else {
                offset + 512 * 1024
            };
            if capacity < old || capacity > i32::MAX as usize {
                return None;
            }
            data.array.resize(capacity, 0);
            data.end += capacity - old;
            data.array.copy_within(end..old, data.end);
        }
        _ => return None,
    }
    Some((data.array, data.start, data.end))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contiguous_storage_and_gap_storage_keep_sentinel() {
        let initial = vec![10, 0, 0, 0];
        let (a, s, e) = change(initial.clone(), 1, 4, 0, 0, &[65, 66, 67], FLAT).unwrap();
        assert_eq!((s, e), (4, 8));
        assert_eq!(&a[..s], &[65, 66, 67, 10]);
        let (a, s, e) = change(initial, 1, 4, 0, 0, &[65, 66, 67], GAP).unwrap();
        assert_eq!((s, e), (3, 9));
        assert_eq!(a[e], 10);
        let (a, s, e) = change(a, s, e, 1, 1, &[], GAP).unwrap();
        assert_eq!(&a[..s], &[65]);
        assert_eq!(&a[e..], &[67, 10]);
    }
}
