//! Write the PriorityQueue default fields and its heap-order element data.

use super::*;
use crate::wasm::bytecode::collections::priority_queue::wire;

pub(super) fn write<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mut size = Vec::new();
    field(class, wire::WIRE_SIZE, 1, &mut size);
    primitive(stream, b'I', size, linker, code)?;
    let mut ordering = Vec::new();
    field(class, wire::WIRE_ORDERING, 1, &mut ordering);
    write_member(ordering, linker, code);

    let capacity = 2;
    field(class, wire::WIRE_SIZE, 1, code);
    code.extend([
        W::I32Const(1),
        W::I32GtS,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(class, wire::WIRE_SIZE, 1, code);
    code.extend([W::I32Const(1), W::I32Add, W::Else, W::I32Const(2), W::End]);
    code.push(W::LocalSet(capacity));
    lists::block_size(stream, capacity, linker, code)?;
    let locals = wire::write_entries(write_member, linker, code)?;
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(locals)
}

// The JDK stream includes the held lock and its condition, followed by a
// private PriorityQueue copy. Never publish the live backing heap to the stream.
pub(super) fn write_blocking<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{
        collections::constructor,
        concurrent::{locks, priority_blocking_queue::HEAP},
    };
    let (mutex, snapshot) = (2, 3);
    let lock = platform::REENTRANT_LOCK;
    let (ty, init) = constructor(class, lock, "()V", linker)?;
    let condition = virtual_call(
        lock,
        "newCondition",
        "()Ljava/util/concurrent/locks/Condition;",
        linker,
    )?;
    let (heap, copy) = constructor(
        class,
        Builtin::Collections(Collection::PriorityQueue),
        "(Ljava/util/Collection;)V",
        linker,
    )?;
    code.extend([W::StructNewDefault(heap), W::LocalTee(snapshot)]);
    field(class, HEAP, 1, code);
    code.extend([
        W::Call(copy),
        W::StructNewDefault(ty),
        W::LocalTee(mutex),
        W::Call(init),
        W::LocalGet(mutex),
        cast(ty),
        W::I32Const(1),
        W::StructSet {
            struct_type_index: ty,
            field_index: locks::DEPTH,
        },
    ]);
    write_member([W::LocalGet(mutex)], linker, code);
    write_member([W::LocalGet(mutex), W::Call(condition)], linker, code);
    write_member([W::LocalGet(snapshot)], linker, code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![PAYLOAD; 2])
}
