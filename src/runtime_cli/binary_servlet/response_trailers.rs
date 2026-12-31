//! Run the registered Java supplier when the response content is complete.

use hyper::{
    Version,
    header::{HeaderMap, HeaderName, HeaderValue},
};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{
    AsContextMut, Caller, EqRef, Func, Linker, OwnedRooted, Result, RootScope, Rooted, TypedFunc,
};

use super::{Exchange, GuestArray, Host, active, parameters::guest_units};

type SupplierCallback = TypedFunc<(i64, Option<Rooted<EqRef>>), ()>;

#[derive(Clone)]
struct Supplier {
    object: OwnedRooted<EqRef>,
    callback: SupplierCallback,
}

#[derive(Default)]
pub(super) struct State {
    supplier: Option<Supplier>,
    collected: bool,
    pub(super) collecting: bool,
    pub(super) fields: HeaderMap,
}

impl Exchange {
    pub(super) fn has_response_trailers(&self) -> bool {
        self.sends_body() && self.response_trailers.supplier.is_some()
    }

    pub(super) fn chunked_trailers(&self) -> bool {
        self.version == Version::HTTP_11 && self.has_response_trailers()
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ServletGetResponseTrailers.name(), get)?;
    linker.func_wrap(MODULE, Import::ServletSetResponseTrailers.name(), set)?;
    linker.func_wrap(MODULE, Import::ServletResponseTrailerEntry.name(), entry)?;
    Ok(())
}

fn get(mut caller: Caller<'_, Host>, token: i64) -> Option<Rooted<EqRef>> {
    let object = active(&mut caller, token)?
        .response_trailers
        .supplier
        .as_ref()?
        .object
        .clone();
    Some(object.to_rooted(&mut caller))
}

fn set(
    mut caller: Caller<'_, Host>,
    token: i64,
    supplier: Option<Rooted<EqRef>>,
    callback: Option<Func>,
) -> Result<i32> {
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(0);
    };
    if exchange.including() {
        return Ok(1);
    }
    if exchange.is_committed()
        || !matches!(
            exchange.version,
            Version::HTTP_11 | Version::HTTP_2 | Version::HTTP_3
        )
    {
        return Ok(0);
    }
    let supplier = supplier
        .map(|object| -> Result<_> {
            let callback =
                callback.ok_or_else(|| wasmtime::Error::msg("missing Servlet trailer callback"))?;
            Ok(Supplier {
                object: object.to_owned_rooted(&mut caller)?,
                callback: callback.typed(&caller)?,
            })
        })
        .transpose()?;
    active(&mut caller, token)
        .expect("active response")
        .response_trailers
        .supplier = supplier;
    Ok(1)
}

pub(super) fn collect(mut store: impl AsContextMut<Data = Host>, token: i64) -> Result<()> {
    let supplier = {
        let mut context = store.as_context_mut();
        let Some(exchange) = context
            .data_mut()
            .exchange
            .as_mut()
            .filter(|exchange| exchange.token == token)
        else {
            return Ok(());
        };
        if !exchange.sends_body()
            || exchange.defers_upgrade_response()
            || exchange.pending_error.is_some()
            || exchange.response_trailers.collected
        {
            return Ok(());
        }
        let Some(supplier) = exchange.response_trailers.supplier.clone() else {
            return Ok(());
        };
        exchange.committed = true;
        exchange.closed = true;
        exchange.response_trailers.collected = true;
        exchange.response_trailers.collecting = true;
        supplier
    };
    let mut scope = RootScope::new(&mut store);
    let supplier_ref = supplier.object.to_rooted(&mut scope);
    let called = supplier
        .callback
        .call(&mut scope, (token, Some(supplier_ref)));
    let mut context = scope.as_context_mut();
    let exchange = context
        .data_mut()
        .exchange
        .as_mut()
        .expect("active response");
    exchange.response_trailers.collecting = false;
    if called.is_err() {
        exchange.response_trailers.fields.clear();
    }
    called
}

fn entry(
    mut caller: Caller<'_, Host>,
    token: i64,
    name: Option<GuestArray>,
    value: Option<GuestArray>,
) -> Result<()> {
    let Some(name) = guest_units(&mut caller, name)? else {
        return Ok(());
    };
    let Some(value) = guest_units(&mut caller, value)? else {
        return Ok(());
    };
    let Ok(name) = String::from_utf16(&name) else {
        return Ok(());
    };
    let Ok(name) = HeaderName::from_bytes(name.as_bytes()) else {
        return Ok(());
    };
    if disallowed(name.as_str()) {
        return Ok(());
    }
    let value: Vec<_> = value
        .into_iter()
        .map(|unit| match unit {
            9 | 32..=126 | 128..=255 => unit as u8,
            _ => b' ',
        })
        .collect();
    if let Ok(value) = HeaderValue::from_bytes(&value)
        && let Some(exchange) = active(&mut caller, token)
        && exchange.response_trailers.collecting
    {
        // As with an invalid trailer name, omit a field the transport cannot represent.
        let _ = exchange.response_trailers.fields.try_append(name, value);
    }
    Ok(())
}

fn disallowed(name: &str) -> bool {
    // Framing, connection control, routing, authentication, caching and payload metadata.
    matches!(
        name,
        "age"
            | "authorization"
            | "cache-control"
            | "connection"
            | "content-encoding"
            | "content-length"
            | "content-range"
            | "content-type"
            | "date"
            | "expires"
            | "host"
            | "location"
            | "max-forwards"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "retry-after"
            | "set-cookie"
            | "te"
            | "trailer"
            | "transfer-encoding"
            | "upgrade"
            | "vary"
            | "warning"
            | "www-authenticate"
    )
}
