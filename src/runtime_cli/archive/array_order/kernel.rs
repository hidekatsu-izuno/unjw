//! Independent array loops selected by the compiler. Only the calling
//! thread accesses the Store. Workers borrow read-only bytes and private output.
use crate::runtime_cli::compute;
use unjw::wasm::archive_runtime::{Import, MODULE, parallel_int as abi};
use wasmtime::{ArrayRef, Caller, Linker, Result, Rooted, StorageType, ValType, bail};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ParallelIntArray.name(), run::<T, false>)?;
    linker.func_wrap(MODULE, Import::ParallelIntDot.name(), dot::<T, false>)?;
    linker.func_wrap(MODULE, Import::ParallelIntSum.name(), sum::<T, false>)?;
    linker.func_wrap(MODULE, Import::ParallelIntMap.name(), map::<T, false>)?;
    linker.func_wrap(MODULE, Import::ParallelMatrix.name(), matrix::<T, false>)?;
    linker.func_wrap(MODULE, Import::TimedParallelIntArray.name(), run::<T, true>)?;
    linker.func_wrap(MODULE, Import::TimedParallelIntDot.name(), dot::<T, true>)?;
    linker.func_wrap(MODULE, Import::TimedParallelIntSum.name(), sum::<T, true>)?;
    linker.func_wrap(MODULE, Import::TimedParallelIntMap.name(), map::<T, true>)?;
    linker.func_wrap(
        MODULE,
        Import::TimedParallelMatrix.name(),
        matrix::<T, true>,
    )?;
    #[cfg(feature = "compiler")]
    linker.func_wrap(MODULE, Import::TimedIntRange.name(), compute::range::run)?;
    #[cfg(not(feature = "compiler"))]
    linker.func_wrap(
        MODULE,
        Import::TimedIntRange.name(),
        |_: u64, _: u32, _: i32, _: i32, _: i32, _: i32| (0i32, 0i32),
    )?;
    linker.func_wrap(MODULE, Import::ComputeFinish.name(), compute::finish)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run<T, const TIMED: bool>(
    mut caller: Caller<'_, T>,
    dst: Rooted<ArrayRef>,
    start: u32,
    left: Rooted<ArrayRef>,
    lhs: u32,
    right: Rooted<ArrayRef>,
    rhs: u32,
    count: u32,
    op: i32,
) -> Result<i32> {
    let len = count as usize;
    let lanes = len / abi::GRAIN;
    if lanes < 2 || len > (1 << 24) {
        return Ok(0);
    }
    let mut ticket = 0;
    ArrayRef::with_two_numeric_ranges(
        &left,
        lhs,
        len,
        &right,
        rhs,
        len,
        StorageType::ValType(ValType::I32),
        &mut caller,
        |a, b| {
            compute::dispatch(
                compute::Work::IntArray(op, len),
                lanes,
                TIMED.then_some(&mut ticket),
                |pool, n| {
                    let mut output = Vec::new();
                    if output.try_reserve_exact(len).is_err() {
                        return Ok(None);
                    }
                    output.resize(len, 0);
                    match op {
                        abi::ADD => apply(pool, n, &mut output, a, b, i32::wrapping_add),
                        abi::SUB => apply(pool, n, &mut output, a, b, i32::wrapping_sub),
                        abi::MUL => apply(pool, n, &mut output, a, b, i32::wrapping_mul),
                        _ => bail!("unsupported integer array operation"),
                    }
                    Ok(Some(output))
                },
            )
            .unwrap_or(Ok(None))
        },
    )??
    .map_or(Ok(ticket.min(0)), |output| {
        compute::transfer("out", len * 4, || {
            dst.copy_i32_range_from_slice(&mut caller, start, &output)
        })?;
        Ok(ticket.max(1))
    })
}

fn apply(
    pool: &rayon_core::ThreadPool,
    lanes: usize,
    out: &mut [i32],
    a: &[u8],
    b: &[u8],
    op: impl Fn(i32, i32) -> i32 + Copy + Send,
) {
    let step = out.len().div_ceil(lanes);
    pool.in_place_scope(|scope| {
        let mut chunks = out
            .chunks_mut(step)
            .zip(a.chunks(step * 4))
            .zip(b.chunks(step * 4));
        let evaluate = move |((dst, left), right): ((&mut [i32], &[u8]), &[u8])| {
            for ((d, x), y) in dst
                .iter_mut()
                .zip(left.chunks_exact(4))
                .zip(right.chunks_exact(4))
            {
                *d = op(
                    i32::from_le_bytes(x.try_into().unwrap()),
                    i32::from_le_bytes(y.try_into().unwrap()),
                );
            }
        };
        let first = chunks.next().unwrap();
        for chunk in chunks {
            scope.spawn(move |_| evaluate(chunk));
        }
        evaluate(first);
    });
}

// Return status separately: every i32 bit pattern is a valid Java sum.
fn sum<T, const TIMED: bool>(
    mut caller: Caller<'_, T>,
    src: Rooted<ArrayRef>,
    count: u32,
) -> Result<(i32, i32)> {
    let len = count as usize;
    let lanes = len / abi::GRAIN;
    if lanes < 2 || len > (1 << 24) || src.len(&caller)? < count {
        return Ok((0, 0));
    }
    let mut ticket = 0;
    src.with_numeric_bytes(
        &mut caller,
        0,
        len,
        StorageType::ValType(ValType::I32),
        |bytes| {
            compute::dispatch(
                compute::Work::IntSum(len),
                lanes,
                TIMED.then_some(&mut ticket),
                |pool, n| reduce(pool, n, bytes, None),
            )
            .map_or((ticket.min(0), 0), |sum| (ticket.max(1), sum))
        },
    )
}

fn dot<T, const TIMED: bool>(
    mut caller: Caller<'_, T>,
    left: Rooted<ArrayRef>,
    right: Rooted<ArrayRef>,
    count: u32,
) -> Result<(i32, i32)> {
    let len = count as usize;
    let lanes = len / abi::GRAIN;
    if lanes < 2 || len > (1 << 24) || left.len(&caller)? < count || right.len(&caller)? < count {
        return Ok((0, 0));
    }
    let mut ticket = 0;
    ArrayRef::with_two_numeric_ranges(
        &left,
        0,
        len,
        &right,
        0,
        len,
        StorageType::ValType(ValType::I32),
        &mut caller,
        |a, b| {
            compute::dispatch(
                compute::Work::IntDot(len),
                lanes,
                TIMED.then_some(&mut ticket),
                |pool, n| reduce(pool, n, a, Some(b)),
            )
            .map_or((ticket.min(0), 0), |sum| (ticket.max(1), sum))
        },
    )
}

fn reduce(pool: &rayon_core::ThreadPool, lanes: usize, bytes: &[u8], rhs: Option<&[u8]>) -> i32 {
    fn ints(bytes: &[u8]) -> impl Iterator<Item = i32> + '_ {
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_le_bytes)
    }
    let step = (bytes.len() / 4).div_ceil(lanes) * 4;
    let subtotal = |i: usize, part: &[u8]| match rhs {
        Some(other) => ints(part)
            .zip(ints(&other[i * step..]))
            .map(|(a, b)| a.wrapping_mul(b))
            .fold(0, i32::wrapping_add),
        None => ints(part).fold(0, i32::wrapping_add),
    };
    let mut sums = vec![0; lanes];
    pool.in_place_scope(|scope| {
        let mut chunks = sums.iter_mut().zip(bytes.chunks(step)).enumerate();
        let (_, (first, input)) = chunks.next().unwrap();
        for (i, (out, part)) in chunks {
            scope.spawn(move |_| *out = subtotal(i, part));
        }
        *first = subtotal(0, input);
    });
    sums.into_iter().fold(0, i32::wrapping_add)
}

// Both arrays start at index zero. A private snapshot also covers dst == src.
// Any rejection before the copy back leaves partial stores and exceptions to Java.
fn map<T, const TIMED: bool>(
    mut caller: Caller<'_, T>,
    dst: Rooted<ArrayRef>,
    src: Rooted<ArrayRef>,
    count: u32,
    scale: i32,
    bias: i32,
) -> Result<i32> {
    let len = count as usize;
    let lanes = len / abi::GRAIN;
    if lanes < 2 || len > (1 << 24) || src.len(&caller)? < count || dst.len(&caller)? < count {
        return Ok(0);
    }
    let mut ticket = 0;
    compute::dispatch(
        compute::Work::IntMap(len),
        lanes,
        TIMED.then_some(&mut ticket),
        |pool, n| {
            let mut data = Vec::new();
            if data.try_reserve_exact(len).is_err() {
                return Ok(0);
            }
            data.resize(len, 0);
            compute::transfer("in", len * 4, || {
                src.copy_i32_range_to_slice(&mut caller, 0, &mut data)
            })?;
            transform(pool, n, &mut data, scale, bias);
            compute::transfer("out", len * 4, || {
                dst.copy_i32_range_from_slice(&mut caller, 0, &data)
            })?;
            Ok(1)
        },
    )
    .unwrap_or(Ok(ticket.min(0)))
    .map(|status| if status == 1 { ticket.max(1) } else { status })
}

fn transform(pool: &rayon_core::ThreadPool, lanes: usize, data: &mut [i32], scale: i32, bias: i32) {
    let step = data.len().div_ceil(lanes);
    let evaluate = move |part: &mut [i32]| {
        for value in part {
            *value = value.wrapping_mul(scale).wrapping_add(bias);
        }
    };
    pool.in_place_scope(|scope| {
        let mut parts = data.chunks_mut(step);
        let first = parts.next().unwrap();
        for part in parts {
            scope.spawn(move |_| evaluate(part));
        }
        evaluate(first);
    });
}

fn matrix<T, const TIMED: bool>(
    mut caller: Caller<'_, T>,
    a: Rooted<ArrayRef>,
    b: Rooted<ArrayRef>,
    c: Rooted<ArrayRef>,
    n: u32,
) -> Result<i32> {
    // Bound the index products and all three buffers (24 MiB total).
    if !(unjw::wasm::archive_runtime::MATRIX_MIN..=1024).contains(&n) {
        return Ok(0);
    }
    let len = n * n;
    if a.len(&caller)? < len || b.len(&caller)? < len || c.len(&caller)? < len {
        // The original loop must perform any writes before the Java exception.
        return Ok(0);
    }
    let n = n as usize;
    let len = len as usize;
    let mut ticket = 0;
    compute::dispatch(
        compute::Work::Matrix(n),
        n / 32,
        TIMED.then_some(&mut ticket),
        |pool, lanes| {
            let mut storage = Vec::new();
            if storage.try_reserve_exact(3 * len).is_err() {
                return Ok(0);
            }
            storage.resize(3 * len, 0.0);
            let (left, rest) = storage.split_at_mut(len);
            let (right, out) = rest.split_at_mut(len);
            compute::transfer("in", len * 24, || {
                a.copy_f64_range_to_slice(&mut caller, 0, left)?;
                b.copy_f64_range_to_slice(&mut caller, 0, right)?;
                c.copy_f64_range_to_slice(&mut caller, 0, out)
            })?;
            product(pool, lanes, n, left, right, out);
            compute::transfer("out", len * 8, || {
                c.copy_f64_range_from_slice(&mut caller, 0, out)
            })?;
            Ok(1)
        },
    )
    .unwrap_or(Ok(ticket.min(0)))
    .map(|status| if status == 1 { ticket.max(1) } else { status })
}

fn product(
    pool: &rayon_core::ThreadPool,
    lanes: usize,
    n: usize,
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
) {
    let step = n.div_ceil(lanes) * n;
    let accumulate = |(rows, left): (&mut [f64], &[f64])| {
        for (row, input) in rows.chunks_exact_mut(n).zip(left.chunks_exact(n)) {
            // Keep the Java k order and separate rounding of mul and add.
            for (&x, right) in input.iter().zip(b.chunks_exact(n)) {
                for (y, &z) in row.iter_mut().zip(right) {
                    *y += x * z;
                }
            }
        }
    };
    pool.in_place_scope(|scope| {
        let mut chunks = c.chunks_mut(step).zip(a.chunks(step));
        let first = chunks.next().unwrap();
        for chunk in chunks {
            scope.spawn(move |_| accumulate(chunk));
        }
        accumulate(first);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduction_preserves_overflow_and_tail() {
        let pool = rayon_core::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let values = [i32::MAX, 1, i32::MAX, 17, i32::MIN, -4, 33];
        let bytes: Vec<_> = values.into_iter().flat_map(i32::to_le_bytes).collect();
        assert_eq!(
            reduce(&pool, 3, &bytes, Some(&bytes)),
            values
                .into_iter()
                .map(|x| x.wrapping_mul(x))
                .fold(0, i32::wrapping_add)
        );
        assert_eq!(
            reduce(&pool, 3, &bytes, None),
            values.into_iter().fold(0, i32::wrapping_add)
        );
    }

    #[test]
    fn affine_transform_wraps_across_uneven_partitions() {
        let pool = rayon_core::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let mut data = [i32::MIN, i32::MAX, -1, 0, 1, 2, 3];
        let expected = data.map(|x| (i64::from(x) * -31 + 7) as i32);
        transform(&pool, 3, &mut data, -31, 7);
        assert_eq!(data, expected);
    }

    #[test]
    fn uneven_rows_match_scalar_bits() {
        let pool = rayon_core::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let n = 17;
        let a: Vec<_> = (0..n * n).map(|i| (i as f64 - 71.0) / 11.0).collect();
        let b: Vec<_> = (0..n * n).map(|i| (i as f64 - 150.0) / 7.0).collect();
        let mut c = vec![0.1; n * n];
        product(&pool, 3, n, &a, &b, &mut c);
        for i in 0..n {
            for j in 0..n {
                let mut expected = 0.1;
                for k in 0..n {
                    expected += a[i * n + k] * b[k * n + j];
                }
                assert_eq!(c[i * n + j].to_bits(), expected.to_bits());
            }
        }
    }
}

// Tickets belong to the Store. Each suspended thread keeps its own ticket
// on its continuation stack. Never resolve a ticket in another deployment.
#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Jobs {
    next: u32,
    pending: std::collections::HashMap<u32, std::sync::mpsc::Receiver<Option<i32>>>,
}

pub(super) fn link_jobs<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    #[cfg(feature = "compiler")]
    linker.func_wrap(
        MODULE,
        Import::ThreadRangeSubmit.name(),
        move |mut caller: Caller<'_, T>,
              program: u64,
              count: u32,
              a: i32,
              b: i32,
              c: i32,
              d: i32|
              -> Result<u32> {
            let jobs = &mut runtime(caller.data_mut()).compute_jobs;
            if !jobs.available() {
                return Ok(0);
            }
            Ok(jobs.insert(compute::range::submit(program, count, [a, b, c, d])?))
        },
    )?;
    #[cfg(not(feature = "compiler"))]
    linker.func_wrap(
        MODULE,
        Import::ThreadRangeSubmit.name(),
        |_: u64, _: u32, _: i32, _: i32, _: i32, _: i32| 0i32,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ThreadReduce.name(),
        move |mut caller: Caller<'_, T>,
              left: Rooted<ArrayRef>,
              right: Option<Rooted<ArrayRef>>,
              count: u32|
              -> Result<u32> {
            if !runtime(caller.data_mut()).compute_jobs.available() {
                return Ok(0);
            }
            let job = compute::reduction::submit(&mut caller, left, right, count)?;
            Ok(runtime(caller.data_mut()).compute_jobs.insert(job))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ThreadComputeJoin.name(),
        move |mut caller: Caller<'_, T>, id: u32, tick: i32| -> Result<(i32, i32)> {
            let jobs = &mut runtime(caller.data_mut()).compute_jobs;
            let job = jobs
                .pending
                .get(&id)
                .ok_or_else(|| wasmtime::Error::msg("unknown computation ticket"))?;
            // The queue may contain only sleeping peers. Bound the rate of
            // retries in that case, and block directly for the last thread.
            let result = if tick & 1 != 0 {
                match job.recv_timeout(std::time::Duration::from_micros(50)) {
                    Ok(value) => value,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return Ok((0, 0)),
                    Err(_) => None,
                }
            } else {
                job.recv().ok().flatten()
            };
            jobs.pending.remove(&id);
            let value = result.ok_or_else(|| wasmtime::Error::msg("thread computation failed"))?;
            if *compute::TRACE {
                eprintln!("unjw thread join={id}");
            }
            Ok((value, 1))
        },
    )?;
    Ok(())
}

impl Jobs {
    fn available(&self) -> bool {
        self.next < u32::MAX && compute::can_submit(self.pending.len())
    }

    fn insert(&mut self, job: Option<std::sync::mpsc::Receiver<Option<i32>>>) -> u32 {
        let Some(job) = job else { return 0 };
        self.next += 1;
        self.pending.insert(self.next, job);
        if *compute::TRACE {
            eprintln!(
                "unjw thread submit={} pending={}",
                self.next,
                self.pending.len()
            );
        }
        self.next
    }
}
