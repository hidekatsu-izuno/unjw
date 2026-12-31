//! Guest WebSocket messages, listener delivery and send completions.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::wasm::{
    archive_runtime::{Import, future, websocket as status},
    bytecode::{concurrent, exceptions, instant::static_call, nio},
};

use super::{
    Builtin, CLOSED, Class, EXTERN, Linker, NULL_REF, PAYLOAD, SOCKET, TASK, abort, cast, get,
    instance, make_exception, mark, nonnull, release, set, virtual_call,
};

pub(super) const SOCKET_LISTENER: u32 = 4;
pub(in crate::wasm::bytecode::http) const SEND_FIELDS: &[ValType] = &[EXTERN, PAYLOAD, PAYLOAD];
pub(in crate::wasm::bytecode::http) const COMPLETION_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32];
const SEND_SOCKET: u32 = TASK + 1;
const SEND_BUFFER: u32 = TASK + 2;
const BYTE_BUFFER: Builtin = Builtin::Nio(nio::Class::ByteBuffer);
const BUFFER: Builtin = Builtin::Nio(nio::Class::Buffer);
const LISTENER: Builtin = Builtin::Http(Class::WebSocketListener);
const STAGE: Builtin = Builtin::Concurrent(concurrent::Class::Stage);
const BI_CONSUMER: &str = "(Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletionStage;";
const NO_CLOSE_REPLY: i32 = -1;

pub(super) fn send<R: Read + Seek>(
    class: u32,
    kind: i32,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let control = matches!(kind, status::FRAME_PING | status::FRAME_PONG);
    let data = if control || kind == status::JAKARTA_BATCH {
        2
    } else {
        3
    };
    let task_handle = data + 1;
    let target = data + 2;
    let length = data + 3;
    let future_class = instance(Class::WebSocketSendFuture, linker);
    let bytes = linker.classes.load("[B")?;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend(get(class, SOCKET, 0));
    code.push(W::RefAsNonNull);
    match kind {
        status::JAKARTA_BATCH => code.extend([W::I32Const(0), W::ArrayNewDefault(bytes)]),
        status::FRAME_TEXT => {
            nonnull(1, linker, code);
            let text = linker.object_to_string()?;
            code.extend([
                W::LocalGet(1),
                W::Call(text),
                cast(string),
                field(string, 0),
                cast(chars),
            ]);
        }
        status::FRAME_CLOSE | status::JAKARTA_CLOSE => {
            nonnull(2, linker, code);
            code.extend([W::LocalGet(2), cast(string), field(string, 0), cast(chars)]);
        }
        status::FRAME_BINARY | status::FRAME_PING | status::FRAME_PONG => {
            nonnull(1, linker, code);
            let remaining = virtual_call(BUFFER, "remaining", "()I", linker)?;
            if control {
                code.extend([
                    W::LocalGet(1),
                    W::Call(remaining),
                    W::LocalTee(length),
                    W::I32Const(125),
                    W::I32LeU,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
            }
            let duplicate =
                virtual_call(BYTE_BUFFER, "duplicate", "()Ljava/nio/ByteBuffer;", linker)?;
            let copy = virtual_call(BYTE_BUFFER, "get", "([B)Ljava/nio/ByteBuffer;", linker)?;
            code.extend([
                W::LocalGet(1),
                W::Call(duplicate),
                W::LocalTee(data),
                W::LocalGet(data),
                W::Call(remaining),
                W::ArrayNewDefault(bytes),
                W::LocalTee(data),
                W::Call(copy),
                W::Drop,
                W::LocalGet(data),
            ]);
            if control {
                code.extend([W::Else, W::I32Const(0), W::ArrayNewDefault(bytes), W::End]);
            }
            code.push(cast(bytes));
        }
        _ => unreachable!("WebSocket send kind"),
    }
    code.extend([
        W::I32Const(kind),
        if timed {
            W::I32Const(1) // Jakarta async messages always have a final frame.
        } else if control {
            W::LocalGet(length)
        } else if matches!(
            kind,
            status::FRAME_CLOSE | status::JAKARTA_CLOSE | status::JAKARTA_BATCH
        ) {
            W::LocalGet(1)
        } else {
            W::LocalGet(2)
        },
        if timed {
            W::LocalGet(2)
        } else {
            W::I64Const(0)
        },
        W::Call(linker.import(Import::StartWebSocketWrite)),
        W::LocalSet(task_handle),
        W::StructNewDefault(future_class),
        W::LocalTee(target),
        cast(future_class),
        W::LocalGet(task_handle),
        set(future_class, TASK),
        W::LocalGet(target),
        cast(future_class),
        W::LocalGet(0),
        cast(class),
        set(future_class, SEND_SOCKET),
    ]);
    if control || kind == status::FRAME_BINARY {
        let buffer = linker.classes.load_builtin(BYTE_BUFFER);
        code.extend([
            W::LocalGet(target),
            cast(future_class),
            W::LocalGet(1),
            cast(buffer),
            set(future_class, SEND_BUFFER),
        ]);
    }
    code.extend([
        W::LocalGet(target),
        cast(future_class),
        W::LocalGet(task_handle),
        W::I32Const(1),
        W::Call(linker.import(Import::FutureWatch)),
        W::LocalGet(target),
    ]);
    let mut locals = vec![PAYLOAD, EXTERN, PAYLOAD];
    if control {
        locals.push(ValType::I32);
    }
    Ok(locals)
}

pub(super) fn activate<R: Read + Seek>(
    class: u32,
    socket: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let bytes = linker.classes.load("[B")?;
    code.extend(get(class, SOCKET, socket));
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(socket),
        cast(class),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::Call(linker.import(Import::ActivateWebSocketFrames)),
    ]);
    Ok(())
}

pub(super) fn refresh<R: Read + Seek>(
    future_class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // These locals also serve the mutually exclusive opening-handshake branch.
    const STATUS: u32 = 5;
    const TEXT: u32 = 8;
    const BUFFER_LOCAL: u32 = 9;
    const VALUE: u32 = 11;
    let send = instance(Class::WebSocketSendFuture, linker);
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(send)),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(send, TASK, 0));
    code.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::PollWebSocketWrite)),
        W::LocalSet(TEXT),
        W::LocalTee(STATUS),
        W::I32Const(status::PENDING),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    release(send, linker, code);
    code.extend([W::LocalGet(STATUS), W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(get(send, SEND_BUFFER, 0));
    code.extend([
        W::LocalTee(BUFFER_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let limit = virtual_call(BUFFER, "limit", "()I", linker)?;
    let position = virtual_call(BUFFER, "position", "(I)Ljava/nio/Buffer;", linker)?;
    code.extend([
        W::LocalGet(BUFFER_LOCAL),
        W::LocalGet(BUFFER_LOCAL),
        W::Call(limit),
        W::Call(position),
        W::Drop,
        W::End,
    ]);
    code.extend(get(send, SEND_SOCKET, 0));
    code.push(W::LocalSet(VALUE));
    mark(future_class, VALUE, future::SUCCESS, code);
    code.push(W::Else);
    for (kind, class) in [
        (status::ARGUMENT, Builtin::IllegalArgumentException),
        (status::SEND_STATE, Builtin::IllegalStateException),
        (
            status::TIMEOUT,
            Builtin::Crypto(super::crypto::Class::SocketTimeout),
        ),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        make_exception(class, TEXT, linker, code);
        code.push(W::Else);
    }
    make_exception(Builtin::IOException, TEXT, linker, code);
    code.extend([W::End, W::End, W::End, W::LocalSet(VALUE)]);
    mark(future_class, VALUE, future::FAILURE, code);
    code.extend([
        W::End,
        W::LocalGet(0),
        cast(send),
        W::RefNull(NULL_REF),
        set(send, SEND_BUFFER),
        W::LocalGet(0),
        cast(send),
        W::RefNull(NULL_REF),
        set(send, SEND_SOCKET),
        W::LocalGet(0),
        cast(future_class),
        W::Call(linker.import(Import::FutureNotify)),
        W::Return,
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn event<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const KIND: u32 = 0;
    const SOCKET_LOCAL: u32 = 1;
    const DATA: u32 = 2;
    const PARAMETER: u32 = 3;
    const STAGE_LOCAL: u32 = 4;
    const FAILURE: u32 = 5;
    const REPLY: u32 = 6;
    let socket = instance(Class::WebSocketImpl, linker);
    let completion = instance(Class::WebSocketFrameCompletion, linker);
    let chars = linker.classes.load("[C")?;
    let bytes = linker.classes.load("[B")?;
    let string = linker.runtime_string();
    let wrap = static_call(
        socket,
        BYTE_BUFFER,
        "wrap",
        "([B)Ljava/nio/ByteBuffer;",
        linker,
    )?;
    code.extend([W::I32Const(NO_CLOSE_REPLY), W::LocalSet(REPLY)]);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.push(W::Block(BlockType::Empty));
    for (kind, name, descriptor, text, has_last) in [
        (
            status::FRAME_TEXT,
            "onText",
            "(Ljava/net/http/WebSocket;Ljava/lang/CharSequence;Z)Ljava/util/concurrent/CompletionStage;",
            true,
            true,
        ),
        (
            status::FRAME_BINARY,
            "onBinary",
            "(Ljava/net/http/WebSocket;Ljava/nio/ByteBuffer;Z)Ljava/util/concurrent/CompletionStage;",
            false,
            true,
        ),
        (
            status::FRAME_PING,
            "onPing",
            "(Ljava/net/http/WebSocket;Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletionStage;",
            false,
            false,
        ),
        (
            status::FRAME_PONG,
            "onPong",
            "(Ljava/net/http/WebSocket;Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletionStage;",
            false,
            false,
        ),
    ] {
        let callback = virtual_call(LISTENER, name, descriptor, linker)?;
        code.extend([
            W::LocalGet(KIND),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(get(socket, SOCKET_LISTENER, SOCKET_LOCAL));
        code.extend([W::LocalGet(SOCKET_LOCAL), W::LocalGet(DATA)]);
        if text {
            code.extend([cast(chars), W::StructNew(string)]);
        } else {
            code.extend([cast(bytes), W::Call(wrap)]);
        }
        if has_last {
            code.push(W::LocalGet(PARAMETER));
        }
        code.extend([
            W::Call(callback),
            W::LocalSet(STAGE_LOCAL),
            W::Br(1),
            W::End,
        ]);
    }
    let close = virtual_call(
        LISTENER,
        "onClose",
        "(Ljava/net/http/WebSocket;ILjava/lang/String;)Ljava/util/concurrent/CompletionStage;",
        linker,
    )?;
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(status::FRAME_CLOSE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(socket, SOCKET_LISTENER, SOCKET_LOCAL));
    code.extend([
        W::LocalGet(SOCKET_LOCAL),
        W::LocalGet(PARAMETER),
        W::LocalTee(REPLY),
        W::LocalGet(DATA),
        cast(chars),
        W::StructNew(string),
        W::Call(close),
        W::LocalSet(STAGE_LOCAL),
        W::Br(1),
        W::End,
    ]);
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(status::FRAME_PROTOCOL),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    make_exception(Builtin::FailWebSocketException, DATA, linker, code);
    code.push(W::LocalSet(FAILURE));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ProtocolException),
        W::LocalGet(FAILURE),
        W::RefNull(NULL_REF),
        true,
    ));
    code.push(W::Else);
    make_exception(Builtin::IOException, DATA, linker, code);
    code.extend([W::End, W::Throw(exceptions::TAG), W::End]);

    let observe = virtual_call(STAGE, "whenComplete", BI_CONSUMER, linker)?;
    code.extend([
        W::LocalGet(STAGE_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    reply(socket, SOCKET_LOCAL, REPLY, linker, code);
    code.extend([
        W::Else,
        W::LocalGet(STAGE_LOCAL),
        W::LocalGet(SOCKET_LOCAL),
        cast(socket),
        W::LocalGet(REPLY),
        W::StructNew(completion),
        W::Call(observe),
        W::Drop,
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(FAILURE));
    listener_error(socket, SOCKET_LOCAL, FAILURE, linker, code)?;
    code.push(W::End);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn complete_event<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const WS: u32 = 3;
    const REPLY: u32 = 4;
    let socket = instance(Class::WebSocketImpl, linker);
    code.extend(get(class, 0, 0));
    code.push(W::LocalSet(WS));
    code.extend(get(class, 1, 0));
    code.extend([
        W::LocalSet(REPLY),
        // onClose is terminal. Its stage delays the reply even if it
        // completes exceptionally, and cannot trigger another onError.
        W::LocalGet(REPLY),
        W::I32Const(NO_CLOSE_REPLY),
        W::I32Ne,
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    reply(socket, WS, REPLY, linker, code);
    code.push(W::Else);
    listener_error(socket, WS, 2, linker, code)?;
    code.push(W::End);
    Ok(vec![PAYLOAD, ValType::I32])
}

fn reply<R: Read + Seek>(
    class: u32,
    socket: u32,
    code_local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(code_local),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(class, SOCKET, socket));
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(code_local),
        W::Call(linker.import(Import::ReplyWebSocketClose)),
        W::End,
    ]);
}

fn listener_error<R: Read + Seek>(
    class: u32,
    socket: u32,
    failure: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend(get(class, CLOSED, socket));
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    abort(class, socket, linker, code);
    let call = virtual_call(
        LISTENER,
        "onError",
        "(Ljava/net/http/WebSocket;Ljava/lang/Throwable;)V",
        linker,
    )?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend(get(class, SOCKET_LISTENER, socket));
    code.extend([
        W::LocalGet(socket),
        W::LocalGet(failure),
        W::Call(call),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::Drop, W::End, W::End]);
    Ok(())
}

fn field(class: u32, index: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: class,
        field_index: index,
    }
}
