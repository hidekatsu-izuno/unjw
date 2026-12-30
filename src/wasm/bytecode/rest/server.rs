//! Standalone REST listener. Binding and TLS stay in the guest network stack.
mod bindings;
mod chains;
pub(super) mod contexts;
pub(super) mod converters;
pub(in crate::wasm::bytecode) mod direct;
pub(super) mod events;
pub(super) mod filters;
pub(in crate::wasm::bytecode) mod injection;
mod mappers;
pub(super) mod outgoing;
pub(in crate::wasm::bytecode) mod readers;
pub(super) mod request;
pub(super) mod shared;
pub(super) mod uri_info;
pub(super) mod writers;
use super::client::provider::interceptors::{READ, WRITE};
use super::*;
const WRITE_CHAIN: u32 = 10;
const READ_CHAIN: u32 = 11;
const PROPERTIES: u32 = 29;
const ACTIVE_CHAIN: u32 = 30;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        collections::constructor,
        documents::{cast, field, throw, virtual_call},
        exceptions as ex,
        instant::static_call,
        link::NULL_REF,
    },
};
use W::*;
const CONFIG: &str = "jakarta/ws/rs/SeBootstrap$Configuration";
const APP: &str = "jakarta/ws/rs/core/Application";
const SOCKET: &str = "java/net/Socket";
const LISTEN: &str = "java/net/ServerSocket";
const SSL: &str = "javax/net/ssl/SSLServerSocket";
const CF: &str = "java/util/concurrent/CompletableFuture";
const STR: &str = "()Ljava/lang/String;";
const CLASS: &str = "java/lang/Class";
const METHOD: &str = "java/lang/reflect/Method";
const STRING: &str = "java/lang/String";
const OBJ: &str = "()Ljava/lang/Object;";
const MAP: &str = "java/util/HashMap";
const VERBS: &[&str] = &["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS", "PATCH"];
const PATH: &str = "jakarta/ws/rs/Path";
const E: BlockType = BlockType::Empty;
const NULL: W<'static> = RefNull(NULL_REF);
pub(super) const LIVE: &str = "jakarta/ws/rs/SeBootstrap$UnjwServer";
pub(super) const STOP: &str = "jakarta/ws/rs/SeBootstrap$UnjwStopped";
pub(super) const BOUND: &str = "jakarta/ws/rs/SeBootstrap$UnjwBound";
const RESULT: &str = "jakarta/ws/rs/SeBootstrap$Instance$StopResult";
type Code = Vec<W<'static>>;
fn lit<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn v<R: Read + Seek>(o: &str, n: &str, d: &str, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(o), n, d, l)?))
}
pub(super) fn register(api: &mut Vec<Interface>) {
    for (owner, parent) in [
        (LIVE, shutdown::INSTANCE),
        (STOP, RESULT),
        (BOUND, CONFIG),
        (filters::CONTEXT, filters::API),
        (contexts::HEADERS, "jakarta/ws/rs/core/HttpHeaders"),
        (contexts::RESOURCE, "jakarta/ws/rs/container/ResourceInfo"),
        (request::CONTEXT, request::API),
        (uri_info::CONTEXT, uri_info::API),
        (uri_info::SEGMENT, "jakarta/ws/rs/core/PathSegment"),
        (filters::SECURITY, "jakarta/ws/rs/core/SecurityContext"),
        (outgoing::CONTEXT, outgoing::API),
    ]
    .into_iter()
    .chain(shared::VIEWS)
    {
        let mut methods: Vec<_> = api
            .iter()
            .find(|i| i.owner == parent)
            .unwrap()
            .methods
            .iter()
            .filter(|m| m.access & ABSTRACT != 0)
            .map(|m| Entry {
                access: 1,
                name: m.name,
                descriptor: m.descriptor,
                exceptions: m.exceptions.clone(),
                signature: m.signature,
            })
            .collect();
        let mut parents = vec![parent];
        if owner == LIVE {
            parents.push("java/lang/Runnable");
            for (name, descriptor) in [("run", "()V"), ("serve", "(Ljava/net/Socket;)Z")] {
                methods.push(Entry {
                    access: 1,
                    name,
                    descriptor,
                    exceptions: vec![],
                    signature: None,
                });
            }
        }
        api.push(Interface {
            owner,
            parents,
            access: 0x11,
            signature: None,
            methods,
        });
    }
}
fn complete<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Call(static_call(
            id,
            builtin(CF),
            "completedFuture",
            "(Ljava/lang/Object;)Ljava/util/concurrent/CompletableFuture;",
            l,
        )?),
        Return,
    ]);
    Ok(())
}
pub(super) fn emit<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "property" => {
            c.extend([
                lit(configuration::KEYS[2].1, l),
                LocalGet(1),
                Call(l.string_equals()),
                If(E),
            ]);
            field(id, 1, 0, c);
            c.extend([Return, End]);
            field(id, 0, 0, c);
            c.extend([
                LocalGet(1),
                v(
                    CONFIG,
                    "property",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    l,
                )?,
            ]);
        }
        "configuration" => field(id, 0, 0, c),
        "unwrap" => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                v(CLASS, "isInstance", "(Ljava/lang/Object;)Z", l)?,
                If(E),
                LocalGet(0),
                Return,
                End,
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
        }
        "stop" => {
            field(id, 1, 0, c);
            c.extend([
                v(LISTEN, "close", "()V", l)?,
                StructNewDefault(l.builtin_instance(builtin(STOP))),
            ]);
            complete(id, l, c)?;
        }
        "run" => return run(id, l, c),
        "serve" => return serve(id, l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}
pub(super) fn start<R: Read + Seek>(
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    // 1 application, 2 configuration, 3 socket, 4 server, 5 thread, 6 factory,
    // 7 method table, 8 target table, 9..15 registration scratch, 16 index.
    ex::open_catch(c);
    if desc.starts_with("(Ljava/lang/Class;") {
        c.extend([LocalGet(1), v(CLASS, "newInstance", OBJ, l)?, LocalSet(1)]);
    }
    c.extend([
        LocalGet(2),
        lit("unjw.rest.maxRequestBytes", l),
        v(
            CONFIG,
            "property",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            l,
        )?,
        LocalTee(6),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(2 * 1024 * 1024),
        Else,
        LocalGet(6),
        Call(l.object_to_string()?),
        Call(static_call(
            id,
            builtin("java/lang/Integer"),
            "parseInt",
            "(Ljava/lang/String;)I",
            l,
        )?),
        End,
        LocalTee(22),
        I32Const(0),
        I32LtS,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    let converters = converters::enabled(l);
    let requests = l.classes.may_supply_spi(filters::FILTER);
    let responses = l.classes.may_supply_spi(outgoing::FILTER);
    let write = l.classes.may_supply_spi(WRITE);
    let read = l.classes.may_supply_spi(READ);
    routes(id, converters, l, c)?;
    c.extend([
        lit("HTTPS", l),
        LocalGet(2),
        v(CONFIG, "protocol", STR, l)?,
        v(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
        If(E),
        LocalGet(2),
        v(CONFIG, "sslContext", "()Ljavax/net/ssl/SSLContext;", l)?,
        v(
            "javax/net/ssl/SSLContext",
            "getServerSocketFactory",
            "()Ljavax/net/ssl/SSLServerSocketFactory;",
            l,
        )?,
        LocalSet(6),
        Else,
        lit("HTTP", l),
        LocalGet(2),
        v(CONFIG, "protocol", STR, l)?,
        v(STRING, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.extend([
        End,
        Call(static_call(
            id,
            builtin("javax/net/ServerSocketFactory"),
            "getDefault",
            "()Ljavax/net/ServerSocketFactory;",
            l,
        )?),
        LocalSet(6),
        End,
        LocalGet(6),
        LocalGet(2),
        v(CONFIG, "port", "()I", l)?,
        I32Const(50),
        LocalGet(2),
        v(CONFIG, "host", STR, l)?,
        Call(static_call(
            id,
            builtin("java/net/InetAddress"),
            "getByName",
            "(Ljava/lang/String;)Ljava/net/InetAddress;",
            l,
        )?),
        v(
            "javax/net/ServerSocketFactory",
            "createServerSocket",
            "(IILjava/net/InetAddress;)Ljava/net/ServerSocket;",
            l,
        )?,
        LocalSet(3),
    ]);
    let ssl = l.classes.load_builtin(builtin(SSL));
    c.push(LocalGet(3));
    l.type_test(ssl, c);
    c.extend([
        If(E),
        LocalGet(2),
        v(
            CONFIG,
            "sslClientAuthentication",
            "()Ljakarta/ws/rs/SeBootstrap$Configuration$SSLClientAuthentication;",
            l,
        )?,
        v("java/lang/Enum", "name", STR, l)?,
        LocalSet(6),
    ]);
    for (mode, method) in [
        ("OPTIONAL", "setWantClientAuth"),
        ("MANDATORY", "setNeedClientAuth"),
    ] {
        c.extend([
            lit(mode, l),
            LocalGet(6),
            Call(l.string_equals()),
            If(E),
            LocalGet(3),
            I32Const(1),
            v(SSL, method, "(Z)V", l)?,
            End,
        ]);
    }
    let (thread, init) = constructor(
        id,
        builtin("java/lang/Thread"),
        "(Ljava/lang/Runnable;)V",
        l,
    )?;
    c.extend([
        End,
        LocalGet(2),
        LocalGet(3),
        v(LISTEN, "getLocalPort", "()I", l)?,
        Call(static_call(
            id,
            builtin("java/lang/Integer"),
            "valueOf",
            "(I)Ljava/lang/Integer;",
            l,
        )?),
        StructNew(l.builtin_instance(builtin(BOUND))),
        LocalGet(3),
        LocalGet(7),
        LocalGet(8),
        LocalGet(17),
        LocalGet(22),
        LocalGet(25),
        LocalGet(26),
        LocalGet(28),
        LocalGet(33),
        if write { LocalGet(48) } else { NULL },
        if read { LocalGet(50) } else { NULL },
        if requests { LocalGet(52) } else { NULL },
        if responses { LocalGet(54) } else { NULL },
        if requests {
            LocalGet(filters::EARLY_LIST)
        } else {
            NULL
        },
        if direct::context_mask(l)? & contexts::APPLICATION != 0 {
            LocalGet(1)
        } else {
            NULL
        },
        if shared::mask(l)? != 0 {
            LocalGet(shared::SLOT)
        } else {
            NULL
        },
        StructNew(l.builtin_instance(builtin(LIVE))),
        LocalSet(4),
        StructNewDefault(thread),
        LocalTee(5),
        LocalGet(4),
        Call(init),
        LocalGet(5),
        v("java/lang/Thread", "start", "()V", l)?,
        LocalGet(4),
    ]);
    complete(id, l, c)?;
    ex::close_catch(c);
    c.extend([
        LocalSet(4),
        LocalGet(3),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(3),
        v(LISTEN, "close", "()V", l)?,
        End,
        LocalGet(4),
        Call(static_call(
            id,
            builtin(CF),
            "failedFuture",
            "(Ljava/lang/Throwable;)Ljava/util/concurrent/CompletableFuture;",
            l,
        )?),
    ]);
    let mut locals = vec![PAYLOAD; 13];
    locals.extend([
        ValType::I32,
        bindings::EXT,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ]);
    locals.extend([PAYLOAD; 10]);
    if !injection::routes(l)?.is_empty() {
        locals.extend([PAYLOAD; 13]);
    } else if converters {
        locals.extend([PAYLOAD; 9]);
    }
    if write || read || requests || responses {
        locals.resize(53, PAYLOAD); // start has three arguments, last local is 55.
    }
    if shared::mask(l)? != 0 {
        locals.resize(54, PAYLOAD);
    }
    Ok(locals)
}

fn annotation<R: Read + Seek>(
    slot: u32,
    owner: &str,
    ty: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let class = l.classes.load_builtin(builtin(ty));
    c.extend([
        LocalGet(slot),
        Call(l.class_mirror(class).1),
        v(
            owner,
            "getAnnotation",
            "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
            l,
        )?,
    ]);
    Ok(())
}
fn routes<R: Read + Seek>(
    id: u32,
    converters: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (map, init) = constructor(id, builtin(MAP), "()V", l)?;
    let mappers = l
        .classes
        .may_supply_spi(crate::java::compiler::emit::rest::mapper::MAPPER);
    let writers = writers::enabled(l);
    let readers = readers::enabled(l);
    let chains: Vec<_> = [
        (WRITE, 47, 48),
        (READ, 49, 50),
        (filters::FILTER, 51, 52),
        (outgoing::FILTER, 53, 54),
    ]
    .into_iter()
    .filter(|(api, _, _)| l.classes.may_supply_spi(api))
    .collect();
    for &(_, slot, _) in &chains {
        c.extend([StructNewDefault(map), LocalTee(slot), Call(init)]);
    }
    if converters {
        for slot in [31, 33] {
            c.extend([StructNewDefault(map), LocalTee(slot), Call(init)]);
        }
    }
    if readers {
        c.extend([StructNewDefault(map), LocalTee(29), Call(init)]);
    }
    let slots: &[u32] = if mappers { &[7, 8, 24, 25] } else { &[7, 8] };
    if writers {
        c.extend([StructNewDefault(map), LocalTee(27), Call(init)]);
    }
    for &slot in slots {
        c.extend([StructNewDefault(map), LocalTee(slot), Call(init)]);
    }
    let methods = l.classes.load("[Ljava/lang/reflect/Method;")?;
    let concat = v(
        STRING,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    let sources = [("getClasses", false, 34), ("getSingletons", true, 35)];
    // Resolve provider registrations before the first resource default is
    // converted. Application accessors run just once, in declaration order.
    for providers_only in [true, false] {
        if providers_only && !converters {
            continue;
        }
        for (source, single, slot) in sources {
            if converters && !providers_only {
                c.push(LocalGet(slot));
            } else {
                c.extend([LocalGet(1), v(APP, source, "()Ljava/util/Set;", l)?]);
                if providers_only {
                    c.push(LocalTee(slot));
                }
            }
            c.extend([
                v(
                    "java/lang/Iterable",
                    "iterator",
                    "()Ljava/util/Iterator;",
                    l,
                )?,
                LocalSet(9),
                Block(E),
                Loop(E),
                LocalGet(9),
                v("java/util/Iterator", "hasNext", "()Z", l)?,
                I32Eqz,
                BrIf(1),
                LocalGet(9),
                v("java/util/Iterator", "next", OBJ, l)?,
                LocalTee(10),
            ]);
            if single {
                c.push(v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?);
            }
            c.push(LocalSet(11));
            if providers_only
                || (!converters && (mappers || writers || readers || !chains.is_empty()))
            {
                let plan = injection::plan(l)?;
                if !plan.client_only.is_empty() {
                    c.push(Block(E));
                    for &class in &plan.client_only {
                        c.extend([LocalGet(11), Call(l.class_mirror(class).1), RefEq, BrIf(0)]);
                    }
                }
                // One instance for a class implementing multiple provider contracts.
                c.push(NULL);
                c.push(LocalSet(6));
                if converters {
                    mappers::collect(id, single, converters::PROVIDER, 31, l, c)?;
                }
                if mappers {
                    mappers::collect(
                        id,
                        single,
                        crate::java::compiler::emit::rest::mapper::MAPPER,
                        24,
                        l,
                        c,
                    )?;
                }
                if readers {
                    mappers::collect(id, single, readers::READER, 29, l, c)?;
                }
                if writers {
                    mappers::collect(id, single, writers::WRITER, 27, l, c)?;
                }
                for &(api, slot, _) in &chains {
                    mappers::collect(id, single, api, slot, l, c)?;
                }
                shared::register(id, true, single, l, c)?;
                if !plan.client_only.is_empty() {
                    c.push(End);
                }
            }
            if providers_only {
                c.extend([Br(0), End, End]);
                continue;
            }
            annotation(11, CLASS, PATH, l, c)?;
            c.extend([
                LocalTee(12),
                RefIsNull,
                BrIf(0),
                lit("/", l),
                LocalGet(2),
                v(CONFIG, "rootPath", STR, l)?,
                concat.clone(),
                lit("/", l),
                concat.clone(),
                LocalGet(12),
                v(PATH, "value", STR, l)?,
                concat.clone(),
                LocalSet(12),
            ]);
            if single {
                shared::register(id, false, true, l, c)?;
            }
            direct::methods(methods, l, c)?;
            c.extend([
                LocalSet(13),
                I32Const(0),
                LocalSet(16),
                Block(E),
                Loop(E),
                LocalGet(16),
                LocalGet(13),
                cast(methods),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(13),
                cast(methods),
                LocalGet(16),
                ArrayGet(methods),
                LocalSet(14),
                LocalGet(16),
                I32Const(1),
                I32Add,
                LocalSet(16),
                NULL,
                LocalSet(15),
            ]);
            for method in VERBS {
                annotation(14, METHOD, &format!("jakarta/ws/rs/{method}"), l, c)?;
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    lit(&format!("{method} "), l),
                    LocalSet(15),
                    End,
                ]);
            }
            c.extend([
                LocalGet(15),
                RefIsNull,
                BrIf(0),
                LocalGet(15),
                LocalGet(12),
                concat.clone(),
                LocalSet(15),
            ]);
            annotation(14, METHOD, PATH, l, c)?;
            c.extend([
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(15),
                lit("/", l),
                concat.clone(),
                LocalGet(6),
                v(PATH, "value", STR, l)?,
                concat.clone(),
                LocalSet(15),
                End,
                LocalGet(15),
                lit("/+", l),
                lit("/", l),
                v(
                    STRING,
                    "replaceAll",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?,
                LocalSet(15),
            ]);
            // Distinct method keys allow a single path and verb to have
            // several representations. Only the ordinal stays in the maps.
            c.extend([
                LocalGet(7),
                v(MAP, "size", "()I", l)?,
                Call(static_call(
                    id,
                    Builtin::String,
                    "valueOf",
                    "(I)Ljava/lang/String;",
                    l,
                )?),
                LocalTee(30),
                lit(" ", l),
                concat.clone(),
                LocalGet(15),
                concat.clone(),
                LocalSet(15),
            ]);
            let inject = !injection::routes(l)?.is_empty();
            bindings::register(id, converters, single, inject, l, c)?;
            c.extend([LocalGet(30), LocalSet(15)]);
            for (table, value) in [(7, if inject { 43 } else { 14 }), (8, 10)] {
                c.extend([
                    LocalGet(table),
                    LocalGet(15),
                    LocalGet(value),
                    v(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?,
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                throw(Builtin::IllegalArgumentException, l, c);
                c.push(End);
            }
            c.extend([Br(0), End, End, Br(0), End, End]);
        }
        if providers_only {
            writers::select(id, converters::PROVIDER, 31, 32, l, c)?;
        }
    }
    if writers {
        writers::select(id, writers::WRITER, 27, 26, l, c)?;
    }
    if readers {
        writers::select(id, readers::READER, 29, 28, l, c)?;
    }
    for (api, slot, selected) in chains {
        writers::select(id, api, slot, selected, l, c)?;
        chains::index(id, api, slot, selected, l, c)?;
    }
    if mappers {
        mappers::select(l, c)?;
    }
    Ok(())
}
fn run<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    field(id, 1, 0, c);
    c.extend([
        LocalSet(1),
        Loop(E),
        LocalGet(1),
        v(LISTEN, "isClosed", "()Z", l)?,
        If(E),
        Return,
        End,
    ]);
    // User-defined listeners retain their virtual accept path. For the
    // built-in JSSE listener, dispatch a ready request or accept the next
    // connection and run its handshake in the guest.
    let listener = l.classes.load_builtin(builtin(LISTEN));
    let tls = l.classes.load_builtin(Builtin::Crypto(
        crate::wasm::bytecode::crypto::Class::SslServerSocketImpl,
    ));
    c.extend([
        LocalGet(1),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalTee(3),
        Call(l.class_mirror(listener).1),
        RefEq,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(3),
        Call(l.class_mirror(tls).1),
        RefEq,
        If(BlockType::Result(ValType::I32)),
    ]);
    field(listener, 0, 1, c);
    c.extend([
        RefAsNonNull,
        Call(l.import(Import::RestTlsPoll)),
        LocalTee(4),
        I32Const(0),
        I32LtS,
        If(E),
        LocalGet(1),
        v(LISTEN, "isClosed", "()Z", l)?,
        If(E),
        Return,
        End,
    ]);
    throw(Builtin::IOException, l, c);
    c.extend([
        End,
        LocalGet(4),
        I32Eqz,
        Else,
        I32Const(0),
        End,
        End,
        If(E),
        LocalGet(0),
        NULL,
        v(LIVE, "serve", "(Ljava/net/Socket;)Z", l)?,
        Drop,
        Br(1),
        End,
    ]);
    c.push(Block(E));
    ex::open_catch(c);
    c.extend([
        LocalGet(1),
        v(LISTEN, "accept", "()Ljava/net/Socket;", l)?,
        LocalSet(2),
        Br(2),
    ]);
    ex::close_catch(c);
    c.extend([
        LocalSet(3),
        LocalGet(1),
        v(LISTEN, "isClosed", "()Z", l)?,
        If(E),
        Return,
        End,
        LocalGet(3),
        Throw(ex::TAG),
        End,
    ]);
    ex::open_catch(c);
    c.extend([
        LocalGet(0),
        LocalGet(2),
        v(LIVE, "serve", "(Ljava/net/Socket;)Z", l)?,
        // Streaming responses retain the socket until the driver exits.
        I32Eqz,
        If(E),
        LocalGet(2),
        v(SOCKET, "close", "()V", l)?,
        End,
        Br(2),
    ]);
    ex::close_catch(c);
    c.extend([Drop, LocalGet(2), v(SOCKET, "close", "()V", l)?, Br(0), End]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
fn serve<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let ssl = l.classes.load_builtin(builtin("javax/net/ssl/SSLSocket"));
    let socket = l.classes.load_builtin(builtin(SOCKET));
    let listener = l.classes.load_builtin(builtin(LISTEN));
    c.extend([LocalGet(1), RefIsNull, If(BlockType::Result(bindings::EXT))]);
    field(id, 1, 0, c);
    c.extend([
        cast(listener),
        StructGet {
            struct_type_index: listener,
            field_index: 0,
        },
        Else,
    ]);
    c.extend([
        LocalGet(1),
        I32Const(10000),
        v(SOCKET, "setSoTimeout", "(I)V", l)?,
        LocalGet(1),
    ]);
    l.type_test(ssl, c);
    c.extend([
        If(E),
        LocalGet(1),
        v("javax/net/ssl/SSLSocket", "startHandshake", "()V", l)?,
    ]);
    // The host accepts only a socket staged by this exact listener. On
    // success it owns the stream through the end of the HTTP response.
    let tls = l.classes.load_builtin(Builtin::Crypto(
        crate::wasm::bytecode::crypto::Class::SslServerSocketImpl,
    ));
    field(id, 1, 0, c);
    c.extend([
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        Call(l.class_mirror(tls).1),
        RefEq,
        If(E),
    ]);
    field(id, 1, 0, c);
    c.extend([
        cast(listener),
        StructGet {
            struct_type_index: listener,
            field_index: 0,
        },
        RefAsNonNull,
    ]);
    field(socket, 0, 1, c);
    c.push(RefAsNonNull);
    field(id, 5, 0, c);
    c.extend([
        Call(l.import(Import::RestTlsSubmit)),
        Return,
        End,
        End,
    ]);
    field(socket, 0, 1, c);
    c.extend([End, RefAsNonNull, I32Const(0), ArrayNewDefault(chars)]);
    field(id, 5, 0, c);
    let early = filters::may_pre_match(l)?;
    if early {
        // A null registry defers matching until after the request can be rewritten.
        field(id, filters::EARLY, 0, c);
        c.extend([RefIsNull, If(BlockType::Result(bindings::EXT))]);
    }
    field(id, 4, 0, c);
    if early {
        c.extend([
            Else,
            RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            End,
        ]);
    }
    c.extend([
        Call(l.import(Import::RestRequest)),
        LocalSet(2),
        LocalTee(6),
        RefIsNull,
        If(E),
        LocalGet(1),
        RefIsNull,
        If(E),
    ]);
    field(id, 1, 0, c);
    c.extend([v(LISTEN, "isClosed", "()Z", l)?, I32Eqz, If(E)]);
    throw(Builtin::IOException, l, c);
    c.extend([End, End, I32Const(0), Return, End]);
    let mask = direct::context_mask(l)?;
    let shared = shared::mask(l)?;
    let scoped = shared != 0 || contexts::scoped(mask, l);
    if scoped {
        c.push(Block(BlockType::Result(ValType::I32)));
    }
    let dispatch = c.len();
    // Map only failures before response serialization. A failed response
    // writer must not re-enter exception mapping.
    ex::open_catch(c);
    c.push(Block(E));
    ex::open_catch(c);
    if shared != 0 {
        shared::enter(id, l, c)?;
    }
    if early {
        filters::before(id, true, l, c)?;
    }
    let (missing, init) = constructor(id, builtin("jakarta/ws/rs/NotFoundException"), "()V", l)?;
    c.extend([
        LocalGet(2),
        RefIsNull,
        If(E),
        StructNewDefault(missing),
        LocalTee(5),
        Call(init),
        LocalGet(5),
        Throw(ex::TAG),
        End,
        LocalGet(2),
        cast(chars),
        ArrayLen,
        I32Eqz,
        If(E),
    ]);
    reply(200, bytes, l, c);
    c.extend([
        End,
        LocalGet(2),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(2),
    ]);
    let get = v(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?;
    let (denied, init) = constructor(
        id,
        builtin("jakarta/ws/rs/NotAllowedException"),
        "(Ljava/lang/Throwable;[Ljava/lang/String;)V",
        l,
    )?;
    field(id, 2, 0, c);
    c.extend([
        LocalGet(2),
        get.clone(),
        LocalTee(3),
        RefIsNull,
        If(E),
        StructNewDefault(denied),
        LocalTee(5),
        NULL,
        LocalGet(2),
        lit(",", l),
        v(
            STRING,
            "split",
            "(Ljava/lang/String;)[Ljava/lang/String;",
            l,
        )?,
        Call(init),
        LocalGet(5),
        Throw(ex::TAG),
        End,
    ]);
    let inject = !injection::routes(l)?.is_empty();
    if inject {
        injection::unpack(l, c)?;
    }
    if shared & contexts::ROUTE != 0 {
        shared::matched(id, l, c)?;
    }
    bindings::negotiate(l, c)?;
    if l.classes.may_supply_spi(filters::FILTER) {
        filters::before(id, false, l, c)?;
    }
    bindings::bind_or_throw(id, l, c)?;
    field(id, 3, 0, c);
    c.extend([LocalGet(2), get]);
    let depth = if inject {
        // Construction can replace the class token with an instance.
        // Test the current receiver before using the no-argument path.
        c.push(LocalSet(4));
        let depth = injection::instantiate(l, c)?;
        c.push(LocalGet(4));
        depth
    } else {
        c.push(LocalTee(4));
        0
    };
    let class = l.classes.load_builtin(builtin(CLASS));
    l.type_test(class, c);
    c.extend([
        If(E),
        LocalGet(4),
        v(CLASS, "newInstance", OBJ, l)?,
        LocalSet(4),
        End,
    ]);
    if scoped {
        uri_info::matched(l, c);
    }
    direct::invoke(l, c)?;
    c.push(LocalSet(5));
    if contexts::events(mask) {
        events::finish(false, l, c);
    }
    if l.classes.may_use_rest_multipart() {
        bindings::wrap_parts(id, l, c)?;
    }
    c.push(Br(2));
    ex::close_catch(c);
    // Method.invoke adds one wrapper. Never unwrap a second exception
    // supplied by the application itself.
    if contexts::events(mask) {
        events::finish(true, l, c);
    }
    c.push(LocalTee(5));
    let wrapper = l.classes.load_builtin(Builtin::InvocationTargetException);
    l.type_test(wrapper, c);
    c.extend([
        If(E),
        LocalGet(5),
        v(
            "java/lang/Throwable",
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?,
        LocalSet(5),
        End,
    ]);
    mappers::dispatch(id, l, c)?;
    c.push(LocalGet(5));
    let web = "jakarta/ws/rs/WebApplicationException";
    let web_class = l.classes.load_builtin(builtin(web));
    l.type_test(web_class, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(5),
        Throw(ex::TAG),
        End,
        LocalGet(5),
        v(web, "getResponse", "()Ljakarta/ws/rs/core/Response;", l)?,
        LocalSet(5),
        End,
    ]);
    if l.classes.may_supply_spi(outgoing::FILTER) {
        outgoing::after(id, l, c)?;
    }
    c.extend([LocalGet(5), RefIsNull, If(E)]);
    reply(204, bytes, l, c);
    c.push(End);
    if writers::handles(l) {
        writers::normalize(id, l, c)?;
    }
    bindings::response(id, l, c)?;
    ex::close_catch(c);
    c.push(Drop);
    reply(500, bytes, l, c);
    if scoped {
        ex::redirect_returns(&mut c[dispatch..]);
        c.push(End);
        if shared != 0 {
            shared::leave(id, l, c)?;
        }
        filters::finish(l, c);
        c.push(Return);
    }
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        bindings::EXT,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD, // Parsed multipart body, shared by named form parameters.
        PAYLOAD, // Event sink, activated only after successful argument binding.
    ];
    locals.extend([PAYLOAD; 7]);
    locals.extend([ValType::I32, PAYLOAD]);
    if inject {
        locals.extend([PAYLOAD, ValType::I32]);
        locals.extend(vec![PAYLOAD; 3 + depth as usize]);
    }
    if l.classes.may_supply_spi(READ) || l.classes.may_supply_spi(WRITE) || scoped {
        locals.resize(locals.len().max(31), PAYLOAD);
    }
    Ok(locals)
}
fn reply<R: Read + Seek>(status: i32, bytes: u32, l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        LocalGet(6),
        RefAsNonNull,
        I32Const(status),
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(l.import(Import::RestReply)),
        I32Const(0),
        Return,
    ]);
}
