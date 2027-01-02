//! Java primitive ordering over a range of a guest WasmGC array.

mod kernel;
mod parallel;
mod simd;
pub(super) use simd::link_compare;

use std::{cmp::Ordering, ops::Range};

use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{ArrayRef, Caller, Linker, Result, Rooted, StorageType, ValType, bail, ensure};

pub(super) use kernel::Jobs;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>, runtime: fn(&mut T) -> &mut super::Runtime) -> Result<()> {
    kernel::link_jobs(linker, runtime)?;
    linker.func_wrap(MODULE, Import::IntSetScan.name(), int_set_scan::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::MaxIntFrequency.name(),
        max_int_frequency::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::SortLongArray.name(),
        |mut caller: Caller<'_, T>, array: Rooted<ArrayRef>| {
            let length = array.len(&caller)?;
            sort_range(&mut caller, array, 0..length, i32::from(b'J'), false)
        },
    )?;
    for (import, parallel) in [
        (Import::SortPrimitiveArray, false),
        (Import::ParallelSortPrimitiveArray, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  array: Rooted<ArrayRef>,
                  start: i32,
                  end: i32,
                  kind: i32| {
                let start = u32::try_from(start)?;
                let end = u32::try_from(end)?;
                ensure!(
                    start <= end && end <= array.len(&caller)?,
                    "invalid primitive sort range"
                );
                sort_range(&mut caller, array, start..end, kind, parallel)
            },
        )?;
    }
    kernel::link(linker)?;
    simd::link(linker)?;
    Ok(())
}

fn int_set_scan<T>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    duplicates: i32,
) -> Result<i32> {
    let len = array.len(&caller)?;
    let mut seen = std::collections::HashSet::new();
    let mut buffer = [0; 256];
    for offset in (0..len).step_by(buffer.len()) {
        let n = buffer.len().min((len - offset) as usize);
        array.copy_i32_range_to_slice(&mut caller, offset, &mut buffer[..n])?;
        for &key in &buffer[..n] {
            if seen.len() == seen.capacity() && seen.try_reserve(1).is_err() {
                return Ok(-1);
            }
            if !seen.insert(key) && duplicates != 0 {
                return Ok(1);
            }
        }
    }
    Ok(if duplicates == 0 {
        seen.len() as i32
    } else {
        0
    })
}

// The array cannot hold more than i32::MAX entries. No counter can
// overflow. Drop the local table on both normal and exceptional returns.
fn max_int_frequency<T>(mut caller: Caller<'_, T>, array: Rooted<ArrayRef>) -> Result<i32> {
    let len = array.len(&caller)?;
    let mut counts = std::collections::HashMap::<i32, i32>::new();
    let mut best = 0;
    let mut buffer = [0; 256];
    for offset in (0..len).step_by(buffer.len()) {
        let n = buffer.len().min((len - offset) as usize);
        array.copy_i32_range_to_slice(&mut caller, offset, &mut buffer[..n])?;
        for &key in &buffer[..n] {
            if counts.len() == counts.capacity() && counts.try_reserve(1).is_err() {
                return Ok(-1);
            }
            let count = counts.entry(key).or_default();
            *count += 1;
            best = best.max(*count);
        }
    }
    Ok(best)
}

fn sort_range<T>(
    caller: &mut Caller<'_, T>,
    array: Rooted<ArrayRef>,
    range: Range<u32>,
    descriptor: i32,
    parallel: bool,
) -> Result<()> {
    use StorageType::{I8, I16, ValType as Storage};

    let storage = array.ty(&*caller)?.element_type().clone();
    let kind = u8::try_from(descriptor)?;
    macro_rules! sorted {
        ($read:ident, $write:ident, $sort:expr) => {{
            if range.len() < 2 {
                return Ok(());
            }
            let mut items = vec![Default::default(); range.len()];
            array.$read(&mut *caller, range.start, &mut items)?;
            ($sort)(&mut items);
            array.$write(caller, range.start, &items)
        }};
    }
    match (kind, storage) {
        (b'B', I8) => sort_bytes(caller, &array, range),
        (b'S', I16) => sorted!(
            copy_i16_range_to_slice,
            copy_i16_range_from_slice,
            |items: &mut [u16]| parallel::sort(items, kind, parallel, |&a, &b| (a as i16)
                .cmp(&(b as i16)))
        ),
        (b'C', I16) => sorted!(
            copy_i16_range_to_slice,
            copy_i16_range_from_slice,
            |items: &mut [u16]| parallel::sort(items, kind, parallel, u16::cmp)
        ),
        (b'I', Storage(ValType::I32)) => sorted!(
            copy_i32_range_to_slice,
            copy_i32_range_from_slice,
            |items: &mut [i32]| parallel::sort(items, kind, parallel, i32::cmp)
        ),
        (b'J', Storage(ValType::I64)) => sorted!(
            copy_i64_range_to_slice,
            copy_i64_range_from_slice,
            |items: &mut [i64]| parallel::sort(items, kind, parallel, i64::cmp)
        ),
        (b'F', Storage(ValType::F32)) => sorted!(
            copy_f32_range_to_slice,
            copy_f32_range_from_slice,
            |items: &mut [f32]| parallel::sort(items, kind, parallel, |a, b| float_order(
                a.is_nan(),
                b.is_nan(),
                || a.total_cmp(b)
            ))
        ),
        (b'D', Storage(ValType::F64)) => sorted!(
            copy_f64_range_to_slice,
            copy_f64_range_from_slice,
            |items: &mut [f64]| sort_doubles(items, parallel)
        ),
        _ => bail!("invalid primitive sort array type"),
    }
}

fn sort_bytes<T>(
    caller: &mut Caller<'_, T>,
    array: &Rooted<ArrayRef>,
    range: Range<u32>,
) -> Result<()> {
    const SMALL: usize = 128;
    if range.len() < 2 {
        return Ok(());
    }
    if range.len() <= SMALL {
        let mut buffer = [0; SMALL];
        let bytes = &mut buffer[..range.len()];
        array.copy_i8_range_to_slice(&mut *caller, range.start, bytes)?;
        bytes.sort_unstable_by_key(|&n| n as i8);
        return array.copy_i8_range_from_slice(caller, range.start, bytes);
    }

    // A Java array has at most i32::MAX elements, so every count fits u32.
    // Finish reading before reusing the same buffer for the output runs.
    let mut buffer = [0; 4096];
    let mut counts = [0u32; 256];
    let mut offset = range.start;
    while offset < range.end {
        let len = buffer.len().min((range.end - offset) as usize);
        array.copy_i8_range_to_slice(&mut *caller, offset, &mut buffer[..len])?;
        for &byte in &buffer[..len] {
            counts[byte as usize] += 1;
        }
        offset += len as u32;
    }
    offset = range.start;
    let mut used = 0;
    for value in i8::MIN..=i8::MAX {
        let mut remaining = counts[value as u8 as usize] as usize;
        while remaining != 0 {
            let n = remaining.min(buffer.len() - used);
            buffer[used..used + n].fill(value as u8);
            used += n;
            remaining -= n;
            if used == buffer.len() {
                array.copy_i8_range_from_slice(&mut *caller, offset, &buffer)?;
                offset += used as u32;
                used = 0;
            }
        }
    }
    if used != 0 {
        array.copy_i8_range_from_slice(caller, offset, &buffer[..used])?;
    }
    Ok(())
}

fn sort_doubles(items: &mut [f64], parallel: bool) {
    // Keep raw NaN payloads in encounter order while moving them after numbers.
    let mut end = items
        .iter()
        .rposition(|value| !value.is_nan())
        .map_or(0, |index| index + 1);
    for index in (0..end).rev() {
        if items[index].is_nan() {
            end -= 1;
            items.swap(index, end);
        }
    }
    parallel::sort(&mut items[..end], b'D', parallel, f64::total_cmp);
}

fn float_order(a_nan: bool, b_nan: bool, finite_order: impl FnOnce() -> Ordering) -> Ordering {
    if a_nan || b_nan {
        a_nan.cmp(&b_nan)
    } else {
        finite_order()
    }
}

#[test]
fn numeric_ranges_preserve_bits_and_check_before_writing() -> Result<()> {
    use wasmtime::{ArrayRefPre, ArrayType, Config, Engine, FieldType, Mutability, Store, Val};
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    for mode in [Mutability::Var, Mutability::Const] {
        let ty = ArrayType::new(&engine, FieldType::new(mode, ValType::F32.into()));
        let pre = ArrayRefPre::new(&mut store, ty);
        let array = ArrayRef::new(&mut store, &pre, &Val::F32(0), 4)?;
        let values = [f32::from_bits(0xffc01234), -0.0];
        assert!(
            array
                .copy_i32_range_from_slice(&mut store, 0, &[1])
                .is_err()
        );
        assert!(
            array
                .copy_i32_range_to_slice(&mut store, 0, &mut [0])
                .is_err()
        );
        assert!(
            array
                .copy_f32_range_from_slice(&mut store, 3, &values)
                .is_err()
        );
        assert!(
            array
                .copy_f32_range_to_slice(&mut store, u32::MAX, &mut [])
                .is_err()
        );
        array.copy_f32_range_to_slice(&mut store, 4, &mut [])?;
        let write = array.copy_f32_range_from_slice(&mut store, 1, &values);
        assert_eq!(write.is_ok(), mode.is_var());
        let mut result = [0.0; 4];
        array.copy_f32_range_to_slice(&mut store, 0, &mut result)?;
        let expected = if mode.is_var() {
            [0, 0xffc01234, 0x80000000, 0]
        } else {
            [0; 4]
        };
        assert_eq!(result.map(f32::to_bits), expected);
    }
    Ok(())
}
