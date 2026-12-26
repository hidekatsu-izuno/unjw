//! Restore JMX metadata and transient state after reading serialized fields.
use super::*;
use crate::wasm::bytecode::{
    collections,
    language::management::jmx::{IMMUTABLE_DESCRIPTOR, metadata},
};

pub(super) fn restore_service_url<R: Read + Seek>(
    class: u32,
    target: u32,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::{
        archive_runtime::Import,
        bytecode::{exceptions, standard},
    };
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    let nullable = ValType::Ref(wasm_encoder::RefType {
        nullable: true,
        heap_type: HeapType::Concrete(chars),
    });
    c.extend([W::I32Const(0), W::ArrayNewDefault(chars)]);
    for slot in [0, 1, 4, 2] {
        field(class, slot, target, c);
        if slot != 4 {
            c.extend([
                W::LocalTee(scratch),
                W::RefIsNull,
                W::If(BlockType::Result(nullable)),
                W::RefNull(HeapType::Concrete(chars)),
                W::Else,
            ]);
            c.extend(standard::text(scratch, string, chars));
            c.push(W::End);
        }
    }
    c.extend([
        W::Call(l.import(Import::JmxRestoreUrl)),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(scratch),
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(l.exception(INVALID_OBJECT), W::LocalGet(scratch), c);
    c.push(W::End);
    // Preserve stream handles for the original component strings.
    put(class, 3, target, [W::LocalGet(scratch)], c);
    Ok(())
}

pub(super) fn descriptors<R: Read + Seek>(
    stream: u32,
    wire: u32,
    l: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let input = 4 + locals.len() as u32;
    let value = input + 1;
    let tag = input + 2;
    for (kind, index) in metadata::CUSTOM {
        let Some(class) = l.classes.loaded(kind.name()) else {
            continue;
        };
        if locals.len() + 4 == input as usize {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
        }
        let block = l.classes.load_builtin(BLOCK);
        field(wire, wire_values::MIRROR, 1, c);
        c.extend([
            W::Call(l.class_mirror(class).1),
            W::RefEq,
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
        ]);
        field(wire, wire_values::FLAGS, 1, c);
        c.extend([
            W::I32Const(wire_values::WRITE_METHOD),
            W::I32And,
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        field(stream, FRAMING, 0, c);
        c.push(W::LocalSet(input));
        block::resume(block, input, c);
        c.extend([
            W::LocalGet(input),
            W::Call(block_call(stream, "read", SINGLE, l)?),
            W::LocalSet(tag),
        ]);
        put(block, block::MODE, input, [W::I32Const(0)], c);
        let read = [
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(l.object_graph(Helper::Read)),
        ];
        c.extend([
            W::LocalGet(tag),
            W::I32Const(1),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let (ty, init) = collections::constructor(
            class,
            IMMUTABLE_DESCRIPTOR,
            "([Ljava/lang/String;[Ljava/lang/Object;)V",
            l,
        )?;
        c.extend([W::StructNewDefault(ty), W::LocalTee(value)]);
        for name in ["[Ljava/lang/String;", "[Ljava/lang/Object;"] {
            c.extend(read.clone());
            let arr = l.classes.load(name)?;
            l.checked_cast(arr, input, c);
        }
        c.extend([
            W::Call(init),
            W::Else,
            W::LocalGet(tag),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        c.extend(read);
        let interface = l.classes.load_builtin(metadata::DESCRIPTOR_INTERFACE);
        l.checked_cast(interface, input, c);
        c.extend([
            W::LocalSet(value),
            W::Else,
            W::LocalGet(tag),
            W::I32Const(-1),
            W::I32Ne,
            W::If(BlockType::Empty),
        ]);
        fail(INVALID_OBJECT, "Invalid JMX descriptor tag", l, c);
        c.extend([
            W::End,
            null(),
            W::LocalSet(value),
            W::End,
            W::End,
            W::LocalGet(2),
            cast(class),
            W::LocalGet(value),
            W::StructSet {
                struct_type_index: class,
                field_index: index,
            },
            W::End,
        ]);
    }
    Ok(())
}

// The two remote notification containers use default fields on the wire,
// but their readObject methods enforce the same invariants as construction.
pub(super) fn restore_notification<R: Read + Seek>(
    kind: Builtin,
    class: u32,
    object: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if kind == metadata::REMOTE_NOTIFICATIONS[0] {
        for (slot, message) in [
            (0, "Invalid notification: null"),
            (1, "Invalid listener ID: null"),
        ] {
            field(class, slot, object, code);
            code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
            fail(INVALID_OBJECT, message, linker, code);
            code.push(W::End);
        }
        return Ok(());
    }
    field(class, 2, object, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    fail(INVALID_OBJECT, "Notifications null", linker, code);
    code.push(W::End);
    for slot in [0, 1] {
        field(class, slot, object, code);
        code.extend([W::I64Const(0), W::I64LtS]);
    }
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    fail(INVALID_OBJECT, "Bad sequence numbers", linker, code);
    code.push(W::End);
    // A second object in the stream can retain the original array.
    let array = linker
        .classes
        .load("[Ljavax/management/remote/TargetedNotification;")?;
    field(class, 2, object, code);
    code.extend([
        cast(array),
        W::ArrayLen,
        W::If(BlockType::Empty),
        W::LocalGet(object),
        cast(class),
    ]);
    field(class, 2, object, code);
    code.extend([
        W::Call(linker.object_clone()),
        W::StructSet {
            struct_type_index: class,
            field_index: 2,
        },
        W::End,
    ]);
    Ok(())
}
