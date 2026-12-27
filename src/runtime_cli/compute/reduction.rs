//! A suspended caller retains all Java references. Only value copies
//! cross the Store boundary, in both thread and request workloads.
use unjw::wasm::archive_runtime as abi;
use wasmtime::{ArrayRef, Caller, Rooted, StorageType, ValType};

fn snapshot<T: 'static>(
    caller: &mut Caller<'_, T>,
    array: &Rooted<ArrayRef>,
    count: usize,
) -> wasmtime::Result<Option<Vec<u8>>> {
    // Copy the checked little-endian storage in bulk. Decoding belongs to
    // the worker, outside the no-GC borrow and off the owner's critical path.
    let mut values = Vec::new();
    if values.try_reserve_exact(count * 4).is_err() {
        return Ok(None);
    }
    super::transfer("snapshot", count * 4, || {
        array.with_numeric_bytes(
            caller,
            0,
            count,
            StorageType::ValType(ValType::I32),
            |bytes| values.extend_from_slice(bytes),
        )
    })?;
    Ok(Some(values))
}

enum Operation {
    Sum,
    Square,
    Dot(Vec<u8>),
}

// Both synchronous fork/join and detached jobs use the same Java wrapping
// arithmetic. Each slice contains exactly the elements in the current chunk.
pub(in crate::runtime_cli) fn subtotal(left: &[u8], right: Option<&[u8]>) -> i32 {
    fn ints(bytes: &[u8]) -> impl Iterator<Item = i32> + '_ {
        let (words, tail) = bytes.as_chunks::<4>();
        debug_assert!(tail.is_empty());
        words.iter().copied().map(i32::from_le_bytes)
    }
    match right {
        None => ints(left).fold(0, i32::wrapping_add),
        Some(other) => {
            debug_assert_eq!(left.len(), other.len());
            ints(left)
                .zip(ints(other))
                .map(|(a, b)| a.wrapping_mul(b))
                .fold(0, i32::wrapping_add)
        }
    }
}

pub(in crate::runtime_cli) fn submit<T: 'static>(
    caller: &mut Caller<'_, T>,
    left: Rooted<ArrayRef>,
    right: Option<Rooted<ArrayRef>>,
    count: u32,
    complete: impl FnOnce(Option<i32>) + Send + 'static,
) -> wasmtime::Result<bool> {
    if !(2 * abi::parallel_int::GRAIN..=1 << 22).contains(&(count as usize))
        || left.len(&*caller)? < count
    {
        return Ok(false);
    }
    if let Some(rhs) = &right
        && rhs.len(&*caller)? < count
    {
        return Ok(false);
    }
    super::submit(
        || -> wasmtime::Result<_> {
            let Some(a) = snapshot(caller, &left, count as usize)? else {
                return Ok(None);
            };
            let op = match &right {
                None => Operation::Sum,
                Some(rhs) if Rooted::ref_eq(&*caller, &left, rhs)? => Operation::Square,
                Some(rhs) => {
                    let Some(b) = snapshot(caller, rhs, count as usize)? else {
                        return Ok(None);
                    };
                    Operation::Dot(b)
                }
            };
            Ok(Some((a, op)))
        },
        |(a, op)| {
            let right = match &op {
                Operation::Sum => None,
                Operation::Square => Some(a.as_slice()),
                Operation::Dot(b) => Some(b.as_slice()),
            };
            Some(subtotal(&a, right))
        },
        complete,
    )
}

#[test]
fn packed_chunks_preserve_signed_products_and_overflow() {
    let left = [i32::MAX, i32::MIN, -7, 3];
    let right = [-9i32, 7, 5, 10];
    let bytes = |values: &[i32]| {
        values
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>()
    };
    let a = bytes(&left);
    let b = bytes(&right);
    for n in 0..=left.len() {
        let x = &a[..4 * n];
        assert_eq!(
            subtotal(x, None),
            left[..n].iter().copied().fold(0, i32::wrapping_add)
        );
        for (y, values) in [(&a, left), (&b, right)] {
            let expected = (0..n)
                .map(|i| i128::from(left[i]) * i128::from(values[i]))
                .sum::<i128>();
            assert_eq!(subtotal(x, Some(&y[..4 * n])), expected as i32);
        }
    }
}
