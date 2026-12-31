//! Listener callbacks and bounded fragment assembly.
use super::*;
pub(in crate::wasm::bytecode::websocket) fn listen<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if name == "onOpen" {
        return Ok(vec![]);
    }
    let session = l.builtin_instance(B(ClientSession));
    let local = if matches!(name, "onError" | "onPong") {
        3
    } else {
        4
    };
    field(class, 0, 0, c);
    c.push(LocalSet(local));
    let cleanup = matches!(name, "onClose" | "onError");
    if cleanup {
        field(session, ENDPOINT, local, c);
        c.extend([RefIsNull, If(E)]);
        if name == "onClose" {
            c.push(RefNull(NULL_REF));
        }
        c.extend([Return, End]);
        if name == "onClose" {
            c.push(Block(E));
            exceptions::open_catch(c);
        }
    }
    match name {
        "onPong" => {
            field(session, PONG_HANDLER, local, c);
            c.extend([
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                Call(virtual_call(BUFFER, "remaining", "()I", l)?),
                I64ExtendI32U,
                LocalSet(9),
                I32Const(0),
            ]);
            annotation_limit(false, l, c)?;
            c.push(If(E));
            too_large(l, c)?;
            c.extend([
                End,
                LocalGet(5),
                LocalGet(2),
                StructNew(l.builtin_instance(B(PongData))),
                Call(virtual_call(
                    B(MessageHandlerWhole),
                    "onMessage",
                    "(Ljava/lang/Object;)V",
                    l,
                )?),
                End,
                LocalGet(1),
                I64Const(1),
                Call(virtual_call(SOCKET, "request", "(J)V", l)?),
                RefNull(NULL_REF),
            ]);
            return Ok(vec![
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
            ]);
        }
        "onError" => {
            // The HTTP listener receives onError only after a terminal abort.
            // WSC 2.1.5-1 requires onClose even if Endpoint.onError throws.
            // Reuse normal close delivery and teardown. 1006 is local only.
            // Recoverable codec errors call reportFailure directly.
            c.extend([
                LocalGet(local),
                LocalGet(2),
                Call(reporter(l)?),
                LocalGet(0),
                LocalGet(1),
            ]);
            abnormal_close("WebSocket transport failure", l, c)?;
            return Ok(vec![PAYLOAD]);
        }
        "onClose" => {
            field(session, ENDPOINT, local, c);
            c.extend([
                LocalGet(local),
                LocalGet(2),
                Call(static_call(
                    class,
                    B(CloseReasonCloseCodes),
                    "getCloseCode",
                    "(I)Ljakarta/websocket/CloseReason$CloseCode;",
                    l,
                )?),
                LocalGet(3),
                StructNew(l.builtin_instance(B(CloseReason))),
                Call(virtual_call(
                    B(Endpoint),
                    "onClose",
                    "(Ljakarta/websocket/Session;Ljakarta/websocket/CloseReason;)V",
                    l,
                )?),
            ]);
        }
        "onText" | "onBinary" => {
            let text = name == "onText";
            select_handler(session, text, c);
            c.extend([LocalGet(5), RefIsNull, I32Eqz, If(E), LocalGet(MODE)]);
            c.extend([I32Const(PARTIAL_DELIVERY), I32Eq, If(E), LocalGet(5)]);
            frame_data(text, l, c)?;
            c.extend([
                LocalGet(3),
                Call(virtual_call(
                    B(MessageHandlerPartial),
                    "onMessage",
                    "(Ljava/lang/Object;Z)V",
                    l,
                )?),
                Else,
            ]);
            whole(class, session, text, l, c)?;
            c.extend([
                End,
                End,
                LocalGet(1),
                I64Const(1),
                Call(virtual_call(SOCKET, "request", "(J)V", l)?),
                RefNull(NULL_REF),
            ]);
            return Ok(vec![
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I64,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
            ]);
        }
        _ => unreachable!(),
    }
    if name == "onClose" {
        c.push(Br(2));
        exceptions::close_catch(c);
        // Local 3 held the close reason and can now hold the failure.
        c.extend([
            LocalSet(3),
            LocalGet(local),
            LocalGet(3),
            Call(reporter(l)?),
            End,
        ]);
        open::finish(local, l, c)?;
        c.push(RefNull(NULL_REF));
    }
    Ok(vec![PAYLOAD])
}

// The caller supplies the listener and its socket. Use the same endpoint
// notification, exception handling and final cleanup as a peer close.
pub(super) fn abnormal_close<R: Read + Seek>(
    reason: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        I32Const(1006),
        Call(concat::word(reason, l)),
        Call(virtual_call(
            Builtin::Http(Http::WebSocketListener),
            "onClose",
            "(Ljava/net/http/WebSocket;ILjava/lang/String;)Ljava/util/concurrent/CompletionStage;",
            l,
        )?),
        Drop,
    ]);
    Ok(())
}

pub(super) fn reporter<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    session_call(
        "reportFailure",
        "(Ljava/lang/Throwable;)V",
        l,
    )
}

// A failing onError must not trigger another onError or prevent cleanup.
pub(super) fn report<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(class, ENDPOINT, 0, c);
    c.extend([LocalTee(2), RefIsNull, If(E), Return, End]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(2),
        LocalGet(0),
        LocalGet(1),
        Call(virtual_call(
            B(Endpoint),
            "onError",
            "(Ljakarta/websocket/Session;Ljava/lang/Throwable;)V",
            l,
        )?),
        Return,
    ]);
    exceptions::close_catch(c);
    c.push(LocalSet(2));
    diagnostic(2, "WebSocket onError failed: ", l, c)?;
    Ok(vec![PAYLOAD])
}

const MODE: u32 = 12;
pub(super) const TARGET: u32 = 13;
const ARRAY: u32 = 14;

// Session.removeMessageHandler changes the next message only. Snapshot
// before invoking a partial handler, which may unregister itself. Release
// the snapshot before the final callback, including a reentrant receive.
fn select_handler(session: u32, text: bool, c: &mut Code) {
    let (handler, delivery, target) = if text {
        (TEXT_HANDLER, TEXT_DELIVERY, TEXT_TARGET)
    } else {
        (BINARY_HANDLER, BINARY_DELIVERY, BINARY_TARGET)
    };
    let store = |slot, value, c: &mut Code| {
        c.extend([LocalGet(4), cast(session), value, put(session, slot)]);
    };
    field(session, FRAGMENT_MODE, 4, c);
    c.extend([
        LocalTee(MODE),
        If(E),
        LocalGet(MODE),
        I32Const(1),
        I32Sub,
        LocalSet(MODE),
    ]);
    field(session, FRAGMENT_HANDLER, 4, c);
    c.push(LocalSet(5));
    field(session, FRAGMENT_TARGET, 4, c);
    c.push(LocalSet(TARGET));
    if !text {
        field(session, FRAGMENT_ARRAY, 4, c);
        c.push(LocalSet(ARRAY));
    }
    c.extend([LocalGet(3), If(E)]);
    store(FRAGMENT_MODE, I32Const(0), c);
    store(FRAGMENT_HANDLER, RefNull(NULL_REF), c);
    store(FRAGMENT_TARGET, RefNull(NULL_REF), c);
    c.extend([End, Else]);
    field(session, handler, 4, c);
    c.push(LocalSet(5));
    field(session, delivery, 4, c);
    c.push(LocalSet(MODE));
    field(session, target, 4, c);
    c.push(LocalSet(TARGET));
    if !text {
        field(session, BINARY_ARRAY, 4, c);
        c.push(LocalSet(ARRAY));
    }
    c.extend([LocalGet(3), I32Eqz, If(E)]);
    store(FRAGMENT_HANDLER, LocalGet(5), c);
    store(FRAGMENT_TARGET, LocalGet(TARGET), c);
    if !text {
        store(FRAGMENT_ARRAY, LocalGet(ARRAY), c);
    }
    // Zero means idle, even an absent handler must stay absent until FIN.
    c.extend([
        LocalGet(4),
        cast(session),
        LocalGet(MODE),
        I32Const(1),
        I32Add,
        put(session, FRAGMENT_MODE),
        End,
        End,
    ]);
}

// HTTP wraps a fresh, exact-length byte[] at position zero for each event.
// No temporary array is needed for byte[] handlers or accumulator writes.
fn frame_data<R: Read + Seek>(text: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if text {
        c.push(LocalGet(2));
    } else {
        c.extend([
            LocalGet(ARRAY),
            If(BlockType::Result(PAYLOAD)),
            LocalGet(2),
            Call(virtual_call(BYTES, "array", "()[B", l)?),
            Else,
            LocalGet(2),
            End,
        ]);
    }
    Ok(())
}

// A complete frame can go directly to the handler. Only fragmented messages
// allocate an accumulator, separately for each session and payload type.
fn whole<R: Read + Seek>(
    class: u32,
    session: u32,
    text: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (slot, limit, kind, size) = if text {
        (TEXT_BUFFER, TEXT_LIMIT, Builtin::StringBuilder, "length")
    } else {
        (
            BINARY_BUFFER,
            BINARY_LIMIT,
            Builtin::by_name("java/io/ByteArrayOutputStream").unwrap(),
            "size",
        )
    };
    let len = if text {
        virtual_call(Builtin::String, "length", "()I", l)?
    } else {
        virtual_call(BUFFER, "remaining", "()I", l)?
    };
    let emit = virtual_call(
        B(MessageHandlerWhole),
        "onMessage",
        "(Ljava/lang/Object;)V",
        l,
    )?;
    field(session, slot, 4, c);
    c.extend([
        LocalSet(6),
        LocalGet(2),
        Call(len),
        LocalTee(7),
        I64ExtendI32U,
        LocalGet(6),
        RefIsNull,
        I32Eqz,
        If(BlockType::Result(ValType::I64)),
        LocalGet(6),
        Call(virtual_call(kind, size, "()I", l)?),
        I64ExtendI32U,
        Else,
        I64Const(0),
        End,
        I64Add,
        LocalTee(9),
    ]);
    field(session, limit, 4, c);
    c.extend([I64ExtendI32S, I64GtS]);
    annotation_limit(text, l, c)?;
    c.extend([
        If(E),
        LocalGet(4),
        cast(session),
        RefNull(NULL_REF),
        put(session, slot),
    ]);
    too_large(l, c)?;
    c.extend([
        End,
        Block(E),
        LocalGet(5),
        LocalGet(6),
        RefIsNull,
        LocalGet(3),
        I32And,
        If(BlockType::Result(PAYLOAD)),
    ]);
    frame_data(text, l, c)?;
    c.push(Else);
    let (id, init) = constructor(class, kind, "()V", l)?;
    c.extend([
        LocalGet(6),
        RefIsNull,
        If(E),
        StructNewDefault(id),
        LocalTee(6),
        Call(init),
        LocalGet(4),
        cast(session),
        LocalGet(6),
        put(session, slot),
        End,
        LocalGet(6),
    ]);
    if text {
        c.extend([
            LocalGet(2),
            Call(virtual_call(
                kind,
                "append",
                "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                l,
            )?),
            Drop,
        ]);
    } else {
        c.extend([
            LocalGet(2),
            Call(virtual_call(BYTES, "array", "()[B", l)?),
            I32Const(0),
            LocalGet(7),
            Call(virtual_call(kind, "write", "([BII)V", l)?),
        ]);
    }
    c.extend([
        LocalGet(3),
        I32Eqz,
        BrIf(1),
        LocalGet(4),
        cast(session),
        RefNull(NULL_REF),
        put(session, slot),
        LocalGet(6),
    ]);
    if text {
        c.push(Call(virtual_call(
            kind,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?));
    } else {
        c.extend([
            Call(virtual_call(kind, "toByteArray", "()[B", l)?),
            LocalSet(8),
        ]);
        c.extend([
            LocalGet(ARRAY),
            If(BlockType::Result(PAYLOAD)),
            LocalGet(8),
            Else,
            LocalGet(8),
            Call(static_call(
                class,
                BYTES,
                "wrap",
                "([B)Ljava/nio/ByteBuffer;",
                l,
            )?),
            End,
        ]);
    }
    // Both direct frames and reassembled messages have a single delivery
    // point. The reader borrows the String, the input stream the byte[].
    c.extend([End, LocalSet(8)]);
    codec::deliver(text, l, c)?;
    c.push(LocalGet(MODE));
    let (stream, desc) = if text {
        (
            Builtin::Document(crate::wasm::bytecode::documents::Class::StringReader),
            "(Ljava/lang/String;)V",
        )
    } else {
        (Builtin::ByteArrayInputStream, "([B)V")
    };
    let (ty, init) = constructor(class, stream, desc, l)?;
    c.extend([
        I32Const(STREAM_DELIVERY),
        I32Eq,
        If(BlockType::Result(PAYLOAD)),
        StructNewDefault(ty),
        LocalTee(6),
        LocalGet(8),
        Call(init),
        LocalGet(6),
        Else,
        LocalGet(8),
        End,
        Call(emit),
        End,
    ]);
    Ok(())
}

// The session buffer limit and the annotation's byte limit are independent.
// Locals 5, 7 and 9 are the handler, fragment length and assembled length.
fn annotation_limit<R: Read + Seek>(text: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    const MAX: u32 = 3;
    const USED: u32 = 4;
    const TOTAL: u32 = 9;
    const INDEX: u32 = 10;
    const UNIT: u32 = 11;
    let ty = l.classes.load_builtin(B(AnnotatedHandler));
    c.extend([
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(5),
        RefTestNonNull(HeapType::Concrete(ty)),
        If(BlockType::Result(ValType::I32)),
    ]);
    field(ty, MAX, 5, c);
    c.extend([I32Const(0), I32GeS, If(BlockType::Result(ValType::I32))]);
    if text {
        // The transport supplies complete Unicode scalar values even when a
        // UTF-8 sequence crosses frames. Count each surrogate as two bytes.
        // For a final fragment use the three-byte upper bound when possible.
        field(ty, USED, 5, c);
        c.extend([
            LocalGet(7),
            I64ExtendI32U,
            I64Const(3),
            I64Mul,
            I64Add,
            LocalTee(TOTAL),
        ]);
        field(ty, MAX, 5, c);
        c.extend([I64ExtendI32U, I64GtU, LocalGet(3), I32Eqz, I32Or, If(E)]);
        field(ty, USED, 5, c);
        c.extend([
            LocalSet(TOTAL),
            Block(E),
            Loop(E),
            LocalGet(INDEX),
            LocalGet(7),
            I32GeU,
            BrIf(1),
            LocalGet(2),
            LocalGet(INDEX),
            Call(virtual_call(Builtin::String, "charAt", "(I)C", l)?),
            LocalSet(UNIT),
            LocalGet(TOTAL),
            I32Const(1),
            LocalGet(UNIT),
            I32Const(128),
            I32GeU,
            I32Add,
            LocalGet(UNIT),
            I32Const(2048),
            I32GeU,
            I32Add,
            LocalGet(UNIT),
            I32Const(0xd800),
            I32Sub,
            I32Const(2048),
            I32LtU,
            I32Sub,
            I64ExtendI32U,
            I64Add,
            LocalSet(TOTAL),
            LocalGet(INDEX),
            I32Const(1),
            I32Add,
            LocalSet(INDEX),
            Br(0),
            End,
            End,
            End,
            LocalGet(5),
            cast(ty),
            I64Const(0),
            LocalGet(TOTAL),
            LocalGet(3),
            Select,
            put(ty, USED),
        ]);
    }
    c.push(LocalGet(TOTAL));
    field(ty, MAX, 5, c);
    c.extend([
        I64ExtendI32U,
        I64GtU,
        Else,
        I32Const(0),
        End,
        Else,
        I32Const(0),
        End,
        End,
    ]);
    Ok(())
}

fn too_large<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(1),
        I32Const(1009),
        Call(concat::word("", l)),
        Call(jakarta_close(l)?),
    ]);
    wait(6, l, c)?;
    c.extend([
        Drop,
        LocalGet(1),
        I64Const(1),
        Call(virtual_call(SOCKET, "request", "(J)V", l)?),
        RefNull(NULL_REF),
        Return,
    ]);
    Ok(())
}
