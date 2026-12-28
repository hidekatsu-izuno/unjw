//! Restore a HashSet or LinkedHashSet from capacity, factor and keys.

use super::*;
use crate::wasm::bytecode::collections::set::hashed::wire as hashed;

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(Builtin::Collections(Collection::HashSet));
    let block = linker.classes.load_builtin(BLOCK);
    let (input, capacity, factor, size, backing, index, message) = (3, 4, 5, 6, 7, 8, 9);
    let read_float = virtual_call(STREAM, "readFloat", "()F", linker)?;
    let read_int = virtual_call(STREAM, "readInt", "()I", linker)?;
    let read_object = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        null(),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::Drop,
    ];

    begin_custom(stream, block, input, linker, &mut code)?;
    reject_negative(capacity, message, "Illegal capacity: ", linker, &mut code)?;
    code.extend([
        W::LocalGet(0),
        W::Call(read_float),
        W::LocalTee(factor),
        W::F32Const(0.0.into()),
        W::F32Gt,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    hash_maps::illegal(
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
        W::LocalGet(0),
        W::Call(read_int),
    ]);
    reject_negative(size, message, "Illegal size: ", linker, &mut code)?;

    let mut rounded = Vec::new();
    crate::wasm::bytecode::collections::map::wire::rounded_capacity(capacity, &mut rounded);
    let check = check_array(ENTRY_ARRAY, rounded, linker)?;
    hashed::initialize(2, size, factor, capacity, backing, check, linker, &mut code)?;
    fields::loop_over(index, size, &mut code);
    code.extend([W::LocalGet(backing), W::LocalGet(0), W::Call(read_object)]);
    code.extend(hashed::present(linker));
    pending::insert(stream, message + 1, linker, &mut code)?;
    fields::next(index, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(class)],
            result: None,
        },
        Body::new(
            [
                PAYLOAD,
                ValType::I32,
                ValType::F32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
            ].into_iter().chain([PAYLOAD; 6]),
            code,
        ),
    ))
}

fn reject_negative<R: Read + Seek>(
    local: u32,
    message: u32,
    prefix: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalTee(local),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    hash_maps::illegal(
        prefix,
        "(I)Ljava/lang/String;",
        local,
        message,
        linker,
        code,
    )?;
    code.push(W::End);
    Ok(())
}
