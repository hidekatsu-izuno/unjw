//! One browser session owns one unjw store. Only the server chooses an entry.
mod canvas;
mod gradient;
use super::{
    aot_cache::Cache,
    archive::http::{self, GuestArray, websocket::wire},
    core_host,
};
use crate::runtime_cli::MutexExt;
use anyhow::{Context, Result, bail, ensure};
use http_body_util::Full;
use hyper::{
    Request, Response, StatusCode,
    body::{Bytes, Incoming},
    header,
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use unjw::wasm::archive_runtime as abi;
use openssl::{base64, sha};
use std::{
    convert::Infallible,
    ffi::OsStr,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tokio::{
    sync::{Semaphore, mpsc},
};
use wasmtime::{Caller, Linker};

pub(crate) fn selector(option: &str) -> Option<&'static str> {
    match option.split('=').next()? {
        "--applet-class" => Some("applet"),
        "--main-class" => Some("main"),
        _ => None,
    }
}

pub(crate) fn parse(option: &str) -> Result<String, String> {
    let kind = selector(option).unwrap();
    let Some((flag, class)) = option.split_once('=') else {
        return Err(format!("{option} requires =CLASS"));
    };
    if class.split('.').any(str::is_empty)
        || class.contains(['/', ':', '-', '=', '\0'])
        || class.contains(char::is_whitespace)
    {
        return Err(format!(
            "{flag} requires a Java binary class name after '='"
        ));
    }
    Ok(format!("{kind}:{class}"))
}

pub(super) fn entry(bytes: &[u8]) -> Result<Option<String>> {
    use wasmparser::{Parser, Payload};
    // Avoid parsing all function bodies in ordinary command and Servlet modules.
    if Parser::is_core_wasm(bytes)
        && memchr::memmem::find(bytes, abi::BROWSER_SECTION.as_bytes()).is_some()
    {
        for payload in Parser::new(0).parse_all(bytes) {
            if let Payload::CustomSection(section) = payload?
                && section.name() == abi::BROWSER_SECTION
            {
                return Ok(Some(std::str::from_utf8(section.data())?.to_owned()));
            }
        }
    }
    Ok(None)
}

pub(super) fn headless(environment: &mut Vec<(String, String)>, enabled: bool) {
    let property = format!(
        "{}java.awt.headless",
        unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX
    );
    environment.retain(|(k, _)| k != &property);
    environment.push((property, enabled.to_string()));
}

struct Application {
    applet: bool,
    bytes: Vec<u8>,
    path: PathBuf,
    directories: Vec<(PathBuf, String)>,
    environment: Vec<(String, String)>,
    cache: Option<Cache>,
    available: Arc<Semaphore>,
    local: SocketAddr,
}

pub(super) fn serve(
    bytes: Vec<u8>,
    path: PathBuf,
    entry: String,
    addr: Option<&OsStr>,
    directories: Vec<(PathBuf, String)>,
    mut environment: Vec<(String, String)>,
    cache: Option<Cache>,
) -> Result<()> {
    let addr = addr
        .unwrap_or(OsStr::new("127.0.0.1:8080"))
        .to_str()
        .context("invalid --listen address")?;
    headless(&mut environment, false);
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let listener = super::network::bind_http(addr).await.context("binding browser listener")?;
        let local = listener.local_addr()?;
        let app = Arc::new(Application {
            applet: entry.starts_with("applet:"),
            bytes, path, directories, environment, cache,
            available: Arc::new(Semaphore::new(1)), local,
        });
        eprintln!("Serving HTTP on http://{local}/ ({})", entry);
        let shutdown = tokio::signal::ctrl_c();
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                _ = &mut shutdown => return Ok(()),
                connection = listener.accept() => {
                    let (socket, peer) = connection?;
                    if !super::network::accept(peer, listener.local_addr()?.port()) {
                        continue;
                    }
                    let app = app.clone();
                    tokio::spawn(async move {
                        let _ = http1::Builder::new().serve_connection(
                            TokioIo::new(socket), service_fn(move |request| respond(request, app.clone()))
                        ).with_upgrades().await;
                    });
                }
            }
        }
    })
}

type Reply = Response<Full<Bytes>>;
fn reply(status: StatusCode, content: &'static str) -> Reply {
    Response::builder().status(status)
        .header(header::CACHE_CONTROL, "no-store")
        .header("X-Content-Type-Options", "nosniff")
        .header("Content-Security-Policy", "default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'")
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Full::new(Bytes::from_static(content.as_bytes()))).unwrap()
}

async fn respond(
    mut request: Request<Incoming>,
    app: Arc<Application>,
) -> Result<Reply, Infallible> {
    let headers = request.headers();
    let get = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    };
    let host = get("host");
    let local_host = host == app.local.to_string()
        || host == format!("localhost:{}", app.local.port())
        || (app.local.port() == 80 && (host == "localhost" || host == app.local.ip().to_string()));
    if request.method() != hyper::Method::GET || (app.local.ip().is_loopback() && !local_host) {
        return Ok(reply(StatusCode::FORBIDDEN, "Invalid host or method"));
    }
    match request.uri().path() {
        "/" => {
            let mut page = reply(StatusCode::OK, include_str!("browser/index.html"));
            if app.applet {
                page.headers_mut().insert(
                    header::CONTENT_SECURITY_POLICY,
                    header::HeaderValue::from_static("default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'self'"),
                );
            }
            return Ok(page);
        }
        "/view.js" => {
            let mut result = reply(
                StatusCode::OK,
                concat!(
                    include_str!("browser/view.js"),
                    "\n",
                    include_str!("browser/gridbag.js")
                ),
            );
            result.headers_mut().insert(
                header::CONTENT_TYPE,
                header::HeaderValue::from_static("text/javascript; charset=utf-8"),
            );
            return Ok(result);
        }
        "/ws" => (),
        _ => return Ok(reply(StatusCode::NOT_FOUND, "Not found")),
    }
    if host.is_empty() || get("origin") != format!("http://{host}") {
        return Ok(reply(StatusCode::FORBIDDEN, "Invalid origin"));
    }
    let key = get("sec-websocket-key");
    if request.version() != hyper::Version::HTTP_11
        || !get("connection")
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case("upgrade"))
        || !get("upgrade").eq_ignore_ascii_case("websocket")
        || get("sec-websocket-version") != "13"
        || key.len() != 24
        || !base64::decode_block(key).is_ok_and(|b| b.len() == 16)
    {
        return Ok(reply(StatusCode::BAD_REQUEST, "Expected WebSocket upgrade"));
    }
    let Ok(permit) = app.available.clone().try_acquire_owned() else {
        return Ok(reply(StatusCode::CONFLICT, "Display in use"));
    };
    let accept = base64::encode_block(&sha::sha1(
        format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes(),
    ));
    // Clients without a viewport keep the applet's own initial dimensions.
    let viewport = request
        .uri()
        .query()
        .and_then(|q| q.strip_prefix("viewport="))
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some([w.parse::<u16>().ok()?, h.parse::<u16>().ok()?]))
        .filter(|size| size.iter().all(|n| (1..=4096).contains(n)));
    let upgrade = hyper::upgrade::on(&mut request);
    tokio::spawn(async move {
        if let Ok(socket) = upgrade.await {
            let (input, events) = std::sync::mpsc::sync_channel(32);
            let (output, frames) = mpsc::channel(4);
            let (layout, reports) = std::sync::mpsc::sync_channel(64);
            let (metrics, replies) = std::sync::mpsc::sync_channel(1);
            let completion = output.clone();
            let pointer = Arc::new(Mutex::new(Vec::new()));
            let display = Display {
                pointer: pointer.clone(),
                viewport: Mutex::new(viewport),
                events: Mutex::new(events),
                reports: Mutex::new(reports),
                replies: Mutex::new(replies),
                output,
            };
            let worker = std::thread::Builder::new()
                .name("unjw-display".into())
                .stack_size(8 * 1024 * 1024)
                .spawn(move || {
                    let _permit = permit;
                    let mut inputs = core_host::Preloads::new(&[]);
                    inputs.display = Some(display);
                    if let Err(error) = core_host::run(
                        &app.bytes,
                        &app.path,
                        &app.path,
                        None,
                        &[],
                        &app.directories,
                        &app.environment,
                        &Default::default(),
                        inputs,
                        app.cache.as_ref(),
                    ) && !error
                        .downcast_ref::<wasmtime_wasi::I32Exit>()
                        .is_some_and(|code| code.0 == 0)
                    {
                        eprintln!("browser guest failed: {error:#}");
                        let _ = completion.blocking_send((wire::TEXT, b"failed".to_vec()));
                    } else {
                        let _ = completion.blocking_send((wire::TEXT, b"finished".to_vec()));
                    }
                });
            if let Err(error) = worker {
                eprintln!("browser thread: {error}");
            } else if let Err(error) =
                session(TokioIo::new(socket), input, metrics, layout, pointer, frames).await
            {
                // A browser closing a tab can drop TCP before the close reply.
                if !error.downcast_ref::<std::io::Error>().is_some_and(|e| {
                    matches!(
                        e.kind(),
                        std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset
                    )
                }) {
                    eprintln!("browser session: {error:#}");
                }
            }
        }
    });
    Ok(Response::builder()
        .status(StatusCode::SWITCHING_PROTOCOLS)
        .header(header::CONNECTION, "Upgrade")
        .header(header::UPGRADE, "websocket")
        .header("Sec-WebSocket-Accept", accept)
        .body(Full::default())
        .unwrap())
}

type Frame = (u8, Vec<u8>);
pub(super) struct Display {
    // Desktop (x,y), then (component id,local x,local y) from target to root.
    pointer: Arc<Mutex<Vec<u16>>>,
    viewport: Mutex<Option<[u16; 2]>>,
    events: Mutex<std::sync::mpsc::Receiver<Vec<u16>>>,
    reports: Mutex<std::sync::mpsc::Receiver<Vec<u16>>>,
    replies: Mutex<std::sync::mpsc::Receiver<Vec<u16>>>,
    output: mpsc::Sender<Frame>,
}

impl Display {
    // The display worker sleeps until an input, disconnection, or the earliest
    // repaint. An unsolicited frame must not acknowledge a pending browser edit.
    fn read_event<T>(
        &self,
        caller: &mut Caller<'_, T>,
        buffer: GuestArray,
        delay: Option<i64>,
    ) -> wasmtime::Result<i32> {
        use std::sync::mpsc::RecvTimeoutError;
        let events = self.events.lock_unpoisoned();
        let event = match delay {
            None => events.recv().ok(),
            Some(ms) => {
                match events.recv_timeout(std::time::Duration::from_millis(ms.max(0) as u64)) {
                    Ok(event) => Some(event),
                    Err(RecvTimeoutError::Disconnected) => None,
                    Err(RecvTimeoutError::Timeout) => {
                        if self
                            .output
                            .blocking_send((wire::TEXT, b"refresh".to_vec()))
                            .is_err()
                        {
                            return Ok(-1);
                        }
                        Some(vec![0, 0])
                    }
                }
            }
        };
        let Some(event) = event else { return Ok(-1) };
        if let [_, 10, width, height] = event.as_slice() {
            *self.viewport.lock_unpoisoned() = Some([*width, *height]);
        }
        wasmtime::ensure!(
            event.len() <= buffer.len(&mut *caller)? as usize,
            "browser event too large"
        );
        buffer.copy_i16_range_from_slice(caller, 0, &event)?;
        Ok(event.len() as i32)
    }

    pub(super) fn link<T: 'static>(
        runtime: fn(&mut T) -> &mut super::archive::Runtime,
        linker: &mut Linker<T>,
    ) -> wasmtime::Result<()> {
        linker.func_wrap(
            abi::MODULE,
            abi::Import::BrowserExchange.name(),
            move |mut caller: Caller<'_, T>,
                  message: Option<GuestArray>,
                  pixels: Option<GuestArray>,
                  input: Option<GuestArray>|
                  -> wasmtime::Result<i32> {
                let Some(display) = runtime(caller.data_mut()).display.clone() else {
                    return Ok(-1);
                };
                if message.is_none() && pixels.is_none() && input.is_none() {
                    return Ok(0); // GraphicsEnvironment display probe
                }
                let frame = if let Some(text) = message {
                    wasmtime::ensure!(
                        text.len(&mut caller)? <= 1024 * 1024,
                        "browser message too large"
                    );
                    let message = http::string(&mut caller, &text)?;
                    if let Some(args) = message.strip_prefix("gradient\t") {
                        let (Some(stops), Some(colors)) = (pixels, input) else {
                            wasmtime::bail!("missing gradient arrays")
                        };
                        let row = gradient::caption(&mut caller, args, stops, colors)?;
                        return Ok(if display.output.blocking_send((wire::TEXT, row.into_bytes())).is_err() {
                            -1
                        } else {
                            0
                        });
                    }
                    if let Some(args) = message.strip_prefix("argb\t") {
                        let pixels =
                            pixels.ok_or_else(|| wasmtime::Error::msg("missing canvas pixels"))?;
                        canvas::paint(&mut caller, &display.output, args, pixels, input)?;
                        return Ok(0);
                    }
                    if let Some(delay) = message.strip_prefix("paint-wait\t") {
                        let buffer = input
                            .ok_or_else(|| wasmtime::Error::msg("missing paint event buffer"))?;
                        return display.read_event(
                            &mut caller,
                            buffer,
                            Some(delay.parse().map_err(wasmtime::Error::new)?),
                        );
                    }
                    if message == "layout-read"
                        && let Some(buffer) = input.as_ref()
                    {
                        let report = display
                            .reports
                            .lock_unpoisoned()
                            .recv_timeout(std::time::Duration::from_secs(15))
                            .map_err(|error| {
                                wasmtime::Error::new(error).context("waiting for browser layout")
                            })?;
                        wasmtime::ensure!(
                            report.len() <= buffer.len(&mut caller)? as usize,
                            "invalid layout report"
                        );
                        buffer.copy_i16_range_from_slice(&mut caller, 0, &report)?;
                        return Ok(report.len() as i32);
                    }
                    if message == "pointer"
                        && let Some(buffer) = input.as_ref()
                    {
                        wasmtime::ensure!(buffer.len(&mut caller)? == 2, "invalid pointer query");
                        let mut query = [0; 2];
                        buffer.copy_i16_range_to_slice(&mut caller, 0, &mut query)?;
                        let [id, children] = query;
                        let sample = display.pointer.lock_unpoisoned();
                        if sample.is_empty() {
                            return Ok(0);
                        }
                        let coords = if id == 0 {
                            &sample[..2]
                        } else {
                            let mut hits = sample[2..].chunks_exact(3);
                            let hit = if children == 0 {
                                hits.next().filter(|row| row[0] == id)
                            } else {
                                hits.find(|row| row[0] == id)
                            };
                            let Some(row) = hit else { return Ok(0) };
                            &row[1..]
                        };
                        buffer.copy_i16_range_from_slice(&mut caller, 0, coords)?;
                        return Ok(2);
                    }
                    if message == "viewport"
                        && let Some(buffer) = input.as_ref()
                    {
                        let Some(size) = *display.viewport.lock_unpoisoned() else {
                            return Ok(0);
                        };
                        wasmtime::ensure!(buffer.len(&mut caller)? == 2, "invalid viewport buffer");
                        buffer.copy_i16_range_from_slice(&mut caller, 0, &size)?;
                        return Ok(2);
                    }
                    let message = if let Some(id) = message.strip_prefix("icon\t") {
                        let pixels = pixels.ok_or_else(|| wasmtime::Error::msg("missing icon pixels"))?;
                        canvas::icon(&mut caller, id, pixels)?
                    } else if let Some(args) = message.strip_prefix("tile\t") {
                        let pixels = pixels.ok_or_else(|| wasmtime::Error::msg("missing tile pixels"))?;
                        canvas::tile(&mut caller, args, pixels)?
                    } else {
                        message
                    };
                    (wire::TEXT, message.into_bytes())
                } else if let Some(image) = pixels {
                    let len = image.len(&mut caller)? as usize;
                    wasmtime::ensure!(len <= 32 * 1024 * 1024, "browser image too large");
                    let mut data = vec![0; len];
                    image.copy_i8_range_to_slice(&mut caller, 0, &mut data)?;
                    (wire::BINARY, data)
                } else {
                    let Some(buffer) = input else {
                        wasmtime::bail!("missing browser event buffer")
                    };
                    return display.read_event(&mut caller, buffer, None);
                };
                if display.output.blocking_send(frame).is_err() {
                    return Ok(-1);
                }
                // A message with a result buffer is a synchronous font query.
                // Leave normal input queued for the next event dispatch.
                let Some(buffer) = input else { return Ok(0) };
                let reply = display
                    .replies
                    .lock_unpoisoned()
                    .recv_timeout(std::time::Duration::from_secs(15))?;
                wasmtime::ensure!(
                    reply.len() == buffer.len(&mut caller)? as usize,
                    "invalid font reply"
                );
                buffer.copy_i16_range_from_slice(&mut caller, 0, &reply)?;
                Ok(reply.len() as i32)
            },
        )?;
        Ok(())
    }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum BrowserValue {
    Text(String),
    Metrics(Vec<i32>),
    Selection {
        text: String,
        start: u16,
        end: u16,
        backward: bool,
    },
    Bounds(Vec<(u16, u16, i32, i32, i32, i32)>),
    ScreenBounds(Vec<(u16, u16, i32, i32, i32, i32, i32, i32)>),
    Grid {
        origin: [i32; 2],
        rtl: bool,
        axes: [Vec<(i32, f64)>; 2],
    },
}

fn browser_event(text: &str) -> Result<Vec<u16>> {
    let (id, op, value): (u16, u16, BrowserValue) = serde_json::from_str(text)?;
    let mut event = vec![id, op];
    match (op, value) {
        (30, BrowserValue::Metrics(coords)) if id == 0 => {
            ensure!(
                coords.is_empty() || (coords.len() <= 2 + 3 * 4096 && coords.len() % 3 == 2),
                "invalid pointer report"
            );
            for n in coords {
                event.push(u16::try_from(n).context("invalid pointer coordinate")?);
            }
        }
        (19, BrowserValue::Metrics(coords)) => {
            ensure!(coords.len() == 2, "invalid popup coordinates");
            for n in coords {
                event.push(u16::try_from(n).context("invalid popup position")?);
            }
        }
        (16, BrowserValue::Text(value)) => {
            // Phase, component-relative coordinates, action, locality, optional plain text.
            event.extend(value.encode_utf16());
            ensure!((7..=8199).contains(&event.len()), "invalid drag event size");
            ensure!(
                (1..=7).contains(&event[2]) && event[5] <= 2 && event[6] <= 1,
                "invalid drag event"
            );
            ensure!(
                event.len() == 7 || (event[2] == 5 && event[6] == 0),
                "unexpected drag data"
            );
        }
        (8, BrowserValue::Text(value)) => {
            event[1] = match value.as_str() {
                "minimize" => 26,
                "maximize" => 27,
                "restore" => 28,
                "title" => 35,
                _ => 8,
            };
        }
        (10, BrowserValue::Text(value)) if value.matches(',').count() == 3 => {
            // A malformed drag must leave the last accepted bounds intact.
            // Return a normal snapshot to acknowledge the pointer release.
            event[1] = 24;
            let mut parts = value.split(',').map(str::parse::<i32>);
            if let (Some(Ok(x)), Some(Ok(y)), Some(Ok(w)), Some(Ok(h))) =
                (parts.next(), parts.next(), parts.next(), parts.next())
                && w > 0
                && h > 0
            {
                event[1] = 29;
                for n in [x, y, w, h] {
                    event.extend([n as u16, (n >> 16) as u16]);
                }
            }
        }
        (10, BrowserValue::Text(value)) if value.contains(',') => {
            let (x, y) = value.split_once(',').context("invalid scroll position")?;
            event[1] = 20;
            for coord in [x, y] {
                let n = coord.parse::<i32>().context("invalid scroll coordinate")?;
                event.extend([n as u16, (n >> 16) as u16]);
            }
        }
        (10, BrowserValue::Text(value)) => {
            let (width, height) = value.split_once('x').context("invalid applet viewport")?;
            for axis in [width, height] {
                let size = axis.parse::<u16>().context("invalid applet size")?;
                ensure!((1..=4096).contains(&size), "invalid applet size");
                event.push(size);
            }
        }
        (4 | 5, BrowserValue::Text(value)) => {
            let n = value.parse::<i32>().context("invalid control value")?;
            let value = if op == 4 {
                ensure!(n != 0 && n != i32::MIN, "invalid option");
                n.abs() - 1
            } else {
                n
            };
            event.extend([value as u16, (value >> 16) as u16]);
            if op == 4 {
                event.push((n > 0) as u16);
            }
        }
        (1..=3 | 6 | 7 | 9 | 17 | 18, BrowserValue::Text(value)) => {
            ensure!(text.len() <= 32768, "browser event exceeds limit");
            event.extend(value.encode_utf16());
            ensure!(event.len() <= 8194, "text exceeds limit");
        }
        (
            1 | 2,
            BrowserValue::Selection {
                text,
                start,
                end,
                backward,
            },
        ) => {
            // Preserve the legacy text-only protocol. The guest receives
            // action/edit plus selection as a single dispatch.
            event[1] = op + 13;
            event.extend([start, end, backward as u16]);
            event.extend(text.encode_utf16());
            ensure!(event.len() <= 8197, "text exceeds limit");
            ensure!(
                start <= end && usize::from(end) <= event.len() - 5,
                "invalid selection"
            );
        }
        (21 | 24, BrowserValue::Text(value)) if id == 0 && value.is_empty() => {}
        (11 | 22, BrowserValue::Grid { origin, rtl, axes }) => {
            // Guest layout queries read low words first from the char buffer.
            ensure!(axes.iter().all(|a| a.len() <= 4096), "too many grid tracks");
            for n in origin {
                event.extend([n as u16, (n >> 16) as u16]);
            }
            event.extend([rtl as u16, axes[0].len() as u16, axes[1].len() as u16]);
            for (size, weight) in axes.into_iter().flatten() {
                ensure!(
                    size >= 0 && weight.is_finite() && weight >= 0.0,
                    "invalid grid track"
                );
                event.extend([size as u16, (size >> 16) as u16]);
                let bits = weight.to_bits();
                for shift in [0, 16, 32, 48] {
                    event.push((bits >> shift) as u16);
                }
            }
        }
        (13, BrowserValue::Metrics(values)) if id == 0 => {
            ensure!(
                matches!(values.len(), 3 | 256),
                "invalid font metrics count"
            );
            for n in values {
                ensure!(n >= 0, "negative font metric");
                event.extend([n as u16, (n >> 16) as u16]);
            }
        }
        (33 | 34, BrowserValue::Metrics(values)) if id != 0 => {
            ensure!(
                values.len() == 9 && values.iter().all(|&v| v >= 0)
                    && values[5] <= values[7] && values[6] <= values[8],
                "invalid scroll pane measurements"
            );
            for n in values {
                event.extend([n as u16, (n >> 16) as u16]);
            }
        }
        (31 | 32, BrowserValue::ScreenBounds(rows)) => {
            ensure!(!rows.is_empty() && rows.len() <= 4096, "invalid bounds count");
            for (child, parent, x, y, width, height, dx, dy) in rows {
                ensure!(width >= 0 && height >= 0, "invalid component size");
                event.extend([child, parent]);
                for n in [x, y, width, height, dx, dy] {
                    event.extend([n as u16, (n >> 16) as u16]);
                }
            }
        }
        (12 | 23, BrowserValue::Bounds(rows)) => {
            ensure!(
                !rows.is_empty() && rows.len() <= 4096,
                "invalid bounds count"
            );
            for (child, parent, x, y, width, height) in rows {
                ensure!(width >= 0 && height >= 0, "invalid component size");
                event.extend([child, parent]);
                for n in [x, y, width, height] {
                    event.extend([n as u16, (n >> 16) as u16]);
                }
            }
        }
        _ => bail!("invalid event"),
    }
    Ok(event)
}

async fn session(
    socket: TokioIo<hyper::upgrade::Upgraded>,
    input: std::sync::mpsc::SyncSender<Vec<u16>>,
    metrics: std::sync::mpsc::SyncSender<Vec<u16>>,
    layout: std::sync::mpsc::SyncSender<Vec<u16>>,
    pointer: Arc<Mutex<Vec<u16>>>,
    mut frames: mpsc::Receiver<Frame>,
) -> Result<()> {
    use wire::Incoming::*;
    let (mut reader, mut writer) = tokio::io::split(socket);
    let mut decoder = wire::Decoder::server();
    let mut text = String::new();
    loop {
        // Preserve partial frame reads across concurrent display updates.
        let next = decoder.next(&mut reader);
        tokio::pin!(next);
        let message = loop {
            tokio::select! {
                incoming = &mut next => break incoming?,
                frame = frames.recv() => {
                    let Some((kind,mut payload)) = frame else {
                        wire::write_frame(&mut writer,wire::CLOSE,true,&mut 1000u16.to_be_bytes(),false).await?;
                        return Ok(());
                    };
                    wire::write_frame(&mut writer,kind,true,&mut payload,false).await?;
                }
            }
        };
        match message {
            None => break,
            Some(Close(code, reason)) => {
                wire::write_frame(
                    &mut writer,
                    wire::CLOSE,
                    true,
                    &mut wire::close_payload(code, reason.as_bytes()),
                    false,
                )
                .await?;
                break;
            }
            Some(Ping(mut data)) => {
                wire::write_frame(&mut writer, wire::PONG, true, &mut data, false).await?
            }
            Some(Pong(_)) => (),
            Some(Binary(..)) => bail!("expected text input"),
            Some(Text(chunk, last)) => {
                text.push_str(&chunk);
                // Allow one atomic report of both axes, including fractional weights.
                ensure!(text.len() <= 384 * 1024, "browser message exceeds limit");
                if !last {
                    continue;
                }
                let mut event = browser_event(&text)?;
                text.clear();
                if event[1] == 30 {
                    // A position sample is independent of the event loop. It
                    // neither dispatches a Java event nor requests a snapshot.
                    *pointer.lock_unpoisoned() = event.split_off(2);
                } else if matches!(event[1], 21..=23 | 32 | 34) {
                    // Keep synchronous measurements separate from queued user input.
                    event[1] = match event[1] {
                        34 => 33,
                        32 => 31,
                        21 => 21,
                        op => op - 11,
                    };
                    layout
                        .try_send(event)
                        .context("layout report queue full or closed")?;
                } else if event[1] == 13 {
                    metrics
                        .try_send(event[2..].to_vec())
                        .context("unexpected font metrics")?;
                } else {
                    input
                        .try_send(event)
                        .context("browser event queue full or closed")?;
                }
            }
        }
    }
    Ok(())
}
