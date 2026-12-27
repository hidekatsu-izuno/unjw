//! Bounded synchronous handoffs. Keep the exchange, continuation and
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
    submitted: bool,
    failed: bool,
    completed: compute::Completions<i64, i32>,
    subtotal: Option<i32>,
}

pub(super) struct Parked {
    exchange: Exchange,
    slot: usize,
}

pub(super) struct Exports {
    interleavable: bool,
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
            interleavable: instance.get_func(&mut *store, abi::SERVLET_SLOTS).is_some(),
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

fn eligible(host: &mut Host) -> bool {
    let candidate = !host.compute.submitted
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
    let host = caller.data_mut();
    let complete = host.compute.completed.sender(host.exchange.as_ref().unwrap().token);
    let submitted = compute::range::submit(program, count, [a, b, c, d], complete)?;
    caller.data_mut().compute.submitted = submitted;
    Ok(i32::from(submitted))
}

fn submit(
    mut caller: Caller<'_, Host>,
    left: Rooted<ArrayRef>,
    right: Option<Rooted<ArrayRef>>,
    count: u32,
) -> wasmtime::Result<i32> {
    if !(2 * abi::parallel_int::GRAIN..=1 << 22).contains(&(count as usize))
        || !eligible(caller.data_mut())
    {
        return Ok(0);
    }
    let host = caller.data_mut();
    let complete = host.compute.completed.sender(host.exchange.as_ref().unwrap().token);
    let submitted = compute::reduction::submit(&mut caller, left, right, count, complete)?;
    caller.data_mut().compute.submitted = submitted;
    Ok(i32::from(submitted))
}

impl Deployment {
    pub(super) fn begin_request(&mut self) {
        let hint = &mut self.store.data_mut().compute.recent_reduction;
        *hint = hint.saturating_sub(1);
    }

    pub(in crate::runtime_cli) fn has_parked_compute(&self) -> bool {
        !self.parked.is_empty()
    }

    pub(in crate::runtime_cli) fn interleavable(&self) -> bool {
        self.isolated.enabled()
            || self
                .compute_exports
                .as_ref()
                .is_some_and(|e| e.interleavable)
    }

    pub(super) fn park_compute(&mut self) {
        let host = self.store.data_mut();
        assert!(std::mem::take(&mut host.compute.submitted));
        self.parked.push(Parked {
            slot: self.parked.len(),
            exchange: host.exchange.take().expect("active request"),
        });
        if *compute::TRACE {
            eprintln!("unjw servlet suspended={}", self.parked.len());
        }
    }

    pub(in crate::runtime_cli) fn can_pair(&self, first: &HeaderMap, second: &HeaderMap) -> bool {
        if self.isolated.enabled() {
            return true; // Compare offered work before checking the shared CPU budget.
        }
        if !self.isolated.pending.is_empty()
            || self.compute_exports.is_none()
            || self.store.data().compute.failed
            || self.store.data().compute.recent_reduction == 0
            || !compute::can_submit(self.parked.len())
        {
            return false;
        }
        if self.interleavable() {
            return self.parked.len() < abi::MAX_SERVLET_JOBS;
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
        resume_slot: Option<usize>,
    ) -> wasmtime::Result<i32> {
        let exports = self.compute_exports.as_ref().unwrap();
        let resume = resume_slot.is_some();
        let slot = resume_slot.unwrap_or(self.parked.len());
        let flags = (slot as i32 * 2) | i32::from(resume);
        self.store.data_mut().compute.armed = !resume;
        let result = exports
            .drive
            .call(&mut self.store, (selected, token, flags));
        self.store.data_mut().compute.armed = false;
        let result = exports.leave.call(&mut self.store, ()).and(result);
        let handoff = &mut self.store.data_mut().compute;
        let result = match result {
            Ok(1) if resume || !handoff.submitted => {
                Err(wasmtime::Error::msg("unexpected servlet suspension"))
            }
            other => other,
        };
        if !matches!(result, Ok(1)) {
            // A trap between submission and suspension leaves an orphan.
            // Stop admitting new jobs but keep peers' completions intact.
            handoff.failed |= handoff.submitted;
            handoff.submitted = false;
            handoff.subtotal = None;
        }
        result
    }

    pub(in crate::runtime_cli) fn resume_compute(&mut self) -> Option<Work> {
        // Tokens are never reused. A trap after submission can leave a
        // completion whose exchange has already been discarded.
        let rx = self.store.data().compute.completed.receiver();
        let (index, value) = loop {
            let (token, value) = rx.recv().expect("owner retains sender");
            if let Some(index) = self.parked.iter().position(|p| p.exchange.token == token) {
                break (index, value);
            }
        };
        let Parked { exchange, slot, .. } = self.parked.swap_remove(index);
        let token = exchange.token;
        self.store.data_mut().exchange = Some(exchange);
        let _java = self.store.data().archive.enter_java();
        let result = match value {
            Some(value) => {
                self.store.data_mut().compute.subtotal = Some(value);
                self.drive_compute(0, token, Some(slot)).map(|_| ())
            }
            None => {
                self.store.data_mut().compute.failed = true;
                Err(wasmtime::Error::msg("isolated reduction failed"))
            }
        };
        if *compute::TRACE {
            eprintln!("unjw servlet compute=resume token={token}");
        }
        self.finish_dispatch(token, result)
    }
}
