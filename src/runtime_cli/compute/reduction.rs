//! A suspended caller retains all Java references. Only value copies
//! cross the Store boundary, in both thread and request workloads.
use unjw::wasm::archive_runtime as abi;
use wasmtime::{ArrayRef, Caller, Rooted};

fn snapshot<T: 'static>(
    caller: &mut Caller<'_, T>,
    array: &Rooted<ArrayRef>,
    count: usize,
) -> wasmtime::Result<Option<Vec<i32>>> {
    let mut values = Vec::new();
    if values.try_reserve_exact(count).is_err() {
        return Ok(None);
    }
    values.resize(count, 0);
    super::transfer("snapshot", count * 4, || {
        array.copy_i32_range_to_slice(caller, 0, &mut values)
    })?;
    Ok(Some(values))
}

pub(in crate::runtime_cli) fn submit<T: 'static>(
    caller: &mut Caller<'_, T>,
    left: Rooted<ArrayRef>,
    right: Option<Rooted<ArrayRef>>,
    count: u32,
) -> wasmtime::Result<Option<std::sync::mpsc::Receiver<Option<i32>>>> {
    if !(2 * abi::parallel_int::GRAIN..=1 << 22).contains(&(count as usize))
        || left.len(&*caller)? < count
    {
        return Ok(None);
    }
    if let Some(rhs) = &right
        && rhs.len(&*caller)? < count
    {
        return Ok(None);
    }
    super::submit(
        || -> wasmtime::Result<_> {
            let Some(a) = snapshot(caller, &left, count as usize)? else {
                return Ok(None);
            };
            let b = if let Some(rhs) = &right {
                let Some(b) = snapshot(caller, rhs, count as usize)? else {
                    return Ok(None);
                };
                Some(b)
            } else {
                None
            };
            Ok(Some((a, b)))
        },
        |(a, b)| {
            Some(match b {
                Some(b) => a
                    .into_iter()
                    .zip(b)
                    .map(|(x, y)| x.wrapping_mul(y))
                    .fold(0i32, i32::wrapping_add),
                None => a.into_iter().fold(0i32, i32::wrapping_add),
            })
        },
    )
}
