//! Signal dispositions owned by one Wasmtime store.

use unjw::wasm::signals::{INTERFACE, MODULE, NAMES};
use wasmtime::Caller;

use super::http_host::HostState;

#[cfg(unix)]
mod unix;

#[derive(Default)]
pub(super) struct Signals {
    dispositions: [u8; NAMES.len()],
    #[cfg(unix)]
    process: Option<unix::Process>,
}

impl Signals {
    pub(super) fn for_command() -> Self {
        Self {
            #[cfg(unix)]
            process: unix::Process::claim(),
            ..Self::default()
        }
    }

    fn register(&mut self, number: i32, disposition: i64) -> i64 {
        let number = number as usize;
        // These signals are reserved by the VM or cannot be caught.
        if number == 0
            || number >= self.dispositions.len()
            || unjw::wasm::signals::RESERVED & (1 << number) != 0
            || !matches!(disposition, 0..=2)
        {
            return -1;
        }
        let slot = &mut self.dispositions[number];
        #[cfg(unix)]
        if let Some(process) = &mut self.process {
            match process.register(number, disposition as u8) {
                Ok(Some((previous, current))) => {
                    *slot = current;
                    return i64::from(previous);
                }
                Err(()) => return -1,
                Ok(None) => {}
            }
        }
        i64::from(std::mem::replace(slot, disposition as u8))
    }

    fn disposition(&self, number: i32) -> i32 {
        self.dispositions
            .get(number as usize)
            .copied()
            .map_or(-1, i32::from)
    }

    fn pending(&mut self) -> i32 {
        #[cfg(unix)]
        if let Some(process) = &mut self.process {
            return process.pending();
        }
        0
    }

    fn limit_wait(&self, duration: i64) -> i64 {
        #[cfg(unix)]
        if self.process.as_ref().is_some_and(unix::Process::listens) {
            return duration.min(20_000_000);
        }
        duration
    }
}

pub(super) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    signals: impl Fn(&mut T) -> &mut Signals + Copy + Send + Sync + 'static,
) -> anyhow::Result<()> {
    linker.func_wrap(
        MODULE,
        "register",
        move |mut caller: Caller<'_, T>, number: i32, disposition: i64| {
            signals(caller.data_mut()).register(number, disposition)
        },
    )?;
    linker.func_wrap(
        MODULE,
        "disposition",
        move |mut caller: Caller<'_, T>, number: i32| {
            signals(caller.data_mut()).disposition(number)
        },
    )?;
    linker.func_wrap(MODULE, "pending", move |mut caller: Caller<'_, T>| {
        signals(caller.data_mut()).pending()
    })?;
    linker.func_wrap(
        MODULE,
        "limit-wait",
        move |mut caller: Caller<'_, T>, duration: i64| {
            signals(caller.data_mut()).limit_wait(duration)
        },
    )?;
    Ok(())
}

pub(super) fn link(linker: &mut wasmtime::component::Linker<HostState>) -> anyhow::Result<()> {
    let mut instance = linker.instance(INTERFACE)?;
    instance.func_wrap(
        "register",
        |mut store, (number, disposition): (i32, i64)| {
            Ok((store.data_mut().signals.register(number, disposition),))
        },
    )?;
    instance.func_wrap("disposition", |store, (number,): (i32,)| {
        Ok((store.data().signals.disposition(number),))
    })?;
    instance.func_wrap("pending", |mut store, (): ()| {
        Ok((store.data_mut().signals.pending(),))
    })?;
    instance.func_wrap("limit-wait", |store, (duration,): (i64,)| {
        Ok((store.data().signals.limit_wait(duration),))
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Signals;

    #[test]
    fn isolated_stores_keep_separate_dispositions() {
        let mut first = Signals::default();
        let mut second = Signals::default();
        assert_eq!(first.register(10, 2), 0);
        assert_eq!(second.register(10, 1), 0);
        assert_eq!(first.disposition(10), 2);
        assert_eq!(second.disposition(10), 1);
        assert_eq!(first.register(11, 2), -1);
        assert_eq!(first.pending(), 0);
        assert_eq!(first.limit_wait(30_000_000), 30_000_000);
    }
}
