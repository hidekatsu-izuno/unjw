//! Servlet registration and WasmGC lifecycle entry points for binary archives.

mod availability;
mod dynamic;
pub(super) use dynamic::prepare_components;
pub(in crate::wasm::bytecode) mod injection;
mod lifecycle;
mod security;
pub(in crate::wasm::bytecode) mod session_store;

pub(in crate::wasm::bytecode) use security::collect as collect_security;

use std::io::{Read, Seek};

use anyhow::{Result, ensure};
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::{
        binary_archive::{BinaryArchive, Scope, war_library_name},
        classfile::MethodRef,
    },
    wasm::{
        archive::Resource,
        archive_runtime::{self as abi, Import},
        http::{
            BinaryContext, BinaryDeployment, BinaryRegistration, LifecycleMethods,
            binary_registrations,
        },
    },
};

use super::{
    Class, FILTER, FILTER_INIT, INIT, SERVICE, Scope as ListenerScope, asynchronous, attributes,
    emit, error, initializers, listeners, registration, upgrade,
};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    classes::OBJECT,
    collections,
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{CONSTRUCTOR, Linker, NULL_REF},
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Phase {
    Start,
    Handle,
    Direct,
    Dispatch,
    AsyncRun,
    AsyncDispatch,
    AsyncFinish,
    AsyncRead,
    AsyncWrite,
    AsyncNotify,
    AsyncError,
    AsyncErrorCause,
    UpgradeInit,
    UpgradeDestroy,
    Error,
    Continue,
    RequestInitialize,
    RequestDestroy,
    SessionCreate,
    SessionDestroy,
    SessionIdChange,
    SessionExpire,
    SessionConsume,
    SessionBinding { bound: bool },
    AttributeChange(ListenerScope),
    Stop,
}

const DEPLOYMENT_LOCALS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
];
const START_LOCALS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
];
const FIRST_FAILURE: u32 = 1;
pub(super) const CAUGHT_FAILURE: u32 = 2;
const HANDLE_REQUEST: u32 = 2;
const HANDLE_TLS_TEXT: u32 = 6;
const HANDLE_TLS_KEY_SIZE: u32 = 7;

pub(in crate::wasm::bytecode) fn registrations<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    entry: Option<&str>,
    namespace: crate::java::classfile::JakartaNamespace<'_>,
    release: u16,
) -> Result<BinaryDeployment> {
    const WEB_XML: &str = "WEB-INF/web.xml";
    let mut resources = Vec::new();
    let descriptor = archive
        .units()
        .iter()
        .enumerate()
        .find_map(|(unit, contents)| {
            (contents.path == "."
                && matches!(
                    contents.scope,
                    Scope::Application | Scope::WebRoot | Scope::Launcher
                ))
            .then(|| {
                contents
                    .entries
                    .iter()
                    .position(|entry| entry.archive_name == WEB_XML)
            })
            .flatten()
            .map(|entry| (unit, entry))
        });
    if let Some((unit, entry)) = descriptor {
        resources.push(Resource::new(
            WEB_XML.into(),
            archive.read_entry(unit, entry)?,
        ));
    }
    let libraries: Vec<_> = archive
        .units()
        .iter()
        .filter(|unit| unit.scope == Scope::Dependency && war_library_name(&unit.path).is_some())
        .map(|unit| unit.path.clone())
        .collect();
    for path in libraries {
        resources.push(Resource::new(path.clone(), archive.read_member(0, &path)?));
    }
    let opentelemetry = archive.opentelemetry;
    binary_registrations(archive, resources, entry, namespace, |name| {
        let Some(class) = Builtin::provided(name, release, opentelemetry) else {
            return Vec::new();
        };
        class
            .parent()
            .into_iter()
            .chain(crate::wasm::bytecode::declarations::interfaces(
                class, release,
            ))
            .map(|parent| parent.name().to_owned())
            .collect()
    })
    .map_err(Into::into)
}

pub(in crate::wasm::bytecode) struct Plan {
    pub(in crate::wasm::bytecode) distributable: bool,
    servlets: Components,
    require_security: Option<u32>,
    require_descriptor_security: Option<u32>,
    require_deny_uncovered: Option<u32>,
    require_role_references: Option<u32>,
    require_protected_transport: Option<u32>,
    basic_authentication: Option<u32>,
    // Only linked when the application can register a server module.
    // Factory and context globals, plus the virtual removal call.
    pub(in crate::wasm::bytecode) auth_module_stop: Option<(u32, u32, u32)>,
    basic_session: Option<(u32, u32)>,
    startup: Option<StartupOrder>,
    cdi_lifecycle: injection::event::Lifecycle,
    filters: Option<Filters>,
    context: Context,
    initializers: initializers::Plan,
    websocket_start: Vec<W<'static>>,
    pub(super) listeners: listeners::Plan,
    pub(super) listener_callbacks: Option<std::rc::Rc<LifecycleMethods>>,
    session_store: Option<session_store::Adapter>,
    request_callbacks: Option<RequestCallbacks>,
    request_attribute_report: Option<RequestAttributeReport>,
    request: u32,
    initial_request_attributes: Vec<W<'static>>,
    response: u32,
    service: u32,
    default_servlet: u32,
    dispatch: u32,
    errors: Option<(u32, error::Plan)>,
    asynchronous: Option<Asynchronous>,
    streams: StreamCallbacks,
    upgrade: upgrade::Plan,
}

struct Asynchronous {
    context: u32,
    run: u32,
    state: u32,
    notifications: asynchronous::Notifications,
    error_cause: Option<asynchronous::ErrorCause>,
}

struct StartupOrder {
    array: u32,
    sort: u32,
}

struct StreamCallbacks {
    read: [u32; 3],
    write: [u32; 2],
    io_exception: u32,
}

pub(super) struct RequestCallbacks {
    initialize: u32,
    destroy: u32,
    set_attribute: u32,
    error_attribute: u32,
    log: u32,
    failure_messages: [u32; 2],
    request: u32,
    response: ListenerErrorResponse,
    fatal: FatalListenerError,
}

#[derive(Clone, Copy)]
struct ListenerErrorResponse {
    committed: u32,
    reset: u32,
    send_error: u32,
}

impl ListenerErrorResponse {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            committed: emit::virtual_method(OBJECT, Class::Response, "isCommitted", "()Z", linker)?,
            reset: emit::virtual_method(OBJECT, Class::Response, "reset", "()V", linker)?,
            send_error: emit::virtual_method(OBJECT, Class::HttpResponse, "sendError", "(I)V", linker)?,
        })
    }

    fn emit(&self, response: impl IntoIterator<Item = W<'static>> + Clone, code: &mut Vec<W<'static>>) {
        code.extend(response.clone());
        code.extend([W::Call(self.committed), W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend(response.clone());
        code.push(W::Call(self.reset));
        code.extend(response);
        code.extend([W::I32Const(500), W::Call(self.send_error), W::End]);
    }
}

pub(super) struct FatalListenerError {
    virtual_machine_error: u32,
    stack_overflow: u32,
}

impl FatalListenerError {
    pub(super) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            virtual_machine_error: linker.exception(Builtin::VirtualMachineError),
            stack_overflow: linker.exception(Builtin::StackOverflowError),
        }
    }

    pub(super) fn rethrow(&self, failure: u32, code: &mut Vec<W<'static>>) {
        use wasm_encoder::HeapType::Concrete;
        code.extend([
            W::LocalGet(failure),
            W::RefTestNonNull(Concrete(self.virtual_machine_error)),
            W::LocalGet(failure),
            W::RefTestNonNull(Concrete(self.stack_overflow)),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(failure),
            W::Throw(TAG),
            W::End,
        ]);
    }
}

struct RequestAttributeReport {
    response: ListenerErrorResponse,
    get: u32,
    name: u32,
    throwable: u32,
}

impl RequestAttributeReport {
    fn read(&self, request: u32, code: &mut Vec<W<'static>>) {
        code.extend([W::LocalGet(request), W::Call(self.name), W::Call(self.get)]);
    }

    fn test_throwable(&self) -> W<'static> {
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(self.throwable))
    }
}

impl RequestCallbacks {
    fn record(&self, request: u32, failure: u32, code: &mut Vec<W<'static>>) {
        preserve_failure(
            [
                W::LocalGet(request),
                W::Call(self.error_attribute),
                W::LocalGet(failure),
                W::Call(self.set_attribute),
            ],
            code,
        );
    }

    pub(super) fn listener_failed(
        &self,
        context: u32,
        destroy: bool,
        failure: u32,
        code: &mut Vec<W<'static>>,
    ) {
        self.fatal.rethrow(failure, code);
        preserve_failure(
            [
                W::GlobalGet(context),
                W::Call(self.failure_messages[usize::from(destroy)]),
                W::LocalGet(failure),
                W::Call(self.log),
            ],
            code,
        );
        self.record(0, failure, code);
        // Use the default report once listener notification has finished.
        // A committed response or an earlier sendError already owns the output.
        if destroy {
            // Async completion delivers the event without the synchronous error reporter.
            code.extend([W::LocalGet(1), W::If(BlockType::Empty)]);
        }
        self.response.emit(emit::get(self.request, asynchronous::REQUEST_RESPONSE, 0), code);
        if destroy {
            code.push(W::End);
        }
    }
}

struct Context {
    websocket_name: u32,
    websocket_container: u32,
    jsp: Vec<W<'static>>,
    class: u32,
    global: u32,
    strings: u32,
    name: Option<u32>,
    params: Vec<u32>,
    version: (u8, u8),
    ordered_libraries: Option<OrderedLibraries>,
    temp_name: u32,
    temp_path: u32,
    file: u32,
    attribute: u32,
    session_timeout: i32,
    session_tracking_modes: i32,
    session_cookie: u32,
    session_cookie_name: Option<u32>,
    session_cookie_attributes: Vec<u32>,
    registrations: registration::Plan,
}

struct OrderedLibraries {
    name: u32,
    entries: Vec<u32>,
    objects: u32,
    list: u32,
}

struct Filters {
    components: Components,
    chain: u32,
    continue_chain: u32,
    do_filter: u32,
    filter_at: u32,
    inactive: u32,
}

struct Components {
    dynamic: Option<dynamic::Factory>,
    registration: u32,
    pairs: u32,
    entries: Vec<Instance>,
    config: u32,
    init: u32,
    destroy: u32,
    filter: bool,
}

struct Instance {
    availability: Option<availability::Plan>,
    instance: GuestInstance,
    name: u32,
    slot: usize,
}

pub(super) struct GuestInstance {
    pub class: u32,
    pub global: u32,
    initializer: u32,
    constructor: u32,
    lifecycle: lifecycle::Callbacks,
}

impl Plan {
    pub fn new<R: Read + Seek>(
        mut deployment: BinaryDeployment,
        linker: &mut Linker<R>,
    ) -> Result<(Self, Vec<u8>)> {
        for endpoint in deployment.mappings.websockets.entries() {
            crate::wasm::bytecode::websocket::validate_server(&endpoint.class, linker)?;
        }
        injection::resource::prepare(&mut deployment.context.environment, linker)?;
        linker.bean_discovery.environment = std::mem::take(&mut deployment.context.environment);
        let may_dispatch_async = deployment.may_dispatch_async();
        let require_descriptor_security = (!deployment.mappings.descriptor_security.is_empty())
            .then(|| linker.import(Import::ServletRequireDescriptorSecurity));
        let require_deny_uncovered = deployment
            .mappings
            .deny_uncovered_methods
            .then(|| linker.import(Import::ServletRequireDenyUncovered));
        let role_references = &deployment.mappings.role_references;
        let require_role_references = (!role_references.links.is_empty()
            || role_references.declared_double_star && deployment.mappings.basic.is_none())
        .then(|| linker.import(Import::ServletRequireRoleReferences));
        let require_protected_transport = (!deployment.mappings.protected_transport.is_empty())
            .then(|| linker.import(Import::ServletRequireProtectedTransport));
        let require_security = (!deployment.mappings.security.is_empty()
            || require_descriptor_security.is_some())
        .then(|| linker.import(Import::ServletRequireSecurity));
        let basic_authentication = deployment
            .mappings
            .basic
            .is_some()
            .then(|| linker.import(Import::ServletAuthentication));
        let startup = if deployment.servlets.is_empty()
            && deployment.initializers.is_empty()
            && deployment.listeners.is_empty()
        {
            None
        } else {
            Some(StartupOrder {
                array: linker.classes.load("[I")?,
                sort: linker.import(Import::ServletStartupOrder),
            })
        };
        let registrations = registration::Plan::new(&deployment, linker)?;
        let has_initializers = !deployment.initializers.is_empty();
        let initializers = initializers::Plan::new(deployment.initializers, linker)?;
        let websocket_start = initializers::websocket::startup(deployment.websocket_archives, linker)?;
        if !deployment.annotated_servlets.is_empty() {
            let servlet = linker.classes.load_builtin(Builtin::Servlet(Class::Http));
            for name in deployment.annotated_servlets {
                let class = linker.classes.load(&name.replace('.', "/"))?;
                ensure!(
                    linker.classes.is_assignable(class, servlet),
                    "@WebServlet class {name} must extend jakarta.servlet.http.HttpServlet"
                );
            }
        }
        let callbacks = deployment
            .deployment_annotations
            .then_some(&deployment.lifecycle);
        let listeners =
            listeners::Plan::new(deployment.listeners, callbacks, deployment.session_store, has_initializers, linker)?;
        let session_store = deployment.session_store
            .then(|| session_store::Adapter::link(listeners.first_global(), linker))
            .transpose()?;
        deployment.mappings.request_listeners = listeners.has_request();
        let encoded_mappings = deployment.mappings.encode()?;
        let request_callbacks = if listeners.has_request() {
            Some(RequestCallbacks {
                initialize: linker.servlet_phase(Phase::RequestInitialize),
                destroy: linker.servlet_phase(Phase::RequestDestroy),
                set_attribute: emit::virtual_method(
                    OBJECT,
                    Class::Request,
                    "setAttribute",
                    "(Ljava/lang/String;Ljava/lang/Object;)V",
                    linker,
                )?,
                error_attribute: text("jakarta.servlet.error.exception", linker),
                log: emit::virtual_method(OBJECT, Class::Context, "log", super::LOG_THROWABLE, linker)?,
                failure_messages: [
                    text("Servlet requestInitialized listener failed", linker),
                    text("Servlet requestDestroyed listener failed", linker),
                ],
                request: linker.classes.load_builtin(Builtin::Servlet(Class::RequestImpl)),
                response: ListenerErrorResponse::new(linker)?,
                fatal: FatalListenerError::new(linker),
            })
        } else {
            None
        };
        let request_attribute_report = if listeners.has_attributes(ListenerScope::Request) {
            Some(RequestAttributeReport {
                response: ListenerErrorResponse::new(linker)?,
                get: emit::virtual_method(OBJECT, Class::Request, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;", linker)?,
                name: text("jakarta.servlet.error.exception", linker),
                throwable: linker.classes.load_builtin(Builtin::Throwable),
            })
        } else {
            None
        };
        let filters = if deployment.filters.is_empty() && listeners.dynamic.is_none() {
            None
        } else {
            Some(Filters {
                components: Components::new(
                    deployment.filters,
                    Class::Filter,
                    Class::FilterConfigImpl,
                    FILTER_INIT,
                    callbacks,
                    linker,
                )?,
                chain: linker.builtin_instance(Builtin::Servlet(Class::FilterChainImpl)),
                continue_chain: emit::virtual_method(
                    OBJECT,
                    Class::FilterChain,
                    "doFilter",
                    SERVICE,
                    linker,
                )?,
                do_filter: emit::virtual_method(OBJECT, Class::Filter, "doFilter", FILTER, linker)?,
                filter_at: linker.import(Import::ServletFilterAt),
                inactive: linker.exception(Builtin::IllegalStateException),
            })
        };
        let request = linker.builtin_instance(Builtin::Servlet(Class::RequestImpl));
        let basic_session = if deployment
            .mappings
            .basic
            .as_ref()
            .is_some_and(|config| config.session_authentication)
        {
            Some((
                super::program_authentication::rotator(request, linker)?,
                linker.import(Import::ServletCredentials),
            ))
        } else {
            None
        };
        let response = linker.builtin_instance(Builtin::Servlet(Class::ResponseImpl));
        let dispatch = linker.servlet_phase(Phase::Dispatch);
        let has_error_pages =
            !deployment.exception_pages.is_empty() || !deployment.mappings.error_pages.is_empty();
        let asynchronous = if !may_dispatch_async {
            None
        } else {
            let class = linker.builtin_instance(Builtin::Servlet(Class::AsyncContextImpl));
            let run = linker
                .virtual_call(
                    OBJECT,
                    &MethodRef {
                        class: "java/lang/Runnable".into(),
                        name: "run".into(),
                        descriptor: "()V".into(),
                    },
                    true,
                )?
                .0;
            Some(Asynchronous {
                context: class,
                run,
                state: linker.import(Import::ServletAsync),
                notifications: asynchronous::Notifications::new(linker)?,
                error_cause: has_error_pages
                    .then(|| asynchronous::ErrorCause::new(linker))
                    .transpose()?,
            })
        };
        let read = [
            emit::virtual_method(
                OBJECT,
                Class::ReadListener,
                "onDataAvailable",
                "()V",
                linker,
            )?,
            emit::virtual_method(OBJECT, Class::ReadListener, "onAllDataRead", "()V", linker)?,
            emit::virtual_method(
                OBJECT,
                Class::ReadListener,
                "onError",
                "(Ljava/lang/Throwable;)V",
                linker,
            )?,
        ];
        let write = [
            emit::virtual_method(
                OBJECT,
                Class::WriteListener,
                "onWritePossible",
                "()V",
                linker,
            )?,
            emit::virtual_method(
                OBJECT,
                Class::WriteListener,
                "onError",
                "(Ljava/lang/Throwable;)V",
                linker,
            )?,
        ];
        let default_servlet = linker.builtin_instance(Builtin::Servlet(Class::DefaultServlet));
        let mut errors = None;
        if has_error_pages {
            let plan = error::Plan::new(
                deployment.exception_pages,
                request,
                response,
                dispatch,
                linker,
            )?;
            errors = Some((linker.servlet_phase(Phase::Error), plan));
        }
        Ok((Self {
            distributable: deployment.distributable,
            servlets: Components::new(
                deployment.servlets,
                Class::Servlet,
                Class::ConfigImpl,
                INIT,
                callbacks,
                linker,
            )?,
            require_security,
            require_descriptor_security,
            require_deny_uncovered,
            require_role_references,
            require_protected_transport,
            basic_authentication,
            auth_module_stop: None,
            basic_session,
            startup,
            cdi_lifecycle: injection::event::Lifecycle::link(linker)?,
            filters,
            context: Context::new(deployment.context, registrations, linker)?,
            initializers,
            websocket_start,
            listeners,
            listener_callbacks: deployment
                .deployment_annotations
                .then(|| std::rc::Rc::new(deployment.lifecycle)),
            session_store,
            request_callbacks,
            request_attribute_report,
            request,
            initial_request_attributes: attributes::transport(
                request,
                HANDLE_REQUEST,
                HANDLE_TLS_KEY_SIZE,
                HANDLE_TLS_TEXT,
                deployment.mappings.basic.as_ref().is_some_and(|config| config.client_cert),
                linker,
            )?,
            response,
            service: emit::virtual_method(OBJECT, Class::Servlet, "service", SERVICE, linker)?,
            default_servlet,
            dispatch,
            errors,
            asynchronous,
            streams: StreamCallbacks {
                read,
                write,
                io_exception: linker.exception(Builtin::IOException),
            },
            upgrade: upgrade::Plan::new(linker)?,
        }, encoded_mappings))
    }

    pub fn context_global(&self) -> u32 {
        self.context.global
    }

    pub fn has_filters(&self) -> bool {
        self.filters.is_some()
    }

    pub fn has_errors(&self) -> bool {
        self.errors.is_some()
    }

    pub fn has_attribute_listeners(&self, scope: ListenerScope) -> bool {
        self.listeners.has_attributes(scope)
    }

    pub fn session_store_writer(&self) -> Option<(u32, u32)> {
        self.session_store.as_ref().map(session_store::Adapter::writer)
    }

    pub fn session_store_removal(&self) -> Option<(u32, u32)> {
        self.session_store.as_ref().map(session_store::Adapter::removal)
    }

    pub fn has_session_event(&self, phase: Phase) -> bool {
        match phase {
            Phase::SessionCreate | Phase::SessionDestroy => self.listeners.has_session_lifecycle(),
            Phase::SessionIdChange => self.listeners.has_session_ids(),
            Phase::SessionExpire | Phase::SessionBinding { .. } => true,
            _ => false,
        }
    }

    pub fn emit(&self, phase: Phase) -> (Signature, Body) {
        let mut code = Vec::new();
        let (params, locals): (_, &[_]) = match phase {
            Phase::Start => {
                if let Some(require_security) = self.require_security {
                    code.push(W::Call(require_security));
                }
                if let Some(require_descriptor_security) = self.require_descriptor_security {
                    code.push(W::Call(require_descriptor_security));
                }
                if let Some(require_deny_uncovered) = self.require_deny_uncovered {
                    code.push(W::Call(require_deny_uncovered));
                }
                if let Some(require_role_references) = self.require_role_references {
                    code.push(W::Call(require_role_references));
                }
                if let Some(require_protected_transport) = self.require_protected_transport {
                    code.push(W::Call(require_protected_transport));
                }
                if let Some(authentication) = self.basic_authentication {
                    code.extend(super::authentication::flag(
                        W::I64Const(0),
                        abi::servlet_authentication::CHECK,
                        authentication,
                    ));
                }
                if let Some((_, credentials)) = self.basic_session {
                    code.extend([
                        W::I64Const(0),
                        W::I32Const(abi::servlet_credentials::CHECK),
                        W::RefNull(super::super::arrays::ARRAY_HEAP),
                        W::RefNull(super::super::arrays::ARRAY_HEAP),
                        W::Call(credentials),
                        W::Drop,
                    ]);
                }
                self.context.start(&mut code);
                code.extend_from_slice(&self.cdi_lifecycle.start);
                self.initializers.start(self.context.global, &mut code);
                code.extend_from_slice(&self.websocket_start);
                self.listeners.start(self.context.global, &mut code);
                throw_failure(&mut code);
                if let Some(filters) = &self.filters {
                    for filter in &filters.components.entries {
                        filters
                            .components
                            .activate(filter, &self.context, 0, &mut code);
                    }
                    filters.components.start_dynamic(&self.context, &mut code);
                }
                if let Some(order) = &self.startup {
                    self.servlets
                        .activate_eager(order, &self.context, &mut code);
                }
                (Vec::new(), START_LOCALS)
            }
            Phase::Direct => {
                // Parameter 2 carries the verb. The request can use the TLS
                // text temporary since no transport attributes are required.
                self.handle(HANDLE_TLS_TEXT, Some(2), &mut code);
                (
                    vec![Value::Int, Value::Long, Value::Int],
                    &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
                )
            }
            Phase::Handle => {
                self.handle(HANDLE_REQUEST, None, &mut code);
                (
                    vec![Value::Int, Value::Long],
                    &[
                        PAYLOAD,
                        PAYLOAD,
                        PAYLOAD,
                        ValType::I32,
                        PAYLOAD,
                        ValType::I32,
                    ],
                )
            }
            Phase::AsyncRun => {
                let run = self
                    .asynchronous
                    .as_ref()
                    .expect("asynchronous deployment")
                    .run;
                code.extend([W::LocalGet(0), W::Call(run)]);
                (vec![Value::Ref(OBJECT)], &[][..])
            }
            Phase::AsyncDispatch => {
                let context = self
                    .asynchronous
                    .as_ref()
                    .expect("asynchronous deployment")
                    .context;
                code.extend([W::LocalGet(0), W::LocalGet(1)]);
                code.extend(emit::get(context, 2, 2));
                code.extend(emit::get(context, 3, 2));
                code.push(W::Call(self.dispatch));
                (vec![Value::Int, Value::Long, Value::Ref(OBJECT)], &[][..])
            }
            Phase::AsyncFinish => {
                let context = self
                    .asynchronous
                    .as_ref()
                    .expect("asynchronous deployment")
                    .context;
                if let Some(callbacks) = &self.request_callbacks {
                    code.extend(emit::get(context, asynchronous::ORIGINAL_REQUEST, 0));
                    code.extend([W::I32Const(0), W::Call(callbacks.destroy)]);
                }
                (vec![Value::Ref(OBJECT)], &[][..])
            }
            Phase::AsyncError => {
                if let Some((error, _)) = self.errors.as_ref() {
                    let context = self
                        .asynchronous
                        .as_ref()
                        .expect("asynchronous deployment")
                        .context;
                    code.extend(emit::get(context, 0, 0));
                    code.extend(emit::get(context, asynchronous::ORIGINAL_REQUEST, 0));
                    code.push(W::LocalTee(2));
                    code.extend(emit::get(self.request, asynchronous::REQUEST_RESPONSE, 2));
                    code.extend([W::LocalGet(1), W::Call(*error), W::Drop]);
                }
                (vec![Value::Ref(OBJECT); 2], &[PAYLOAD])
            }
            Phase::AsyncNotify => {
                let plan = self.asynchronous.as_ref().expect("asynchronous deployment");
                return plan.notifications.emit(plan.context);
            }
            Phase::AsyncErrorCause => {
                let plan = self.asynchronous.as_ref().expect("asynchronous deployment");
                return plan
                    .error_cause
                    .as_ref()
                    .expect("configured asynchronous error pages")
                    .emit(plan.context);
            }
            Phase::UpgradeInit | Phase::UpgradeDestroy => {
                return self.upgrade.emit(matches!(phase, Phase::UpgradeInit));
            }
            Phase::AsyncRead | Phase::AsyncWrite => {
                let plan = &self.streams;
                let (callbacks, failure) = if matches!(phase, Phase::AsyncRead) {
                    (&plan.read[..2], plan.read[2])
                } else {
                    (&plan.write[..1], plan.write[1])
                };
                for (event, call) in callbacks.iter().enumerate() {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(event as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(*call),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::StructNewDefault(plan.io_exception),
                    W::Else,
                    W::LocalGet(2),
                    W::End,
                    W::Call(failure),
                ]);
                (
                    vec![Value::Ref(OBJECT), Value::Int, Value::Ref(OBJECT)],
                    &[][..],
                )
            }
            Phase::Error => {
                return self
                    .errors
                    .as_ref()
                    .expect("configured Servlet error pages")
                    .1
                    .emit();
            }
            Phase::Dispatch => {
                for (index, servlet) in self.servlets.entries.iter().enumerate() {
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(index as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    let plan = servlet.availability.as_ref().expect("servlet registration");
                    plan.check(&mut code);
                    exceptions::open_catch(&mut code);
                    self.servlets.activate(servlet, &self.context, 4, &mut code);
                    if let Some(filters) = &self.filters {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(0),
                            W::GlobalGet(servlet.instance.global),
                            W::StructNew(filters.chain),
                        ]);
                    } else {
                        code.push(W::GlobalGet(servlet.instance.global));
                    }
                    code.extend([
                        W::LocalGet(2),
                        W::LocalGet(3),
                        W::Call(
                            self.filters
                                .as_ref()
                                .map_or(self.service, |filters| filters.continue_chain),
                        ),
                        W::Return,
                    ]);
                    exceptions::close_catch(&mut code);
                    plan.record(availability::DISPATCH_ENTRY, 4, 5, &mut code);
                    plan.respond(&mut code);
                    plan.unload(&servlet.instance, self.servlets.destroy, 4, &mut code);
                    code.extend([W::Return, W::End]);
                }
                if self.servlets.dynamic.is_some() {
                    let filters = self.filters.as_ref().expect("registration during startup");
                    code.extend([
                        W::LocalGet(0),
                        W::I32Const(abi::web::DEFAULT_SERVLET),
                        W::I32Ne,
                        W::If(BlockType::Empty),
                    ]);
                    self.servlets
                        .dispatch_dynamic(&self.context, filters, &mut code);
                    code.push(W::End);
                }
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(abi::web::DEFAULT_SERVLET),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::Unreachable,
                    W::End,
                ]);
                if self.filters.is_some() {
                    code.extend([W::LocalGet(1), W::I32Const(0)]);
                }
                code.extend([W::LocalGet(1), W::StructNew(self.default_servlet)]);
                if let Some(filters) = &self.filters {
                    code.push(W::StructNew(filters.chain));
                }
                code.extend([
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::Call(
                        self.filters
                            .as_ref()
                            .map_or(self.service, |filters| filters.continue_chain),
                    ),
                ]);
                (
                    vec![
                        Value::Int,
                        Value::Long,
                        Value::Ref(self.request),
                        Value::Ref(self.response),
                    ],
                    &[PAYLOAD, ValType::I32, PAYLOAD],
                )
            }
            Phase::RequestInitialize => {
                return self.listeners.lifecycle_event(
                    ListenerScope::Request,
                    self.context.global,
                    false,
                    self.request_callbacks.as_ref(),
                );
            }
            Phase::RequestDestroy => {
                return self.listeners.lifecycle_event(
                    ListenerScope::Request,
                    self.context.global,
                    true,
                    self.request_callbacks.as_ref(),
                );
            }
            Phase::SessionCreate | Phase::SessionDestroy => {
                return self.listeners.lifecycle_event(
                    ListenerScope::Session,
                    self.context.global,
                    phase == Phase::SessionDestroy,
                    None,
                );
            }
            Phase::SessionIdChange => return self.listeners.session_id_event(),
            Phase::AttributeChange(scope) => {
                return self.listeners.attribute_event(scope, self.context.global);
            }
            Phase::Continue => {
                let filters = self.filters.as_ref().expect("linked filter chain");
                filters.advance(&self.context, self.service, &mut code);
                (vec![Value::Ref(OBJECT); 3], &[ValType::I32])
            }
            Phase::Stop
            | Phase::SessionExpire
            | Phase::SessionConsume
            | Phase::SessionBinding { .. } => {
                unreachable!("emitted by the linker")
            }
        };
        code.push(W::End);
        (
            Signature {
                params,
                result: None,
            },
            Body::new(locals.iter().copied(), code),
        )
    }

    pub fn stop(
        &self,
        close_sessions: Option<u32>,
        singletons: &[(u32, Vec<u32>)],
        release: Option<u32>,
    ) -> (Signature, Body) {
        let mut code = Vec::new();
        self.servlets.stop_dynamic(&self.context, &mut code);
        self.servlets.destroy(&mut code);
        if let Some(filters) = &self.filters {
            filters.components.stop_dynamic(&self.context, &mut code);
            filters.components.destroy(&mut code);
        }
        if let Some(adapter) = &self.session_store {
            adapter.stopping(&mut code);
        }
        if let Some(close) = close_sessions {
            code.push(W::Call(close));
        }
        self.listeners.stop(self.context.global, &mut code);
        if let Some((factory, context, remove)) = self.auth_module_stop {
            code.extend([
                W::GlobalGet(factory),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            remember_failure(
                [W::GlobalGet(factory), W::GlobalGet(context), W::Call(remove)],
                &mut code,
            );
            code.extend([
                W::End,
                W::RefNull(NULL_REF),
                W::GlobalSet(factory),
                W::RefNull(NULL_REF),
                W::GlobalSet(context),
            ]);
        }
        if !self.cdi_lifecycle.stop.is_empty() {
            remember_failure(self.cdi_lifecycle.stop.iter().cloned(), &mut code);
        }
        // Factories are linked dependency-first. Release their consumers first.
        for (global, callbacks) in singletons.iter().rev() {
            code.extend([
                W::GlobalGet(*global),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            for &callback in callbacks {
                remember_failure([W::GlobalGet(*global), W::Call(callback)], &mut code);
            }
            if let Some(release) = release {
                remember_failure([W::GlobalGet(*global), W::Call(release)], &mut code);
            }
            code.extend([W::RefNull(NULL_REF), W::GlobalSet(*global), W::End]);
        }
        if !self.cdi_lifecycle.shutdown.is_empty() {
            remember_failure(self.cdi_lifecycle.shutdown.iter().cloned(), &mut code);
        }
        code.extend([W::RefNull(NULL_REF), W::GlobalSet(self.context.global)]);
        throw_failure(&mut code);
        code.push(W::End);
        (
            Signature {
                params: Vec::new(),
                result: None,
            },
            Body::new(DEPLOYMENT_LOCALS.iter().copied(), code),
        )
    }

    fn create_request(&self, response: u32, verb: W<'static>, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(1),
            W::RefNull(NULL_REF),
            W::StructNew(self.response),
            W::LocalSet(response),
            W::LocalGet(1),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::GlobalGet(self.context.global),
            W::LocalGet(response),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            verb,
            W::StructNew(self.request),
        ]);
    }

    fn handle(&self, request: u32, verb: Option<u32>, code: &mut Vec<W<'static>>) {
        const RESPONSE: u32 = 3;
        const FAILURE: u32 = 4;
        const AUTHORIZATION: u32 = 5;
        self.create_request(RESPONSE, verb.map_or(W::I32Const(0), W::LocalGet), code);
        code.push(W::LocalSet(request));
        if verb.is_none() {
            code.extend_from_slice(&self.initial_request_attributes);
        }
        if let Some(adapter) = &self.session_store {
            adapter.restore(self.context.global, code);
        }
        let dispatch = [
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(request),
            W::LocalGet(RESPONSE),
            W::Call(self.dispatch),
        ];
        if self.errors.is_none()
            && self.request_callbacks.is_none()
            && self.request_attribute_report.is_none()
            && self.asynchronous.is_none()
            && self.require_security.is_none()
            && self.basic_authentication.is_none()
        {
            code.extend(dispatch);
            return;
        }
        if let Some(callbacks) = &self.request_callbacks {
            code.extend([
                W::LocalGet(request),
                W::Call(callbacks.initialize),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
            ]);
        }
        if let Some(authentication) = self.basic_authentication {
            code.extend([
                W::LocalGet(1),
                W::I32Const(abi::servlet_authentication::BEGIN),
                W::RefNull(super::super::arrays::ARRAY_HEAP),
                W::Call(authentication),
                W::LocalSet(AUTHORIZATION),
            ]);
            if let Some((rotator, credentials)) = self.basic_session {
                code.extend([
                    W::LocalGet(AUTHORIZATION),
                    W::I32Const(abi::servlet_credentials::ROTATE_FLAG),
                    W::I32And,
                    W::If(BlockType::Empty),
                ]);
                super::program_authentication::rotation(
                    self.request,
                    request,
                    rotator,
                    credentials,
                    code,
                );
                code.push(W::End);
            }
        }
        code.push(W::Block(BlockType::Empty));
        if self.basic_session.is_some() {
            code.extend([
                W::LocalGet(AUTHORIZATION),
                W::I32Const(abi::servlet_credentials::DENIED_FLAG),
                W::I32And,
                W::BrIf(0),
            ]);
        }
        if self.errors.is_some() || self.require_security.is_some() {
            code.extend([W::LocalGet(0), W::I32Const(0), W::I32LtS, W::BrIf(0)]);
        }
        exceptions::open_catch(code);
        code.extend(dispatch);
        code.push(W::Br(2));
        exceptions::close_catch(code);
        code.extend([W::LocalSet(FAILURE), W::End]);
        if let Some(plan) = &self.asynchronous {
            code.extend([
                W::LocalGet(FAILURE),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            code.extend(asynchronous::request_action(
                self.request,
                request,
                abi::ASYNC_FAILURE,
                W::LocalGet(FAILURE),
                plan.state,
            ));
            code.extend([
                W::I32WrapI64,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
                W::End,
            ]);
        }
        if let Some((error, _)) = self.errors {
            code.extend([
                W::LocalGet(1),
                W::LocalGet(request),
                W::LocalGet(RESPONSE),
                W::LocalGet(FAILURE),
                W::Call(error),
                W::LocalSet(FAILURE),
            ]);
        }
        code.extend([W::LocalGet(FAILURE), W::RefIsNull, W::If(BlockType::Empty)]);
        if (self.request_callbacks.is_some() || self.request_attribute_report.is_some())
            && let Some(plan) = &self.asynchronous
        {
            code.extend(asynchronous::request_state_call(
                self.request, request, abi::ASYNC_HAS_CONTEXT, plan.state,
            ));
            code.extend([W::I32WrapI64, W::If(BlockType::Empty)]);
            if let Some(report) = &self.request_attribute_report {
                report.read(request, code);
                code.extend([W::LocalTee(FAILURE), report.test_throwable(), W::If(BlockType::Empty)]);
                code.extend(asynchronous::request_attribute_failure(self.request, request, FAILURE, plan.state));
                // Explicit completion keeps onError closed while the stored
                // throwable is still eligible for the default response report.
                code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
                report.response.emit([W::LocalGet(RESPONSE)], code);
                code.extend([W::End, W::End]);
            }
            code.extend([W::Return, W::End]);
        }
        if let Some(callbacks) = &self.request_callbacks {
            code.extend([W::LocalGet(request), W::I32Const(1), W::Call(callbacks.destroy)]);
        }
        if let Some(report) = &self.request_attribute_report {
            report.read(request, code);
            code.extend([report.test_throwable(), W::If(BlockType::Empty)]);
            report.response.emit([W::LocalGet(RESPONSE)], code);
            code.push(W::End);
        }
        code.extend([W::Return, W::End]);
        if let Some(callbacks) = &self.request_callbacks {
            // Destruction still runs after a failure. Preserve the exception that
            // escaped request processing even if a listener also throws.
            callbacks.record(request, FAILURE, code);
            preserve_failure(
                [W::LocalGet(request), W::I32Const(1), W::Call(callbacks.destroy)],
                code,
            );
        }
        code.extend([W::LocalGet(FAILURE), W::Throw(TAG)]);
    }
}

fn preserve_failure(body: impl IntoIterator<Item = W<'static>>, code: &mut Vec<W<'static>>) {
    run_and_catch(body, [W::Drop], code);
}

pub(super) fn remember_failure(
    body: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    remember_failure_at(body, FIRST_FAILURE, CAUGHT_FAILURE, code);
}

// Injection cleanup helpers use different local slots from the deployment.
fn remember_failure_at(
    body: impl IntoIterator<Item = W<'static>>,
    first: u32,
    caught: u32,
    code: &mut Vec<W<'static>>,
) {
    run_and_catch(
        body,
        std::iter::once(W::LocalSet(caught)).chain(save_first_failure_at(first, caught)),
        code,
    );
}

pub(super) fn save_first_failure() -> [W<'static>; 6] {
    save_first_failure_at(FIRST_FAILURE, CAUGHT_FAILURE)
}

fn save_first_failure_at(first: u32, caught: u32) -> [W<'static>; 6] {
    [
        W::LocalGet(first),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(caught),
        W::LocalSet(first),
        W::End,
    ]
}

pub(super) fn run_and_catch(
    body: impl IntoIterator<Item = W<'static>>,
    handler: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend(body);
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend(handler);
    code.push(W::End);
}

pub(super) fn throw_failure(code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(FIRST_FAILURE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FIRST_FAILURE),
        W::Throw(TAG),
        W::End,
    ]);
}

fn jsp_configuration<R: Read + Seek>(
    context: &BinaryContext,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let jsp = &context.jsp;
    if jsp.taglibs.is_empty() && jsp.groups.is_empty() {
        return Ok(vec![W::RefNull(NULL_REF)]);
    }
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let array = |len: usize| W::ArrayNewFixed {
        array_type_index: objects,
        array_size: len as u32,
    };
    let mut code = Vec::new();
    for (uri, location) in &jsp.taglibs {
        code.extend([
            W::Call(text(uri, linker)),
            W::Call(text(location, linker)),
            W::StructNew(linker.builtin_instance(Builtin::Servlet(Class::TaglibImpl))),
        ]);
    }
    code.push(array(jsp.taglibs.len()));
    for group in &jsp.groups {
        for values in [&group.patterns, &group.preludes, &group.codas] {
            code.extend(values.iter().map(|value| W::Call(text(value, linker))));
            code.push(array(values.len()));
        }
        for property in &group.properties {
            code.push(
                property
                    .as_ref()
                    .map_or(W::RefNull(NULL_REF), |value| W::Call(text(value, linker))),
            );
        }
        code.push(W::StructNew(
            linker.builtin_instance(Builtin::Servlet(Class::JspGroupImpl)),
        ));
    }
    code.push(array(jsp.groups.len()));
    code.push(W::StructNew(
        linker.builtin_instance(Builtin::Servlet(Class::JspConfigImpl)),
    ));
    Ok(code)
}

impl Context {
    fn new<R: Read + Seek>(
        context: BinaryContext,
        registrations: registration::Plan,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let class = linker.builtin_instance(Builtin::Servlet(Class::ContextImpl));
        let jsp = jsp_configuration(&context, linker)?;
        Ok(Self {
            websocket_name: text("jakarta.websocket.server.ServerContainer", linker),
            websocket_container: linker.builtin_instance(Builtin::WebSocketServer(
                crate::wasm::bytecode::websocket_server::Class::Container,
            )),
            jsp,
            class,
            global: linker.global(Value::Ref(class)),
            strings: linker.classes.load("[Ljava/lang/String;")?,
            name: context.name.as_deref().map(|name| text(name, linker)),
            params: parameters(context.params, linker),
            version: context.effective_version,
            temp_name: text(abi::SERVLET_TEMP_ATTRIBUTE, linker),
            temp_path: text(abi::SERVLET_TEMP_MOUNT, linker),
            file: linker.builtin_instance(Builtin::File),
            attribute: linker.builtin_instance(Builtin::Servlet(Class::AttributeEntry)),
            ordered_libraries: context
                .ordered_libraries
                .map(|libraries| OrderedLibraries::new(libraries, linker))
                .transpose()?,
            session_timeout: context.session_timeout,
            session_tracking_modes: context.session_tracking_modes,
            session_cookie: linker
                .builtin_instance(Builtin::Servlet(Class::SessionCookieConfigImpl)),
            session_cookie_name: context
                .session_cookie_name
                .as_deref()
                .map(|name| text(name, linker)),
            session_cookie_attributes: parameters(context.session_cookie_attributes, linker),
            registrations,
        })
    }

    fn start(&self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::GlobalGet(self.global),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        code.push(self.name.map_or(W::RefNull(NULL_REF), W::Call));
        emit_text_array(&self.params, self.strings, code);
        code.extend([
            W::I32Const(i32::from(self.version.0)),
            W::I32Const(i32::from(self.version.1)),
        ]);
        // Seed the context before initializers run. File stores its normalized
        // path and a lazily initialized Path reference.
        code.extend([
            W::Call(self.temp_name),
            W::Call(self.temp_path),
            W::RefNull(NULL_REF),
            W::StructNew(self.file),
        ]);
        code.push(W::Call(self.websocket_name));
        crate::wasm::bytecode::websocket::container_defaults(code);
        code.extend([W::RefNull(NULL_REF), W::StructNew(self.websocket_container)]);
        if let Some(libraries) = &self.ordered_libraries {
            libraries.emit(self.attribute, code);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        code.extend([W::StructNew(self.attribute), W::StructNew(self.attribute)]);
        code.push(W::I32Const(self.session_timeout));
        self.registrations.emit(code);
        code.push(
            self.session_cookie_name
                .map_or(W::RefNull(NULL_REF), W::Call),
        );
        emit_text_array(&self.session_cookie_attributes, self.strings, code);
        code.extend([W::RefNull(NULL_REF), W::StructNew(self.session_cookie)]);
        code.push(W::I32Const(self.session_tracking_modes));
        code.extend_from_slice(&self.jsp);
        code.extend([W::StructNew(self.class), W::GlobalSet(self.global), W::End]);
    }
}

impl OrderedLibraries {
    fn new<R: Read + Seek>(libraries: Vec<String>, linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            name: text("jakarta.servlet.context.orderedLibs", linker),
            entries: libraries.iter().map(|name| text(name, linker)).collect(),
            objects: linker.classes.load("[Ljava/lang/Object;")?,
            list: linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList)),
        })
    }

    fn emit(&self, attribute: u32, code: &mut Vec<W<'static>>) {
        code.extend([W::Call(self.name), W::I32Const(0)]);
        emit_text_array(&self.entries, self.objects, code);
        code.extend([
            W::I32Const(self.entries.len() as i32),
            W::StructNew(self.list),
            W::RefNull(NULL_REF),
            W::StructNew(attribute),
        ]);
    }
}

impl Filters {
    fn advance(&self, context: &Context, service: u32, code: &mut Vec<W<'static>>) {
        const SLOT: u32 = 3;
        code.extend(emit::get(self.chain, 0, 0));
        code.extend(emit::get(self.chain, 1, 0));
        code.extend([
            W::Call(self.filter_at),
            W::LocalTee(SLOT),
            W::I32Const(abi::SERVLET_FILTER_INACTIVE),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(self.inactive));
        code.extend([
            W::End,
            W::LocalGet(SLOT),
            W::I32Const(abi::SERVLET_FILTER_END),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(emit::get(self.chain, 2, 0));
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(service),
            W::Return,
            W::End,
        ]);

        code.extend([W::LocalGet(0), emit::cast(self.chain)]);
        code.extend(emit::get(self.chain, 1, 0));
        code.extend([W::I32Const(1), W::I32Add, emit::set(self.chain, 1)]);
        for (index, filter) in self.components.entries.iter().enumerate() {
            code.extend([
                W::LocalGet(SLOT),
                W::I32Const(index as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::GlobalGet(filter.instance.global),
                W::LocalGet(1),
                W::LocalGet(2),
                W::LocalGet(0),
                W::Call(self.do_filter),
                W::Return,
                W::End,
            ]);
        }
        // Slots following the static registrations are assigned at startup.
        self.components.registration_at(context, SLOT, code);
        code.extend([
            W::StructGet {
                struct_type_index: self.components.registration,
                field_index: registration::ACTIVE,
            },
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(0),
            W::Call(self.do_filter),
        ]);
    }
}

impl Components {
    fn new<R: Read + Seek>(
        registrations: Vec<BinaryRegistration>,
        api: Class,
        config: Class,
        init: &str,
        callbacks: Option<&LifecycleMethods>,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let interface = linker.classes.load_builtin(Builtin::Servlet(api));
        let mut entries = Vec::new();
        for (slot, registration) in registrations.into_iter().enumerate() {
            let instance = GuestInstance::new(&registration.class, callbacks, linker)?;
            ensure!(
                linker.classes.is_assignable(instance.class, interface),
                "{} does not implement {}",
                registration.class,
                api.name().replace('/', ".")
            );
            entries.push(Instance {
                availability: (api == Class::Servlet)
                    .then(|| availability::Plan::new(&registration.name, linker))
                    .transpose()?,
                instance,
                name: text(&registration.name, linker),
                slot,
            });
        }
        Ok(Self {
            entries,
            dynamic: None,
            registration: linker.builtin_instance(Builtin::Servlet(if api == Class::Filter {
                Class::FilterRegistrationImpl
            } else {
                Class::ServletRegistrationImpl
            })),
            pairs: linker.classes.load("[Ljava/lang/Object;")?,
            config: linker.builtin_instance(Builtin::Servlet(config)),
            init: emit::virtual_method(OBJECT, api, "init", init, linker)?,
            destroy: emit::virtual_method(OBJECT, api, "destroy", "()V", linker)?,
            filter: api == Class::Filter,
        })
    }

    fn activate_eager(&self, order: &StartupOrder, context: &Context, code: &mut Vec<W<'static>>) {
        const ORDER: u32 = 4;
        const COUNT: u32 = 5;
        const INDEX: u32 = 6;
        const SLOT: u32 = 7;
        // Materialize priorities after all startup listeners have registered
        // their servlets so one stable sort covers both groups.
        self.catalog(context, code);
        code.extend([
            W::ArrayLen,
            W::I32Const(1),
            W::I32ShrU,
            W::LocalTee(COUNT),
            W::ArrayNewDefault(order.array),
            W::LocalSet(ORDER),
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(INDEX),
            W::LocalGet(COUNT),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(ORDER),
            emit::cast(order.array),
            W::LocalGet(INDEX),
        ]);
        self.registration_at(context, INDEX, code);
        code.extend([
            W::StructGet {
                struct_type_index: self.registration,
                field_index: registration::LOAD_ON_STARTUP,
            },
            W::ArraySet(order.array),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(INDEX),
            W::Br(0),
            W::End,
            W::End,
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::LocalGet(ORDER),
            emit::cast(order.array),
            W::Call(order.sort),
            W::LocalSet(COUNT),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(INDEX),
            W::LocalGet(COUNT),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(ORDER),
            emit::cast(order.array),
            W::LocalGet(INDEX),
            W::ArrayGet(order.array),
            W::LocalSet(SLOT),
        ]);
        for entry in &self.entries {
            code.extend([
                W::LocalGet(SLOT),
                W::I32Const(entry.slot as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            code.push(W::Block(BlockType::Empty));
            exceptions::open_catch(code);
            self.activate(entry, context, 0, code);
            code.push(W::Br(2));
            exceptions::close_catch(code);
            entry
                .availability
                .as_ref()
                .expect("servlet registration")
                .record(9, 0, 8, code);
            code.extend([W::End, W::End]);
        }
        if self.dynamic.is_some() {
            code.extend([
                W::LocalGet(SLOT),
                W::I32Const(self.entries.len() as i32),
                W::I32GeU,
                W::If(BlockType::Empty),
            ]);
            self.activate_eager_slot(context, SLOT, code);
            code.push(W::End);
        }
        code.extend([
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(INDEX),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }

    fn activate(
        &self,
        entry: &Instance,
        context: &Context,
        local: u32,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::GlobalGet(entry.instance.global),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        entry.instance.create(local, code);
        code.push(W::Call(entry.name));
        context.registrations.parameters(
            context.class,
            context.global,
            self.filter,
            entry.slot,
            code,
        );
        code.extend([
            W::GlobalGet(context.global),
            W::StructNew(self.config),
            W::Call(self.init),
            W::LocalGet(local),
            W::GlobalSet(entry.instance.global),
            W::End,
        ]);
    }

    fn destroy(&self, code: &mut Vec<W<'static>>) {
        const INSTANCE: u32 = 0;
        for entry in self.entries.iter().rev() {
            code.extend([
                W::GlobalGet(entry.instance.global),
                W::LocalTee(INSTANCE),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::RefNull(NULL_REF),
                W::GlobalSet(entry.instance.global),
            ]);
            remember_failure([W::LocalGet(INSTANCE), W::Call(self.destroy)], code);
            entry.instance.before_release(INSTANCE, code);
            code.push(W::End);
        }
    }
}

impl GuestInstance {
    pub fn new<R: Read + Seek>(
        name: &str,
        callbacks: Option<&LifecycleMethods>,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let name = name.replace('.', "/");
        let class = linker.allocate(OBJECT, &name)?;
        let constructor = MethodRef {
            class: name,
            name: CONSTRUCTOR.into(),
            descriptor: "()V".into(),
        };
        let constructor = linker
            .construct(OBJECT, &constructor, class, class)?
            .ok_or_else(|| anyhow::anyhow!("{} is not a web component", constructor.class))?;
        Ok(Self {
            class,
            global: linker.global(Value::Ref(class)),
            initializer: linker.initialize(class),
            constructor,
            lifecycle: if let Some(methods) = callbacks {
                lifecycle::Callbacks::link(class, &[], Some(methods), linker)?
            } else {
                Default::default()
            },
        })
    }

    pub fn create(&self, local: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::Call(self.initializer),
            W::StructNewDefault(self.class),
            W::LocalTee(local),
            W::Call(self.constructor),
        ]);
        code.extend(self.lifecycle.post_construct(local));
        code.push(W::LocalGet(local));
    }

    pub fn before_release(&self, local: u32, code: &mut Vec<W<'static>>) {
        if self.lifecycle.has_pre_destroy() {
            remember_failure(self.lifecycle.pre_destroy(local), code);
        }
    }
}

fn parameters<R: Read + Seek>(params: Vec<(String, String)>, linker: &mut Linker<R>) -> Vec<u32> {
    params
        .iter()
        .flat_map(|(key, value)| [text(key, linker), text(value, linker)])
        .collect()
}

fn emit_text_array(entries: &[u32], array: u32, code: &mut Vec<W<'static>>) {
    code.extend(entries.iter().copied().map(W::Call));
    code.push(W::ArrayNewFixed {
        array_type_index: array,
        array_size: entries.len() as u32,
    });
}

fn text<R: Read + Seek>(value: &str, linker: &mut Linker<R>) -> u32 {
    linker
        .string_literal(&value.encode_utf16().collect::<Vec<_>>())
        .1
}
