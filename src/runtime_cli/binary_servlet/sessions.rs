//! HTTP tracking for the guest's rooted Servlet session objects.

mod conversation;

use crate::runtime_cli::archive::object::Payload as _;

use std::{
    collections::{BTreeSet, HashMap},
    fmt::Write,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use hyper::header::{HeaderMap, HeaderName, HeaderValue};
use unjw::wasm::archive_runtime::{
    self as abi, Import, SessionSettings,
    servlet_context_settings::{DEFAULT_TRACKING, TRACK_COOKIE, TRACK_URL},
};
use crate::runtime_cli::entropy::rand_bytes;
use wasmtime::{
    AsContextMut, Caller, EqRef, Extern, Linker, OwnedRooted, RootScope, Rooted, StructRef,
    TypedFunc, Val,
};

use super::{
    Host, active,
    archive::http::{GuestArray, char_array, string},
    cookies,
    session_urls::UrlTracking,
};

pub(super) struct Sessions {
    by_id: HashMap<String, i64>,
    entries: HashMap<i64, Session>,
    active_count: Arc<AtomicUsize>,
    timeouts: BTreeSet<(Instant, i64)>,
    next_handle: i64,
    timeout: i32,
    tracking_modes: i32,
    cookie: Cookie,
    urls: UrlTracking,
}

struct Session {
    conversations: conversation::Conversations,
    beans: super::request_beans::State,
    id: String,
    object: OwnedRooted<StructRef>,
    created: i64,
    last_accessed: i64,
    access_started: i64,
    active_accesses: usize,
    last_seen: Instant,
    interval: i32,
    expires: Option<Instant>,
    new: bool,
    invalidating: bool,
    restoring: bool,
    authentication: Option<super::security::basic::Identity>,
}

impl Session {
    fn due(&self) -> bool {
        self.expires
            .is_some_and(|deadline| deadline <= Instant::now())
    }
}

struct Cookie {
    context_path: String,
    name: String,
    attributes: Vec<(String, String)>,
}

pub(super) struct RequestSession {
    conversation: Option<conversation::Current>,
    conversation_closed: bool,
    store_failed: bool,
    store_written: bool,
    expired_conversations: super::request_beans::State,
    requested: Option<RequestedId>,
    handle: Option<i64>,
    accessed: i64,
}

struct RequestedId {
    value: String,
    from_cookie: bool,
}

impl Sessions {
    pub(super) fn has_live_session(&self, request: &RequestSession) -> bool {
        self.session(request).is_some()
    }

    pub(super) fn authentication(
        &self,
        request: &RequestSession,
    ) -> Option<&super::security::basic::Identity> {
        self.session(request)?.authentication.as_ref()
    }

    pub(super) fn cache_authentication(
        &mut self,
        request: &RequestSession,
        identity: super::security::basic::Identity,
    ) {
        if let Some(session) = request
            .handle
            .and_then(|handle| self.entries.get_mut(&handle))
            && !session.invalidating
        {
            session.authentication = Some(identity);
        }
    }

    pub(super) fn clear_authentication(&mut self, request: &RequestSession) {
        if let Some(session) = request
            .handle
            .and_then(|handle| self.entries.get_mut(&handle))
        {
            session.authentication = None;
        }
    }

    fn session(&self, request: &RequestSession) -> Option<&Session> {
        let session = self.entries.get(&request.handle?)?;
        (!session.invalidating).then_some(session)
    }

    pub(super) fn new(settings: &SessionSettings, context_path: &str) -> Result<Self> {
        let url_name = settings.url_parameter.as_deref().unwrap_or_else(|| {
            if settings.cookie_name_explicit {
                &settings.cookie_name
            } else {
                "jsessionid"
            }
        });
        Ok(Self {
            by_id: HashMap::new(),
            entries: HashMap::new(),
            active_count: Arc::new(AtomicUsize::new(0)),
            timeouts: BTreeSet::new(),
            next_handle: 0,
            timeout: settings.timeout_seconds,
            tracking_modes: (i32::from(settings.cookies) * TRACK_COOKIE)
                | (i32::from(settings.url_parameter.is_some()) * TRACK_URL),
            cookie: Cookie::new(settings, context_path)?,
            urls: UrlTracking::new(url_name)?,
        })
    }

    // Apply container overrides after ServletContext initializers have had
    // their last opportunity to change the application's cookie settings.
    pub(super) fn apply_context(&mut self, context: abi::TomcatContext) -> Result<()> {
        if context == abi::TomcatContext::default() {
            return Ok(());
        }
        if context.cookies == Some(false) {
            self.tracking_modes &= !TRACK_COOKIE;
        }
        let cookie = &mut self.cookie;
        if let Some(name) = context.session_cookie_name {
            HeaderName::try_from(name.as_str()).context("invalid Context sessionCookieName")?;
            self.urls = UrlTracking::new(&name)?;
            cookie.name = name;
        }
        if let Some(domain) = context.session_cookie_domain {
            cookie.update_attribute("Domain".into(), Some(domain));
        }
        if let Some(path) = context.session_cookie_path {
            cookie.update_attribute("Path".into(), Some(path));
        }
        if context.session_cookie_path_uses_trailing_slash == Some(true) {
            let mut path = cookie
                .attributes
                .iter()
                .find(|(k, v)| k.eq_ignore_ascii_case("Path") && !v.is_empty())
                .map(|(_, v)| v.clone())
                .unwrap_or_else(|| cookie.context_path.clone());
            if !path.ends_with('/') {
                path.push('/');
            }
            cookie.update_attribute("Path".into(), Some(path));
        }
        if let Some(force) = context.use_http_only {
            let requested = cookie
                .attributes
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("HttpOnly") && v.eq_ignore_ascii_case("true"));
            cookie.update_attribute("HttpOnly".into(), Some((force || requested).to_string()));
        }
        cookie
            .header("validation", false)
            .map_err(|error| anyhow::anyhow!("{error}"))?;
        Ok(())
    }

    pub(super) fn set_default_timeout(&mut self, minutes: i32) {
        self.timeout = minutes.wrapping_mul(60);
    }

    pub(super) fn set_tracking_modes(&mut self, modes: i32) -> bool {
        if modes & !DEFAULT_TRACKING != 0 {
            return false;
        }
        self.tracking_modes = modes;
        true
    }

    fn cookie(&self) -> Option<&Cookie> {
        (self.tracking_modes & TRACK_COOKIE != 0).then_some(&self.cookie)
    }

    pub(super) fn cookie_name(&self) -> Option<&str> {
        self.cookie().map(|cookie| cookie.name.as_str())
    }

    pub(super) fn url_tracking_clone(&self) -> Option<UrlTracking> {
        self.url_tracking().cloned()
    }

    pub(super) fn active_count(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.active_count)
    }

    pub(super) fn has_due_expiration(&self) -> bool {
        self.timeouts
            .first()
            .is_some_and(|&(deadline, _)| deadline <= Instant::now())
    }

    fn url_tracking(&self) -> Option<&UrlTracking> {
        (self.tracking_modes & TRACK_URL != 0).then_some(&self.urls)
    }

    pub(super) fn append_redirect_id(&self, headers: &HeaderMap, raw: &str, location: &mut String) {
        if let Some(tracking) = self.url_tracking()
            && self.requested_cookie(headers).is_none()
        {
            tracking.append_requested_id(raw, location);
        }
    }

    pub(super) fn requested_cookie(&self, headers: &HeaderMap) -> Option<String> {
        let cookie = self.cookie()?;
        // Cookies for different paths can share a name. Like Tomcat, keep
        // the first live session, or expose the last ID if all are stale.
        let mut requested = None;
        for (name, value) in cookies::request_pairs(headers) {
            if name == cookie.name {
                let id: String = value.iter().copied().map(char::from).collect();
                let valid = self.by_id.contains_key(&id);
                requested = Some(id);
                if valid {
                    break;
                }
            }
        }
        requested
    }

    fn expiration_candidates(&self, all: bool) -> Vec<i64> {
        if all {
            let mut handles: Vec<_> = self.entries.keys().copied().collect();
            handles.sort_unstable();
            handles
        } else {
            self.timeouts
                .range(..=(Instant::now(), i64::MAX))
                .map(|&(_, handle)| handle)
                .collect()
        }
    }

    pub(super) fn begin(&mut self, headers: &HeaderMap, path: &str) -> RequestSession {
        let requested = self
            .requested_cookie(headers)
            .map(|value| RequestedId {
                value,
                from_cookie: true,
            })
            .or_else(|| {
                Some(RequestedId {
                    value: self.url_tracking()?.requested_id(path)?,
                    from_cookie: false,
                })
            });
        let handle = requested
            .as_ref()
            .and_then(|id| self.by_id.get(&id.value).copied());
        let accessed = epoch_millis();
        if let Some(handle) = handle {
            self.begin_access(handle, accessed);
        }
        let expired_conversations = handle
            .and_then(|h| self.entries.get_mut(&h))
            .map(|s| s.conversations.expire())
            .unwrap_or_default();
        RequestSession {
            conversation: None,
            conversation_closed: false,
            store_failed: false,
            store_written: false,
            expired_conversations,
            requested,
            handle,
            accessed,
        }
    }

    pub(super) fn finish(&mut self, request: &RequestSession) {
        if let Some(handle) = request.handle
            && let Some(session) = self.entries.get_mut(&handle)
        {
            session.new = false;
            self.finish_access(handle);
        }
    }

    fn begin_access(&mut self, handle: i64, now: i64) {
        let session = self.entries.get_mut(&handle).expect("registered session");
        session.active_accesses += 1;
        session.access_started = now;
        self.schedule(handle);
    }

    fn finish_access(&mut self, handle: i64) {
        let Some(session) = self.entries.get_mut(&handle) else {
            return;
        };
        session.active_accesses -= 1;
        if session.active_accesses == 0 {
            session.last_accessed = session.access_started;
            session.last_seen = Instant::now();
            self.schedule(handle);
        }
    }

    fn schedule(&mut self, handle: i64) {
        let session = self.entries.get_mut(&handle).expect("registered session");
        if let Some(deadline) = session.expires.take() {
            self.timeouts.remove(&(deadline, handle));
        }
        if !session.invalidating && session.active_accesses == 0 && session.interval > 0 {
            session.expires = session
                .last_seen
                .checked_add(Duration::from_secs(session.interval as u64));
            if let Some(deadline) = session.expires {
                self.timeouts.insert((deadline, handle));
            }
        }
    }

    fn remove(&mut self, handle: i64) -> Option<OwnedRooted<StructRef>> {
        let session = self.entries.remove(&handle)?;
        self.active_count
            .store(self.entries.len(), Ordering::Relaxed);
        if let Some(deadline) = session.expires {
            self.timeouts.remove(&(deadline, handle));
        }
        self.by_id.remove(&session.id);
        Some(session.object)
    }

    fn make_id(&self) -> wasmtime::Result<String> {
        loop {
            let mut bytes = [0_u8; 16];
            rand_bytes(&mut bytes).map_err(|error| {
                wasmtime::Error::new(error).context("generating a Servlet session ID")
            })?;
            let mut id = String::with_capacity(2 * bytes.len());
            for byte in bytes {
                write!(id, "{byte:02x}").expect("writing to a string");
            }
            if !self.by_id.contains_key(&id) {
                return Ok(id);
            }
        }
    }

    fn header(&self, id: &str, secure: bool) -> wasmtime::Result<Option<HeaderValue>> {
        self.cookie()
            .map(|cookie| cookie.header(id, secure))
            .transpose()
    }
}

impl Cookie {
    fn new(settings: &SessionSettings, context_path: &str) -> Result<Self> {
        let cookie = Self {
            context_path: abi::web::context_path(context_path),
            name: settings.cookie_name.clone(),
            attributes: settings.cookie_attributes.clone(),
        };
        if settings.cookies {
            HeaderName::try_from(settings.cookie_name.as_str())
                .context("invalid Servlet session cookie name")?;
            cookie
                .header("validation", false)
                .map_err(|error| anyhow::anyhow!("{error}"))?;
        }
        Ok(cookie)
    }

    fn update_attribute(&mut self, name: String, value: Option<String>) {
        let position = self
            .attributes
            .iter()
            .position(|(key, _)| key.eq_ignore_ascii_case(&name));
        match (position, value) {
            (Some(index), Some(value)) => self.attributes[index].1 = value,
            (Some(index), None) => {
                self.attributes.remove(index);
            }
            (None, Some(value)) => self.attributes.push((name, value)),
            (None, None) => {}
        }
    }

    fn header(&self, id: &str, secure: bool) -> wasmtime::Result<HeaderValue> {
        let mut attributes = Vec::with_capacity(self.attributes.len() + 3);
        let mut path = if self.context_path.is_empty() {
            "/"
        } else {
            &self.context_path
        };
        let mut explicit_secure = false;
        let mut http_only = true;
        for (name, value) in &self.attributes {
            match name.to_ascii_lowercase().as_str() {
                "path" if !value.is_empty() => path = value,
                "path" | "comment" | "version" => {}
                "secure" if value.eq_ignore_ascii_case("true") => {
                    if !explicit_secure {
                        attributes.push(("Secure".into(), String::new()));
                        explicit_secure = true;
                    }
                }
                "secure" => {}
                "httponly" => http_only = value.eq_ignore_ascii_case("true"),
                "domain" => attributes.push(("Domain".into(), value.to_ascii_lowercase())),
                _ => attributes.push((name.clone(), value.clone())),
            }
        }
        attributes.push(("Path".into(), path.into()));
        if secure && !explicit_secure {
            attributes.push(("Secure".into(), String::new()));
        }
        if http_only {
            attributes.push(("HttpOnly".into(), String::new()));
        }
        cookies::serialize(&self.name, id, &attributes)
            .ok_or_else(|| wasmtime::Error::msg("invalid Servlet session cookie configuration"))
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(abi::MODULE, Import::ServletGetSession.name(), get)?;
    linker.func_wrap(abi::MODULE, Import::ServletNewSession.name(), create)?;
    linker.func_wrap(abi::MODULE, Import::ServletRestoreSession.name(), restore)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCurrentToken.name(),
        |caller: Caller<'_, Host>| {
            caller
                .data()
                .exchange
                .as_ref()
                .map_or(0, |exchange| exchange.token)
        },
    )?;
    conversation::link(linker)?;
    linker.func_wrap(abi::MODULE, Import::ServletSessionBean.name(), session_bean)?;
    linker.func_wrap(abi::MODULE, Import::ServletSessionText.name(), text)?;
    linker.func_wrap(abi::MODULE, Import::ServletSessionState.name(), state)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletSessionCookieConfigure.name(),
        configure_cookie,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletAccessSession.name(),
        access_session,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletEncodeSessionUrl.name(),
        encode_url,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCloseSessions.name(),
        |mut caller: Caller<'_, Host>| -> wasmtime::Result<()> {
            let callback = expire_callback(&mut caller)?;
            if let Err(error) = expire(&mut caller, callback.as_ref(), true) {
                eprintln!("error closing binary Servlet sessions: {error:#}");
            }
            Ok(())
        },
    )?;
    Ok(())
}

fn configure_cookie(
    mut caller: Caller<'_, Host>,
    set_name: i32,
    key: Option<GuestArray>,
    value: Option<GuestArray>,
) -> wasmtime::Result<()> {
    if !caller.data().starting {
        return Err(wasmtime::Error::msg(
            "Servlet session cookie configuration is closed",
        ));
    }
    let key = key.map(|key| string(&mut caller, &key)).transpose()?;
    let value = value.map(|value| string(&mut caller, &value)).transpose()?;
    let sessions = &mut caller.data_mut().sessions;
    if set_name != 0 {
        let configured = key.filter(|name| !name.is_empty());
        sessions.urls = UrlTracking::new(configured.as_deref().unwrap_or("jsessionid"))
            .map_err(|error| wasmtime::Error::msg(error.to_string()))?;
        sessions.cookie.name = configured.unwrap_or_else(|| "JSESSIONID".into());
    } else {
        let key = key
            .ok_or_else(|| wasmtime::Error::msg("missing Servlet session cookie attribute name"))?;
        sessions.cookie.update_attribute(key, value);
    }
    Ok(())
}

fn access_session(
    mut caller: Caller<'_, Host>,
    handle: i64,
    id: GuestArray,
    consumer: Option<Rooted<EqRef>>,
) -> wasmtime::Result<i32> {
    let Some(session) = caller
        .data()
        .sessions
        .entries
        .get(&handle)
        .filter(|session| !session.invalidating)
    else {
        return Ok(0);
    };
    let due = session.due();
    let object = session.object.clone().to_rooted(&mut caller);
    let Val::AnyRef(Some(current_id)) =
        object.payload_field(&mut caller, abi::SESSION_ID_FIELD as usize)?
    else {
        wasmtime::bail!("missing ID of a live Servlet session");
    };
    // ID rotation installs a fresh char array. The accessor holds this identity
    // and its original handle, so reused ID text cannot revive a stale accessor.
    if !crate::runtime_cli::archive::object::ref_eq(
        &caller,
        &current_id,
        &id.to_anyref().into(),
    )? {
        return Ok(0);
    }
    if due {
        let callback = expire_callback(&mut caller)?;
        expire_one(&mut caller, callback.as_ref(), handle)?;
        return Ok(0);
    }
    let callback = caller
        .get_export(abi::SERVLET_CONSUME_SESSION)
        .and_then(Extern::into_func)
        .ok_or_else(|| wasmtime::Error::msg("missing Servlet session consumer callback"))?
        .typed::<(Option<Rooted<EqRef>>, Option<Rooted<EqRef>>), ()>(&caller)?;
    caller
        .data_mut()
        .sessions
        .begin_access(handle, epoch_millis());
    let result = callback.call(&mut caller, (consumer, Some(object.to_eqref())));
    caller.data_mut().sessions.finish_access(handle);
    // Preserve the pending Wasm exception so the calling Java code can catch it.
    result.map(|()| 1)
}

fn expire_callback(caller: &mut Caller<'_, Host>) -> wasmtime::Result<Option<Expire>> {
    caller
        .get_export(abi::SERVLET_EXPIRE_SESSION)
        .and_then(Extern::into_func)
        .map(|function| function.typed(&*caller))
        .transpose()
}

fn encode_url(
    mut caller: Caller<'_, Host>,
    token: i64,
    input: GuestArray,
) -> wasmtime::Result<Option<GuestArray>> {
    let host = caller.data();
    if host.sessions.url_tracking().is_none() {
        return Ok(None);
    }
    let Some(exchange) = host
        .exchange
        .as_ref()
        .filter(|exchange| exchange.token == token)
    else {
        return Ok(None);
    };
    if exchange
        .session
        .requested
        .as_ref()
        .is_some_and(|id| id.from_cookie)
    {
        return Ok(None);
    }
    let Some(session) = exchange
        .session
        .handle
        .and_then(|handle| host.sessions.entries.get(&handle))
    else {
        return Ok(None);
    };
    let id = session.id.clone();
    let reference = string(&mut caller, &input)?;
    let host = caller.data();
    let urls = &host.sessions.urls;
    let exchange = host.exchange.as_ref().expect("active request");
    urls.encode(
        &reference,
        &host.routing.context_path,
        &exchange.view.uri,
        exchange.view.query.as_deref(),
        exchange.authority(),
        super::request_origin::scheme(exchange),
        &id,
    )
    .map(|url| char_array(&mut caller, &input, url.encode_utf16()))
    .transpose()
}

fn get(mut caller: Caller<'_, Host>, token: i64) -> Option<Rooted<StructRef>> {
    let handle = active(&mut caller, token)?.session.handle?;
    let session = caller.data().sessions.entries.get(&handle)?.object.clone();
    Some(session.to_rooted(&mut caller))
}

struct Restored {
    created: i64,
    accessed: i64,
    interval: i32,
}

fn restore(
    caller: Caller<'_, Host>, token: i64, object: Rooted<StructRef>, template: GuestArray,
    created: i64, accessed: i64, interval: i32,
) -> wasmtime::Result<i32> {
    register(caller, token, object, template, Some(Restored { created, accessed, interval }))
}

fn create(
    caller: Caller<'_, Host>,
    token: i64,
    object: Rooted<StructRef>,
    template: GuestArray,
) -> wasmtime::Result<i32> {
    register(caller, token, object, template, None)
}

fn register(
    mut caller: Caller<'_, Host>,
    token: i64,
    object: Rooted<StructRef>,
    template: GuestArray,
    restored: Option<Restored>,
) -> wasmtime::Result<i32> {
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(0);
    };
    if exchange.session.store_failed { return Ok(0); }
    let (committed, now) = (exchange.is_committed(), exchange.session.accessed);
    let secure = exchange.is_secure();
    if restored.is_some() && exchange.session.handle.is_some() { return Ok(0); }
    let previous_id = if let Some(row) = &restored {
        let Some(requested) = exchange.session.requested.as_ref() else { return Ok(0) };
        if requested.value.len() != 32 || !requested.value.bytes().all(|c| c.is_ascii_hexdigit())
            || row.created < 0 || row.accessed < row.created || row.accessed > epoch_millis() {
            return Ok(0);
        }
        Some(requested.value.clone())
    } else { None };
    let sessions = &caller.data().sessions;
    if committed && sessions.cookie().is_some() {
        return Ok(0);
    }
    let handle = sessions
        .next_handle
        .checked_add(1)
        .ok_or_else(|| wasmtime::Error::msg("too many Servlet sessions"))?;
    let (id, cookie) = if let Some(id) = previous_id {
        if sessions.by_id.contains_key(&id) { return Ok(0); }
        (id, None)
    } else {
        let id = sessions.make_id()?;
        let cookie = sessions.header(&id, secure)?;
        (id, cookie)
    };
    let chars = char_array(&mut caller, &template, id.encode_utf16())?;
    object.set_payload_field(
        &mut caller,
        abi::SESSION_HANDLE_FIELD as usize,
        Val::I64(handle),
    )?;
    object.set_payload_field(
        &mut caller,
        abi::SESSION_ID_FIELD as usize,
        Val::AnyRef(Some(chars.into())),
    )?;
    let object = object.to_owned_rooted(&mut caller)?;
    let host = caller.data_mut();
    let sessions = &mut host.sessions;
    sessions.next_handle = handle;
    sessions.by_id.insert(id.clone(), handle);
    sessions.entries.insert(
        handle,
        Session {
            id,
            object,
            created: restored.as_ref().map_or(now, |row| row.created),
            last_accessed: restored.as_ref().map_or(now, |row| row.accessed),
            access_started: now,
            active_accesses: 1,
            last_seen: Instant::now(),
            interval: restored.as_ref().map_or(sessions.timeout, |row| row.interval),
            expires: None,
            new: restored.is_none(),
            invalidating: false,
            restoring: restored.is_some(),
            authentication: None,
            conversations: Default::default(),
            beans: Vec::new(),
        },
    );
    sessions
        .active_count
        .store(sessions.entries.len(), Ordering::Relaxed);
    let exchange = host.exchange.as_mut().expect("active request");
    exchange.session.handle = Some(handle);
    if let Some(cookie) = cookie {
        exchange.headers.set_session_cookie(cookie);
    }
    Ok(1)
}

fn text(
    mut caller: Caller<'_, Host>,
    token: i64,
    operation: i32,
    template: GuestArray,
) -> wasmtime::Result<Option<GuestArray>> {
    if operation == abi::SESSION_REQUESTED_ID {
        let value = active(&mut caller, token)
            .and_then(|exchange| exchange.session.requested.as_ref())
            .map(|id| id.value.clone());
        return value
            .map(|id| char_array(&mut caller, &template, id.encode_utf16()))
            .transpose();
    }
    if operation != abi::SESSION_ROTATE_ID {
        wasmtime::bail!("unknown Servlet session text operation");
    }
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(None);
    };
    let (handle, committed) = (exchange.session.handle, exchange.is_committed());
    let secure = exchange.is_secure();
    let sessions = &caller.data().sessions;
    let Some((handle, object)) = handle.and_then(|handle| {
        sessions
            .entries
            .get(&handle)
            .map(|session| (handle, session.object.clone()))
    }) else {
        return Ok(None);
    };
    let id = sessions.make_id()?;
    let cookie = if committed {
        None
    } else {
        sessions.header(&id, secure)?
    };
    let chars = char_array(&mut caller, &template, id.encode_utf16())?;
    object.set_payload_field(
        &mut caller,
        abi::SESSION_ID_FIELD as usize,
        Val::AnyRef(Some(chars.into())),
    )?;
    let host = caller.data_mut();
    let session = host
        .sessions
        .entries
        .get_mut(&handle)
        .expect("live Servlet session");
    host.sessions.by_id.remove(&session.id);
    host.sessions.by_id.insert(id.clone(), handle);
    let previous = std::mem::replace(&mut session.id, id);
    let exchange = host.exchange.as_mut().expect("active request");
    if let Some(requested) = exchange.session.requested.as_mut()
        && requested.value == previous
    {
        requested.value.clone_from(&session.id);
    }
    if let Some(cookie) = cookie {
        exchange.headers.set_session_cookie(cookie);
    }
    Ok(Some(chars))
}

fn session_bean(
    mut caller: Caller<'_, Host>,
    handle: i64,
    slot: i32,
    instance: Option<Rooted<EqRef>>,
) -> wasmtime::Result<Option<Rooted<EqRef>>> {
    let value = instance
        .map(|v| v.to_owned_rooted(&mut caller))
        .transpose()?;
    let Some(session) = caller.data_mut().sessions.entries.get_mut(&handle) else {
        wasmtime::bail!("session invalidated during bean creation");
    };
    if let Some(value) = value {
        session.beans.push((slot, value));
        return Ok(None);
    }
    let found = super::request_beans::lookup(&mut session.beans, slot);
    Ok(found.map(|root| root.to_rooted(&mut caller)))
}

fn destroy_beans(caller: &mut Caller<'_, Host>, handle: i64) -> wasmtime::Result<()> {
    if caller
        .data()
        .sessions
        .entries
        .get(&handle)
        .is_none_or(|s| s.beans.is_empty())
    {
        return Ok(());
    }
    let release = caller
        .get_export(abi::SERVLET_RELEASE_REQUEST_BEAN)
        .and_then(Extern::into_func)
        .ok_or_else(|| wasmtime::Error::msg("missing contextual bean release callback"))?
        .typed::<(Option<Rooted<EqRef>>, i32), ()>(&*caller)?;
    while let Some((slot, root)) = caller
        .data()
        .sessions
        .entries
        .get(&handle)
        .and_then(|s| s.beans.last())
        .cloned()
    {
        let mut scope = RootScope::new(&mut *caller);
        let value = root.to_rooted(&mut scope);
        if let Err(error) = release.call(&mut scope, (Some(value), slot)) {
            discard_exception(&mut scope, &error);
            eprintln!("error destroying session bean: {error:#}");
        }
        drop(scope);
        if let Some(session) = caller.data_mut().sessions.entries.get_mut(&handle) {
            // Different conversations may contain the same bean slot.
            if let Some(index) = session.beans.iter().rposition(|(key, _)| *key == slot) {
                session.beans.remove(index);
            }
        }
    }
    Ok(())
}

fn state(
    mut caller: Caller<'_, Host>,
    key: i64,
    operation: i32,
    value: i32,
) -> wasmtime::Result<i64> {
    if matches!(
        operation,
        abi::SESSION_REQUESTED_VALID | abi::SESSION_REQUESTED_COOKIE | abi::SESSION_REQUESTED_URL
    ) {
        let host = caller.data();
        let requested = host
            .exchange
            .as_ref()
            .filter(|exchange| exchange.token == key)
            .and_then(|exchange| exchange.session.requested.as_ref());
        return Ok(i64::from(requested.is_some_and(|id| match operation {
            abi::SESSION_REQUESTED_COOKIE => id.from_cookie,
            abi::SESSION_REQUESTED_URL => !id.from_cookie,
            _ => host.sessions.by_id.contains_key(&id.value),
        })));
    }
    if operation == abi::SESSION_STORE_NEEDS_TOUCH {
        return Ok(i64::from(caller.data().exchange.as_ref().is_some_and(|exchange| {
            exchange.session.handle == Some(key)
                && !exchange.session.store_failed
                && !exchange.session.store_written
        })));
    }
    if operation == abi::SESSION_STORE_READY {
        let host = caller.data_mut();
        let ready = host.sessions.entries.get(&key)
            .is_some_and(|session| !session.restoring && !session.invalidating);
        if ready && let Some(exchange) = host.exchange.as_mut()
            && exchange.session.handle == Some(key)
        {
            exchange.session.store_written = true;
        }
        return Ok(i64::from(ready));
    }
    let operation = if operation == abi::SESSION_STORE_FAILED {
        if let Some(exchange) = caller.data_mut().exchange.as_mut()
            && exchange.session.handle == Some(key)
        {
            exchange.session.store_failed = true;
            exchange.headers.discard_session_cookie();
        }
        abi::SESSION_INVALIDATE
    } else {
        operation
    };
    if matches!(
        operation,
        abi::SESSION_FINISH_INVALIDATE | abi::SESSION_INVALIDATE
    ) {
        if let Some(session) = caller.data_mut().sessions.entries.get_mut(&key) {
            session.beans.extend(session.conversations.drain());
        }
        destroy_beans(&mut caller, key)?;
    }
    let sessions = &mut caller.data_mut().sessions;
    let Some(session) = sessions.entries.get_mut(&key) else {
        return Ok(
            if matches!(operation, abi::SESSION_VALID | abi::SESSION_ACCESSIBLE) {
                0
            } else {
                abi::SESSION_INVALID
            },
        );
    };
    Ok(match operation {
        abi::SESSION_STORE_RESTORED => {
            session.restoring = false;
            0
        }
        abi::SESSION_VALID => 1,
        abi::SESSION_ACCESSIBLE => i64::from(!session.invalidating && !session.due()),
        abi::SESSION_NEW => i64::from(session.new),
        abi::SESSION_CREATED => session.created,
        abi::SESSION_ACCESSED => session.last_accessed,
        abi::SESSION_INTERVAL => i64::from(session.interval),
        abi::SESSION_SET_INTERVAL => {
            session.interval = value;
            sessions.schedule(key);
            0
        }
        abi::SESSION_INVALIDATE => {
            let object = sessions.remove(key).expect("live Servlet session");
            clear(&mut caller, object)?;
            0
        }
        abi::SESSION_BEGIN_INVALIDATE => {
            let began = !session.invalidating;
            session.invalidating = true;
            sessions.schedule(key);
            i64::from(began)
        }
        abi::SESSION_FINISH_INVALIDATE => {
            sessions.remove(key);
            0
        }
        _ => wasmtime::bail!("unknown Servlet session state operation"),
    })
}

pub(super) type Expire = TypedFunc<Option<Rooted<EqRef>>, ()>;

pub(super) fn expire(
    mut store: impl AsContextMut<Data = Host>,
    callback: Option<&Expire>,
    all: bool,
) -> wasmtime::Result<()> {
    let mut store = store.as_context_mut();
    let handles = store.data().sessions.expiration_candidates(all);
    let mut failure = None;
    for handle in handles {
        if store
            .data()
            .sessions
            .entries
            .get(&handle)
            .is_some_and(|session| !session.invalidating && (all || session.due()))
            && let Err(error) = expire_one(&mut store, callback, handle)
        {
            failure.get_or_insert(error);
        }
    }
    failure.map_or(Ok(()), Err)
}

fn expire_one(
    mut store: impl AsContextMut<Data = Host>,
    callback: Option<&Expire>,
    handle: i64,
) -> wasmtime::Result<()> {
    let mut store = store.as_context_mut();
    if let Some(callback) = callback
        && let Some(session) = store.data().sessions.entries.get(&handle)
    {
        let object = session.object.clone();
        let mut scope = RootScope::new(&mut store);
        let object = object.to_rooted(&mut scope).to_eqref();
        if let Err(error) = callback.call(&mut scope, Some(object)) {
            discard_exception(&mut scope, &error);
            eprintln!("error notifying binary Servlet session listeners: {error:#}");
        }
    }
    // Release roots if a guest trap
    // prevented the callback from reaching its invalidation step.
    if let Some(object) = store.data_mut().sessions.remove(handle) {
        clear(&mut store, object)?;
    }
    Ok(())
}

pub(super) fn discard_exception(mut store: impl AsContextMut, error: &wasmtime::Error) {
    if error.is::<wasmtime::ThrownException>() {
        RootScope::new(&mut store)
            .as_context_mut()
            .take_pending_exception();
    }
}

pub(super) fn clear(
    store: impl wasmtime::AsContextMut,
    object: OwnedRooted<StructRef>,
) -> wasmtime::Result<()> {
    object.set_payload_field(
        store,
        abi::SESSION_ATTRIBUTES_FIELD as usize,
        Val::AnyRef(None),
    )
}

fn epoch_millis() -> i64 {
    let now = SystemTime::now();
    match now.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_millis().min(i64::MAX as u128) as i64,
        Err(error) => -(error.duration().as_millis().min(i64::MAX as u128) as i64),
    }
}

#[cfg(test)]
mod tests {
    use crate::runtime_cli::archive::object::PayloadAllocator;
    use wasmtime::{Store, StructType};

    use super::*;

    #[test]
    fn session_cookie_selection_across_fields() {
        let mut sessions = Sessions::new(&SessionSettings::default(), "").unwrap();
        let mut headers = HeaderMap::new();
        headers.append(
            "cookie",
            HeaderValue::from_bytes(b"pref=\xff; JSESSIONID=a").unwrap(),
        );
        headers.append(
            "cookie",
            HeaderValue::from_static("JSESSIONID=b; JSESSIONID=c"),
        );
        assert_eq!(sessions.requested_cookie(&headers).as_deref(), Some("c"));
        sessions.by_id.insert("b".into(), 2);
        sessions.by_id.insert("c".into(), 3);
        assert_eq!(sessions.requested_cookie(&headers).as_deref(), Some("b"));
        sessions.by_id.insert("a".into(), 1);
        assert_eq!(sessions.requested_cookie(&headers).as_deref(), Some("a"));
    }

    #[test]
    fn nested_access_defers_expiration_until_the_outer_access_finishes() {
        let engine = crate::runtime_cli::engine(false).unwrap();
        let mut store = Store::new(&engine, ());
        let ty = StructType::new(&engine, []).unwrap();
        let allocator = PayloadAllocator::new(&mut store, ty);
        let object = PayloadAllocator::allocate(&mut store, &allocator, &[])
            .unwrap()
            .to_owned_rooted(&mut store)
            .unwrap();
        let mut sessions = Sessions::new(&SessionSettings::default(), "").unwrap();
        let now = Instant::now();
        sessions.entries.insert(
            1,
            Session {
                id: "test".into(),
                object,
                created: 10,
                last_accessed: 10,
                access_started: 10,
                active_accesses: 0,
                last_seen: now,
                interval: 60,
                expires: Some(now),
                new: false,
                invalidating: false,
                restoring: false,
                authentication: None,
                conversations: Default::default(),
                beans: Vec::new(),
            },
        );
        sessions.timeouts.insert((now, 1));
        assert_eq!(sessions.expiration_candidates(false), [1]);

        sessions.begin_access(1, 20);
        sessions.begin_access(1, 30);
        sessions.finish_access(1);
        assert!(sessions.timeouts.is_empty());
        assert_eq!(sessions.entries[&1].last_accessed, 10);

        sessions.finish_access(1);
        assert_eq!(sessions.entries[&1].last_accessed, 30);
        assert_eq!(sessions.timeouts.len(), 1);
        assert!(sessions.expiration_candidates(false).is_empty());
    }
}
