//! Runs a component's WASI request and response through the WasmGC WAR runtime.

use std::{
    path::PathBuf,
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
};

use anyhow::{Context, Result};
use hyper::{
    Request, Response, StatusCode, Uri, Version,
    body::{Body, Bytes, Frame},
    header::{self, HeaderValue},
    http::Extensions,
};
use unjw::wasm::BINARY_SERVLET_RUNTIME;
use tokio::sync::{mpsc, oneshot};
use wasmtime::{
    Store,
    component::{Linker, Resource},
};
use wasmtime_wasi::WasiCtx;
use wasmtime_wasi::p2::{InputStream, Pollable, StreamError};
use wasmtime_wasi_http::{
    Error, ErrorResponse, WasiBody, WasiHttpCtxView, WasiHttpView,
    p2::{
        bindings::{
            Proxy,
            http::types::{ErrorCode, HostIncomingRequest as _, Scheme},
        },
        body::{HostFutureTrailers, HostIncomingBody},
        types::{HostIncomingRequest, HostResponseOutparam},
    },
};

use super::{
    BinaryRunner, BinaryWorker, HostState, RequestBodyKind, binary_servlet, empty_response,
    serve_binary,
};
use crate::runtime_cli::{
    aot_cache, engine, servlet_connection::SocketConnection, servlet_realm::Realm,
    servlet_transport::HttpsRedirect,
};

pub(super) struct Deployment {
    store: Store<Host>,
    proxy: Proxy,
    runner: Option<BinaryRunner>,
}

struct Host {
    http: HostState,
    servlet: BinaryWorker,
    transport: Option<Transport>,
}

impl WasiHttpView for Host {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        self.http.http()
    }
}

impl Deployment {
    pub(super) async fn instantiate(
        bytes: &[u8],
        core: &[u8],
        context_path: &str,
        max_accept_languages: Option<i32>,
        directories: &[(PathBuf, String)],
        environment: &[(String, String)],
        realm: Realm,
        https_redirect: Option<HttpsRedirect>,
        telemetry: Option<crate::runtime_cli::otlp::Sender>,
        cache: Option<&aot_cache::Cache>,
    ) -> Result<Self> {
        let engine = engine(false)?;
        let component = aot_cache::component(&engine, bytes, cache)?;
        let mut linker = Linker::new(&engine);
        wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker)?;
        linker.instance(BINARY_SERVLET_RUNTIME)?.func_wrap_async(
            "handle",
            |mut store,
             (request, response): (
                Resource<HostIncomingRequest>,
                Resource<HostResponseOutparam>,
            )| {
                Box::new(async move {
                    let host: &mut Host = store.data_mut();
                    let response = host.http.table.delete(response)?;
                    let request = host.request(request)?;
                    let reply = serve_binary(
                        host.servlet.clone(),
                        request.map(RequestBodyKind::boxed),
                        None,
                    )
                    .await;
                    (response.send)(reply.map_err(|_| ErrorCode::ConnectionTerminated));
                    Ok(())
                })
            },
        )?;
        let pre = linker.instantiate_pre(&component)?;
        let routes =
            binary_servlet::routes(core).context("reading packaged binary Servlet mappings")?;
        let servlet = tokio::task::block_in_place(|| {
            binary_servlet::Deployment::instantiate(
                core,
                Default::default(),
                routes,
                context_path,
                max_accept_languages,
                environment,
                directories,
                realm,
                https_redirect,
                telemetry,
                cache,
            )
        })?;
        let runner = BinaryRunner::spawn(servlet, false);
        let worker = runner.worker();
        let mut store = Store::new(
            &engine,
            Host {
                http: HostState::new(WasiCtx::builder().build()),
                servlet: worker,
                transport: None,
            },
        );
        let instance = pre.instantiate_async(&mut store).await?;
        let proxy = Proxy::new(&mut store, &instance)?;
        Ok(Self {
            store,
            proxy,
            runner: Some(runner),
        })
    }

    pub(super) async fn expire_sessions(&mut self) -> Result<()> {
        self.store.data().servlet.expire_sessions();
        Ok(())
    }

    pub(super) async fn stop(&mut self) -> Result<()> {
        if let Some(runner) = self.runner.take() {
            return runner.stop().await;
        }
        Ok(())
    }

    pub(super) async fn handle<B>(
        mut deployment: tokio::sync::OwnedMutexGuard<Self>,
        request: Request<B>,
    ) -> Response<WasiBody>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        let (send, receive) = oneshot::channel();
        tokio::spawn(async move {
            let Self { store, proxy, .. } = &mut *deployment;
            let scheme = match request.extensions().get::<SocketConnection>() {
                Some(sockets) if sockets.is_secure() => Scheme::Https,
                _ => Scheme::Http,
            };
            let transport = Transport::new(&request);
            let request = match store
                .data_mut()
                .http()
                .new_incoming_request(scheme, request)
            {
                Ok(request) => request,
                Err(error) => {
                    let status = error
                        .downcast_ref::<ErrorResponse>()
                        .map_or(StatusCode::INTERNAL_SERVER_ERROR, ErrorResponse::status);
                    let _ = send.send(Ok(empty_response(status)));
                    return;
                }
            };
            let result = async {
                let response = store.data_mut().http().new_response_outparam(send)?;
                store.data_mut().transport = Some(transport);
                proxy
                    .wasi_http_incoming_handler()
                    .call_handle(&mut *store, request, response)
                    .await
            }
            .await;
            store.data_mut().transport = None;
            if let Err(error) = result {
                eprintln!("error calling binary Servlet component: {error:#}");
            }
        });
        match receive.await {
            Ok(Ok(response)) => response,
            _ => empty_response(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

impl Host {
    fn request(
        &mut self,
        id: Resource<HostIncomingRequest>,
    ) -> wasmtime::Result<Request<Incoming>> {
        let transport = self.transport.take().unwrap_or_default();
        let mut http = self.http();
        let id_ref = || Resource::new_borrow(id.rep());
        let method = http.method(id_ref())?;
        let target = http.path_with_query(id_ref())?;
        let authority = http.authority(id_ref())?;
        let scheme = http.scheme(id_ref())?;
        let headers = http.headers(id_ref())?;
        let mut headers = hyper::HeaderMap::from(http.table.delete(headers)?);
        let body = http.table.delete(id)?.body;
        let mut uri = Uri::builder();
        match (target.as_deref(), authority.as_deref()) {
            (Some("*"), _) => uri = uri.path_and_query("*"),
            (Some(path), Some(authority)) => {
                uri = uri
                    .scheme(if matches!(scheme, Some(Scheme::Https)) {
                        "https"
                    } else {
                        "http"
                    })
                    .authority(authority)
                    .path_and_query(path);
            }
            (Some(path), None) => uri = uri.path_and_query(path),
            (None, Some(authority)) => uri = uri.authority(authority),
            (None, None) => uri = uri.path_and_query("/"),
        }
        if let Some(host) = transport.host {
            headers.insert(header::HOST, host);
        }
        for value in transport.transfer_encoding {
            headers.append(header::TRANSFER_ENCODING, value);
        }
        let mut request = Request::new(Incoming {
            body: body.filter(|_| !transport.empty),
            frames: None,
        });
        *request.method_mut() = method.try_into()?;
        *request.uri_mut() = uri.build()?;
        *request.version_mut() = transport.version;
        *request.headers_mut() = headers;
        *request.extensions_mut() = transport.extensions;
        Ok(request)
    }
}

// WASI HTTP has no version, connection address, or raw HTTP/1 framing fields.
// Preserve them when the embedding listener knows them.
#[derive(Default)]
struct Transport {
    version: Version,
    extensions: Extensions,
    host: Option<HeaderValue>,
    transfer_encoding: Vec<HeaderValue>,
    empty: bool,
}

impl Transport {
    fn new<B: Body>(request: &Request<B>) -> Self {
        let mut extensions = request.extensions().clone();
        extensions.remove::<hyper::upgrade::OnUpgrade>();
        Self {
            version: request.version(),
            extensions,
            host: request.headers().get(header::HOST).cloned(),
            transfer_encoding: request
                .headers()
                .get_all(header::TRANSFER_ENCODING)
                .iter()
                .cloned()
                .collect(),
            empty: request.body().is_end_stream(),
        }
    }
}

type BodyFrame = std::result::Result<Frame<Bytes>, Error>;

struct Incoming {
    body: Option<HostIncomingBody>,
    frames: Option<mpsc::Receiver<BodyFrame>>,
}

impl Body for Incoming {
    type Data = Bytes;
    type Error = Error;

    fn is_end_stream(&self) -> bool {
        self.body.is_none()
            && self
                .frames
                .as_ref()
                .is_none_or(|frames| frames.is_closed() && frames.is_empty())
    }

    fn poll_frame(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<BodyFrame>> {
        if let Some(body) = self.body.take() {
            let (send, frames) = mpsc::channel(1);
            self.frames = Some(frames);
            tokio::spawn(copy_frames(body, send));
        }
        match &mut self.frames {
            Some(frames) => frames.poll_recv(cx),
            None => Poll::Ready(None),
        }
    }
}

async fn copy_frames(mut body: HostIncomingBody, send: mpsc::Sender<BodyFrame>) {
    let Some(mut stream) = body.take_stream() else {
        return;
    };
    while let Ok(slot) = send.reserve().await {
        let chunk = tokio::select! {
            _ = send.closed() => return,
            result = stream.blocking_read(8192) => result,
        };
        match chunk {
            Ok(bytes) if bytes.is_empty() => continue,
            Ok(bytes) => {
                slot.send(Ok(Frame::data(bytes)));
            }
            Err(StreamError::Closed) => break,
            Err(error) => {
                slot.send(Err(Error::InternalError(Some(error.to_string()))));
                return;
            }
        }
    }
    drop(stream);
    let mut trailers = body.into_future_trailers();
    tokio::select! {
        _ = send.closed() => return,
        () = trailers.ready() => {}
    }
    match trailers {
        HostFutureTrailers::Done(Ok(Some(fields))) => {
            let _ = send.send(Ok(Frame::trailers(fields))).await;
        }
        HostFutureTrailers::Done(Err(error)) => {
            let error = Arc::try_unwrap(error)
                .unwrap_or_else(|error| Error::InternalError(Some(error.to_string())));
            let _ = send.send(Err(error)).await;
        }
        _ => {}
    }
}
