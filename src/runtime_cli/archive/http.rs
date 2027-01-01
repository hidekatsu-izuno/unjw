//! Core Wasm bindings to the transport used by Wasmtime's WASI HTTP host.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::archive::object::{Payload as _, PayloadAllocator};

pub(super) mod asynchronous;
mod authentication;
mod body_eof;
pub(in crate::runtime_cli) mod cleartext;
pub(in crate::runtime_cli) mod continue_upload;
mod cookie_store;
mod cookie_value;
pub(super) mod cookies;
mod download;
pub(in crate::runtime_cli) mod h2_exchange;
pub(in crate::runtime_cli) mod handshake;
mod headers;
mod incoming;
pub(super) mod inet_address;
mod interim;
pub(in crate::runtime_cli) mod keep_alive;
pub(in crate::runtime_cli) mod local_address;
mod network_interface;
pub(in crate::runtime_cli) mod proxy;
mod redirect;
pub(in crate::runtime_cli) mod request_headers;
pub(super) mod response;
mod rest_cache;
mod rest_cookie;
mod rest_events;
mod rest_multipart;
pub(super) mod upload;
mod url_connection;
mod url_input;
pub(in crate::runtime_cli) mod websocket;
pub(super) use url_connection::UrlAuthCache;

use std::{borrow::Cow, sync::Arc, time::Duration};

use super::uri::RedirectView;
use asynchronous::ClientTasks;
use http_body_util::{BodyExt, Full};
use hyper::{
    Method, Request, Uri, Version,
    body::Bytes,
    header::{self, HeaderMap, HeaderValue},
};
use incoming::{BodyReadError, IncomingBody, IncomingTransport};
use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca, http_layout as layout};
use local_address::SocketOptions;
use wasmtime::{
    AnyRef, ArrayRef, ArrayRefPre, AsContextMut, Caller, ExternRef, Linker, Result, Rooted,
    StorageType, StructRef, Val, ValType, ensure, error::Context,
};
use wasmtime_wasi::runtime;
use wasmtime_wasi_http::{Error, RequestOptions, WasiBody};

use super::{structured::Encoding, uri::TargetForm};
use crate::runtime_cli::{
    http_io::{GuestBytes, bytes_array},
    http_tls::{
        self, ClientContext, ClientTls, ConnectionLabel, Driver, Session, expect,
        h2_settings::ReceiveSettings,
    },
};

pub(in crate::runtime_cli) type GuestArray = Rooted<ArrayRef>;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    asynchronous::link(linker, runtime)?;
    websocket::link(linker, runtime)?;
    incoming::link(linker, runtime)?;
    url_input::link(linker, runtime)?;
    url_connection::link(linker, runtime)?;
    response::link(linker, runtime)?;
    inet_address::link(linker, runtime)?;
    network_interface::link(linker, runtime)?;
    download::link(linker, runtime)?;
    cookie_value::link(linker, runtime)?;
    rest_cache::link(linker)?;
    rest_cookie::link(linker)?;
    rest_events::link(linker)?;
    rest_multipart::link(linker)?;
    cookie_store::link(linker)?;
    proxy::link(linker, runtime)?;
    headers::link(linker)?;
    request_headers::link(linker, runtime)?;
    upload::flow::link(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpBufferSize.name(),
        move |mut caller: Caller<'_, T>, release: i32| {
            let state = runtime(caller.data_mut());
            *state.http_buffer_size.get_or_insert_with(|| {
                state
                    .properties
                    .get("jdk.httpclient.bufsize")
                    .and_then(|s| proxy::decode_number(s, release))
                    // A zero-sized read cannot advance the publisher.
                    .filter(|&n| n > 0)
                    .unwrap_or(16 * 1024)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::IncludeHttpExceptionDetails.name(),
        move |mut caller: Caller<'_, T>| {
            i32::from(runtime(caller.data_mut()).exception_details().non_socket)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpMethodError.name(),
        |mut caller: Caller<'_, T>, text: GuestArray, builder: i32| -> Result<Option<GuestArray>> {
            let method = units(&mut caller, &text)?;
            // Method tokens are case-sensitive. A custom HttpRequest defers
            // the CONNECT check until the remaining accessors have run.
            let message = if method.is_empty() && builder != 0 {
                "illegal method <empty string>".encode_utf16().collect()
            } else if method.iter().copied().eq("CONNECT".encode_utf16()) && builder != 0 {
                "method CONNECT is not supported".encode_utf16().collect()
            } else if String::from_utf16_lossy(&method).parse::<Method>().is_ok() {
                return Ok(None);
            } else {
                let mut message: Vec<_> = "illegal method \"".encode_utf16().collect();
                for unit in method {
                    match unit {
                        9 => message.extend("\\t".encode_utf16()),
                        10 => message.extend("\\n".encode_utf16()),
                        13 => message.extend("\\r".encode_utf16()),
                        _ => message.push(unit),
                    }
                }
                message.push(b'"' as u16);
                message
            };
            Ok(Some(char_array(&mut caller, &text, message)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::EncodeUtf8.name(),
        |mut caller: Caller<'_, T>, text: GuestArray, template: GuestArray| -> Result<GuestArray> {
            // BodyPublishers.ofString always uses UTF-8, independent of file.encoding.
            super::structured::encode_array(&mut caller, &text, &template, |units| {
                super::decoder::encode_known(abi::charset_decoder::UTF8, units)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SendHttpWithClient.name(),
        move |caller: Caller<'_, T>,
              original,
              response,
              mode,
              request_timeout,
              connect_timeout,
              policy,
              bytes,
              client| {
            send_with_policy(
                caller,
                original,
                response,
                mode,
                request_timeout,
                connect_timeout,
                policy,
                bytes,
                client,
                runtime,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FirstHttpHeader.name(),
        |mut caller: Caller<'_, T>,
         pairs: GuestArray,
         name: GuestArray|
         -> Result<Option<GuestArray>> {
            let wanted = string(&mut caller, &name)?;
            first_header(&mut caller, &pairs, &wanted)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpResponseCharsetLabel.name(),
        |mut caller: Caller<'_, T>, content_type: Option<GuestArray>, template: GuestArray| {
            let value = content_type
                .map(|header| string(&mut caller, &header))
                .transpose()?;
            let label = value
                .as_deref()
                .and_then(response_charset_parameter)
                .unwrap_or("UTF-8");
            char_array(&mut caller, &template, label.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HttpResponseCharsetForRelease.name(),
        response_charset::<T>,
    )?;
    Ok(())
}

fn response_charset<T>(
    mut caller: Caller<'_, T>,
    content_type: Option<GuestArray>,
    template: GuestArray,
    release: i32,
) -> Result<GuestArray> {
    let content_type = content_type
        .map(|header| string(&mut caller, &header))
        .transpose()?;
    let charset = content_charset(content_type.as_deref().unwrap_or_default(), release);
    char_array(&mut caller, &template, charset.name().encode_utf16())
}

fn send_with_policy<T: 'static>(
    mut caller: Caller<'_, T>,
    original: Rooted<StructRef>,
    response: Rooted<StructRef>,
    mode: i32,
    request_timeout: i64,
    connect_timeout: i64,
    policy: i32,
    byte_template: GuestArray,
    client: Rooted<StructRef>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<(i32, Option<Rooted<StructRef>>)> {
    check_mode(mode)?;
    let (policy, features) = decode_policy(policy)?;
    let layout = RequestLayout::read(&mut caller, original)?;
    let Some(request) = layout.decode(&mut caller, runtime)? else {
        return Ok((abi::HTTP_IO_ERROR, None));
    };
    let release = client_release(&mut caller, &client)?;
    let options = TransferOptions {
        push: None,
        mode,
        release,
        legacy: None,
        request_timeout,
        connect_timeout,
        redirect: policy,
        retry_limit: (features & abi::HTTP_ENFORCE_RETRY_LIMIT != 0)
            .then(|| redirect::retry_limit(runtime(caller.data_mut()), release)),
        retry_connect: connect_policy(features, Some(runtime(caller.data_mut()))),
        retry_unprocessed: release >= 25 && features & abi::HTTP_RETRY_UNPROCESSED != 0,
        report_early_upgrade: features & abi::HTTP_REPORT_EARLY_UPGRADE != 0,
        replay: Replay::policy(features, Some(runtime(caller.data_mut()))),
        observe_chunk_control: features & abi::HTTP_OBSERVE_CHUNK_CONTROL != 0,
        header_limit: header_limit(runtime(caller.data_mut()), release),
        receive_settings: Some(h2_receive_settings(
            runtime(caller.data_mut()),
            release,
            false,
        )),
        interim_limit: (features & abi::HTTP_ENFORCE_INTERIM_LIMIT != 0)
            .then(|| interim::limit(runtime(caller.data_mut()), release))
            .unwrap_or_default(),
        version: client_version(&mut caller, &client)?,
        tls: tls_settings(&mut caller, &client)?,
        socket_options: SocketOptions::read(&mut caller, &client, runtime, release)?,
        user_agent: Some(request_headers::user_agent(
            runtime(caller.data_mut()),
            release,
        )),
        tls_callbacks: handshake::register(&mut caller, client, &layout.address_chars, runtime)?,
        cookies: cookies::register(
            &mut caller,
            client,
            &layout.address_chars,
            &layout.fields,
            runtime,
        )?,
    };
    // Register synchronous exchanges with the same per-client admission and
    // completion tracking as asynchronous exchanges.
    let source = request.upload();
    let wake = Arc::clone(&runtime(caller.data_mut()).stages.ready);
    let tasks = asynchronous::get_or_create(&mut caller, &client)?;
    tasks
        .cleartext
        .http1
        .configure(runtime(caller.data_mut()), release);
    let job = asynchronous::spawn(tasks, wake, Some(request), options)?;
    let result = match job.drive_transfer(&mut caller, runtime)? {
        asynchronous::Completion::Transfer(result) => result,
        asynchronous::Completion::Closed => return Ok((abi::HTTP_CLIENT_CLOSED, None)),
        asynchronous::Completion::Aborted => return Ok((abi::HTTP_CLIENT_ABORTED, None)),
    };
    if matches!(result, Err(TransferError::Transport(Error::Tls(_))))
        && let Some(failure) = job.tls_failure(&mut caller, runtime)
    {
        return Ok((abi::HTTP_TLS_CALLBACK_FAILURE, Some(failure)));
    }
    if result.is_err()
        && let Some(failure) = job.request_callback_failure(&mut caller, runtime)
    {
        return Ok((abi::HTTP_COOKIE_CALLBACK_FAILURE, Some(failure)));
    }
    if result.is_err()
        && let Some(source) = source
        && let Some(failure) = upload::failure(&mut caller, runtime, &source)
    {
        return Ok((abi::HTTP_UPLOAD_FAILURE, Some(failure)));
    }
    finish_transfer(
        &mut caller,
        layout,
        response,
        byte_template,
        mode,
        result,
        Some(runtime),
    )
}

struct RequestLayout {
    original: Rooted<StructRef>,
    uri_object: Rooted<StructRef>,
    uri_text: Rooted<StructRef>,
    address_chars: GuestArray,
    method_text: Rooted<StructRef>,
    fields: GuestArray,
    publisher: Option<Rooted<AnyRef>>,
}

impl RequestLayout {
    fn read<T>(caller: &mut Caller<'_, T>, original: Rooted<StructRef>) -> Result<Self> {
        let uri_object = struct_field(caller, &original, layout::REQUEST_URI)?;
        let uri_text = struct_field(caller, &uri_object, 0)?;
        let address_chars = array_field(&mut *caller, &uri_text, 0)?;
        let metadata = reference_field(&mut *caller, &uri_object, 1)?
            .map(|reference| reference.rooted_array(&mut *caller))
            .transpose()?
            .flatten();
        let address_chars = super::uri::request_address(caller, address_chars, metadata)?;
        Ok(Self {
            original,
            uri_object,
            uri_text,
            address_chars,
            method_text: struct_field(caller, &original, layout::REQUEST_METHOD)?,
            fields: array_field(&mut *caller, &original, layout::REQUEST_HEADERS)?,
            publisher: reference_field(caller, &original, layout::REQUEST_PUBLISHER)?,
        })
    }

    fn decode<T>(
        &self,
        caller: &mut Caller<'_, T>,
        runtime: fn(&mut T) -> &mut super::Runtime,
    ) -> Result<Option<RequestData>> {
        let Some(headers) = request_headers(caller, &self.fields)? else {
            return Ok(None);
        };
        let body = if let Some(publisher) = self.publisher {
            let publisher = publisher
                .rooted_struct(&mut *caller)?
                .context("invalid HTTP body publisher layout")?;
            let kind = upload::kind(caller, publisher)?;
            if matches!(kind, abi::HTTP_UPLOAD_STREAM | abi::HTTP_UPLOAD_FLOW) {
                Some(RequestBody::Stream(upload::register(
                    caller,
                    runtime,
                    publisher,
                    kind == abi::HTTP_UPLOAD_FLOW,
                )?))
            } else {
                let array = array_field(&mut *caller, &publisher, 0)?;
                let offset = publisher
                    .payload_field(&mut *caller, 1)?
                    .i32()
                    .context("invalid HTTP body offset")?;
                let length = publisher
                    .payload_field(&mut *caller, 2)?
                    .i32()
                    .context("invalid HTTP body length")?;
                Some(RequestBody::Bytes(payload(
                    &mut *caller,
                    &array,
                    offset,
                    length,
                )?))
            }
        } else {
            None
        };
        let address = string(caller, &self.address_chars)?;
        let method_chars = array_field(&mut *caller, &self.method_text, 0)?;
        let method = string(caller, &method_chars)?;
        let version = version_field(caller, &self.original, layout::REQUEST_VERSION)?;
        let expect_continue =
            version_field(caller, &self.original, layout::REQUEST_EXPECT_CONTINUE)?;
        Ok(
            RequestData::client(address, &method, headers, body).map(|mut request| {
                request.version = version;
                request.expect_continue = expect_continue;
                request
            }),
        )
    }
}

fn finish_transfer<T>(
    caller: &mut Caller<'_, T>,
    request: RequestLayout,
    response: Rooted<StructRef>,
    byte_template: GuestArray,
    mode: i32,
    result: TransferResult,
    runtime: Option<fn(&mut T) -> &mut super::Runtime>,
) -> Result<(i32, Option<Rooted<StructRef>>)> {
    let Transfer { hops, body } = match result {
        Ok(result) => result,
        Err(error) => {
            if let TransferError::BodyEof(failure) = &error
                && let Some(factory) = body_eof::Failure::factory(caller)?
                && let Some(java) = failure.java(&factory, &mut *caller)?
            {
                return Ok((abi::HTTP_UPLOAD_FAILURE, java.rooted_struct(&mut *caller)?));
            }
            let detail = match &error {
                TransferError::MalformedLocation(location) => Some((
                    abi::HTTP_MALFORMED_LOCATION,
                    Cow::Borrowed(location.as_str()),
                )),
                TransferError::InvalidEndpoint(message) => {
                    Some((abi::HTTP_INVALID_ENDPOINT, Cow::Borrowed(message.as_str())))
                }
                TransferError::Protocol(message) => {
                    Some((abi::HTTP_PROTOCOL_FAILURE, Cow::Borrowed(message.as_str())))
                }
                TransferError::Transport(error) => local_address::bind_message(error)
                    .map(|message| (abi::HTTP_BIND_FAILURE, Cow::Owned(message))),
                TransferError::BodyEof(_)
                | TransferError::CookieCallback { .. }
                | TransferError::MissingAuthority
                | TransferError::MissingLocation
                | TransferError::RetryLimit
                | TransferError::RetryLimitAfterConnect
                | TransferError::Unprocessed { .. }
                | TransferError::Refused { .. }
                | TransferError::RetryLimitAfterNoHead
                | TransferError::UnexpectedContent204
                | TransferError::EarlyUpgrade
                | TransferError::NoResponseHead(_) => None,
            };
            if let Some((status, message)) = detail {
                let chars = char_array(caller, &request.address_chars, message.encode_utf16())?;
                let message = struct_like(caller, &request.uri_text, &[entry(chars)])?;
                return Ok((status, Some(message)));
            }
            return Ok((error_status(error, true), None));
        }
    };
    let RequestLayout {
        original,
        uri_object,
        uri_text,
        address_chars,
        method_text,
        fields,
        publisher,
    } = request;
    let headers_template = struct_field(caller, &response, layout::RESPONSE_HEADERS)?;
    let ssl_session = struct_field(caller, &response, layout::RESPONSE_SSL_SESSION)?;
    let timeout = reference_field(&mut *caller, &original, layout::REQUEST_TIMEOUT)?;
    let last = hops.len() - 1;
    let mut body = Some(body);
    // A redirect chain and an asynchronous result can reach a different
    // image through Optional or CompletableFuture. Those images may only
    // know the HttpResponse interface, so classify each concrete hop here.
    let classifier = runtime.zip(super::array_classes::object_classifier(caller));
    let mut previous = None;
    let mut previous_address = String::new();
    let mut sent = fields;
    let mut views = if last > 0 {
        reference_field(&mut *caller, &original, layout::REQUEST_HEADERS_VIEW)?
            .map(|value| value.rooted_array(&mut *caller))
            .transpose()?
            .flatten()
    } else {
        None
    };
    let mut uri = uri_object;
    for (index, hop) in hops.into_iter().enumerate() {
        let request = if index == 0 {
            original
        } else {
            // URI.resolve can return the previous URI itself. Reuse the guest
            // object, including any derived spelling from an earlier hop.
            if !matches!(hop.request.redirect_view, RedirectView::ReuseBase) {
                // Header pairs and URI component tables both use guest char[][].
                let (text, metadata) = match &hop.request.redirect_view {
                    RedirectView::Derived(view) => (
                        &view.text,
                        entry(super::uri::guest_fields(
                            caller,
                            &address_chars,
                            &fields,
                            &view.fields,
                        )?),
                    ),
                    _ => (&hop.request.address, Val::AnyRef(None)),
                };
                let chars = char_array(caller, &address_chars, text.encode_utf16())?;
                let address = struct_like(caller, &uri_text, &[entry(chars)])?;
                let uri_payload = [structure(address), metadata];
                uri = struct_like(caller, &uri_object, &uri_payload)?;
            }
            let chars = char_array(
                caller,
                &address_chars,
                hop.request.method.as_str().encode_utf16(),
            )?;
            let method = struct_like(caller, &method_text, &[entry(chars)])?;
            if !redirect::same_origin(&previous_address, &hop.request.address) {
                // HttpResponse.request() exposes the redirected user headers.
                // These are distinct from the wire headers: for example, a
                // user-supplied Proxy-Authorization remains visible here even
                // though it must not be transmitted to the origin.
                let mut forwarded = Vec::new();
                for (name, value) in pair_arrays(caller, &sent)? {
                    let key = string(caller, &name)?;
                    if request_headers::forward_header(&key) {
                        forwarded.extend([entry(name), entry(value)]);
                    }
                }
                sent = array(&mut *caller, &sent, &forwarded)?;
                if let Some(cache) = views {
                    let mut slots: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&cache, &mut *caller)?;
                    let header_slot =
                        (layout::REQUEST_HEADERS - layout::REQUEST_PUBLISHER) as usize;
                    let slot = slots
                        .get_mut(header_slot)
                        .context("invalid request views")?;
                    *slot = if !forwarded.is_empty()
                        && let Some(value) = slot.anyref().flatten()
                        && let Some(headers) = value.rooted_struct(&mut *caller)?
                    {
                        structure(request_headers::copy_headers(caller, headers, sent, true)?)
                    } else {
                        Val::AnyRef(None)
                    };
                    views = Some(array(&mut *caller, &cache, &slots)?);
                }
            }
            let publisher = publisher.filter(|_| hop.request.body.is_some());
            let fields = [
                structure(uri),
                structure(method),
                Val::AnyRef(publisher.map(Into::into)),
                entry(sent),
                Val::AnyRef(timeout.map(Into::into)),
                Val::I32(hop.request.version),
                Val::I32(hop.request.expect_continue),
                views.map_or(Val::AnyRef(None), entry),
            ];
            struct_like(caller, &original, &fields)?
        };
        previous_address = hop.request.address;
        let response_body = if index == last {
            let body = body.take().expect("final response body");
            match (mode, body) {
                (abi::HTTP_STREAM, TransferBody::Stream(body)) => {
                    let template = struct_field(caller, &response, layout::RESPONSE_BODY)?;
                    let reference = ExternRef::new(&mut *caller, body)?;
                    structure(struct_like(
                        caller,
                        &template,
                        &[Val::ExternRef(Some(reference.into()))],
                    )?)
                }
                (abi::HTTP_PUBLISH, TransferBody::Publisher(body)) => {
                    let template = struct_field(caller, &response, layout::RESPONSE_BODY)?;
                    let reference = ExternRef::new(&mut *caller, body)?;
                    structure(struct_like(
                        caller,
                        &template,
                        &[Val::ExternRef(Some(reference.into()))],
                    )?)
                }
                (abi::HTTP_TEXT, TransferBody::Buffered(body)) => {
                    let chars = char_array(
                        caller,
                        &address_chars,
                        decode(&hop.headers, &body, hop.release)?,
                    )?;
                    structure(struct_like(caller, &uri_text, &[entry(chars)])?)
                }
                (abi::HTTP_BYTES, TransferBody::Buffered(body)) => {
                    entry(bytes_array(&mut *caller, &byte_template, &body)?)
                }
                _ => Val::AnyRef(None),
            }
        } else {
            Val::AnyRef(None)
        };
        let received = decoded_header_arrays(
            caller,
            &fields,
            &address_chars,
            &hop.headers,
            hop.header_text,
        )?;
        let header_fields = [entry(received), Val::AnyRef(None)];
        let headers = struct_like(caller, &headers_template, &header_fields)?;
        let session = match hop.session {
            Some(session) => structure(super::crypto::session::guest(
                caller,
                session,
                &ssl_session,
                &uri_text,
                &address_chars,
                runtime,
                false,
            )?),
            _ => Val::AnyRef(None),
        };
        let fields = [
            Val::I32(i32::from(hop.status)),
            response_body,
            structure(request),
            structure(headers),
            Val::AnyRef(previous.map(|response: Rooted<StructRef>| response.to_anyref()).map(Into::into)),
            session,
            Val::I32(hop.version),
            Val::I64(hop.label.map_or(0, ConnectionLabel::token)),
        ];
        let hop = struct_like(caller, &response, &fields)?;
        if let Some((state, classify)) = classifier {
            super::array_classes::record_transfer(caller, state, classify, &structure(hop))?;
        }
        previous = Some(hop);
    }
    Ok((0, previous))
}

fn check_mode(mode: i32) -> Result<()> {
    ensure!(
        matches!(
            mode,
            abi::HTTP_TEXT
                | abi::HTTP_BYTES
                | abi::HTTP_DISCARD
                | abi::HTTP_STREAM
                | abi::HTTP_PUBLISH
        ),
        "invalid HTTP body mode"
    );
    Ok(())
}

fn decode_policy(encoded: i32) -> Result<(i32, i32)> {
    let features = encoded
        & (abi::HTTP_ENFORCE_RETRY_LIMIT
            | abi::HTTP_ENFORCE_INTERIM_LIMIT
            | abi::HTTP_REPLAY_EMPTY_HEAD
            | abi::HTTP_OBSERVE_CHUNK_CONTROL
            | abi::HTTP_RETRY_CONNECT
            | abi::HTTP_RETRY_UNPROCESSED
            | abi::HTTP_REPORT_EARLY_UPGRADE);
    let policy = encoded & !features;
    ensure!(
        matches!(
            policy,
            abi::HTTP_REDIRECT_NEVER | abi::HTTP_REDIRECT_ALWAYS | abi::HTTP_REDIRECT_NORMAL
        ),
        "invalid HTTP redirect policy"
    );
    Ok((policy, features))
}

#[derive(Clone)]
struct RequestData {
    address: String,
    redirect_view: RedirectView,
    target_form: TargetForm,
    uri: Uri,
    method: Method,
    headers: HeaderMap,
    body: Option<RequestBody>,
    version: i32,
    expect_continue: i32,
}

#[derive(Clone)]
enum RequestBody {
    Bytes(Bytes),
    Stream(Arc<upload::Source>),
    UrlStream(Arc<url_connection::Source>),
}

impl RequestData {
    fn client(
        address: String,
        method: &str,
        headers: HeaderMap,
        body: Option<RequestBody>,
    ) -> Option<Self> {
        let uri = client_uri(&address)?;
        Self::from_transport(address, uri, method, headers, body)
    }

    fn new(
        address: String,
        method: &str,
        headers: HeaderMap,
        body: Option<RequestBody>,
    ) -> Option<Self> {
        let uri = uri(&address)?;
        Self::from_transport(address, (uri, TargetForm::default()), method, headers, body)
    }

    fn from_transport(
        address: String,
        (uri, target_form): (Uri, TargetForm),
        method: &str,
        headers: HeaderMap,
        body: Option<RequestBody>,
    ) -> Option<Self> {
        let method = method.parse::<Method>().ok()?;
        (method != Method::CONNECT).then_some(Self {
            address,
            redirect_view: RedirectView::Address,
            target_form,
            uri,
            method,
            headers,
            body,
            version: abi::HTTP_VERSION_UNSPECIFIED,
            expect_continue: abi::HTTP_EXPECT_DISABLED,
        })
    }

    fn upload(&self) -> Option<Arc<upload::Source>> {
        match &self.body {
            Some(RequestBody::Stream(source)) => Some(Arc::clone(source)),
            _ => None,
        }
    }

    fn prefers_http2(&self, fallback: i32) -> bool {
        let version = if self.version == abi::HTTP_VERSION_UNSPECIFIED {
            fallback
        } else {
            self.version
        };
        version == abi::HTTP_VERSION_2
    }

    async fn outgoing(
        &self,
        release: i32,
        user_agent: Option<&HeaderValue>,
    ) -> std::result::Result<(Request<WasiBody>, Option<upload::Lease>), Error> {
        let full = |bytes| {
            Full::new(bytes)
                .map_err(|never| -> Error { match never {} })
                .boxed_unsync()
        };
        let (body, upload, length) = match &self.body {
            Some(RequestBody::Stream(source)) => {
                let (body, lease, length) = source.body().await?;
                (body, Some(lease), length)
            }
            Some(RequestBody::Bytes(bytes)) => {
                (full(bytes.clone()), None, Some(bytes.len() as u64))
            }
            Some(RequestBody::UrlStream(source)) => {
                let (body, length) = source.body()?;
                (body, None, length)
            }
            None => (full(Bytes::new()), None, None),
        };
        let mut request = Request::new(body);
        *request.method_mut() = self.method.clone();
        *request.uri_mut() = self.uri.clone();
        *request.headers_mut() = self.headers.clone();
        request
            .extensions_mut()
            .insert(request_headers::ArchiveRequest {
                empty_http1_length: release == 11 && self.body.is_none(),
                explicit_length: self.headers.contains_key(header::CONTENT_LENGTH),
                target_form: self.target_form,
            });
        if let Some(user_agent) = user_agent {
            request
                .headers_mut()
                .entry(header::USER_AGENT)
                .or_insert_with(|| user_agent.clone());
        }
        if let Some(length) = length {
            request
                .headers_mut()
                .entry(header::CONTENT_LENGTH)
                .or_insert_with(|| HeaderValue::from(length));
        }
        if self.expect_continue != abi::HTTP_EXPECT_DISABLED {
            request = continue_upload::install(
                request,
                self.expect_continue == abi::HTTP_EXPECT_FALLBACK,
            );
        }
        Ok((request, upload))
    }
}

struct Transfer {
    hops: Vec<Hop>,
    body: TransferBody,
}

type TransferResult = std::result::Result<Transfer, TransferError>;

enum TransferError {
    Transport(Error),
    BodyEof(body_eof::Failure),
    CookieCallback { response_io: bool },
    MissingLocation,
    MissingAuthority,
    InvalidEndpoint(String),
    MalformedLocation(String),
    RetryLimit,
    RetryLimitAfterNoHead,
    RetryLimitAfterConnect,
    Unprocessed { retry_limit: bool },
    Refused { closed_channel: bool },
    NoResponseHead(expect::Closure),
    Protocol(String),
    EarlyUpgrade,
    UnexpectedContent204,
}

impl From<redirect::Failure> for TransferError {
    fn from(error: redirect::Failure) -> Self {
        match error {
            redirect::Failure::MalformedLocation(location) => Self::MalformedLocation(location),
            redirect::Failure::MissingAuthority => Self::MissingAuthority,
            redirect::Failure::InvalidEndpoint(message) => Self::InvalidEndpoint(message),
            redirect::Failure::MissingLocation => Self::MissingLocation,
            redirect::Failure::Invalid(error) => Self::Transport(error),
        }
    }
}

impl From<Error> for TransferError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

impl From<cookies::DispatchFailure> for TransferError {
    fn from(error: cookies::DispatchFailure) -> Self {
        match error {
            cookies::DispatchFailure::Closed => Self::Transport(Error::HttpProtocolError),
            cookies::DispatchFailure::Callback { response_io } => {
                Self::CookieCallback { response_io }
            }
        }
    }
}

enum TransferBody {
    NoBody,
    Buffered(Vec<u8>),
    Stream(Arc<IncomingBody>),
    Publisher(Arc<response::Publisher>),
}

#[derive(Clone, Copy, Default)]
enum HeaderText {
    #[default]
    Latin1,
    SignedByte,
}

impl HeaderText {
    fn decode(self, byte: u8) -> char {
        match self {
            Self::Latin1 => char::from(byte),
            // Java 11's HTTP/1.1 parser widens a signed byte to a Java char.
            Self::SignedByte => char::from_u32(byte as i8 as u16 as u32).unwrap(),
        }
    }
}

struct Hop {
    release: i32,
    header_text: HeaderText,
    request: RequestData,
    status: u16,
    headers: HeaderMap,
    session: Option<Session>,
    version: i32,
    label: Option<ConnectionLabel>,
    response_head: Option<http_tls::ResponseHead>,
    peer: Option<std::net::IpAddr>,
}

const DEFAULT_HEADER_LIMIT: usize = 384 * 1024;

fn header_limit(runtime: &mut super::Runtime, release: i32) -> usize {
    *runtime.http_header_limit.get_or_insert_with(|| {
        runtime
            .properties
            .get("jdk.http.maxHeaderSize")
            .and_then(|text| proxy::decode_number(text, release))
            .map_or(DEFAULT_HEADER_LIMIT, |value| value.max(0) as usize)
    })
}

fn h2_receive_settings(
    runtime: &super::Runtime,
    release: i32,
    push_handler: bool,
) -> ReceiveSettings {
    const KIB: u32 = 1024;
    const MIB: u32 = KIB * KIB;
    const FRAME_MIN: u32 = 16 * KIB;
    const WINDOW_MAX: u32 = i32::MAX as u32;
    let setting = |name: &str, min, max, default| {
        runtime
            .properties
            .get(name)
            .and_then(|value| proxy::decode_number(value, release))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (min..=max).contains(value))
            .unwrap_or(default)
    };
    let stream_window = setting("jdk.httpclient.windowsize", FRAME_MIN, WINDOW_MAX, 16 * MIB);
    // Our 21.0.2 reference predates the push defaults backported to
    // the supported 11 and 17 updates. Its minimum stream count is one.
    let legacy_push = release == 21;
    let enable_push = setting(
        "jdk.httpclient.enablepush",
        0,
        1,
        u32::from(legacy_push || push_handler),
    ) != 0;
    ReceiveSettings {
        idle_timeout: None,
        header_table_size: setting(
            "jdk.httpclient.hpack.maxheadertablesize",
            0,
            WINDOW_MAX,
            16 * KIB,
        ),
        enable_push,
        max_streams: setting(
            "jdk.httpclient.maxstreams",
            u32::from(legacy_push),
            WINDOW_MAX,
            if enable_push || legacy_push { 100 } else { 0 },
        ),
        stream_window,
        connection_window: setting(
            "jdk.httpclient.connectionWindowSize",
            stream_window.max(65535),
            WINDOW_MAX,
            stream_window.max(32 * MIB),
        ),
        frame_size: setting(
            "jdk.httpclient.maxframesize",
            FRAME_MIN,
            16 * MIB - 1,
            FRAME_MIN,
        ),
    }
}

#[derive(Clone, Copy)]
enum Replay {
    Disabled,
    GetAndHead,
    AllMethods,
}

impl Replay {
    fn policy(features: i32, runtime: Option<&mut super::Runtime>) -> Self {
        if features & abi::HTTP_REPLAY_EMPTY_HEAD == 0 {
            return Self::Disabled;
        }
        // MultiExchange captures the property once, across clients and sends.
        if runtime.is_some_and(|runtime| {
            *runtime.http_retry_all_methods.get_or_insert_with(|| {
                runtime
                    .properties
                    .get("jdk.httpclient.enableAllMethodRetry")
                    .is_some_and(|value| value.is_empty() || value.eq_ignore_ascii_case("true"))
            })
        }) {
            Self::AllMethods
        } else {
            Self::GetAndHead
        }
    }

    fn permits(self, method: &Method) -> bool {
        match self {
            Self::Disabled => false,
            Self::GetAndHead => matches!(*method, Method::GET | Method::HEAD),
            Self::AllMethods => true,
        }
    }
}

fn connect_policy(features: i32, runtime: Option<&mut super::Runtime>) -> Option<bool> {
    (features & abi::HTTP_RETRY_CONNECT != 0).then(|| {
        runtime.is_none_or(|runtime| {
            *runtime.http_retry_connect.get_or_insert_with(|| {
                !runtime
                    .properties
                    .get("jdk.httpclient.disableRetryConnect")
                    .is_some_and(|value| value.is_empty() || value.eq_ignore_ascii_case("true"))
            })
        })
    })
}

struct TransferOptions {
    push: Option<h2_exchange::PushHandler>,
    mode: i32,
    release: i32,
    request_timeout: i64,
    connect_timeout: i64,
    redirect: i32,
    retry_limit: Option<usize>,
    replay: Replay,
    retry_connect: Option<bool>,
    retry_unprocessed: bool,
    report_early_upgrade: bool,
    observe_chunk_control: bool,
    interim_limit: u32,
    header_limit: usize,
    receive_settings: Option<ReceiveSettings>,
    version: i32,
    tls: ClientTls,
    socket_options: Option<SocketOptions>,
    user_agent: Option<HeaderValue>,
    tls_callbacks: Option<Arc<handshake::Source>>,
    cookies: Option<Arc<cookies::Source>>,
    legacy: Option<url_input::Legacy>,
}

async fn transfer(
    mut request: RequestData,
    settings: TransferOptions,
    owner: Option<&Arc<ClientTasks>>,
    progress: Option<&expect::Exchange>,
) -> TransferResult {
    let TransferOptions {
        push,
        mode,
        release,
        request_timeout,
        connect_timeout,
        redirect,
        retry_limit,
        replay,
        retry_connect,
        retry_unprocessed,
        report_early_upgrade,
        observe_chunk_control,
        interim_limit,
        header_limit,
        receive_settings,
        version,
        tls,
        socket_options,
        user_agent,
        tls_callbacks,
        cookies,
        mut legacy,
    } = settings;
    let request_timeout =
        (request_timeout > 0).then(|| Duration::from_nanos(request_timeout as u64));
    let options = RequestOptions {
        connect_timeout: (connect_timeout > 0)
            .then(|| Duration::from_nanos(connect_timeout as u64)),
        ..RequestOptions::default()
    };
    let proxy = if let Some(source) = &cookies {
        source.proxy(&request.address).await?
    } else {
        None
    };
    if retry_limit == Some(0) {
        return Err(TransferError::RetryLimit);
    }
    let redirect_limit = retry_limit.unwrap_or(redirect::DEFAULT_ATTEMPTS);
    let redirect_first = retry_limit.is_some() && release >= 21;
    let callbacks = owner.zip(cookies.as_deref());
    let mut authentication =
        callbacks
            .filter(|(_, source)| source.authenticates())
            .map(|(client, source)| {
                authentication::Exchange::new(&client.authentication, source, None)
            });
    let mut proxy_authentication = callbacks
        .zip(proxy.as_ref())
        .filter(|((_, source), _)| source.proxy_authenticates())
        .map(|((client, source), proxy)| {
            authentication::Exchange::new(&client.proxy_authentication, source, Some(proxy))
        });
    let mut hops = Vec::new();
    let mut redirects = 1;
    let mut attempts = 0;
    let mut replayed = false;
    let mut cookie_replayed = false;
    let mut exhausted = TransferError::RetryLimit;
    let mut connect_started = None;
    let mut filtered_headers: Option<HeaderMap> = None;
    loop {
        if retry_limit.is_some_and(|limit| attempts >= limit) {
            return Err(exhausted);
        }
        attempts += 1;
        let deadline = request_timeout.map(|duration| tokio::time::Instant::now() + duration);
        let retry_cookie_response = cookies.as_ref().is_some_and(|source| {
            !cookie_replayed
                && source.replays_legacy_response(&request.method)
                && !matches!(request.body, Some(RequestBody::UrlStream(_)))
        });
        let head = (!matches!(replay, Replay::Disabled)).then(expect::Attempt::default);
        let exchange = async {
            let cookie_headers = if let Some(source) = &cookies
                && filtered_headers.is_none()
                && legacy.is_none()
            {
                Some(
                    source
                        .dispatch(&request.address, &request.headers, None, None)
                        .await?,
                )
            } else {
                None
            };
            // HttpClient accepts these ports at build time. Check each
            // exchange after the request filters and before starting upload.
            let port = request.target_form.port;
            if port > i32::from(u16::MAX) {
                return Err(TransferError::InvalidEndpoint(format!(
                    "port out of range:{port}"
                )));
            }
            crate::runtime_cli::network::check_http_target(&request.uri)?;
            let (mut outgoing, mut upload) = request.outgoing(release, user_agent.as_ref()).await?;
            let cookie_headers = if let Some(source) = &cookies
                && filtered_headers.is_none()
                && legacy.is_some()
            {
                Some(
                    source
                        .dispatch(&request.address, outgoing.headers(), None, None)
                        .await?,
                )
            } else {
                cookie_headers
            };
            if let Some(handler) = &push {
                outgoing.extensions_mut().insert(handler.clone());
            }
            let informational = (interim_limit > 0).then(|| interim::Tracker::new(interim_limit));
            if let Some(tracker) = &informational {
                tracker.install(
                    &mut outgoing,
                    request.expect_continue == abi::HTTP_EXPECT_DISABLED,
                );
            }
            if let Some(socket_options) = socket_options {
                outgoing.extensions_mut().insert(socket_options);
            }
            let continued = outgoing
                .extensions()
                .get::<continue_upload::Permit>()
                .cloned();
            let tunnel = outgoing.uri().scheme_str() == Some("https");
            if let Some(headers) = &filtered_headers {
                *outgoing.headers_mut() = headers.clone();
            } else {
                if let Some((cookie_headers, source)) =
                    cookie_headers.as_ref().zip(cookies.as_ref())
                {
                    source.apply(outgoing.headers_mut(), cookie_headers);
                }
                if let Some(authentication) = &mut authentication {
                    authentication.apply(&request, outgoing.headers_mut());
                }
                if let Some(authentication) = &mut proxy_authentication {
                    authentication.apply(&request, outgoing.headers_mut());
                } else if let Some(source) = &cookies
                    && source.authenticates()
                    && (12..24).contains(&source.authentication_release())
                {
                    outgoing.headers_mut().remove(header::PROXY_AUTHORIZATION);
                }
                if let Some((_, source)) = proxy.as_ref().zip(cookies.as_deref()) {
                    outgoing.headers_mut().retain(|name, value| {
                        name != &header::PROXY_AUTHORIZATION
                            || source.proxy_rules().allows(tunnel, value.as_bytes())
                    });
                } else {
                    outgoing
                        .headers_mut()
                        .retain(|name, _| !name.as_str().starts_with("proxy-"));
                }
                if !matches!(replay, Replay::Disabled) || retry_cookie_response {
                    filtered_headers = Some(outgoing.headers().clone());
                }
            }
            if let Some(progress) = progress {
                outgoing.extensions_mut().insert(progress.clone());
            }
            let response_limit = http_tls::header_size::Limit::new(header_limit);
            if let Some(limit) = &response_limit {
                outgoing.extensions_mut().insert(limit.clone());
            }
            if let Some(mut receive_settings) = receive_settings {
                receive_settings.idle_timeout =
                    owner.and_then(|client| client.cleartext.http1.h2_timeout());
                outgoing.extensions_mut().insert(receive_settings);
            }
            if let Some(head) = &head {
                outgoing.extensions_mut().insert(head.clone());
            }
            let head_request = request.method.as_str().eq_ignore_ascii_case("HEAD");
            if observe_chunk_control && !head_request {
                outgoing
                    .extensions_mut()
                    .insert(http_tls::chunk_control::Recording::default());
            }
            let mut prefer_http2 = request.prefers_http2(version);
            let mut read_timeout = None;
            let mut peer = None;
            // A TCP retry shares the original connect timeout. A new HTTP
            // exchange after a response or a premature EOF gets a fresh one.
            let mut options = options;
            if let Some(timeout) = options.connect_timeout {
                let start = connect_started.get_or_insert_with(tokio::time::Instant::now);
                options.connect_timeout = Some(
                    timeout
                        .checked_sub(start.elapsed())
                        .ok_or(Error::ConnectionTimeout)?,
                );
            }
            let transport = async {
                let response = if let Some(legacy) = &mut legacy {
                    // Keep proxy credentials out of origin requests, TLS
                    // tunnels, cookie callbacks and redirect history.
                    if legacy.proxy.is_some()
                        && outgoing.uri().scheme_str() == Some("http")
                        && let Some(value) = &legacy.proxy_header
                    {
                        outgoing
                            .headers_mut()
                            .insert(header::PROXY_AUTHORIZATION, value.clone());
                    }
                    let connection = match legacy.prepared.take() {
                        Some(connection) => connection,
                        None => {
                            match http_tls::legacy::Connection::connect(
                                outgoing.uri(),
                                legacy.timeouts,
                                legacy.proxy.as_deref(),
                                legacy.proxy_header.clone(),
                                legacy.tls.as_deref(),
                            )
                            .await?
                            {
                                http_tls::legacy::Attempt::Connected(connection) => connection,
                                http_tls::legacy::Attempt::Challenge(_, _)
                                | http_tls::legacy::Attempt::SocksPassword(_) => {
                                    return Err(Error::HttpProtocolError);
                                }
                            }
                        }
                    };
                    read_timeout = connection.read_timeout();
                    peer = connection.peer();
                    let (response, driver, session) =
                        connection.send(outgoing, legacy.read_gate.clone()).await?;
                    (response, Some(driver), session)
                } else if (proxy.is_some() || tunnel)
                    && let Some(client) = owner
                    && let Some(socket) = client.cleartext.http1.route(
                        &mut outgoing,
                        proxy.as_ref(),
                        &tls,
                        &mut prefer_http2,
                    )?
                {
                    let session = socket.session.clone();
                    let response = socket.exchange(outgoing, options).await?;
                    (response, None, session)
                } else if let Some(proxy) = &proxy {
                    http_tls::send_proxy(
                        outgoing,
                        proxy,
                        options,
                        &tls,
                        prefer_http2,
                        tls_callbacks.as_deref(),
                    )
                    .await?
                } else if outgoing.uri().scheme_str() == Some("https") {
                    let (response, connection, session) = http_tls::send(
                        outgoing,
                        options,
                        &tls,
                        prefer_http2,
                        owner.map(|client| &client.https),
                        tls_callbacks.as_deref(),
                    )
                    .await?;
                    (response, connection, Some(session))
                } else if prefer_http2 || owner.is_some() {
                    let (response, connection) = cleartext::send(
                        outgoing,
                        options,
                        owner.map(|client| &client.cleartext),
                        prefer_http2,
                    )
                    .await?;
                    (response, connection, None)
                } else {
                    let (response, connection) =
                        http_tls::send_cleartext(outgoing, options).await?;
                    (response, Some(connection), None)
                };
                Ok::<_, Error>(response)
            };
            let result = match informational {
                Some(tracker) => tracker.await_head(transport).await,
                None => transport.await.map_err(TransferError::from),
            };
            if let Some(message) = response_limit
                .as_ref()
                .and_then(http_tls::header_size::Limit::failure)
            {
                return Err(TransferError::Protocol(message));
            }
            let (response, connection, session) = result.map_err(|error| {
                if report_early_upgrade
                    && matches!(&error, TransferError::Transport(Error::HttpUpgradeFailed))
                    && continued
                        .as_ref()
                        .is_some_and(continue_upload::Permit::skip_if_waiting)
                {
                    return TransferError::EarlyUpgrade;
                }
                if let TransferError::Transport(Error::Hyper(failure)) = &error
                    && !failure.is_user()
                    && !failure.is_parse()
                    && let Some(closure) = head.as_ref().and_then(expect::Attempt::closure)
                {
                    return TransferError::NoResponseHead(closure);
                }
                error
            })?;
            let rejected_expectation = continued
                .as_ref()
                .is_some_and(continue_upload::Permit::skip_if_waiting);
            // A negotiated h2c upgrade has already been consumed by the
            // transport. WebSockets use a separate exchange. OpenJDK exposes
            // an early 101 as the rejection of an outstanding Expect header.
            if legacy.is_none()
                && !rejected_expectation
                && response.status() == hyper::StatusCode::SWITCHING_PROTOCOLS
            {
                return Err(TransferError::Protocol(
                    "Unexpected 101 response, when not upgrading".into(),
                ));
            }
            let connection = if response.version() == Version::HTTP_2 {
                connection.map(|driver| {
                    let lease = upload.take();
                    let driver: Driver = Box::pin(async move {
                        let _lease = lease;
                        driver.await
                    });
                    driver
                })
            } else {
                connection
            };
            drop(upload);
            let connection = connection.map(runtime::spawn);
            let (mut parts, stream) = response.into_parts();
            // Http1HeaderParser converts HT to SP before exposing fields to
            // HttpClient. HTTP/2 and URLConnection use different parsers.
            if legacy.is_none() && parts.version != Version::HTTP_2 {
                for value in parts.headers.values_mut() {
                    if value.as_bytes().contains(&b'\t') {
                        let mut bytes = value.as_bytes().to_vec();
                        for byte in &mut bytes {
                            if *byte == b'\t' {
                                *byte = b' ';
                            }
                        }
                        let sensitive = value.is_sensitive();
                        *value = HeaderValue::from_bytes(&bytes).expect("HT replaced with SP");
                        value.set_sensitive(sensitive);
                    }
                }
            }
            let header_text =
                if release == 11 && parts.version != Version::HTTP_2 && legacy.is_none() {
                    HeaderText::SignedByte
                } else {
                    HeaderText::Latin1
                };
            if let Some(source) = &cookies {
                source
                    .dispatch(
                        &request.address,
                        &parts.headers,
                        Some(header_text),
                        parts.extensions.get::<http_tls::ResponseHead>(),
                    )
                    .await?;
            }
            let status = parts.status.as_u16();
            let negotiated_version = match parts.version {
                Version::HTTP_2 => abi::HTTP_VERSION_2,
                _ => abi::HTTP_VERSION_1_1,
            };
            let tunnel_challenge = parts
                .extensions
                .get::<http_tls::TunnelChallenge>()
                .is_some();
            let redirect_request = || {
                redirect::next(
                    &request,
                    status,
                    &parts.headers,
                    header_text,
                    release,
                    redirect,
                    legacy.as_ref().is_some_and(|url| {
                        url.strict_post.load(std::sync::atomic::Ordering::Relaxed)
                    }),
                    redirects,
                    redirect_limit,
                )
            };
            // Newer JDKs process redirect responses before authentication.
            // A followed redirect must not commit its provisional credentials.
            let mut next = if redirect_first {
                redirect_request()?
            } else {
                None
            };
            let mut retry = false;
            if next.is_none() {
                if let Some(authentication) = &mut proxy_authentication {
                    if !tunnel || tunnel_challenge {
                        retry = authentication
                            .response(&request, status, &parts.headers)
                            .await?;
                    } else {
                        // The proxy already accepted CONNECT. A 407 carrying an
                        // origin's TLS session must never trigger proxy authentication.
                        authentication.accept();
                    }
                }
                if !retry
                    && !tunnel_challenge
                    && let Some(authentication) = &mut authentication
                {
                    retry = authentication
                        .response(&request, status, &parts.headers)
                        .await?;
                }
                if retry {
                    next = Some(request.clone());
                } else if !redirect_first {
                    next = redirect_request()?;
                }
            }
            // MultiExchange checks the final response after response filters
            // and before dispatching the application's BodyHandler.
            if legacy.is_none() && invalid_no_content(parts.status, &parts.headers) {
                return Err(TransferError::UnexpectedContent204);
            }
            // Http1Response treats HEAD case-insensitively. Hyper recognizes
            // only exact HEAD. Keep the original method on the wire and drop
            // an unread variant's transport so it cannot enter the idle pool.
            let stream = if legacy.is_none()
                && negotiated_version == abi::HTTP_VERSION_1_1
                && request.method != Method::HEAD
                && head_request
            {
                drop(stream);
                http_body_util::Empty::<Bytes>::new()
                    .map_err(|never| -> Error { match never {} })
                    .boxed_unsync()
            } else {
                stream
            };
            let framing = if negotiated_version == abi::HTTP_VERSION_1_1 && legacy.is_none() {
                body_eof::Framing::headers(
                    &parts.headers,
                    parts
                        .extensions
                        .remove::<http_tls::chunk_control::Recording>(),
                    release,
                )
            } else if negotiated_version == abi::HTTP_VERSION_2 {
                body_eof::Framing::Http2 {
                    // Java 21 resets the stream without forwarding the reset
                    // cause to a closed response InputStream. Java 25 does.
                    stream: parts
                        .extensions
                        .get::<h2::StreamId>()
                        .filter(|_| release >= 25)
                        .map(|id| id.as_u32()),
                    retry_unprocessed,
                }
            } else {
                body_eof::Framing::default()
            };
            let hop = Hop {
                release,
                header_text,
                request: request.clone(),
                status,
                headers: parts.headers,
                session,
                version: negotiated_version,
                label: parts.extensions.get::<ConnectionLabel>().copied(),
                response_head: parts.extensions.remove::<http_tls::ResponseHead>(),
                peer,
            };
            let transport = next.is_none().then(|| {
                IncomingTransport::new(stream, connection)
                    .with_read_timeout(read_timeout)
                    .with_framing(framing)
            });
            Ok::<_, TransferError>((hop, next, transport, retry))
        };
        let result = if let Some(deadline) = deadline {
            tokio::time::timeout_at(deadline, exchange)
                .await
                .map_err(|_| {
                    if head.as_ref().is_some_and(expect::Attempt::connecting) {
                        Error::ConnectionTimeout
                    } else {
                        Error::HttpResponseTimeout
                    }
                })?
        } else {
            exchange.await
        };
        let (hop, next, transport, retry) = match result {
            Err(TransferError::CookieCallback { response_io: true }) if retry_cookie_response => {
                // Replaying the same wire request is not a redirect or an
                // authentication challenge. Do not spend another URL attempt.
                if legacy.is_some() {
                    attempts -= 1;
                }
                cookie_replayed = true;
                continue;
            }
            Err(TransferError::Transport(Error::Connect(error)))
                if retry_connect.is_some()
                    && error.kind() == std::io::ErrorKind::ConnectionRefused =>
            {
                // No request bytes were sent. This retry is independent of
                // method idempotency but shares MultiExchange's retry budget.
                let enabled = retry_connect == Some(true);
                if enabled && !replayed {
                    replayed = true;
                    exhausted = TransferError::RetryLimitAfterConnect;
                    continue;
                }
                return Err(TransferError::Refused {
                    closed_channel: enabled && release >= 17,
                });
            }
            Err(TransferError::NoResponseHead(expect::Closure::NoResponse))
                if !replayed && replay.permits(&request.method) =>
            {
                // Repeat the filtered request on a fresh connection. A redirect
                // or authentication response establishes a new logical request.
                replayed = true;
                exhausted = TransferError::RetryLimitAfterNoHead;
                connect_started = None;
                continue;
            }
            Err(TransferError::Transport(Error::HttpResponseIncomplete)) if retry_unprocessed => {
                // The peer rejected this stream before processing the request, so all
                // methods can retry. The pool keeps a reset stream's connection and
                // moves to a new one when the peer has sent GOAWAY.
                if replayed {
                    return Err(TransferError::Unprocessed { retry_limit: false });
                }
                replayed = true;
                exhausted = TransferError::Unprocessed { retry_limit: true };
                connect_started = None;
                continue;
            }
            result => result?,
        };
        // Only HttpClient exposes previousResponse(). Legacy URL connections
        // retain their latest redirect independently of the response stream.
        if legacy.is_none() || next.is_none() {
            hops.push(hop);
        }
        match next {
            Some(mut next) => {
                connect_started = None;
                replayed = false;
                cookie_replayed = false;
                filtered_headers = None;
                if !retry {
                    if let Some(url) = &legacy {
                        url.redirects.record(redirects, &next);
                    }
                    redirects += 1;
                    if legacy.is_some()
                        && request.method == Method::POST
                        && next.method == Method::GET
                        && let Some(source) = &cookies
                    {
                        if redirect::same_url_destination(&request.uri, &next.uri) {
                            for name in [header::COOKIE, header::HeaderName::from_static("cookie2")]
                            {
                                if let Some(value) = request.headers.get_all(&name).iter().last() {
                                    next.headers.insert(name, value.clone());
                                }
                            }
                        }
                        // The redirected GET has a fresh request header list.
                        // Java refreshes cookies on redirect and again when writing it.
                        source
                            .dispatch(&next.address, &next.headers, None, None)
                            .await?;
                    }
                    if let Some(authentication) = &mut authentication {
                        authentication.redirect();
                    }
                }
                request = next;
            }
            None => {
                let body = finish_body(mode, transport, owner);
                // Old host imports have no Java release and time buffered bodies as well.
                let body = if let Some(deadline) = deadline.filter(|_| release == 0) {
                    tokio::time::timeout_at(deadline, body)
                        .await
                        .map_err(|_| Error::HttpResponseTimeout)??
                } else {
                    body.await?
                };
                return Ok(Transfer { hops, body });
            }
        }
    }
}

fn invalid_no_content(status: hyper::StatusCode, headers: &HeaderMap) -> bool {
    status == hyper::StatusCode::NO_CONTENT
        && (headers.contains_key(header::TRANSFER_ENCODING)
            || headers.get(header::CONTENT_LENGTH).is_some_and(|value| {
                value
                    .to_str()
                    .ok()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    != Some(0)
            }))
}

async fn finish_body(
    mode: i32,
    transport: Option<IncomingTransport>,
    owner: Option<&Arc<ClientTasks>>,
) -> std::result::Result<TransferBody, TransferError> {
    let Some(mut transport) = transport else {
        return Ok(TransferBody::NoBody);
    };
    if matches!(mode, abi::HTTP_STREAM | abi::HTTP_PUBLISH) {
        let owner = owner.ok_or(Error::HttpProtocolError)?;
        return if mode == abi::HTTP_PUBLISH {
            Ok(TransferBody::Publisher(owner.publisher(transport)?))
        } else {
            Ok(TransferBody::Stream(owner.stream(transport)?))
        };
    }
    let mut body = Vec::new();
    loop {
        let chunk = match transport.next_data().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(BodyReadError::Transport(error)) => return Err(TransferError::Transport(error)),
            Err(BodyReadError::Java(failure)) => return Err(TransferError::BodyEof(failure)),
        };
        if mode != abi::HTTP_DISCARD {
            if chunk.len() > i32::MAX as usize - body.len()
                || body.try_reserve(chunk.len()).is_err()
            {
                return Err(
                    Error::HttpResponseBodySize(Some((body.len() + chunk.len()) as u64)).into(),
                );
            }
            body.extend_from_slice(&chunk);
        }
    }
    Ok(TransferBody::Buffered(body))
}

fn error_status(error: TransferError, ssl_exception: bool) -> i32 {
    match error {
        TransferError::MissingLocation => abi::HTTP_MISSING_LOCATION,
        TransferError::MissingAuthority => abi::HTTP_MISSING_REDIRECT_AUTHORITY,
        TransferError::RetryLimit => abi::HTTP_RETRY_LIMIT,
        TransferError::RetryLimitAfterConnect => abi::HTTP_CONNECT_RETRY_LIMIT,
        TransferError::Unprocessed { retry_limit: false } => abi::HTTP_UNPROCESSED,
        TransferError::Unprocessed { retry_limit: true } => abi::HTTP_UNPROCESSED_RETRY_LIMIT,
        TransferError::Refused {
            closed_channel: true,
        } => abi::HTTP_CONNECT_CLOSED,
        TransferError::Refused {
            closed_channel: false,
        } => abi::HTTP_CONNECT_REFUSED,
        TransferError::RetryLimitAfterNoHead => abi::HTTP_NO_HEAD_RETRY_LIMIT,
        TransferError::NoResponseHead(_) => abi::HTTP_NO_RESPONSE_HEAD,
        TransferError::Protocol(_) => abi::HTTP_PROTOCOL_FAILURE,
        TransferError::EarlyUpgrade => abi::HTTP_EARLY_UPGRADE,
        TransferError::UnexpectedContent204 => abi::HTTP_UNEXPECTED_CONTENT_204,
        TransferError::Transport(Error::Tls(_)) if ssl_exception => abi::HTTP_TLS_FAILURE,
        TransferError::Transport(Error::ConnectionTimeout) => abi::HTTP_CONNECT_TIMEOUT,
        TransferError::Transport(Error::ConnectionReadTimeout | Error::HttpResponseTimeout) => {
            abi::HTTP_TIMEOUT
        }
        _ => abi::HTTP_IO_ERROR,
    }
}

fn client_version<T>(caller: &mut Caller<'_, T>, client: &Rooted<StructRef>) -> Result<i32> {
    version_field(caller, client, layout::CLIENT_VERSION)
}

fn client_release<T>(caller: &mut Caller<'_, T>, client: &Rooted<StructRef>) -> Result<i32> {
    version_field(caller, client, layout::CLIENT_AUTH_RELEASE)
}

fn version_field<T>(
    caller: &mut Caller<'_, T>,
    object: &Rooted<StructRef>,
    field: u32,
) -> Result<i32> {
    object
        .payload_field(caller, field as usize)?
        .i32()
        .context("invalid HTTP version field")
}

fn tls_settings<T>(caller: &mut Caller<'_, T>, client: &Rooted<StructRef>) -> Result<ClientTls> {
    let context = struct_field(caller, client, layout::CLIENT_SSL_CONTEXT)?;
    let handle = context.payload_field(&mut *caller, 0)?;
    let handle = handle
        .externref()
        .flatten()
        .context("missing SSLContext state")?
        .to_rooted(&mut *caller)?;
    let (context, policy, platform_trust) = super::crypto::ssl_context(caller, &handle)?;

    let parameters = struct_field(caller, client, layout::CLIENT_SSL_PARAMETERS)?;
    let protocols = reference_field(&mut *caller, &parameters, 0)?
        .map(|array| {
            array
                .rooted_array(&mut *caller)?
                .context("invalid TLS protocol array")
        })
        .transpose()?;
    let protocols = protocols
        .map(|array| protocol_mask(caller, &array))
        .transpose()?;
    let ciphers = {
        let ciphers = reference_field(&mut *caller, &parameters, jca::PARAMETERS_CIPHERS as u32)?;
        if let Some(ciphers) = ciphers {
            let ciphers = ciphers
                .rooted_array(&mut *caller)?
                .context("invalid TLS cipher suite array")?;
            let names = super::crypto::strings(caller, &ciphers)?;
            Some(
                context
                    .as_ref()
                    .and_then(|(native, _)| {
                        crate::runtime_cli::tls::CipherSuites::available(
                            native,
                            jca::TLS_1_2 | jca::TLS_1_3,
                            true,
                        )
                        .ok()
                        .and_then(|available| available.select(&names))
                    })
                    .unwrap_or_default(),
            )
        } else {
            None
        }
    };
    let server_names = super::crypto::server_names(caller, &parameters)?;
    Ok(ClientTls {
        packet_size: super::crypto::packet_size(caller, &parameters)?.unwrap_or_default(),
        context: ClientContext::Java(context),
        policy: Some(policy),
        platform_trust,
        protocols,
        ciphers,
        server_names,
    })
}

fn protocol_mask<T>(caller: &mut Caller<'_, T>, protocols: &GuestArray) -> Result<i32> {
    let mut enabled = 0;
    for index in 0..protocols.len(&*caller)? {
        let value = protocols.get(&mut *caller, index)?;
        let Some(value) = value.anyref().flatten() else {
            return Ok(0);
        };
        let value = value
            .rooted_struct(&mut *caller)?
            .context("invalid TLS protocol string")?;
        let chars = array_field(&mut *caller, &value, 0)?;
        enabled |= match string(caller, &chars)?.as_str() {
            "TLSv1.2" => jca::TLS_1_2,
            "TLSv1.3" => jca::TLS_1_3,
            _ => return Ok(0),
        };
    }
    Ok(enabled)
}

fn request_headers<T>(
    caller: &mut Caller<'_, T>,
    fields: &GuestArray,
) -> Result<Option<HeaderMap>> {
    let mut headers = HeaderMap::new();
    for (name, value) in pair_arrays(caller, fields)? {
        let Some((name, value)) = request_headers::parse(caller, &name, &value)? else {
            return Ok(None);
        };
        if crate::runtime_cli::http_fields::append(&mut headers, name, value).is_err() {
            return Ok(None);
        }
    }
    Ok(Some(headers))
}

fn payload(
    mut caller: impl AsContextMut,
    body: &GuestArray,
    offset: i32,
    length: i32,
) -> Result<Bytes> {
    let bytes = GuestBytes::new(caller.as_context(), body, offset, length)?;
    let mut data = vec![0; bytes.len()];
    bytes.copy_to(caller.as_context_mut(), 0, &mut data)?;
    Ok(Bytes::from(data))
}

fn header_arrays(
    caller: &mut impl AsContextMut,
    fields: &GuestArray,
    chars: &GuestArray,
    headers: &HeaderMap,
) -> Result<GuestArray> {
    decoded_header_arrays(caller, fields, chars, headers, HeaderText::Latin1)
}

fn decoded_header_arrays(
    caller: &mut impl AsContextMut,
    fields: &GuestArray,
    chars: &GuestArray,
    headers: &HeaderMap,
    encoding: HeaderText,
) -> Result<GuestArray> {
    let mut pairs = Vec::with_capacity(headers.len() * 2);
    for (name, value) in headers {
        for text in [name.as_str().as_bytes(), value.as_bytes()] {
            let chars = char_array(
                caller,
                chars,
                text.iter().map(|&byte| encoding.decode(byte) as u16),
            )?;
            pairs.push(entry(chars));
        }
    }
    array(caller, fields, &pairs)
}

fn reference_field(
    mut caller: impl AsContextMut,
    object: &Rooted<StructRef>,
    index: u32,
) -> Result<Option<Rooted<AnyRef>>> {
    let value = object.payload_field(caller.as_context_mut(), index as usize)?;
    value
        .anyref()
        .context("invalid HTTP object field")?
        .map(|r| r.to_rooted(caller.as_context_mut()))
        .transpose()
}

fn struct_field(
    caller: &mut impl AsContextMut,
    object: &Rooted<StructRef>,
    index: u32,
) -> Result<Rooted<StructRef>> {
    reference_field(&mut *caller, object, index)?
        .context("missing HTTP object field")?
        .rooted_struct(caller)?
        .context("invalid HTTP object layout")
}

fn array_field(
    mut caller: impl AsContextMut,
    object: &Rooted<StructRef>,
    index: u32,
) -> Result<GuestArray> {
    reference_field(caller.as_context_mut(), object, index)?
        .context("missing HTTP array field")?
        .rooted_array(caller.as_context_mut())?
        .context("invalid HTTP array field")
}

fn struct_like(
    store: &mut impl AsContextMut,
    template: &Rooted<StructRef>,
    fields: &[Val],
) -> Result<Rooted<StructRef>> {
    let ty = template.ty(store.as_context())?;
    let allocator = PayloadAllocator::new(store.as_context_mut(), ty);
    PayloadAllocator::allocate(store, &allocator, fields)
}

fn structure(reference: Rooted<StructRef>) -> Val {
    Val::AnyRef(Some(reference.to_anyref().into()))
}

fn client_uri(text: &str) -> Option<(Uri, TargetForm)> {
    let (target, form) = super::uri::http_target(text, None).ok()?;
    Some((http_uri(&target)?, form))
}

fn uri(text: &str) -> Option<Uri> {
    if !valid_escapes(text) {
        return None;
    }
    url_uri(text)
}

fn valid_escapes(text: &str) -> bool {
    text.match_indices('%').all(|(index, _)| {
        text.as_bytes()
            .get(index + 1..index + 3)
            .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
    })
}

// java.net.URL permits literal percent signs in paths and queries. Preserve
// those bytes on the wire. The transport still validates the authority.
fn url_uri(text: &str) -> Option<Uri> {
    use std::fmt::Write;
    let text = text.split_once('#').map_or(text, |(uri, _)| uri);
    let mut ascii = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            0..=32 | 127 | b'\\' => return None,
            128..=255 => write!(&mut ascii, "%{byte:02X}").ok()?,
            _ => ascii.push(char::from(byte)),
        }
    }
    http_uri(&ascii)
}

fn http_uri(ascii: &str) -> Option<Uri> {
    let uri = ascii.parse::<Uri>().ok()?;
    let authority = uri.authority()?;
    (matches!(uri.scheme_str(), Some("http" | "https"))
        && !authority.as_str().contains('@')
        && !authority.host().is_empty()
        && !authority.host().contains('%'))
    .then_some(uri)
}

fn decode(headers: &HeaderMap, body: &[u8], release: i32) -> Result<Vec<u16>> {
    let content_type = headers.get(header::CONTENT_TYPE).map(|value| {
        value.to_str().map(Cow::Borrowed).unwrap_or_else(|_| {
            Cow::Owned(value.as_bytes().iter().copied().map(char::from).collect())
        })
    });
    // BodyHandlers.ofString uses the same malformed-sequence boundaries
    // as the Java String constructor.
    let encoding = content_charset(content_type.as_deref().unwrap_or_default(), release);
    super::structured::decode_chars(encoding.for_release(release), body, release == 11)
}

fn content_charset(content_type: &str, release: i32) -> Encoding {
    let registry = abi::charsets::registry(match release {
        11 | 17 | 21 => release as u16,
        _ => 25,
    });
    response_charset_parameter(content_type)
        .and_then(|name| registry.canonical(name))
        .and_then(Encoding::open)
        .unwrap_or(Encoding::Utf8)
}

// HttpClient drops the media type at the first semicolon, then uses
// HeaderParser token boundaries. Further semicolons belong to unquoted
// values. Servlet requests and responses use MIME parameters instead.
fn response_charset_parameter(content_type: &str) -> Option<&str> {
    let fields = content_type
        .split_once(';')
        .map_or(content_type, |(_, fields)| fields)
        .trim_matches(|ch| ch <= ' ');
    let mut start = 0;
    let mut key = None;
    let mut quoted = false;
    for (index, byte) in fields.bytes().enumerate() {
        match byte {
            b'=' if !quoted => {
                key = Some(&fields[start..index]);
                start = index + 1;
            }
            b'"' if !quoted => {
                // HeaderParser lookup stops at the first entry without a key.
                key?;
                quoted = true;
                start = index + 1;
            }
            b'"' | b' ' | b',' if !quoted || byte == b'"' => {
                let token = &fields[start..index];
                if key.unwrap_or(token).eq_ignore_ascii_case("charset") {
                    return key.map(|_| token);
                }
                quoted = false;
                key = None;
                start = index + 1;
            }
            _ => {}
        }
    }
    key.filter(|name| name.eq_ignore_ascii_case("charset"))
        .map(|_| &fields[start..])
}

pub(in crate::runtime_cli) fn charset_parameter(content_type: &str) -> Option<&str> {
    let fields = content_type
        .split_once(';')
        .map_or(content_type, |(_, fields)| fields);
    // With a single parameter no separator can be hidden by quotes.
    if !fields.as_bytes().contains(&b';') {
        let (key, value) = fields.split_once('=')?;
        return key.trim().eq_ignore_ascii_case("charset")
            .then(|| value.trim().trim_matches('"'));
    }
    let (mut quoted, mut escaped) = (false, false);
    fields
        .split(|ch| {
            if escaped {
                escaped = false;
            } else if ch == '"' {
                quoted = !quoted;
            } else if quoted && ch == '\\' {
                escaped = true;
            } else if !quoted && ch == ';' {
                return true;
            }
            false
        })
        .find_map(|field| {
            let (key, value) = field.split_once('=')?;
            key.trim()
                .eq_ignore_ascii_case("charset")
                .then(|| value.trim().trim_matches('"'))
        })
}

fn first_header<T>(
    caller: &mut Caller<'_, T>,
    pairs: &GuestArray,
    wanted: &str,
) -> Result<Option<GuestArray>> {
    for (name, value) in pair_arrays(caller, pairs)? {
        if string(caller, &name)?.eq_ignore_ascii_case(wanted) {
            return Ok(Some(value));
        }
    }
    Ok(None)
}

fn pair_arrays(
    caller: &mut impl AsContextMut,
    pairs: &GuestArray,
) -> Result<Vec<(GuestArray, GuestArray)>> {
    ensure!(
        matches!(
            pairs.ty(caller.as_context())?.element_type(),
            StorageType::ValType(ValType::Ref(_))
        ),
        "HTTP headers must be a reference array"
    );
    let entries = crate::runtime_cli::archive::object::rooted_elems(pairs, caller.as_context_mut())?;
    ensure!(
        entries.len() % 2 == 0,
        "HTTP header pairs must contain names and values"
    );
    let mut as_array = |entry: &Val| -> Result<GuestArray> {
        entry
            .anyref()
            .flatten()
            .context("HTTP header must be a non-null character array")?
            .rooted_array(caller.as_context_mut())?
            .context("HTTP header must be a character array")
    };
    entries
        .chunks_exact(2)
        .map(|pair| Ok((as_array(&pair[0])?, as_array(&pair[1])?)))
        .collect()
}

fn entry(array: GuestArray) -> Val {
    Val::AnyRef(Some(array.into()))
}

pub(in crate::runtime_cli) fn units(
    caller: &mut impl AsContextMut,
    text: &GuestArray,
) -> Result<Vec<u16>> {
    let len = text.len(caller.as_context())? as usize;
    if matches!(
        text.ty(caller.as_context())?.element_type(),
        StorageType::I8
    ) {
        return text.with_i8_range(caller, 0, len, |bytes| {
            bytes.iter().map(|&b| u16::from(b)).collect()
        });
    }
    let mut units = vec![0; len];
    text.copy_i16_range_to_slice(caller, 0, &mut units)?;
    Ok(units)
}

pub(in crate::runtime_cli) fn string(
    caller: &mut impl AsContextMut,
    text: &GuestArray,
) -> Result<String> {
    // The checked, no-GC borrow validates the packed element type and
    // keeps the source alive until the owned string has been constructed.
    let len = text.len(caller.as_context())? as usize;
    if matches!(
        text.ty(caller.as_context())?.element_type(),
        StorageType::I8
    ) {
        return text.with_i8_range(caller, 0, len, |bytes| {
            bytes.iter().map(|&b| char::from(b)).collect()
        });
    }
    text.with_i16_range(caller, 0, len, String::from_utf16_lossy)
}

pub(super) fn array(
    mut caller: impl AsContextMut,
    template: &GuestArray,
    values: &[Val],
) -> Result<GuestArray> {
    let ty = template.ty(caller.as_context())?;
    let allocator = ArrayRefPre::new(caller.as_context_mut(), ty);
    ArrayRef::new_fixed(caller, &allocator, values)
}

// UTF-8 byte length bounds the number of UTF-16 code units. Return no
// borrow of the source so the caller can re-enter the Store to allocate
// the Java array even when the original text belongs to its host state.
pub(in crate::runtime_cli) fn utf16_text<'a>(text: &str, scratch: &'a mut [u16]) -> Cow<'a, [u16]> {
    if text.len() > scratch.len() {
        return Cow::Owned(text.encode_utf16().collect());
    }
    let len = encoding_rs::mem::convert_str_to_utf16(text, scratch);
    Cow::Borrowed(&scratch[..len])
}

/// A String witness can have a different width from the result. Only use
/// these types for immutable String payloads, never for Java char[] results.
pub(super) fn string_storage<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    text: impl IntoIterator<Item = u16>,
) -> Result<GuestArray> {
    let units: Vec<u16> = text.into_iter().collect();
    let narrow = units.iter().all(|&unit| unit <= 255);
    let mut ty = template.ty(&*caller)?;
    if narrow != matches!(ty.element_type(), StorageType::I8) {
        let name = if narrow { abi::STRING_BYTES } else { abi::STRING_CHARS };
        if let Some(global) = caller.get_export(name).and_then(|e| e.into_global()) {
            ty = global.ty(&*caller).content().as_ref()
                .and_then(|r| r.heap_type().as_concrete_array())
                .context("expected guest string array type")?.clone();
        }
    }
    let bytes = matches!(ty.element_type(), StorageType::I8);
    let allocator = ArrayRefPre::new(&mut *caller, ty);
    if bytes {
        ensure!(narrow, "missing guest UTF-16 array type");
        let data: Vec<_> = units.into_iter().map(|unit| unit as u8).collect();
        ArrayRef::new_from_i8_slice(caller, &allocator, &data)
    } else {
        ArrayRef::new_from_i16_slice(caller, &allocator, &units)
    }
}

pub(in crate::runtime_cli) fn char_array(
    caller: &mut impl AsContextMut,
    template: &GuestArray,
    units: impl IntoIterator<Item = u16>,
) -> Result<GuestArray> {
    let units: Vec<u16> = units.into_iter().collect();
    char_array_from_slice(caller, template, &units)
}

pub(in crate::runtime_cli) fn char_array_from_slice(
    caller: &mut impl AsContextMut,
    template: &GuestArray,
    units: &[u16],
) -> Result<GuestArray> {
    let ty = template.ty(caller.as_context())?;
    let allocator = ArrayRefPre::new(caller.as_context_mut(), ty);
    ArrayRef::new_from_i16_slice(caller, &allocator, units)
}

#[cfg(test)]
mod utf16_tests {
    use super::*;
    use wasmtime::{ArrayType, Collector, Config, Engine, FieldType, Mutability, Store};

    #[test]
    fn short_text_uses_local_storage_without_truncating_unicode() {
        for text in ["", "abc", "日本", "a😀", "éééé", "more than eight"] {
            let mut scratch = [0xffff; 8];
            let value = utf16_text(text, &mut scratch);
            assert_eq!(value.as_ref(), text.encode_utf16().collect::<Vec<_>>());
            assert_eq!(matches!(value, Cow::Borrowed(_)), text.len() <= 8);
        }
    }

    #[test]
    fn strided_fill_keeps_padding_and_partial_blocks() -> Result<()> {
        let engine = Engine::new(Config::new().wasm_gc(true))?;
        let mut store = Store::new(&engine, ());
        let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I8));
        let allocator = ArrayRefPre::new(&mut store, ty);
        for stride in [1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 31, usize::MAX] {
            // Cover all tail lengths for a 16-byte vector at strides 2..=8,
            // including ranges that start at an unaligned address.
            for len in (0..=129).chain(255..=512) {
                let mut expected: [u8; 521] = std::array::from_fn(|i| i as u8);
                let array = ArrayRef::new_from_i8_slice(&mut store, &allocator, &expected)?;
                array.with_i8_range_mut(&mut store, 3, len, |bytes| {
                    unjw_kernels::fill_strided(bytes, stride, 0xf0)
                })?;
                for i in 0..len {
                    if i % stride == 0 {
                        expected[i + 3] = 0xf0;
                    }
                }
                let mut actual = [0; 521];
                array.copy_i8_range_to_slice(&mut store, 0, &mut actual)?;
                assert_eq!(actual, expected, "stride={stride}, len={len}");
            }
        }
        Ok(())
    }

    #[test]
    fn packed_units_preserve_code_units_and_check_ranges() -> Result<()> {
        for collector in [Collector::Auto, Collector::DeferredReferenceCounting] {
            let engine = Engine::new(Config::new().wasm_gc(true).collector(collector))?;
            let mut store = Store::new(&engine, Vec::<u16>::new());
            let allocator = |store: &mut Store<Vec<u16>>, mutability, ty| {
                let ty = ArrayType::new(&engine, FieldType::new(mutability, ty));
                ArrayRefPre::new(store, ty)
            };
            let mutable = allocator(&mut store, Mutability::Var, StorageType::I16);
            let immutable = allocator(&mut store, Mutability::Const, StorageType::I16);
            let bytes = allocator(&mut store, Mutability::Var, StorageType::I8);
            let latin = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[0, 127, 128, 233, 255])?;
            assert_eq!(units(&mut store, &latin)?, [0, 127, 128, 233, 255]);
            assert_eq!(string(&mut store, &latin)?, "\0\u{7f}\u{80}éÿ");
            let input = [0, 0xd800, 0x65e5, 0xdc00, 0xd83d, 0xde00, 0xffff];
            let array = ArrayRef::new_from_i16_slice(&mut store, &mutable, &input)?;
            for (index, &value) in input.iter().enumerate() {
                assert_eq!(
                    array.get(&mut store, index as u32)?.unwrap_i32() as u16,
                    value
                );
            }
            let frozen = ArrayRef::new_from_i16_slice(&mut store, &immutable, &input)?;
            assert!(mutable.matches_array(&store, &array)?);
            assert!(!mutable.matches_array(&store, &frozen)?);
            assert!(!bytes.matches_array(&store, &array)?);
            assert!(array.with_i8_range_mut(&mut store, 0, 2, |_| unreachable!()).is_err());
            let packed = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[9; 9])?;
            let readonly = allocator(&mut store, Mutability::Const, StorageType::I8);
            let fixed = ArrayRef::new_from_i8_slice(&mut store, &readonly, &[9; 9])?;
            assert!(fixed.with_i8_range_mut(&mut store, 0, 8, |_| unreachable!()).is_err());
            assert!(packed.with_i8_range_mut(&mut store, 2, 8, |_| unreachable!()).is_err());
            packed.with_i8_range_mut(&mut store, 1, 7, |bytes| {
                unjw_kernels::fill_strided(bytes, 3, 255)
            })?;
            let mut out = [0; 9];
            packed.copy_i8_range_to_slice(&mut store, 0, &mut out)?;
            assert_eq!(out, [9, 255, 9, 9, 255, 9, 9, 255, 9]);
            assert!(
                frozen
                    .copy_i16_range_from_slice(&mut store, 0, &[1])
                    .is_err()
            );
            frozen.with_i16_range_and_data(&mut store, 1, 3, |slice, data| {
                data.extend_from_slice(slice);
            })?;
            assert!(array.with_i16_range_and_data(&mut store, 6, 2, |_, data| data.clear()).is_err());
            assert!(packed.with_i16_range_and_data(&mut store, 0, 2, |_, data| data.clear()).is_err());
            assert_eq!(store.data(), &input[1..4]);
            let copy = char_array(&mut store, &frozen, input)?;
            store.gc(None)?;
            assert_eq!(units(&mut store, &copy)?, input);
            assert_eq!(units(&mut store, &frozen)?, input);
            let mut middle = [0; 3];
            array.copy_i16_range_to_slice(&mut store, 1, &mut middle)?;
            assert_eq!(middle, input[1..4]);
            array.copy_i16_range_from_slice(&mut store, 2, &[0x1234, 0x8000])?;
            let mut expected = input;
            expected[2..4].copy_from_slice(&[0x1234, 0x8000]);
            let end = input.len() as u32;
            array.copy_i16_range_to_slice(&mut store, end, &mut [])?;
            array.copy_i16_range_from_slice(&mut store, end, &[])?;
            for start in [end - 1, end, u32::MAX] {
                assert!(
                    array
                        .copy_i16_range_to_slice(&mut store, start, &mut middle)
                        .is_err()
                );
                assert!(
                    array
                        .copy_i16_range_from_slice(&mut store, start, &middle)
                        .is_err()
                );
            }
            assert_eq!(units(&mut store, &array)?, expected);
            assert!(ArrayRef::new_from_i16_slice(&mut store, &bytes, &input).is_err());
            assert!(ArrayRef::new_from_i8_slice(&mut store, &mutable, &[0]).is_err());
            let wrong = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[0; 8])?;
            assert!(
                wrong
                    .copy_i16_range_to_slice(&mut store, 0, &mut middle)
                    .is_err()
            );
            assert!(
                wrong
                    .copy_i16_range_from_slice(&mut store, 0, &middle)
                    .is_err()
            );
            let empty = char_array_from_slice(&mut store, &array, &[])?;
            assert!(units(&mut store, &empty)?.is_empty());
        }
        Ok(())
    }
}
