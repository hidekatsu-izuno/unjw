//! Pause OpenSSL while a Java X.509 key manager chooses local credentials.

use unjw_host_wasmtime::MutexExt;
use std::sync::{Arc, LazyLock, Mutex};

use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{Ssl, SslRef},
};

use super::{Credential, Credentials, IDENTITIES, Identity, key_type, peer_authorities};
use crate::metadata::shared_schemes;

static SELECTION: LazyLock<Result<Index<Ssl, Arc<Mutex<State>>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

enum State {
    New,
    Pending(Request),
    Issued,
    Selected(Option<Identity>),
    Failed,
    Done,
}

pub struct Request {
    pub types: Vec<&'static str>,
    pub issuers: Vec<Vec<u8>>,
}

pub struct Task {
    state: Arc<Mutex<State>>,
    types: Vec<&'static str>,
}

pub fn prepare(ssl: &mut SslRef) -> Result<(), ErrorStack> {
    let context = *IDENTITIES.as_ref().map_err(Clone::clone)?;
    if ssl
        .ssl_context()
        .ex_data(context)
        .is_some_and(|source| matches!(source.as_ref(), Credentials::Java))
    {
        let index = *SELECTION.as_ref().map_err(Clone::clone)?;
        ssl.set_ex_data(index, Arc::new(Mutex::new(State::New)));
    }
    Ok(())
}

fn state(ssl: &SslRef) -> Option<&Arc<Mutex<State>>> {
    ssl.ex_data(*SELECTION.as_ref().ok()?)
}

pub(super) fn select(ssl: &mut SslRef) -> Result<i32, ErrorStack> {
    let Some(selection) = state(ssl).cloned() else {
        // This transport has no Java callback dispatcher.
        return Ok(0);
    };
    let mut selection = selection.lock_unpoisoned();
    match &*selection {
        State::New => {
            let request = Request::read(ssl)?;
            *selection = State::Pending(request);
            return Ok(-1);
        }
        State::Pending(_) | State::Issued => return Ok(-1),
        State::Failed => return Ok(0),
        State::Done => return Ok(1),
        State::Selected(_) => {}
    }
    let State::Selected(identity) = std::mem::replace(&mut *selection, State::Done) else {
        unreachable!("selected TLS credentials");
    };
    if let Some(identity) = identity {
        let credential = Credential::new(identity)?;
        if let Some(leaf) = credential.identity.certificates.first()
            && credential.compatible(ssl, leaf)
        {
            credential.apply(ssl)?;
        }
    }
    Ok(1)
}

impl Request {
    fn read(ssl: &SslRef) -> Result<Self, ErrorStack> {
        let mut types = Vec::new();
        for scheme in shared_schemes(ssl) {
            let algorithm = match scheme {
                0x0804..=0x0806 | 0x0201 | 0x0301 | 0x0401 | 0x0501 | 0x0601 => "RSA",
                0x0809..=0x080b => "RSASSA-PSS",
                0x0807 | 0x0808 => "EdDSA",
                0x081a..=0x081c => "EC",
                0x0200..=0x0603 => match scheme as u8 {
                    2 => "DSA",
                    3 => "EC",
                    _ => continue,
                },
                _ => continue,
            };
            if !types.contains(&algorithm) {
                types.push(algorithm);
            }
        }
        if types.is_empty() && ssl.version_str() == "TLSv1.2" {
            types.extend(["RSA", "EC"]);
        }
        let issuers = peer_authorities(ssl)
            .into_iter()
            .flat_map(|names| names.iter())
            .map(|name| name.to_der())
            .collect::<Result<_, _>>()?;
        Ok(Self { types, issuers })
    }
}

pub fn claim(ssl: &SslRef) -> Option<(Task, Request)> {
    let state = state(ssl)?;
    let mut selection = state.lock_unpoisoned();
    if !matches!(*selection, State::Pending(_)) {
        return None;
    }
    let State::Pending(request) = std::mem::replace(&mut *selection, State::Issued) else {
        unreachable!("pending TLS credentials");
    };
    Some((
        Task {
            state: Arc::clone(state),
            types: request.types.clone(),
        },
        request,
    ))
}

pub fn waiting(ssl: &SslRef) -> bool {
    state(ssl).is_some_and(|state| {
        matches!(
            *state.lock_unpoisoned(),
            State::Pending(_) | State::Issued
        )
    })
}

pub fn ready(ssl: &SslRef) -> bool {
    state(ssl).is_some_and(|state| {
        matches!(
            *state.lock_unpoisoned(),
            State::Selected(_) | State::Failed
        )
    })
}

impl Task {
    pub fn select(
        &self,
        identity: Identity,
        expected: Option<&str>,
    ) -> bool {
        let algorithm = key_type(identity.key.id());
        if !algorithm.is_some_and(|algorithm| self.types.contains(&algorithm))
            || expected.is_some_and(|expected| algorithm != Some(expected))
            || !identity.certificates.first().is_some_and(|leaf| {
                leaf.public_key()
                    .is_ok_and(|public| public.public_eq(&identity.key))
            })
        {
            return false;
        }
        self.finish(State::Selected(Some(identity)));
        true
    }

    pub fn finish_without_key(&self, failed: bool) {
        self.finish(if failed {
            State::Failed
        } else {
            State::Selected(None)
        });
    }

    fn finish(&self, outcome: State) {
        let mut state = self.state.lock_unpoisoned();
        if matches!(*state, State::Issued) {
            *state = outcome;
        }
    }
}
