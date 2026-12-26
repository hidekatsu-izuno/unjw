//! Sort a private primitive slice. The caller alone accesses the Wasm store.
use crate::runtime_cli::compute;
use rayon_core::Scope;
use std::cmp::Ordering;

// Keep thread creation and CPU quota checks off the small-array path.
const MIN_ITEMS: usize = 1 << 18;

pub(super) fn sort<T: Send>(
    items: &mut [T],
    descriptor: u8,
    parallel: bool,
    cmp: impl Fn(&T, &T) -> Ordering + Send + Copy,
) {
    // Explicit parallelSort can amortize a split on smaller inputs.
    let grain = if parallel { MIN_ITEMS / 2 } else { MIN_ITEMS };
    if items.len() < grain * 2 {
        items.sort_unstable_by(cmp);
        return;
    }
    split_sort(items, descriptor, grain, cmp);
}

fn split_sort<T: Send>(
    items: &mut [T],
    descriptor: u8,
    grain: usize,
    cmp: impl Fn(&T, &T) -> Ordering + Send + Copy,
) {
    // Preserve the linear paths of slice sorting for monotonic inputs.
    if items.is_sorted_by(|a, b| cmp(a, b).is_le()) {
        return;
    }
    if items.is_sorted_by(|a, b| cmp(a, b).is_ge()) {
        items.reverse();
        return;
    }
    if compute::try_parallel(
        compute::Work::Sort(descriptor, items.len()),
        items.len() / grain,
        |pool, lanes| {
            if lanes == 1 {
                items.sort_unstable_by(cmp);
            } else {
                pool.in_place_scope(|scope| partition(scope, items, lanes, cmp))
            }
        },
    )
    .is_none()
    {
        items.sort_unstable_by(cmp);
    }
}

fn partition<'a, T: Send>(
    scope: &Scope<'a>,
    items: &'a mut [T],
    lanes: usize,
    cmp: impl Fn(&T, &T) -> Ordering + Send + Copy + 'a,
) {
    if lanes <= 1 {
        items.sort_unstable_by(cmp);
        return;
    }
    // Assign disjoint ranges proportional to the number of available lanes.
    let left_lanes = lanes / 2;
    let mid = items.len() / lanes * left_lanes;
    let (left, _, right) = items.select_nth_unstable_by(mid, cmp);
    scope.spawn(move |scope| partition(scope, left, left_lanes, cmp));
    partition(scope, right, lanes - left_lanes, cmp);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partitions_match_sequential_sort() {
        for n in [MIN_ITEMS - 1, MIN_ITEMS, MIN_ITEMS + 1] {
            let mut values: Vec<i32> = (0..n as i32)
                .map(|i| i.wrapping_mul(1664525).wrapping_add(1013904223))
                .collect();
            let mut expected = values.clone();
            expected.sort_unstable();
            split_sort(&mut values, b'I', 65536, i32::cmp);
            assert_eq!(values, expected);
            values.reverse();
            split_sort(&mut values, b'I', 65536, i32::cmp);
            assert_eq!(values, expected);
            for x in &mut values {
                *x &= 3;
            }
            split_sort(&mut values, b'I', 65536, i32::cmp);
            assert!(values.is_sorted());
        }
    }

    #[test]
    fn signed_short_and_unsigned_char_have_distinct_orders() {
        let mut data: Vec<u16> = (0..=u16::MAX).map(|v| v.wrapping_mul(31337)).collect();
        split_sort(&mut data, b'S', 16384, |&a, &b| (a as i16).cmp(&(b as i16)));
        assert!(data.iter().copied().map(|x| x as i16).is_sorted());
        split_sort(&mut data, b'C', 16384, u16::cmp);
        assert!(data.iter().copied().eq(0..=u16::MAX));
    }

    #[test]
    fn floating_order_includes_signed_zero_and_nan_payloads() {
        let mut values = [
            f32::from_bits(0xffc01234),
            f32::INFINITY,
            0.0,
            -0.0,
            f32::NEG_INFINITY,
            f32::from_bits(0x7fc05678),
        ];
        split_sort(&mut values, b'F', 65536, |a, b| match (a.is_nan(), b.is_nan()) {
            (false, false) => a.total_cmp(b),
            (x, y) => x.cmp(&y),
        });
        assert_eq!(
            values[..4].iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            [f32::NEG_INFINITY, -0.0, 0.0, f32::INFINITY].map(f32::to_bits)
        );
        let mut nans = [values[4].to_bits(), values[5].to_bits()];
        nans.sort_unstable();
        assert_eq!(nans, [0x7fc05678, 0xffc01234]);
    }
}
