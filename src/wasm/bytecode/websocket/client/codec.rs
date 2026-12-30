//! Application codecs are selected by their configured class mirrors.
//! Never run an unregistered constructor during discovery or startup.
use super::index::plans;
use super::*;

mod decode;
pub(super) use decode::{decode, deliver, register};

// Snapshot the configuration before opening the network connection. Keep
// the existing empty-list case allocation-free. The two temporary locals
// are reused by the handshake's subprotocol loop.
pub(super) fn prepare<R: Read + Seek>(session: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let entries = plans(l);
    for (slot, getter, entries) in [
        (ENCODERS, "getEncoders", &entries.encoders),
        (DECODERS, "getDecoders", &entries.decoders),
    ] {
        let list = Builtin::Collections(Collection::List);
        const TEMP: u32 = 6;
        const INDEX: u32 = 8;
        c.extend([
            LocalGet(2),
            Call(virtual_call(
                B(EndpointConfig),
                getter,
                "()Ljava/util/List;",
                l,
            )?),
            LocalTee(TEMP),
            Call(virtual_call(list, "isEmpty", "()Z", l)?),
            I32Eqz,
            If(E),
        ]);
        if !entries.is_empty() {
            let array = l.classes.load("[Ljava/lang/Object;")?;
            c.extend([
                LocalGet(4),
                cast(session),
                LocalGet(TEMP),
                Call(virtual_call(list, "toArray", "()[Ljava/lang/Object;", l)?),
                LocalTee(TEMP),
                put(session, slot),
                I32Const(0),
                LocalSet(INDEX),
                Block(E),
                Loop(E),
                LocalGet(INDEX),
                LocalGet(TEMP),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(TEMP),
                cast(array),
                LocalGet(INDEX),
                ArrayGet(array),
                LocalSet(5),
                LocalGet(INDEX),
                I32Const(1),
                I32Add,
                LocalSet(INDEX),
            ]);
            for entry in entries.iter() {
                let ty = l.classes.load(&entry.name)?;
                c.extend([LocalGet(5), Call(l.class_mirror(ty).1), RefEq, BrIf(0)]);
            }
        }
        reject(
            "Codec needs a concrete type and public no-argument constructor",
            l,
            c,
        );
        if !entries.is_empty() {
            c.extend([End, End]);
        }
        c.push(End);
    }
    Ok(())
}

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    session: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let plans = plans(l);
    for (slot, owner, entries) in [
        (ENCODERS, Encoder, &plans.encoders),
        (DECODERS, Decoder, &plans.decoders),
    ] {
        if entries.is_empty() {
            continue;
        }
        let array = l.classes.load("[Ljava/lang/Object;")?;
        // The handshake has finished, so the protocol scratch locals are free.
        const ARRAY: u32 = 6;
        const ITEM: u32 = 7;
        const INDEX: u32 = 8;
        field(session, slot, 4, c);
        c.extend([
            LocalTee(ARRAY),
            RefIsNull,
            I32Eqz,
            If(E),
            I32Const(0),
            LocalSet(INDEX),
            Block(E),
            Loop(E),
            LocalGet(INDEX),
            LocalGet(ARRAY),
            cast(array),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(ARRAY),
            cast(array),
            LocalGet(INDEX),
            ArrayGet(array),
            LocalSet(ITEM),
            Block(E),
        ]);
        for entry in entries.iter() {
            let ty = l.allocate(class, &entry.name)?;
            let init = l
                .construct(
                    class,
                    &MethodRef {
                        class: entry.name.clone(),
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    },
                    ty,
                    ty,
                )?
                .ok_or_else(|| anyhow::anyhow!("missing WebSocket codec constructor"))?;
            c.extend([
                LocalGet(ITEM),
                Call(l.class_mirror(ty).1),
                RefEq,
                If(E),
                Call(l.initialize(ty)),
                l.new_object(ty),
                LocalTee(ITEM),
                Call(init),
                Br(1),
                End,
            ]);
        }
        c.extend([
            Unreachable,
            End,
            LocalGet(ITEM),
            LocalGet(2),
            Call(virtual_call(
                B(owner),
                "init",
                "(Ljakarta/websocket/EndpointConfig;)V",
                l,
            )?),
            LocalGet(ARRAY),
            cast(array),
            LocalGet(INDEX),
            LocalGet(ITEM),
            ArraySet(array),
            LocalGet(INDEX),
            I32Const(1),
            I32Add,
            LocalSet(INDEX),
            Br(0),
            End,
            End,
            End,
        ]);
    }
    Ok(())
}

pub(super) fn destroy<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let plans = plans(l);
    if plans.encoders.is_empty() && plans.decoders.is_empty() {
        return Ok(vec![]);
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    for (slot, owner, entries) in [
        (DECODERS, Decoder, &plans.decoders),
        (ENCODERS, Encoder, &plans.encoders),
    ] {
        if entries.is_empty() {
            continue;
        }
        field(class, slot, 0, c);
        c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
        // Detach before calling application code. Entries not yet initialized
        // are class mirrors, and are skipped during a partial startup failure.
        set(class, slot, RefNull(NULL_REF), c);
        c.extend([
            LocalGet(1),
            cast(array),
            ArrayLen,
            LocalSet(2),
            Block(E),
            Loop(E),
            LocalGet(2),
            I32Eqz,
            BrIf(1),
            LocalGet(1),
            cast(array),
            LocalGet(2),
            I32Const(1),
            I32Sub,
            LocalTee(2),
            ArrayGet(array),
            LocalTee(3),
            RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Class))),
            BrIf(0),
            Block(E),
        ]);
        exceptions::open_catch(c);
        c.extend([
            LocalGet(3),
            Call(virtual_call(B(owner), "destroy", "()V", l)?),
            Br(2),
        ]);
        exceptions::close_catch(c);
        // A throwing cleanup must not mask the original connection failure or
        // prevent the remaining codecs from releasing their resources.
        c.extend([Drop, End, Br(0), End, End]);
        c.push(End);
    }
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

// Emit one body per codec interface. Each matching class only contributes
// its mirror and its type argument. The caller closes the outer block.
fn argument<R: Read + Seek>(
    entries: &[index::Plan],
    contract: Class,
    mirror: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<bool> {
    let mut any = false;
    for entry in entries {
        let Some((_, arg)) = entry.bindings.iter().find(|(kind, _)| *kind == contract) else {
            continue;
        };
        if !any {
            c.extend([Block(E), Block(BlockType::Result(PAYLOAD))]);
            any = true;
        }
        let ty = l.classes.load(&entry.name)?;
        let target = l.classes.load(arg)?;
        c.extend([
            LocalGet(mirror),
            Call(l.class_mirror(ty).1),
            RefEq,
            If(E),
            Call(l.class_mirror(target).1),
            Br(1),
            End,
        ]);
    }
    if any {
        c.extend([Br(1), End]);
    }
    Ok(any)
}

// Return the encoded payload or the original value for built-in conversion.
// All remote endpoints and annotated return values go through this one loop.
pub(super) fn encode<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    field(class, ENCODERS, 0, c);
    c.extend([
        LocalTee(2),
        RefIsNull,
        If(E),
        LocalGet(1),
        Return,
        End,
        Block(E),
        Loop(E),
        LocalGet(3),
        LocalGet(2),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(2),
        cast(array),
        LocalGet(3),
        ArrayGet(array),
        LocalTee(4),
        Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        LocalSet(5),
    ]);
    let plans = plans(l);
    for contract in [
        EncoderText,
        EncoderBinary,
        EncoderTextStream,
        EncoderBinaryStream,
    ] {
        if !argument(&plans.encoders, contract, 5, l, c)? {
            continue;
        }
        c.extend([
            LocalGet(1),
            Call(virtual_call(
                Builtin::Class,
                "isInstance",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            If(E),
            LocalGet(4),
            LocalGet(1),
        ]);
        let signature = match contract {
            EncoderText => "(Ljava/lang/Object;)Ljava/lang/String;",
            EncoderBinary => "(Ljava/lang/Object;)Ljava/nio/ByteBuffer;",
            EncoderTextStream => "(Ljava/lang/Object;Ljava/io/Writer;)V",
            EncoderBinaryStream => "(Ljava/lang/Object;Ljava/io/OutputStream;)V",
            _ => unreachable!(),
        };
        let stream = match contract {
            EncoderTextStream => Some(Builtin::Document(
                crate::wasm::bytecode::documents::Class::StringWriter,
            )),
            EncoderBinaryStream => Some(Builtin::by_name("java/io/ByteArrayOutputStream").unwrap()),
            _ => None,
        };
        if let Some(output) = stream {
            // Materialize before submitting so a failing encoder cannot
            // expose a partial message or accidentally interleave writes.
            let (out, init) = constructor(class, output, "()V", l)?;
            c.extend([StructNewDefault(out), LocalTee(5), Call(init), LocalGet(5)]);
        }
        c.push(Call(virtual_call(B(contract), "encode", signature, l)?));
        if let Some(output) = stream {
            let (method, result) = if contract == EncoderTextStream {
                ("toString", "()Ljava/lang/String;")
            } else {
                ("toByteArray", "()[B")
            };
            c.extend([LocalGet(5), Call(virtual_call(output, method, result, l)?)]);
        }
        c.extend([LocalTee(5), RefIsNull, If(E)]);
        let (error, init) = constructor(
            class,
            B(EncodeException),
            "(Ljava/lang/Object;Ljava/lang/String;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(error),
            LocalTee(5),
            LocalGet(1),
            Call(concat::word("WebSocket encoder returned null", l)),
            Call(init),
            LocalGet(5),
            Throw(exceptions::TAG),
            End,
            LocalGet(5),
            Return,
            End,
        ]);
        c.push(End);
    }
    c.extend([
        LocalGet(3),
        I32Const(1),
        I32Add,
        LocalSet(3),
        Br(0),
        End,
        End,
        LocalGet(1),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}
