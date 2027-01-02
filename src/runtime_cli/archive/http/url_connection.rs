//! Lazily connected HTTP URL requests and their response metadata.

use crate::runtime_cli::MutexExt;
mod auth;
mod cookie_stream;
mod output;
pub(in crate::runtime_cli::archive) use auth::Cache as UrlAuthCache;
pub(super) use output::Source;

use std::{collections::HashMap, sync::Mutex, time::UNIX_EPOCH};

use super::{
    url_input::{Legacy, Received, connect, fetch_async},
    *,
};
use unjw::wasm::archive_runtime::url_connection as op;
use unjw::wasm::archive_runtime::url_output as modes;

enum Receive {
    Request(Fetch),
    Streaming(output::Job, String, i32),
}

struct Fetch {
    address: String,
    method: Method,
    headers: HeaderMap,
    release: i32,
    follow: bool,
    user_agent: HeaderValue,
    legacy: Legacy,
}

impl Fetch {
    async fn run(
        self,
        cookies: Option<Arc<cookies::Source>>,
    ) -> std::result::Result<Received, i32> {
        fetch_async(
            &self.address,
            self.release,
            &self.method,
            self.headers,
            self.follow,
            self.user_agent,
            Some(self.legacy),
            cookies,
        )
        .await
    }
}

struct Connection {
    tls: Option<Arc<ClientTls>>,
    proxy: Option<Arc<proxy::Endpoint>>,
    proxy_basic: bool,
    tunnel_basic: bool,
    redirect_limit: usize,
    redirects: url_input::Redirects,
    strict_post: Arc<std::sync::atomic::AtomicBool>,
    address: String,
    release: i32,
    method: Method,
    request_headers: HeaderMap,
    allow_restricted_headers: bool,
    if_modified_since: i64,
    request_header_names: HashMap<header::HeaderName, String>,
    follow: bool,
    user_agent: HeaderValue,
    connected: bool,
    redirect_location: Option<String>,
    response: Option<std::result::Result<Received, i32>>,
    receiving: bool,
    connect_timeout: i32,
    read_timeout: i32,
    prepared: Option<http_tls::legacy::Connection>,
    do_output: bool,
    output: Option<Arc<output::Output>>,
    fixed_int: Option<u64>,
    fixed_long: Option<u64>,
    chunked: Option<u32>,
    auth: auth::State,
}

// URLConnection formats Date with the legacy GregorianCalendar in GMT,
// including the Julian cutover and year-of-era for pre-AD dates.
fn request_date(millis: i64) -> HeaderValue {
    use crate::runtime_cli::archive::calendar::civil::{CUTOVER, MILLIS_PER_DAY, civil, weekday};
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let days = millis.div_euclid(MILLIS_PER_DAY);
    let seconds = millis.rem_euclid(MILLIS_PER_DAY) / 1000;
    let (year, month, day) = civil(days, CUTOVER);
    let year = if year <= 0 { 1 - year } else { year };
    let date = format!(
        "{}, {day:02} {} {year:04} {:02}:{:02}:{:02} GMT",
        DAYS[(weekday(days) - 1) as usize],
        MONTHS[(month - 1) as usize],
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60,
    );
    HeaderValue::from_str(&date).expect("ASCII date")
}

// HttpURLConnection ignores restricted header writes. HeaderName has
// already normalized ASCII case, including the Sec- prefix.
fn restricted(name: &header::HeaderName, value: &HeaderValue) -> bool {
    match name.as_str() {
        "connection" => !value.as_bytes().eq_ignore_ascii_case(b"close"),
        "access-control-request-headers"
        | "access-control-request-method"
        | "content-length"
        | "content-transfer-encoding"
        | "host"
        | "keep-alive"
        | "origin"
        | "trailer"
        | "transfer-encoding"
        | "upgrade"
        | "via" => true,
        other => other.starts_with("sec-"),
    }
}

impl Connection {
    fn socks(&self) -> Option<&proxy::socks::Route> {
        self.proxy.as_ref()?.socks.as_deref()
    }

    fn pending_proxy(&self) -> Option<(&str, u16)> {
        if self.socks().is_some_and(|route| route.pending()) {
            return Some(self.proxy.as_ref()?.address());
        }
        self.auth.pending_proxy()
    }

    fn proxy_header(&self) -> Option<HeaderValue> {
        if self.proxy.as_ref()?.socks.is_some() {
            return None;
        }
        if self.is_https() {
            return self
                .tunnel_basic
                .then(|| self.auth.proxy_header())
                .flatten();
        }
        self.auth.proxy_header().or_else(|| {
            self.request_headers
                .get(header::PROXY_AUTHORIZATION)
                .cloned()
        })
    }

    // Synthesize the date only when sending. getRequestProperty sees only
    // explicit headers, which also take precedence over this setting.
    fn outgoing_headers(&self) -> HeaderMap {
        let mut headers = self.request_headers.clone();
        if self.if_modified_since != 0 {
            headers
                .entry(header::IF_MODIFIED_SINCE)
                .or_insert_with(|| request_date(self.if_modified_since));
        }
        headers
    }

    fn framing(&self) -> Option<output::Framing> {
        self.fixed_long
            .or(self.fixed_int)
            .map(output::Framing::Fixed)
            .or_else(|| self.chunked.map(output::Framing::Chunked))
    }

    fn output(&mut self) -> std::result::Result<Arc<output::Output>, i32> {
        self.prepare_output()?;
        Ok(self.start_output(None))
    }

    fn prepare_output(&mut self) -> std::result::Result<(), i32> {
        use abi::url_output as status;
        if self.receiving {
            return Err(abi::HTTP_IO_ERROR);
        }
        if !self.do_output {
            return Err(status::DISABLED);
        }
        if self.method == Method::TRACE
            && self
                .address
                .split_once(':')
                .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("http"))
        {
            return Err(status::TRACE);
        }
        if self.response.is_some() {
            return Err(status::INPUT_STARTED);
        }
        if self.method == Method::GET {
            self.method = Method::POST;
        }
        let established = self.establish();
        if established != 0 {
            return Err(established);
        }
        Ok(())
    }

    fn start_output(
        &mut self,
        cookie_headers: Option<(&cookies::Source, &HeaderMap)>,
    ) -> Arc<output::Output> {
        if let Some(output) = &self.output {
            return Arc::clone(output);
        }
        let output = match self.framing() {
            Some(framing) => {
                let address = self.address.clone();
                let release = self.release;
                let method = self.method.clone();
                let follow = self.follow;
                let user_agent = self.user_agent.clone();
                let remaining = self.redirect_limit;
                let strict_post = self.strict_post.clone();
                let mut headers = self.outgoing_headers();
                self.auth.apply(&address, &mut headers);
                if let Some((source, cookie_headers)) = cookie_headers {
                    source.apply(&mut headers, cookie_headers);
                }
                let timeouts = self.timeouts();
                let tls = self.tls.clone();
                let prepared = self.prepared.take();
                let proxy = self.proxy.clone();
                let proxy_header = self.proxy_header();
                output::Output::streaming(framing, |body, gate| {
                    runtime::spawn(async move {
                        fetch_async(
                            &address,
                            release,
                            &method,
                            headers,
                            follow,
                            user_agent,
                            Some(Legacy {
                                tls,
                                proxy,
                                proxy_header,
                                redirects: Default::default(),
                                remaining,
                                strict_post,
                                timeouts,
                                prepared,
                                body: Some(body),
                                read_gate: Some(gate),
                            }),
                            None,
                        )
                        .await
                    })
                })
            }
            None => output::Output::default(),
        };
        let output = Arc::new(output);
        self.output = Some(Arc::clone(&output));
        output
    }

    fn timeouts(&self) -> http_tls::legacy::Timeouts {
        http_tls::legacy::Timeouts::new(self.connect_timeout, self.read_timeout)
    }

    fn is_https(&self) -> bool {
        self.address
            .split_once(':')
            .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("https"))
    }

    fn establish(&mut self) -> i32 {
        if self.connected {
            return 0;
        }
        match connect(
            &self.address,
            self.release,
            self.timeouts(),
            self.proxy.as_deref(),
            self.proxy_header(),
            self.tls.as_deref(),
        ) {
            Ok(http_tls::legacy::Attempt::SocksPassword(_)) => op::SOCKS_FAILURE,
            Ok(http_tls::legacy::Attempt::Challenge(_, _)) => abi::HTTP_IO_ERROR,
            Ok(http_tls::legacy::Attempt::Connected(connection)) => {
                self.prepared = Some(connection);
                self.response = None;
                self.connected = true;
                0
            }
            Err(status) => status,
        }
    }

    fn response(&mut self) -> std::result::Result<&Received, i32> {
        if self.receiving {
            return Err(abi::HTTP_IO_ERROR);
        }
        if self.response.is_none() {
            let received = self.receive_plan().and_then(|plan| match plan {
                Receive::Request(fetch) => runtime::in_tokio(fetch.run(None)),
                Receive::Streaming(job, _, _) => runtime::in_tokio(job),
            });
            self.save_response(received);
        }
        self.response
            .as_ref()
            .expect("URL response state")
            .as_ref()
            .map_err(|&status| status)
    }

    fn save_response(&mut self, received: std::result::Result<Received, i32>) {
        self.receiving = false;
        self.connected = received.as_ref().is_ok_and(|response| {
            response.method != Method::HEAD
                && !matches!(response.status, 204 | 304)
                && response
                    .headers
                    .get(header::CONTENT_LENGTH)
                    .is_none_or(|length| length != "0")
        });
        if let Some(next) = self.redirects.take() {
            self.auth.attempts += next.count;
            if self.method != next.method {
                self.auth.body = None;
            }
            self.method = next.method;
            self.address = next.address;
            self.redirect_location = Some(self.address.clone());
            self.request_headers = next.headers;
            self.auth.strip_generated_header(&mut self.request_headers);
        }
        self.response = Some(received);
    }

    fn receive_plan(&mut self) -> std::result::Result<Receive, i32> {
        if self.output.is_none() && self.framing().is_some() {
            self.output().map_err(output_response_status)?;
        }
        let body = match (self.auth.body.clone(), self.output.as_ref()) {
            (Some(body), _) => Some(body),
            (None, Some(output)) => match output.finish() {
                output::Finished::Buffered(body) => {
                    self.output = None;
                    Some(self.auth.save_body(body))
                }
                output::Finished::Streaming(response) => {
                    return response
                        .map(|job| Receive::Streaming(job, self.address.clone(), self.release));
                }
            },
            (None, None) => None,
        };
        let mut headers = self.outgoing_headers();
        self.auth.apply(&self.address, &mut headers);
        Ok(Receive::Request(Fetch {
            address: self.address.clone(),
            release: self.release,
            method: self.method.clone(),
            headers,
            follow: self.follow,
            user_agent: self.user_agent.clone(),
            legacy: Legacy {
                tls: self.tls.clone(),
                proxy: self.proxy.clone(),
                proxy_header: self.proxy_header(),
                redirects: self.redirects.clone(),
                remaining: self.redirect_limit.saturating_sub(self.auth.attempts),
                strict_post: self.strict_post.clone(),
                timeouts: self.timeouts(),
                prepared: self.prepared.take(),
                body,
                read_gate: None,
            },
        }))
    }

    fn number(&mut self, operation: i32, value: i32) -> Result<i64> {
        Ok(match operation {
            op::CANCEL_SOCKS_AUTH => {
                if let Some(route) = self.socks() {
                    route.reset();
                }
                0
            }
            op::DISCONNECT => {
                if let Some(Ok(response)) = self.response.take() {
                    response.body.close();
                }
                self.prepared = None;
                if let Some(output) = self.output.take() {
                    output.abort();
                }
                self.connected = false;
                self.receiving = false;
                if let Some(route) = self.socks() {
                    route.reset();
                }
                self.auth = auth::State::default();
                self.redirects = Default::default();
                0
            }
            op::CONNECTED => i64::from(self.connected),
            op::AUTH_STARTED => i64::from(self.connected || self.response.is_some()),
            op::CONNECT => i64::from(self.establish()),
            op::RESPONSE_CODE => i64::from(
                self.response()
                    .map_or_else(|error| error, |response| response.status),
            ),
            op::SET_CONNECT_TIMEOUT => {
                self.connect_timeout = value;
                0
            }
            op::SET_READ_TIMEOUT => {
                self.read_timeout = value;
                0
            }
            op::SET_DO_OUTPUT => {
                self.do_output = value != 0;
                0
            }
            op::OUTPUT_RETRY => self
                .response
                .as_ref()
                .and_then(|response| response.as_ref().ok())
                .map_or(0, |response| i64::from(response.retry)),
            op::CONTENT_LENGTH => self
                .response()
                .ok()
                .and_then(|response| response.headers.get(header::CONTENT_LENGTH))
                .and_then(|value| value.to_str().ok()?.parse().ok())
                .unwrap_or(-1),
            op::LAST_MODIFIED => self
                .response()
                .ok()
                .and_then(|response| response.headers.get(header::LAST_MODIFIED))
                .and_then(|value| {
                    value
                        .to_str()
                        .ok()
                        .and_then(|value| httpdate::parse_http_date(value).ok())
                })
                .map_or(0, |date| match date.duration_since(UNIX_EPOCH) {
                    Ok(duration) => duration.as_millis() as i64,
                    Err(error) => -(error.duration().as_millis() as i64),
                }),
            op::SET_FOLLOW => {
                self.follow = value != 0;
                0
            }
            // Java 8/11 consult the established HTTP client. Later releases
            // also report an explicitly configured proxy before connect().
            op::USING_PROXY => i64::from(
                self.proxy.is_some()
                    && self.socks().is_none()
                    && (self.release >= 17 || self.connected),
            ),
            op::AUTH_PROXY_PORT => self.pending_proxy().map_or(-1, |(_, port)| i64::from(port)),
            op::GET_FOLLOW => i64::from(self.follow),
            _ => wasmtime::bail!("unknown HTTP URL connection operation {operation}"),
        })
    }

    fn text(
        &mut self,
        operation: i32,
        key: Option<&str>,
        value: Option<&str>,
    ) -> Result<(i32, Option<String>)> {
        match operation {
            op::AUTH_PROXY_HOST => Ok((0, self.pending_proxy().map(|(host, _)| host.to_owned()))),
            op::REQUEST_METHOD => Ok((0, Some(self.method.as_str().to_owned()))),
            op::REDIRECT_LOCATION => Ok((0, self.redirect_location.take())),
            op::RESPONSE_MESSAGE => Ok((
                0,
                self.response().ok().and_then(|response| {
                    let line = status_line(response);
                    line.splitn(3, ' ').nth(2).map(str::to_owned)
                }),
            )),
            op::SET_REQUEST_METHOD => {
                if self.connected {
                    return Ok((op::ALREADY_CONNECTED, None));
                }
                let Some(method) =
                    key.and_then(|key| key.parse::<Method>().ok())
                        .filter(|method| {
                            matches!(
                                *method,
                                Method::GET
                                    | Method::POST
                                    | Method::HEAD
                                    | Method::OPTIONS
                                    | Method::PUT
                                    | Method::DELETE
                                    | Method::TRACE
                            )
                        })
                else {
                    return Ok((op::BAD_METHOD, None));
                };
                self.method = method;
                Ok((0, None))
            }
            op::SET_REQUEST_HEADER | op::ADD_REQUEST_HEADER => {
                if self.connected {
                    return Ok((op::ALREADY_CONNECTED, None));
                }
                let Some((key, name)) = key.and_then(|key| {
                    key.parse::<header::HeaderName>()
                        .ok()
                        .map(|name| (key, name))
                }) else {
                    return Ok((op::BAD_HEADER, None));
                };
                let Ok(value) = HeaderValue::from_str(value.unwrap_or_default()) else {
                    return Ok((op::BAD_HEADER, None));
                };
                if !self.allow_restricted_headers && restricted(&name, &value) {
                    return Ok((op::IGNORED_HEADER, None));
                }
                match crate::runtime_cli::http_fields::update(
                    &mut self.request_headers,
                    &name,
                    value,
                    operation == op::SET_REQUEST_HEADER,
                ) {
                    Ok(true) => {
                        self.request_header_names.insert(name, key.to_owned());
                    }
                    Ok(false) => {}
                    Err(()) => return Ok((op::BAD_HEADER, None)),
                }
                Ok((0, None))
            }
            op::GET_REQUEST_HEADER => {
                if self.connected {
                    return Ok((op::ALREADY_CONNECTED, None));
                }
                Ok((
                    0,
                    key.filter(|name| {
                        !name.eq_ignore_ascii_case("Authorization")
                            && !name.eq_ignore_ascii_case("Proxy-Authorization")
                    })
                    .and_then(|key| self.request_headers.get_all(key).iter().last())
                    .map(header_text),
                ))
            }
            op::RESPONSE_HEADER => {
                let Some(response) = self.response().ok() else {
                    return Ok((0, None));
                };
                if let Some(key) = key {
                    return Ok((
                        0,
                        response.headers.get_all(key).iter().last().map(header_text),
                    ));
                }
                Ok((0, Some(status_line(response))))
            }
            _ => wasmtime::bail!("unknown HTTP URL connection text operation {operation}"),
        }
    }
}

fn output_response_status(status: i32) -> i32 {
    match status {
        modes::DISABLED => modes::RESPONSE_DISABLED,
        modes::TRACE => modes::RESPONSE_TRACE,
        status => status,
    }
}

fn status_line(response: &Received) -> String {
    if let Some(head) = &response.response_head {
        return head.status_line.clone();
    }
    let status = hyper::StatusCode::from_u16(response.status as u16).ok();
    let reason = status
        .and_then(|status| status.canonical_reason())
        .unwrap_or_default();
    format!("HTTP/1.1 {} {reason}", response.status)
}

fn indexed_header(response: &Received, index: i32, key: bool) -> Option<String> {
    if index == 0 {
        return (!key).then(|| status_line(response));
    }
    let offset = usize::try_from(index.checked_sub(1)?).ok()?;
    if let Some(head) = &response.response_head {
        let (name, value) = head.fields.get(offset)?;
        return Some(if key { name } else { value }.clone());
    }
    let (name, value) = response.headers.iter().nth(offset)?;
    Some(if key {
        name.as_str().to_owned()
    } else {
        header_text(value)
    })
}

fn header_text(value: &HeaderValue) -> String {
    value.as_bytes().iter().copied().map(char::from).collect()
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    auth::link(linker, runtime)?;
    cookie_stream::link(linker, runtime)?;
    for (import, supports_proxy_auth) in [
        (Import::HttpUrlAuthenticatedProxy, true),
        (Import::HttpUrlSocksProxy, false),
    ] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  reference: Rooted<ExternRef>,
                  address: Option<Rooted<wasmtime::EqRef>>| {
                let mut endpoint = proxy::Endpoint::decode(
                    &mut caller,
                    address.context("missing URL proxy address")?,
                )?;
                if matches!(import, Import::HttpUrlSocksProxy) {
                    let route = Box::<proxy::socks::Route>::default();
                    let state = runtime(caller.data_mut());
                    let key = format!("{}user.name", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
                    let user = state
                        .environment
                        .get(&key)
                        .map_or(unjw::java::properties::GUEST_USER, String::as_str);
                    route.set_user(user);
                    endpoint.socks = Some(route);
                }
                let rules = proxy::AuthenticationRules::new(&runtime(caller.data_mut()).properties);
                let mut state = connection(&caller, &reference)?
                    .lock_unpoisoned();
                state.proxy = Some(Arc::new(endpoint));
                state.proxy_basic = supports_proxy_auth && rules.allows(false, b"Basic");
                state.tunnel_basic = supports_proxy_auth && rules.allows(true, b"Basic");
                Ok(())
            },
        )?;
    }
    linker.func_wrap(
        abi::MODULE,
        Import::NewHttpUrlConnection.name(),
        move |mut caller: Caller<'_, T>, source: GuestArray, release: i32| {
            let address = string(&mut caller, &source)?;
            let state = runtime(caller.data_mut());
            let user_agent = request_headers::url_user_agent(state, release);
            let redirect_limit = redirect::url_limit(state, release) as usize;
            let allow_restricted_headers =
                *state.url_allow_restricted_headers.get_or_insert_with(|| {
                    state
                        .properties
                        .get("sun.net.http.allowRestrictedHeaders")
                        .is_some_and(|value| value.eq_ignore_ascii_case("true"))
                });
            state.refresh_post_redirect();
            let strict_post = state.strict_post_redirect.clone();
            ExternRef::new(
                &mut caller,
                Mutex::new(Connection {
                    tls: None,
                    proxy: None,
                    proxy_basic: false,
                    tunnel_basic: false,
                    redirect_limit,
                    redirects: Default::default(),
                    strict_post,
                    address,
                    release,
                    method: Method::GET,
                    request_headers: HeaderMap::new(),
                    allow_restricted_headers,
                    if_modified_since: 0,
                    request_header_names: HashMap::new(),
                    follow: true,
                    user_agent,
                    connected: false,
                    redirect_location: None,
                    response: None,
                    receiving: false,
                    connect_timeout: 0,
                    read_timeout: 0,
                    prepared: None,
                    do_output: false,
                    output: None,
                    fixed_int: None,
                    fixed_long: None,
                    chunked: None,
                    auth: auth::State::default(),
                }),
            )
        },
    )?;
    output::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlSession.name(),
        move |mut caller: Caller<'_, T>, reference: Rooted<ExternRef>, template: Rooted<StructRef>,
         text: Rooted<StructRef>, chars: GuestArray| -> Result<Option<Rooted<StructRef>>> {
            let session = connection(&caller, &reference)?.lock_unpoisoned()
                .response.as_ref().and_then(|r| r.as_ref().ok()).and_then(|r| r.session.clone());
            session.map(|session| super::super::crypto::session::guest(
                &mut caller, session, &template, &text, &chars, Some(runtime), false,
            )).transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ConfigureHttpUrlTls.name(),
        |caller: Caller<'_, T>, reference: Rooted<ExternRef>, handle: Option<Rooted<ExternRef>>| -> Result<i32> {
            let Some(handle) = handle else { return Ok(0) };
            let Some(tls) = crate::runtime_cli::archive::crypto::url_tls(&caller, &handle)? else {
                return Ok(0);
            };
            let mut state = connection(&caller, &reference)?.lock_unpoisoned();
            if state.connected || state.prepared.is_some() || state.receiving || state.output.is_some() {
                return Ok(0);
            }
            state.tls = Some(Arc::new(tls));
            Ok(1)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ConfigureHttpUrlOutput.name(),
        |caller: Caller<'_, T>, reference: Rooted<ExternRef>, operation: i32, value: i64| {
            let mut connection = connection(&caller, &reference)?
                .lock_unpoisoned();
            match operation {
                modes::FIXED_INT => connection.fixed_int = Some(u64::try_from(value)?),
                modes::FIXED_LONG => connection.fixed_long = Some(u64::try_from(value)?),
                modes::CHUNKED => connection.chunked = Some(u32::try_from(value)?),
                _ => wasmtime::bail!("unknown URL request streaming mode {operation}"),
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlIfModifiedSince.name(),
        |caller: Caller<'_, T>, reference: Rooted<ExternRef>, millis: i64| {
            connection(&caller, &reference)?
                .lock_unpoisoned()
                .if_modified_since = millis;
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlConnectionNumber.name(),
        |caller: Caller<'_, T>, reference: Rooted<ExternRef>, operation: i32, value: i32| {
            connection(&caller, &reference)?
                .lock_unpoisoned()
                .number(operation, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlConnectionText.name(),
        |mut caller: Caller<'_, T>,
         reference: Rooted<ExternRef>,
         operation: i32,
         key: Option<GuestArray>,
         value: Option<GuestArray>,
         template: GuestArray| {
            let key = key.map(|key| string(&mut caller, &key)).transpose()?;
            let value = value.map(|value| string(&mut caller, &value)).transpose()?;
            let (status, output) = connection(&caller, &reference)?
                .lock_unpoisoned()
                .text(operation, key.as_deref(), value.as_deref())?;
            let output = output
                .map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                .transpose()?;
            Ok((status, output))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlConnectionIndexedHeader.name(),
        |mut caller: Caller<'_, T>,
         reference: Rooted<ExternRef>,
         index: i32,
         key: i32,
         template: GuestArray| {
            let value = connection(&caller, &reference)?
                .lock_unpoisoned()
                .response()
                .ok()
                .and_then(|response| indexed_header(response, index, key != 0));
            value
                .map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlConnectionBody.name(),
        |mut caller: Caller<'_, T>, reference: Rooted<ExternRef>, error_stream: i32| {
            let (status, body) = {
                let mut connection = connection(&caller, &reference)?
                    .lock_unpoisoned();
                let response = if connection.auth.exhausted {
                    Err(abi::url_auth::TOO_MANY_ATTEMPTS)
                } else if error_stream != 0 {
                    connection
                        .response
                        .as_ref()
                        .and_then(|result| result.as_ref().ok())
                        .ok_or(abi::HTTP_IO_ERROR)
                } else {
                    connection.response()
                };
                match response {
                    Ok(response) => (
                        response.status,
                        // A streamed request cannot be replayed, but its
                        // authentication error body is still readable.
                        (if error_stream != 0 {
                            response.status >= 400
                        } else {
                            response.retry == 0 && response.status < 400
                        })
                        .then(|| Arc::clone(&response.body)),
                    ),
                    Err(status) => (status, None),
                }
            };
            let body = body
                .map(|body| ExternRef::new(&mut caller, body))
                .transpose()?;
            Ok((status, body))
        },
    )?;
    Ok(())
}

fn connection<'a, T>(
    caller: &'a Caller<'_, T>,
    handle: &Rooted<ExternRef>,
) -> Result<&'a Mutex<Connection>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid HTTP URL connection")
}
