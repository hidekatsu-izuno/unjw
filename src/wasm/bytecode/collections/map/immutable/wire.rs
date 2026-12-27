//! Java's CollSer proxy carries alternating keys and values for immutable maps.
use super::*;
use crate::wasm::bytecode::{concat, exceptions::io};

const MAP_TAG: i32 = 3;
const OBJECTS: &str = "[Ljava/lang/Object;";

pub(super) fn replace<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let proxy = linker.builtin_instance(Builtin::Collections(CollSer));
    let array = linker.classes.load(OBJECTS)?;
    if linker.classes.builtin(class) == Some(Builtin::Collections(ImmutableMap1)) {
        code.push(W::I32Const(MAP_TAG));
        read(class, KEY, 0, code);
        read(class, VALUE, 0, code);
        code.extend([
            W::ArrayNewFixed {
                array_type_index: array,
                array_size: 2,
            },
            W::StructNew(proxy),
        ]);
        return Ok(vec![]);
    }
    // OpenJDK visits occupied buckets in ascending order, independent of the
    // randomized order of entrySet(). The shared empty map needs no table.
    let (table, pairs, index, next) = (1, 2, 3, 4);
    read(class, BUCKETS, 0, code);
    code.push(W::LocalSet(table));
    read(class, COUNT, 0, code);
    code.extend([
        W::I32Const(2),
        W::I32Mul,
        W::ArrayNewDefault(array),
        W::LocalSet(pairs),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(next),
        W::LocalGet(pairs),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
    array_item(table, index, 0, array, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    for offset in 0..2 {
        code.extend([W::LocalGet(pairs), cast(array), W::LocalGet(next)]);
        array_item(table, index, offset, array, code);
        code.extend([
            W::ArraySet(array),
            W::LocalGet(next),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(next),
        ]);
    }
    code.extend([
        W::End,
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(MAP_TAG),
        W::LocalGet(pairs),
        W::StructNew(proxy),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

pub(super) fn resolve<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (pairs, size, result, cause) = (1, 2, 3, 4);
    let array = linker.classes.load(OBJECTS)?;
    let invalid = linker.exception(Builtin::IoException(io::Class::InvalidObject));
    read(class, 0, 0, code);
    code.extend([
        W::I32Const(255),
        W::I32And,
        W::I32Const(MAP_TAG),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        invalid,
        W::Call(concat::word("invalid flags", linker)),
        code,
    );
    code.push(W::End);
    read(class, 1, 0, code);
    code.extend([W::LocalTee(pairs), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(invalid, W::Call(concat::word("null array", linker)), code);
    code.push(W::End);
    code.extend([
        W::LocalGet(pairs),
        cast(array),
        W::ArrayLen,
        W::LocalTee(size),
        W::I32Const(1),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        invalid,
        W::Call(concat::word("odd map array length", linker)),
        code,
    );
    code.push(W::End);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(size),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    factory::of(0, class, linker, code)?;
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(size),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    for index in 0..2 {
        code.extend([
            W::LocalGet(pairs),
            cast(array),
            W::I32Const(index),
            W::ArrayGet(array),
        ]);
    }
    let single = crate::wasm::bytecode::instant::static_call(
        class,
        Builtin::Collections(Map),
        "of",
        PAIR_MAP,
        linker,
    )?;
    let (map, init) = factory::constructor(class, linker)?;
    code.extend([
        W::Call(single),
        W::Return,
        W::End,
        W::StructNewDefault(map),
        W::LocalTee(result),
        W::LocalGet(pairs),
        W::Call(init),
        W::LocalGet(result),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(cause));
    for error in [
        Builtin::NullPointerException,
        Builtin::IllegalArgumentException,
    ] {
        let kind = linker.exception(error);
        code.extend([
            W::LocalGet(cause),
            W::RefTestNonNull(HeapType::Concrete(kind)),
        ]);
    }
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    code.extend(exceptions::new_throwable(
        invalid,
        W::LocalGet(cause),
        W::Call(concat::word("invalid object", linker)),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(cause),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}
