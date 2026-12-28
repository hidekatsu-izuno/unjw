//! A local call has independent request and response handle tables. All
//! reference arguments share one stream so aliases span parameter boundaries.
use super::*;
use crate::wasm::bytecode::collections::{Class as Collection, constructor};
use wasm_encoder::HeapType;

const OUT: Builtin = Builtin::ObjectOutputStream;
const IN: Builtin = Builtin::ObjectInputStream;
const BUFFER: Builtin = Builtin::Document(documents::Class::ByteArrayOutput);

// RemoteRef.invoke locals. Slot 5 first holds the target, then the result.
const RESULT: u32 = 5;
pub(super) const STREAM: u32 = 6;
pub(super) const BUF: u32 = 7;
const VALUE: u32 = 8;
const TMP: u32 = 9;
const TYPES: u32 = 10;
const ARGS: u32 = 11;
const INDEX: u32 = 12;
pub(super) const EXCEPTIONAL: u32 = 13;
pub(super) const CALLER: u32 = 14;
pub(super) const LOCALS: &[ValType] = &[
    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I32, I32, PAYLOAD,
];

fn wrap<R: Read + Seek>(
    class: u32,
    kind: Builtin,
    message: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = constructor(
        class,
        kind,
        if kind == builtin(ServerError) {
            ERROR
        } else {
            NESTED
        },
        l,
    )?;
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(TMP),
        W::Call(word(message, l)),
        W::LocalGet(VALUE),
        W::Call(init),
        W::LocalGet(TMP),
        W::LocalSet(VALUE),
    ]);
    Ok(())
}

// Traverse causes and suppressed exceptions by identity. Both edges can
// form cycles, and a deep exception graph must not consume the call stack.
fn suppress_traces<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    const SEEN: Builtin = Builtin::Collections(Collection::IdentityHashMap);
    let (map, init) = constructor(class, SEEN, EMPTY, l)?;
    const QUEUE: Builtin = Builtin::Collections(Collection::ArrayDeque);
    let (queue, init_queue) = constructor(class, QUEUE, EMPTY, l)?;
    let add = virtual_call(QUEUE, "add", "(Ljava/lang/Object;)Z", l)?;
    let suppressed = l.classes.load("[Ljava/lang/Throwable;")?;
    let array = l.enable_stack_traces()?.array;
    server::flag(server::SUPPRESS, l, c)?;
    c.extend([
        W::If(BlockType::Empty),
        W::StructNewDefault(map),
        W::LocalTee(BUF),
        W::Call(init),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::LocalSet(STREAM),
        W::StructNewDefault(queue),
        W::LocalTee(TYPES),
        W::Call(init_queue),
        W::LocalGet(TYPES),
        W::LocalGet(VALUE),
        W::Call(add),
        W::Drop,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(TYPES),
        W::Call(virtual_call(QUEUE, "poll", "()Ljava/lang/Object;", l)?),
        W::LocalTee(TMP),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(BUF),
        W::LocalGet(TMP),
        W::LocalGet(TMP),
        W::Call(virtual_call(
            SEEN,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(TMP),
        W::LocalGet(STREAM),
        W::Call(virtual_call(
            Builtin::Throwable,
            "setStackTrace",
            "([Ljava/lang/StackTraceElement;)V",
            l,
        )?),
        W::LocalGet(TMP),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        W::LocalTee(ARGS),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TYPES),
        W::LocalGet(ARGS),
        W::Call(add),
        W::Drop,
        W::End,
        W::LocalGet(TMP),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getSuppressed",
            "()[Ljava/lang/Throwable;",
            l,
        )?),
        W::LocalSet(ARGS),
    ]);
    start_loop(suppressed, c);
    c.extend([
        W::LocalGet(TYPES),
        W::LocalGet(ARGS),
        cast(suppressed),
        W::LocalGet(INDEX),
        W::ArrayGet(suppressed),
        W::Call(add),
        W::Drop,
    ]);
    next(c);
    c.extend([
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}

// Handle failures from a reflective target or skeleton dispatch.
pub(super) fn server_failure<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalSet(VALUE), W::Block(BlockType::Empty)]);
    for (source, kind, message) in [
        (
            Builtin::Error,
            ServerError,
            "Error occurred in server thread",
        ),
        (
            builtin(RemoteException),
            ServerException,
            "RemoteException occurred in server thread",
        ),
    ] {
        c.extend([
            W::LocalGet(VALUE),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(source))),
            W::If(BlockType::Empty),
        ]);
        wrap(class, builtin(kind), message, l, c)?;
        // The invocation adapter has unwound. A wrapper constructed here
        // sees only client frames, which receive_exception appends later.
        // The original exception retains the target's stack as its cause.
        c.extend([
            W::LocalGet(VALUE),
            W::I32Const(0),
            W::ArrayNewDefault(l.enable_stack_traces()?.array),
            W::Call(virtual_call(
                Builtin::Throwable,
                "setStackTrace",
                "([Ljava/lang/StackTraceElement;)V",
                l,
            )?),
            W::Br(1),
            W::End,
        ]);
    }
    c.push(W::End);
    suppress_traces(class, l, c)?;
    c.extend([
        W::LocalGet(VALUE),
        W::LocalSet(RESULT),
        W::I32Const(1),
        W::LocalSet(EXCEPTIONAL),
    ]);
    Ok(())
}

pub(super) fn finish<R: Read + Seek>(
    class: u32,
    args: bool,
    writing: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(VALUE),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::IOException),
        )),
    ]);
    if !writing {
        c.extend([
            W::LocalGet(VALUE),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::ClassNotFoundException),
            )),
            W::I32Or,
        ]);
    }
    c.push(W::If(BlockType::Empty));
    if args && writing {
        wrap(
            class,
            builtin(MarshalException),
            "error marshalling arguments",
            l,
            c,
        )?;
    } else if args {
        wrap(
            class,
            builtin(UnmarshalException),
            "error unmarshalling arguments",
            l,
            c,
        )?;
        wrap(
            class,
            builtin(ServerException),
            "RemoteException occurred in server thread",
            l,
            c,
        )?;
    } else {
        // A successful response header has already been sent. The client
        // observes the fatal exception record in the return stream.
        if writing {
            wrap(
                class,
                Builtin::IoException(exceptions::io::Class::WriteAborted),
                "writing aborted",
                l,
                c,
            )?;
        }
        c.extend([W::LocalGet(EXCEPTIONAL), W::If(BlockType::Empty)]);
        wrap(
            class,
            builtin(UnmarshalException),
            "Error unmarshaling return",
            l,
            c,
        )?;
        c.push(W::Else);
        wrap(
            class,
            builtin(UnmarshalException),
            "error unmarshalling return",
            l,
            c,
        )?;
        c.push(W::End);
    }
    c.extend([
        W::End,
        W::LocalGet(VALUE),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

fn start_loop(array: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(ARGS),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
}
fn next(c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

pub(super) fn copy<R: Read + Seek>(
    class: u32,
    args: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = l.classes.reference_array().unwrap();
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let primitive = virtual_call(Builtin::Class, "isPrimitive", "()Z", l)?;
    // Both paths cross the client/server boundary, even without a stream.
    c.extend([W::Block(BlockType::Empty), W::Block(BlockType::Empty)]);
    if args {
        c.extend([
            W::LocalGet(3),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::Method,
                "getParameterTypes",
                "()[Ljava/lang/Class;",
                l,
            )?),
            W::LocalSet(TYPES),
            W::LocalGet(3),
            cast(array),
            W::ArrayLen,
            W::ArrayNewDefault(objects),
            W::LocalSet(ARGS),
        ]);
    } else {
        c.extend([
            W::LocalGet(RESULT),
            W::LocalSet(VALUE),
            // A thrown exception is a reference even for void and primitive methods.
            W::LocalGet(EXCEPTIONAL),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(VALUE),
            W::RefIsNull,
            W::BrIf(1),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::Method,
                "getReturnType",
                "()Ljava/lang/Class;",
                l,
            )?),
            W::Call(primitive),
            W::BrIf(1),
        ]);
        c.push(W::End);
    }
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    output(class, false, l, c)?;
    if args {
        start_loop(array, c);
        c.extend([
            W::LocalGet(3),
            cast(array),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
            W::LocalSet(VALUE),
            W::LocalGet(TYPES),
            cast(array),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
            W::Call(primitive),
        ]);
        // Only boxed primitive parameters bypass the stream.
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(ARGS),
            cast(array),
            W::LocalGet(INDEX),
            W::LocalGet(VALUE),
            W::ArraySet(array),
            W::Else,
        ]);
    }
    c.extend([
        W::LocalGet(STREAM),
        W::LocalGet(VALUE),
        W::Call(virtual_call(
            OUT,
            "writeObject",
            "(Ljava/lang/Object;)V",
            l,
        )?),
    ]);
    if args {
        c.push(W::End);
        next(c);
    }
    flush(l, c)?;
    finish(class, args, true, l, c)?;
    server::switch_host(args, l, c)?;

    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    input(class, args, l, c)?;
    if args {
        start_loop(array, c);
        c.extend([
            W::LocalGet(ARGS),
            cast(array),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(ARGS),
            cast(array),
            W::LocalGet(INDEX),
        ]);
    }
    c.extend([
        W::LocalGet(STREAM),
        W::Call(virtual_call(IN, "readObject", "()Ljava/lang/Object;", l)?),
    ]);
    if args {
        c.extend([W::ArraySet(array), W::End]);
        next(c);
        c.extend([W::LocalGet(ARGS), W::LocalSet(3)]);
    } else {
        c.push(W::LocalSet(RESULT));
    }
    finish(class, args, false, l, c)?;
    c.extend([W::Br(1), W::End]);
    server::switch_host(args, l, c)?;
    c.push(W::End);
    Ok(())
}

// StreamRemoteCall appends the client's stack only to the top-level
// exception. The server adapter stops capture before it sees caller frames.
pub(super) fn receive_exception<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let layout = l.enable_stack_traces()?;
    let array = l.classes.reference_array().unwrap();
    c.extend([
        W::LocalGet(RESULT),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::Exception),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // readResolve may have replaced the exception with a different value.
    unicast::fail(
        class,
        UnmarshalException,
        "Return type not Exception",
        TMP,
        l,
        c,
    )?;
    c.extend([
        W::End,
        W::LocalGet(RESULT),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getStackTrace",
            "()[Ljava/lang/StackTraceElement;",
            l,
        )?),
        W::LocalTee(BUF),
        cast(array),
        W::ArrayLen,
        W::LocalSet(INDEX),
    ]);
    layout.capture(c);
    c.extend([
        W::LocalTee(STREAM),
        cast(array),
        W::ArrayLen,
        W::LocalGet(INDEX),
        W::I32Add,
        W::ArrayNewDefault(layout.array),
        W::LocalSet(TMP),
    ]);
    for (source, offset) in [(BUF, W::I32Const(0)), (STREAM, W::LocalGet(INDEX))] {
        c.extend([
            W::LocalGet(TMP),
            cast(array),
            offset,
            W::LocalGet(source),
            cast(array),
            W::I32Const(0),
            W::LocalGet(source),
            cast(array),
            W::ArrayLen,
            W::ArrayCopy {
                array_type_index_dst: array,
                array_type_index_src: array,
            },
        ]);
    }
    c.extend([
        W::LocalGet(RESULT),
        W::LocalGet(TMP),
        W::Call(virtual_call(
            Builtin::Throwable,
            "setStackTrace",
            "([Ljava/lang/StackTraceElement;)V",
            l,
        )?),
    ]);
    Ok(())
}

pub(super) fn output<R: Read + Seek>(
    class: u32,
    network: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    open_output(class, network, STREAM, BUF, l, c)
}

pub(super) fn open_output<R: Read + Seek>(
    class: u32,
    network: bool,
    stream: u32,
    buf: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (buffer, init) = constructor(class, BUFFER, EMPTY, l)?;
    let (_, open) = constructor(class, OUT, "(Ljava/io/OutputStream;)V", l)?;
    let out = l.builtin_instance(builtin(if network { NetworkOutput } else { CallOutput }));
    c.extend([
        W::StructNewDefault(buffer),
        W::LocalTee(buf),
        W::Call(init),
        W::StructNewDefault(out),
        W::LocalTee(stream),
        W::LocalGet(buf),
        W::Call(open),
    ]);
    if !network {
        streams::enable_output(out, stream, c);
    }
    Ok(())
}

pub(super) fn flush<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    finish_output(STREAM, BUF, l, c)
}

pub(super) fn finish_output<R: Read + Seek>(
    stream: u32,
    buf: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(stream),
        W::Call(virtual_call(OUT, "flush", EMPTY, l)?),
        W::LocalGet(buf),
        W::Call(virtual_call(BUFFER, "toByteArray", "()[B", l)?),
        W::LocalSet(buf),
    ]);
    Ok(())
}

pub(super) fn input<R: Read + Seek>(
    class: u32,
    args: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let out = l.builtin_instance(builtin(CallOutput));
    let stream = l.builtin_instance(builtin(CallInput));
    c.extend([W::LocalGet(STREAM), W::LocalSet(VALUE)]);
    open_input(class, stream, l, c)?;
    streams::enable_input(stream, STREAM, out, VALUE, c);
    if args {
        if l.classes.target_release() >= 9 {
            field(class, local_ref::FILTER, 0, c);
            c.extend([
                W::LocalTee(TMP),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(STREAM),
                W::LocalGet(TMP),
                W::Call(virtual_call(
                    IN,
                    "setObjectInputFilter",
                    "(Ljava/io/ObjectInputFilter;)V",
                    l,
                )?),
                W::End,
            ]);
        }
    }
    Ok(())
}

// Network responses use a plain ObjectInputStream. The private call-token
// resolver and its side table only belong to an in-process invocation.
pub(super) fn open_input<R: Read + Seek>(
    class: u32,
    stream: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    open_input_at(class, stream, BUF, TMP, STREAM, l, c)
}

pub(super) fn open_input_at<R: Read + Seek>(
    class: u32,
    stream: u32,
    buf: u32,
    tmp: u32,
    result: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (input, init) = constructor(class, Builtin::ByteArrayInputStream, "([B)V", l)?;
    let (_, open) = constructor(class, IN, "(Ljava/io/InputStream;)V", l)?;
    c.extend([
        W::StructNewDefault(input),
        W::LocalTee(tmp),
        W::LocalGet(buf),
        W::Call(init),
        W::StructNewDefault(stream),
        W::LocalTee(result),
        W::LocalGet(tmp),
        W::Call(open),
    ]);
    Ok(())
}
