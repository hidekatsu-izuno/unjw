//! One bounded synchronous handoff. Keep the exchange, continuation and
//! Java references on the deployment owner, even while a helper is busy.
use super::*;
use crate::runtime_cli::compute;
use wasmtime::{ArrayRef, Rooted};

#[derive(Default)]
pub(super) struct Handoff {
    pub(super) armed: bool,
    // The guest calls the reduction imports even on the ordinary stack.
    // Keep the hint across one intervening request for alternating workloads.
    recent_reduction: u8,
    job: Option<std::sync::mpsc::Receiver<Option<i32>>>,
    subtotal: Option<i32>,
}

pub(super) struct Exports {
    drive: TypedFunc<(i32, i64, i32), i32>,
    leave: TypedFunc<(), ()>,
}

impl Exports {
    pub(super) fn load(
        instance: wasmtime::Instance,
        store: &mut Store<Host>,
    ) -> wasmtime::Result<Option<Self>> {
        if instance
            .get_func(&mut *store, abi::SERVLET_COMPUTE)
            .is_none()
        {
            return Ok(None);
        }
        Ok(Some(Self {
            drive: instance.get_typed_func(&mut *store, abi::SERVLET_COMPUTE)?,
            leave: instance.get_typed_func(&mut *store, abi::SERVLET_LEAVE)?,
        }))
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(abi::MODULE, Import::ServletReduce.name(), submit)?;
    #[cfg(feature = "compiler")]
    linker.func_wrap(abi::MODULE, Import::ServletRange.name(), submit_range)?;
    #[cfg(not(feature = "compiler"))]
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRange.name(),
        |_: u64, _: u32, _: i32, _: i32, _: i32, _: i32| 0i32,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletSubtotal.name(),
        |mut caller: Caller<'_, Host>| {
            caller
                .data_mut()
                .compute
                .subtotal
                .take()
                .ok_or_else(|| wasmtime::Error::msg("no completed reduction"))
        },
    )?;
    Ok(())
}

fn snapshot(
    caller: &mut Caller<'_, Host>,
    array: &Rooted<ArrayRef>,
    count: usize,
) -> wasmtime::Result<Option<Vec<i32>>> {
    let mut values = Vec::new();
    if values.try_reserve_exact(count).is_err() {
        return Ok(None);
    }
    values.resize(count, 0);
    compute::transfer("snapshot", count * 4, || {
        array.copy_i32_range_to_slice(caller, 0, &mut values)
    })?;
    Ok(Some(values))
}

fn eligible(host: &mut Host) -> bool {
    let candidate = host.compute.job.is_none()
        && host.exchange.as_ref().is_some_and(|e| {
            e.async_cycle.is_none()
                && !e.committed
                && matches!(e.upgrade, upgrade::State::Unavailable)
        });
    if candidate {
        host.compute.recent_reduction = 2;
    }
    candidate && host.compute.armed
}

#[cfg(feature = "compiler")]
fn submit_range(
    mut caller: Caller<'_, Host>,
    program: u64,
    count: u32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
) -> wasmtime::Result<i32> {
    if !(2 * abi::parallel_int::GRAIN..=1 << 28).contains(&(count as usize))
        || !eligible(caller.data_mut())
    {
        return Ok(0);
    }
    let job = compute::submit(
        || -> wasmtime::Result<_> { Ok(compute::range::Kernel::get(program)) },
        move |kernel| kernel.sum(0, count, [a, b, c, d]),
    )?;
    let Some(job) = job else { return Ok(0) };
    caller.data_mut().compute.job = Some(job);
    Ok(1)
}

fn submit(
    mut caller: Caller<'_, Host>,
    left: Rooted<ArrayRef>,
    right: Option<Rooted<ArrayRef>>,
    count: u32,
) -> wasmtime::Result<i32> {
    if !(2 * abi::parallel_int::GRAIN..=1 << 22).contains(&(count as usize))
        || !eligible(caller.data_mut())
        || left.len(&caller)? < count
    {
        return Ok(0);
    }
    if let Some(rhs) = &right
        && rhs.len(&caller)? < count
    {
        return Ok(0);
    }
    let job = compute::submit(
        || -> wasmtime::Result<_> {
            let Some(a) = snapshot(&mut caller, &left, count as usize)? else {
                return Ok(None);
            };
            let b = if let Some(rhs) = &right {
                let Some(b) = snapshot(&mut caller, rhs, count as usize)? else {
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
    )?;
    let Some(job) = job else { return Ok(0) };
    caller.data_mut().compute.job = Some(job);
    Ok(1)
}

impl Deployment {
    pub(super) fn begin_request(&mut self) {
        let hint = &mut self.store.data_mut().compute.recent_reduction;
        *hint = hint.saturating_sub(1);
    }

    pub(in crate::runtime_cli) fn has_parked_compute(&self) -> bool {
        self.parked.is_some()
    }

    pub(in crate::runtime_cli) fn can_pair(&self, first: &HeaderMap, second: &HeaderMap) -> bool {
        if self.compute_exports.is_none()
            || self.store.data().compute.recent_reduction == 0
            || !compute::can_submit()
        {
            return false;
        }
        let sessions = &self.store.data().sessions;
        match (
            sessions.requested_cookie(first),
            sessions.requested_cookie(second),
        ) {
            (Some(a), Some(b)) => a != b,
            _ => true,
        }
    }

    pub(super) fn drive_compute(
        &mut self,
        selected: i32,
        token: i64,
        resume: bool,
    ) -> wasmtime::Result<i32> {
        let exports = self.compute_exports.as_ref().unwrap();
        self.store.data_mut().compute.armed = !resume;
        let result = exports
            .drive
            .call(&mut self.store, (selected, token, i32::from(resume)));
        let handoff = &mut self.store.data_mut().compute;
        handoff.armed = false;
        if !matches!(result, Ok(1)) {
            handoff.job = None;
            handoff.subtotal = None;
        }
        exports.leave.call(&mut self.store, ())?;
        result
    }

    pub(in crate::runtime_cli) fn resume_compute(&mut self) -> Option<Work> {
        let exchange = self.parked.take()?;
        let token = exchange.token;
        self.store.data_mut().exchange = Some(exchange);
        let _java = self.store.data().archive.enter_java();
        let job = self
            .store
            .data_mut()
            .compute
            .job
            .take()
            .expect("parked reduction");
        let result = match job.recv() {
            Ok(Some(value)) => {
                self.store.data_mut().compute.subtotal = Some(value);
                self.drive_compute(0, token, true).map(|_| ())
            }
            Ok(None) => Err(wasmtime::Error::msg("isolated reduction failed")),
            Err(_) => Err(wasmtime::Error::msg("reduction helper stopped")),
        };
        if *compute::TRACE {
            eprintln!("unjw servlet compute=resume token={token}");
        }
        self.finish_dispatch(token, result)
    }
}
