//! Java WebSocket builder, listener defaults and opening completion.

pub(in crate::wasm::bytecode) mod frames;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, future, http_layout, websocket as status},
        bytecode::{
            collections, concat,
            concurrent::stages,
            crypto,
            exceptions::{self, Builtin, PAYLOAD},
            link::{Linker, NULL_REF},
        },
    },
};

use super::{
    Class,
    emit::{cast, deadline, get, instance, nonnull},
    upload,
};

const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
const CLIENT: u32 = 0;
const HEADERS: u32 = 1;
const PROTOCOLS: u32 = 2;
const TIMEOUT: u32 = 3;
pub(in crate::wasm::bytecode) const SOCKET: u32 = 0;
const SUBPROTOCOL: u32 = 1;
const CLOSED: u32 = 2;
// An optional HttpHeaders destination, scoped to one Jakarta handshake.
pub(in crate::wasm::bytecode) const RESPONSE_HEADERS: u32 = 4;
pub(super) const BUILDER_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD];
pub(super) const SOCKET_FIELDS: &[ValType] =
    &[EXTERN, PAYLOAD, ValType::I32, ValType::I64, PAYLOAD];
pub(super) const FUTURE_FIELDS: &[ValType] = &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD];
pub(in crate::wasm::bytecode) const TASK: u32 = 5;
const LISTENER: u32 = TASK + 1;
const REQUEST: u32 = TASK + 2;
const CAPTURE: u32 = TASK + 3;
const RESPONSE: u32 = exceptions::THROWABLE_FIELDS.len() as u32;
const STRING_ARRAY: &str = "[Ljava/lang/String;";
const BUILDER: &str = "()Ljava/net/http/WebSocket$Builder;";
const REQUEST_FRAME: &str = "(J)V";
const OPEN: &str = "(Ljava/net/http/WebSocket;)V";
const ERROR: &str = "(Ljava/net/http/WebSocket;Ljava/lang/Throwable;)V";
const RESPONSE_GETTER: &str = "()Ljava/net/http/HttpResponse;";
const COLLECTION: Builtin = Builtin::Collections(collections::Class::List);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    New(bool),
    Header,
    Protocols,
    Timeout,
    Build,
    Open,
    Receive,
    Close,
    Error,
    Protocol,
    Closed(bool),
    Request,
    Abort,
    HandshakeInit,
    HandshakeResponse,
    HandshakeCause { bridge: bool },
    Send(i32),
    AsyncSend(i32),
    FrameCompletion,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Client | Class::ClientImpl, "newWebSocketBuilder", BUILDER) => Self::New(class == Class::ClientImpl),
        (Class::WebSocketBuilder | Class::WebSocketBuilderImpl, "header", "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/http/WebSocket$Builder;") => Self::Header,
        (Class::WebSocketBuilder | Class::WebSocketBuilderImpl, "subprotocols", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/net/http/WebSocket$Builder;") => Self::Protocols,
        (Class::WebSocketBuilder | Class::WebSocketBuilderImpl, "connectTimeout", "(Ljava/time/Duration;)Ljava/net/http/WebSocket$Builder;") => Self::Timeout,
        (Class::WebSocketBuilder | Class::WebSocketBuilderImpl, "buildAsync", "(Ljava/net/URI;Ljava/net/http/WebSocket$Listener;)Ljava/util/concurrent/CompletableFuture;") => Self::Build,
        (Class::WebSocketListener, "onOpen", OPEN) => Self::Open,
        (Class::WebSocketListener, "onText", "(Ljava/net/http/WebSocket;Ljava/lang/CharSequence;Z)Ljava/util/concurrent/CompletionStage;") => Self::Receive,
        (Class::WebSocketListener, "onBinary", "(Ljava/net/http/WebSocket;Ljava/nio/ByteBuffer;Z)Ljava/util/concurrent/CompletionStage;") => Self::Receive,
        (Class::WebSocketListener, "onPing" | "onPong", "(Ljava/net/http/WebSocket;Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletionStage;") => Self::Receive,
        (Class::WebSocketListener, "onClose", "(Ljava/net/http/WebSocket;ILjava/lang/String;)Ljava/util/concurrent/CompletionStage;") => Self::Close,
        (Class::WebSocketListener, "onError", ERROR) => Self::Error,
        (Class::WebSocket | Class::WebSocketImpl, "getSubprotocol", "()Ljava/lang/String;") => Self::Protocol,
        (Class::WebSocket | Class::WebSocketImpl, "isInputClosed" | "isOutputClosed", "()Z") => Self::Closed(name == "isOutputClosed"),
        (Class::WebSocket | Class::WebSocketImpl, "request", REQUEST_FRAME) => Self::Request,
        (Class::WebSocket | Class::WebSocketImpl, "abort", "()V") => Self::Abort,
        (Class::WebSocketHandshake, "<init>", "(Ljava/net/http/HttpResponse;)V") => Self::HandshakeInit,
        (Class::WebSocketHandshake, "initCause", "(Ljava/lang/Throwable;)Ljava/net/http/WebSocketHandshakeException;") => Self::HandshakeCause { bridge: false },
        (Class::WebSocketHandshake, "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;") => Self::HandshakeCause { bridge: true },
        (Class::WebSocketHandshake, "getResponse", RESPONSE_GETTER) => Self::HandshakeResponse,
        (Class::WebSocket | Class::WebSocketImpl, "sendText", "(Ljava/lang/CharSequence;Z)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::FRAME_TEXT),
        (Class::WebSocket | Class::WebSocketImpl, "sendBinary", "(Ljava/nio/ByteBuffer;Z)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::FRAME_BINARY),
        (Class::WebSocket | Class::WebSocketImpl, "sendPing", "(Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::FRAME_PING),
        (Class::WebSocket | Class::WebSocketImpl, "sendPong", "(Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::FRAME_PONG),
        (Class::WebSocket | Class::WebSocketImpl, "sendClose", "(ILjava/lang/String;)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::FRAME_CLOSE),
        (Class::WebSocketImpl, "unjwJakartaText", "(Ljava/lang/String;J)Ljava/util/concurrent/CompletableFuture;") => Self::AsyncSend(status::FRAME_TEXT),
        (Class::WebSocketImpl, "unjwJakartaBinary", "(Ljava/nio/ByteBuffer;J)Ljava/util/concurrent/CompletableFuture;") => Self::AsyncSend(status::FRAME_BINARY),
        (Class::WebSocketImpl, "unjwJakartaBatch", "(I)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::JAKARTA_BATCH),
        (Class::WebSocketImpl, "unjwJakartaClose", "(ILjava/lang/String;)Ljava/util/concurrent/CompletableFuture;") => Self::Send(status::JAKARTA_CLOSE),
        (Class::WebSocketFrameCompletion, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Self::FrameCompletion,
    }

    pub(super) fn is_default(self) -> bool {
        matches!(
            self,
            Self::New(false) | Self::Open | Self::Receive | Self::Close | Self::Error
        )
    }

    pub(super) fn is_varargs(self) -> bool {
        matches!(self, Self::Protocols)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::New(false) => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::New(true) => {
                let implementation = instance(Class::WebSocketBuilderImpl, linker);
                let (list, init) = collections::constructor(
                    class,
                    Builtin::Collections(collections::Class::ArrayList),
                    "()V",
                    linker,
                )?;
                let strings = linker.classes.load(STRING_ARRAY)?;
                code.extend([
                    W::StructNewDefault(list),
                    W::LocalTee(1),
                    W::Call(init),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::ArrayNewDefault(strings),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::StructNew(implementation),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Header => {
                nonnull(1, linker, code);
                nonnull(2, linker, code);
                let add = virtual_call(COLLECTION, "add", "(Ljava/lang/Object;)Z", linker)?;
                for local in [1, 2] {
                    code.extend(get(class, HEADERS, 0));
                    code.extend([W::LocalGet(local), W::Call(add), W::Drop]);
                }
                code.push(W::LocalGet(0));
            }
            Self::Protocols => return protocols(class, linker, code),
            Self::Timeout => {
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, TIMEOUT),
                    W::LocalGet(0),
                ]);
            }
            Self::Build => return build(class, linker, code),
            Self::Open | Self::Receive => {
                let request = virtual_call(
                    Builtin::Http(Class::WebSocket),
                    "request",
                    REQUEST_FRAME,
                    linker,
                )?;
                code.extend([W::LocalGet(1), W::I64Const(1), W::Call(request)]);
                if matches!(self, Self::Receive) {
                    code.push(W::RefNull(NULL_REF));
                }
            }
            Self::Close => code.push(W::RefNull(NULL_REF)),
            Self::Error => {}
            Self::Protocol => code.extend(get(class, SUBPROTOCOL, 0)),
            Self::Closed(output) => {
                code.extend(get(class, SOCKET, 0));
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(i32::from(output)),
                    W::Call(linker.import(Import::WebSocketFrameState)),
                ]);
            }
            Self::Request => {
                code.extend([
                    W::LocalGet(1),
                    W::I64Const(0),
                    W::I64LeS,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::IllegalArgumentException, linker, code);
                code.push(W::End);
                code.extend(get(class, SOCKET, 0));
                code.extend([
                    W::RefAsNonNull,
                    W::LocalGet(1),
                    W::Call(linker.import(Import::RequestWebSocketFrames)),
                ]);
            }
            Self::Abort => abort(class, 0, linker, code),
            Self::HandshakeInit => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, RESPONSE),
                ]);
            }
            Self::HandshakeCause { .. } => {
                // The class is final. Both descriptors delegate to Throwable.initCause.
                let (init, _) = linker.special_call(
                    class,
                    &MethodRef {
                        class: Builtin::IOException.name().into(),
                        name: "initCause".into(),
                        descriptor: "(Ljava/lang/Throwable;)Ljava/lang/Throwable;".into(),
                    },
                    false,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(init)]);
            }
            Self::HandshakeResponse => code.extend(get(class, RESPONSE, 0)),
            Self::Send(kind) => return frames::send(class, kind, false, linker, code),
            Self::AsyncSend(kind) => return frames::send(class, kind, true, linker, code),
            Self::FrameCompletion => return frames::complete_event(class, linker, code),
        }
        Ok(Vec::new())
    }
}

fn protocols<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 3;
    const INDEX: u32 = 4;
    const COPY: u32 = 5;
    const ITEM: u32 = 6;
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    let strings = linker.classes.load(STRING_ARRAY)?;
    code.extend([
        W::LocalGet(2),
        cast(strings),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::I32Const(1),
        W::I32Add,
        W::ArrayNewDefault(strings),
        W::LocalTee(COPY),
        cast(strings),
        W::I32Const(0),
        W::LocalGet(1),
        W::ArraySet(strings),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(strings),
        W::LocalGet(INDEX),
        W::ArrayGet(strings),
        W::LocalSet(ITEM),
    ]);
    nonnull(ITEM, linker, code);
    code.extend([
        W::LocalGet(COPY),
        cast(strings),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(ITEM),
        W::ArraySet(strings),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(COPY),
        set(class, PROTOCOLS),
        W::LocalGet(0),
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}

fn build<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const TARGET: u32 = 3;
    const WORK: u32 = 4;
    const DURATION: u32 = 5;
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    linker.future_refresh();
    for &(support, _) in stages::Support::EXPORTS {
        linker.future_support(support);
    }
    linker.future_support(stages::Support::WebSocketEvent);
    linker.http_upload(upload::Support::TlsEngine);
    linker.http_upload(upload::Support::TlsConstraints);
    linker.http_upload(upload::Support::TlsTask);
    linker.http_upload(upload::Support::Proxy);
    if linker.classes.shared_builtin_state() {
        linker.http_upload(upload::Support::Cookies);
    }
    linker.http_upload(upload::Support::Authentication);
    linker.http_upload(upload::Support::ProxyAuthentication);
    let future_class = instance(Class::WebSocketFuture, linker);
    let strings = linker.classes.load(STRING_ARRAY)?;
    let chars = linker.classes.load("[C")?;
    let text = linker.runtime_string();
    let uri = virtual_call(
        Builtin::Http(Class::Uri),
        "toString",
        "()Ljava/lang/String;",
        linker,
    )?;
    let array = virtual_call(
        COLLECTION,
        "toArray",
        "([Ljava/lang/Object;)[Ljava/lang/Object;",
        linker,
    )?;
    code.extend([W::StructNewDefault(future_class), W::LocalSet(TARGET)]);
    code.extend([
        W::LocalGet(1),
        W::Call(uri),
        cast(text),
        W::StructGet {
            struct_type_index: text,
            field_index: 0,
        },
        cast(chars),
    ]);
    code.extend(get(class, HEADERS, 0));
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(strings),
        W::Call(array),
        cast(strings),
    ]);
    code.extend(get(class, PROTOCOLS, 0));
    code.push(cast(strings));
    code.extend(get(class, TIMEOUT, 0));
    code.push(W::LocalSet(DURATION));
    positive_timeout(DURATION, linker, code);
    let client = instance(Class::ClientImpl, linker);
    code.extend(get(class, CLIENT, 0));
    code.extend([
        cast(client),
        W::StructGet {
            struct_type_index: client,
            field_index: http_layout::CLIENT_CONNECT_TIMEOUT,
        },
    ]);
    deadline(DURATION, linker, code);
    let selector = instance(Class::DefaultProxySelector, linker);
    code.extend(get(class, CLIENT, 0));
    code.extend([
        cast(client),
        W::StructGet {
            struct_type_index: client,
            field_index: http_layout::CLIENT_EFFECTIVE_PROXY,
        },
        W::LocalTee(DURATION),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(2),
        W::Else,
        W::LocalGet(DURATION),
        W::RefTestNonNull(HeapType::Concrete(selector)),
        W::End,
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
    code.extend(get(class, CLIENT, 0));
    code.extend([
        cast(client),
        super::emit::empty_array(linker.classes.load("[[C")?),
        W::Call(linker.import(Import::StartWebSocketWithCookies)),
        W::LocalSet(WORK),
    ]);
    code.extend([
        W::LocalGet(TARGET),
        cast(future_class),
        W::LocalGet(WORK),
        set(future_class, TASK),
    ]);
    code.extend([
        W::LocalGet(TARGET),
        cast(future_class),
        W::LocalGet(2),
        set(future_class, LISTENER),
    ]);
    code.extend([
        W::LocalGet(TARGET),
        cast(future_class),
        W::LocalGet(1),
        set(future_class, REQUEST),
        W::LocalGet(TARGET),
        cast(future_class),
    ]);
    code.extend(get(class, RESPONSE_HEADERS, 0));
    code.extend([set(future_class, CAPTURE)]);
    code.extend([
        W::LocalGet(TARGET),
        cast(future_class),
        W::LocalGet(WORK),
        W::I32Const(1),
        W::Call(linker.import(Import::FutureWatch)),
        W::LocalGet(TARGET),
    ]);
    Ok(vec![PAYLOAD, EXTERN, PAYLOAD])
}

fn positive_timeout<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let duration = instance(Class::Duration, linker);
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(0),
        W::Else,
    ]);
    code.extend(get(duration, 0, local));
    code.extend([W::I64Const(0), W::I64LtS]);
    code.extend(get(duration, 0, local));
    code.push(W::I64Eqz);
    code.extend(get(duration, 1, local));
    code.extend([
        W::I32Eqz,
        W::I32And,
        W::I32Or,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(-1),
        W::Else,
        W::LocalGet(local),
    ]);
    deadline(local, linker, code);
    code.extend([W::End, W::End]);
}

fn abort<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(class, CLOSED, local));
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(get(class, SOCKET, local));
    code.extend([
        W::RefAsNonNull,
        W::Call(linker.import(Import::AbortWebSocket)),
        W::LocalGet(local),
        cast(class),
        W::I32Const(1),
        set(class, CLOSED),
        W::End,
    ]);
}

fn throw<R: Read + Seek>(class: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(exceptions::throw_new(linker.exception(class)));
}

fn set(class: u32, field: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: field,
    }
}

fn virtual_call<R: Read + Seek>(
    owner: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let class = linker.classes.load_builtin(owner);
    let (call, _) = linker.virtual_call(
        class,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        owner.is_interface(),
    )?;
    Ok(call)
}

pub(in crate::wasm::bytecode) fn release<R: Read + Seek>(
    future_class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(future_class, TASK, 0));
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend([W::LocalGet(0), cast(future_class)]);
    code.extend(get(future_class, TASK, 0));
    code.extend([W::I32Const(0), W::Call(linker.import(Import::FutureWatch))]);
    code.extend([
        W::LocalGet(0),
        cast(future_class),
        W::RefNull(HeapType::EXTERN),
        set(future_class, TASK),
        W::End,
    ]);
}

/// Stops observing the opening when the Java future is completed by its caller.
pub(in crate::wasm::bytecode) fn finish_opening<R: Read + Seek>(
    future: u32,
    opening: u32,
    cancel: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(opening, TASK, 0));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    code.extend(get(opening, TASK, 0));
    code.push(W::RefAsNonNull);
    // Java 11 does not interrupt the underlying HTTP exchange from cancel.
    code.push(if cancel && linker.classes.target_release() >= 16 {
        W::LocalGet(1)
    } else {
        W::I32Const(0)
    });
    code.extend([W::Call(linker.import(Import::StopWebSocketOpening)), W::End]);
    release(opening, linker, code);
    forget_opening(opening, code);
    if !cancel {
        code.push(W::Drop);
        return;
    }
    code.push(W::If(BlockType::Empty));
    let detail = concat::word("Request cancelled", linker);
    let wrapped_detail = concat::word(
        "java.util.concurrent.CancellationException: Request cancelled",
        linker,
    );
    code.extend([W::LocalGet(0), cast(future)]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IOException),
        W::RefNull(NULL_REF),
        W::Call(detail),
        true,
    ));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::CancellationException),
        W::Nop,
        W::Call(detail),
        true,
    ));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::CompletionException),
        W::Nop,
        W::Call(wrapped_detail),
        true,
    ));
    code.extend([
        set(future, future::OUTCOME),
        W::LocalGet(0),
        cast(future),
        W::I32Const(future::FAILURE),
        set(future, future::STATE),
        W::LocalGet(0),
        cast(future),
        W::Call(linker.import(Import::FutureNotify)),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
}

fn forget_opening(class: u32, code: &mut Vec<W<'static>>) {
    for field in [LISTENER, REQUEST, CAPTURE] {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::RefNull(NULL_REF),
            set(class, field),
        ]);
    }
}

/// Invoked by the usual CompletableFuture poll callback on the owning store.
pub(in crate::wasm::bytecode) fn refresh<R: Read + Seek>(
    future: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    frames::refresh(future, linker, code)?;
    // Locals 2 through 4 are reserved by the existing HTTP poll machinery.
    const STATUS: u32 = 5;
    const RESPONSE_CODE: u32 = 6;
    const NATIVE: u32 = 7;
    const TEXT: u32 = 8;
    const HEADERS: u32 = 9;
    const BODY: u32 = 10;
    const VALUE: u32 = 11;
    const FAILURE: u32 = 12;
    const TLS: u32 = 13;
    let websocket = instance(Class::WebSocketImpl, linker);
    let stream_future = instance(Class::WebSocketFuture, linker);
    let chars = linker.classes.load("[C")?;
    let fields = linker.classes.load("[[C")?;
    let string = linker.runtime_string();
    let session = linker.builtin_instance(Builtin::Crypto(crypto::Class::HttpSessionImpl));
    let bindings = linker.builtin_instance(Builtin::Crypto(crypto::Class::SslSessionValues));
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(stream_future)),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(stream_future, TASK, 0));
    code.extend([W::RefAsNonNull, W::I32Const(0), W::ArrayNewDefault(chars)]);
    code.extend(get(stream_future, CAPTURE, 0));
    code.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::ArrayNewDefault(fields),
        W::StructNewDefault(string),
    ]);
    crypto::session::witness(session, bindings, code);
    code.extend([
        W::Call(linker.import(Import::PollWebSocketWithClient)),
        W::LocalSet(TLS),
        W::LocalSet(BODY),
        W::LocalSet(HEADERS),
        W::LocalSet(TEXT),
        W::LocalSet(NATIVE),
        W::LocalSet(RESPONSE_CODE),
        W::LocalTee(STATUS),
        W::I32Const(status::PENDING),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    release(stream_future, linker, code);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(status::OPEN),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(HEADERS),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let headers = instance(Class::Headers, linker);
    code.extend(get(stream_future, CAPTURE, 0));
    code.extend([
        cast(headers),
        W::LocalGet(HEADERS),
        cast(fields),
        set(headers, 0),
        W::End,
        W::LocalGet(NATIVE),
        W::LocalGet(TEXT),
        cast(chars),
        W::StructNew(string),
        W::I32Const(0),
        W::I64Const(0),
    ]);
    code.extend(get(stream_future, LISTENER, 0));
    code.extend([W::StructNew(websocket), W::LocalSet(VALUE)]);
    mark(future, VALUE, future::SUCCESS, code);
    let listener = Builtin::Http(Class::WebSocketListener);
    let open = virtual_call(listener, "onOpen", OPEN, linker)?;
    let error = virtual_call(listener, "onError", ERROR, linker)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend(get(stream_future, LISTENER, 0));
    code.extend([W::LocalGet(VALUE), W::Call(open), W::Br(2)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(FAILURE));
    abort(websocket, VALUE, linker, code);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend(get(stream_future, LISTENER, 0));
    code.extend([
        W::LocalGet(VALUE),
        W::LocalGet(FAILURE),
        W::Call(error),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::Drop, W::End, W::End]);
    frames::activate(websocket, VALUE, linker, code)?;
    code.push(W::Else);

    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(status::REJECTED),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    handshake_exception(RESPONSE_CODE, TEXT, HEADERS, BODY, TLS, linker, code)?;
    code.push(W::Else);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(status::TLS),
        W::I32Eq,
        W::LocalGet(STATUS),
        W::I32Const(status::PROXY_CALLBACK),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(TLS),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(STATUS),
        W::I32Const(status::TLS),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    make_exception(
        Builtin::Crypto(crypto::Class::HandshakeException),
        TEXT,
        linker,
        code,
    );
    code.push(W::Else);
    make_exception(Builtin::IOException, TEXT, linker, code);
    code.extend([W::End, W::Else, W::LocalGet(TLS), W::End, W::Else]);
    for (status, exception) in [
        (status::ARGUMENT, Builtin::IllegalArgumentException),
        (status::TIMEOUT, Builtin::Http(Class::Timeout)),
        (
            status::CONNECT_TIMEOUT,
            Builtin::Http(Class::ConnectTimeout),
        ),
        (status::UNSUPPORTED, Builtin::UnsupportedOperationException),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        make_exception(exception, TEXT, linker, code);
        code.push(W::Else);
    }
    make_exception(Builtin::IOException, TEXT, linker, code);
    code.extend([
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::LocalSet(VALUE),
    ]);
    mark(future, VALUE, future::FAILURE, code);
    code.extend([W::End]);
    forget_opening(stream_future, code);
    code.extend([
        W::LocalGet(0),
        cast(future),
        W::Call(linker.import(Import::FutureNotify)),
        W::Return,
        W::End,
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn mark(future: u32, value: u32, state: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(future),
        W::LocalGet(value),
        set(future, future::OUTCOME),
        W::LocalGet(0),
        cast(future),
        W::I32Const(state),
        set(future, future::STATE),
    ]);
}

fn make_exception<R: Read + Seek>(
    kind: Builtin,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.exception(kind);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C").expect("character array");
    code.extend([
        W::LocalGet(message),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(message),
    ]);
    let [cause, trace, detail, flags, suppressed, construct] =
        exceptions::new_throwable(class, W::RefNull(NULL_REF), W::LocalGet(message), true);
    code.extend([cause, trace, detail, flags, suppressed]);
    if kind == Builtin::Crypto(crypto::Class::SocketTimeout) {
        // InterruptedIOException.bytesTransferred
        code.push(W::I32Const(0));
    }
    code.push(construct);
}

fn handshake_exception<R: Read + Seek>(
    response_code: u32,
    address: u32,
    headers: u32,
    body: u32,
    tls: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let fields = linker.classes.load("[[C")?;
    let string = linker.runtime_string();
    let request = instance(Class::RequestImpl, linker);
    let response = instance(Class::ResponseImpl, linker);
    let fields_class = instance(Class::Headers, linker);
    let exception = linker.exception(Builtin::Http(Class::WebSocketHandshake));
    let uri = super::super::instant::static_call(
        response,
        Builtin::Http(Class::Uri),
        "create",
        "(Ljava/lang/String;)Ljava/net/URI;",
        linker,
    )?;
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::LocalGet(response_code),
    ]);
    if linker.classes.target_release() <= 11 {
        code.push(W::RefNull(NULL_REF));
    } else {
        code.extend([
            W::LocalGet(body),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(body),
            cast(chars),
            W::StructNew(string),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(address),
        cast(chars),
        W::StructNew(string),
        W::Call(uri),
        W::Call(concat::word("GET", linker)),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::ArrayNewDefault(fields),
        W::RefNull(NULL_REF),
        W::I32Const(1),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::StructNew(request),
        W::LocalGet(headers),
        cast(fields),
        W::RefNull(NULL_REF),
        W::StructNew(fields_class),
        W::RefNull(NULL_REF),
        W::LocalGet(tls),
        W::I32Const(1),
        W::I64Const(0),
        W::StructNew(response),
        W::StructNew(exception),
    ]);
    Ok(())
}
