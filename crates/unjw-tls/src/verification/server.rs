//! Run a server handshake step off the caller's stack while Java checks the peer.

use unjw_host_wasmtime::MutexExt;
use std::sync::{Arc, Condvar, Mutex};

use openssl::{
    error::ErrorStack,
    ssl::SslRef,
    stack::Stack,
    x509::{X509, X509Name},
};
use tokio::sync::oneshot;
use wasmtime_wasi::runtime::{AbortOnDropJoinHandle, spawn_blocking};

use super::{Gate, Request, State, Task, Verdict, claim_gate, gate};
use crate::Session;

pub(super) struct Server {
    host: Option<String>,
    port: i32,
    step: Mutex<Option<Step>>,
    verdict: Condvar,
    authorities: Mutex<Authorities>,
}

enum Authorities {
    New,
    Pending,
    Issued,
    Ready(Option<Stack<X509Name>>),
    Applied,
}

struct Step {
    notice: oneshot::Sender<View>,
    previous: Option<Arc<Session>>,
}

struct View {
    session: Option<Arc<Session>>,
    alpn: Option<Vec<u8>>,
}

impl Server {
    pub(super) fn new(host: Option<&str>, port: i32) -> Self {
        Self {
            host: host.map(str::to_owned),
            port,
            step: Mutex::new(None),
            verdict: Condvar::new(),
            authorities: Mutex::new(Authorities::New),
        }
    }

    pub(super) fn resume(&self) {
        self.verdict.notify_one();
    }

    pub(super) fn configure_authorities(&self, ssl: &mut SslRef) -> i32 {
        let mut state = self
            .authorities
            .lock_unpoisoned();
        match &mut *state {
            Authorities::New => {
                *state = Authorities::Pending;
                -1
            }
            Authorities::Pending | Authorities::Issued => -1,
            Authorities::Ready(names) => {
                let Some(names) = names.take() else {
                    return 0;
                };
                ssl.set_client_ca_list(names);
                *state = Authorities::Applied;
                1
            }
            Authorities::Applied => 1,
        }
    }

    pub(super) fn waiting_for_authorities(&self) -> bool {
        matches!(
            *self
                .authorities
                .lock_unpoisoned(),
            Authorities::Pending | Authorities::Issued
        )
    }

    pub(super) fn authorities_ready(&self) -> bool {
        matches!(
            *self
                .authorities
                .lock_unpoisoned(),
            Authorities::Ready(_)
        )
    }

    pub(super) fn claim_authorities(&self) -> bool {
        let mut state = self
            .authorities
            .lock_unpoisoned();
        if matches!(*state, Authorities::Pending) {
            *state = Authorities::Issued;
            true
        } else {
            false
        }
    }

    pub(super) fn submit_authorities(&self, certificates: Option<Vec<X509>>) {
        fn names(certificates: Vec<X509>) -> Result<Stack<X509Name>, ErrorStack> {
            let mut names = Stack::new()?;
            for certificate in certificates {
                names.push(certificate.subject_name().to_owned()?)?;
            }
            Ok(names)
        }

        let mut state = self
            .authorities
            .lock_unpoisoned();
        if matches!(*state, Authorities::Issued) {
            *state = Authorities::Ready(certificates.and_then(|certs| names(certs).ok()));
        }
    }

    pub(super) fn verify(&self, gate: &Gate, ssl: &SslRef, request: Request) -> bool {
        {
            let mut state = gate.state.lock_unpoisoned();
            match *state {
                State::New => *state = State::Pending(request),
                State::Decided { verdict, .. } => return verdict != Verdict::Reject,
                _ => return false,
            }
        }
        // The callback can only wait when a worker owns the OpenSSL stream.
        let Some(step) = self.step.lock_unpoisoned().take() else {
            return false;
        };
        let Ok(session) =
            Session::observe(ssl, self.host.as_deref(), self.port, step.previous.as_ref())
        else {
            return false;
        };
        let alpn = ssl.selected_alpn_protocol().map(<[u8]>::to_vec);
        if step.notice.send(View { session, alpn }).is_err() {
            return false;
        }
        let state = gate.state.lock_unpoisoned();
        let mut state = self
            .verdict
            .wait_while(state, |state| {
                matches!(state, State::Pending(_) | State::Issued)
            })
            .expect("certificate verification");
        if let State::Decided { verdict, resume } = &mut *state {
            *resume = false;
            *verdict != Verdict::Reject
        } else {
            false
        }
    }
}

pub struct ServerGate(Arc<Gate>);

pub fn server_gate(ssl: &SslRef) -> Option<ServerGate> {
    let gate = gate(ssl)?;
    gate.server.as_ref()?;
    let state = gate.state.lock_unpoisoned();
    matches!(*state, State::New).then(|| ServerGate(Arc::clone(gate)))
}

pub struct Worker<T> {
    gate: Arc<Gate>,
    notice: Option<oneshot::Receiver<View>>,
    running: bool,
    view: Option<View>,
    job: AbortOnDropJoinHandle<T>,
}

impl<T: Send + 'static> Worker<T> {
    pub fn start(
        ServerGate(gate): ServerGate,
        previous: Option<Arc<Session>>,
        drive: impl FnOnce() -> T + Send + 'static,
    ) -> Self {
        let server = gate
            .server
            .as_ref()
            .expect("server certificate verification");
        let (notice, receiver) = oneshot::channel();
        *server.step.lock_unpoisoned() = Some(Step { notice, previous });
        Self {
            gate,
            notice: Some(receiver),
            running: true,
            view: None,
            job: spawn_blocking(drive),
        }
    }

    pub async fn advance(&mut self) -> Option<T> {
        if self.view.is_some() && self.waiting() {
            return None;
        }
        let output = if let Some(notice) = &mut self.notice {
            tokio::select! {
                // Observe the pause before the job can complete verification.
                biased;
                view = notice => {
                    self.notice = None;
                    if let Ok(view) = view {
                        self.view = Some(view);
                        return None;
                    }
                    (&mut self.job).await
                }
                output = &mut self.job => output,
            }
        } else {
            (&mut self.job).await
        };
        self.running = false;
        let server = self
            .gate
            .server
            .as_ref()
            .expect("server certificate verification");
        server.step.lock_unpoisoned().take();
        Some(output)
    }

    pub async fn stop(mut self) {
        self.cancel();
        (&mut self.job).await;
    }

    pub fn waiting(&self) -> bool {
        self.gate.waiting()
    }

    pub fn claim(&self) -> Option<(Task, Request)> {
        claim_gate(&self.gate)
    }

    pub fn session(&self) -> Option<&Arc<Session>> {
        self.view.as_ref()?.session.as_ref()
    }

    pub fn alpn(&self) -> Option<&[u8]> {
        self.view.as_ref()?.alpn.as_deref()
    }
}

impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl<T> Worker<T> {
    fn cancel(&mut self) {
        if std::mem::take(&mut self.running) {
            let mut state = self.gate.state.lock_unpoisoned();
            *state = State::Cancelled;
            self.gate
                .server
                .as_ref()
                .expect("server certificate verification")
                .resume();
        }
    }
}
