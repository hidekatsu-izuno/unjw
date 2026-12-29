//! The event source owns the WebTarget and callback triples, never the Client.
use super::*;
pub(in crate::wasm::bytecode::rest) const FACTORY: &str =
    "jakarta/ws/rs/sse/SseEventSource$UnjwBuilder";
pub(super) const LIVE: &str = "jakarta/ws/rs/sse/SseEventSource$Unjw";
pub(super) const EVENT: &str = "jakarta/ws/rs/sse/InboundSseEvent$Unjw";
const LIST: &str = "java/util/ArrayList";
const THREAD: &str = "java/lang/Thread";
const UNIT: &str = "java/util/concurrent/TimeUnit";
const HANDLERS: u32 = 2;
const STATE_SLOT: u32 = 3;
const CURRENT: u32 = 4;
const LAST_ID: u32 = 5;
const WORKER: u32 = 6;

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match (owner, name) {
        (FACTORY, "target") => {
            nonnull_with(1, Builtin::NullPointerException, l, c);
            put(id, 0, [LocalGet(1)], c);
            c.push(LocalGet(0));
        }
        (FACTORY, "reconnectingEvery") => {
            nonnull_with(2, Builtin::NullPointerException, l, c);
            c.extend([LocalGet(1), I64Const(0), I64LtS, If(EMPTY)]);
            throw(INVALID, l, c);
            c.push(End);
            put(
                id,
                1,
                [LocalGet(2), LocalGet(1), v(UNIT, "toMillis", "(J)J", l)?],
                c,
            );
            c.push(LocalGet(0));
        }
        (FACTORY, "build") => {
            let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
            c.extend([StructNewDefault(list), LocalTee(1), Call(init)]);
            field(id, 0, 0, c);
            field(id, 1, 0, c);
            c.extend([LocalGet(1), I32Const(0), NULL, NULL, NULL, new(LIVE, l)]);
            return Ok(vec![PAYLOAD]);
        }
        (LIVE, "run") => return run(id, l, c),
        (LIVE, "register") => {
            let count = desc.matches(';').count() as u32;
            for i in 1..=count {
                nonnull_with(i, INVALID, l, c);
            }
            for i in 1..=3 {
                field(id, HANDLERS, 0, c);
                c.extend([
                    if i <= count { LocalGet(i) } else { NULL },
                    v(LIST, "add", "(Ljava/lang/Object;)Z", l)?,
                    Drop,
                ]);
            }
        }
        (LIVE, "isOpen") => open(id, c),
        (LIVE, "open") => {
            field(id, STATE_SLOT, 0, c);
            c.push(If(EMPTY));
            throw(STATE, l, c);
            c.push(End);
            let (thread, init) = constructor(id, builtin(THREAD), "(Ljava/lang/Runnable;)V", l)?;
            c.extend([
                StructNewDefault(thread),
                LocalTee(1),
                LocalGet(0),
                Call(init),
            ]);
            put(id, WORKER, [LocalGet(1)], c);
            put(id, STATE_SLOT, [I32Const(1)], c);
            c.extend([LocalGet(1), v(THREAD, "start", "()V", l)?]);
            return Ok(vec![PAYLOAD]);
        }
        (LIVE, "close") => {
            nonnull_with(2, Builtin::NullPointerException, l, c);
            put(id, STATE_SLOT, [I32Const(2)], c);
            close_response(id, l, c)?;
            field(id, WORKER, 0, c);
            c.extend([LocalTee(3), RefIsNull, If(EMPTY), I32Const(1), Return, End]);
            // Closing from onEvent cannot wait for its own callback to return.
            c.extend([
                LocalGet(3),
                Call(static_call(
                    id,
                    builtin(THREAD),
                    "currentThread",
                    "()Ljava/lang/Thread;",
                    l,
                )?),
                RefEq,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                LocalGet(1),
                v(UNIT, "timedJoin", "(Ljava/lang/Thread;J)V", l)?,
                LocalGet(3),
                v(THREAD, "isAlive", "()Z", l)?,
                I32Eqz,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        (EVENT, "getId") => field(id, 0, 0, c),
        (EVENT, "getName") => field(id, 1, 0, c),
        (EVENT, "getComment") => field(id, 2, 0, c),
        (EVENT, "readData") if desc == STR => field(id, 3, 0, c),
        (EVENT, "readData") => {
            nonnull_with(1, Builtin::NullPointerException, l, c);
            c.extend([
                literal("data", l),
                Call(static_call(
                    id,
                    builtin(part::API),
                    "withName",
                    "(Ljava/lang/String;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                    l,
                )?),
            ]);
            field(id, 3, 0, c);
            c.push(v(
                part::BUILDER_API,
                "content",
                "(Ljava/lang/Object;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                l,
            )?);
            if desc.contains("MediaType;") {
                c.extend([
                    LocalGet(2),
                    v(
                        part::BUILDER_API,
                        "mediaType",
                        "(Ljakarta/ws/rs/core/MediaType;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                        l,
                    )?,
                ]);
            } else {
                c.extend([
                    literal("text/plain;charset=UTF-8", l),
                    v(
                        part::BUILDER_API,
                        "mediaType",
                        "(Ljava/lang/String;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                        l,
                    )?,
                ]);
            }
            c.extend([
                v(
                    part::BUILDER_API,
                    "build",
                    "()Ljakarta/ws/rs/core/EntityPart;",
                    l,
                )?,
                LocalGet(1),
                v(
                    part::API,
                    "getContent",
                    if desc.contains("GenericType;") {
                        "(Ljakarta/ws/rs/core/GenericType;)Ljava/lang/Object;"
                    } else {
                        "(Ljava/lang/Class;)Ljava/lang/Object;"
                    },
                    l,
                )?,
            ]);
        }
        (EVENT, "isEmpty") => {
            field(id, 3, 0, c);
            c.push(v("java/lang/String", "isEmpty", "()Z", l)?);
        }
        (EVENT, "getReconnectDelay") => field(id, 4, 0, c),
        (EVENT, "isReconnectDelaySet") => {
            field(id, 4, 0, c);
            c.extend([I64Const(-1), I64Ne]);
        }
        _ => anyhow::bail!("unhandled SSE method {owner}.{name}{desc}"),
    }
    Ok(vec![])
}
fn open(id: u32, c: &mut Code) {
    field(id, STATE_SLOT, 0, c);
    c.extend([I32Const(1), I32Eq]);
}
fn close_response<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, CURRENT, 0, c);
    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
    field(id, CURRENT, 0, c);
    put(id, CURRENT, [NULL], c);
    c.extend([v(RESPONSE, "close", "()V", l)?, End]);
    Ok(())
}

const FAIL: &str = "jakarta/ws/rs/ProcessingException";
const WEB_ERROR: &str = "jakarta/ws/rs/WebApplicationException";
const TEXT: &str = "java/lang/String";
const INPUT: &str = "java/io/InputStream";
const LONG: &str = "java/lang/Long";
const MEDIA_DESC: &str = "()Ljakarta/ws/rs/core/MediaType;";

// Handlers are appended as triples. Snapshot the length for one dispatch,
// so a callback registering another listener cannot extend its own traversal.
fn dispatch<R: Read + Seek>(id: u32, kind: i32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, HANDLERS, 0, c);
    c.extend([
        LocalTee(8),
        v(LIST, "size", "()I", l)?,
        LocalSet(9),
        I32Const(kind),
        LocalSet(10),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(10),
        LocalGet(9),
        I32GeU,
        BrIf(1),
    ]);
    if kind == 0 {
        open(id, c);
        c.extend([I32Eqz, BrIf(1)]);
    }
    c.extend([
        LocalGet(8),
        LocalGet(10),
        v(LIST, "get", "(I)Ljava/lang/Object;", l)?,
        LocalTee(11),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(11),
    ]);
    if kind == 2 {
        c.push(v("java/lang/Runnable", "run", "()V", l)?);
    } else {
        c.extend([
            LocalGet(7),
            v(
                "java/util/function/Consumer",
                "accept",
                "(Ljava/lang/Object;)V",
                l,
            )?,
        ]);
    }
    c.extend([
        End,
        LocalGet(10),
        I32Const(3),
        I32Add,
        LocalSet(10),
        Br(0),
        End,
        End,
    ]);
    Ok(())
}

fn header<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        v(
            REQUEST,
            "header",
            "(Ljava/lang/String;Ljava/lang/Object;)Ljakarta/ws/rs/client/Invocation$Builder;",
            l,
        )?,
        LocalSet(1),
    ]);

    Ok(())
}

// 1 request, 2 response, 3 media/stream, 4 bytes, 5 records, 6 temp,
// 7 callback argument, 8..11 dispatch, 12 status/count, 13 index,
// 14 parser, 15 retry delay, 16 event size ceiling.
fn run<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    c.push(Block(EMPTY));
    exceptions::open_catch(c);
    field(id, 0, 0, c);
    c.extend([
        v(
            "jakarta/ws/rs/core/Configurable",
            "getConfiguration",
            "()Ljakarta/ws/rs/core/Configuration;",
            l,
        )?,
        literal("unjw.rest.maxEventBytes", l),
        v(
            CONFIG,
            "getProperty",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            l,
        )?,
        LocalTee(6),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(2 * 1024 * 1024),
        Else,
        LocalGet(6),
        v("java/lang/Object", "toString", STR, l)?,
        Call(static_call(
            id,
            builtin("java/lang/Integer"),
            "parseInt",
            "(Ljava/lang/String;)I",
            l,
        )?),
        End,
        LocalTee(16),
        I32Const(0),
        I32LtS,
        If(EMPTY),
    ]);
    throw(INVALID, l, c);
    c.push(End);
    let (err, init) = constructor(
        id,
        builtin(WEB_ERROR),
        "(Ljakarta/ws/rs/core/Response;)V",
        l,
    )?;
    c.extend([Block(EMPTY), Loop(EMPTY)]);
    open(id, c);
    c.extend([I32Eqz, BrIf(1)]);
    field(id, 0, 0, c);
    c.extend([
        v(
            TARGET,
            "request",
            "()Ljakarta/ws/rs/client/Invocation$Builder;",
            l,
        )?,
        LocalTee(1),
        literal("Accept", l),
        literal("text/event-stream", l),
    ]);
    header(l, c)?;
    field(id, LAST_ID, 0, c);
    c.extend([
        LocalTee(6),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(6),
        v(TEXT, "isEmpty", "()Z", l)?,
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
        literal("Last-Event-ID", l),
        LocalGet(6),
    ]);
    header(l, c)?;
    c.extend([
        End,
        End,
        LocalGet(1),
        v(
            "jakarta/ws/rs/client/SyncInvoker",
            "get",
            "()Ljakarta/ws/rs/core/Response;",
            l,
        )?,
        LocalSet(2),
    ]);
    put(id, CURRENT, [LocalGet(2)], c);
    c.extend([
        LocalGet(2),
        v(RESPONSE, "getStatus", "()I", l)?,
        LocalTee(12),
        I32Const(204),
        I32Eq,
        BrIf(1),
        LocalGet(12),
        I32Const(503),
        I32Eq,
        If(EMPTY),
        LocalGet(2),
        literal("Retry-After", l),
        v(RESPONSE, "getHeaderString", SINGLE, l)?,
        LocalTee(6),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(6),
        cast(l.runtime_string()),
        Call(l.import(crate::wasm::archive_runtime::Import::RestRetry)),
        LocalTee(15),
        I64Const(0),
        I64GeS,
        If(EMPTY),
    ]);
    retry(id, 3, l, c)?;
    c.extend([
        End,
        End,
        End,
        LocalGet(12),
        I32Const(200),
        I32Eq,
        If(EMPTY),
        LocalGet(2),
        v(RESPONSE, "getMediaType", MEDIA_DESC, l)?,
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
    ]);
    for (getter, expected) in [("getType", "text"), ("getSubtype", "event-stream")] {
        c.extend([
            LocalGet(3),
            v(MEDIA, getter, STR, l)?,
            literal(expected, l),
            v(TEXT, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?,
        ]);
    }
    c.extend([I32And, If(EMPTY)]);
    receive(id, l, c)?;
    c.extend([LocalGet(12), I32Const(-2), I32Eq, If(EMPTY)]);
    field(id, 1, 0, c);
    c.push(LocalSet(15));
    retry(id, 4, l, c)?;
    c.extend([
        End,
        Br(4),
        End,
        End,
        End,
        StructNewDefault(err),
        LocalTee(7),
        LocalGet(2),
        Call(init),
        LocalGet(7),
        Throw(exceptions::TAG),
        End,
        End,
        NULL,
        LocalSet(7),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([LocalSet(7), End]);
    open(id, c);
    c.extend([LocalGet(7), RefIsNull, I32Eqz, I32And, If(EMPTY)]);
    put(id, STATE_SLOT, [I32Const(2)], c);
    dispatch(id, 1, l, c)?;
    close_response(id, l, c)?;
    c.push(Return);
    c.push(End);
    put(id, STATE_SLOT, [I32Const(2)], c);
    close_response(id, l, c)?;
    dispatch(id, 2, l, c)?;
    let mut locals = vec![PAYLOAD; 8];
    locals.extend([
        ValType::I32, // handler count
        ValType::I32, // handler index
        PAYLOAD,      // handler
        ValType::I32,
        ValType::I32,
        ValType::Ref(wasm_encoder::RefType::EXTERNREF),
        ValType::I64,
        ValType::I32,
        ValType::I64,
        ValType::I32, // event limit exceeded
        PAYLOAD,      // reusable empty record array
    ]);
    Ok(locals)
}

fn receive<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    let input = l.classes.load_builtin(Builtin::InputStream);
    c.extend([
        LocalGet(2),
        Call(l.class_mirror(input).1),
        v(
            RESPONSE,
            "readEntity",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?,
        LocalSet(3),
        I32Const(8192),
        ArrayNewDefault(bytes),
        LocalSet(4),
        I32Const(0),
        ArrayNewDefault(arr),
        LocalSet(19),
        RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
        LocalSet(14),
        Block(EMPTY),
        Loop(EMPTY),
    ]);
    open(id, c);
    c.extend([I32Eqz, BrIf(1)]);
    if l.classes.target_release() < 11 {
        use crate::wasm::{archive_runtime as abi, bytecode::http};
        let stream = l
            .classes
            .load_builtin(Builtin::Http(http::Class::IncomingStream));
        c.push(LocalGet(3));
        l.type_test(stream, c);
        c.push(If(EMPTY));
        field(stream, 0, 3, c);
        c.extend([
            I32Const(abi::HTTP_BODY_WAIT_SLICE),
            Call(l.import(abi::Import::HttpBodyControl)),
            I32Eqz,
            If(EMPTY),
            I64Const(1),
            Call(static_call(id, builtin(THREAD), "sleep", "(J)V", l)?),
            Br(2),
            End,
            End,
        ]);
    }
    c.push(Block(EMPTY));
    exceptions::open_catch(c);
    c.extend([
        LocalGet(3),
        LocalGet(4),
        v(INPUT, "read", "([B)I", l)?,
        LocalSet(12),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(LocalTee(6));
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    c.extend([
        If(EMPTY),
        I32Const(-2),
        LocalSet(12),
        Else,
        LocalGet(6),
        Throw(exceptions::TAG),
        End,
        End,
        LocalGet(12),
        I32Const(0),
        I32LtS,
        BrIf(1),
        LocalGet(14),
        LocalGet(4),
        cast(bytes),
        LocalGet(12),
        LocalGet(16),
        literal("", l),
        cast(l.runtime_string()),
        LocalGet(19),
        cast(arr),
        Call(l.import(crate::wasm::archive_runtime::Import::RestEvents)),
        LocalSet(18),
        LocalSet(5),
        LocalSet(14),
    ]);
    c.extend([
        I32Const(0),
        LocalSet(13),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(13),
        LocalGet(5),
        cast(arr),
        ArrayLen,
        I32GeU,
        BrIf(1),
    ]);
    let item = |offset: i32, c: &mut Code| {
        c.extend([
            LocalGet(5),
            cast(arr),
            LocalGet(13),
            I32Const(offset),
            I32Add,
            ArrayGet(arr),
        ])
    };
    item(0, c);
    c.extend([LocalTee(6), RefIsNull, I32Eqz, If(EMPTY)]);
    put(id, LAST_ID, [LocalGet(6)], c);
    c.push(End);
    item(4, c);
    c.extend([
        LocalTee(6),
        RefIsNull,
        If(EMPTY),
        I64Const(-1),
        LocalSet(15),
        Else,
        LocalGet(6),
        Call(static_call(
            id,
            builtin(LONG),
            "parseLong",
            "(Ljava/lang/String;)J",
            l,
        )?),
        LocalSet(15),
    ]);
    put(id, 1, [LocalGet(15)], c);
    c.push(End);
    item(3, c);
    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
    field(id, LAST_ID, 0, c);
    for i in 1..=3 {
        item(i, c);
    }
    c.extend([LocalGet(15), new(EVENT, l), LocalSet(7)]);
    dispatch(id, 0, l, c)?;
    c.extend([
        End,
        LocalGet(13),
        I32Const(5),
        I32Add,
        LocalSet(13),
        Br(0),
        End,
        End,
        // A subsequent read may block indefinitely. Do not retain the
        // previous batch or callback argument while waiting for it.
        NULL,
        LocalSet(5),
        NULL,
        LocalSet(6),
        NULL,
        LocalSet(7),
        LocalGet(18),
        If(EMPTY),
    ]);
    throw(builtin(FAIL), l, c);
    c.extend([End, Br(0), End, End]);
    Ok(())
}

// Yield between attempts, checking close() even during a long Retry-After.
fn retry<R: Read + Seek>(id: u32, depth: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    close_response(id, l, c)?;
    c.extend([Block(EMPTY), Loop(EMPTY)]);
    open(id, c);
    c.extend([
        I32Eqz,
        BrIf(1),
        LocalGet(15),
        I64Eqz,
        BrIf(1),
        LocalGet(15),
        I64Const(50),
        I64LtS,
        If(BlockType::Result(ValType::I64)),
        LocalGet(15),
        Else,
        I64Const(50),
        End,
        LocalTee(17),
        Call(static_call(id, builtin(THREAD), "sleep", "(J)V", l)?),
        LocalGet(15),
        LocalGet(17),
        I64Sub,
        LocalSet(15),
        Br(0),
        End,
        End,
        Br(depth),
    ]);
    Ok(())
}
