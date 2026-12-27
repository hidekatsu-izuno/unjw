//! Slice operations shared by the CLI and embedded runtimes.
#![deny(unsafe_op_in_unsafe_fn)]

mod stride;
pub use stride::fill_strided;

/// Count zero or nonzero bytes and optionally sum their zero-based positions.
/// The caller can add its starting index times the count for a subrange.
pub fn filter_bytes(data: &[u8], zero: bool, positions: bool) -> (u64, u64) {
    assert!(data.len() <= u32::MAX as usize);
    let (count, sum) = if positions {
        zeros::<true>(data)
    } else {
        zeros::<false>(data)
    };
    if zero {
        return (count, sum);
    }
    let len = data.len() as u64;
    let total = if positions {
        len * len.saturating_sub(1) / 2
    } else {
        0
    };
    (len - count, total - sum)
}

fn zeros<const POS: bool>(data: &[u8]) -> (u64, u64) {
    #[cfg(target_arch = "x86_64")]
    if data.len() >= 512 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: the process supports AVX2. The kernel only reads whole blocks.
        return unsafe { avx2::<POS>(data) };
    }
    portable::<POS>(data)
}

fn portable<const POS: bool>(data: &[u8]) -> (u64, u64) {
    let (words, tail) = data.as_chunks::<8>();
    let mut count = 0;
    let mut sum = 0;
    for (i, word) in words.iter().enumerate() {
        // Adding 127 to the low seven bits cannot carry into another byte.
        // Only zero has both its original and resulting high bit clear.
        let bits = u64::from_le_bytes(*word);
        const LOW: u64 = 0x7f7f7f7f7f7f7f7f;
        let flags = (!(((bits & LOW) + LOW) | bits) >> 7) & 0x0101010101010101;
        let n = flags.wrapping_mul(0x0101010101010101) >> 56;
        count += n;
        if POS {
            let lanes = flags.wrapping_mul(0x0001020304050607) >> 56;
            sum += i as u64 * 8 * n + lanes;
        }
    }
    for (i, &byte) in tail.iter().enumerate() {
        if byte == 0 {
            count += 1;
            if POS {
                sum += (words.len() * 8 + i) as u64;
            }
        }
    }
    (count, sum)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn avx2<const POS: bool>(data: &[u8]) -> (u64, u64) {
    use std::arch::x86_64::*;
    let (blocks, tail) = data.as_chunks::<512>();
    let mut count = 0;
    let mut sum = 0;
    let zero = _mm256_setzero_si256();
    let lanes = _mm256_setr_epi8(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    );
    for (block, bytes) in blocks.iter().enumerate() {
        // A match in row r contributes to r suffix counts. Each byte
        // therefore holds at most 16 matches and 0+1+...+15 = 120 rows.
        let mut matches = zero;
        let mut rows = zero;
        for row in bytes.as_chunks::<32>().0.iter().rev() {
            if POS {
                rows = _mm256_add_epi8(rows, matches);
            }
            // SAFETY: row contains exactly 32 readable bytes. No alignment required.
            let v = unsafe { _mm256_loadu_si256(row.as_ptr().cast()) };
            matches = _mm256_sub_epi8(matches, _mm256_cmpeq_epi8(v, zero));
        }
        let n = four_lanes(_mm256_sad_epu8(matches, zero));
        count += n;
        if POS {
            // Adjacent pairs sum to at most (30 + 31) * 16, below i16::MAX.
            let pairs = _mm256_maddubs_epi16(matches, lanes);
            let offsets = _mm256_madd_epi16(pairs, _mm256_set1_epi16(1));
            // SAFETY: all bit patterns are valid for eight u32 lanes.
            let offsets: [u32; 8] = unsafe { std::mem::transmute(offsets) };
            sum += block as u64 * 512 * n
                + four_lanes(_mm256_sad_epu8(rows, zero)) * 32
                + u64::from(offsets.iter().sum::<u32>());
        }
    }
    let (n, offsets) = portable::<POS>(tail);
    if POS {
        sum += blocks.len() as u64 * 512 * n + offsets;
    }
    (count + n, sum)
}

#[cfg(target_arch = "x86_64")]
#[inline]
fn four_lanes(value: std::arch::x86_64::__m256i) -> u64 {
    // SAFETY: all bit patterns are valid for four u64 lanes.
    let words: [u64; 4] = unsafe { std::mem::transmute(value) };
    words.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_scalar_and_dispatched_scans() {
        for pattern in [0, 1, 2, 3] {
            let data: Vec<u8> = (0usize..131101)
                .map(|i| match pattern {
                    0 => 0,
                    1 => 255,
                    2 => i as u8,
                    _ => {
                        if i % 11 < 5 {
                            0
                        } else {
                            (i * 89) as u8
                        }
                    }
                })
                .collect();
            for len in (0..=17).chain([
                31, 32, 33, 511, 512, 513, 1023, 1024, 4095, 4096, 4097, 65535, 65536, 65537,
                131095,
            ]) {
                let bytes = &data[3..3 + len];
                for zero in [true, false] {
                    let mut expected = (0u64, 0u64);
                    for (i, &v) in bytes.iter().enumerate() {
                        if (v == 0) == zero {
                            expected.0 += 1;
                            expected.1 += i as u64;
                        }
                    }
                    assert_eq!(filter_bytes(bytes, zero, true), expected);
                    assert_eq!(filter_bytes(bytes, zero, false), (expected.0, 0));
                    if zero {
                        assert_eq!(portable::<true>(bytes), expected);
                    }
                }
            }
        }
    }
}
