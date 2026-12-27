//! Own Java request and connection identity for their transport lifetimes.

use std::sync::{Arc, OnceLock};

use hyper::{Version, http::request::Parts};
use unjw::wasm::archive_runtime::{
    Import, MODULE, servlet_authentication, servlet_request_origin as abi,
};
use wasmtime::{Caller, EqRef, Linker, OwnedRooted, Result, Rooted};

use super::{Exchange, Host, active};

#[derive(Clone, Default)]
pub(in crate::runtime_cli) struct ConnectionObject(Arc<OnceLock<OwnedRooted<EqRef>>>);

#[derive(Default)]
pub(super) struct State {
    request_id: OnceLock<OwnedRooted<EqRef>>,
    protocol_request_id: OnceLock<OwnedRooted<EqRef>>,
    principal: OnceLock<OwnedRooted<EqRef>>,
    stream_id: Option<h2::StreamId>,
    connection: ConnectionObject,
}

impl State {
    pub(super) fn clear_principal(&mut self) {
        self.principal.take();
    }

    pub(super) fn new(request: &Parts, connection: ConnectionObject) -> Self {
        Self {
            connection,
            stream_id: request.extensions.get::<h2::StreamId>().copied(),
            request_id: OnceLock::new(),
            protocol_request_id: OnceLock::new(),
            principal: OnceLock::new(),
        }
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ServletRequestIdentity.name(), object)?;
    Ok(())
}

fn object(
    mut caller: Caller<'_, Host>,
    token: i64,
    selector: i32,
    candidate: Option<Rooted<EqRef>>,
) -> Result<Option<Rooted<EqRef>>> {
    let candidate = candidate
        .map(|value| value.to_owned_rooted(&mut caller))
        .transpose()?;
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(None);
    };
    let slot = match selector {
        abi::REQUEST_ID_SLOT => &exchange.identity.request_id,
        abi::PROTOCOL_REQUEST_ID_SLOT => &exchange.identity.protocol_request_id,
        abi::CONNECTION_SLOT => &*exchange.identity.connection.0,
        servlet_authentication::PRINCIPAL_SLOT if exchange.authentication.identity().is_some() => {
            &exchange.identity.principal
        }
        _ => return Ok(None),
    };
    let object = if let Some(candidate) = candidate {
        Some(slot.get_or_init(|| candidate))
    } else {
        slot.get()
    };
    let object = object.cloned();
    Ok(object.map(|value| value.to_rooted(&mut caller)))
}

pub(super) fn text(exchange: &Exchange, field: i32) -> Option<Vec<u16>> {
    let text = match field {
        abi::REQUEST_ID => exchange.token.to_string(),
        abi::PROTOCOL_REQUEST_ID => exchange
            .identity
            .stream_id
            .map_or_else(String::new, |id| id.as_u32().to_string()),
        abi::CONNECTION_ID => exchange.sockets.map_or_else(
            || format!("local-{}", exchange.token),
            |socket| socket.id().to_string(),
        ),
        abi::CONNECTION_PROTOCOL => match exchange.version {
            Version::HTTP_09 | Version::HTTP_10 | Version::HTTP_11 => "http/1.1",
            Version::HTTP_2 if exchange.is_secure() => "h2",
            Version::HTTP_2 => "h2c",
            _ => "unknown",
        }
        .into(),
        _ => return None,
    };
    Some(text.encode_utf16().collect())
}
