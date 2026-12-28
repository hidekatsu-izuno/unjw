//! Restore the HashMap slot before reading any subclass state.

use super::*;
use crate::wasm::bytecode::collections::map::wire as table;

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let map = linker.builtin_instance(Builtin::Collections(Collection::HashMap));
    // Both types can appear in input without being instantiated by the reading archive.
    linker
        .classes
        .load_builtin(Builtin::Collections(Collection::LinkedHashMap));
    let block = linker.classes.load_builtin(BLOCK);
    let (factor, input, count, capacity, index, message) = (3, 4, 5, 6, 7, 8);
    let get_factor = virtual_call(
        Builtin::Serialization(serialization::Class::GetField),
        "get",
        "(Ljava/lang/String;F)F",
        linker,
    )?;
    let read_int = virtual_call(STREAM, "readInt", "()I", linker)?;
    let read_object = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        null(),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::Call(concat::word("loadFactor", linker)),
        W::F32Const(table::WIRE_DEFAULT_LOAD.into()),
        W::Call(get_factor),
        W::LocalTee(factor),
        W::F32Const(0.0.into()),
        W::F32Gt,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ];
    illegal(
        "Illegal load factor: ",
        "(F)Ljava/lang/String;",
        factor,
        message,
        linker,
        &mut code,
    )?;
    code.extend([
        W::End,
        W::LocalGet(factor),
        W::F32Const(0.25.into()),
        W::F32Max,
        W::F32Const(4.0.into()),
        W::F32Min,
        W::LocalSet(factor),
    ]);

    begin_custom(stream, block, input, linker, &mut code)?;
    code.extend([
        W::Drop, // The serialized bucket count is only a compatibility field.
        W::LocalGet(0),
        W::Call(read_int),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    illegal(
        "Illegal mappings count: ",
        "(I)Ljava/lang/String;",
        count,
        message,
        linker,
        &mut code,
    )?;
    code.push(W::End);
    let check = check_array(ENTRY_ARRAY, [W::LocalGet(capacity)], linker)?;
    table::prepare_read(map, 2, factor, count, capacity, check, linker, &mut code);

    fields::loop_over(index, count, &mut code);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(0),
        W::Call(read_object),
        W::LocalGet(0),
        W::Call(read_object),
    ]);
    pending::insert(stream, message + 1, linker, &mut code)?;
    fields::next(index, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(map)],
            result: None,
        },
        Body::new(
            [
                ValType::F32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ].into_iter().chain([PAYLOAD; 6]),
            code,
        ),
    ))
}

pub(super) fn illegal<R: Read + Seek>(
    prefix: &str,
    signature: &str,
    local: u32,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    invalid_number(
        INVALID_OBJECT,
        prefix,
        signature,
        local,
        message,
        linker,
        code,
    )
}

pub(super) fn invalid_number<R: Read + Seek>(
    exception: Builtin,
    prefix: &str,
    signature: &str,
    local: u32,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let display = linker.call(
        0,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: signature.into(),
        },
        false,
    )?;
    code.extend([
        W::Call(concat::word(prefix, linker)),
        W::LocalGet(local),
        W::Call(display),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(message),
    ]);
    exceptions::throw_new_with_message(linker.exception(exception), W::LocalGet(message), code);
    Ok(())
}

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read_concurrent_map<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    use crate::wasm::bytecode::concurrent::Class::{LockFairSync, LockNonfairSync, MapSegment};
    let map = linker.builtin_instance(Builtin::Collections(Collection::ConcurrentHashMap));
    // These classes need not appear in the application's constant pool.
    linker.classes.load(platform::SEGMENTS)?;
    for class in [MapSegment, LockNonfairSync, LockFairSync] {
        linker.builtin_instance(Builtin::Concurrent(class));
    }
    let block = linker.classes.load_builtin(BLOCK);
    let read_object = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
    // Read the full legacy graph through the regular handle/filter machinery.
    // Neither the segment array nor the two integer fields size the live table.
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        null(),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::Drop,
    ];
    let input = 3;
    field(stream, FRAMING, 0, &mut code);
    code.push(W::LocalSet(input));
    block::resume(block, input, &mut code);
    let locals = table::concurrent::restore(map, 2, read_object, linker, &mut code)?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(map)],
            result: None,
        },
        Body::new(locals, code),
    ))
}
