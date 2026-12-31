//! The Jakarta client container has its own defaults for each provider call.
use super::*;
pub(super) mod annotated;
mod codec;
mod handlers;
mod handshake;
pub(super) mod index;
mod open;
mod query;
mod receive;
mod remote;
pub(super) mod stream;
pub(super) use receive::listen;
pub(super) use remote::send;

// Calls to the package-private session helpers originate in the
// WebSocket implementation, not the public java.lang.Object context.
fn session_call<R: Read + Seek>(
    name: &str,
    descriptor: &str,
    l: &mut Linker<R>,
) -> Result<u32> {
    let owner = l.classes.load_builtin(B(ClientSession));
    crate::wasm::bytecode::documents::virtual_call_from(owner, B(ClientSession), name, descriptor, l)
}

pub(super) fn create<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    defaults(c);
    c.push(StructNew(l.builtin_instance(B(ClientContainer))));
}

pub(in crate::wasm::bytecode) fn defaults(c: &mut Code) {
    c.extend([
        I64Const(-1),
        I64Const(0),
        I32Const(8192),
        I32Const(8192),
        I64Const(0),
        RefNull(NULL_REF),
    ]);
}

pub(super) fn container<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "getDefaultAsyncSendTimeout" => field(class, 0, 0, c),
        "setAsyncSendTimeout" => set(class, 0, LocalGet(1), c),
        "getDefaultMaxSessionIdleTimeout" => field(class, 1, 0, c),
        "setDefaultMaxSessionIdleTimeout" => set(class, 1, LocalGet(1), c),
        "getDefaultMaxTextMessageBufferSize" => field(class, 2, 0, c),
        "setDefaultMaxTextMessageBufferSize" => set(class, 2, LocalGet(1), c),
        "getDefaultMaxBinaryMessageBufferSize" => field(class, 3, 0, c),
        "setDefaultMaxBinaryMessageBufferSize" => set(class, 3, LocalGet(1), c),
        "getInstalledExtensions" => c.push(Call(static_call(
            class,
            Builtin::Collections(Collection::Collections),
            "emptySet",
            "()Ljava/util/Set;",
            l,
        )?)),
        "connectToServer" => return connect(class, desc, l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}

fn reject<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Code) {
    exceptions::throw_new_with_message(
        l.exception(B(DeploymentException)),
        Call(concat::word(message, l)),
        c,
    );
}

use crate::wasm::bytecode::{
    collections::constructor,
    concurrent::Class as Concurrent,
    documents::{cast, nonnull},
    http::Class as Http,
};

const SOCKET: Builtin = Builtin::Http(Http::WebSocket);
const CLIENT: Builtin = Builtin::Http(Http::Client);
const BUILDER: Builtin = Builtin::Http(Http::WebSocketBuilder);
const FUTURE: Builtin = Builtin::Concurrent(Concurrent::Completable);
const COLLECTIONS: Builtin = Builtin::Collections(Collection::Collections);
const CONTAINER: u32 = 0;
const ENDPOINT: u32 = 1;
const URI: u32 = 2;
const CONNECTION: u32 = 3;
const PROPERTIES: u32 = 4;
const IDLE: u32 = 5;
const TEXT_LIMIT: u32 = 6;
const BINARY_LIMIT: u32 = 7;
const TEXT_HANDLER: u32 = 8;
const BINARY_HANDLER: u32 = 9;
// Each channel reuses one mode word for whole, partial or stream delivery.
const PARTIAL_DELIVERY: i32 = 1;
const STREAM_DELIVERY: i32 = 2;
const READER: Builtin = Builtin::Document(crate::wasm::bytecode::documents::Class::CharacterReader);
const TEXT_DELIVERY: u32 = 10;
const BINARY_DELIVERY: u32 = 11;
const TEXT_BUFFER: u32 = 12;
const BINARY_BUFFER: u32 = 13;
const SENDER: u32 = 14;
const ID: u32 = 15;
const ASYNC: u32 = 16;
const PONG_HANDLER: u32 = 17;
const BINARY_ARRAY: u32 = 18;
const QUERY_MAP: u32 = 19;
const ACTIVE_SEND: u32 = 20;
const BATCHING: u32 = 21;
const ENCODERS: u32 = 22;
const DECODERS: u32 = 23;
const TEXT_TARGET: u32 = 24;
const BINARY_TARGET: u32 = 25;
// Only one data message can be fragmented at a time. Control frames do
// not participate in this state.
const FRAGMENT_HANDLER: u32 = 26;
const FRAGMENT_TARGET: u32 = 27;
const FRAGMENT_MODE: u32 = 28;
const FRAGMENT_ARRAY: u32 = 29;
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
];

fn put(class: u32, field: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: field,
    }
}

fn wait<R: Read + Seek>(tmp: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([LocalSet(tmp), Block(E)]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(tmp),
        Call(virtual_call(FUTURE, "join", "()Ljava/lang/Object;", l)?),
        LocalSet(tmp),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        LocalSet(tmp),
        LocalGet(tmp),
        Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        LocalTee(tmp),
        RefTestNonNull(HeapType::Concrete(l.exception(Builtin::IOException))),
        If(E),
        LocalGet(tmp),
        Throw(exceptions::TAG),
        End,
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::IOException),
        LocalGet(tmp),
        Call(concat::word("WebSocket operation failed", l)),
        true,
    ));
    c.extend([Throw(exceptions::TAG), End, LocalGet(tmp)]);
    Ok(())
}

// Resolve only public, concrete Endpoint subclasses with a public no-arg
// constructor. Keep class initialization and construction on the selected path.
fn construct_endpoint<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    use crate::java::classfile::{INTERFACE, PUBLIC};
    c.push(Block(E));
    for name in &index::plans(l).endpoints {
        if !l.classes.bean_file(name).is_some_and(|file| {
            file.access & (PUBLIC | INTERFACE | ABSTRACT) == PUBLIC
                && file
                    .methods
                    .iter()
                    .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0)
        }) {
            continue;
        }
        let ty = l.allocate(class, name)?;
        let Some(init) = l.construct(
            class,
            &MethodRef {
                class: name.clone(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            ty,
            ty,
        )?
        else {
            continue;
        };
        c.extend([LocalGet(1), Call(l.class_mirror(ty).1), RefEq, If(E)]);
        exceptions::open_catch(c);
        c.extend([
            Call(l.initialize(ty)),
            l.new_object(ty),
            LocalTee(1),
            Call(init),
            Br(3),
        ]);
        exceptions::close_catch(c);
        c.push(LocalSet(1));
        c.extend(exceptions::new_throwable(
            l.exception(B(DeploymentException)),
            LocalGet(1),
            Call(concat::word("WebSocket endpoint construction failed", l)),
            true,
        ));
        c.extend([Throw(exceptions::TAG), End]);
    }
    reject(
        "A public Endpoint class with a public no-argument constructor is required",
        l,
        c,
    );
    c.push(End);
    Ok(())
}

fn connect<R: Read + Seek>(
    class: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if l.classes.target_release() < 11 {
        reject("This WebSocket transport requires Java 11 or later", l, c);
        return Ok(vec![]);
    }
    if !desc.contains("Ljakarta/websocket/ClientEndpointConfig;") {
        return annotated::connect(class, desc.starts_with("(Ljava/lang/Class;"), l, c);
    }
    const SESSION: u32 = 4;
    const TMP: u32 = 5;
    const LISTENER: u32 = 9;
    nonnull(1, l, c);
    nonnull(3, l, c);
    if desc.starts_with("(Ljava/lang/Class;") {
        construct_endpoint(class, l, c)?;
    }
    c.extend([
        LocalGet(2),
        RefIsNull,
        If(E),
        Call(static_call(
            class,
            B(ClientEndpointConfigBuilder),
            "create",
            "()Ljakarta/websocket/ClientEndpointConfig$Builder;",
            l,
        )?),
        Call(virtual_call(
            B(ClientEndpointConfigBuilder),
            "build",
            "()Ljakarta/websocket/ClientEndpointConfig;",
            l,
        )?),
        LocalSet(2),
        End,
    ]);
    {
        c.extend([
            LocalGet(2),
            Call(virtual_call(
                B(ClientEndpointConfig),
                "getExtensions",
                "()Ljava/util/List;",
                l,
            )?),
            Call(virtual_call(
                Builtin::Collections(Collection::List),
                "isEmpty",
                "()Z",
                l,
            )?),
            I32Eqz,
            If(E),
        ]);
        reject("getExtensions", l, c);
        c.push(End);
    }
    let session = l.builtin_instance(B(ClientSession));
    let listener = l.builtin_instance(B(ClientListener));
    c.extend([StructNewDefault(session), LocalSet(SESSION)]);
    codec::prepare(session, l, c)?;
    c.extend([LocalGet(0), cast(class)]);
    field(class, 4, 0, c);
    c.extend([
        I64Const(1),
        I64Add,
        put(class, 4),
        LocalGet(SESSION),
        cast(session),
    ]);
    field(class, 4, 0, c);
    c.extend([
        Call(static_call(
            class,
            Builtin::String,
            "valueOf",
            "(J)Ljava/lang/String;",
            l,
        )?),
        put(session, ID),
    ]);
    for (slot, local) in [(CONTAINER, 0), (ENDPOINT, 1), (URI, 3)] {
        c.extend([
            LocalGet(SESSION),
            cast(session),
            LocalGet(local),
            put(session, slot),
        ]);
    }
    for (slot, source) in [(IDLE, 1), (TEXT_LIMIT, 2), (BINARY_LIMIT, 3)] {
        c.extend([LocalGet(SESSION), cast(session)]);
        field(class, source, 0, c);
        c.push(put(session, slot));
    }
    let (map, init) = constructor(
        class,
        Builtin::Collections(Collection::HashMap),
        "(Ljava/util/Map;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(map),
        LocalTee(TMP),
        LocalGet(2),
        Call(virtual_call(
            B(EndpointConfig),
            "getUserProperties",
            "()Ljava/util/Map;",
            l,
        )?),
        Call(init),
        LocalGet(SESSION),
        cast(session),
        LocalGet(TMP),
        put(session, PROPERTIES),
        LocalGet(SESSION),
        cast(session),
        LocalGet(SESSION),
        StructNew(l.builtin_instance(B(BasicSender))),
        put(session, SENDER),
        LocalGet(SESSION),
        cast(session),
        LocalGet(SESSION),
    ]);
    field(class, 0, 0, c);
    c.extend([
        StructNew(l.builtin_instance(B(AsyncSender))),
        put(session, ASYNC),
        // Pass the per-connection context through the HTTP transport. Do
        // not replace the process default or change the socket permissions.
        LocalGet(2),
        Call(virtual_call(
            B(ClientEndpointConfig),
            "getSSLContext",
            "()Ljavax/net/ssl/SSLContext;",
            l,
        )?),
        LocalSet(TMP),
        Call(static_call(
            class,
            CLIENT,
            "newBuilder",
            "()Ljava/net/http/HttpClient$Builder;",
            l,
        )?),
        LocalSet(6),
        LocalGet(TMP),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(6),
        Else,
        LocalGet(6),
        LocalGet(TMP),
        Call(virtual_call(
            Builtin::Http(Http::ClientBuilder),
            "sslContext",
            "(Ljavax/net/ssl/SSLContext;)Ljava/net/http/HttpClient$Builder;",
            l,
        )?),
        End,
        Call(virtual_call(
            Builtin::Http(Http::ClientBuilder),
            "build",
            "()Ljava/net/http/HttpClient;",
            l,
        )?),
        Call(virtual_call(
            CLIENT,
            "newWebSocketBuilder",
            "()Ljava/net/http/WebSocket$Builder;",
            l,
        )?),
        LocalSet(TMP),
    ]);
    handshake::before(class, TMP, l, c)?;
    // The HTTP builder takes the first protocol separately, followed by varargs.
    const LIST: Builtin = Builtin::Collections(Collection::List);
    const PROTOCOLS: u32 = 6;
    const REST: u32 = 7;
    const INDEX: u32 = 8;
    let strings = l.classes.load("[Ljava/lang/String;")?;
    let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?;
    c.extend([LocalGet(PROTOCOLS),Call(virtual_call(LIST,"size","()I",l)?),LocalTee(INDEX),If(E),
        LocalGet(INDEX),I32Const(1),I32Sub,LocalTee(INDEX),ArrayNewDefault(strings),LocalSet(REST),
        Block(E),Loop(E),LocalGet(INDEX),I32Eqz,BrIf(1),
        LocalGet(REST),cast(strings),LocalGet(INDEX),I32Const(1),I32Sub,
        LocalGet(PROTOCOLS),LocalGet(INDEX),Call(get),ArraySet(strings),
        LocalGet(INDEX),I32Const(1),I32Sub,LocalSet(INDEX),Br(0),End,End,
        LocalGet(TMP),LocalGet(PROTOCOLS),I32Const(0),Call(get),LocalGet(REST),
        Call(virtual_call(BUILDER,"subprotocols","(Ljava/lang/String;[Ljava/lang/String;)Ljava/net/http/WebSocket$Builder;",l)?),LocalSet(TMP),End,
        LocalGet(TMP),LocalGet(3), LocalGet(SESSION), StructNew(listener), LocalTee(LISTENER),
        Call(virtual_call(BUILDER,"buildAsync","(Ljava/net/URI;Ljava/net/http/WebSocket$Listener;)Ljava/util/concurrent/CompletableFuture;",l)?)]);
    wait(TMP, l, c)?;
    c.extend([
        Drop,
        LocalGet(SESSION),
        cast(session),
        LocalGet(TMP),
        put(session, CONNECTION),
        Block(E),
    ]);
    exceptions::open_catch(c);
    handshake::after(l, c)?;
    codec::initialize(class, session, l, c)?;
    // Session.getOpenSessions includes the receiver even during onOpen.
    open::join(class, SESSION, TMP, l, c)?;
    c.push(Br(2));
    exceptions::close_catch(c);
    c.push(LocalSet(TMP));
    field(session, CONNECTION, SESSION, c);
    c.push(Call(virtual_call(SOCKET, "abort", "()V", l)?));
    open::finish(SESSION, l, c)?;
    c.extend([LocalGet(TMP), Throw(exceptions::TAG), End, Block(E)]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(1),
        LocalGet(SESSION),
        LocalGet(2),
        Call(virtual_call(
            B(Endpoint),
            "onOpen",
            "(Ljakarta/websocket/Session;Ljakarta/websocket/EndpointConfig;)V",
            l,
        )?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    // The endpoint has seen its session. Report the original onOpen
    // failure and attempt a local close before detaching the session.
    // Never send application exception text to the remote peer.
    c.extend([
        LocalSet(TMP),
        LocalGet(SESSION),
        LocalGet(TMP),
        Call(receive::reporter(l)?),
        Block(E),
    ]);
    exceptions::open_catch(c);
    field(session, CONNECTION, SESSION, c);
    c.extend([I32Const(1001), Call(concat::word("", l)), Call(jakarta_close(l)?)]);
    // The handshake's protocol scratch locals are no longer in use.
    wait(6, l, c)?;
    c.extend([Drop, Br(2)]);
    exceptions::close_catch(c);
    c.extend([Drop, End]);
    field(session, CONNECTION, SESSION, c);
    c.extend([Call(virtual_call(SOCKET, "abort", "()V", l)?), LocalGet(LISTENER)]);
    field(session, CONNECTION, SESSION, c);
    receive::abnormal_close("WebSocket endpoint opening failed", l, c)?;
    c.extend(exceptions::new_throwable(
        l.exception(B(DeploymentException)),
        LocalGet(TMP),
        Call(concat::word("WebSocket endpoint opening failed", l)),
        true,
    ));
    c.extend([Throw(exceptions::TAG), End]);
    field(session, IDLE, SESSION, c);
    c.extend([I64Const(0), I64GtS, If(E)]);
    configure_idle(session, SESSION, l, c);
    c.push(End);
    // Start consumption after onOpen has installed the handlers.
    field(session, CONNECTION, SESSION, c);
    c.extend([
        I64Const(1),
        Call(virtual_call(SOCKET, "request", "(J)V", l)?),
        LocalGet(SESSION),
    ]);
    Ok(vec![
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD,
        // Configurator, response headers, current request entry and values.
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
    ])
}

const BYTES: Builtin = Builtin::Nio(crate::wasm::bytecode::nio::Class::ByteBuffer);
const BUFFER: Builtin = Builtin::Nio(crate::wasm::bytecode::nio::Class::Buffer);
const SEND_CLOSE: &str = "(ILjava/lang/String;)Ljava/util/concurrent/CompletableFuture;";

fn unsupported<R: Read + Seek>(name: &str, l: &mut Linker<R>, c: &mut Code) {
    exceptions::throw_new_with_message(
        l.exception(Builtin::UnsupportedOperationException),
        Call(concat::word(name, l)),
        c,
    );
}

fn jakarta_close<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    virtual_call(
        Builtin::Http(Http::WebSocketImpl),
        "unjwJakartaClose",
        SEND_CLOSE,
        l,
    )
}

fn configure_idle<R: Read + Seek>(session: u32, local: u32, l: &mut Linker<R>, c: &mut Code) {
    use crate::wasm::{archive_runtime::Import, bytecode::http::websocket};
    field(session, CONNECTION, local, c);
    let socket = l.classes.load_builtin(Builtin::Http(Http::WebSocketImpl));
    c.extend([
        cast(socket),
        StructGet {
            struct_type_index: socket,
            field_index: websocket::SOCKET,
        },
        RefAsNonNull,
    ]);
    field(session, IDLE, local, c);
    c.push(Call(l.import(Import::SetWebSocketIdle)));
}

pub(super) fn session<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "encodeObject" => return codec::encode(class, l, c),
        "decodeObject" => return codec::decode(class, l, c),
        "registerDecoded" => return codec::register(class, l, c),
        "reportFailure" => return receive::report(class, l, c),
        "finishSession" => {
            field(class, ENDPOINT, 0, c);
            c.extend([RefIsNull, If(E), Return, End]);
            open::leave(class, l, c)?;
            return codec::destroy(class, l, c);
        }
        _ => {}
    }
    // The endpoint is detached only after the terminal callback. Keep
    // close idempotent, and support isOpen on a retained session snapshot.
    field(class, ENDPOINT, 0, c);
    c.extend([RefIsNull, If(E)]);
    match name {
        "close" => c.push(Return),
        "isOpen" => c.extend([I32Const(0), Return]),
        _ => c.extend(exceptions::throw_new(
            l.exception(Builtin::IllegalStateException),
        )),
    }
    c.push(End);
    match name {
        "getContainer" => field(class, CONTAINER, 0, c),
        "getOpenSessions" => return open::snapshot(class, l, c),
        "getRequestParameterMap" => return query::parameters(class, l, c),
        "getRequestURI" => field(class, URI, 0, c),
        "getUserProperties" => field(class, PROPERTIES, 0, c),
        "getId" => field(class, ID, 0, c),
        "getUserPrincipal" => c.push(RefNull(NULL_REF)),
        "getAsyncRemote" => field(class, ASYNC, 0, c),
        "getBasicRemote" => field(class, SENDER, 0, c),
        "getMaxIdleTimeout" => field(class, IDLE, 0, c),
        "setMaxIdleTimeout" => {
            set(class, IDLE, LocalGet(1), c);
            configure_idle(class, 0, l, c);
        }
        "getMaxTextMessageBufferSize" => field(class, TEXT_LIMIT, 0, c),
        "setMaxTextMessageBufferSize" => set(class, TEXT_LIMIT, LocalGet(1), c),
        "getMaxBinaryMessageBufferSize" => field(class, BINARY_LIMIT, 0, c),
        "setMaxBinaryMessageBufferSize" => set(class, BINARY_LIMIT, LocalGet(1), c),
        "getProtocolVersion" => c.push(Call(concat::word("13", l))),
        "getNegotiatedExtensions" => c.push(Call(static_call(
            class,
            COLLECTIONS,
            "emptyList",
            "()Ljava/util/List;",
            l,
        )?)),
        "getPathParameters" => c.push(Call(static_call(
            class,
            COLLECTIONS,
            "emptyMap",
            "()Ljava/util/Map;",
            l,
        )?)),
        "getNegotiatedSubprotocol" => {
            field(class, CONNECTION, 0, c);
            c.push(Call(virtual_call(
                SOCKET,
                "getSubprotocol",
                "()Ljava/lang/String;",
                l,
            )?));
        }
        "isSecure" | "getQueryString" => {
            field(class, URI, 0, c);
            let secure = name == "isSecure";
            c.push(Call(virtual_call(
                Builtin::Http(Http::Uri),
                if secure { "getScheme" } else { "getRawQuery" },
                "()Ljava/lang/String;",
                l,
            )?));
            if secure {
                c.extend([
                    Call(concat::word("wss", l)),
                    Call(virtual_call(
                        Builtin::String,
                        "equalsIgnoreCase",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                ]);
            }
        }
        "isOpen" => {
            for check in ["isInputClosed", "isOutputClosed"] {
                field(class, CONNECTION, 0, c);
                c.push(Call(virtual_call(SOCKET, check, "()Z", l)?));
            }
            c.extend([I32Or, I32Eqz]);
        }
        "close" => {
            field(class, CONNECTION, 0, c);
            c.extend([
                Call(virtual_call(SOCKET, "isOutputClosed", "()Z", l)?),
                If(E),
                Return,
                End,
            ]);
            field(class, CONNECTION, 0, c);
            let tmp = if desc == "()V" {
                c.extend([I32Const(1000), Call(concat::word("", l))]);
                1
            } else {
                nonnull(1, l, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        B(CloseReason),
                        "getCloseCode",
                        "()Ljakarta/websocket/CloseReason$CloseCode;",
                        l,
                    )?),
                    Call(virtual_call(B(CloseReasonCloseCode), "getCode", "()I", l)?),
                    LocalGet(1),
                    Call(virtual_call(
                        B(CloseReason),
                        "getReasonPhrase",
                        "()Ljava/lang/String;",
                        l,
                    )?),
                ]);
                2
            };
            c.push(Call(jakarta_close(l)?));
            wait(tmp, l, c)?;
            c.push(Drop);
            return Ok(vec![PAYLOAD]);
        }
        "addMessageHandler" => return handlers::register(class, desc, l, c),
        "removeMessageHandler" => {
            for slot in [TEXT_HANDLER, BINARY_HANDLER, PONG_HANDLER] {
                field(class, slot, 0, c);
                c.extend([LocalGet(1), RefEq, If(E)]);
                set(class, slot, RefNull(NULL_REF), c);
                if slot != PONG_HANDLER {
                    set(
                        class,
                        if slot == TEXT_HANDLER {
                            TEXT_TARGET
                        } else {
                            BINARY_TARGET
                        },
                        RefNull(NULL_REF),
                        c,
                    );
                }
                c.push(End);
            }
        }
        "getMessageHandlers" => {
            let (set, init) =
                constructor(class, Builtin::Collections(Collection::HashSet), "()V", l)?;
            c.extend([StructNewDefault(set), LocalTee(1), Call(init)]);
            for slot in [TEXT_HANDLER, BINARY_HANDLER, PONG_HANDLER] {
                field(class, slot, 0, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    LocalGet(2),
                    Call(virtual_call(
                        Builtin::Collections(Collection::Set),
                        "add",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    Drop,
                    End,
                ]);
            }
            c.push(LocalGet(1));
            return Ok(vec![PAYLOAD; 2]);
        }
        _ => unsupported(name, l, c),
    }
    Ok(vec![])
}
