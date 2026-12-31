//! The WASI HTTP 0.2 ingress adapter for Java HTTP status handlers.

mod binary;
mod fields;
pub(super) mod filesystem;
mod servlet;

use super::memory;
use std::borrow::Cow;
use std::sync::OnceLock;

pub use binary::{BINARY_SERVLET_RUNTIME, binary_servlet_component, binary_servlet_component_core};
pub(super) use servlet::{
    BinaryContext, BinaryDeployment, BinaryInitializer, WebSocketArchive, BinaryRegistration, Environment, LifecycleMethods,
    binary_registrations,
};

use wasm_compose::graph::{Component, CompositionGraph, InstanceId};
use wasm_encoder::{
    BlockType, CodeSection, ComponentSection, ConstExpr, CustomSection, EntityType, ExportKind,
    ExportSection, Function, FunctionSection, GlobalSection, GlobalType, ImportSection,
    Instruction as W, MemArg, MemorySection, MemoryType, Module, TypeSection, ValType,
};
use wasmparser::ComponentExternalKind;
use wit_parser::{
    Resolve,
    abi::{AbiVariant, WasmType},
};

use super::{CompileError, Result};

const HTTP_TYPES: &str = "wasi:http/types@0.2.0";
const HANDLER: &str = "wasi:http/incoming-handler@0.2.0#handle";
const STATUS: &str = "java-status";
const REQUEST_SIZE: &str = "java-request-size";
const REQUEST_BYTE: &str = "java-request-byte";
const REQUEST_SCHEME: &str = "java-request-scheme";
const REQUEST_HEADER: &str = "java-request-header";
const REQUEST_HEADER_BYTE: &str = "java-request-header-byte";
const SERVLET_START: &str = "java-servlet-start";
const SERVLET_STOP: &str = "java-servlet-stop";
const SERVLET_EXPIRE: &str = "java-servlet-expire";
const LIFECYCLE: [(&str, &str); 3] = [
    (SERVLET_START, "unjw-servlet-start"),
    (SERVLET_STOP, "unjw-servlet-stop"),
    (SERVLET_EXPIRE, "unjw-servlet-expire"),
];
const STREAMS: &str = "wasi:io/streams@0.2.0";
const STREAM_ERROR: &str = "wasi:io/error@0.2.0";
const POLL: &str = "wasi:io/poll@0.2.0";
const ARENA: u32 = 0;
const SERVLET_DEPLOYMENT: &str = "unjw.servlet-deployment";
const HOST_SERVLET_TRANSPORT: &[u8] = b"host-transport-v1";
// The marker is followed by the normalized Java entry class name.
const HOST_SERVLET_RUNTIME_V2: &[u8] = b"host-runtime-v2\0";
const HOST_SERVLET_RUNTIME: &[u8] = b"host-runtime-v3\0";

/// Identifies a Servlet deployment, including its unlinked form.
pub fn is_servlet_component(bytes: &[u8]) -> bool {
    servlet_deployment(bytes).is_some()
}

fn servlet_deployment(bytes: &[u8]) -> Option<&[u8]> {
    use wasmparser::{Parser, Payload};
    if !Parser::is_component(bytes) {
        return None;
    }
    let mut depth = 0;
    for payload in Parser::new(0)
        .parse_all(bytes)
        .map_while(std::result::Result::ok)
    {
        match payload {
            Payload::ModuleSection { .. } | Payload::ComponentSection { .. } => depth += 1,
            Payload::End(_) if depth > 0 => depth -= 1,
            Payload::CustomSection(section)
                if depth == 0 && section.name() == SERVLET_DEPLOYMENT =>
            {
                return Some(section.data());
            }
            _ => {}
        }
    }
    None
}

/// Connects a deployment to the HTTP handler and transport supplied by the
/// `unjw` runtime. Previously linked deployments can run as-is.
pub fn link_servlet_runtime(bytes: &[u8]) -> Result<Cow<'_, [u8]>> {
    match servlet_deployment(bytes) {
        None | Some([]) => return Ok(Cow::Borrowed(bytes)),
        Some(HOST_SERVLET_TRANSPORT) => {}
        Some(deployment) => {
            let entry = deployment
                .strip_prefix(HOST_SERVLET_RUNTIME)
                .or_else(|| deployment.strip_prefix(HOST_SERVLET_RUNTIME_V2))
                .ok_or_else(|| http_error("unsupported Servlet deployment format"))?;
            let entry = std::str::from_utf8(entry)
                .map_err(|_| http_error("invalid Servlet deployment entry point"))?;
            if super::component::normalized(entry)? != entry {
                return Err(http_error("invalid Servlet deployment entry point"));
            }
            return compose_servlet(bytes, entry, true).map(Cow::Owned);
        }
    }
    let mut validator = super::component_validator();
    let app = Component::from_bytes(&mut validator, "java-servlet-deployment", bytes)
        .map_err(http_error)?;
    let mut graph = CompositionGraph::new();
    let app = graph.add_component(app).map_err(http_error)?;
    let app = graph.instantiate(app).map_err(http_error)?;
    let transport = ServletTransport::add(&mut graph, &mut validator)?;
    transport.connect(&mut graph, app, app)?;
    let mut linked = super::component::encode_graph(&graph, app).map_err(http_error)?;
    mark_servlet_deployment(&mut linked, &[]);
    Ok(Cow::Owned(linked))
}

/// Adapts a Java component's `s32 -> s32` status function to WASI HTTP 0.2.
///
/// The input is the request method discriminator. The output is the final
/// HTTP status code. This adapter sends an empty response body.
pub fn http_component(app: &[u8], export: &str) -> Result<Vec<u8>> {
    compose_http(app, [(STATUS, export)], Handler::Status)
}

fn compose_servlet(app: &[u8], entry: &str, host_runtime: bool) -> Result<Vec<u8>> {
    let functions = [
        (STATUS, "handle"),
        (REQUEST_SIZE, "requestsize"),
        (REQUEST_BYTE, "requestbyte"),
        (REQUEST_SCHEME, "requestscheme"),
        (REQUEST_HEADER, "requestheader"),
        (REQUEST_HEADER_BYTE, "requestheaderbyte"),
        (SERVLET_START, "start"),
        (SERVLET_STOP, "stop"),
        (SERVLET_EXPIRE, "expiresessions"),
    ]
    .map(|(import, method)| (import, format!("{entry}-{method}")));
    compose_http(
        app,
        functions
            .iter()
            .map(|(import, export)| (*import, export.as_str())),
        Handler::Servlet { host_runtime },
    )
}

#[derive(Clone, Copy)]
enum Handler {
    Status,
    Servlet { host_runtime: bool },
}

fn compose_http<'a>(
    app: &[u8],
    functions: impl IntoIterator<Item = (&'a str, &'a str)>,
    handler: Handler,
) -> Result<Vec<u8>> {
    let with_servlet = matches!(handler, Handler::Servlet { .. });
    let mut validator = super::component_validator();
    let app = Component::from_bytes(&mut validator, "java-application", app).map_err(http_error)?;
    let adapter = if with_servlet {
        static SERVLET_HANDLER: OnceLock<Result<Vec<u8>>> = OnceLock::new();
        Cow::Borrowed(
            SERVLET_HANDLER
                .get_or_init(|| adapter(true))
                .as_ref()
                .map_err(Clone::clone)?
                .as_slice(),
        )
    } else {
        Cow::Owned(adapter(false)?)
    };
    let adapter =
        Component::from_bytes(&mut validator, "wasi-http-adapter", adapter).map_err(http_error)?;
    let mut pairs = Vec::new();
    for (name, export) in functions {
        let (function, kind, _) = app.export_by_name(export).ok_or_else(|| {
            CompileError::Input(format!("the Java component has no export named {export}"))
        })?;
        if kind != ComponentExternalKind::Func {
            return Err(CompileError::Input(format!(
                "{export} is not a component function"
            )));
        }
        let (import, _) = adapter.import_by_name(name).ok_or_else(|| {
            CompileError::Input(format!("the HTTP adapter is missing its {name} import"))
        })?;
        pairs.push((function, import));
    }
    let mut graph = CompositionGraph::new();
    let java = graph.add_component(app).map_err(http_error)?;
    let bridge = graph.add_component(adapter).map_err(http_error)?;
    let java = graph.instantiate(java).map_err(http_error)?;
    let bridge = graph.instantiate(bridge).map_err(http_error)?;
    if let Handler::Servlet { host_runtime } = handler {
        if !host_runtime {
            let runtime = Component::from_bytes(
                &mut validator,
                "unjw-servlet-runtime",
                servlet::runtime::component()?,
            )
            .map_err(http_error)?;
            let runtime = graph.add_component(runtime).map_err(http_error)?;
            let runtime = graph.instantiate(runtime).map_err(http_error)?;
            connect_exports(&mut graph, runtime, java, servlet::runtime::EXPORTS)?;
        }
        let transport = ServletTransport::add(&mut graph, &mut validator)?;
        transport.connect(&mut graph, java, bridge)?;
    }
    for (function, import) in pairs {
        graph
            .connect(java, Some(function), bridge, import)
            .map_err(http_error)?;
    }
    let mut bytes = super::component::encode_graph(&graph, bridge).map_err(http_error)?;
    if with_servlet {
        mark_servlet_deployment(&mut bytes, &[]);
    }
    Ok(bytes)
}

struct ServletTransport {
    request: InstanceId,
    response: InstanceId,
}

impl ServletTransport {
    fn add(
        graph: &mut CompositionGraph<'_>,
        validator: &mut wasmparser::Validator,
    ) -> Result<Self> {
        static REQUEST: OnceLock<Result<Vec<u8>>> = OnceLock::new();
        static RESPONSE: OnceLock<Result<Vec<u8>>> = OnceLock::new();
        let request = REQUEST.get_or_init(servlet::request::component);
        let request = request.as_ref().map_err(Clone::clone)?.as_slice();
        let request = Component::from_bytes(validator, "unjw-servlet-request", request)
            .map_err(http_error)?;
        let response = RESPONSE.get_or_init(servlet::response::component);
        let response = response.as_ref().map_err(Clone::clone)?.as_slice();
        let response = Component::from_bytes(validator, "unjw-servlet-response", response)
            .map_err(http_error)?;
        let request = graph.add_component(request).map_err(http_error)?;
        let response = graph.add_component(response).map_err(http_error)?;
        let request = graph.instantiate(request).map_err(http_error)?;
        let response = graph.instantiate(response).map_err(http_error)?;
        connect_exports(graph, request, response, [servlet::request::SUBSCRIBE])?;
        Ok(Self { request, response })
    }

    fn connect(
        &self,
        graph: &mut CompositionGraph<'_>,
        app: InstanceId,
        bridge: InstanceId,
    ) -> Result<()> {
        use servlet::{request, response};
        connect_exports(graph, self.request, app, request::JAVA_EXPORTS)?;
        connect_exports(graph, self.response, app, response::JAVA_EXPORTS)?;
        // Legacy deployments combine the bridge and app's request cleanup import.
        let bridge_request = request::BRIDGE_EXPORTS
            .into_iter()
            .filter(|name| app != bridge || !request::JAVA_EXPORTS.contains(name));
        connect_exports(graph, self.request, bridge, bridge_request)?;
        connect_exports(graph, self.response, bridge, response::BRIDGE_EXPORTS)
    }
}

fn connect_exports<'a>(
    graph: &mut CompositionGraph<'_>,
    source: InstanceId,
    target: InstanceId,
    names: impl IntoIterator<Item = &'a str>,
) -> Result<()> {
    for name in names {
        let (_, source_api) = graph.get_component_of_instance(source).unwrap();
        let (_, target_api) = graph.get_component_of_instance(target).unwrap();
        let (export, _, _) = source_api
            .export_by_name(name)
            .ok_or_else(|| http_error(format!("missing Servlet runtime export {name}")))?;
        let (import, _) = target_api
            .import_by_name(name)
            .ok_or_else(|| http_error(format!("missing Servlet runtime import {name}")))?;
        graph
            .connect(source, Some(export), target, import)
            .map_err(http_error)?;
    }
    Ok(())
}

fn mark_servlet_deployment(bytes: &mut Vec<u8>, deployment: &[u8]) {
    CustomSection {
        name: SERVLET_DEPLOYMENT.into(),
        data: deployment.into(),
    }
    .append_to_component(bytes);
}

fn adapter(with_servlet: bool) -> Result<Vec<u8>> {
    let mut resolve = Resolve::default();
    resolve
        .push_str("wasi-io.wit", include_str!("http/io.wit"))
        .map_err(http_error)?;
    let package = resolve
        .push_str("wasi-http.wit", include_str!("http/types.wit"))
        .map_err(http_error)?;
    let bridge = resolve
        .push_str("bridge.wit", include_str!("http/bridge.wit"))
        .map_err(http_error)?;
    let world = resolve
        .select_world(
            &[bridge],
            Some(if with_servlet {
                "servlet-handler"
            } else {
                "status-handler"
            }),
        )
        .map_err(http_error)?;
    let metadata = wit_component::metadata::encode(
        &resolve,
        world,
        wit_component::StringEncoding::UTF8,
        None,
        false,
    )
    .map_err(http_error)?;
    let types_interface = resolve.packages[package].interfaces["types"];

    let mut imports = ImportSection::new();
    let mut types = TypeSection::new();
    let mut add = |module, name, params: Vec<WasmType>, results: Vec<WasmType>| -> Result<u32> {
        let index = types.len();
        let to_wasm = |ty| match ty {
            WasmType::I32 | WasmType::Pointer | WasmType::Length => Ok(ValType::I32),
            WasmType::I64 | WasmType::PointerOrI64 => Ok(ValType::I64),
            WasmType::F32 => Ok(ValType::F32),
            WasmType::F64 => Ok(ValType::F64),
        };
        types.ty().function(
            params
                .into_iter()
                .map(to_wasm)
                .collect::<Result<Vec<_>>>()?,
            results
                .into_iter()
                .map(to_wasm)
                .collect::<Result<Vec<_>>>()?,
        );
        imports.import(module, name, EntityType::Function(index));
        Ok(index)
    };

    let java_status = add("$root", STATUS, vec![WasmType::I32], vec![WasmType::I32])?;
    let drop_request = add(
        HTTP_TYPES,
        "[resource-drop]incoming-request",
        vec![WasmType::I32],
        vec![],
    )?;
    let mut wit_import = |name| {
        let function = &resolve.interfaces[types_interface].functions[name];
        let sig = resolve.wasm_signature(world, AbiVariant::GuestImport, function);
        let index = add(HTTP_TYPES, name, sig.params.clone(), sig.results.clone())?;
        Ok::<_, CompileError>((index, sig))
    };
    let (method, method_sig) = wit_import("[method]incoming-request.method")?;
    if !method_sig.retptr {
        return Err(CompileError::Input(
            "unexpected WASI HTTP 0.2 canonical ABI signature".into(),
        ));
    }
    let status_response = if with_servlet {
        None
    } else {
        let (fields, _) = wit_import("[constructor]fields")?;
        let (response, _) = wit_import("[constructor]outgoing-response")?;
        let (set_status, _) = wit_import("[method]outgoing-response.set-status-code")?;
        let (send, send_sig) = wit_import("[static]response-outparam.set")?;
        if send_sig.indirect_params
            || !send_sig.results.is_empty()
            || !send_sig.params.starts_with(&[WasmType::I32; 3])
        {
            return Err(http_error("unexpected response-outparam.set signature"));
        }
        Some((fields, response, set_status, send, send_sig))
    };

    let servlet = if with_servlet {
        let (path, _) = wit_import("[method]incoming-request.path-with-query")?;
        let (authority, _) = wit_import("[method]incoming-request.authority")?;
        let (scheme, _) = wit_import("[method]incoming-request.scheme")?;
        let (incoming_headers, _) = wit_import("[method]incoming-request.headers")?;
        let (entries, _) = wit_import("[method]fields.entries")?;
        let request = RequestImports {
            path,
            authority,
            scheme,
            size: add("$root", REQUEST_SIZE, vec![WasmType::I32; 2], vec![])?,
            byte: add("$root", REQUEST_BYTE, vec![WasmType::I32; 3], vec![])?,
            scheme_kind: add("$root", REQUEST_SCHEME, vec![WasmType::I32], vec![])?,
        };
        let headers = HeaderImports {
            incoming_headers,
            entries,
            drop_fields: add(
                HTTP_TYPES,
                "[resource-drop]fields",
                vec![WasmType::I32],
                vec![],
            )?,
            begin: add("$root", REQUEST_HEADER, vec![WasmType::I32; 2], vec![])?,
            byte: add("$root", REQUEST_HEADER_BYTE, vec![WasmType::I32; 3], vec![])?,
        };
        let [arm_request, cleanup_request] = servlet::request::BRIDGE_EXPORTS;
        let arm_request = add(
            "$root",
            arm_request,
            vec![WasmType::I32],
            vec![WasmType::I32],
        )?;
        let cleanup_request = add("$root", cleanup_request, vec![], vec![])?;
        let [arm_response, complete_response] = servlet::response::BRIDGE_EXPORTS;
        let arm_response = add("$root", arm_response, vec![WasmType::I32], vec![])?;
        let complete_response = add("$root", complete_response, vec![WasmType::I32], vec![])?;
        Some((
            request,
            headers,
            arm_request,
            cleanup_request,
            arm_response,
            complete_response,
        ))
    } else {
        None
    };
    let lifecycle = if with_servlet {
        LIFECYCLE
            .into_iter()
            .map(|(import, export)| {
                add("$root", import, vec![], vec![]).map(|function| (function, export))
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        Vec::new()
    };

    let handle_index = types.len();
    types.ty().function([ValType::I32; 2], []);
    let realloc_index = types.len();
    types.ty().function([ValType::I32; 4], [ValType::I32]);
    let mut functions = FunctionSection::new();
    functions.function(handle_index);
    functions.function(realloc_index);
    let mut exports = ExportSection::new();
    exports.export(HANDLER, ExportKind::Func, handle_index);
    exports.export("cabi_realloc", ExportKind::Func, realloc_index);
    exports.export("memory", ExportKind::Memory, 0);
    if !lifecycle.is_empty() {
        let lifecycle_type = types.len();
        types.ty().function([], []);
        for (index, &(_, name)) in lifecycle.iter().enumerate() {
            functions.function(lifecycle_type);
            exports.export(name, ExportKind::Func, lifecycle_type + index as u32);
        }
    }
    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 1,
        maximum: None,
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut globals = GlobalSection::new();
    globals.global(
        GlobalType {
            val_type: ValType::I32,
            mutable: true,
            shared: false,
        },
        &ConstExpr::i32_const(memory::START),
    );

    let mut handle = Function::new_with_locals_types([ValType::I32; 12]);
    let request = 0;
    let out = 1;
    let status = 2;
    let outgoing = 3;
    let method_id = 4;
    if let Some((imports, headers, _, _, _, _)) = &servlet {
        for (part, getter) in [(0, imports.path), (1, imports.authority)] {
            memory::reset(&mut handle, ARENA);
            receive_optional_request_string(&mut handle, imports, getter, part);
        }
        memory::reset(&mut handle, ARENA);
        receive_scheme(&mut handle, imports);
        memory::reset(&mut handle, ARENA);
        memory::emit(
            &mut handle,
            &[W::LocalGet(request), W::Call(headers.incoming_headers)],
        );
        receive_fields(&mut handle, headers);
    }
    memory::reset(&mut handle, ARENA);
    for instruction in [
        W::LocalGet(request),
        W::I32Const(REQUEST_TEXT_RESULT),
        W::Call(method),
        W::I32Const(REQUEST_TEXT_RESULT),
        W::I32Load8U(MemArg {
            offset: 0,
            align: 0,
            target: wasm_encoder::MemArgTarget::Memory(0),
            ordering: None,
        }),
        W::LocalSet(method_id),
    ] {
        handle.instruction(&instruction);
    }
    if let Some((imports, _, _, _, _, _)) = &servlet {
        // The `other(string)` case has a string after the discriminant.
        memory::emit(
            &mut handle,
            &[
                W::LocalGet(method_id),
                W::I32Const(9),
                W::I32Eq,
                W::If(BlockType::Empty),
            ],
        );
        receive_request_string(&mut handle, imports, 3, 4);
        handle.instruction(&W::End);
    }
    if let Some((_, _, arm_request, cleanup_request, arm_response, complete_response)) = &servlet {
        memory::emit(
            &mut handle,
            &[
                W::LocalGet(out),
                W::Call(*arm_response),
                W::LocalGet(request),
                W::Call(*arm_request),
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(400),
                W::Else,
                W::LocalGet(method_id),
                W::Call(java_status),
                W::End,
                W::Call(*complete_response),
                W::Call(*cleanup_request),
            ],
        );
    } else if let Some((fields, response, set_status, send, send_sig)) = status_response {
        memory::emit(
            &mut handle,
            &[
                W::LocalGet(request),
                W::Call(drop_request),
                W::LocalGet(method_id),
                W::Call(java_status),
                W::LocalTee(status),
                W::I32Const(200),
                W::I32LtU,
                W::LocalGet(status),
                W::I32Const(599),
                W::I32GtU,
                W::I32Or,
                W::If(BlockType::Empty),
                W::I32Const(500),
                W::LocalSet(status),
                W::End,
                W::Call(fields),
                W::Call(response),
                W::LocalTee(outgoing),
                W::LocalGet(status),
                W::Call(set_status),
                W::Drop,
                W::LocalGet(out),
                W::I32Const(0),
                W::LocalGet(outgoing),
            ],
        );
        for ty in &send_sig.params[3..] {
            handle.instruction(&match ty {
                WasmType::I64 | WasmType::PointerOrI64 => W::I64Const(0),
                WasmType::I32 | WasmType::Pointer | WasmType::Length => W::I32Const(0),
                _ => return Err(http_error("unexpected WASI HTTP error payload type")),
            });
        }
        handle.instruction(&W::Call(send));
    }
    handle.instruction(&W::End);

    let mut code = CodeSection::new();
    code.function(&handle).function(&memory::realloc(ARENA));
    for (target, _) in lifecycle {
        let mut pass = Function::new([]);
        memory::emit(&mut pass, &[W::Call(target), W::End]);
        code.function(&pass);
    }

    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&memories)
        .section(&globals)
        .section(&exports)
        .section(&code)
        .section(&CustomSection {
            name: "component-type".into(),
            data: metadata.into(),
        });
    wit_component::ComponentEncoder::default()
        .module(&module.finish())
        .and_then(|encoder| encoder.validate(true).encode())
        .map_err(http_error)
}

struct RequestImports {
    path: u32,
    authority: u32,
    scheme: u32,
    size: u32,
    byte: u32,
    scheme_kind: u32,
}

struct HeaderImports {
    incoming_headers: u32,
    entries: u32,
    drop_fields: u32,
    begin: u32,
    byte: u32,
}

const REQUEST_TEXT_RESULT: i32 = 32;

fn receive_optional_request_string(
    function: &mut Function,
    imports: &RequestImports,
    getter: u32,
    part: i32,
) {
    // Canonical representation of option<string>: tag, pointer and length.
    let result = REQUEST_TEXT_RESULT;
    memory::emit(
        function,
        &[
            W::LocalGet(0),
            W::I32Const(result),
            W::Call(getter),
            W::I32Const(result),
            W::I32Load8U(mem(0, 0)),
            W::If(BlockType::Empty),
        ],
    );
    receive_request_string(function, imports, part, 4);
    memory::emit(
        function,
        &[
            W::Else,
            W::I32Const(part),
            W::I32Const(-1),
            W::Call(imports.size),
            W::End,
        ],
    );
}

fn receive_scheme(function: &mut Function, imports: &RequestImports) {
    // The payload of option<scheme> starts with the scheme discriminant. Only
    // the `other` variant carries string data.
    let result = REQUEST_TEXT_RESULT;
    let kind = 11;
    memory::emit(
        function,
        &[
            W::LocalGet(0),
            W::I32Const(result),
            W::Call(imports.scheme),
            W::I32Const(result),
            W::I32Load8U(mem(0, 0)),
            W::If(BlockType::Empty),
            W::I32Const(result),
            W::I32Load8U(mem(4, 0)),
            W::LocalTee(kind),
            W::Call(imports.scheme_kind),
            W::LocalGet(kind),
            W::I32Const(2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ],
    );
    receive_request_string(function, imports, 2, 8);
    memory::emit(function, &[W::End, W::End]);
}

fn receive_request_string(
    function: &mut Function,
    imports: &RequestImports,
    part: i32,
    offset: u64,
) {
    let result = REQUEST_TEXT_RESULT;
    let pointer = 8;
    let length = 9;
    let index = 10;
    for instruction in [
        W::I32Const(result),
        W::I32Load(mem(offset, 2)),
        W::LocalSet(pointer),
        W::I32Const(part),
        W::I32Const(result),
        W::I32Load(mem(offset + 4, 2)),
        W::LocalTee(length),
        W::Call(imports.size),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::I32Const(part),
        W::LocalGet(index),
        W::LocalGet(pointer),
        W::LocalGet(index),
        W::I32Add,
        W::I32Load8U(mem(0, 0)),
        W::Call(imports.byte),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ] {
        function.instruction(&instruction);
    }
}

// Read the owned fields handle from the stack, copy its entries, and release it.
fn receive_fields(function: &mut Function, imports: &HeaderImports) {
    let [fields, entry, count, pointer, length, index] = [8, 9, 10, 11, 12, 13];
    let result = 32;
    memory::emit(
        function,
        &[
            W::LocalTee(fields),
            W::I32Const(result),
            W::Call(imports.entries),
            W::LocalGet(fields),
            W::Call(imports.drop_fields),
            W::I32Const(result),
            W::I32Load(mem(0, 2)),
            W::LocalSet(entry),
            W::I32Const(result),
            W::I32Load(mem(4, 2)),
            W::LocalSet(count),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(count),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(entry),
            W::I32Load(mem(4, 2)),
            W::LocalGet(entry),
            W::I32Load(mem(12, 2)),
            W::Call(imports.begin),
        ],
    );
    for part in 0..2 {
        let member = part as u64 * 8;
        memory::emit(
            function,
            &[
                W::LocalGet(entry),
                W::I32Load(mem(member, 2)),
                W::LocalSet(pointer),
                W::LocalGet(entry),
                W::I32Load(mem(member + 4, 2)),
                W::LocalSet(length),
                W::I32Const(0),
                W::LocalSet(index),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(index),
                W::LocalGet(length),
                W::I32GeU,
                W::BrIf(1),
                W::I32Const(part),
                W::LocalGet(index),
                W::LocalGet(pointer),
                W::LocalGet(index),
                W::I32Add,
                W::I32Load8U(mem(0, 0)),
                W::Call(imports.byte),
                W::LocalGet(index),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(index),
                W::Br(0),
                W::End,
                W::End,
            ],
        );
    }
    memory::emit(
        function,
        &[
            W::LocalGet(entry),
            W::I32Const(fields::ENTRY_SIZE),
            W::I32Add,
            W::LocalSet(entry),
            W::LocalGet(count),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(count),
            W::Br(0),
            W::End,
            W::End,
        ],
    );
}

fn mem(offset: u64, align: u32) -> MemArg {
    MemArg {
        offset,
        align,
        target: wasm_encoder::MemArgTarget::Memory(0),
        ordering: None,
    }
}

fn http_error(error: impl std::fmt::Display) -> CompileError {
    CompileError::Input(format!("WASI HTTP adapter: {error}"))
}
