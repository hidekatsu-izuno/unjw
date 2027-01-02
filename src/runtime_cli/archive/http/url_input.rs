//! Read ordinary URL bodies through the existing streaming HTTP transport.

use crate::runtime_cli::MutexExt;
use super::*;
use http_tls::legacy;

pub(super) const COOKIE_CALLBACK_FAILED: i32 = i32::MIN;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::HttpUrlRedirectLimit.name(),
        move |mut caller: Caller<'_, T>| {
            runtime(caller.data_mut()).url_redirect_limit.unwrap_or(20)
        },
    )?;
    Ok(())
}

pub(super) struct Received {
    pub(super) session: Option<Session>,
    pub(super) status: i32,
    pub(super) headers: HeaderMap,
    pub(super) body: Arc<IncomingBody>,
    pub(super) method: Method,
    pub(super) response_head: Option<http_tls::ResponseHead>,
    pub(super) retry: i32,
    pub(super) peer: Option<std::net::IpAddr>,
}

// URLConnection exposes the new request even if it never receives a
// response. Keep only the latest target, without retaining the upload.
#[derive(Clone, Default)]
pub(super) struct Redirects(Arc<std::sync::Mutex<Option<Redirect>>>);

pub(super) struct Redirect {
    pub(super) count: usize,
    pub(super) address: String,
    pub(super) method: Method,
    pub(super) headers: HeaderMap,
}

impl Redirects {
    pub(super) fn record(&self, count: usize, request: &RequestData) {
        *self.0.lock_unpoisoned() = Some(Redirect {
            count,
            address: request.address.clone(),
            method: request.method.clone(),
            headers: request.headers.clone(),
        });
    }

    pub(super) fn take(&self) -> Option<Redirect> {
        self.0.lock_unpoisoned().take()
    }
}

pub(super) struct Legacy {
    pub(super) tls: Option<Arc<ClientTls>>,
    pub(super) proxy: Option<Arc<proxy::Endpoint>>,
    pub(super) proxy_header: Option<HeaderValue>,
    pub(super) redirects: Redirects,
    pub(super) remaining: usize,
    pub(super) strict_post: Arc<std::sync::atomic::AtomicBool>,
    pub(super) timeouts: legacy::Timeouts,
    pub(super) prepared: Option<legacy::Connection>,
    pub(super) body: Option<RequestBody>,
    pub(super) read_gate: Option<legacy::ReadGate>,
}

// A URL can have a protocol but no authority. The default ProxySelector
// rejects it before opening a socket. An explicit authority with a port
// and an empty host is a different case.
pub(super) fn missing_authority(address: &str) -> bool {
    address.split_once(':').is_some_and(|(_, rest)| {
        rest.strip_prefix("//")
            .is_none_or(|tail| tail.is_empty() || tail.starts_with(['/', '?', '#']))
    })
}

fn missing_host_status(source: &str) -> i32 {
    match source.split_once(':') {
        Some((scheme, _)) if scheme.eq_ignore_ascii_case("http") => {
            abi::url_connection::MISSING_HTTP_HOST
        }
        Some((scheme, _)) if scheme.eq_ignore_ascii_case("https") => {
            abi::url_connection::MISSING_HTTPS_HOST
        }
        _ => abi::HTTP_IO_ERROR,
    }
}

fn network_address(source: &str, release: i32) -> std::result::Result<String, i32> {
    super::super::url::network_address(source, release).ok_or_else(|| {
        if missing_authority(source) {
            missing_host_status(source)
        } else {
            abi::HTTP_IO_ERROR
        }
    })
}

pub(super) fn connect(
    source: &str,
    release: i32,
    timeouts: legacy::Timeouts,
    proxy: Option<&proxy::Endpoint>,
    authorization: Option<hyper::header::HeaderValue>,
    tls: Option<&ClientTls>,
) -> std::result::Result<legacy::Attempt, i32> {
    let address = network_address(source, release)?;
    let uri = url_uri(&address).ok_or(abi::HTTP_IO_ERROR)?;
    runtime::in_tokio(legacy::Connection::connect(
        &uri,
        timeouts,
        proxy,
        authorization,
        tls,
    ))
    .map_err(|error| legacy_status(error, release))
}

fn legacy_status(error: Error, release: i32) -> i32 {
    if let Error::Connect(ref cause) = error
        && let Some(failure) = cause
            .get_ref()
            .and_then(|e| e.downcast_ref::<proxy::socks::Failure>())
    {
        return failure.0;
    }
    if matches!(&error, Error::Tls(error) if error.kind() == std::io::ErrorKind::TimedOut) {
        if release == 8 {
            abi::url_connection::TLS_HANDSHAKE_TIMEOUT
        } else {
            abi::HTTP_TIMEOUT
        }
    } else {
        error_status(error.into(), false)
    }
}

// Keep the Java URL for getURL() and relative redirects. User information
// is part of that URL, but never part of the HTTP request authority.
fn authority_parts(address: &str) -> Option<(&str, &str, &str)> {
    let (scheme, rest) = address.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (user, _) = rest[..end].split_once('@')?;
    Some((scheme, user, &rest[user.len() + 1..]))
}

pub(super) fn transport_uri(address: &str) -> Option<Uri> {
    match authority_parts(address) {
        Some((scheme, _, endpoint)) => url_uri(&format!("{scheme}://{endpoint}")),
        None => url_uri(address),
    }
}

pub(super) fn cookie_address(source: &str, release: i32) -> std::result::Result<String, i32> {
    let mut address = network_address(source, release)?;
    if let Some((_, user, _)) = authority_parts(source)
        && let Some((scheme, rest)) = address.split_once("://")
    {
        address = format!("{scheme}://{user}@{rest}");
    }
    if let Some((_, fragment)) = source.split_once('#') {
        address.push('#');
        address.push_str(fragment);
    }
    Ok(address)
}

pub(super) fn prepare_headers(headers: &mut HeaderMap, method: &Method, has_body: bool) {
    headers
        .entry(header::ACCEPT)
        .or_insert(HeaderValue::from_static(
            "text/html, image/gif, image/jpeg, */*; q=0.2",
        ));
    if has_body {
        headers.remove(header::TRANSFER_ENCODING);
        headers.remove(header::CONTENT_LENGTH);
        if method != Method::PUT {
            headers
                .entry(header::CONTENT_TYPE)
                .or_insert(HeaderValue::from_static(
                    "application/x-www-form-urlencoded",
                ));
        }
    }
}

pub(super) async fn fetch_async(
    source: &str,
    release: i32,
    method: &Method,
    mut headers: HeaderMap,
    follow: bool,
    user_agent: HeaderValue,
    mut legacy: Option<Legacy>,
    cookie_source: Option<Arc<cookies::Source>>,
) -> std::result::Result<Received, i32> {
    let address = if cookie_source.is_some() {
        cookie_address(source, release)
    } else {
        network_address(source, release)
    }?;
    let body = legacy.as_mut().and_then(|legacy| legacy.body.take());
    let streaming = legacy
        .as_ref()
        .is_some_and(|legacy| legacy.read_gate.is_some());
    prepare_headers(&mut headers, method, body.is_some());
    let target = transport_uri(&address).ok_or(abi::HTTP_IO_ERROR)?;
    let request = RequestData::from_transport(
        if cookie_source.is_some() {
            address
        } else {
            source.to_owned()
        },
        (target, TargetForm::default()),
        method.as_str(),
        headers,
        body,
    )
    .ok_or(abi::HTTP_IO_ERROR)?;
    let client = Arc::new(ClientTasks::default());
    let Transfer { mut hops, body } = transfer(
        request,
        TransferOptions {
            push: None,
            mode: abi::HTTP_STREAM,
            release: 0,
            request_timeout: 0,
            connect_timeout: 0,
            redirect: if follow && !streaming {
                abi::HTTP_REDIRECT_URL
            } else {
                abi::HTTP_REDIRECT_NEVER
            },
            version: abi::HTTP_VERSION_1_1,
            retry_limit: Some(legacy.as_ref().map_or(20, |url| url.remaining)),
            replay: super::Replay::Disabled,
            retry_connect: None,
            retry_unprocessed: false,
            report_early_upgrade: false,
            observe_chunk_control: false,
            interim_limit: 0,
            header_limit: 0,
            receive_settings: None,
            tls: ClientTls::default(),
            socket_options: None,
            user_agent: Some(user_agent),
            tls_callbacks: None,
            cookies: cookie_source,
            legacy,
        },
        Some(&client),
        None,
    )
    .await
    .map_err(|error| match error {
        super::TransferError::Transport(error) => legacy_status(error, release),
        super::TransferError::RetryLimit => abi::url_auth::TOO_MANY_ATTEMPTS,
        super::TransferError::CookieCallback { .. } => COOKIE_CALLBACK_FAILED,
        // URLConnection only follows redirects within the same protocol.
        super::TransferError::MissingAuthority => missing_host_status(source),
        super::TransferError::MalformedLocation(_)
        | super::TransferError::InvalidEndpoint(_)
        | super::TransferError::MissingLocation
        | super::TransferError::BodyEof(_)
        | super::TransferError::RetryLimitAfterConnect
        | super::TransferError::Unprocessed { .. }
        | super::TransferError::Refused { .. }
        | super::TransferError::RetryLimitAfterNoHead
        | super::TransferError::NoResponseHead(_)
        | super::TransferError::UnexpectedContent204
        | super::TransferError::EarlyUpgrade
        | super::TransferError::Protocol(_) => abi::HTTP_IO_ERROR,
    })?;
    let hop = hops.pop().expect("URL response");
    let TransferBody::Stream(body) = body else {
        return Err(abi::HTTP_IO_ERROR);
    };
    let retry = if streaming {
        match hop.status {
            401 => abi::url_output::RETRY_ORIGIN,
            407 => abi::url_output::RETRY_PROXY,
            status
                if follow
                    && redirect::next(
                        &hop.request,
                        status,
                        &hop.headers,
                        hop.header_text,
                        hop.release,
                        abi::HTTP_REDIRECT_URL,
                        false,
                        1,
                        redirect::DEFAULT_ATTEMPTS,
                    )
                    .is_ok_and(|next| next.is_some()) =>
            {
                abi::url_output::RETRY_REDIRECT
            }
            _ => 0,
        }
    } else {
        0
    };
    Ok(Received {
        session: hop.session,
        status: i32::from(hop.status),
        headers: hop.headers,
        body,
        method: hop.request.method,
        response_head: hop.response_head,
        retry,
        peer: hop.peer,
    })
}
