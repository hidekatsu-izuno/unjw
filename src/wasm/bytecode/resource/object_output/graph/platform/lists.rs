//! Write collection contents using their Java serialization layouts.

use super::*;
use crate::wasm::bytecode::collections::{
    LINKED_LIST_FIRST, LINKED_LIST_ITEM, LINKED_LIST_NEXT, LINKED_LIST_SIZE, LIST_MOD_COUNT,
};

const TC_BLOCKDATA: i32 = 0x77;

pub(super) fn array<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (size, expected, index) = (2, 3, 4);
    let storage = linker
        .classes
        .reference_array()
        .expect("reference array storage");
    field(class, LIST_MOD_COUNT, 1, code);
    code.push(W::LocalSet(expected));
    field(class, platform::LIST_SIZE, 1, code);
    code.push(W::LocalSet(size));
    data_int(stream, size, linker, code)?;
    // The custom data starts with a second size value for capacity compatibility.
    block_size(stream, size, linker, code)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
    ]);
    field(class, platform::LIST_SIZE, 1, code);
    code.extend([W::I32GeS, W::BrIf(1)]);
    let mut item = Vec::new();
    field(class, platform::LIST_ELEMENTS, 1, &mut item);
    item.extend([cast(storage), W::LocalGet(index), W::ArrayGet(storage)]);
    write_member(item, linker, code);
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    field(class, LIST_MOD_COUNT, 1, code);
    code.extend([W::LocalGet(expected), W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![ValType::I32; 3])
}

pub(super) fn linked<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (size, current) = (2, 3);
    let node = linker
        .classes
        .load_builtin(Builtin::Collections(Collection::LinkedListNode));
    field(class, LINKED_LIST_SIZE, 1, code);
    code.push(W::LocalSet(size));
    block_size(stream, size, linker, code)?;
    field(class, LINKED_LIST_FIRST, 1, code);
    code.extend([
        W::LocalSet(current),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    let mut item = Vec::new();
    field(node, LINKED_LIST_ITEM, current, &mut item);
    write_member(item, linker, code);
    field(node, LINKED_LIST_NEXT, current, code);
    code.extend([W::LocalSet(current), W::Br(0), W::End, W::End]);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![ValType::I32, PAYLOAD])
}

pub(super) fn singleton<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(OBJECTS)?;
    let mut item = Vec::new();
    field(class, platform::LIST_ELEMENTS, 1, &mut item);
    item.extend([cast(array), W::I32Const(0), W::ArrayGet(array)]);
    write_member(item, linker, code);
    Ok(vec![])
}

pub(super) fn block_size<R: Read + Seek>(
    stream: u32,
    size: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    tag(stream, TC_BLOCKDATA, linker, code)?;
    tag(stream, 4, linker, code)?;
    data_int(stream, size, linker, code)
}

fn data_int<R: Read + Seek>(
    stream: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    data(
        stream,
        0,
        "writeInt",
        INT,
        [W::LocalGet(value)],
        linker,
        code,
    )
}

pub(super) fn coll_ser<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (tag_value, size, items, index) = (2, 3, 4, 5);
    let array = linker.classes.load(OBJECTS)?;
    field(class, 0, 1, code);
    code.push(W::LocalSet(tag_value));
    data_int(stream, tag_value, linker, code)?;
    field(class, 1, 1, code);
    code.extend([
        W::LocalTee(items),
        cast(array),
        W::ArrayLen,
        W::LocalSet(size),
    ]);
    block_size(stream, size, linker, code)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(size),
        W::I32GeU,
        W::BrIf(1),
    ]);
    write_member(
        vec![
            W::LocalGet(items),
            cast(array),
            W::LocalGet(index),
            W::ArrayGet(array),
        ],
        linker,
        code,
    );
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, ValType::I32])
}

// A nested writeObject may change the list. Keep the same snapshot for the
// length and all elements, including nulls and back-references.
pub(super) fn copy_on_write<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::collections::copy_on_write::SNAPSHOT;
    let (array, size, index) = (2, 3, 4);
    let storage = linker
        .classes
        .reference_array()
        .expect("reference array storage");
    field(class, SNAPSHOT, 1, code);
    code.extend([
        W::LocalTee(array),
        cast(storage),
        W::ArrayLen,
        W::LocalSet(size),
    ]);
    block_size(stream, size, linker, code)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(size),
        W::I32GeU,
        W::BrIf(1),
    ]);
    write_member(
        [
            W::LocalGet(array),
            cast(storage),
            W::LocalGet(index),
            W::ArrayGet(storage),
        ],
        linker,
        code,
    );
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32])
}
