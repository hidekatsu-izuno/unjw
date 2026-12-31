//! Synchronous and asynchronous remote endpoints.
use super::*;
pub(in crate::wasm::bytecode::websocket) fn send<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let signature = match name {
        "getSendStream" | "getSendWriter" => {
            return stream::create(class, name == "getSendWriter", l, c);
        }
        "sendObject" => return send_object(class, desc, l, c),
        "getSendTimeout" => {
            field(class, 1, 0, c);
            return Ok(vec![]);
        }
        "setSendTimeout" => {
            set(class, 1, LocalGet(1), c);
            return Ok(vec![]);
        }
        "sendText" => "(Ljava/lang/CharSequence;Z)Ljava/util/concurrent/CompletableFuture;",
        "sendBinary" => "(Ljava/nio/ByteBuffer;Z)Ljava/util/concurrent/CompletableFuture;",
        "sendPing" | "sendPong" => {
            "(Ljava/nio/ByteBuffer;)Ljava/util/concurrent/CompletableFuture;"
        }
        "getBatchingAllowed" | "setBatchingAllowed" | "flushBatch" => {
            return batch(class, name, l, c);
        }
        _ => {
            unsupported(name, l, c);
            return Ok(vec![]);
        }
    };
    nonnull(1, l, c);
    let callback = desc.contains("Ljakarta/websocket/SendHandler;");
    let future = desc.ends_with(")Ljava/util/concurrent/Future;");
    if callback {
        nonnull(2, l, c);
    }
    let partial = desc.ends_with(";Z)V");
    let kind = if name == "sendText" { 1 } else { 2 };
    if matches!(name, "sendText" | "sendBinary") {
        stream::available(class, if partial { kind } else { 0 }, l, c);
    }
    field(class, 0, 0, c);
    let session = l.classes.load_builtin(B(ClientSession));
    c.extend([
        cast(session),
        StructGet {
            struct_type_index: session,
            field_index: CONNECTION,
        },
        LocalGet(1),
    ]);
    if callback || future {
        let (method, timed) = if name == "sendText" {
            (
                "unjwJakartaText",
                "(Ljava/lang/String;J)Ljava/util/concurrent/CompletableFuture;",
            )
        } else {
            (
                "unjwJakartaBinary",
                "(Ljava/nio/ByteBuffer;J)Ljava/util/concurrent/CompletableFuture;",
            )
        };
        field(class, 1, 0, c);
        c.push(Call(virtual_call(
            Builtin::Http(Http::WebSocketImpl),
            method,
            timed,
            l,
        )?));
    } else {
        if matches!(name, "sendText" | "sendBinary") {
            c.push(if partial { LocalGet(2) } else { I32Const(1) });
        }
        c.push(Call(virtual_call(SOCKET, name, signature, l)?));
    }
    if callback {
        field(class, 0, 0, c);
        c.extend([
            LocalGet(2),
            StructNew(l.builtin_instance(B(SendCompletion))),
            Call(virtual_call(
                FUTURE,
                "whenComplete",
                "(Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletableFuture;",
                l,
            )?),
            Drop,
        ]);
        return Ok(vec![]);
    }
    if future {
        // HTTP completes with the socket, Jakarta exposes Future<Void>.
        c.extend([
            StructNewDefault(l.builtin_instance(B(VoidResult))),
            Call(virtual_call(
                FUTURE,
                "thenApply",
                "(Ljava/util/function/Function;)Ljava/util/concurrent/CompletableFuture;",
                l,
            )?),
        ]);
        return Ok(vec![]);
    }
    wait(if partial { 3 } else { 2 }, l, c)?;
    c.push(Drop);
    if partial {
        stream::reserve(class, 0, kind, true, l, c);
    }
    Ok(vec![PAYLOAD])
}

// Route built-in encodings through the same Basic and Async methods as
// explicitly typed sends. A custom object must never fall back to toString().
fn send_object<R: Read + Seek>(
    class: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::boxing::Primitive;
    let callback = desc.contains("Ljakarta/websocket/SendHandler;");
    let future = desc.ends_with(")Ljava/util/concurrent/Future;");
    let sender = B(if callback || future {
        RemoteEndpointAsync
    } else {
        RemoteEndpointBasic
    });
    nonnull(1, l, c);
    if callback {
        nonnull(2, l, c);
    }
    let tmp = if callback { 3 } else { 2 };
    if !index::plans(l).encoders.is_empty() {
        // Only catch encoding errors. A failure in the application's send
        // handler must never cause a second invocation of that handler.
        if callback || future {
            c.push(Block(E));
            exceptions::open_catch(c);
        }
        field(class, 0, 0, c);
        c.extend([
            LocalGet(1),
            Call(session_call(
                "encodeObject",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            LocalSet(1),
        ]);
        if callback || future {
            c.push(Br(2));
            exceptions::close_catch(c);
            c.push(LocalSet(tmp));
            failure(tmp, callback, future, class, l, c)?;
            c.extend([Return, End]);
        }
    }
    let bytes = l.classes.load("[B")?;
    for (binary, method, argument) in [
        (true, "sendBinary", "Ljava/nio/ByteBuffer;"),
        (false, "sendText", "Ljava/lang/String;"),
    ] {
        if binary {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(bytes)),
                If(E),
                LocalGet(1),
                Call(static_call(
                    class,
                    BYTES,
                    "wrap",
                    "([B)Ljava/nio/ByteBuffer;",
                    l,
                )?),
                LocalSet(1),
                End,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(BYTES))),
            ]);
        } else {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.runtime_string())),
            ]);
            for primitive in Primitive::VALUES {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load_builtin(Builtin::Wrapper(primitive)),
                    )),
                    I32Or,
                ]);
            }
        }
        c.extend([If(E), LocalGet(0), LocalGet(1)]);
        if !binary {
            c.push(Call(l.object_to_string()?));
        }
        if callback {
            c.push(LocalGet(2));
        }
        let signature = desc.replacen("Ljava/lang/Object;", argument, 1);
        c.extend([
            Call(virtual_call(sender, method, &signature, l)?),
            Return,
            End,
        ]);
    }
    let (ty, init) = constructor(
        class,
        B(EncodeException),
        "(Ljava/lang/Object;Ljava/lang/String;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(tmp),
        LocalGet(1),
        Call(concat::word("No WebSocket encoder for object", l)),
        Call(init),
    ]);
    failure(tmp, callback, future, class, l, c)?;
    Ok(vec![PAYLOAD])
}

fn failure<R: Read + Seek>(
    tmp: u32,
    callback: bool,
    future: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if callback {
        c.push(LocalGet(2));
        field(class, 0, 0, c);
        c.extend([
            LocalGet(tmp),
            I32Const(0),
            StructNew(l.builtin_instance(B(SendResult))),
            Call(virtual_call(
                B(SendHandler),
                "onResult",
                "(Ljakarta/websocket/SendResult;)V",
                l,
            )?),
        ]);
    } else if future {
        c.extend([
            LocalGet(tmp),
            Call(static_call(
                class,
                FUTURE,
                "failedFuture",
                "(Ljava/lang/Throwable;)Ljava/util/concurrent/CompletableFuture;",
                l,
            )?),
        ]);
    } else {
        c.extend([LocalGet(tmp), Throw(exceptions::TAG)]);
    }
    Ok(())
}

// One setting per connection, shared by Basic and Async. The host changes
// mode in the writer queue, after earlier sends and before later ones.
fn batch<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    use crate::wasm::archive_runtime::websocket::BATCH_FLUSH;
    let session = l.classes.load_builtin(B(ClientSession));
    field(class, 0, 0, c);
    c.extend([
        cast(session),
        StructGet {
            struct_type_index: session,
            field_index: BATCHING,
        },
    ]);
    if name == "getBatchingAllowed" {
        return Ok(vec![]);
    }
    let flush = name == "flushBatch";
    if flush {
        c.push(I32Eqz);
    } else {
        c.extend([LocalGet(1), I32Eq]);
    }
    c.extend([If(E), Return, End]);
    field(class, 0, 0, c);
    c.extend([
        cast(session),
        StructGet {
            struct_type_index: session,
            field_index: CONNECTION,
        },
        if flush {
            I32Const(BATCH_FLUSH)
        } else {
            LocalGet(1)
        },
        Call(virtual_call(
            Builtin::Http(Http::WebSocketImpl),
            "unjwJakartaBatch",
            "(I)Ljava/util/concurrent/CompletableFuture;",
            l,
        )?),
    ]);
    wait(if flush { 1 } else { 2 }, l, c)?;
    c.push(Drop);
    if !flush {
        field(class, 0, 0, c);
        c.extend([cast(session), LocalGet(1), put(session, BATCHING)]);
    }
    Ok(vec![PAYLOAD])
}
