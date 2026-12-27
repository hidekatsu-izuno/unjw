//! Manual Servlet credentials and authentication attached to a live session.

use unjw::wasm::archive_runtime::{Import, MODULE, servlet_credentials as abi};
use wasmtime::{Caller, Linker, Result, Val};
use zeroize::Zeroizing;

use super::{
    super::{GuestArray, Host},
    basic::Identity,
};

pub(in crate::runtime_cli::binary_servlet) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ServletCredentials.name(), action)?;
    Ok(())
}

pub(super) fn begin(host: &mut Host, token: i64) -> i32 {
    let Some(exchange) = host
        .exchange
        .as_mut()
        .filter(|exchange| exchange.token == token)
    else {
        return 0;
    };
    exchange.authentication.activate();
    let Some(pending) = exchange.pending_security.take() else {
        return 0;
    };
    let mut admission = host.routing.security.admit(
        super::Incoming {
            path: &pending.path,
            mapped: &pending.mapped,
            method: &exchange.method,
            headers: &exchange.request_headers,
            target: exchange.transport_target.as_ref(),
            secure: exchange.is_secure(),
        },
        &host.realm,
        exchange.authentication.identity(),
    );
    let rotate = admission.fresh_identity
        && !exchange.is_committed()
        && host.sessions.has_live_session(&exchange.session);
    let denied = admission.status.is_some();
    exchange.authentication.replace(admission.identity.take());
    exchange.apply_admission(admission);
    if denied {
        exchange.async_allowed = false;
    } else if pending.missing_resource {
        exchange.send_missing_resource();
    }
    i32::from(denied) * abi::DENIED_FLAG | i32::from(rotate) * abi::ROTATE_FLAG
}

fn action(
    mut caller: Caller<'_, Host>,
    token: i64,
    operation: i32,
    name: Option<GuestArray>,
    password: Option<GuestArray>,
) -> Result<i32> {
    if operation == abi::CHECK {
        return Ok(abi::SUCCESS);
    }
    let supplied = if operation == abi::LOGIN {
        match (name, password) {
            (Some(name), Some(password)) => {
                let name = credential(&mut caller, &name)?;
                let password = credential(&mut caller, &password)?;
                name.zip(password)
            }
            _ => None,
        }
    } else {
        None
    };
    let host = caller.data_mut();
    let Some(exchange) = host
        .exchange
        .as_mut()
        .filter(|exchange| exchange.token == token)
    else {
        return Ok(abi::FAILED);
    };
    let basic = host.routing.security.basic.as_ref();
    let authenticated = exchange.authentication.identity().is_some();
    if host.routing.security.client_cert {
        match operation {
            abi::AUTHENTICATE if !authenticated => return Ok(abi::FAILED),
            abi::LOGIN if !authenticated => return Ok(abi::FAILED),
            abi::CACHE => return Ok(abi::SUCCESS),
            _ => {}
        }
    }
    let identity = match operation {
        abi::AUTHENTICATE if authenticated || basic.is_none() => return Ok(abi::SUCCESS),
        abi::AUTHENTICATE => {
            let identity =
                basic.and_then(|basic| basic.authenticate(&host.realm, &exchange.request_headers));
            let Some(identity) = identity else {
                exchange.authentication.challenge();
                return Ok(abi::CHALLENGE);
            };
            identity
        }
        abi::LOGIN if authenticated => return Ok(abi::ALREADY_AUTHENTICATED),
        abi::LOGIN => {
            let fields = supplied
                .as_ref()
                .and_then(|(name, password)| host.realm.verify_credentials(name, password));
            let Some(fields) = fields else {
                return Ok(abi::FAILED);
            };
            Identity::new(fields, basic)
        }
        abi::LOGOUT => {
            exchange.authentication.replace(None);
            exchange.identity.clear_principal();
            host.sessions.clear_authentication(&exchange.session);
            return Ok(abi::SUCCESS);
        }
        abi::CACHE => {
            if let Some(identity) = exchange.authentication.identity() {
                host.sessions
                    .cache_authentication(&exchange.session, identity.clone());
            }
            return Ok(abi::SUCCESS);
        }
        _ => return Ok(abi::FAILED),
    };
    exchange.authentication.replace(Some(identity));
    exchange.identity.clear_principal();
    Ok(
        if !exchange.is_committed() && host.sessions.has_live_session(&exchange.session) {
            abi::ROTATE
        } else {
            abi::SUCCESS
        },
    )
}

fn credential(
    caller: &mut Caller<'_, Host>,
    array: &GuestArray,
) -> Result<Option<Zeroizing<String>>> {
    let length = array.len(&mut *caller)?;
    if length > 32_768 {
        return Ok(None);
    }
    let mut units = Zeroizing::new(Vec::with_capacity(length as usize));
    for index in 0..length {
        let Val::I32(unit) = array.get(&mut *caller, index)? else {
            return Ok(None);
        };
        units.push(unit as u16);
    }
    Ok(String::from_utf16(&units).ok().map(Zeroizing::new))
}
