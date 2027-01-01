//! A command can receive signals from its process without running Wasm in the handler.

use std::{
    collections::BTreeMap,
    ops::Range,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};

use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction};

use super::NAMES;

const DEFAULT: u8 = 0;
const IGNORE: u8 = 1;
const JAVA: u8 = 2;
const MAX_HOST_SIGNAL: usize = 128;
const HOST_INDEX: Range<usize> = 1..MAX_HOST_SIGNAL;
static CLAIMED: AtomicBool = AtomicBool::new(false);
static NOTIFIED: AtomicBool = AtomicBool::new(false);
static PENDING: [AtomicBool; MAX_HOST_SIGNAL] = [const { AtomicBool::new(false) }; MAX_HOST_SIGNAL];

extern "C" fn receive(number: libc::c_int) {
    if let Some(pending) = PENDING.get(number as usize) {
        pending.store(true, Ordering::Release);
        NOTIFIED.store(true, Ordering::Release);
    }
}

struct Registration {
    original: libc::sigaction,
    host_number: libc::c_int,
    disposition: u8,
}

pub(super) struct Process {
    registrations: BTreeMap<usize, Registration>,
}

impl Process {
    pub(super) fn claim() -> Option<Self> {
        CLAIMED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()?;
        Some(Self {
            registrations: BTreeMap::new(),
        })
    }

    pub(super) fn listens(&self) -> bool {
        self.registrations
            .values()
            .any(|registration| registration.disposition == JAVA)
    }

    pub(super) fn register(
        &mut self,
        number: usize,
        disposition: u8,
    ) -> Result<Option<(u8, u8)>, ()> {
        let Some(host_number) = host_number(NAMES[number]) else {
            return Ok(None);
        };
        let index = host_number as usize;
        if !HOST_INDEX.contains(&index) {
            return Ok(None);
        }
        if let Some(registered) = self.registrations.get_mut(&number) {
            let previous = registered.disposition;
            if previous != disposition {
                set_action(host_number, disposition)?;
                registered.disposition = disposition;
                if disposition != JAVA {
                    PENDING[index].store(false, Ordering::Release);
                }
            }
            return Ok(Some((previous, disposition)));
        }

        let original = current_action(host_number)?;
        // Leave any existing host handler in place.
        let previous = match original.sa_sigaction {
            libc::SIG_DFL => DEFAULT,
            libc::SIG_IGN => IGNORE,
            _ => return Err(()),
        };
        if disposition != previous {
            PENDING[index].store(false, Ordering::Release);
            set_action(host_number, disposition)?;
            self.registrations.insert(
                number,
                Registration {
                    original,
                    host_number,
                    disposition,
                },
            );
        }
        Ok(Some((previous, disposition)))
    }

    pub(super) fn pending(&self) -> i32 {
        if !NOTIFIED.swap(false, Ordering::AcqRel) {
            return 0;
        }
        for (&signal, registration) in &self.registrations {
            if registration.disposition == JAVA
                && PENDING[registration.host_number as usize].swap(false, Ordering::AcqRel)
            {
                // Other pending signals will be checked at the next poll.
                NOTIFIED.store(true, Ordering::Release);
                return signal as i32;
            }
        }
        0
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: Each original came from sigaction for the same signal.
        for registration in self.registrations.values() {
            unsafe {
                libc::sigaction(
                    registration.host_number,
                    &registration.original,
                    ptr::null_mut(),
                );
            }
            PENDING[registration.host_number as usize].store(false, Ordering::Release);
        }
        NOTIFIED.store(false, Ordering::Release);
        CLAIMED.store(false, Ordering::Release);
    }
}

fn current_action(number: libc::c_int) -> Result<libc::sigaction, ()> {
    let mut action: libc::sigaction =
        SigAction::new(SigHandler::SigDfl, SaFlags::empty(), SigSet::empty()).into();
    // SAFETY: A null second argument only queries the disposition. The
    // initialized output is exclusively borrowed for the synchronous call.
    if unsafe { libc::sigaction(number, ptr::null(), &mut action) } != 0 {
        return Err(());
    }
    Ok(action)
}

fn set_action(number: libc::c_int, disposition: u8) -> Result<(), ()> {
    let signal = Signal::try_from(number).map_err(|_| ())?;
    let handler = match disposition {
        JAVA => SigHandler::Handler(receive),
        IGNORE => SigHandler::SigIgn,
        _ => SigHandler::SigDfl,
    };
    let action = SigAction::new(handler, SaFlags::SA_RESTART, SigSet::empty());
    // SAFETY: receive only updates static lock-free atomics. Process::claim
    // serializes ownership and Drop restores the previous disposition.
    unsafe { sigaction(signal, &action) }
        .map(|_| ())
        .map_err(|_| ())
}

// Only explicit registrations on a standalone command may affect the
// process. In particular, never change termination or fault handlers.
fn host_number(name: &str) -> Option<libc::c_int> {
    match name {
        "USR1" => Some(libc::SIGUSR1),
        "USR2" => Some(libc::SIGUSR2),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn registration_restores_disposition() {
        use super::*;

        // Never install a process-wide handler in the shared test runner.
        const CHILD: &str = "UNJW_SIGNAL_RESTORE_TEST_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["registration_restores_disposition", "--test-threads=1"])
                .env(CHILD, "1")
                .status()
                .unwrap();
            assert!(status.success());
            return;
        }
        assert!(current_action(-1).is_err());
        for name in ["USR1", "USR2"] {
            let guest = NAMES.iter().position(|&n| n == name).unwrap();
            let host = host_number(name).unwrap();
            let handler = || current_action(host).unwrap().sa_sigaction;
            let saved = handler();
            let previous = match saved {
                libc::SIG_DFL => DEFAULT,
                libc::SIG_IGN => IGNORE,
                _ => panic!("unexpected handler inherited by child"),
            };
            let mut process = Process::claim().unwrap();
            assert_eq!(process.register(guest, JAVA), Ok(Some((previous, JAVA))));
            assert!(process.listens());
            assert_eq!(handler(), receive as *const () as usize);
            receive(host);
            assert_eq!(process.pending(), guest as i32);
            assert_eq!(process.pending(), 0);
            assert_eq!(process.register(guest, IGNORE), Ok(Some((JAVA, IGNORE))));
            assert!(!process.listens());
            assert_eq!(handler(), libc::SIG_IGN);
            assert_eq!(process.register(guest, JAVA), Ok(Some((IGNORE, JAVA))));
            drop(process);
            assert_eq!(handler(), saved);
        }
    }

    #[test]
    fn only_user_signals_reach_the_process() {
        let mapped = super::NAMES
            .iter()
            .filter_map(|s| super::host_number(s))
            .collect::<Vec<_>>();
        assert_eq!(mapped, [libc::SIGUSR1, libc::SIGUSR2]);
    }
}
