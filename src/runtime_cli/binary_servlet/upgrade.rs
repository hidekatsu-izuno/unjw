//! HTTP/1.1 transport handoff to a Java Servlet protocol handler.

use std::{
    future::{Future, pending, poll_fn},
    pin::Pin,
    task::{Context, Poll, ready},
};

use http_body_util::BodyExt;
use hyper::{
    Request, StatusCode, Version,
    body::{Body, Bytes, Frame},
    header::{self, HeaderValue},
    upgrade::{OnUpgrade, Upgraded},
};
use hyper_util::rt::TokioIo;
use unjw::wasm::archive_runtime as abi;
use tokio::{
    io::{self, AsyncRead, AsyncWriteExt, ReadBuf},
    sync::watch,
};
use wasmtime::{Caller, EqRef, Linker, OwnedRooted, RootScope, Rooted, TypedFunc};
use wasmtime_wasi_http::Error;

use crate::runtime_cli::http_upgrade::{protocol,tokens};
use super::{
    Deployment, Exchange, Host, active,
    asynchronous::take_throwable,
    response_output::{COPY_SIZE, Delivery, OutputEvent, flush_pending},
    sessions,
};

type Handler = OwnedRooted<EqRef>;
type GuestRef = Option<Rooted<EqRef>>;
type Socket = TokioIo<Upgraded>;

pub(super) enum State {
    Unavailable,
    Offered(OnUpgrade),
    Selected(OnUpgrade, Handler),
    Active { closing: bool },
}

impl State {
    pub(super) fn selected(&self) -> bool {
        matches!(self, Self::Selected(..))
    }

    pub(super) fn active(&self) -> bool {
        matches!(self, Self::Active { closing: false })
    }
}

pub(super) fn offered<B>(request: &mut Request<B>) -> State {
    if request.version() == Version::HTTP_11
        && request.extensions().get::<OnUpgrade>().is_some()
        && tokens(request.headers(), header::CONNECTION)
            .any(|value| value.eq_ignore_ascii_case("upgrade"))
        && tokens(request.headers(), header::UPGRADE).any(protocol)
    {
        return State::Offered(hyper::upgrade::on(request));
    }
    State::Unavailable
}

fn selection(exchange: &Exchange) -> Option<HeaderValue> {
    let mut offered =
        tokens(&exchange.request_headers, header::UPGRADE).filter(|value| protocol(value));
    let name = match exchange.headers.get(header::UPGRADE) {
        Some(value) => {
            let name = value.to_str().ok()?.trim();
            offered.find(|candidate| candidate.eq_ignore_ascii_case(name))?;
            name
        }
        None => offered.next()?,
    };
    HeaderValue::from_str(name).ok()
}

pub(in crate::runtime_cli) struct Handshake {
    on: OnUpgrade,
    handler: Handler,
    exchange: Exchange,
}

pub(super) fn finish_http(mut exchange: Exchange, succeeded: bool) -> Option<Handshake> {
    if exchange.defers_upgrade_response() {
        if succeeded && let Some(selected) = selection(&exchange) {
            exchange.headers.insert(header::UPGRADE, selected);
            exchange
                .headers
                .insert(header::CONNECTION, HeaderValue::from_static("upgrade"));
            exchange.headers.remove(header::CONTENT_LENGTH);
            exchange.headers.remove(header::TRANSFER_ENCODING);
            exchange.body.clear();
            let State::Selected(on, handler) =
                std::mem::replace(&mut exchange.upgrade, State::Unavailable)
            else {
                unreachable!("selected HTTP upgrade");
            };
            if exchange.finish_response(true) {
                return Some(Handshake {
                    on,
                    handler,
                    exchange,
                });
            }
            return None;
        }
        exchange.committed = false;
        exchange.closed = false;
        exchange.send_error(if succeeded { 400 } else { 500 }, None);
    }
    exchange.finish_response(succeeded);
    None
}

impl Exchange {
    pub(super) fn defers_upgrade_response(&self) -> bool {
        self.upgrade.selected() && self.status == StatusCode::SWITCHING_PROTOCOLS
    }
}

pub(super) struct Exports {
    init: TypedFunc<(i64, GuestRef), ()>,
    destroy: TypedFunc<GuestRef, ()>,
}

impl Exports {
    pub(super) fn from_instance(
        store: &mut wasmtime::Store<Host>,
        instance: &wasmtime::Instance,
    ) -> anyhow::Result<Option<Self>> {
        let Some(init) = instance.get_func(&mut *store, abi::SERVLET_UPGRADE_INIT) else {
            return Ok(None);
        };
        Ok(Some(Self {
            init: init.typed(&*store)?,
            destroy: instance.get_typed_func(&mut *store, abi::SERVLET_UPGRADE_DESTROY)?,
        }))
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(abi::MODULE, abi::Import::ServletUpgrade.name(), action)?;
    Ok(())
}

fn action(
    mut caller: Caller<'_, Host>,
    token: i64,
    operation: i32,
    handler: GuestRef,
) -> wasmtime::Result<i32> {
    let Some(exchange) = active(&mut caller, token) else {
        return Ok(0);
    };
    if operation == abi::UPGRADE_CLOSE {
        if !matches!(exchange.upgrade, State::Active { .. }) {
            return Ok(0);
        }
        exchange.upgrade = State::Active { closing: true };
        exchange.request_body.closed = true;
        exchange.closed = true;
        if matches!(exchange.delivery, Delivery::Disconnected) {
            return Ok(1);
        }
        return Ok(i32::from(flush_pending(&mut caller, token)?));
    }
    if !matches!(exchange.upgrade, State::Offered(_))
        || exchange.is_committed()
        || exchange.including()
        || exchange.async_cycle.is_some()
        || exchange.async_dispatch_cycle.is_some()
    {
        return Ok(0);
    }
    if operation == abi::UPGRADE_CHECK {
        return Ok(1);
    }
    let Some(handler) = handler.filter(|_| operation == abi::UPGRADE_REGISTER) else {
        return Ok(0);
    };
    let handler = handler.to_owned_rooted(&mut caller)?;
    let exchange = active(&mut caller, token).expect("active HTTP upgrade");
    let State::Offered(on) = std::mem::replace(&mut exchange.upgrade, State::Unavailable) else {
        unreachable!("offered HTTP upgrade");
    };
    exchange.upgrade = State::Selected(on, handler);
    exchange.status = StatusCode::SWITCHING_PROTOCOLS;
    Ok(1)
}

impl Handshake {
    pub(in crate::runtime_cli) async fn run(
        self,
        worker: crate::runtime_cli::servlet_host::BinaryWorker,
        mut stopping: watch::Receiver<bool>,
    ) {
        let Self {
            on,
            handler,
            mut exchange,
        } = self;
        let socket = tokio::select! {
            socket = on => match socket {
                Ok(socket) => socket,
                Err(error) => {
                    eprintln!("error accepting Servlet protocol upgrade: {error:#}");
                    return;
                }
            },
            _ = stopped(&mut stopping) => return,
        };
        let (read, write) = io::split(TokioIo::new(socket));
        let (delivery, bytes) = Delivery::raw_socket();
        let mut write_stop = stopping.clone();
        let writer = tokio::spawn(async move {
            let mut write = write;
            let mut bytes = bytes;
            tokio::select! {
                result = async {
                    while let Some(frame) = bytes.recv().await {
                        write.write_all(&frame).await?;
                    }
                    write.shutdown().await
                } => {
                    if let Err(error) = result {
                        eprintln!("error writing Servlet upgraded connection: {error:#}");
                    }
                }
                _ = stopped(&mut write_stop) => {}
            }
        });
        let mut read_stop = stopping.clone();
        let body = SocketBody {
            read,
            eof: false,
            stop: Box::pin(async move { stopped(&mut read_stop).await }),
        }
        .boxed_unsync();
        exchange.request_body.frames = super::BodyFrames::new(body);
        exchange.request_body.trailers_possible = false;
        exchange.request_body.closed = false;
        exchange.request_body.end_notified = false;
        exchange.request_body.listener = None;
        exchange.write_listener = None;
        exchange.delivery = delivery;
        exchange.status = StatusCode::OK;
        exchange.method = hyper::Method::GET;
        exchange.headers.clear();
        exchange.body_sent = 0;
        exchange.committed = true;
        exchange.closed = false;
        exchange.upgrade = State::Active { closing: false };
        let mut connection = worker
            .call(move |instance| instance.start_upgrade(exchange, handler))
            .await
            .flatten();
        while let Some(mut active) = connection {
            let event = tokio::select! {
                event = active.wait() => event,
                _ = stopped(&mut stopping) => Event::Close,
            };
            connection = worker
                .call(move |instance| instance.resume_upgrade(active, event))
                .await
                .flatten();
        }
        let _ = writer.await;
    }
}

async fn stopped(receiver: &mut watch::Receiver<bool>) {
    let _ = receiver.wait_for(|&closed| closed).await;
}

struct SocketBody {
    read: io::ReadHalf<Socket>,
    eof: bool,
    stop: Pin<Box<dyn Future<Output = ()> + Send>>,
}

impl Body for SocketBody {
    type Data = Bytes;
    type Error = Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
        if self.eof || self.stop.as_mut().poll(cx).is_ready() {
            self.eof = true;
            return Poll::Ready(None);
        }
        let mut bytes = [0; COPY_SIZE];
        let mut buffer = ReadBuf::new(&mut bytes);
        match ready!(Pin::new(&mut self.read).poll_read(cx, &mut buffer)) {
            Ok(()) if !buffer.filled().is_empty() => Poll::Ready(Some(Ok(Frame::data(
                Bytes::copy_from_slice(buffer.filled()),
            )))),
            result => {
                self.eof = true;
                Poll::Ready(result.err().map(|_| Err(Error::ConnectionTerminated)))
            }
        }
    }

    fn is_end_stream(&self) -> bool {
        self.eof
    }
}

struct Connection {
    exchange: Exchange,
    handler: Handler,
}

enum Event {
    Read,
    Eof,
    Output,
    Disconnect,
    Close,
}

impl Connection {
    async fn wait(&mut self) -> Event {
        let closing = matches!(self.exchange.upgrade, State::Active { closing: true })
            || self.exchange.request_body.stream_finished();
        if closing && !self.exchange.output_draining() {
            return Event::Close;
        }
        let notify = !closing && self.exchange.notify_write();
        let request = &mut self.exchange.request_body;
        tokio::select! {
            event = self.exchange.delivery.wait_output(true, notify) => match event {
                OutputEvent::Writable | OutputEvent::Drained => Event::Output,
                OutputEvent::Disconnected => Event::Disconnect,
            },
            event = async {
                if closing {
                    return pending().await;
                }
                if request.listener.is_some() {
                    request.wait_for_read().await;
                    return Event::Read;
                }
                if poll_fn(|cx| request.frames.poll_fill(cx)).await.is_err() || request.frames.at_end() {
                    return Event::Eof;
                }
                pending().await
            } => event,
        }
    }
}

impl Deployment {
    fn start_upgrade(&mut self, mut exchange: Exchange, handler: Handler) -> Option<Connection> {
        let _java = self.store.data().archive.enter_java();
        let token = self.token.checked_add(1)?;
        self.token = token;
        exchange.token = token;
        self.store.data_mut().exchange = Some(exchange);
        let init = &self.upgrade.as_ref().expect("linked Servlet upgrade").init;
        let result = {
            let mut scope = RootScope::new(&mut self.store);
            let reference = handler.to_rooted(&mut scope);
            init.call(&mut scope, (token, Some(reference)))
        };
        if let Err(error) = result {
            self.upgrade_failure(&error);
            self.finish_upgrade(handler);
            None
        } else {
            Some(self.park_upgrade(handler))
        }
    }

    fn resume_upgrade(&mut self, connection: Connection, event: Event) -> Option<Connection> {
        let _java = self.store.data().archive.enter_java();
        let Connection { exchange, handler } = connection;
        self.store.data_mut().exchange = Some(exchange);
        let result = match event {
            Event::Read => self.async_read().map(|_| ()),
            Event::Eof => {
                self.active_exchange().request_body.closed = true;
                Ok(())
            }
            Event::Output => self.upgrade_output(),
            Event::Disconnect | Event::Close => {
                if matches!(event, Event::Disconnect) {
                    self.active_exchange().delivery = Delivery::Disconnected;
                    self.write_failed(None);
                }
                self.finish_upgrade(handler);
                return None;
            }
        };
        if let Err(error) = result {
            self.upgrade_failure(&error);
            self.finish_upgrade(handler);
            None
        } else {
            Some(self.park_upgrade(handler))
        }
    }

    fn upgrade_output(&mut self) -> wasmtime::Result<()> {
        self.update_output_position()?;
        let exchange = self.active_exchange();
        if !exchange.finish_closed_output() {
            return Err(wasmtime::Error::msg("upgraded Servlet output disconnected"));
        }
        if let Some(listener) = exchange.take_write_callback() {
            self.call_write_listener(&listener, 0, None)?;
        }
        Ok(())
    }

    fn upgrade_failure(&mut self, error: &wasmtime::Error) {
        let failure = if error.is::<wasmtime::ThrownException>() {
            take_throwable(&mut self.store).ok()
        } else {
            None
        };
        self.write_failed(failure.as_ref());
        eprintln!("error in Servlet upgrade handler: {error:#}");
    }

    fn park_upgrade(&mut self, handler: Handler) -> Connection {
        let exchange = self
            .store
            .data_mut()
            .exchange
            .take()
            .expect("upgraded connection");
        Connection { exchange, handler }
    }

    fn finish_upgrade(&mut self, handler: Handler) {
        let exchange = self.active_exchange();
        exchange.upgrade = State::Active { closing: true };
        exchange.request_body.closed = true;
        exchange.closed = true;
        let destroy = &self
            .upgrade
            .as_ref()
            .expect("linked Servlet upgrade")
            .destroy;
        let mut scope = RootScope::new(&mut self.store);
        let reference = handler.to_rooted(&mut scope);
        if let Err(error) = destroy.call(&mut scope, Some(reference)) {
            sessions::discard_exception(&mut scope, &error);
            eprintln!("error destroying Servlet upgrade handler: {error:#}");
        }
        drop(scope);
        let mut exchange = self
            .store
            .data_mut()
            .exchange
            .take()
            .expect("upgraded connection");
        exchange.finish_response(true);
    }
}
