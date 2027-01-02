//! A Java selector runs while OpenSSL is paused in the server ClientHello callback.

use unjw_host_wasmtime::MutexExt;
use std::sync::{Arc, LazyLock, Mutex};

use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{AlpnError, ClientHelloResponse, Ssl, SslAlert, SslRef},
};

use super::{matcher, options::protocols_in};

const APPLICATION_PROTOCOL: u32 = 16;
static SELECTOR: LazyLock<Result<Index<Ssl, Arc<Gate>>, ErrorStack>> =
    LazyLock::new(Ssl::new_ex_index);

#[derive(Default)]
struct Gate(Mutex<Option<Offer>>);

struct Offer {
    fingerprint: [u8; 32],
    protocols: Vec<String>,
    state: State,
}

enum State {
    Pending,
    Issued,
    Complete { selection: Selection, resume: bool },
}

enum Selection {
    Protocol(Vec<u8>),
    Omit,
    Reject,
    Failed,
}

pub struct Task {
    gate: Arc<Gate>,
    fingerprint: [u8; 32],
}

pub fn prepare(ssl: &mut SslRef) -> Result<(), ErrorStack> {
    let index = *SELECTOR.as_ref().map_err(Clone::clone)?;
    ssl.set_ex_data(index, Arc::new(Gate::default()));
    super::metadata::track_offer(ssl);
    Ok(())
}

fn gate(ssl: &SslRef) -> Option<&Arc<Gate>> {
    ssl.ex_data(*SELECTOR.as_ref().ok()?)
}

pub(super) fn inspect(
    ssl: &SslRef,
    alert: &mut SslAlert,
) -> Result<ClientHelloResponse, ErrorStack> {
    let Some(gate) = gate(ssl) else {
        return Ok(ClientHelloResponse::SUCCESS);
    };
    let Some(extension) = matcher::extension(ssl, APPLICATION_PROTOCOL) else {
        return Ok(ClientHelloResponse::SUCCESS);
    };
    let fingerprint = unjw_crypto::sha256(extension).map_err(|_| {
        *alert = SslAlert::INTERNAL_ERROR;
        ErrorStack::get()
    })?;
    let mut offer = gate.0.lock_unpoisoned();
    if let Some(offer) = offer
        .as_mut()
        .filter(|offer| offer.fingerprint == fingerprint)
    {
        return match &mut offer.state {
            State::Pending | State::Issued => Ok(ClientHelloResponse::RETRY),
            State::Complete { selection, resume } => {
                *resume = false;
                match selection {
                    Selection::Protocol(_) | Selection::Omit => Ok(ClientHelloResponse::SUCCESS),
                    Selection::Reject => {
                        *alert = SslAlert::NO_APPLICATION_PROTOCOL;
                        Err(ErrorStack::get())
                    }
                    Selection::Failed => {
                        *alert = SslAlert::INTERNAL_ERROR;
                        Err(ErrorStack::get())
                    }
                }
            }
        };
    }
    let Some(protocols) = decode(extension) else {
        *alert = SslAlert::DECODE_ERROR;
        return Err(ErrorStack::get());
    };
    *offer = Some(Offer {
        fingerprint,
        protocols,
        state: State::Pending,
    });
    Ok(ClientHelloResponse::RETRY)
}

fn decode(extension: &[u8]) -> Option<Vec<String>> {
    let (length, mut wire) = extension.split_first_chunk::<2>()?;
    if usize::from(u16::from_be_bytes(*length)) != wire.len() || wire.is_empty() {
        return None;
    }
    let mut protocols = Vec::new();
    while let Some((&length, rest)) = wire.split_first() {
        if length == 0 {
            return None;
        }
        let (protocol, remaining) = rest.split_at_checked(usize::from(length))?;
        protocols.push(protocol.iter().copied().map(char::from).collect());
        wire = remaining;
    }
    Some(protocols)
}

pub fn waiting(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        gate.0
            .lock_unpoisoned()
            .as_ref()
            .is_some_and(|offer| matches!(offer.state, State::Pending | State::Issued))
    })
}

pub fn ready(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        gate.0
            .lock_unpoisoned()
            .as_ref()
            .is_some_and(|offer| matches!(offer.state, State::Complete { resume: true, .. }))
    })
}

pub fn claim(ssl: &SslRef) -> Option<(Task, Vec<String>)> {
    let gate = gate(ssl)?;
    let mut current = gate.0.lock_unpoisoned();
    let offer = current
        .as_mut()
        .filter(|offer| matches!(offer.state, State::Pending))?;
    offer.state = State::Issued;
    Some((
        Task {
            gate: Arc::clone(gate),
            fingerprint: offer.fingerprint,
        },
        offer.protocols.clone(),
    ))
}

impl Task {
    pub fn complete(&self, selected: Option<&str>, failed: bool) {
        let mut current = self.gate.0.lock_unpoisoned();
        let Some(offer) = current.as_mut().filter(|offer| {
            offer.fingerprint == self.fingerprint && matches!(offer.state, State::Issued)
        }) else {
            return;
        };
        let selection = if failed {
            Selection::Failed
        } else {
            match selected {
                Some("") => Selection::Omit,
                Some(protocol) if offer.protocols.iter().any(|offered| offered == protocol) => {
                    // The offered names were decoded one byte at a time.
                    Selection::Protocol(protocol.chars().map(|unit| unit as u8).collect())
                }
                _ => Selection::Reject,
            }
        };
        offer.protocols = Vec::new();
        offer.state = State::Complete {
            selection,
            resume: true,
        };
    }
}

pub(super) fn selected(ssl: &SslRef) -> Option<Vec<u8>> {
    let offer = gate(ssl)?.0.lock_unpoisoned();
    match &offer.as_ref()?.state {
        State::Complete {
            selection: Selection::Protocol(protocol),
            ..
        } => Some(protocol.clone()),
        State::Complete {
            selection: Selection::Omit,
            ..
        } => Some(Vec::new()),
        _ => None,
    }
}

pub(super) fn select<'a>(ssl: &SslRef, offered: &'a [u8]) -> Option<Result<&'a [u8], AlpnError>> {
    let gate = gate(ssl)?;
    let offer = gate.0.lock_unpoisoned();
    Some(match offer.as_ref().map(|offer| &offer.state) {
        Some(State::Complete {
            selection: Selection::Protocol(protocol),
            ..
        }) => protocols_in(offered)
            .find(|candidate| *candidate == protocol)
            .ok_or(AlpnError::ALERT_FATAL),
        Some(State::Complete {
            selection: Selection::Omit,
            ..
        }) => Err(AlpnError::NOACK),
        _ => Err(AlpnError::ALERT_FATAL),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::ssl::ErrorCode;
    use std::pin::Pin;
    use tokio::io::duplex;
    use tokio_openssl::SslStream;

    #[tokio::test]
    async fn alpn_selector_resumes_openssl_with_the_selected_bytes_or_an_alert() {
        let (clients, servers) = super::super::test_contexts();
        for protocol in [
            unjw::wasm::archive_runtime::crypto::TLS_1_2,
            unjw::wasm::archive_runtime::crypto::TLS_1_3,
        ] {
            for (selected, expected, alert) in [
                (Some("proto-é"), Some(&b"proto-\xe9"[..]), None),
                (Some(""), None, None),
                (None, None, Some(SslAlert::NO_APPLICATION_PROTOCOL)),
                (
                    Some("unknown"),
                    None,
                    Some(SslAlert::NO_APPLICATION_PROTOCOL),
                ),
            ] {
                let (client, server) = duplex(65536);
                let mut client_ssl = Ssl::new(&clients).unwrap();
                super::super::protocols(&mut client_ssl, protocol).unwrap();
                client_ssl.set_alpn_protos(b"\x02h2\x07proto-\xe9").unwrap();
                let mut server_ssl = Ssl::new(&servers).unwrap();
                super::super::protocols(&mut server_ssl, protocol).unwrap();
                prepare(&mut server_ssl).unwrap();
                let mut client = SslStream::new(client_ssl, client).unwrap();
                let mut server = SslStream::new(server_ssl, server).unwrap();
                let (client_status, server_status) =
                    tokio::join!(Pin::new(&mut client).connect(), async {
                        let error = Pin::new(&mut server).accept().await.unwrap_err();
                        assert_eq!(error.code(), ErrorCode::WANT_CLIENT_HELLO_CB);
                        assert!(matcher::waiting(server.ssl()));
                        let (task, offered) = claim(server.ssl()).unwrap();
                        assert_eq!(offered, ["h2", "proto-é"]);
                        assert!(claim(server.ssl()).is_none());
                        task.complete(selected, false);
                        assert!(matcher::ready(server.ssl()));
                        Pin::new(&mut server).accept().await
                    });
                if let Some(alert) = alert {
                    assert!(server_status.is_err());
                    assert!(
                        client_status
                            .unwrap_err()
                            .ssl_error()
                            .unwrap()
                            .errors()
                            .iter()
                            .any(|error| error.reason_code() == alert.reason_code())
                    );
                } else {
                    client_status.unwrap();
                    server_status.unwrap();
                    assert_eq!(client.ssl().selected_alpn_protocol(), expected);
                    assert_eq!(server.ssl().selected_alpn_protocol(), expected);
                }
            }
        }
    }
}
