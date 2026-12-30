//! Blocking WebSocket message streams. A bounded buffer holds one fragment.
//! Opening a stream reserves the data channel, but does not send a message.
use super::*;
use crate::wasm::bytecode::writers;

const CAPACITY: i32 = 8192;
const STREAM: i32 = 3;
pub(in crate::wasm::bytecode::websocket) const FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32];

// A partial message must continue with the same typed partial method.
// Control frames remain independent from the data channel.
pub(super) fn available<R: Read + Seek>(
    sender: u32,
    allowed: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    let session = l.classes.load_builtin(B(ClientSession));
    let active = |c: &mut Code| {
        field(sender, 0, 0, c);
        c.extend([
            cast(session),
            StructGet {
                struct_type_index: session,
                field_index: ACTIVE_SEND,
            },
        ]);
    };
    active(c);
    if allowed != 0 {
        c.extend([I32Const(0), I32Ne]);
        active(c);
        c.extend([I32Const(allowed), I32Ne, I32And]);
    }
    c.push(If(E));
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
    c.push(End);
}

pub(super) fn reserve<R: Read + Seek>(
    sender: u32,
    slot: u32,
    kind: i32,
    partial: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    let session = l.classes.load_builtin(B(ClientSession));
    field(sender, slot, 0, c);
    c.extend([cast(session), I32Const(kind)]);
    if partial {
        c.extend([I32Const(0), LocalGet(2), I32Eqz, Select]);
    }
    c.push(put(session, ACTIVE_SEND));
}

pub(super) fn create<R: Read + Seek>(
    sender: u32,
    text: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    available(sender, 0, l, c);
    let ty = l.builtin_instance(B(if text { MessageWriter } else { MessageStream }));
    let base = if text { writers::OUT } else { 0 };
    c.extend([StructNewDefault(ty), LocalSet(1)]);
    if text {
        c.extend([LocalGet(1), cast(ty), LocalGet(1), put(ty, writers::LOCK)]);
    }
    c.extend([LocalGet(1), cast(ty)]);
    field(sender, 0, 0, c);
    c.extend([
        put(ty, base),
        LocalGet(1),
        cast(ty),
        I32Const(CAPACITY),
        ArrayNewDefault(l.classes.load(if text { "[C" } else { "[B" })?),
        put(ty, base + 1),
    ]);
    reserve(sender, 0, STREAM, false, l, c);
    c.push(LocalGet(1));
    Ok(vec![PAYLOAD])
}

pub(in crate::wasm::bytecode::websocket) fn emit<R: Read + Seek>(
    class: u32,
    text: bool,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let base = if text { writers::OUT } else { 0 };
    let buffer = base + 1;
    let count = base + 2;
    let written = base + 3;
    let array = l.classes.load(if text { "[C" } else { "[B" })?;
    let close = name == "close";
    field(class, base, 0, c);
    c.extend([RefIsNull, If(E)]);
    if close {
        c.push(Return);
    } else {
        exceptions::throw_new_with_message(
            l.exception(Builtin::IOException),
            Call(concat::word("Stream closed", l)),
            c,
        );
    }
    c.push(End);
    if name == "write" {
        let single = desc == "(I)V";
        let used = if single { 2 } else { 4 };
        let amount = used + 1;
        if !single {
            nonnull(1, l, c);
            writers::check_range(1, 2, 3, array, l, c);
        }
        set(class, written, I32Const(1), c);
        if !single {
            c.extend([Block(E), Loop(E), LocalGet(3), I32Eqz, BrIf(1)]);
        }
        field(class, count, 0, c);
        c.extend([
            I32Const(CAPACITY),
            I32Eq,
            If(E),
            LocalGet(0),
            Call(virtual_call(
                if text {
                    Builtin::Writer(writers::Class::Writer)
                } else {
                    Builtin::OutputStream
                },
                "flush",
                "()V",
                l,
            )?),
            End,
        ]);
        field(class, count, 0, c);
        c.push(LocalSet(used));
        field(class, buffer, 0, c);
        c.extend([cast(array), LocalGet(used)]);
        if single {
            c.extend([LocalGet(1), ArraySet(array), I32Const(1), LocalSet(amount)]);
        } else {
            c.extend([
                LocalGet(1),
                cast(array),
                LocalGet(2),
                I32Const(CAPACITY),
                LocalGet(used),
                I32Sub,
                LocalTee(amount),
                LocalGet(3),
                LocalGet(amount),
                LocalGet(3),
                I32LtU,
                Select,
                LocalTee(amount),
                ArrayCopy {
                    array_type_index_dst: array,
                    array_type_index_src: array,
                },
            ]);
        }
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(used),
            LocalGet(amount),
            I32Add,
            put(class, count),
        ]);
        if !single {
            c.extend([
                LocalGet(2),
                LocalGet(amount),
                I32Add,
                LocalSet(2),
                LocalGet(3),
                LocalGet(amount),
                I32Sub,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        return Ok(vec![ValType::I32; 2]);
    }

    // flush() never finishes the message. close() also sends an empty final
    // frame after a flush, or after an explicit zero-length write.
    const LENGTH: u32 = 1;
    const HIGH: u32 = 2;
    const TMP: u32 = 3;
    const SESSION: u32 = 4;
    let session = l.classes.load_builtin(B(ClientSession));
    field(class, base, 0, c);
    c.push(LocalSet(SESSION));
    field(class, count, 0, c);
    c.push(LocalSet(LENGTH));
    if close {
        field(class, written, 0, c);
        c.push(If(E));
    } else {
        c.extend([LocalGet(LENGTH), I32Eqz, If(E), Return, End]);
        if text {
            // Never split a supplementary character across two UTF-8 encodes.
            field(class, buffer, 0, c);
            c.extend([
                cast(array),
                LocalGet(LENGTH),
                I32Const(1),
                I32Sub,
                ArrayGetU(array),
                LocalTee(HIGH),
                I32Const(0xd800),
                I32Sub,
                I32Const(1024),
                I32LtU,
                If(E),
                LocalGet(LENGTH),
                I32Const(1),
                I32Sub,
                LocalTee(LENGTH),
                I32Eqz,
                If(E),
                Return,
                End,
                Else,
                I32Const(0),
                LocalSet(HIGH),
                End,
            ]);
        }
    }
    c.push(Block(E));
    exceptions::open_catch(c);
    field(session, CONNECTION, SESSION, c);
    field(class, buffer, 0, c);
    c.extend([I32Const(0), LocalGet(LENGTH)]);
    let (op, signature) = if text {
        c.push(Call(static_call(
            class,
            Builtin::String,
            "valueOf",
            "([CII)Ljava/lang/String;",
            l,
        )?));
        (
            "sendText",
            "(Ljava/lang/CharSequence;Z)Ljava/util/concurrent/CompletableFuture;",
        )
    } else {
        c.push(Call(static_call(
            class,
            BYTES,
            "wrap",
            "([BII)Ljava/nio/ByteBuffer;",
            l,
        )?));
        (
            "sendBinary",
            "(Ljava/nio/ByteBuffer;Z)Ljava/util/concurrent/CompletableFuture;",
        )
    };
    c.extend([
        I32Const(i32::from(close)),
        Call(virtual_call(SOCKET, op, signature, l)?),
    ]);
    wait(TMP, l, c)?;
    c.extend([Drop, Br(2)]);
    exceptions::close_catch(c);
    c.push(LocalSet(TMP));
    // A failed fragment must not be resent by an implicit close or become
    // the prefix of a later, unrelated message.
    release(class, base, l, c);
    field(session, CONNECTION, SESSION, c);
    c.push(Call(virtual_call(SOCKET, "abort", "()V", l)?));
    open::finish(SESSION, l, c)?;
    c.extend([LocalGet(TMP), Throw(exceptions::TAG), End]);
    if close {
        c.push(End);
        release(class, base, l, c);
    } else {
        set(class, count, I32Const(0), c);
        if text {
            c.extend([LocalGet(HIGH), If(E)]);
            field(class, buffer, 0, c);
            c.extend([cast(array), I32Const(0), LocalGet(HIGH), ArraySet(array)]);
            set(class, count, I32Const(1), c);
            c.push(End);
        }
    }
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}

fn release<R: Read + Seek>(class: u32, base: u32, l: &mut Linker<R>, c: &mut Code) {
    reserve(class, base, 0, false, l, c);
    set(class, base, RefNull(NULL_REF), c);
    set(class, base + 1, RefNull(NULL_REF), c);
}
