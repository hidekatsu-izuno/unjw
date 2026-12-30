//! Rebuild immutable numeric handles from Java's persistent fields.

use super::*;
use crate::wasm::archive_runtime::{Import, big_integer as op};

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    decimal: bool,
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    use W::*;
    let class = linker.builtin_instance(if decimal {
        platform::BIG_DECIMAL
    } else {
        platform::BIG_INTEGER
    });
    let (primitive, reference, target) = if decimal {
        (
            "scale",
            "intVal",
            linker.builtin_instance(platform::BIG_INTEGER),
        )
    } else {
        ("signum", "magnitude", linker.classes.load("[B")?)
    };
    let (object, slot, scalar, data) = (2, 3, 4, 5);
    let get = Builtin::Serialization(serialization::Class::GetField);
    let get_int = virtual_call(get, "get", "(Ljava/lang/String;I)I", linker)?;
    let get_object = virtual_call(
        get,
        "get",
        "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    let mut code = vec![
        LocalGet(0),
        LocalGet(1),
        null(),
        null(),
        Call(linker.object_graph(Helper::ReadSlot)),
        LocalTee(slot),
        Call(concat::word(primitive, linker)),
        I32Const(if decimal { 0 } else { -2 }),
        Call(get_int),
        LocalSet(scalar),
        LocalGet(slot),
        Call(concat::word(reference, linker)),
        null(),
        Call(get_object),
    ];
    linker.checked_cast(target, data, &mut code);
    code.extend([LocalTee(data), RefIsNull, If(BlockType::Empty)]);
    fail(
        CORRUPTED,
        if decimal {
            "Null or missing intVal in BigDecimal stream"
        } else {
            "null magnitude"
        },
        linker,
        &mut code,
    );
    code.push(End);
    if decimal {
        put(class, 1, object, [LocalGet(scalar)], &mut code);
        // Copy only the immutable value, even when intVal is a BigInteger subclass.
        let mut unscaled = Vec::new();
        field(target, 0, data, &mut unscaled);
        put(class, 0, object, unscaled, &mut code);
    } else {
        code.extend([
            LocalGet(scalar),
            I32Const(1),
            I32Add,
            I32Const(2),
            I32GtU,
            If(BlockType::Empty),
        ]);
        fail(
            CORRUPTED,
            "BigInteger: Invalid signum value",
            linker,
            &mut code,
        );
        code.push(End);
        put(
            class,
            0,
            object,
            [
                LocalGet(scalar),
                LocalGet(data),
                cast(target),
                I32Const(0),
                LocalGet(data),
                cast(target),
                ArrayLen,
                Call(linker.import(Import::BigIntegerFromBytes)),
            ],
            &mut code,
        );
        field(class, 0, object, &mut code);
        code.extend([RefIsNull, If(BlockType::Empty)]);
        fail(
            CORRUPTED,
            "BigInteger: signum-magnitude mismatch",
            linker,
            &mut code,
        );
        code.push(End);
        // The public constructor normalizes a zero magnitude regardless of sign.
        // A stream must instead supply exactly zero as its sign in this case.
        field(class, 0, object, &mut code);
        code.extend([
            RefAsNonNull,
            I32Const(op::SIGN),
            I32Const(0),
            Call(linker.import(Import::BigIntegerRead)),
            I32WrapI64,
            LocalGet(scalar),
            I32Ne,
            If(BlockType::Empty),
        ]);
        fail(
            CORRUPTED,
            "BigInteger: signum-magnitude mismatch",
            linker,
            &mut code,
        );
        code.push(End);
    }
    code.extend([
        LocalGet(0),
        Call(linker.object_graph(Helper::SkipCustom)),
        End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(class)],
            result: None,
        },
        Body::new([PAYLOAD, ValType::I32, PAYLOAD], code),
    ))
}
