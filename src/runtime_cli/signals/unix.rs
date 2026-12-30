//! A command can receive signals from its process without running Wasm in the handler.

use std::{
    collections::BTreeMap,
    mem::MaybeUninit,
    ops::Range,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};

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

        let mut original = MaybeUninit::<libc::sigaction>::zeroed();
        // SAFETY: Only query the disposition into writable original storage.
        if unsafe { libc::sigaction(host_number, ptr::null(), original.as_mut_ptr()) } != 0 {
            return Err(());
        }
        // SAFETY: sigaction initialized the complete action on success. Only replace
        // default or ignored dispositions, leaving other host handlers in place.
        let original = unsafe { original.assume_init() };
        let previous = match original.sa_sigaction {
            libc::SIG_DFL => DEFAULT,
            libc::SIG_IGN => IGNORE,
            _ => return Err(()),
        };
        if previous == IGNORE && matches!(NAMES[number], "HUP" | "INT" | "TERM") {
            return Ok(Some((IGNORE, IGNORE)));
        }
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

fn set_action(number: libc::c_int, disposition: u8) -> Result<(), ()> {
    use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction};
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

fn host_number(name: &str) -> Option<libc::c_int> {
    Some(match name {
        "HUP" => libc::SIGHUP,
        "INT" => libc::SIGINT,
        "TRAP" => libc::SIGTRAP,
        "ABRT" => libc::SIGABRT,
        "USR1" => libc::SIGUSR1,
        "USR2" => libc::SIGUSR2,
        "PIPE" => libc::SIGPIPE,
        "ALRM" => libc::SIGALRM,
        "TERM" => libc::SIGTERM,
        "CHLD" => libc::SIGCHLD,
        "CONT" => libc::SIGCONT,
        "TSTP" => libc::SIGTSTP,
        "TTIN" => libc::SIGTTIN,
        "TTOU" => libc::SIGTTOU,
        "URG" => libc::SIGURG,
        "XCPU" => libc::SIGXCPU,
        "XFSZ" => libc::SIGXFSZ,
        "VTALRM" => libc::SIGVTALRM,
        "PROF" => libc::SIGPROF,
        "WINCH" => libc::SIGWINCH,
        "IO" => libc::SIGIO,
        "SYS" => libc::SIGSYS,
        #[cfg(all(target_os = "linux", any(target_arch = "x86", target_arch = "x86_64")))]
        "STKFLT" => libc::SIGSTKFLT,
        #[cfg(all(target_os = "linux", any(target_arch = "x86", target_arch = "x86_64")))]
        "PWR" => libc::SIGPWR,
        _ => return None,
    })
}
