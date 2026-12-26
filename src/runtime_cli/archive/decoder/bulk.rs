//! Complete UTF-8 / UTF-16 conversions for large arrays. Use explicit
//! endian formats so that a leading BOM is always an ordinary character.
//! Errors and partial conversions are left to the Java-compatible codec.
use std::ffi::CStr;

#[cfg(target_endian = "little")]
const UNITS: &CStr = c"UTF-16LE";
#[cfg(target_endian = "big")]
const UNITS: &CStr = c"UTF-16BE";

fn convert(input: &[u8], output: &mut [u8], from: &CStr, to: &CStr) -> Option<usize> {
    let mut src = input.as_ptr().cast_mut().cast();
    let mut dst = output.as_mut_ptr().cast();
    let mut remaining = input.len();
    let mut space = output.len();
    // SAFETY: both encoding names are fixed C strings. iconv reads the
    // source without modifying it, updates the local pointers, and writes
    // at most 'space' bytes into the disjoint mutable slice. The descriptor
    // belongs to this call only. Both codecs are stateless.
    unsafe {
        let handle = libc::iconv_open(to.as_ptr(), from.as_ptr());
        if handle as usize == usize::MAX {
            return None;
        }
        let status = libc::iconv(handle, &mut src, &mut remaining, &mut dst, &mut space);
        libc::iconv_close(handle);
        (status == 0 && remaining == 0).then_some(output.len() - space)
    }
}

pub(super) fn encode(units: &[u16]) -> Option<Vec<u8>> {
    let mut result = vec![0; units.len().checked_mul(3)?];
    let count = convert(bytemuck::cast_slice(units), &mut result, UNITS, c"UTF-8")?;
    result.truncate(count);
    Some(result)
}

// Conversion to UTF-16 rejects overlong sequences, surrogate code points,
// out-of-range scalars and incomplete input. A failed conversion discards
// the prefix as well, so replacement boundaries remain the Java codec's.
pub(super) fn decode(input: &[u8], out: &mut Vec<u16>) -> bool {
    let start = out.len();
    if start == 0 {
        *out = vec![0; input.len()];
    } else {
        out.resize(start + input.len(), 0);
    }
    let count = convert(
        input,
        bytemuck::cast_slice_mut(&mut out[start..]),
        c"UTF-8",
        UNITS,
    );
    out.truncate(start + count.unwrap_or(0) / 2);
    count.is_some()
}
