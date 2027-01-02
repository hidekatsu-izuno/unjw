//! Inspect TLS 1.3 key shares on the Java store before OpenSSL selects a group.
use unjw_host_wasmtime::MutexExt;
use std::{
    collections::VecDeque,
    ffi::{CStr, CString},
    sync::{Arc, LazyLock, Mutex},
};

use unjw::wasm::archive_runtime::{crypto::TLS_1_3, tls_algorithms::FFDHE};
use openssl::{
    bn::BigNum,
    dh::Dh,
    error::ErrorStack,
    ex_data::Index,
    pkey::{PKey, Public},
    ssl::{ClientHelloResponse, Ssl, SslAlert, SslRef},
};

use super::{Exchange, Wire, offered_protocols};
use crate::{HandshakeAlgorithms, matcher::extension};

static OFFERS: LazyLock<Result<Index<Ssl, Mutex<Offers>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

struct Offers {
    groups: Arc<CStr>,
    hello: Option<[u8; 32]>,
    pending: VecDeque<Share>,
    allowed: Vec<Share>,
    declined: bool,
}

struct Share {
    name: &'static str,
    key: PKey<Public>,
}

pub fn prepare(
    ssl: &mut SslRef,
    groups: &Arc<CStr>,
) -> Result<(), ErrorStack> {
    ssl.set_ex_data(
        *OFFERS.as_ref().map_err(Clone::clone)?,
        Mutex::new(Offers {
            groups: groups.clone(),
            hello: None,
            pending: VecDeque::new(),
            allowed: Vec::new(),
            declined: false,
        }),
    );
    Ok(())
}

fn offers(ssl: &SslRef) -> Option<&Mutex<Offers>> {
    ssl.ex_data(*OFFERS.as_ref().ok()?)
}

pub fn pending(ssl: &SslRef) -> Option<PKey<Public>> {
    Some(offers(ssl)?.lock().ok()?.pending.front()?.key.clone())
}

pub fn decide(ssl: &SslRef, accept: bool) -> bool {
    let Some(state) = offers(ssl) else {
        return false;
    };
    let mut state = state.lock_unpoisoned();
    let Some(share) = state.pending.pop_front() else {
        return false;
    };
    if accept {
        state.allowed.push(share);
    } else {
        state.declined = true;
    }
    true
}

pub fn checked(ssl: &SslRef, key: &PKey<Public>) -> bool {
    offers(ssl).is_some_and(|state| {
        state
            .lock_unpoisoned()
            .allowed
            .iter()
            .any(|share| key.public_eq(&share.key))
    })
}

pub fn inspect(
    ssl: &mut SslRef,
    alert: &mut SslAlert,
) -> Result<ClientHelloResponse, ErrorStack> {
    let Some(state) = offers(ssl) else {
        return Ok(ClientHelloResponse::SUCCESS);
    };
    if !extension(ssl, 43).is_some_and(|v| offered_protocols(v) & TLS_1_3 != 0) {
        return Ok(ClientHelloResponse::SUCCESS);
    }
    let Some(bytes) = extension(ssl, 51) else {
        return Ok(ClientHelloResponse::SUCCESS);
    };
    let mut state = state.lock_unpoisoned();
    let fingerprint = unjw_crypto::sha256(bytes).map_err(|_| {
        *alert = SslAlert::INTERNAL_ERROR;
        ErrorStack::get()
    })?;
    if state.hello != Some(fingerprint) {
        let Some(shares) = decode(bytes, &state.groups) else {
            *alert = SslAlert::DECODE_ERROR;
            return Err(ErrorStack::get());
        };
        state.hello = Some(fingerprint);
        state.pending = shares;
        state.allowed.clear();
        state.declined = false;
    }
    if !state.pending.is_empty() {
        return Ok(ClientHelloResponse::RETRY);
    }
    // No mutually enabled share: let OpenSSL issue HelloRetryRequest.
    if !state.declined {
        return Ok(ClientHelloResponse::SUCCESS);
    }
    if state.allowed.is_empty() {
        *alert = SslAlert::HANDSHAKE_FAILURE;
        return Err(ErrorStack::get());
    }
    let names = state
        .groups
        .to_bytes()
        .split(|b| *b == b':')
        .filter(|name| {
            state
                .allowed
                .iter()
                .any(|share| share.name.as_bytes() == *name)
        })
        .collect::<Vec<_>>()
        .join(&b':');
    drop(state);
    HandshakeAlgorithms {
        groups: Some(Arc::from(CString::new(names).expect("group names"))),
        schemes: None,
    }
    .apply(ssl)
    .map_err(|_| ErrorStack::get())?;
    Ok(ClientHelloResponse::SUCCESS)
}

fn decode(bytes: &[u8], enabled: &CStr) -> Option<VecDeque<Share>> {
    let mut extension = Wire(bytes);
    let mut entries = Wire(extension.vector16()?);
    if !extension.0.is_empty() {
        return None;
    }
    let mut shares = VecDeque::<Share>::new();
    while !entries.0.is_empty() {
        let group = entries.number()?;
        let data = entries.vector16()?;
        let name = match group {
            23 => "P-256",
            24 => "P-384",
            25 => "P-521",
            29 => "X25519",
            30 => "X448",
            256..=260 => FFDHE[usize::from(group - 256)].0,
            _ => continue,
        };
        if !enabled
            .to_bytes()
            .split(|b| *b == b':')
            .any(|token| token == name.as_bytes())
        {
            continue;
        }
        if shares.iter().any(|share| share.name == name) {
            return None;
        }
        let key = if group >= 256 {
            let dh = Dh::params_from_pem(FFDHE[usize::from(group - 256)].1).ok()?;
            if data.len() != dh.prime_p().num_bytes() as usize {
                return None;
            }
            PKey::from_dh(dh.set_public_key(BigNum::from_slice(data).ok()?).ok()?).ok()?
        } else {
            Exchange::ec_key(group, data)?
        };
        shares.push_back(Share { name, key });
    }
    Some(shares)
}
