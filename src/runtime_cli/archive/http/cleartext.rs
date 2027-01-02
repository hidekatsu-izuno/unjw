//! An HTTP/1.1 upgrade transports the first request on HTTP/2 stream 1.

use crate::runtime_cli::MutexExt;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use h2::client;
use http_body_util::BodyExt;
use hyper::{
    Request, Response, StatusCode,
    body::Bytes,
    header::{self, HeaderMap, HeaderValue},
    http::uri::Authority,
};
use hyper_util::rt::TokioIo;
use tokio::time::Instant;
use wasmtime_wasi::runtime::{self, AbortOnDropJoinHandle};
use wasmtime_wasi_http::{Error, RequestOptions, WasiBody};

use crate::runtime_cli::http_tls::{
    ConnectionLabel, Driver, deadline_after, expect,
    h2_settings::ReceiveSettings,
    idle::{Entry, Lease},
    timed_response,
};

use super::continue_upload::Permit;
use super::h2_exchange::{self, by_deadline, h2_error, wrap};
use super::interim::Tracker;
use super::keep_alive;
use crate::runtime_cli::http_tls::prepare_http1;

const SETTINGS: &str = "http2-settings";
type Origin = (Authority, bool);
const CONNECTION_RECEIVE_WINDOW: u32 = 8 * 1024 * 1024;

#[derive(Default)]
pub(in crate::runtime_cli) struct Pool {
    pub(super) http1: Arc<keep_alive::Pool>,
    origins: Mutex<HashMap<Origin, Entry<Connection>>>,
}

impl Pool {
    fn get(&self, origin: &Origin) -> Option<Arc<Lease<Connection>>> {
        let mut entries = self.origins.lock_unpoisoned();
        entries.retain(|_, entry| entry.matches(|conn| !conn.driver.is_finished()));
        entries
            .get(origin)?
            .acquire(|conn| !conn.driver.is_finished())
    }

    fn insert(&self, origin: Origin, connection: Entry<Connection>) {
        // Concurrent first requests can both upgrade. Keep the existing live
        // connection for later requests and let the other response own its I/O.
        let mut entries = self.origins.lock_unpoisoned();
        if !entries
            .get(&origin)
            .is_some_and(|entry| entry.matches(|conn| !conn.driver.is_finished()))
        {
            entries.insert(origin, connection);
        }
    }

    fn remove(&self, origin: &Origin, connection: &Lease<Connection>) {
        let mut entries = self.origins.lock_unpoisoned();
        if entries
            .get(origin)
            .is_some_and(|entry| entry.owns(connection))
        {
            entries.remove(origin);
        }
    }

    pub(super) fn clear(&self) {
        self.http1.clear();
        self.origins
            .lock_unpoisoned()
            .clear();
    }
}

struct Connection {
    sender: client::SendRequest<Bytes>,
    driver: AbortOnDropJoinHandle<Result<(), h2::Error>>,
    label: ConnectionLabel,
}

pub(in crate::runtime_cli) async fn send(
    request: Request<WasiBody>,
    options: RequestOptions,
    pool: Option<&Pool>,
    prefer_http2: bool,
) -> Result<(Response<WasiBody>, Option<Driver>), Error> {
    let origin = request
        .uri()
        .authority()
        .ok_or(Error::HttpRequestUriInvalid)?
        .clone();
    let origin = (origin, h2_exchange::wants_push(&request));
    let head_deadline = deadline_after(options.first_byte_timeout);
    if prefer_http2
        && let Some(pool) = pool
        && let Some(connection) = pool.get(&origin)
    {
        match by_deadline(head_deadline, connection.sender.clone().ready()).await? {
            Ok(sender) => {
                return send_again(request, sender, connection, head_deadline, options).await;
            }
            // The request has not reached the connection and still owns its body.
            Err(_) => pool.remove(&origin, &connection),
        }
    }
    exchange(request, origin, pool, head_deadline, options, prefer_http2).await
}

async fn exchange(
    mut request: Request<WasiBody>,
    origin: Origin,
    pool: Option<&Pool>,
    head_deadline: Option<Instant>,
    options: RequestOptions,
    prefer_http2: bool,
) -> Result<(Response<WasiBody>, Option<Driver>), Error> {
    let expect = expect::Settings::for_request(&request);
    let temporary = keep_alive::Pool::default();
    let http1 = pool.map_or(&temporary, |pool| pool.http1.as_ref());
    let local = super::local_address::SocketOptions::for_request(&request);
    let mut socket = http1.acquire(&origin.0, local, options, &expect).await?;
    let method = request.method().clone();
    prepare_http1(&mut request, false)?;
    let header_limit = request
        .extensions()
        .get::<crate::runtime_cli::http_tls::header_size::Limit>()
        .cloned();
    let receive_settings = request.extensions().get::<ReceiveSettings>().copied();
    if prefer_http2 {
        request
            .headers_mut()
            .entry(header::CONNECTION)
            .or_insert(HeaderValue::from_static("Upgrade, HTTP2-Settings"));
        request
            .headers_mut()
            .entry(header::UPGRADE)
            .or_insert(HeaderValue::from_static("h2c"));
        // The settings in the upgrade request must agree with the binary preface.
        let fields = [
            (
                1u16,
                receive_settings.map(|settings| settings.header_table_size),
            ),
            (2, Some(u32::from(origin.1))),
            (3, receive_settings.map(|settings| settings.max_streams)),
            (4, receive_settings.map(|settings| settings.stream_window)),
            (5, receive_settings.map(|settings| settings.frame_size)),
            (6, header_limit.as_ref().map(|limit| limit.maximum())),
        ];
        let mut bytes = Vec::with_capacity(fields.len() * 6);
        for (field, value) in fields {
            if let Some(value) = value {
                bytes.extend_from_slice(&field.to_be_bytes());
                bytes.extend_from_slice(&value.to_be_bytes());
            }
        }
        let encoded = unjw_crypto::base64::encode_block(&bytes)
            .replace('+', "-")
            .replace('/', "_");
        let settings = HeaderValue::from_str(&encoded).expect("base64url SETTINGS");
        request.headers_mut().entry(SETTINGS).or_insert(settings);
    }
    let handler = request
        .extensions_mut()
        .remove::<h2_exchange::PushHandler>();
    let tracker = request.extensions().get::<Tracker>().cloned();
    let continued = request.extensions().get::<Permit>().cloned();
    let reusable = !keep_alive::close(request.headers());
    let mut response = by_deadline(head_deadline, socket.sender.send_request(request)).await??;
    expect.restore(&mut response);
    let label = socket.label;
    if !prefer_http2 || response.status() != StatusCode::SWITCHING_PROTOCOLS {
        if pool.is_some_and(|pool| pool.http1.configured()) {
            return Ok((http1.response(socket, response, options, reusable), None));
        }
        let response = label.attach(response).map(|body| body.map_err(Error::from));
        let driver: Driver = Box::pin(async move { socket.driver.await });
        return Ok((timed_response(response, options, ()), Some(driver)));
    }
    // Stream 1 can only be adopted after the HTTP/1.1 request body has
    // been authorised. Never send the h2 preface in place of that body.
    if continued.as_ref().is_some_and(Permit::skip_if_waiting)
        || !has_token(response.headers(), header::CONNECTION, "upgrade")
        || !has_token(response.headers(), header::UPGRADE, "h2c")
    {
        return Err(Error::HttpUpgradeFailed);
    }
    let worker = socket.driver;
    let socket = by_deadline(head_deadline, hyper::upgrade::on(&mut response)).await??;
    worker.await?;
    let mut builder = client::Builder::new();
    if let Some(limit) = &header_limit {
        builder.inclusive_max_header_list_size(limit.maximum());
    }
    builder.enable_push(origin.1);
    if let Some(receive) = receive_settings {
        receive.apply(&mut builder);
    } else {
        builder.initial_connection_window_size(CONNECTION_RECEIVE_WINDOW);
    }
    let (mut sender, h2) = by_deadline(head_deadline, builder.handshake(TokioIo::new(socket)))
        .await?
        .map_err(h2_error)?;
    // The peer already has the request from the HTTP/1.1 exchange.
    let response = sender.adopt_upgrade_stream(&method).map_err(h2_error)?;
    let (entry, connection) = Entry::new(
        Connection {
            sender,
            driver: runtime::spawn(h2),
            label,
        },
        receive_settings.and_then(|s| s.idle_timeout),
    );
    // Stream 1 already belongs to the upgraded connection. Keep its driver
    // alive for RST_STREAM and later requests even if the original sender
    // is interrupted before the first response headers arrive.
    if let Some(pool) = pool {
        pool.insert(origin, entry);
    }
    let response = by_deadline(
        head_deadline,
        h2_exchange::final_response(
            response,
            None,
            tracker.as_ref(),
            header_limit.as_ref(),
            h2_exchange::push_context(handler, options, connection.clone(), label, None),
        ),
    )
    .await??;
    Ok((label.attach(wrap(response, options, connection)), None))
}

fn has_token(headers: &HeaderMap, name: header::HeaderName, token: &str) -> bool {
    headers
        .get_all(name)
        .iter()
        .filter_map(|entry| entry.to_str().ok())
        .flat_map(|entry| entry.split(','))
        .any(|entry| entry.trim().eq_ignore_ascii_case(token))
}

async fn send_again(
    request: Request<WasiBody>,
    sender: client::SendRequest<Bytes>,
    connection: Arc<Lease<Connection>>,
    deadline: Option<Instant>,
    options: RequestOptions,
) -> Result<(Response<WasiBody>, Option<Driver>), Error> {
    let (response, driver) = h2_exchange::send(
        request,
        sender,
        deadline,
        options,
        connection.clone(),
        connection.label,
        None,
    )
    .await?;
    Ok((
        connection.label.attach(wrap(response, options, connection)),
        driver,
    ))
}
