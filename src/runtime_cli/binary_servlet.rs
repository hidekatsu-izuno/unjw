//! Embedded Wasmtime execution for Servlet deployments compiled from classfiles.

mod asynchronous;
mod context_resources;
mod cookies;
mod compute;
mod isolated;
mod local;
#[cfg(target_os = "linux")]
pub(super) mod timing;
pub(super) use isolated::PendingBatch;
mod dispatch;
mod error;
mod multipart;
pub(super) use multipart::form as multipart_form;
pub(super) mod parameters;
mod redirect_location;
mod request_beans;
mod request_headers;
mod request_identity;
mod request_locales;
mod request_origin;
mod response_encoding;
mod response_headers;
mod response_locale;
mod response_output;
mod response_trailers;
mod security;
mod session_urls;
mod sessions;
mod static_files;
mod trailers;
mod upgrade;

use anyhow::{Context, Result};
use http_body_util::{BodyExt, Full};
use hyper::{
    Method, Request, Response, StatusCode, Version,
    body::{Body, Bytes},
    header::{self, HeaderMap, HeaderName, HeaderValue},
    http::uri::{Authority, PathAndQuery},
};
use unjw::wasm::archive_runtime::{self as abi, Import, ServletMappings};
use std::{cell::OnceCell, path::PathBuf, sync::Arc};
use tokio::sync::oneshot;
use wasmtime::{Caller, Linker, Store, TypedFunc};
use wasmtime_wasi::WasiCtx;
use wasmtime_wasi_http::{Error, WasiBody};

use self::dispatch::{DefaultServlet, Dispatch, RequestPath, Routing};
use self::response_encoding::ResponseEncoding;
use self::response_output::{COPY_SIZE, Delivery, flush_pending};
use super::{
    archive::{
        self,
        http::{GuestArray, string},
        stages::{self, IoEvents},
    },
    http_io::{BodyFrames, GuestBytes, bytes_array},
    servlet_connection::{CloseConnection, SocketConnection},
    servlet_host::empty_response,
    servlet_path::RoutePath,
    servlet_routing::Mappings,
    servlet_tls,
};
pub(super) use asynchronous::Pending;
pub(super) use request_identity::ConnectionObject;
use static_files::StaticFastPath;
pub(super) use upgrade::Handshake;

// Published after startup. Connection tasks never borrow the Store or
// mutable deployment state while preparing another request.
pub(super) struct Ingress {
    context: String,
    paths: Arc<Mappings<u8>>,
    fast_static: Option<StaticFastPath>,
}

// Sample on the executing thread only. A parked continuation returns
// before the final sample and cannot span multiple workers here.
#[cfg(target_os = "linux")]
fn thread_cpu() -> std::time::Duration {
    use rustix::time::{ClockId, clock_gettime};
    let t = clock_gettime(ClockId::ThreadCPUTime);
    std::time::Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

pub(super) enum Prepared {
    Redirect,
    Dispatch {
        prefix_len: usize,
        normalized: Option<String>,
        index: Option<i32>,
    },
}

impl Prepared {
    pub(super) fn route_index(&self) -> Option<i32> {
        match self {
            Self::Dispatch { index, .. } => *index,
            Self::Redirect => None,
        }
    }
}

impl Ingress {
    pub(super) fn prepare<B>(
        &self,
        request: &Request<B>,
    ) -> std::ops::ControlFlow<std::io::Result<Response<WasiBody>>, Prepared> {
        use std::ops::ControlFlow::{Break, Continue};
        if request
            .extensions()
            .get::<CloseConnection>()
            .is_some_and(CloseConnection::requested)
        {
            return Break(Err(std::io::ErrorKind::ConnectionAborted.into()));
        }
        let raw = request.uri().path();
        let normalized = RoutePath::from_target(request.uri().path_and_query());
        let path = match &normalized {
            RoutePath::Invalid => return Break(Ok(empty_response(StatusCode::BAD_REQUEST))),
            RoutePath::RequestPath => raw,
            RoutePath::Normalized(path) => path.as_str(),
        };
        let Some(prefix) = super::servlet_path::context_prefix(raw, &self.context) else {
            return Break(Ok(empty_response(StatusCode::NOT_FOUND)));
        };
        let relative = if self.context.is_empty() {
            path
        } else if prefix == raw {
            // Session URL rewriting belongs to the owner.
            return Continue(Prepared::Redirect);
        } else {
            // A decoded or normalized path must remain inside this context.
            let Some(relative) = path
                .strip_prefix(self.context.as_str())
                .filter(|p| p.starts_with('/'))
            else {
                return Break(Ok(empty_response(StatusCode::NOT_FOUND)));
            };
            relative
        };
        if let Some(response) = self
            .fast_static
            .as_ref()
            .and_then(|s| s.try_serve(request, relative))
        {
            return Break(response);
        }
        let index = self.paths.select(relative.as_bytes());
        Continue(Prepared::Dispatch {
            prefix_len: prefix.len(),
            // The original request already owns unmodified path bytes.
            normalized: match normalized {
                RoutePath::Normalized(mut path) => {
                    path.drain(..self.context.len());
                    Some(path)
                }
                _ => None,
            },
            index,
        })
    }
}

pub(super) enum Work {
    Async(Box<Pending>),
    Upgrade(Box<Handshake>),
}

pub(super) fn routes(bytes: &[u8]) -> Option<&[u8]> {
    section(bytes, abi::SERVLET_SECTION)
}

pub(super) fn section<'a>(bytes: &'a [u8], name: &str) -> Option<&'a [u8]> {
    use wasmparser::{Parser, Payload};
    if !Parser::is_core_wasm(bytes) {
        return None;
    }
    Parser::new(0)
        .parse_all(bytes)
        .map_while(Result::ok)
        .find_map(|section| match section {
            Payload::CustomSection(section) if section.name() == name => Some(section.data()),
            _ => None,
        })
}

pub(super) struct Deployment {
    store: Store<Host>,
    host_calls: Option<super::host_calls::Counters>,
    handle: TypedFunc<(i32, i64), ()>,
    direct: Option<TypedFunc<(i32, i64, i32), ()>>,
    compute_exports: Option<compute::Exports>,
    parked: Vec<compute::Parked>,
    isolated: isolated::Workers,
    stop: TypedFunc<(), ()>,
    release_request_bean: Option<request_beans::Release>,
    expire_session: Option<sessions::Expire>,
    future_tick: Option<TypedFunc<(), ()>>,
    thread_tick: Option<TypedFunc<(), ()>>,
    token: i64,
    asynchronous: Option<asynchronous::Exports>,
    stream_callbacks: asynchronous::StreamCallbacks,
    upgrade: Option<upgrade::Exports>,
    // Drop the store and its open descriptors before removing the directory.
    _temporary: super::servlet_host::ServletDirectory,
}

pub(super) struct Host {
    #[cfg(all(target_os = "linux", feature = "trace-imports"))]
    imports: timing::Imports,
    compute: compute::Handoff,
    chars: Option<Box<wasmtime::ArrayRefPre>>,
    media_type: Option<response_encoding::MediaType>,
    archive: archive::Runtime,
    exchange: Option<Exchange>,
    sessions: sessions::Sessions,
    routing: Routing,
    resources: context_resources::Catalogue,
    default_encodings: DefaultEncodings,
    locale_encodings: response_locale::Charsets,
    context_get_resource_requires_slash: bool,
    send_redirect_body: bool,
    relative_redirects: bool,
    standard_accept_language: bool,
    max_accept_languages: i32,
    starting: bool,
    realm: super::servlet_realm::Realm,
}

#[derive(Clone)]
struct DefaultEncodings {
    request: Option<Vec<u16>>,
    response: Option<Vec<u16>>,
}

// Cache the allocator, never a guest array or its contents. A template
// supplied by another module may have a different (even immutable) type.
fn char_array(
    caller: &mut Caller<'_, Host>,
    template: &GuestArray,
    units: impl IntoIterator<Item = u16>,
) -> wasmtime::Result<GuestArray> {
    let units: Vec<u16> = units.into_iter().collect();
    char_array_from_slice(caller, template, &units)
}

fn char_array_from_slice(
    caller: &mut Caller<'_, Host>,
    template: &GuestArray,
    units: &[u16],
) -> wasmtime::Result<GuestArray> {
    // The Store is exclusively borrowed during allocation. Move the
    // cached allocator out and back without sharing it across requests.
    let allocator = match caller.data_mut().chars.take() {
        Some(cached) if cached.matches_array(&*caller, template)? => cached,
        _ => {
            let ty = template.ty(&*caller)?;
            Box::new(wasmtime::ArrayRefPre::new(&mut *caller, ty))
        }
    };
    let result = wasmtime::ArrayRef::new_from_i16_slice(&mut *caller, &allocator, units);
    caller.data_mut().chars = Some(allocator);
    result
}

pub(super) fn runtime(host: &mut Host) -> &mut archive::Runtime {
    &mut host.archive
}

pub(super) fn exchange(host: &mut Host) -> Option<&mut archive::request_context::State> {
    host.exchange
        .as_mut()
        .map(|exchange| &mut exchange.request_beans)
}

pub(super) fn link_servlet(linker: &mut Linker<Host>) -> Result<()> {
    link(linker)?;
    security::link(linker)?;
    dispatch::link(linker)?;
    asynchronous::link(linker)?;
    error::link(linker)?;
    sessions::link(linker)?;
    static_files::link(linker)?;
    context_resources::link(linker)?;
    response_output::link(linker)?;
    response_trailers::link(linker)?;
    upgrade::link(linker)?;
    Ok(())
}

impl Host {
    // Prepare the import state without instantiating or running application code.
    pub(super) fn prepare(
        archive: archive::Runtime,
        module: &wasmtime::Module,
        bytes: &[u8],
        metadata: &[u8],
        context_path: &str,
        max_accept_languages: Option<i32>,
        environment: &[(String, String)],
        realm: super::servlet_realm::Realm,
        https_redirect: Option<super::servlet_transport::HttpsRedirect>,
    ) -> Result<(Self, abi::TomcatContext)> {
        let mut mappings =
            ServletMappings::decode(metadata).context("reading binary Servlet mappings")?;
        let client_cert = mappings.basic.as_ref().is_some_and(|config| config.client_cert);
        anyhow::ensure!(client_cert == realm.client_tls,
            "CLIENT-CERT and --tls-client-ca must be configured together");
        anyhow::ensure!(!client_cert || realm.has_certificates(),
            "CLIENT-CERT requires --realm with certificate fingerprints");
        let units = |label: String| label.encode_utf16().collect();
        let default_encodings = DefaultEncodings {
            request: mappings.request_encoding.take().map(units),
            response: mappings.response_encoding.take().map(units),
        };
        let locale_encodings =
            response_locale::Charsets::new(std::mem::take(&mut mappings.locale_encodings));
        let tomcat = std::mem::take(&mut mappings.tomcat);
        let sessions = sessions::Sessions::new(&mappings.sessions, context_path)?;
        let web = section(bytes, abi::web::SECTION)
            .map(|metadata| abi::web::Resources::decode_index(metadata, bytes))
            .or_else(|| {
                section(bytes, abi::web::LEGACY_SECTION).map(abi::web::Resources::decode_legacy)
            })
            .transpose()
            .context("reading embedded Servlet resources")?;
        let resources = web
            .as_ref()
            .map(context_resources::Catalogue::new)
            .transpose()?
            .unwrap_or_default();
        let imports = |feature: Import| {
            module
                .imports()
                .any(|import| import.module() == abi::MODULE && import.name() == feature.name())
        };
        let default_dispatch = if imports(Import::ServletStaticRedispatch) {
            DefaultServlet::Redispatch
        } else {
            DefaultServlet::ExistingFiles
        };
        let routing = Routing::new(
            mappings,
            web,
            https_redirect,
            context_path,
            default_dispatch,
        )?;
        let host = Host {
            #[cfg(all(target_os = "linux", feature = "trace-imports"))]
            imports: Default::default(),
            compute: compute::Handoff::default(),
            chars: None,
            media_type: None,
            archive,
            exchange: None,
            sessions,
            routing,
            resources,
            default_encodings,
            locale_encodings,
            context_get_resource_requires_slash: tomcat
                .context_get_resource_requires_slash
                .unwrap_or(false),
            send_redirect_body: tomcat.send_redirect_body.unwrap_or(false),
            relative_redirects: tomcat.use_relative_redirects.unwrap_or(true),
            standard_accept_language: request_locales::standard_parser(environment),
            max_accept_languages: max_accept_languages.unwrap_or(abi::SERVLET_MAX_ACCEPT_LANGUAGES),
            starting: false,
            realm,
        };
        Ok((host, tomcat))
    }
}

impl Deployment {
    pub(super) fn instantiate(
        bytes: &[u8],
        libraries: super::split::Libraries,
        metadata: &[u8],
        context_path: &str,
        max_accept_languages: Option<i32>,
        environment: &[(String, String)],
        directories: &[(PathBuf, String)],
        realm: super::servlet_realm::Realm,
        https_redirect: Option<super::servlet_transport::HttpsRedirect>,
        telemetry: Option<super::otlp::Sender>,
        cache: Option<&super::aot_cache::Cache>,
    ) -> Result<Self> {
        let engine = super::archive_engine(
            unjw::wasm::uses_thread_scheduler(bytes),
            archive::stack_trace::section(bytes).is_some(),
        )?;
        let (module, compilation) = archive::compile_module(&engine, bytes, cache);
        let module = module?;
        #[cfg(feature = "compiler")]
        let eligible = libraries.modules.is_empty() && https_redirect.is_none()
            && bytes.len() <= 32 * 1024 * 1024 && super::compute::cpu_limit() > 1
            && module.get_export(abi::SERVLET_ISOLATED).is_some();
        #[allow(unused_mut)]
        let mut owner = Self::from_module(module.clone(), compilation, bytes, libraries,
            metadata, context_path, max_accept_languages, environment, directories, realm, https_redirect, telemetry.clone(), cache, false)?;
        #[cfg(feature = "compiler")]
        if eligible && owner.thread_tick.is_none() && owner.future_tick.is_none()
            && owner.expire_session.is_none()
        {
            let bytes = bytes.to_owned();
            let metadata = metadata.to_owned();
            let context = context_path.to_owned();
            let environment = environment.to_owned();
            let cache = cache.cloned();
            owner.isolated.create = Some(Box::new(move |local| {
                Self::from_module(module.clone(), std::time::Duration::ZERO, &bytes,
                    Default::default(), &metadata, &context, max_accept_languages, &environment,
                    &[], Default::default(), None, telemetry.clone(), cache.as_ref(), local)
            }));
        }
        Ok(owner)
    }

    fn from_module(
        module: wasmtime::Module,
        compilation: std::time::Duration,
        bytes: &[u8],
        libraries: super::split::Libraries,
        metadata: &[u8],
        context_path: &str,
        max_accept_languages: Option<i32>,
        environment: &[(String, String)],
        directories: &[(PathBuf, String)],
        realm: super::servlet_realm::Realm,
        https_redirect: Option<super::servlet_transport::HttpsRedirect>,
        telemetry: Option<super::otlp::Sender>,
        cache: Option<&super::aot_cache::Cache>,
        local: bool,
    ) -> Result<Self> {
        let engine = module.engine().clone();
        let mut linker = Linker::new(&engine);
        #[cfg(feature = "compiler")]
        archive::link(&mut linker, runtime, None)?;
        #[cfg(not(feature = "compiler"))]
        let image = cache.context("missing native image")?;
        #[cfg(not(feature = "compiler"))]
        {
            image.link_servlet(&mut linker)?;
            link_servlet(&mut linker)?;
        }
        if local {
            local::link_writers(&mut linker)?;
        }
        let mut wasi = WasiCtx::builder();
        super::network::configure_wasi(&mut wasi);
        let temporary = super::servlet_host::ServletDirectory::mount(&mut wasi)?;
        super::preopen_directories(&mut wasi, directories)?;
        let mounts = super::unix_filesystem::mounts(&mut wasi.build_p1())?;
        let mut archive = archive::Runtime::new(&[], environment, mounts, cache);
        archive.telemetry = telemetry;
        let (host, tomcat) = Host::prepare(
            archive,
            &module,
            bytes,
            metadata,
            context_path,
            max_accept_languages,
            environment,
            realm,
            https_redirect,
        )?;
        let mut store = Store::new(&engine, host);
        #[cfg(all(target_os = "linux", feature = "trace-imports"))]
        timing::install(&mut store);
        store
            .data_mut()
            .archive
            .register_module_metadata(&module, bytes, compilation)?;
        let _java = store.data().archive.enter_java();
        #[cfg(not(feature = "compiler"))]
        image.bind_servlet(&mut store, &mut linker, &module)?;
        #[cfg(feature = "compiler")]
        archive::bind_class_linkage(
            &mut store,
            |host| &mut host.archive,
            None,
            &mut linker,
            &module,
        )?;
        // Local replicas are constructed on the blocking owner, outside
        // the connection loop that will execute requests.
        let io = local.then(tokio::runtime::Handle::current);
        let instance = if let Some(rt) = &io {
            rt.block_on(linker.instantiate_async(&mut store, &module))?
        } else {
            linker.instantiate(&mut store, &module)?
        };
        #[cfg(not(feature = "compiler"))]
        let _ = libraries;
        #[cfg(feature = "compiler")]
        libraries.bind(&mut store, &mut linker, instance, cache, |host| {
            &mut host.archive
        })?;
        super::archive::bind_archive_resolvers(&mut store, instance, |host| &mut host.archive);
        let asynchronous = asynchronous::Exports::from_instance(&mut store, &instance)?;
        let stream_callbacks = asynchronous::StreamCallbacks::from_instance(&mut store, &instance)?;
        let upgrade = upgrade::Exports::from_instance(&mut store, &instance)?;
        let start = instance.get_typed_func::<(), ()>(&mut store, abi::SERVLET_START)?;
        let handle = instance.get_typed_func(&mut store, abi::SERVLET_HANDLE)?;
        let direct = instance
            .get_func(&mut store, abi::SERVLET_DIRECT)
            .map(|function| function.typed(&store))
            .transpose()?;
        let compute_exports = compute::Exports::load(instance, &mut store)?;
        let stop = instance.get_typed_func(&mut store, abi::SERVLET_STOP)?;
        let release_request_bean = instance
            .get_func(&mut store, abi::SERVLET_RELEASE_REQUEST_BEAN)
            .map(|function| function.typed(&store))
            .transpose()?;
        let expire_session = instance
            .get_func(&mut store, abi::SERVLET_EXPIRE_SESSION)
            .map(|function| function.typed(&store))
            .transpose()?;
        let future_tick = instance
            .get_func(&mut store, abi::FUTURE_TICK)
            .map(|function| function.typed(&store))
            .transpose()?;
        let thread_tick = instance
            .get_func(&mut store, abi::SERVLET_THREAD_TICK)
            .map(|function| function.typed(&store))
            .transpose()?;
        store.data_mut().starting = true;
        let started = if let Some(rt) = &io {
            rt.block_on(start.call_async(&mut store, ()))
        } else {
            start.call(&mut store, ())
        };
        archive::report_gc(&mut store, |host: &mut Host| &mut host.archive);
        store.data_mut().starting = false;
        if let Err(error) = started {
            sessions::discard_exception(&mut store, &error);
            let stopped = if let Some(rt) = &io {
                rt.block_on(stop.call_async(&mut store, ()))
            } else {
                stop.call(&mut store, ())
            };
            if let Err(cleanup) = stopped {
                eprintln!("error cleaning up binary Servlet deployment: {cleanup:#}");
            }
            return Err(error.context("starting binary Servlet deployment").into());
        }
        store.data_mut().sessions.apply_context(tomcat)?;
        store.data_mut().routing.mapper_ready = true;
        Ok(Self {
            host_calls: super::host_calls::Counters::load(&mut store, instance),
            store,
            handle,
            direct,
            compute_exports,
            parked: Vec::new(),
            isolated: Default::default(),
            stop,
            release_request_bean,
            expire_session,
            future_tick,
            thread_tick,
            token: 0,
            asynchronous,
            stream_callbacks,
            upgrade,
            _temporary: temporary,
        })
    }

    pub(super) fn ingress(&mut self) -> Ingress {
        let host = self.store.data_mut();
        Ingress {
            context: host.routing.context_path.clone(),
            paths: Arc::clone(&host.routing.paths),
            fast_static: StaticFastPath::from_host(host),
        }
    }

    pub(super) fn try_handoff<B, F>(
        &mut self,
        input: Box<Incoming<B>>,
        socket: Option<i64>,
        additional: impl FnOnce(&[PendingBatch]) -> Option<(i64, Box<Incoming<B>>)>,
        follow: impl FnOnce() -> F,
    ) -> Option<Box<Incoming<B>>>
    where
        F: Fn(usize) -> Option<Box<Incoming<B>>> + Send + 'static,
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        let offer = self.isolated.enabled()
            && self.isolated.offer(input.prepared.route_index(), socket.is_some());
        if let Some(id) = socket.filter(|_| offer) {
            self.isolated.submit(id, input, additional, follow(), |worker, input| worker.execute(input, false))
        } else {
            Some(input)
        }
    }

    pub(super) fn execute<B>(&mut self, input: Box<Incoming<B>>, pair: bool) -> Option<Work>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        // A pipelined request may have reached Hyper while the previous Java
        // handler was unwinding after it had already closed the response body.
        if input.transport.close.as_ref().is_some_and(CloseConnection::requested) {
            let _ = input.reply.send(Err(std::io::ErrorKind::ConnectionAborted.into()));
            return None;
        }
        let Incoming { request, prepared, reply, transport } = *input;
        let mut reply = Some(reply);
        match self.dispatch(request, prepared, &transport, pair, &mut reply) {
            Ok(pending) => pending,
            Err(status) => {
                if let Some(reply) = reply {
                    let _ = reply.send(Ok(empty_response(status)));
                }
                None
            }
        }
    }

    fn dispatch<B>(
        &mut self,
        mut request: Request<B>,
        prepared: Prepared,
        transport: &Transport,
        pair: bool,
        reply: &mut Option<ResponseSender>,
    ) -> std::result::Result<Option<Work>, StatusCode>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        #[cfg(target_os = "linux")]
        let sample = timing::begin(&mut request);
        #[cfg(target_os = "linux")]
        let timed = sample.is_some() || *super::compute::TRACE;
        #[cfg(not(target_os = "linux"))]
        let timed = *super::compute::TRACE;
        #[cfg(target_os = "linux")]
        let cpu_start = timed.then(thread_cpu);
        let Some((selected, token)) = self.prepare_dispatch(request, prepared, transport, reply)? else {
            return Ok(None);
        };
        let _java = self.store.data().archive.enter_java();
        #[cfg(target_os = "linux")]
        let cpu_enter = cpu_start.map(|_| thread_cpu());
        let started = timed.then(std::time::Instant::now);
        let result = if pair && !self.isolated.enabled() && self.isolated.pending.is_empty() && self.compute_exports.is_some() {
            match self.drive_compute(selected, token, None) {
                Ok(1) => {
                    self.park_compute();
                    if *super::compute::TRACE {
                        eprintln!("unjw servlet compute=park token={token}");
                    }
                    return Ok(None);
                }
                result => result.map(|_| ()),
            }
        } else if let Some(direct) = &self.direct
            && selected >= 0
            && transport.tls.is_none()
        {
            let verb = verb_tag(self.store.data().exchange.as_ref().unwrap().method.as_str());
            direct.call(&mut self.store, (selected, token, verb))
        } else {
            self.handle.call(&mut self.store, (selected, token))
        };
        let finished = started.map(|_| std::time::Instant::now());
        #[cfg(target_os = "linux")]
        let cpu_exit = cpu_enter.map(|_| thread_cpu());
        let work = self.finish_dispatch(token, result);
        #[cfg(target_os = "linux")]
        if let Some(sample) = sample {
            sample.finish(started.unwrap(), finished.unwrap(), cpu_enter.unwrap(), cpu_exit.unwrap(), false, self.store.data());
        }
        let finish_time = finished.map(|end| end.elapsed());
        if let Some(counters) = &mut self.host_calls {
            counters.report(&mut self.store);
        }
        #[cfg(target_os = "linux")]
        if *super::compute::TRACE && let (Some(start), Some(enter), Some(exit)) = (cpu_start, cpu_enter, cpu_exit) {
            let done = thread_cpu();
            eprintln!(
                "unjw servlet token={token} setup_cpu_us={} guest_cpu_us={} finish_cpu_us={}",
                (enter - start).as_micros(),
                (exit - enter).as_micros(),
                (done - exit).as_micros(),
            );
        }
        if *super::compute::TRACE && let (Some(start), Some(end), Some(finish)) = (started, finished, finish_time) {
            eprintln!(
                "unjw servlet token={token} guest_us={} finish_us={}",
                (end - start).as_micros(),
                finish.as_micros(),
            );
        }
        Ok(work)
    }

    fn prepare_dispatch<B>(
        &mut self,
        mut request: Request<B>,
        prepared: Prepared,
        transport: &Transport,
        reply: &mut Option<ResponseSender>,
    ) -> std::result::Result<Option<(i32, i64)>, StatusCode>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        let raw = request.uri().path();
        let Prepared::Dispatch { prefix_len, normalized, index } = prepared else {
            let host = self.store.data();
            let mut location = format!("{}/", host.routing.encoded_context);
            host.sessions
                .append_redirect_id(request.headers(), raw, &mut location);
            if let Some(query) = request.uri().query() {
                location.push('?');
                location.push_str(query);
            }
            let mut response = empty_response(StatusCode::FOUND);
            response.headers_mut().insert(
                header::LOCATION,
                HeaderValue::from_str(&location).map_err(|_| StatusCode::BAD_REQUEST)?,
            );
            let _ = reply.take().expect("response sender").send(Ok(response));
            return Ok(None);
        };
        let (prefix, relative) = raw.split_at(prefix_len);
        let path = normalized.as_deref().unwrap_or(relative);
        if let Err(error) = self.expire_sessions() {
            eprintln!("error expiring binary Servlet sessions: {error:#}");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
        let host = self.store.data_mut();
        let routing = &host.routing;
        let secures_missing = routing.secures_missing_resource(path);
        let (servlet, pattern, mapped) = match routing.select_indexed(path, abi::DISPATCH_REQUEST, index) {
            Some(route) => route,
            None if secures_missing || routing.error_page(404).is_some() => {
                (-1, "/", std::borrow::Cow::Borrowed(path))
            }
            None => return Err(StatusCode::NOT_FOUND),
        };
        let session = host.sessions.begin(request.headers(), request.uri().path());
        // A cookie or an Authorization header cannot establish a TLS identity.
        let certificate;
        let cached = if routing.security.client_cert {
            certificate = transport.tls.as_ref()
                .and_then(|tls| tls.fingerprint.as_ref())
                .and_then(|hash| host.realm.client_identity(hash))
                .map(security::basic::Identity::certificate);
            certificate.as_ref()
        } else {
            host.sessions.authentication(&session)
        };
        let basic = routing.security.basic.as_ref();
        let check_security = servlet >= 0 || secures_missing;
        let pending_security = (check_security
            && basic.is_some_and(|basic| basic.session_authentication))
        .then(|| security::Pending {
            path: path.to_owned(),
            mapped: mapped.to_string(),
            missing_resource: servlet < 0,
        });
        let mut admission = if check_security && pending_security.is_none() {
            routing.security.admit(
                security::Incoming {
                    path,
                    mapped: &mapped,
                    method: request.method(),
                    headers: request.headers(),
                    target: request.uri().path_and_query(),
                    secure: transport.sockets.is_some_and(SocketConnection::is_secure),
                },
                &host.realm,
                cached,
            )
        } else {
            security::Admission {
                identity: cached.cloned(),
                ..security::Admission::default()
            }
        };
        let denied = admission.status.is_some();
        let filters = if servlet >= 0 && !denied {
            routing.filters(servlet, Some(&mapped), abi::DISPATCH_REQUEST)
        } else {
            Vec::new()
        };
        let view = routing.incoming_path(index, prefix, request.uri(), &mapped, servlet, pattern);
        let default_encodings = host.default_encodings.clone();
        let multipart = routing.multipart(servlet);
        let async_allowed =
            !denied && self.asynchronous.is_some() && routing.async_supported(servlet, &filters);
        let Some(token) = self.token.checked_add(1) else {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        };
        self.token = token;
        let upgrade = upgrade::offered(&mut request);
        let delivery = Delivery::Pending(reply.take().expect("request response sender"));
        let mut exchange = Exchange::new(
            token,
            servlet,
            request,
            transport,
            view,
            filters,
            session,
            delivery,
            default_encodings,
        );
        exchange.relative_redirects = host.relative_redirects;
        exchange.send_redirect_body = host.send_redirect_body;
        exchange.multipart = multipart;
        exchange.upgrade = upgrade;
        exchange.async_allowed = async_allowed;
        exchange.can_start_async = true;
        exchange.authentication =
            security::basic::RequestAuthentication::new(admission.identity.take(), basic.is_none());
        exchange.pending_security = pending_security;
        if !denied && servlet < 0 && exchange.pending_security.is_none() {
            exchange.send_missing_resource();
        }
        exchange.apply_admission(admission);
        self.store.data_mut().exchange = Some(exchange);
        self.begin_request();
        Ok(Some((if denied { -1 } else { servlet }, token)))
    }

    fn finish_dispatch(&mut self, token: i64, result: wasmtime::Result<()>) -> Option<Work> {
        let java_failure = result
            .as_ref()
            .is_err_and(|error| error.is::<wasmtime::ThrownException>());
        let result = result.and_then(|()| {
            let exchange = self.active_exchange();
            if exchange.async_cycle.is_none()
                && exchange.committed_error_close.is_none()
                && exchange.has_response_trailers()
            {
                response_trailers::collect(&mut self.store, token)?;
            }
            Ok(())
        });
        if result.is_err() || self.active_exchange().async_cycle.is_none() {
            self.release_request_beans();
        }
        archive::report_gc(&mut self.store, |host: &mut Host| &mut host.archive);
        // Most calls complete synchronously. Finish these in place instead
        // of moving a full exchange through async and upgrade return values.
        let host = self.store.data_mut();
        if result.is_ok()
            && let Some(exchange) = host.exchange.as_mut()
            && exchange.async_cycle.is_none()
            && exchange.committed_error_close.is_none()
            && !exchange.defers_upgrade_response()
        {
            host.sessions.finish(&exchange.session);
            exchange.finish_terminal_response();
            host.exchange = None;
            return None;
        }
        let mut exchange = self
            .store
            .data_mut()
            .exchange
            .take()
            .expect("active Servlet exchange");
        if result.is_ok() && exchange.async_cycle.is_some() {
            exchange.arm_async_timeout();
            return Some(Work::Async(Box::new(self.park(exchange))));
        }
        self.store.data_mut().sessions.finish(&exchange.session);
        if let Err(error) = &result {
            sessions::discard_exception(&mut self.store, error);
            eprintln!("error calling binary Servlet deployment: {error:#}");
        }
        if exchange.committed
            && !exchange.defers_upgrade_response()
            && (java_failure || exchange.committed_error_close.is_some())
        {
            exchange.finish_committed_error();
            return None;
        }
        if java_failure && !exchange.committed {
            exchange.report_uncaught_exception();
        }
        upgrade::finish_http(exchange, result.is_ok()).map(|value| Work::Upgrade(Box::new(value)))
    }

    fn active_exchange(&mut self) -> &mut Exchange {
        self.store
            .data_mut()
            .exchange
            .as_mut()
            .expect("active Servlet exchange")
    }

    pub(super) fn stop(&mut self) -> Result<()> {
        self.isolated.stop();
        let _java = self.store.data().archive.enter_java();
        self.store.data_mut().routing.mapper_ready = false;
        self.stop
            .call(&mut self.store, ())
            .map_err(|error| error.context("stopping binary Servlet deployment").into())
    }

    pub(super) fn expire_sessions(&mut self) -> Result<()> {
        if self.future_tick.is_none()
            && self.thread_tick.is_none()
            && !self.store.data().sessions.has_due_expiration()
        {
            return Ok(());
        }
        let _java = self.store.data().archive.enter_java();
        if let Some(tick) = &self.future_tick {
            tick.call(&mut self.store, ())?;
        }
        // Service a queue turn even when the application receives no HTTP
        // traffic. This runs on the deployment worker, outside any request.
        if let Some(tick) = &self.thread_tick {
            tick.call(&mut self.store, ())?;
        }
        sessions::expire(&mut self.store, self.expire_session.as_ref(), false).map_err(Into::into)
    }
}

struct Exchange {
    #[cfg(target_os = "linux")]
    reply_sample: Option<&'static timing::Reply>,
    request_beans: request_beans::State,
    token: i64,
    original_servlet: i32,
    session: sessions::RequestSession,
    filters: Vec<i32>,
    dispatches: Vec<Dispatch>,
    method: Method,
    version: Version,
    relative_redirects: bool,
    send_redirect_body: bool,
    sockets: Option<SocketConnection>,
    tls: Option<Arc<servlet_tls::Attributes>>,
    close_connection: Option<CloseConnection>,
    local_name: OnceCell<String>,
    view: RequestPath,
    authority: OnceCell<Option<Authority>>,
    transport_target: Option<PathAndQuery>,
    request_headers: HeaderMap,
    identity: request_identity::State,
    authentication: security::basic::RequestAuthentication,
    pending_security: Option<security::Pending>,
    request_content_length: i64,
    request_body: RequestBody,
    parameters_state: parameters::RequestParameters,
    multipart: multipart::Multipart,
    status: StatusCode,
    headers: response_headers::Fields,
    body: Vec<u8>,
    body_sent: usize,
    delivery: Delivery,
    encoding: ResponseEncoding,
    locale: response_locale::State,
    output: response_output::Mode,
    response_trailers: response_trailers::State,
    write_listener: Option<response_output::WriteRegistration>,
    buffer_size: usize,
    committed: bool,
    closed: bool,
    pending_error: Option<error::Report>,
    active_error: Option<error::Dispatch>,
    committed_error_close: Option<bool>,
    async_allowed: bool,
    can_start_async: bool,
    async_generation: i64,
    async_cycle: Option<Box<asynchronous::Cycle>>,
    async_dispatch_cycle: Option<Box<asynchronous::Cycle>>,
    async_original: Option<RequestPath>,
    upgrade: upgrade::State,
}

enum RedirectBody {
    Keep,
    Transport,
    ContextDefault,
}

fn verb_tag(method: &str) -> i32 {
    abi::SERVLET_VERBS.iter().position(|verb| *verb == method)
        .map_or(0, |index| index as i32 + 1)
}

impl Exchange {
    fn is_secure(&self) -> bool {
        self.sockets.is_some_and(SocketConnection::is_secure)
    }

    fn send_missing_resource(&mut self) {
        let message = error::missing_resource(&self.view.uri);
        self.send_error(404, Some(message));
    }

    fn apply_admission(&mut self, admission: security::Admission) {
        if admission.private {
            self.headers.insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("private"),
            );
        }
        if let Some(status) = admission.status {
            if let Some(location) = admission.redirect.as_deref()
                && self.redirect(
                    Some(location),
                    i32::from(StatusCode::FOUND.as_u16()),
                    RedirectBody::Transport,
                ) == 1
            {
                return;
            }
            let message = admission.protected_transport.then(|| self.view.uri.clone());
            self.send_error(i32::from(status.as_u16()), message);
            if let Some(challenge) = admission.challenge {
                self.headers.insert(header::WWW_AUTHENTICATE, challenge);
            }
        }
    }

    fn new<B>(
        token: i64,
        original_servlet: i32,
        request: Request<B>,
        transport: &Transport,
        view: RequestPath,
        filters: Vec<i32>,
        session: sessions::RequestSession,
        delivery: Delivery,
        default_encodings: DefaultEncodings,
    ) -> Self
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Error>,
    {
        let (request, body) = request.into_parts();
        let trailers_possible = trailers::request_can_have_trailers(&request);
        let identity = request_identity::State::new(&request, transport.object.clone());
        let parameters_state = parameters::RequestParameters::new(
            parameters::request_encoding(&request.headers),
            default_encodings.request,
        );
        let authority = OnceCell::new();
        if let Some(value) = request.uri.authority() {
            let _ = authority.set(Some(value.clone()));
        }
        Self {
            #[cfg(target_os = "linux")]
            reply_sample: timing::reply_slot(&request.extensions),
            request_beans: Default::default(),
            token,
            original_servlet,
            session,
            filters,
            dispatches: Vec::new(),
            method: request.method,
            version: request.version,
            relative_redirects: true,
            send_redirect_body: false,
            sockets: transport.sockets,
            tls: transport.tls.clone(),
            close_connection: transport.close.clone(),
            local_name: OnceCell::new(),
            identity,
            authentication: security::basic::RequestAuthentication::default(),
            pending_security: None,
            view,
            authority,
            transport_target: request.uri.path_and_query().cloned(),
            request_content_length: request_headers::content_length(&request.headers),
            request_headers: request.headers,
            request_body: RequestBody {
                frames: if body.is_end_stream() {
                    BodyFrames::default()
                } else {
                    BodyFrames::new(body.map_err(Into::into).boxed_unsync())
                },
                trailers_possible,
                closed: false,
                end_notified: false,
                listener: None,
            },
            parameters_state,
            multipart: multipart::Multipart::default(),
            status: StatusCode::OK,
            headers: response_headers::Fields::default(),
            body: Vec::new(),
            body_sent: 0,
            delivery,
            encoding: ResponseEncoding::new(default_encodings.response),
            locale: response_locale::State::default(),
            output: response_output::Mode::Unselected,
            response_trailers: response_trailers::State::default(),
            write_listener: None,
            buffer_size: response_output::DEFAULT_BUFFER_SIZE,
            committed: false,
            closed: false,
            pending_error: None,
            active_error: None,
            committed_error_close: None,
            async_allowed: false,
            can_start_async: false,
            async_generation: 0,
            async_cycle: None,
            async_dispatch_cycle: None,
            async_original: None,
            upgrade: upgrade::State::Unavailable,
        }
    }

    fn authority(&self) -> Option<&Authority> {
        self.authority
            .get_or_init(|| self.request_headers.get(header::HOST)?.to_str().ok()?.parse().ok())
            .as_ref()
    }

    fn request_text(&self, kind: i32) -> Option<&str> {
        Some(match kind {
            abi::SERVLET_METHOD => self.dispatch_method().as_str(),
            abi::SERVLET_URI => &self.request_path().uri,
            abi::SERVLET_QUERY => self.request_path().query.as_deref()?,
            abi::SERVLET_PATH => &self.request_path().servlet_path,
            abi::SERVLET_PATH_INFO => self.request_path().path_info.as_deref()?,
            abi::SERVLET_REQUEST_CONTEXT_PATH | abi::SERVLET_CONTEXT => {
                &self.request_path().context_path
            }
            _ => return None,
        })
    }

    fn text(&self, kind: i32, name: Option<&str>) -> Option<Vec<u16>> {
        if kind == abi::SERVLET_REQUEST_ENCODING {
            return self.parameters_state.encoding_units();
        }
        if kind == abi::SERVLET_REQUEST_READER_ENCODING {
            return Some(parameters::reader_encoding(self));
        }
        if kind == abi::SERVLET_RESPONSE_ENCODING {
            return Some(self.encoding.units());
        }
        if kind == abi::SERVLET_RESPONSE_HEADER_VALUE {
            return self
                .response_header(name?)
                .map(|value| value.encode_utf16().collect());
        }
        if let Some(text) = request_origin::text(self, kind) {
            return Some(text);
        }
        if let Some(text) = request_identity::text(self, kind) {
            return Some(text);
        }
        if matches!(
            kind,
            abi::servlet_authentication::AUTH_TYPE | abi::servlet_authentication::REMOTE_USER
        ) {
            let identity = self.authentication.identity()?;
            let value = if kind == abi::servlet_authentication::AUTH_TYPE {
                identity.scheme()
            } else {
                identity.name()
            };
            return Some(value.encode_utf16().collect());
        }
        if matches!(
            kind,
            abi::SERVLET_HEADER_VALUE | abi::SERVLET_REQUEST_CONTENT_TYPE
        ) {
            let header = if kind == abi::SERVLET_REQUEST_CONTENT_TYPE {
                self.request_headers.get(header::CONTENT_TYPE)?
            } else {
                self.request_headers.get(name?)?
            };
            return Some(
                header
                    .as_bytes()
                    .iter()
                    .map(|&byte| u16::from(byte))
                    .collect(),
            );
        }
        if kind == abi::REST_COOKIE {
            let name = name?;
            let (_, value) =
                cookies::request_pairs(&self.request_headers).find(|(key, _)| *key == name)?;
            return Some(
                cookies::unquote(value)
                    .iter()
                    .copied()
                    .map(u16::from)
                    .collect(),
            );
        }
        if matches!(kind, abi::REST_MATRIX | abi::REST_ENCODED_MATRIX) {
            return Some(
                parameters::matrix_values(self, name?, kind == abi::REST_ENCODED_MATRIX)
                    .next()?
                    .encode_utf16()
                    .collect(),
            );
        }
        if matches!(kind, abi::SERVLET_PARAMETER | abi::REST_ENCODED_QUERY) {
            let value = parameters::query_values(self, name?).next()?;
            return if kind == abi::REST_ENCODED_QUERY {
                Some(value.encode_utf16().collect())
            } else {
                Some(parameters::decode_query(value)?.encode_utf16().collect())
            };
        }
        let text = match kind {
            abi::SERVLET_DISPATCH_ATTRIBUTE | abi::SERVLET_LEGACY_DISPATCH_ATTRIBUTE => {
                self.dispatch_attribute(name?, kind == abi::SERVLET_LEGACY_DISPATCH_ATTRIBUTE)?
            }
            abi::SERVLET_MAPPING_PATTERN..=abi::SERVLET_MAPPING_KIND => {
                self.mapping_text(kind, name?)?
            }
            abi::SERVLET_ERROR_ATTRIBUTE => self.error_text(name?)?,
            abi::SERVLET_CONTENT_TYPE => self.headers.get(header::CONTENT_TYPE)?.to_str().ok()?,
            abi::servlet_request_tls::PROTOCOL => self.tls.as_ref()?.protocol,
            abi::servlet_request_tls::CIPHER_SUITE => self.tls.as_ref()?.cipher_suite,
            abi::servlet_request_tls::SESSION_ID => self.tls.as_ref()?.session_id.as_deref()?,
            _ => return None,
        };
        Some(text.encode_utf16().collect())
    }

    fn buffered_response(&mut self, terminal: bool) -> Response<WasiBody> {
        let head = self.method == Method::HEAD;
        let sends_body = self.sends_body();
        let mut incomplete = false;
        if !head && let Some(length) = self.content_length() {
            if self.body.len() < length {
                incomplete = sends_body;
                if !incomplete {
                    self.headers.remove(header::CONTENT_LENGTH);
                }
            } else {
                self.body.truncate(length);
            }
        }
        let size = self.body.len();
        let data = if sends_body {
            Bytes::from(std::mem::take(&mut self.body))
        } else {
            Bytes::new()
        };
        let trailers = std::mem::take(&mut self.response_trailers.fields);
        let body = if incomplete {
            response_output::incomplete_body(data)
        } else {
            let body = Full::new(data).map_err(|never| match never {});
            if trailers.is_empty() {
                body.boxed_unsync()
            } else {
                body.with_trailers(std::future::ready(Some(Ok(trailers))))
                    .boxed_unsync()
            }
        };
        let mut response = self.response_with_body(body, terminal);
        if head && size != 0 && self.status_allows_body() {
            response
                .headers_mut()
                .entry(header::CONTENT_LENGTH)
                .or_insert_with(|| HeaderValue::from(size));
        }
        response
    }

    fn response_with_body(&mut self, body: WasiBody, terminal: bool) -> Response<WasiBody> {
        if self.chunked_trailers() {
            self.headers.remove(header::CONTENT_LENGTH);
            self.headers.insert(
                header::TRANSFER_ENCODING,
                HeaderValue::from_static("chunked"),
            );
        }
        // Match the Tomcat HTTP/1 connector's statusDropsConnection policy
        // at first commit, including explicit setStatus and streaming bodies.
        if matches!(self.version, Version::HTTP_10 | Version::HTTP_11)
            && matches!(
                self.status.as_u16(),
                400 | 408 | 411 | 413 | 414 | 500 | 501 | 503
            )
        {
            self.headers
                .insert(header::CONNECTION, HeaderValue::from_static("close"));
        }
        self.locale.apply_header(&mut self.headers);
        self.headers.commit();
        let mut response = Response::new(body);
        *response.status_mut() = self.status;
        *response.headers_mut() = if terminal {
            self.headers.take_wire()
        } else {
            (*self.headers).clone()
        };
        response
    }

    fn sends_body(&self) -> bool {
        self.method != Method::HEAD && self.status_allows_body()
    }

    fn status_allows_body(&self) -> bool {
        !self.status.is_informational()
            && !matches!(
                self.status,
                StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT | StatusCode::NOT_MODIFIED
            )
    }

    fn status(&mut self, status: i32) -> i32 {
        if status == 0 {
            return i32::from(self.status.as_u16());
        }
        let Some(status) = u16::try_from(status)
            .ok()
            .and_then(|code| StatusCode::from_u16(code).ok())
        else {
            return 0;
        };
        if !self.is_committed() && !self.including() {
            self.status = status;
        }
        1
    }

    fn header(&mut self, spelling: &str, value: Option<&str>, mode: i32) -> bool {
        if self.is_committed() || self.including() {
            return true;
        }
        let name = match mode {
            2 => return self.set_content_type(Some(spelling)),
            3 => {
                self.set_response_encoding(Some(spelling.encode_utf16().collect()));
                return true;
            }
            0 | 1 => {
                if spelling.is_empty() || (mode == 1 && value.is_none()) {
                    return true;
                }
                let Ok(name) = spelling.parse::<HeaderName>() else {
                    return false;
                };
                name
            }
            _ => return false,
        };
        if name == header::CONTENT_TYPE {
            return self.set_content_type(value);
        }
        if name == header::CONTENT_LENGTH {
            if let Some(length) = value.and_then(|value| value.parse::<i64>().ok())
                && length >= 0
            {
                self.headers.insert(name, HeaderValue::from(length));
            } else {
                self.headers.remove(name);
            }
            return true;
        }
        if let Some(value) = value {
            if !self.headers.set_text(name, spelling, value, mode == 1) {
                return false;
            }
        } else {
            self.headers.remove(name);
        }
        true
    }

    fn redirect(&mut self, location: Option<&str>, status: i32, body: RedirectBody) -> i32 {
        if self.including() {
            return 1;
        }
        if self.is_committed() {
            return 0;
        }
        let Some(location) = location.and_then(|location| {
            // Transport policy already chose the origin. Servlet sendRedirect
            // settings must not convert an explicit path back to an HTTP URL.
            if matches!(body, RedirectBody::Transport) {
                session_urls::valid_reference(location)
                    .then(|| redirect_location::Resolution::Location(location.into()))
            } else {
                redirect_location::resolve(self, location)
            }
        }) else {
            return abi::SERVLET_REDIRECT_BAD_INPUT;
        };
        let target = match location {
            redirect_location::Resolution::Location(location) => {
                let Ok(header) = HeaderValue::from_str(&location) else {
                    return abi::SERVLET_REDIRECT_BAD_INPUT;
                };
                if status < 100 || self.status(status) == 0 {
                    return abi::SERVLET_REDIRECT_BAD_INPUT;
                }
                Some((location, header))
            }
            // Tomcat suspends the response with 404 when absolute URL
            // resolution fails. This is not a sendError dispatch.
            redirect_location::Resolution::AboveRoot => {
                self.status = StatusCode::NOT_FOUND;
                None
            }
        };
        if !matches!(body, RedirectBody::Keep) {
            self.body.clear();
            self.encoding.discard_buffer();
            self.output = response_output::Mode::Unselected;
            self.headers.remove(header::CONTENT_LENGTH);
        }
        if let Some((location, location_header)) = target {
            if matches!(body, RedirectBody::ContextDefault)
                && self.send_redirect_body
                && self.select_writer() == 1
            {
                let note = redirect_location::message(&location);
                self.body = self.encoding.encode(&note.encode_utf16().collect::<Vec<_>>());
            }
            self.headers.insert(header::LOCATION, location_header);
        }
        self.committed = true;
        self.closed = true;
        1
    }

    fn write(&mut self, text: &[u16], mode: i32) -> bool {
        if self.pending_error.is_some() {
            return true;
        }
        match mode {
            -2 => {
                self.closed = true;
                self.committed = true;
            }
            -1 => return self.commit_buffer(),
            0 | 1 if !self.closed => return self.write_chars(text),
            0 | 1 => {}
            _ => return false,
        }
        true
    }
}

// Immutable for the lifetime of an HTTP connection. Keep stream identity
// on the individual request, including multiplexed HTTP/2 streams.
#[derive(Default)]
pub(super) struct Transport {
    pub(super) sockets: Option<SocketConnection>,
    pub(super) tls: Option<Arc<servlet_tls::Attributes>>,
    pub(super) close: Option<CloseConnection>,
    pub(super) object: ConnectionObject,
}

#[cfg(feature = "compiler")]
impl Transport {
    // WASI components carry their original connection through extensions.
    pub(super) fn component<B>(request: &Request<B>) -> Self {
        let extensions = request.extensions();
        Self {
            sockets: extensions.get::<SocketConnection>().copied(),
            tls: extensions.get::<Arc<servlet_tls::Attributes>>().cloned(),
            close: extensions.get::<CloseConnection>().cloned(),
            object: extensions.get::<ConnectionObject>().cloned().unwrap_or_default(),
        }
    }
}

pub(super) struct Incoming<B> {
    pub(super) transport: Arc<Transport>,
    pub(super) request: Request<B>,
    pub(super) prepared: Prepared,
    pub(super) reply: ResponseSender,
}

type ResponseSender = oneshot::Sender<std::io::Result<Response<WasiBody>>>;

struct RequestBody {
    frames: BodyFrames,
    trailers_possible: bool,
    closed: bool,
    end_notified: bool,
    listener: Option<asynchronous::ReadRegistration>,
}

impl RequestBody {
    fn trailers_ready(&self) -> bool {
        !self.trailers_possible || self.frames.completed()
    }

    async fn prepare_read(&mut self, count: usize) -> Result<(), Error> {
        if self.closed {
            return Err(Error::ConnectionTerminated);
        }
        if count == 0 {
            return Ok(());
        }
        let result = self.frames.fill().await;
        if result.is_err() {
            self.closed = true;
        }
        result
    }

    fn state(&mut self, operation: i32) -> i32 {
        match operation {
            abi::SERVLET_BODY_AVAILABLE => self.frames.available().min(i32::MAX as usize) as i32,
            abi::SERVLET_BODY_FINISHED => i32::from(self.frames.at_end()),
            abi::SERVLET_BODY_READY => i32::from(self.is_ready()),
            abi::SERVLET_BODY_BLOCKING => i32::from(self.listener.is_none()),
            abi::SERVLET_BODY_TRAILERS_READY => i32::from(self.trailers_ready()),
            abi::SERVLET_BODY_CLOSE => {
                self.frames.discard();
                self.closed = true;
                0
            }
            _ => 0,
        }
    }
}

fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ServletClientCertificates.name(),
        |mut caller: Caller<'_, Host>, token: i64, array: GuestArray,
         template: wasmtime::Rooted<wasmtime::StructRef>| -> wasmtime::Result<Option<GuestArray>> {
            #[cfg(any(windows, target_os = "macos"))]
            {
                // Native listeners reject client CA configuration before accepting traffic.
                let _ = (active(&mut caller, token), array, template);
                Ok(None)
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            {
                let Some(tls) = active(&mut caller, token).and_then(|exchange| exchange.tls.clone())
                    .filter(|tls| !tls.certificates.is_empty()) else {
                    return Ok(None);
                };
                archive::certificate_array(&mut caller, &array, &template, tls.certificates.clone())
                    .map(Some)
            }
        },
    )?;
    compute::link(linker)?;
    parameters::link(linker)?;
    request_headers::link(linker)?;
    request_origin::link(linker)?;
    request_identity::link(linker)?;
    cookies::link(linker)?;
    response_encoding::link(linker)?;
    response_locale::link(linker)?;
    response_headers::link(linker)?;
    multipart::link(linker)?;
    trailers::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletContextConfigure.name(),
        |mut caller: Caller<'_, Host>, operation: i32, value: i32| {
            if !caller.data().starting {
                return 0;
            }
            use abi::servlet_context_settings::*;
            match operation {
                CHECK_STARTING => 1,
                SESSION_TIMEOUT => {
                    caller.data_mut().sessions.set_default_timeout(value);
                    1
                }
                SESSION_TRACKING_MODES => {
                    i32::from(caller.data_mut().sessions.set_tracking_modes(value))
                }
                SERVLET_ASYNC_ENABLE
                | SERVLET_ASYNC_DISABLE
                | FILTER_ASYNC_ENABLE
                | FILTER_ASYNC_DISABLE => i32::from(caller.data_mut().routing.set_async_supported(
                    matches!(operation, FILTER_ASYNC_ENABLE | FILTER_ASYNC_DISABLE),
                    value,
                    matches!(operation, SERVLET_ASYNC_ENABLE | FILTER_ASYNC_ENABLE),
                )),
                _ => 0,
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestEncodedPath.name(),
        |mut caller: Caller<'_, Host>, token: i64, start: i32, end: i32, template: GuestArray| {
            active(&mut caller, token)
                .and_then(|exchange| parameters::encoded_path(exchange, start, end))
                .map(|raw| char_array(&mut caller, &template, raw.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestResourceIndex.name(),
        |mut caller: Caller<'_, Host>,
         content: GuestArray,
         accept: GuestArray,
         offers: GuestArray|
         -> wasmtime::Result<i32> {
            Ok(abi::rest_media::resource(
                &string(&mut caller, &content)?,
                &string(&mut caller, &accept)?,
                &string(&mut caller, &offers)?,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestResponseMedia.name(),
        |mut caller: Caller<'_, Host>, accept: GuestArray, offers: GuestArray| {
            let header = string(&mut caller, &accept)?;
            let candidates = string(&mut caller, &offers)?;
            abi::rest_media::select(&header, &candidates)
                .map(|media| char_array(&mut caller, &offers, media.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletDispatchMethod.name(),
        |mut caller: Caller<'_, Host>, token: i64| {
            active(&mut caller, token)
                .map_or(0, |exchange| verb_tag(exchange.dispatch_method().as_str()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletText.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         kind: i32,
         name: Option<GuestArray>,
         template: GuestArray| {
            let name = name.map(|name| string(&mut caller, &name)).transpose()?;
            if token != 0
                && let Some(text) = active(&mut caller, token)
                    .and_then(|exchange| exchange.request_text(kind))
            {
                let mut scratch = [0; 64];
                let units = archive::http::utf16_text(text, &mut scratch);
                return char_array_from_slice(&mut caller, &template, &units).map(Some);
            }
            // Older programmatic BASIC artifacts share the local-name selector.
            let challenge = matches!(
                kind,
                abi::servlet_credentials::CHALLENGE_TEXT | abi::servlet_request_origin::LOCAL_NAME
            ) && active(&mut caller, token)
                .is_some_and(|exchange| exchange.authentication.take_challenge());
            let value = match kind {
                abi::REST_FORM | abi::REST_ENCODED_FORM => parameters::rest_form(
                    &mut caller, token, name.as_deref(), kind == abi::REST_ENCODED_FORM,
                )?,
                abi::SERVLET_CONTEXT if token == 0 => {
                    let context = &caller.data().routing.context_path;
                    name.as_deref()
                        .is_none_or(|path| {
                            (!context.is_empty() && path == context)
                                || path
                                    .strip_prefix(context.as_str())
                                    .is_some_and(|part| part.starts_with('/'))
                        })
                        .then(|| context.encode_utf16().collect())
                }
                abi::SERVLET_CONTEXT_REQUEST_ENCODING => {
                    caller.data().default_encodings.request.clone()
                }
                abi::SERVLET_CONTEXT_RESPONSE_ENCODING => {
                    caller.data().default_encodings.response.clone()
                }
                abi::SERVLET_CONTEXT_SERVER_INFO => Some(
                    concat!("unjw/", env!("CARGO_PKG_VERSION"))
                        .encode_utf16()
                        .collect(),
                ),
                _ if challenge => caller
                    .data()
                    .routing
                    .security
                    .basic
                    .as_ref()
                    .and_then(|basic| std::str::from_utf8(basic.challenge.as_bytes()).ok())
                    .map(|text| text.encode_utf16().collect()),
                _ => active(&mut caller, token)
                    .and_then(|exchange| exchange.text(kind, name.as_deref())),
            };
            value
                .map(|units| char_array(&mut caller, &template, units))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletStatus.name(),
        |mut caller: Caller<'_, Host>, token: i64, status: i32| {
            active(&mut caller, token).map_or(0, |exchange| exchange.status(status))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletIsCommitted.name(),
        |mut caller: Caller<'_, Host>, token: i64| {
            i32::from(active(&mut caller, token).is_some_and(|exchange| exchange.is_committed()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletHeader.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         name: GuestArray,
         value: GuestArray,
         mode: i32|
         -> wasmtime::Result<i32> {
            let name = string(&mut caller, &name)?;
            let value = if mode & abi::SERVLET_HEADER_NULL_VALUE == 0 {
                Some(string(&mut caller, &value)?)
            } else {
                None
            };
            let mode = mode & !abi::SERVLET_HEADER_NULL_VALUE;
            Ok(i32::from(active(&mut caller, token).is_some_and(
                |exchange| exchange.header(&name, value.as_deref(), mode),
            )))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletRedirect.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         location: Option<GuestArray>,
         status: i32,
         clear: i32|
         -> wasmtime::Result<i32> {
            let location = location
                .map(|value| string(&mut caller, &value))
                .transpose()?;
            let body = if clear == 0 {
                RedirectBody::Keep
            } else {
                RedirectBody::ContextDefault
            };
            let result = active(&mut caller, token).map_or(0, |exchange| {
                exchange.redirect(location.as_deref(), status, body)
            });
            if result == 1 {
                flush_pending(&mut caller, token)?;
            }
            Ok(result)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletWrite.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         text: Option<GuestArray>,
         mode: i32|
         -> wasmtime::Result<i32> {
            if mode == -3 {
                return Ok(active(&mut caller, token).map_or(0, Exchange::select_writer));
            }
            if mode == -1
                && let Some(exchange) = active(&mut caller, token)
                && exchange.write_listener.is_some()
            {
                let status = exchange.write_status();
                if status != 1 {
                    return Ok(status);
                }
            }
            if mode >= 0
                && let Some(array) = text
            {
                let len = array.len(&caller)?;
                return write_guest_chars(&mut caller, token, &array, 0, len, mode).map(i32::from);
            }
            let text = text
                .map(|text| archive::http::units(&mut caller, &text))
                .transpose()?
                .unwrap_or_default();
            write_text(&mut caller, token, &text, mode).map(i32::from)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletWriteChars.name(),
        |mut caller: Caller<'_, Host>, token: i64, text: GuestArray, offset: i32, length: i32| {
            let offset = u32::try_from(offset)?;
            let length = u32::try_from(length)?;
            let total = text.len(&caller)?;
            wasmtime::ensure!(
                offset.checked_add(length).is_some_and(|end| end <= total),
                "invalid Servlet character slice"
            );
            write_guest_chars(&mut caller, token, &text, offset, length, 0).map(i32::from)
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::ServletReadBody.name(), read_body)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletReadAll.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         limit: i32,
         template: GuestArray|
         -> wasmtime::Result<Option<GuestArray>> {
            let data = read_all(&mut caller, token, limit)?;
            data.map(|data| bytes_array(&mut caller, &template, &data))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletBodyState.name(),
        |mut caller: Caller<'_, Host>, token: i64, operation: i32| {
            active(&mut caller, token).map_or(0, |exchange| {
                if operation == abi::SERVLET_BODY_READER_SELECTED {
                    i32::from(exchange.parameters_state.has_reader())
                } else if matches!(
                    operation,
                    abi::SERVLET_BODY_SELECT | abi::SERVLET_BODY_SELECT_READER
                ) {
                    if exchange.multipart.reading() {
                        abi::servlet_parameters::REENTRANT
                    } else {
                        exchange
                            .parameters_state
                            .select_input(operation == abi::SERVLET_BODY_SELECT_READER)
                    }
                } else {
                    exchange.request_body.state(operation)
                }
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletFilterAt.name(),
        |mut caller: Caller<'_, Host>, token: i64, index: i32| {
            active(&mut caller, token).map_or(abi::SERVLET_FILTER_INACTIVE, |exchange| {
                exchange
                    .filters
                    .get(index as usize)
                    .copied()
                    .unwrap_or(abi::SERVLET_FILTER_END)
            })
        },
    )?;
    Ok(())
}

fn write_guest_chars(
    caller: &mut Caller<'_, Host>,
    token: i64,
    array: &GuestArray,
    offset: u32,
    length: u32,
    mode: i32,
) -> wasmtime::Result<bool> {
    if length == 0 {
        return write_text(caller, token, &[], mode);
    }
    let mut start = 0usize;
    let total = length as usize;
    while start < total {
        let count = (total - start).min(COPY_SIZE);
        // Consume the slice before flushing. A flush may call back into
        // Java or resume another operation that needs the Store.
        #[cfg(all(target_os = "linux", feature = "trace-imports"))]
        let write_start = caller.data().imports.enabled().then(thread_cpu);
        let accepted = array.with_i16_range_and_data(
            &mut *caller,
            offset + start as u32,
            count,
            |units, host| {
                host.exchange
                    .as_mut()
                    .filter(|exchange| exchange.token == token)
                    .is_some_and(|exchange| exchange.write(units, mode))
            },
        )?;
        #[cfg(all(target_os = "linux", feature = "trace-imports"))]
        if let Some(start) = write_start {
            caller.data_mut().imports.write_cpu += thread_cpu() - start;
        }
        if !accepted || !flush_pending(caller, token)? {
            return Ok(false);
        }
        start += count;
    }
    if mode == 1 {
        let newline: &[u16] = if cfg!(windows) { &[13, 10] } else { &[10] };
        let accepted = active(caller, token).is_some_and(|exchange| exchange.write(newline, 0));
        return Ok(accepted && flush_pending(caller, token)?);
    }
    Ok(true)
}

fn write_text(
    caller: &mut Caller<'_, Host>,
    token: i64,
    text: &[u16],
    mode: i32,
) -> wasmtime::Result<bool> {
    if mode < 0 {
        let accepted = active(caller, token).is_some_and(|exchange| exchange.write(text, mode));
        return Ok(accepted && flush_pending(caller, token)?);
    }
    for chunk in text.chunks(COPY_SIZE) {
        let accepted = active(caller, token).is_some_and(|exchange| exchange.write(chunk, mode));
        if !accepted || !flush_pending(caller, token)? {
            return Ok(false);
        }
    }
    if mode == 1 {
        let newline: &[u16] = if cfg!(windows) { &[13, 10] } else { &[10] };
        let accepted = active(caller, token).is_some_and(|exchange| exchange.write(newline, 0));
        return Ok(accepted && flush_pending(caller, token)?);
    }
    Ok(true)
}

fn read_body(
    mut caller: Caller<'_, Host>,
    token: i64,
    output: Option<GuestArray>,
    offset: i32,
    length: i32,
    mode: i32,
) -> wasmtime::Result<i32> {
    if mode == abi::SERVLET_READ_ONLY_BUFFER || mode == abi::SERVLET_READ_BUFFER && length == 0 {
        let status = inspect_chunk(&mut caller, token, length as usize, |frames, length| {
            if length == 0 {
                0
            } else if frames.available() == 0 {
                -1
            } else {
                abi::SERVLET_BODY_READ_ONLY
            }
        })?;
        return Ok(status.unwrap_or_else(|failure| failure));
    }
    let fill = mode == 1;
    let output = output
        .as_ref()
        .map(|output| GuestBytes::new(&caller, output, offset, length))
        .transpose()?;
    if output.is_none() {
        wasmtime::ensure!(
            offset == 0 && length == 1,
            "single-byte read requires length one"
        );
    }
    let length = length as usize;
    let mut count = 0;
    while count < length {
        let bytes = match read_chunk(&mut caller, token, length - count)? {
            Ok(bytes) => bytes,
            Err(status) => return Ok(status),
        };
        if bytes.is_empty() {
            return Ok(if count == 0 && !fill {
                -1
            } else {
                count as i32
            });
        }
        let Some(output) = &output else {
            return Ok(i32::from(bytes[0]));
        };
        output.copy_from(&mut caller, count, &bytes)?;
        count += bytes.len();
        if !fill {
            break;
        }
    }
    Ok(count as i32)
}

fn read_all(
    caller: &mut Caller<'_, Host>,
    token: i64,
    limit: i32,
) -> wasmtime::Result<Option<Vec<u8>>> {
    if active(caller, token).is_none() {
        return Ok(None);
    }
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    let mut data = Vec::new();
    while data.len() < limit {
        let Ok(bytes) = read_chunk(caller, token, limit - data.len())? else {
            return Ok(None);
        };
        if bytes.is_empty() {
            break;
        }
        if bytes.len() > i32::MAX as usize - data.len() || data.try_reserve(bytes.len()).is_err() {
            return Ok(None);
        }
        data.extend_from_slice(&bytes);
    }
    Ok(Some(data))
}

fn read_chunk(
    caller: &mut Caller<'_, Host>,
    token: i64,
    length: usize,
) -> wasmtime::Result<std::result::Result<Bytes, i32>> {
    inspect_chunk(caller, token, length, BodyFrames::take)
}

fn inspect_chunk<T>(
    caller: &mut Caller<'_, Host>,
    token: i64,
    length: usize,
    read: impl FnOnce(&mut BodyFrames, usize) -> T,
) -> wasmtime::Result<std::result::Result<T, i32>> {
    loop {
        let events = IoEvents::new(&caller.data().archive);
        let Some(exchange) = active(caller, token) else {
            return Ok(Err(abi::SERVLET_BODY_ERROR));
        };
        let body = &mut exchange.request_body;
        if let Some(ready) = body.nonblocking_readiness() {
            return Ok(ready.map(|()| read(&mut body.frames, length)));
        }
        if let Some(ready) = events.wait(body.prepare_read(length)) {
            return Ok(ready
                .map(|()| read(&mut body.frames, length))
                .map_err(|_| abi::SERVLET_BODY_ERROR));
        }
        // Release the exchange borrow before entering Java on the owning store.
        stages::poll_ready(caller, |host| &mut host.archive)?;
    }
}

fn active<'a>(caller: &'a mut Caller<'_, Host>, token: i64) -> Option<&'a mut Exchange> {
    caller
        .data_mut()
        .exchange
        .as_mut()
        .filter(|exchange| exchange.token == token)
}
