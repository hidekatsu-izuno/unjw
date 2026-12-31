//! CookieHandler and ProxySelector calls dispatched on the owning Wasmtime store.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
#[path = "cookies_legacy.rs"]
mod legacy;

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex, Weak},
};

use hyper::{
    Method,
    header::{self, HeaderMap, HeaderValue},
};
use unjw::wasm::archive_runtime::{self as abi, http_layout};
use tokio::sync::{Notify, oneshot};
use wasmtime::{
    AsContextMut, Caller, EqRef, Extern, OwnedRooted, Result, RootScope, Rooted, StoreContextMut,
    StructRef, ThrownException, TypedFunc, error::Context,
};
use wasmtime_wasi_http::Error;

use super::{
    GuestArray, HeaderText,
    authentication::Password,
    char_array, decoded_header_arrays, pair_arrays,
    proxy::{AuthenticationRules, Endpoint, decode_number},
    reference_field,
    request_headers::parse_legacy as header_value_pair,
};
use crate::runtime_cli::archive::{Runtime, object::Payload as _};

use crate::runtime_cli::http_tls::ResponseHead;

type Access<T> = fn(&mut T) -> &mut Runtime;
use crate::runtime_cli::archive::GuestRef as Reference;
type Callback = TypedFunc<(Reference, Reference, Reference, i32), Reference>;
type ProxyCallback = TypedFunc<(Reference, Reference), Reference>;
type ProxyCredentials = TypedFunc<(Reference, Reference, Reference, Reference, i32), Reference>;
use crate::runtime_cli::archive::Object;
type Selection = std::result::Result<Option<Endpoint>, ()>;

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Cookies {
    queue: Option<Arc<Queue>>,
    next: u64,
    legacy_retry_post: Option<bool>,
    requests: HashMap<u64, Request>,
}

struct Request {
    cookies: Option<CookieHandler>,
    proxy: Option<(OwnedRooted<EqRef>, ProxyCallback)>,
    authenticator: Option<Authenticator>,
    chars: OwnedRooted<wasmtime::ArrayRef>,
    failure: Option<OwnedRooted<StructRef>>,
}

#[derive(Clone)]
struct Authenticator {
    receiver: OwnedRooted<EqRef>,
    origin: Callback,
    proxy: Option<ProxyCredentials>,
}

struct CookieHandler {
    handler: OwnedRooted<EqRef>,
    fields: OwnedRooted<wasmtime::ArrayRef>,
    callback: Callback,
    legacy: Option<Legacy>,
}

#[derive(Clone)]
struct Legacy {
    string: OwnedRooted<StructRef>,
    list: OwnedRooted<StructRef>,
    release: i32,
    request_names: Arc<HashMap<header::HeaderName, String>>,
    io_error: Option<TypedFunc<Reference, i32>>,
}

pub(in crate::runtime_cli::archive) struct Queue {
    actions: Mutex<VecDeque<Action>>,
    ready: Arc<Notify>,
}

enum Action {
    Call {
        id: u64,
        address: String,
        headers: HeaderMap,
        response: Option<HeaderText>,
        head: Option<ResponseHead>,
        reply: oneshot::Sender<Result<HeaderMap, DispatchFailure>>,
    },
    Select {
        id: u64,
        address: String,
        reply: oneshot::Sender<Selection>,
    },
    Authenticate {
        id: u64,
        text: String,
        prompt: Option<String>,
        error: bool,
        proxy: Option<(String, u16)>,
        reply: oneshot::Sender<Option<Option<Password>>>,
    },
    Release(u64),
}

pub(super) enum DispatchFailure {
    Closed,
    Callback { response_io: bool },
}

pub(super) struct Source {
    id: u64,
    queue: Weak<Queue>,
    cookies: bool,
    legacy: bool,
    retry_post: bool,
    proxy: bool,
    authentication: Option<Authentication>,
    proxy_rules: AuthenticationRules,
}

struct Authentication {
    retry_limit: i32,
    release: i32,
    supports_proxy: bool,
}

impl Cookies {
    pub(in crate::runtime_cli::archive) fn queue(&self) -> Option<Arc<Queue>> {
        self.queue.clone()
    }
}

impl Queue {
    pub(in crate::runtime_cli::archive) fn pending(&self) -> bool {
        !self.actions.lock_unpoisoned().is_empty()
    }

    fn push(&self, action: Action) {
        self.actions.lock_unpoisoned().push_back(action);
        self.ready.notify_waiters();
    }
}

impl Source {
    pub(super) fn selects_proxy(&self) -> bool {
        self.proxy
    }

    pub(super) fn apply(&self, headers: &mut HeaderMap, from_handler: &HeaderMap) {
        if self.legacy {
            legacy::apply(headers, from_handler);
        } else {
            apply(headers, from_handler);
        }
    }

    pub(super) fn replays_legacy_response(&self, method: &Method) -> bool {
        self.legacy && (*method != Method::POST || self.retry_post)
    }

    pub(super) async fn dispatch(
        &self,
        address: &str,
        headers: &HeaderMap,
        response: Option<HeaderText>,
        head: Option<&ResponseHead>,
    ) -> std::result::Result<HeaderMap, DispatchFailure> {
        if !self.cookies {
            return Ok(HeaderMap::new());
        }
        let queue = self.queue.upgrade().ok_or(DispatchFailure::Closed)?;
        let (reply, wait) = oneshot::channel();
        queue.push(Action::Call {
            id: self.id,
            address: address.to_owned(),
            headers: headers.clone(),
            response,
            head: head.filter(|_| self.legacy).cloned(),
            reply,
        });
        drop(queue);
        wait.await.map_err(|_| DispatchFailure::Closed)?
    }

    pub(super) async fn proxy(
        &self,
        address: &str,
    ) -> std::result::Result<Option<Endpoint>, Error> {
        if !self.proxy {
            return Ok(None);
        }
        let queue = self.queue.upgrade().ok_or(Error::HttpProtocolError)?;
        let (reply, wait) = oneshot::channel();
        queue.push(Action::Select {
            id: self.id,
            address: address.to_owned(),
            reply,
        });
        drop(queue);
        wait.await
            .map_err(|_| Error::HttpProtocolError)?
            .map_err(|()| Error::HttpProtocolError)
    }

    pub(super) fn authenticates(&self) -> bool {
        self.authentication.is_some()
    }

    pub(super) fn proxy_authenticates(&self) -> bool {
        self.authentication
            .as_ref()
            .is_some_and(|settings| settings.supports_proxy)
    }

    pub(super) fn proxy_rules(&self) -> &AuthenticationRules {
        &self.proxy_rules
    }

    pub(super) fn authentication_retry_limit(&self) -> i32 {
        self.authentication
            .as_ref()
            .expect("HTTP authenticator")
            .retry_limit
    }

    pub(super) fn authentication_release(&self) -> i32 {
        self.authentication
            .as_ref()
            .expect("HTTP authenticator")
            .release
    }

    pub(super) async fn credentials(
        &self,
        address: &str,
        prompt: Option<String>,
    ) -> std::result::Result<Option<Password>, Error> {
        self.authenticate(address, prompt, false, None).await
    }

    pub(super) async fn proxy_credentials(
        &self,
        address: &str,
        prompt: Option<String>,
        proxy: &Endpoint,
    ) -> std::result::Result<Option<Password>, Error> {
        let (host, port) = proxy.address();
        self.authenticate(address, prompt, false, Some((host.to_owned(), port)))
            .await
    }

    pub(super) async fn authentication_failure<T>(
        &self,
        message: &str,
    ) -> std::result::Result<T, Error> {
        self.authenticate(message, None, true, None).await?;
        Err(Error::HttpProtocolError)
    }

    async fn authenticate(
        &self,
        text: &str,
        prompt: Option<String>,
        error: bool,
        proxy: Option<(String, u16)>,
    ) -> std::result::Result<Option<Password>, Error> {
        let queue = self.queue.upgrade().ok_or(Error::HttpProtocolError)?;
        let (reply, wait) = oneshot::channel();
        queue.push(Action::Authenticate {
            id: self.id,
            text: text.to_owned(),
            prompt,
            error,
            proxy,
            reply,
        });
        drop(queue);
        wait.await
            .map_err(|_| Error::HttpProtocolError)?
            .ok_or(Error::HttpProtocolError)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Some(queue) = self.queue.upgrade() {
            queue.push(Action::Release(self.id));
        }
    }
}

pub(super) fn register<T>(
    caller: &mut Caller<'_, T>,
    client: Object,
    chars: &GuestArray,
    fields: &GuestArray,
    runtime: Access<T>,
) -> Result<Option<Arc<Source>>> {
    let cookies = receiver(
        caller,
        &client,
        http_layout::CLIENT_COOKIE_HANDLER,
        abi::HTTP_COOKIE_CALLBACK,
    )?
    .map(|(handler, callback)| -> Result<CookieHandler> {
        Ok(CookieHandler {
            handler,
            fields: fields.to_owned_rooted(&mut *caller)?,
            callback: callback.typed(&*caller)?,
            legacy: None,
        })
    })
    .transpose()?;
    let proxy_field = http_layout::CLIENT_EFFECTIVE_PROXY;
    let proxy = receiver(caller, &client, proxy_field, abi::HTTP_PROXY_CALLBACK)?
        .map(|(selector, callback)| -> Result<_> { Ok((selector, callback.typed(&*caller)?)) })
        .transpose()?;
    let authenticator = receiver(
        caller,
        &client,
        http_layout::CLIENT_AUTHENTICATOR,
        abi::HTTP_AUTH_CALLBACK,
    )?
    .map(|(receiver, callback)| -> Result<_> {
        let proxy = caller
            .get_export(abi::HTTP_PROXY_AUTH_CALLBACK)
            .and_then(Extern::into_func)
            .map(|function| function.typed(&*caller))
            .transpose()?;
        Ok(Authenticator {
            receiver,
            origin: callback.typed(&*caller)?,
            proxy,
        })
    })
    .transpose()?;
    let has_cookies = cookies.is_some();
    let has_proxy = proxy.is_some();
    let has_authenticator = authenticator.is_some();
    let supports_proxy = authenticator
        .as_ref()
        .is_some_and(|authenticator| authenticator.proxy.is_some());
    if !has_cookies && !has_proxy && !has_authenticator {
        return Ok(None);
    }
    let request = Request {
        cookies,
        proxy,
        authenticator,
        chars: chars.to_owned_rooted(&mut *caller)?,
        failure: None,
    };
    let release = if has_authenticator {
        client
            .payload_field(&mut *caller, http_layout::CLIENT_AUTH_RELEASE as usize)?
            .unwrap_i32()
    } else {
        25
    };
    let runtime = runtime(caller.data_mut());
    let proxy_rules = AuthenticationRules::new(&runtime.properties);
    let authentication = has_authenticator.then(|| Authentication {
        retry_limit: runtime
            .properties
            .get("jdk.httpclient.auth.retrylimit")
            .and_then(|limit| decode_number(limit, release))
            .unwrap_or(3),
        release,
        supports_proxy,
    });
    Ok(Some(Arc::new(insert(
        runtime,
        request,
        has_cookies,
        has_proxy,
        authentication,
        proxy_rules,
    )?)))
}

pub(super) fn register_legacy<T>(
    caller: &mut Caller<'_, T>,
    handler: Rooted<EqRef>,
    witnesses: legacy::Witnesses<'_>,
    release: i32,
    request_names: Arc<HashMap<header::HeaderName, String>>,
    runtime: Access<T>,
) -> Result<Arc<Source>> {
    let callback = caller
        .get_export(abi::HTTP_URL_COOKIE_CALLBACK)
        .and_then(Extern::into_func)
        .context("missing URLConnection CookieHandler callback")?
        .typed(&*caller)?;
    let io_error = caller
        .get_export(abi::HTTP_URL_COOKIE_IO_ERROR)
        .and_then(Extern::into_func)
        .map(|classifier| classifier.typed(&*caller))
        .transpose()?;
    let request = Request {
        cookies: Some(CookieHandler {
            handler: handler.to_owned_rooted(&mut *caller)?,
            fields: witnesses.objects.to_owned_rooted(&mut *caller)?,
            callback,
            legacy: Some(Legacy {
                string: witnesses.string.to_owned_rooted(&mut *caller)?,
                list: witnesses.list.to_owned_rooted(&mut *caller)?,
                release,
                request_names,
                io_error,
            }),
        }),
        proxy: None,
        authenticator: None,
        chars: witnesses.chars.to_owned_rooted(&mut *caller)?,
        failure: None,
    };
    let runtime = runtime(caller.data_mut());
    let rules = AuthenticationRules::new(&runtime.properties);
    Ok(Arc::new(insert(
        runtime, request, true, false, None, rules,
    )?))
}

pub(super) use legacy::Witnesses as LegacyWitnesses;

fn insert(
    runtime: &mut Runtime,
    request: Request,
    has_cookies: bool,
    has_proxy: bool,
    authentication: Option<Authentication>,
    proxy_rules: AuthenticationRules,
) -> Result<Source> {
    let legacy = request
        .cookies
        .as_ref()
        .is_some_and(|handler| handler.legacy.is_some());
    let cookies = &mut runtime.cookies;
    let retry_post = legacy
        && *cookies.legacy_retry_post.get_or_insert_with(|| {
            runtime
                .properties
                .get("sun.net.http.retryPost")
                .is_none_or(|value| value.eq_ignore_ascii_case("true"))
        });
    let queue = cookies.queue.get_or_insert_with(|| {
        Arc::new(Queue {
            actions: Mutex::default(),
            ready: Arc::clone(&runtime.stages.ready),
        })
    });
    let id = cookies.next;
    cookies.next = id.checked_add(1).context("too many HTTP cookie requests")?;
    cookies.requests.insert(id, request);
    Ok(Source {
        id,
        queue: Arc::downgrade(queue),
        cookies: has_cookies,
        legacy,
        retry_post,
        proxy: has_proxy,
        authentication,
        proxy_rules,
    })
}

fn receiver<T>(
    caller: &mut Caller<'_, T>,
    client: &Object,
    field: u32,
    export: &str,
) -> Result<Option<(OwnedRooted<EqRef>, wasmtime::Func)>> {
    let Some(callback) = caller.get_export(export).and_then(Extern::into_func) else {
        return Ok(None);
    };
    let Some(receiver) = reference_field(&mut *caller, client, field)? else {
        return Ok(None);
    };
    let receiver = receiver
        .rooted_eqref(&mut *caller)?
        .context("invalid HTTP callback receiver")?;
    Ok(Some((receiver.to_owned_rooted(caller)?, callback)))
}

pub(super) fn release<T>(caller: &mut Caller<'_, T>, runtime: Access<T>, source: &Source) {
    runtime(caller.data_mut())
        .cookies
        .requests
        .remove(&source.id);
}

pub(super) fn failure<T>(
    caller: &mut Caller<'_, T>,
    runtime: Access<T>,
    source: &Source,
) -> Option<Object> {
    let failure = runtime(caller.data_mut())
        .cookies
        .requests
        .get_mut(&source.id)?
        .failure
        .take()?;
    Some(failure.to_rooted(caller))
}

pub(in crate::runtime_cli::archive) fn pump<T: 'static>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
) -> Result<bool> {
    let Some(queue) = runtime(store.data_mut()).cookies.queue() else {
        return Ok(false);
    };
    let count = queue.actions.lock_unpoisoned().len();
    for _ in 0..count {
        let action = queue.actions.lock_unpoisoned().pop_front();
        match action {
            Some(Action::Call {
                id,
                address,
                headers,
                response,
                head,
                reply,
            }) if !reply.is_closed() => {
                let mut scope = RootScope::new(&mut *store);
                let result = call(
                    &mut scope.as_context_mut(),
                    runtime,
                    id,
                    &address,
                    &headers,
                    response,
                    head.as_ref(),
                )?;
                let _ = reply.send(result);
            }
            Some(Action::Release(id)) => {
                runtime(store.data_mut()).cookies.requests.remove(&id);
            }
            Some(Action::Select { id, address, reply }) if !reply.is_closed() => {
                let mut scope = RootScope::new(&mut *store);
                let selected = select_proxy(&mut scope.as_context_mut(), runtime, id, &address)?;
                let _ = reply.send(selected);
            }
            Some(Action::Authenticate {
                id,
                text,
                prompt,
                error,
                proxy,
                reply,
            }) if !reply.is_closed() => {
                let mut scope = RootScope::new(&mut *store);
                let result = authenticate(
                    &mut scope.as_context_mut(),
                    runtime,
                    id,
                    &text,
                    prompt.as_deref(),
                    error,
                    proxy.as_ref().map(|(host, port)| (host.as_str(), *port)),
                )?;
                let _ = reply.send(result);
            }
            Some(Action::Call { .. } | Action::Select { .. } | Action::Authenticate { .. }) => {}
            None => break,
        }
    }
    Ok(count != 0)
}

fn call<T: 'static>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
    id: u64,
    address: &str,
    headers: &HeaderMap,
    response: Option<HeaderText>,
    head: Option<&ResponseHead>,
) -> Result<Result<HeaderMap, DispatchFailure>> {
    let request = runtime(store.data_mut())
        .cookies
        .requests
        .get(&id)
        .context("missing HTTP cookie request")?;
    let cookies = request
        .cookies
        .as_ref()
        .context("missing HTTP cookie handler")?;
    let handler = cookies.handler.clone();
    let chars = request.chars.clone();
    let fields = cookies.fields.clone();
    let callback = cookies.callback.clone();
    let legacy = cookies.legacy.clone();
    let classify_io = legacy.as_ref().and_then(|legacy| legacy.io_error.clone());
    let handler = handler.to_rooted(&mut *store);
    let chars = chars.to_rooted(&mut *store);
    let fields = fields.to_rooted(&mut *store);
    let address = char_array(store, &chars, address.encode_utf16())?;
    let fields = if let Some(legacy) = legacy {
        let string = legacy.string.to_rooted(&mut *store);
        let list = legacy.list.to_rooted(&mut *store);
        legacy::entries(
            store,
            legacy::Witnesses {
                chars: &chars,
                objects: &fields,
                string: &string,
                list: &list,
            },
            headers,
            response.is_some(),
            head,
            legacy.release,
            &legacy.request_names,
        )?
    } else {
        decoded_header_arrays(
            store,
            &fields,
            &chars,
            headers,
            response.unwrap_or_default(),
        )?
    };
    let result = callback.call(
        &mut *store,
        (
            Some(handler),
            Some(address.to_eqref()),
            Some(fields.to_eqref()),
            i32::from(response.is_some()),
        ),
    );
    match result {
        Ok(result) => {
            let mut headers = HeaderMap::new();
            if let Some(result) = result {
                let pairs = result
                    .rooted_array(&mut *store)?
                    .context("invalid HTTP cookie fields")?;
                for (name, value) in pair_arrays(&mut *store, &pairs)? {
                    // Only these two names are consumed by the HTTP and legacy cookie paths.
                    if let Some((name, value)) = header_value_pair(&mut *store, &name, &value)?
                        && matches!(name.as_str(), "cookie" | "cookie2")
                    {
                        headers.append(name, value);
                    }
                }
            }
            Ok(Ok(headers))
        }
        Err(error) if error.is::<ThrownException>() => {
            let failure = save_failure(store, runtime, id)?;
            let response_io = if response.is_some()
                && let Some(classify_io) = classify_io
            {
                classify_io.call(&mut *store, Some(failure.to_eqref()))? != 0
            } else {
                false
            };
            Ok(Err(DispatchFailure::Callback { response_io }))
        }
        Err(error) => Err(error),
    }
}

fn select_proxy<T: 'static>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
    id: u64,
    address: &str,
) -> Result<Selection> {
    let request = runtime(store.data_mut())
        .cookies
        .requests
        .get(&id)
        .context("missing HTTP proxy request")?;
    let (selector, callback) = request
        .proxy
        .clone()
        .context("missing HTTP proxy selector")?;
    let template = request.chars.clone();
    let chars = template.to_rooted(&mut *store);
    let chars = char_array(store, &chars, address.encode_utf16())?;
    let selector = selector.to_rooted(&mut *store);
    match callback.call(&mut *store, (Some(selector), Some(chars.to_eqref()))) {
        Ok(address) => Ok(Ok(address
            .map(|address| Endpoint::decode(store, address))
            .transpose()?)),
        Err(error) if error.is::<ThrownException>() => {
            save_failure(store, runtime, id)?;
            Ok(Err(()))
        }
        Err(error) => Err(error),
    }
}

fn authenticate<T: 'static>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
    id: u64,
    text: &str,
    prompt: Option<&str>,
    error: bool,
    proxy: Option<(&str, u16)>,
) -> Result<Option<Option<Password>>> {
    let request = runtime(store.data_mut())
        .cookies
        .requests
        .get(&id)
        .context("missing HTTP authentication request")?;
    let authenticator = request
        .authenticator
        .clone()
        .context("missing HTTP authenticator")?;
    let chars = request.chars.clone().to_rooted(&mut *store);
    let text = char_array(store, &chars, text.encode_utf16())?.to_eqref();
    let prompt = prompt
        .map(|value| char_array(store, &chars, value.encode_utf16()).map(|value| value.to_eqref()))
        .transpose()?;
    let receiver = authenticator.receiver.to_rooted(&mut *store);
    let result = if let Some((host, port)) = proxy {
        let host = char_array(store, &chars, host.encode_utf16())?.to_eqref();
        authenticator
            .proxy
            .context("missing HTTP proxy authenticator")?
            .call(
                &mut *store,
                (
                    Some(receiver),
                    Some(text),
                    prompt,
                    Some(host),
                    i32::from(port),
                ),
            )
    } else {
        authenticator.origin.call(
            &mut *store,
            (Some(receiver), Some(text), prompt, i32::from(error)),
        )
    };
    match result {
        Ok(value) => Ok(Some(
            value
                .map(|value| Password::decode(store, value))
                .transpose()?,
        )),
        Err(error) if error.is::<ThrownException>() => {
            save_failure(store, runtime, id)?;
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn save_failure<T>(
    store: &mut StoreContextMut<'_, T>,
    runtime: Access<T>,
    id: u64,
) -> Result<Rooted<StructRef>> {
    let thrown = store
        .take_pending_exception()
        .context("missing HTTP callback exception")?;
    let failure = thrown
        .field(&mut *store, 0)?
        .anyref()
        .flatten()
        .context("missing HTTP callback throwable")?
        .rooted_struct(&mut *store)?
        .context("invalid HTTP callback throwable")?;
    let saved = failure.to_owned_rooted(&mut *store)?;
    if let Some(request) = runtime(store.data_mut()).cookies.requests.get_mut(&id) {
        request.failure = Some(saved);
    }
    Ok(failure)
}

pub(super) fn apply(headers: &mut HeaderMap, cookies: &HeaderMap) {
    // Send one Cookie field with the handler's values before the user's values.
    let mut values = cookies
        .get_all(header::COOKIE)
        .iter()
        .chain(headers.get_all(header::COOKIE).iter());
    if let Some(first) = values.next() {
        let mut joined = first.as_bytes().to_vec();
        for value in values {
            joined.extend_from_slice(b"; ");
            joined.extend_from_slice(value.as_bytes());
        }
        if let Ok(value) = HeaderValue::from_bytes(&joined) {
            headers.insert(header::COOKIE, value);
        }
    }

    if !headers.contains_key("cookie2") {
        for value in cookies.get_all("cookie2") {
            headers.append("cookie2", value.clone());
        }
    }
}
