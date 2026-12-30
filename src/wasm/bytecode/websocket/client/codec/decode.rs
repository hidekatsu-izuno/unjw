//! Match only registered decoders in configuration order. A null message
//! probes the supported channels without invoking application callbacks.
use super::*;
const DECODE: &str = "(Ljava/lang/Class;Ljava/lang/Object;Z)Ljava/lang/Object;";

pub(in crate::wasm::bytecode::websocket::client) fn register<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let test = session_call("decodeObject", DECODE, l)?;
    let channels = [
        (4, TEXT_HANDLER, TEXT_DELIVERY, TEXT_TARGET),
        (5, BINARY_HANDLER, BINARY_DELIVERY, BINARY_TARGET),
    ];
    for (local, slot, _, _) in channels {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            RefNull(NULL_REF),
            I32Const(i32::from(slot == TEXT_HANDLER)),
            Call(test),
            RefIsNull,
            I32Eqz,
            LocalTee(local),
            If(E),
        ]);
        field(class, slot, 0, c);
        c.extend([
            RefIsNull,
            I32Eqz,
            LocalGet(3),
            I32Const(slot as i32),
            I32Eq,
            I32Or,
            If(E),
        ]);
        c.extend(exceptions::throw_new(
            l.exception(Builtin::IllegalStateException),
        ));
        c.extend([End, End]);
    }
    c.extend([LocalGet(4), LocalGet(5), I32Or, I32Eqz, If(E)]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
    c.push(End);
    for (local, slot, mode, target) in channels {
        c.extend([LocalGet(local), If(E)]);
        set(class, slot, LocalGet(2), c);
        set(class, mode, I32Const(0), c);
        set(class, target, LocalGet(1), c);
        if slot == BINARY_HANDLER {
            set(class, BINARY_ARRAY, I32Const(0), c);
        }
        c.push(End);
    }
    Ok(vec![ValType::I32; 2])
}

pub(in crate::wasm::bytecode::websocket::client) fn decode<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    field(class, DECODERS, 0, c);
    c.extend([
        LocalTee(4),
        RefIsNull,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
        Block(E),
        Loop(E),
        LocalGet(5),
        LocalGet(4),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(4),
        cast(array),
        LocalGet(5),
        ArrayGet(array),
        LocalTee(6),
        Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        LocalSet(7),
    ]);
    let plans = plans(l);
    for contract in [
        DecoderText,
        DecoderBinary,
        DecoderTextStream,
        DecoderBinaryStream,
    ] {
        if !argument(&plans.decoders, contract, 7, l, c)? {
            continue;
        }
        let text = matches!(contract, DecoderText | DecoderTextStream);
        c.extend([
            LocalSet(8),
            LocalGet(3),
            I32Const(i32::from(text)),
            I32Ne,
            BrIf(0),
            LocalGet(1),
            LocalGet(8),
            Call(virtual_call(
                Builtin::Class,
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                l,
            )?),
            If(E),
            LocalGet(2),
            RefIsNull,
            If(E),
            LocalGet(6),
            Return,
            End,
        ]);
        let signature = match contract {
            DecoderText | DecoderBinary => {
                c.extend([LocalGet(6), LocalGet(2)]);
                if !text {
                    c.push(Call(virtual_call(
                        BYTES,
                        "duplicate",
                        "()Ljava/nio/ByteBuffer;",
                        l,
                    )?));
                }
                let check = if text {
                    "(Ljava/lang/String;)Z"
                } else {
                    "(Ljava/nio/ByteBuffer;)Z"
                };
                c.extend([
                    Call(virtual_call(B(contract), "willDecode", check, l)?),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(6),
                    LocalGet(2),
                ]);
                if text {
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                } else {
                    "(Ljava/nio/ByteBuffer;)Ljava/lang/Object;"
                }
            }
            DecoderTextStream | DecoderBinaryStream => {
                let (stream, init, signature) = if text {
                    (
                        Builtin::Document(crate::wasm::bytecode::documents::Class::StringReader),
                        "(Ljava/lang/String;)V",
                        "(Ljava/io/Reader;)Ljava/lang/Object;",
                    )
                } else {
                    (
                        Builtin::ByteArrayInputStream,
                        "([B)V",
                        "(Ljava/io/InputStream;)Ljava/lang/Object;",
                    )
                };
                let (ty, ctor) = constructor(class, stream, init, l)?;
                c.extend([LocalGet(6), StructNewDefault(ty), LocalTee(8), LocalGet(2)]);
                if !text {
                    c.push(Call(virtual_call(BYTES, "array", "()[B", l)?));
                }
                c.extend([Call(ctor), LocalGet(8)]);
                signature
            }
            _ => unreachable!(),
        };
        c.extend([
            Call(virtual_call(B(contract), "decode", signature, l)?),
            Return,
            End,
        ]);
        c.push(End);
    }
    c.extend([
        LocalGet(5),
        I32Const(1),
        I32Add,
        LocalSet(5),
        Br(0),
        End,
        End,
        RefNull(NULL_REF),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD])
}

// Listener locals 4, 6 and 8 hold the session, target and assembled payload.
// A decoder failure is notified before requesting the next message.
pub(in crate::wasm::bytecode::websocket::client) fn deliver<R: Read + Seek>(
    text: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if plans(l).decoders.is_empty() {
        return Ok(());
    }
    c.push(LocalGet(receive::TARGET));
    c.extend([LocalTee(6), RefIsNull, I32Eqz, If(E), Block(E)]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(4),
        LocalGet(6),
        LocalGet(8),
        I32Const(i32::from(text)),
        Call(session_call("decodeObject", DECODE, l)?),
        LocalSet(8),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(LocalSet(8));
    c.extend([
        LocalGet(4),
        LocalGet(8),
        Call(receive::reporter(l)?),
        RefNull(NULL_REF),
        LocalSet(8),
        End,
        LocalGet(8),
        RefIsNull,
        BrIf(1),
        End,
    ]);
    Ok(())
}
