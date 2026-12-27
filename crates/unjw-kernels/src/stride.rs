use wide::u8x16;

/// Set bytes at indices 0, stride, 2 * stride, ... . Panics for a zero stride.
pub fn fill_strided(bytes: &mut [u8], stride: usize, value: u8) {
    match stride {
        0 => panic!("zero array stride"),
        1 => bytes.fill(value),
        2 => dense::<2, 1>(bytes, value),
        3 => dense::<3, 3>(bytes, value),
        4 => dense::<4, 1>(bytes, value),
        5 => dense::<5, 5>(bytes, value),
        6 => dense::<6, 3>(bytes, value),
        7 => dense::<7, 7>(bytes, value),
        8 => dense::<8, 1>(bytes, value),
        _ => {
            // Avoid reading intervening bytes for sparse writes.
            let tail = if let Some(width) = stride.checked_mul(8) {
                let mut blocks = bytes.chunks_exact_mut(width);
                for block in &mut blocks {
                    for lane in 0..8 {
                        block[lane * stride] = value;
                    }
                }
                blocks.into_remainder()
            } else {
                bytes
            };
            for byte in tail.iter_mut().step_by(stride) {
                *byte = value;
            }
        }
    }
}

// Use the shortest group of vectors that ends on a stride boundary.
// All groups and the scalar tail then start at phase zero.
fn dense<const STEP: usize, const VECTORS: usize>(bytes: &mut [u8], value: u8) {
    let masks = const {
        assert!(16 * VECTORS % STEP == 0);
        let mut masks = [[0u8; 16]; VECTORS];
        let mut i = 0;
        while i < 16 * VECTORS {
            masks[i / 16][i % 16] = 0xff;
            i += STEP;
        }
        masks
    };
    let values = u8x16::splat(value);
    let (vectors, tail) = bytes.as_chunks_mut::<16>();
    let (groups, rest) = vectors.as_chunks_mut::<VECTORS>();
    for group in groups {
        for i in 0..VECTORS {
            let mask = u8x16::from_array(masks[i]);
            let old = u8x16::from_array(group[i]);
            group[i] = mask.select(values, old).to_array();
        }
    }
    let remain = rest.len() * 16 + tail.len();
    let start = bytes.len() - remain;
    for byte in bytes[start..].iter_mut().step_by(STEP) {
        *byte = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "zero array stride")]
    fn rejects_zero_stride() {
        fill_strided(&mut [0; 5], 0, 1);
    }

    #[test]
    fn matches_scalar_stores() {
        for stride in (1..=64).chain([usize::MAX]) {
            for len in 0..=521 {
                let mut actual: [u8; 527] = std::array::from_fn(|i| i as u8);
                let mut expected = actual;
                let value = [0, 1, 255][len % 3];
                fill_strided(&mut actual[3..3 + len], stride, value);
                for i in (0..len).step_by(stride) {
                    expected[3 + i] = value;
                }
                assert_eq!(actual, expected, "stride={stride}, len={len}");
            }
        }
    }
}
