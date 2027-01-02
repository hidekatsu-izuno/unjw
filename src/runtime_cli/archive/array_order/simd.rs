//! SIMD-friendly host kernels for flat primitive arrays, UTF-16 string search,
//! and bulk Linear Memory staging for Wasm v128 numeric loops.

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{ArrayRef, Caller, Extern, Linker, Result, Rooted, StorageType, ValType, bail, ensure};

pub(super) const SCRATCH_MEMORY: &str = "unjw.scratch";

const MODE_MISMATCH: i32 = 0;
const MODE_UNSIGNED: i32 = 2;

const SEARCH_BACKWARDS: i32 = 1 << 0;
const SEARCH_SUBSTRING: i32 = 1 << 1;
const SEARCH_SURROGATE: i32 = 1 << 2;

pub(in crate::runtime_cli::archive) fn link_compare<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ComparePrimitiveArrays.name(),
        compare_primitive_arrays::<T>,
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::HashPrimitiveArray.name(),
        hash_primitive_array::<T>,
    )?;
    linker.func_wrap(MODULE, Import::SearchChars.name(), search_chars::<T>)?;
    linker.func_wrap(MODULE, Import::FilterBytes.name(), filter_bytes::<T>)?;
    linker.func_wrap(MODULE, Import::FillByteStride.name(), fill_byte_stride::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::StageArrayToMemory.name(),
        stage_array_to_memory::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::StageArrayFromMemory.name(),
        stage_array_from_memory::<T>,
    )?;
    Ok(())
}

#[inline]
fn storage_for_kind(code: u8) -> Result<(StorageType, usize)> {
    Ok(match code {
        b'Z' | b'B' => (StorageType::I8, 1),
        b'C' | b'S' => (StorageType::I16, 2),
        b'I' => (StorageType::ValType(ValType::I32), 4),
        b'J' => (StorageType::ValType(ValType::I64), 8),
        b'F' => (StorageType::ValType(ValType::F32), 4),
        b'D' => (StorageType::ValType(ValType::F64), 8),
        _ => bail!("unsupported primitive array kind {code}"),
    })
}

/// Find the first byte index where two equal-length slices differ.
/// Scans in 256-byte chunks using slice equality (AVX2 `memcmp` on x86-64),
/// then locates the exact differing byte inside the first mismatching chunk
/// via 8-byte word XOR.
#[inline]
fn first_diff_byte(a: &[u8], b: &[u8]) -> Option<usize> {
    debug_assert_eq!(a.len(), b.len());
    const BLOCK: usize = 4096;
    let n = a.len();
    let mut off = 0usize;
    while off + BLOCK <= n {
        if a[off..off + BLOCK] != b[off..off + BLOCK] {
            break;
        }
        off += BLOCK;
    }
    let end = (off + BLOCK).min(n);
    while off + 8 <= end {
        let wa = u64::from_le_bytes(a[off..off + 8].try_into().unwrap());
        let wb = u64::from_le_bytes(b[off..off + 8].try_into().unwrap());
        let diff = wa ^ wb;
        if diff != 0 {
            return Some(off + (diff.trailing_zeros() as usize >> 3));
        }
        off += 8;
    }
    while off < end {
        if a[off] != b[off] {
            return Some(off);
        }
        off += 1;
    }
    None
}

#[inline]
fn java_f32_cmp(a: f32, b: f32) -> i32 {
    if a.is_nan() {
        if b.is_nan() { 0 } else { 1 }
    } else if b.is_nan() {
        -1
    } else {
        a.total_cmp(&b) as i32
    }
}

#[inline]
fn java_f64_cmp(a: f64, b: f64) -> i32 {
    if a.is_nan() {
        if b.is_nan() { 0 } else { 1 }
    } else if b.is_nan() {
        -1
    } else {
        a.total_cmp(&b) as i32
    }
}

fn compare_primitive_arrays<T>(
    mut caller: Caller<'_, T>,
    left: Rooted<ArrayRef>,
    left_off: i32,
    right: Rooted<ArrayRef>,
    right_off: i32,
    length: i32,
    kind: i32,
    mode: i32,
) -> Result<i32> {
    let left_off = u32::try_from(left_off)?;
    let right_off = u32::try_from(right_off)?;
    let len = u32::try_from(length)?;
    let none = if mode == MODE_MISMATCH { -1 } else { 0 };
    if len == 0 {
        // Still validate range bounds against both arrays.
        let left_len = left.len(&caller)?;
        let right_len = right.len(&caller)?;
        ensure!(
            left_off <= left_len && right_off <= right_len,
            "invalid primitive array comparison range"
        );
        return Ok(none);
    }
    let code = u8::try_from(kind)?;
    let (storage, elem_size) = storage_for_kind(code)?;

    ArrayRef::with_two_numeric_ranges(
        &left,
        left_off,
        len as usize,
        &right,
        right_off,
        len as usize,
        storage,
        &mut caller,
        |lb, rb| {
            let Some(mut byte_pos) = first_diff_byte(lb, rb) else {
                return none;
            };
            match code {
                b'Z' => loop {
                    let a = lb[byte_pos] != 0;
                    let b = rb[byte_pos] != 0;
                    if a != b {
                        return if mode == MODE_MISMATCH {
                            byte_pos as i32
                        } else if a {
                            1
                        } else {
                            -1
                        };
                    }
                    let next = byte_pos + 1;
                    let Some(rel) = first_diff_byte(&lb[next..], &rb[next..]) else {
                        return none;
                    };
                    byte_pos = next + rel;
                },
                b'B' => match mode {
                    MODE_MISMATCH => byte_pos as i32,
                    MODE_UNSIGNED => i32::from(lb[byte_pos]) - i32::from(rb[byte_pos]),
                    _ => i32::from(lb[byte_pos] as i8) - i32::from(rb[byte_pos] as i8),
                },
                b'C' | b'S' => {
                    let i = byte_pos / 2;
                    if mode == MODE_MISMATCH {
                        return i as i32;
                    }
                    let o = i * 2;
                    let a = u16::from_le_bytes([lb[o], lb[o + 1]]);
                    let b = u16::from_le_bytes([rb[o], rb[o + 1]]);
                    match mode {
                        MODE_UNSIGNED => i32::from(a) - i32::from(b),
                        _ if code == b'C' => i32::from(a) - i32::from(b),
                        _ => i32::from(a as i16) - i32::from(b as i16),
                    }
                }
                b'I' => {
                    let i = byte_pos / 4;
                    if mode == MODE_MISMATCH {
                        return i as i32;
                    }
                    let o = i * 4;
                    let a = i32::from_le_bytes(lb[o..o + 4].try_into().unwrap());
                    let b = i32::from_le_bytes(rb[o..o + 4].try_into().unwrap());
                    match mode {
                        MODE_UNSIGNED => (a as u32).cmp(&(b as u32)) as i32,
                        _ => a.cmp(&b) as i32,
                    }
                }
                b'J' => {
                    let i = byte_pos / 8;
                    if mode == MODE_MISMATCH {
                        return i as i32;
                    }
                    let o = i * 8;
                    let a = i64::from_le_bytes(lb[o..o + 8].try_into().unwrap());
                    let b = i64::from_le_bytes(rb[o..o + 8].try_into().unwrap());
                    match mode {
                        MODE_UNSIGNED => (a as u64).cmp(&(b as u64)) as i32,
                        _ => a.cmp(&b) as i32,
                    }
                }
                b'F' => loop {
                    let i = byte_pos / 4;
                    let o = i * 4;
                    let a = f32::from_le_bytes(lb[o..o + 4].try_into().unwrap());
                    let b = f32::from_le_bytes(rb[o..o + 4].try_into().unwrap());
                    let cmp = java_f32_cmp(a, b);
                    if cmp != 0 {
                        return if mode == MODE_MISMATCH { i as i32 } else { cmp };
                    }
                    let next = o + 4;
                    let Some(rel) = first_diff_byte(&lb[next..], &rb[next..]) else {
                        return none;
                    };
                    byte_pos = next + rel;
                },
                b'D' => loop {
                    let i = byte_pos / 8;
                    let o = i * 8;
                    let a = f64::from_le_bytes(lb[o..o + 8].try_into().unwrap());
                    let b = f64::from_le_bytes(rb[o..o + 8].try_into().unwrap());
                    let cmp = java_f64_cmp(a, b);
                    if cmp != 0 {
                        return if mode == MODE_MISMATCH { i as i32 } else { cmp };
                    }
                    let next = o + 8;
                    let Some(rel) = first_diff_byte(&lb[next..], &rb[next..]) else {
                        return none;
                    };
                    byte_pos = next + rel;
                },
                _ => {
                    let _ = elem_size;
                    unreachable!()
                }
            }
        },
    )
}

const P2: i32 = 31i32.wrapping_pow(2);
const P3: i32 = 31i32.wrapping_pow(3);
const P4: i32 = 31i32.wrapping_pow(4);
const P5: i32 = 31i32.wrapping_pow(5);
const P6: i32 = 31i32.wrapping_pow(6);
const P7: i32 = 31i32.wrapping_pow(7);
const P8: i32 = 31i32.wrapping_pow(8);

#[inline]
fn hash_chunk8(h: i32, c: [i32; 8]) -> i32 {
    let a = c[0].wrapping_mul(P7).wrapping_add(c[1].wrapping_mul(P6));
    let b = c[2].wrapping_mul(P5).wrapping_add(c[3].wrapping_mul(P4));
    let d = c[4].wrapping_mul(P3).wrapping_add(c[5].wrapping_mul(P2));
    let e = c[6].wrapping_mul(31).wrapping_add(c[7]);
    h.wrapping_mul(P8)
        .wrapping_add(a.wrapping_add(b))
        .wrapping_add(d.wrapping_add(e))
}

fn hash_primitive_array<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    kind: i32,
) -> Result<i32> {
    let len = array.len(&caller)? as usize;
    let code = u8::try_from(kind)?;
    let (storage, _) = storage_for_kind(code)?;

    array.with_numeric_bytes(&mut caller, 0, len, storage, |bytes| {
        let mut h = 1i32;
        match code {
            b'Z' => {
                let mut chunks = bytes.chunks_exact(8);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            if c[0] != 0 { 1231 } else { 1237 },
                            if c[1] != 0 { 1231 } else { 1237 },
                            if c[2] != 0 { 1231 } else { 1237 },
                            if c[3] != 0 { 1231 } else { 1237 },
                            if c[4] != 0 { 1231 } else { 1237 },
                            if c[5] != 0 { 1231 } else { 1237 },
                            if c[6] != 0 { 1231 } else { 1237 },
                            if c[7] != 0 { 1231 } else { 1237 },
                        ],
                    );
                }
                for &v in chunks.remainder() {
                    h = h.wrapping_mul(31).wrapping_add(if v != 0 { 1231 } else { 1237 });
                }
            }
            b'B' => {
                let mut chunks = bytes.chunks_exact(8);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            i32::from(c[0] as i8),
                            i32::from(c[1] as i8),
                            i32::from(c[2] as i8),
                            i32::from(c[3] as i8),
                            i32::from(c[4] as i8),
                            i32::from(c[5] as i8),
                            i32::from(c[6] as i8),
                            i32::from(c[7] as i8),
                        ],
                    );
                }
                for &v in chunks.remainder() {
                    h = h.wrapping_mul(31).wrapping_add(i32::from(v as i8));
                }
            }
            b'C' => {
                let mut chunks = bytes.chunks_exact(16);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            i32::from(u16::from_le_bytes([c[0], c[1]])),
                            i32::from(u16::from_le_bytes([c[2], c[3]])),
                            i32::from(u16::from_le_bytes([c[4], c[5]])),
                            i32::from(u16::from_le_bytes([c[6], c[7]])),
                            i32::from(u16::from_le_bytes([c[8], c[9]])),
                            i32::from(u16::from_le_bytes([c[10], c[11]])),
                            i32::from(u16::from_le_bytes([c[12], c[13]])),
                            i32::from(u16::from_le_bytes([c[14], c[15]])),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(2) {
                    h = h
                        .wrapping_mul(31)
                        .wrapping_add(i32::from(u16::from_le_bytes([c[0], c[1]])));
                }
            }
            b'S' => {
                let mut chunks = bytes.chunks_exact(16);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            i32::from(i16::from_le_bytes([c[0], c[1]])),
                            i32::from(i16::from_le_bytes([c[2], c[3]])),
                            i32::from(i16::from_le_bytes([c[4], c[5]])),
                            i32::from(i16::from_le_bytes([c[6], c[7]])),
                            i32::from(i16::from_le_bytes([c[8], c[9]])),
                            i32::from(i16::from_le_bytes([c[10], c[11]])),
                            i32::from(i16::from_le_bytes([c[12], c[13]])),
                            i32::from(i16::from_le_bytes([c[14], c[15]])),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(2) {
                    h = h
                        .wrapping_mul(31)
                        .wrapping_add(i32::from(i16::from_le_bytes([c[0], c[1]])));
                }
            }
            b'I' => {
                let mut chunks = bytes.chunks_exact(32);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            i32::from_le_bytes(c[0..4].try_into().unwrap()),
                            i32::from_le_bytes(c[4..8].try_into().unwrap()),
                            i32::from_le_bytes(c[8..12].try_into().unwrap()),
                            i32::from_le_bytes(c[12..16].try_into().unwrap()),
                            i32::from_le_bytes(c[16..20].try_into().unwrap()),
                            i32::from_le_bytes(c[20..24].try_into().unwrap()),
                            i32::from_le_bytes(c[24..28].try_into().unwrap()),
                            i32::from_le_bytes(c[28..32].try_into().unwrap()),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(4) {
                    h = h
                        .wrapping_mul(31)
                        .wrapping_add(i32::from_le_bytes(c.try_into().unwrap()));
                }
            }
            b'J' => {
                let mix = |b: &[u8]| -> i32 {
                    let v = u64::from_le_bytes(b.try_into().unwrap());
                    (v ^ (v >> 32)) as i32
                };
                let mut chunks = bytes.chunks_exact(64);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            mix(&c[0..8]),
                            mix(&c[8..16]),
                            mix(&c[16..24]),
                            mix(&c[24..32]),
                            mix(&c[32..40]),
                            mix(&c[40..48]),
                            mix(&c[48..56]),
                            mix(&c[56..64]),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(8) {
                    h = h.wrapping_mul(31).wrapping_add(mix(c));
                }
            }
            b'F' => {
                let norm = |b: &[u8]| -> i32 {
                    let v = f32::from_le_bytes(b.try_into().unwrap());
                    if v.is_nan() { 0x7fc0_0000 } else { v.to_bits() as i32 }
                };
                let mut chunks = bytes.chunks_exact(32);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            norm(&c[0..4]),
                            norm(&c[4..8]),
                            norm(&c[8..12]),
                            norm(&c[12..16]),
                            norm(&c[16..20]),
                            norm(&c[20..24]),
                            norm(&c[24..28]),
                            norm(&c[28..32]),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(4) {
                    h = h.wrapping_mul(31).wrapping_add(norm(c));
                }
            }
            b'D' => {
                let norm = |b: &[u8]| -> i32 {
                    let v = f64::from_le_bytes(b.try_into().unwrap());
                    let bits = if v.is_nan() {
                        0x7ff8_0000_0000_0000u64
                    } else {
                        v.to_bits()
                    };
                    (bits ^ (bits >> 32)) as i32
                };
                let mut chunks = bytes.chunks_exact(64);
                for c in &mut chunks {
                    h = hash_chunk8(
                        h,
                        [
                            norm(&c[0..8]),
                            norm(&c[8..16]),
                            norm(&c[16..24]),
                            norm(&c[24..32]),
                            norm(&c[32..40]),
                            norm(&c[40..48]),
                            norm(&c[48..56]),
                            norm(&c[56..64]),
                        ],
                    );
                }
                for c in chunks.remainder().chunks_exact(8) {
                    h = h.wrapping_mul(31).wrapping_add(norm(c));
                }
            }
            _ => unreachable!(),
        }
        h
    })
}

/// SIMD-accelerated forward search for a `u16` in a little-endian byte slice
/// using `memchr`'s runtime-dispatched AVX2/NEON byte scan.
#[inline]
fn find_u16_le(bytes: &[u8], target: u16) -> Option<usize> {
    let [lo, hi] = target.to_le_bytes();
    // When `lo == 0` (e.g. U+0100), ASCII characters all have `hi == 0` at odd
    // positions; scanning for `hi` avoids false hits on every ASCII code unit.
    if lo == 0 && hi != 0 {
        let mut off = 1usize;
        while off < bytes.len() {
            let rel = memchr::memchr(hi, &bytes[off..])?;
            let pos = off + rel;
            if (pos & 1) == 1 && bytes[pos - 1] == 0 {
                return Some(pos >> 1);
            }
            off = pos + 1;
        }
        return None;
    }
    let mut off = 0usize;
    while off < bytes.len() {
        let rel = memchr::memchr(lo, &bytes[off..])?;
        let pos = off + rel;
        if (pos & 1) == 0 && bytes[pos + 1] == hi {
            return Some(pos >> 1);
        }
        off = pos + 1;
    }
    None
}

/// SIMD-accelerated reverse search for a `u16` in a little-endian byte slice
/// using `memchr`'s runtime-dispatched AVX2/NEON reverse byte scan.
#[inline]
fn rfind_u16_le(bytes: &[u8], target: u16) -> Option<usize> {
    let [lo, hi] = target.to_le_bytes();
    if lo == 0 && hi != 0 {
        let mut end = bytes.len();
        while end > 0 {
            let pos = memchr::memrchr(hi, &bytes[..end])?;
            if (pos & 1) == 1 && bytes[pos - 1] == 0 {
                return Some(pos >> 1);
            }
            end = pos;
        }
        return None;
    }
    let mut end = bytes.len();
    while end > 0 {
        let pos = memchr::memrchr(lo, &bytes[..end])?;
        if (pos & 1) == 0 && bytes[pos + 1] == hi {
            return Some(pos >> 1);
        }
        end = pos;
    }
    None
}

fn search_chars<T>(
    mut caller: Caller<'_, T>,
    haystack: Rooted<ArrayRef>,
    cursor: i32,
    end: i32,
    needle: Option<Rooted<ArrayRef>>,
    ch1: i32,
    ch2: i32,
    flags: i32,
) -> Result<i32> {
    let backwards = (flags & SEARCH_BACKWARDS) != 0;
    let is_substring = (flags & SEARCH_SUBSTRING) != 0;
    let is_surrogate = (flags & SEARCH_SURROGATE) != 0;
    let hay_len = haystack.len(&caller)? as usize;

    if is_substring {
        let Some(needle) = needle else {
            bail!("missing needle array for substring search");
        };
        let nlen = needle.len(&caller)? as usize;
        if nlen == 0 {
            return Ok(cursor);
        }
        if nlen > hay_len {
            return Ok(-1);
        }
        let (lo, hi) = if backwards {
            if cursor < 0 {
                return Ok(-1);
            }
            let max_start = (cursor as usize).min(hay_len - nlen);
            (0usize, max_start + nlen)
        } else {
            if cursor > end || cursor < 0 {
                return Ok(-1);
            }
            let lo = cursor as usize;
            let max_start = (end as usize).min(hay_len - nlen);
            if lo > max_start {
                return Ok(-1);
            }
            (lo, max_start + nlen)
        };
        let span = hi - lo;
        return ArrayRef::with_two_numeric_ranges(
            &haystack,
            lo as u32,
            span,
            &needle,
            0,
            nlen,
            StorageType::I16,
            &mut caller,
            |hb, nb| {
                // UTF-16 code unit matches correspond to even byte offsets in `hb`.
                if backwards {
                    let mut end = hb.len();
                    let finder = memchr::memmem::FinderRev::new(nb);
                    while let Some(bpos) = finder.rfind(&hb[..end]) {
                        if (bpos & 1) == 0 {
                            return (lo + (bpos >> 1)) as i32;
                        }
                        end = bpos + nb.len() - 1;
                    }
                } else {
                    let mut off = 0usize;
                    let finder = memchr::memmem::Finder::new(nb);
                    while let Some(rel) = finder.find(&hb[off..]) {
                        let bpos = off + rel;
                        if (bpos & 1) == 0 {
                            return (lo + (bpos >> 1)) as i32;
                        }
                        off = bpos + 1;
                    }
                }
                -1
            },
        );
    }

    let c1 = ch1 as u16;
    let c2 = ch2 as u16;
    let width = if is_surrogate { 2usize } else { 1usize };
    if backwards {
        if cursor < 0 || hay_len < width {
            return Ok(-1);
        }
        let max_start = (cursor as usize).min(hay_len - width);
        let read_len = max_start + width;
        haystack.with_numeric_bytes(&mut caller, 0, read_len, StorageType::I16, |hb| {
            let mut limit = max_start + 1;
            while let Some(pos) = rfind_u16_le(&hb[..limit * 2], c1) {
                if !is_surrogate
                    || u16::from_le_bytes([hb[pos * 2 + 2], hb[pos * 2 + 3]]) == c2
                {
                    return pos as i32;
                }
                limit = pos;
            }
            -1
        })
    } else {
        if cursor > end || cursor < 0 || hay_len < width {
            return Ok(-1);
        }
        let lo = cursor as usize;
        let max_start = (end as usize).min(hay_len - width);
        if lo > max_start {
            return Ok(-1);
        }
        let read_len = (max_start - lo) + width;
        let search_count = max_start - lo + 1;
        haystack.with_numeric_bytes(&mut caller, lo as u32, read_len, StorageType::I16, |hb| {
            let mut off = 0usize;
            while off < search_count {
                let Some(rel) = find_u16_le(&hb[off * 2..search_count * 2], c1) else {
                    break;
                };
                let idx = off + rel;
                if !is_surrogate
                    || u16::from_le_bytes([hb[idx * 2 + 2], hb[idx * 2 + 3]]) == c2
                {
                    return (lo + idx) as i32;
                }
                off = idx + 1;
            }
            -1
        })
    }
}

// The caller has proved the whole range before replacing a Java loop.
// Recheck the ABI arguments and the actual GC object before reading it.
fn filter_bytes<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    start: i32,
    end: i32,
    flags: i32,
) -> Result<(i32, i64)> {
    ensure!(start >= 0 && start <= end && flags & !3 == 0, "invalid byte filter");
    let positions = flags & 2 != 0;
    let (count, mut sum) = array.with_i8_range(
        &mut caller,
        start as u32,
        (end - start) as usize,
        |bytes| unjw_kernels::filter_bytes(bytes, flags & 1 != 0, positions),
    )?;
    if positions {
        // All selected indices are distinct, nonnegative Java ints.
        sum += start as u64 * count;
    }
    Ok((count as i32, sum as i64))
}

// Return the exact induction variable after the last iteration, which
// may be greater than the exclusive bound. Reject overflow before writing.
fn fill_byte_stride<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    start: i32,
    end: i32,
    stride: i32,
    value: i32,
) -> Result<i32> {
    ensure!(start >= 0 && start < end && stride > 0, "invalid fill range");
    let span = (end - start) as u32;
    let step = stride as u32;
    let next = start as u32 + span.div_ceil(step) * step;
    let next = i32::try_from(next)?;
    array.with_i8_range_mut(&mut caller, start as u32, span as usize, |bytes| {
        unjw_kernels::fill_strided(bytes, step as usize, value as u8)
    })?;
    Ok(next)
}

fn stage_array_to_memory<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    elem_off: i32,
    elem_len: i32,
    mem_byte_off: i32,
    kind: i32,
) -> Result<()> {
    let elem_off = u32::try_from(elem_off)?;
    let elem_len = u32::try_from(elem_len)?;
    let mem_off = usize::try_from(mem_byte_off)?;
    let arr_len = array.len(&caller)?;
    ensure!(
        elem_off.checked_add(elem_len).is_some_and(|e| e <= arr_len),
        "stage_array_to_memory source out of bounds"
    );
    let Some(Extern::Memory(memory)) = caller.get_export(SCRATCH_MEMORY) else {
        bail!("missing scratch linear memory");
    };
    let code = u8::try_from(kind)?;
    let (storage, elem_size) = match code {
        b'D' | b'F' | b'I' | b'B' | b'Z' => storage_for_kind(code)?,
        _ => bail!("unsupported stage element kind {kind}"),
    };
    let total_bytes = (elem_len as usize)
        .checked_mul(elem_size)
        .ok_or_else(|| wasmtime::format_err!("stage byte length overflow"))?;
    ensure!(
        mem_off
            .checked_add(total_bytes)
            .is_some_and(|e| e <= memory.data_size(&caller)),
        "stage_array_to_memory destination out of bounds"
    );
    let mut buf = [0u8; 16384];
    let chunk_elems = buf.len() / elem_size;
    let mut done = 0usize;
    let total = elem_len as usize;
    while done < total {
        let n = chunk_elems.min(total - done);
        let nbytes = n * elem_size;
        array.copy_numeric_bytes_to_slice(
            &mut caller,
            elem_off + done as u32,
            n,
            storage.clone(),
            &mut buf[..nbytes],
        )?;
        let dst_off = mem_off + done * elem_size;
        memory.data_mut(&mut caller)[dst_off..dst_off + nbytes].copy_from_slice(&buf[..nbytes]);
        done += n;
    }
    Ok(())
}

fn stage_array_from_memory<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    elem_off: i32,
    elem_len: i32,
    mem_byte_off: i32,
    kind: i32,
) -> Result<()> {
    let elem_off = u32::try_from(elem_off)?;
    let elem_len = u32::try_from(elem_len)?;
    let mem_off = usize::try_from(mem_byte_off)?;
    let arr_len = array.len(&caller)?;
    ensure!(
        elem_off.checked_add(elem_len).is_some_and(|e| e <= arr_len),
        "stage_array_from_memory destination out of bounds"
    );
    let Some(Extern::Memory(memory)) = caller.get_export(SCRATCH_MEMORY) else {
        bail!("missing scratch linear memory");
    };
    let code = u8::try_from(kind)?;
    let (storage, elem_size) = match code {
        b'D' | b'F' | b'I' | b'B' | b'Z' => storage_for_kind(code)?,
        _ => bail!("unsupported stage element kind {kind}"),
    };
    let total_bytes = (elem_len as usize)
        .checked_mul(elem_size)
        .ok_or_else(|| wasmtime::format_err!("stage byte length overflow"))?;
    ensure!(
        mem_off
            .checked_add(total_bytes)
            .is_some_and(|e| e <= memory.data_size(&caller)),
        "stage_array_from_memory source out of bounds"
    );
    let mut buf = [0u8; 16384];
    let chunk_elems = buf.len() / elem_size;
    let mut done = 0usize;
    let total = elem_len as usize;
    while done < total {
        let n = chunk_elems.min(total - done);
        let nbytes = n * elem_size;
        let src_off = mem_off + done * elem_size;
        buf[..nbytes].copy_from_slice(&memory.data(&caller)[src_off..src_off + nbytes]);
        array.copy_numeric_bytes_from_slice(
            &mut caller,
            elem_off + done as u32,
            n,
            storage.clone(),
            &buf[..nbytes],
        )?;
        done += n;
    }
    Ok(())
}
