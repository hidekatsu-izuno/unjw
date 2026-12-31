//! JVM slots cross the Wasm boundary as lossless bit patterns.
use libffi::middle::{Arg, Cif, CodePtr, Type};
use std::ffi::c_void;

fn kind(c: u8) -> Option<Type> {
    Some(match c {
        b'B' => Type::i8(),
        b'Z' => Type::u8(),
        b'C' => Type::u16(),
        b'S' => Type::i16(),
        b'I' => Type::i32(),
        b'J' => Type::i64(),
        b'F' => Type::f32(),
        b'D' => Type::f64(),
        _ => return None,
    })
}

/// Call a scalar function, optionally with a C variadic tail.
///
/// # Safety
/// The function must have the specified native signature and calling
/// convention, including JNI's two leading pointers when present.
pub(super) unsafe fn call(
    function: *mut c_void,
    descriptor: &str,
    words: &[i64],
    jni: Option<[*mut c_void; 2]>,
    fixed: Option<usize>,
    errno: Option<&mut i32>,
) -> Option<i64> {
    // GetLastError on Windows is not the C library's errno. Do not
    // execute a function whose requested state we cannot return.
    if cfg!(not(unix)) && errno.is_some() {
        return None;
    }
    let (params, result) = descriptor.strip_prefix('(')?.split_once(')')?;
    if params.len() != words.len() || words.len() > 255 || result.len() != 1 {
        return None;
    }
    // libffi requires at least one named parameter. Never pass a narrow
    // integer or float after the boundary: C requires default promotions.
    if let Some(n) = fixed
        && (jni.is_some()
            || n == 0
            || n > params.len()
            || !params
                .bytes()
                .skip(n)
                .all(|p| matches!(p, b'I' | b'J' | b'D')))
    {
        return None;
    }
    let result = result.as_bytes()[0];
    let out = if result == b'V' {
        Type::void()
    } else {
        kind(result)?
    };
    let mut types = Vec::new();
    let mut args = Vec::new();
    if let Some(pair) = &jni {
        for pointer in pair {
            types.push(Type::pointer());
            args.push(Arg::new(pointer));
        }
    }
    // Put each value at the start of an aligned eight-byte slot on both
    // endian architectures. libffi reads only the declared scalar width.
    let slots: Vec<_> = params
        .bytes()
        .zip(words)
        .map(|(p, &word)| {
            let width = match p {
                b'Z' | b'B' => 8,
                b'S' | b'C' => 16,
                b'F' | b'I' => 32,
                _ => 64,
            };
            if cfg!(target_endian = "big") {
                word << (64 - width)
            } else {
                word
            }
        })
        .collect();
    for (p, word) in params.bytes().zip(&slots) {
        types.push(kind(p)?);
        args.push(Arg::new(word));
    }
    let cif = match fixed {
        Some(count) => Cif::try_new_variadic(types, count, out),
        None => Cif::try_new(types, out),
    }
    .ok()?;
    let ptr = CodePtr::from_ptr(function);
    // SAFETY: Each slot matches its libffi type; the result type below
    // matches the CIF. The caller guarantees the foreign ABI and lifetime.
    let result = unsafe {
        match result {
            b'V' => {
                cif.call::<()>(ptr, &args);
                0
            }
            b'B' => cif.call::<i8>(ptr, &args) as i64,
            b'Z' => i64::from(cif.call::<u8>(ptr, &args) != 0),
            b'S' => cif.call::<i16>(ptr, &args) as i64,
            b'C' => cif.call::<u16>(ptr, &args) as i64,
            b'I' => cif.call::<i32>(ptr, &args) as i64,
            b'J' => cif.call::<i64>(ptr, &args),
            b'F' => cif.call::<f32>(ptr, &args).to_bits() as i64,
            b'D' => cif.call::<f64>(ptr, &args).to_bits() as i64,
            _ => return None,
        }
    };
    // Read the calling thread's errno before dropping libffi's argument
    // buffers and CIF. Deallocation itself may change it.
    if let Some(slot) = errno {
        *slot = std::io::Error::last_os_error().raw_os_error()?;
    }
    Some(result)
}
