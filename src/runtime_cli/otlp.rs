//! Host spans and application records. Only an explicit launcher argument can select a collector.
use super::http_host::Routing;
#[cfg(feature = "compiler")]
use super::network;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, Uri, body::Bytes};
use serde_json::{Value, json};
use std::time::{Duration, Instant, SystemTime};
use tokio::{sync::mpsc, time::timeout};
use wasmtime_wasi::runtime;
use wasmtime_wasi_http::{Error, WasiHttpHooks};

const TIMEOUT: Duration = Duration::from_secs(3);
const BATCH: usize = 128;

#[derive(Clone)]
pub(super) struct Endpoint(Uri);

impl Endpoint {
    #[cfg(feature = "compiler")]
    pub(super) fn parse(input: &str, app: &[u8]) -> Result<Self, String> {
        let core = unjw::wasm::binary_servlet_component_core(app).unwrap_or(app);
        if !unjw::wasm::uses_bundled_opentelemetry(core) {
            return Err(
                "--otlp-endpoint requires a deployment built with --enable-opentelemetry".into(),
            );
        }
        let invalid =
            "--otlp-endpoint requires an HTTPS base URL without credentials, query or fragment";
        let uri: Uri = input.parse().map_err(|_| invalid)?;
        let authority = uri.authority().ok_or(invalid)?;
        if uri.scheme_str() != Some("https")
            || input.contains(['#', '?', '\\'])
            || authority.as_str().contains('@')
            || authority.host().is_empty()
            || (authority.as_str() != authority.host() && authority.port_u16().unwrap_or(0) == 0)
        {
            return Err(invalid.into());
        }
        let endpoint = format!("{}/v1/traces", input.trim_end_matches('/'))
            .parse()
            .map_err(|_| invalid)?;
        network::check_http_target(&endpoint)
            .map_err(|_| "--otlp-endpoint denied by --allow-outgoing")?;
        Ok(Self(endpoint))
    }

    #[cfg(feature = "compiler")]
    pub(super) fn command(self, start: Start, failed: bool) {
        let span = start.finish(Operation::Command(failed));
        runtime::in_tokio(async {
            self.export(&mut Routing::default(), &[span]).await;
        });
    }

    pub(super) fn start(self) -> (Sender, tokio::task::JoinHandle<()>) {
        let (tx, mut rx) = mpsc::channel(2048);
        let task = tokio::spawn(async move {
            let mut routing = Routing::default();
            let mut batch = Vec::with_capacity(BATCH);
            while let Some(first) = rx.recv().await {
                batch.push(first);
                let _ = timeout(Duration::from_millis(200), async {
                    while batch.len() < BATCH {
                        let Some(span) = rx.recv().await else { break };
                        batch.push(span);
                    }
                })
                .await;
                let mut spans = Vec::new();
                let mut logs = Vec::new();
                for item in batch.drain(..) {
                    match item {
                        Record::Span(span) => spans.push(span),
                        Record::Log(log) => logs.push(log),
                    }
                }
                if !spans.is_empty() {
                    self.export(&mut routing, &spans).await;
                }
                if !logs.is_empty() {
                    let count = logs.len();
                    if !matches!(timeout(TIMEOUT, self.logs(&mut routing, logs)).await, Ok(Some(()))) {
                        eprintln!("unjw: OTLP log export failed for {count} record(s)");
                    }
                }
            }
        });
        (Sender(tx), task)
    }

    async fn export(&self, routing: &mut Routing, spans: &[Span]) {
        if !matches!(
            timeout(TIMEOUT, self.post(routing, spans)).await,
            Ok(Some(()))
        ) {
            eprintln!("unjw: OTLP trace export failed for {} span(s)", spans.len());
        }
    }

    async fn post(&self, routing: &mut Routing, spans: &[Span]) -> Option<()> {
        let records = spans.iter().map(Span::record).collect::<Option<Vec<_>>>()?;
        let data = serde_json::to_vec(&json!({"resourceSpans":[{
            "resource":{"attributes":[{"key":"service.name","value":{"stringValue":"unjw"}}]},
            "scopeSpans":[{"scope":{"name":"unjw.runtime"},"spans":records}]
        }]}))
        .ok()?;
        Self::send(routing, &self.0, data, "rejectedSpans").await
    }

    async fn logs(&self, routing: &mut Routing, logs: Vec<Vec<u8>>) -> Option<()> {
        let base = self.0.to_string();
        let uri: Uri = format!("{}logs", base.strip_suffix("traces")?).parse().ok()?;
        // Each scope is already encoded on the guest thread. Avoid parsing a
        // potentially deeply nested body again when assembling the batch.
        let mut data = br#"{"resourceLogs":[{"resource":{"attributes":[{"key":"service.name","value":{"stringValue":"unjw"}}]},"scopeLogs":["#.to_vec();
        for (index, scope) in logs.into_iter().enumerate() {
            if index != 0 {
                data.push(b',');
            }
            data.extend_from_slice(&scope);
        }
        data.extend_from_slice(b"]}]}");
        Self::send(routing, &uri, data, "rejectedLogRecords").await
    }

    async fn send(routing: &mut Routing, uri: &Uri, data: Vec<u8>, rejected_key: &str) -> Option<()> {
        let request = Request::post(uri)
            .header("content-type", "application/json")
            .header("accept", "application/json")
            .header("content-length", data.len())
            .body(
                Full::new(Bytes::from(data))
                    .map_err(|never| -> Error { match never {} })
                    .boxed_unsync(),
            )
            .ok()?;
        let (response, io) =
            Box::into_pin(routing.send_request(request, None, Box::new(async { Ok(()) })))
                .await
                .ok()?;
        let _driver = runtime::spawn(Box::into_pin(io));
        if response.status() != hyper::StatusCode::OK
            || !response
                .headers()
                .get("content-type")?
                .to_str()
                .ok()?
                .split(';')
                .next()?
                .trim()
                .eq_ignore_ascii_case("application/json")
        {
            return None;
        }
        let bytes = Limited::new(response.into_body(), 65536)
            .collect()
            .await
            .ok()?
            .to_bytes();
        let reply: Value = serde_json::from_slice(&bytes).ok()?;
        let reply = reply.as_object()?;
        if let Some(partial) = reply.get("partialSuccess") {
            let rejected = partial.get(rejected_key);
            if rejected.is_some_and(|n| n != "0" && n != 0) {
                return None;
            }
            if partial["errorMessage"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
            {
                eprintln!("unjw: OTLP collector reported a warning");
            }
        }
        Some(())
    }
}

enum Record {
    Span(Span),
    Log(Vec<u8>),
}

#[derive(Clone)]
pub(super) struct Sender(mpsc::Sender<Record>);

impl Sender {
    pub(super) fn request(&self, start: Start, method: &'static str, status: Option<u16>) {
        self.enqueue(Record::Span(start.finish(Operation::Server(method, status))));
    }

    pub(super) fn log(&self, log: Vec<u8>) {
        self.enqueue(Record::Log(log));
    }

    fn enqueue(&self, record: Record) {
        // Never stall an application thread waiting for a collector.
        if self.0.try_send(record).is_err() {
            static WARNED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!("unjw: dropping OTLP records because the export queue is unavailable");
            }
        }
    }
}

pub(super) async fn flush(mut task: tokio::task::JoinHandle<()>) {
    if timeout(TIMEOUT, &mut task).await.is_err() {
        task.abort();
        eprintln!("unjw: timed out flushing OTLP records");
    }
}

pub(super) struct Start(u64, Instant);

impl Start {
    pub(super) fn now() -> Self {
        let wall = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        Self(wall.as_nanos() as u64, Instant::now())
    }

    fn finish(self, op: Operation) -> Span {
        Span {
            op,
            start: self.0,
            end: self.0.saturating_add(self.1.elapsed().as_nanos() as u64),
        }
    }
}

// Do not include arguments, request targets, arbitrary methods, headers or error text.
pub(super) fn method(method: &hyper::Method) -> &'static str {
    match *method {
        hyper::Method::GET => "GET",
        hyper::Method::HEAD => "HEAD",
        hyper::Method::POST => "POST",
        hyper::Method::PUT => "PUT",
        hyper::Method::DELETE => "DELETE",
        hyper::Method::CONNECT => "CONNECT",
        hyper::Method::OPTIONS => "OPTIONS",
        hyper::Method::TRACE => "TRACE",
        hyper::Method::PATCH => "PATCH",
        _ => "_OTHER",
    }
}

enum Operation {
    #[cfg(feature = "compiler")]
    Command(bool),
    Server(&'static str, Option<u16>),
}

struct Span {
    op: Operation,
    start: u64,
    end: u64,
}

impl Span {
    fn record(&self) -> Option<Value> {
        let mut ids = [0; 24];
        crate::runtime_cli::entropy::rand_bytes(&mut ids).ok()?;
        let trace = u128::from_be_bytes(ids[..16].try_into().ok()?);
        let span = u64::from_be_bytes(ids[16..].try_into().ok()?);
        if trace == 0 || span == 0 {
            return None;
        }
        let mut attributes = vec![];
        let (kind, name, failed) = match self.op {
            #[cfg(feature = "compiler")]
            Operation::Command(failed) => (1, "unjw.run", failed),
            Operation::Server(method, status) => {
                attributes
                    .push(json!({"key":"http.request.method","value":{"stringValue":method}}));
                if let Some(status) = status {
                    attributes.push(json!({"key":"http.response.status_code","value":{"intValue":status.to_string()}}));
                }
                (
                    2,
                    if method == "_OTHER" { "HTTP" } else { method },
                    status.is_none_or(|s| s >= 500),
                )
            }
        };
        Some(json!({
            "traceId":format!("{trace:032x}"), "spanId":format!("{span:016x}"),
            "name":name, "kind":kind, "flags":1,
            "startTimeUnixNano":self.start.to_string(), "endTimeUnixNano":self.end.to_string(),
            "attributes":attributes, "status":{"code":if failed {2} else {0}}
        }))
    }
}
