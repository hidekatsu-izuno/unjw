//! Suspend OpenSSL's ClientHello processing while the Java server checks SNI.

use unjw_host_wasmtime::MutexExt;
use std::{
    ptr, slice,
    sync::{Arc, Mutex},
};

use foreign_types::ForeignTypeRef;
use openssl::{
    error::ErrorStack,
    ex_data::Index,
    ssl::{ClientHelloResponse, Ssl, SslAlert, SslContextBuilder, SslRef},
};
use openssl_sys as ffi;

use super::{alpn, metadata, resumption};
use metadata::ServerName;

static GATE: std::sync::LazyLock<Result<Index<Ssl, Arc<Gate>>, ErrorStack>> =
    std::sync::LazyLock::new(Ssl::new_ex_index);

#[derive(Default)]
struct Gate(Mutex<Option<ClientHello>>);

struct ClientHello {
    extension: [u8; 32],
    names: Vec<ServerName>,
    decision: Decision,
}

enum Decision {
    Pending,
    Issued,
    Complete { outcome: Outcome, resume: bool },
}

#[derive(Clone, Copy)]
pub enum Outcome {
    Accept,
    Reject,
    Failed,
}

pub struct SniTask {
    gate: Arc<Gate>,
    extension: [u8; 32],
}

pub(super) fn install(context: &mut SslContextBuilder) -> Result<(), ErrorStack> {
    GATE.as_ref().map_err(Clone::clone)?;
    context.set_client_hello_callback(|ssl, alert| {
        // Check SNI before OpenSSL dispatches certificate selection or resumes a ticket.
        let decision = gate(ssl).map_or(Ok(ClientHelloResponse::SUCCESS), |gate| {
            inspect(ssl, gate, alert)
        })?;
        if decision != ClientHelloResponse::SUCCESS {
            return Ok(decision);
        }
        let decision = metadata::shares::inspect(ssl, alert)?;
        if decision != ClientHelloResponse::SUCCESS {
            return Ok(decision);
        }
        let decision = alpn::inspect(ssl, alert)?;
        if decision == ClientHelloResponse::SUCCESS {
            resumption::record_client_hello(ssl, alpn::selected(ssl)).map_err(|_| {
                *alert = SslAlert::INTERNAL_ERROR;
                ErrorStack::get()
            })?;
        }
        Ok(decision)
    });
    Ok(())
}

pub fn prepare(ssl: &mut SslRef) -> Result<(), ErrorStack> {
    let index = *GATE.as_ref().map_err(Clone::clone)?;
    ssl.set_ex_data(index, Arc::new(Gate::default()));
    Ok(())
}

fn gate(ssl: &SslRef) -> Option<&Arc<Gate>> {
    ssl.ex_data(*GATE.as_ref().ok()?)
}

fn inspect(
    ssl: &SslRef,
    gate: &Gate,
    alert: &mut SslAlert,
) -> Result<ClientHelloResponse, ErrorStack> {
    let Some(extension) = extension(ssl, 0) else {
        return Ok(ClientHelloResponse::SUCCESS);
    };
    let fingerprint = unjw_crypto::sha256(extension).map_err(|_| {
        *alert = SslAlert::INTERNAL_ERROR;
        ErrorStack::get()
    })?;
    let mut current = gate.0.lock_unpoisoned();
    if let Some(hello) = current
        .as_mut()
        .filter(|hello| hello.extension == fingerprint)
    {
        return match &mut hello.decision {
            Decision::Pending | Decision::Issued => Ok(ClientHelloResponse::RETRY),
            Decision::Complete { outcome, resume } => {
                *resume = false;
                match outcome {
                    Outcome::Accept => Ok(ClientHelloResponse::SUCCESS),
                    Outcome::Reject => {
                        *alert = SslAlert::UNRECOGNIZED_NAME;
                        Err(ErrorStack::get())
                    }
                    Outcome::Failed => {
                        *alert = SslAlert::INTERNAL_ERROR;
                        Err(ErrorStack::get())
                    }
                }
            }
        };
    }
    let Some(names) = metadata::server_names(extension).filter(|names| !names.is_empty()) else {
        *alert = SslAlert::DECODE_ERROR;
        return Err(ErrorStack::get());
    };
    let mut seen = [false; 256];
    for name in &names {
        if std::mem::replace(&mut seen[usize::from(name.kind)], true)
            || name.kind == 0
                && std::str::from_utf8(&name.wire)
                    .ok()
                    .and_then(metadata::ascii_host)
                    .is_none()
        {
            *alert = SslAlert::ILLEGAL_PARAMETER;
            return Err(ErrorStack::get());
        }
    }
    *current = Some(ClientHello {
        extension: fingerprint,
        decision: Decision::Pending,
        names,
    });
    Ok(ClientHelloResponse::RETRY)
}

pub(super) fn extension(ssl: &SslRef, kind: u32) -> Option<&[u8]> {
    let mut data = ptr::null();
    let mut length = 0;
    // SAFETY: OpenSSL retains these bytes while its ClientHello callback is active.
    if unsafe { ffi::SSL_client_hello_get0_ext(ssl.as_ptr(), kind, &mut data, &mut length) } != 1 {
        return None;
    }
    Some(if length == 0 {
        &[]
    } else if data.is_null() || length > isize::MAX as usize {
        return None;
    } else {
        // SAFETY: The successful lookup returned this bounded range owned by ssl.
        unsafe { slice::from_raw_parts(data, length) }
    })
}

pub fn waiting(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        gate.0
            .lock_unpoisoned()
            .as_ref()
            .is_some_and(|hello| matches!(hello.decision, Decision::Pending | Decision::Issued))
    }) || alpn::waiting(ssl)
}

pub fn ready(ssl: &SslRef) -> bool {
    gate(ssl).is_some_and(|gate| {
        gate.0
            .lock_unpoisoned()
            .as_ref()
            .is_some_and(|hello| matches!(hello.decision, Decision::Complete { resume: true, .. }))
    }) || alpn::ready(ssl)
}

pub fn claim(ssl: &SslRef) -> Option<(SniTask, Vec<ServerName>)> {
    let gate = gate(ssl)?;
    let mut current = gate.0.lock_unpoisoned();
    let hello = current
        .as_mut()
        .filter(|hello| matches!(hello.decision, Decision::Pending))?;
    hello.decision = Decision::Issued;
    Some((
        SniTask {
            gate: Arc::clone(gate),
            extension: hello.extension,
        },
        std::mem::take(&mut hello.names),
    ))
}

impl SniTask {
    pub fn complete(&self, outcome: Outcome) {
        let mut current = self.gate.0.lock_unpoisoned();
        if let Some(hello) = current.as_mut()
            && hello.extension == self.extension
            && matches!(hello.decision, Decision::Issued)
        {
            hello.decision = Decision::Complete {
                outcome,
                resume: true,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::ssl::ErrorCode;
    use std::pin::Pin;
    use tokio::io::duplex;
    use tokio_openssl::SslStream;

    #[tokio::test]
    async fn tls_client_hello_waits_for_sni_and_sends_rejection_alerts() {
        let (clients, servers) = super::super::test_contexts();
        for (name, outcome, alert) in [
            (None, Outcome::Reject, None),
            (Some("valid.example"), Outcome::Accept, None),
            (
                Some("rejected.example"),
                Outcome::Reject,
                Some(SslAlert::UNRECOGNIZED_NAME),
            ),
            (
                Some("failed.example"),
                Outcome::Failed,
                Some(SslAlert::INTERNAL_ERROR),
            ),
        ] {
            let (client, server) = duplex(65536);
            let mut client_ssl = Ssl::new(&clients).unwrap();
            if let Some(name) = name {
                client_ssl.set_hostname(name).unwrap();
            }
            let mut server_ssl = Ssl::new(&servers).unwrap();
            prepare(&mut server_ssl).unwrap();
            let mut client = SslStream::new(client_ssl, client).unwrap();
            let mut server = SslStream::new(server_ssl, server).unwrap();
            let (client, server) = tokio::join!(Pin::new(&mut client).connect(), async {
                if let Some(name) = name {
                    let error = Pin::new(&mut server).accept().await.unwrap_err();
                    assert_eq!(error.code(), ErrorCode::WANT_CLIENT_HELLO_CB);
                    assert!(waiting(server.ssl()));
                    let (task, names) = claim(server.ssl()).unwrap();
                    assert_eq!(
                        names,
                        [ServerName {
                            kind: 0,
                            wire: name.as_bytes().to_vec()
                        }]
                    );
                    assert!(claim(server.ssl()).is_none());
                    task.complete(outcome);
                    assert!(ready(server.ssl()));
                }
                Pin::new(&mut server).accept().await
            });
            if let Some(alert) = alert {
                let error = client.unwrap_err();
                assert!(
                    error
                        .ssl_error()
                        .unwrap()
                        .errors()
                        .iter()
                        .any(|error| { error.reason_code() == alert.reason_code() })
                );
                assert!(server.is_err());
            } else {
                client.unwrap();
                server.unwrap();
            }
        }
    }
}
