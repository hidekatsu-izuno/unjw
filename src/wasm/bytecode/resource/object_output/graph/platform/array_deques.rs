//! Write a deque's size and encounter order using its standard stream format.

use super::*;
use crate::wasm::bytecode::collections::deque::wire;

pub(super) fn write<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let size = 2;
    let measure = virtual_call(
        Builtin::Collections(Collection::ArrayDeque),
        "size",
        "()I",
        linker,
    )?;
    code.extend([W::LocalGet(1), W::Call(measure), W::LocalSet(size)]);
    lists::block_size(stream, size, linker, code)?;
    let locals = wire::write_entries(write_member, linker, code)?;
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(locals)
}

// Convert the runtime's entry nodes to the fixed-size ring used by ArrayBlockingQueue.
pub(super) fn write_blocking<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::concurrent::{Class, array_blocking_queue as queue};
    let (capacity, head, count, entries, items, i, node) = (2, 3, 4, 5, 6, 7, 8);
    let deque = Builtin::Collections(Collection::ArrayDeque);
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let entry = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::ArrayQueueEntry));
    let mutex = 9;
    let release = virtual_call(platform::REENTRANT_LOCK, "unlock", "()V", linker)?;
    field(class, queue::MUTEX, 1, code);
    code.extend([
        W::LocalTee(mutex),
        W::Call(virtual_call(
            platform::REENTRANT_LOCK,
            "lock",
            "()V",
            linker,
        )?),
    ]);
    exceptions::open_catch(code);
    field(class, queue::CAPACITY, 1, code);
    code.push(W::LocalSet(capacity));
    field(class, queue::HEAD, 1, code);
    code.push(W::LocalSet(head));
    field(class, queue::ITEMS, 1, code);
    code.extend([
        W::Call(virtual_call(
            deque,
            "toArray",
            "()[Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(entries),
        cast(array),
        W::ArrayLen,
        W::LocalSet(count),
        W::LocalGet(capacity),
        W::ArrayNewDefault(array),
        W::LocalSet(items),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(i),
        W::LocalGet(count),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(entries),
        cast(array),
        W::LocalGet(i),
        W::ArrayGet(array),
        W::LocalSet(node),
        W::LocalGet(items),
        cast(array),
        W::LocalGet(head),
        W::LocalGet(i),
        W::I32Add,
        W::LocalGet(capacity),
        W::I32RemU,
    ]);
    field(entry, 0, node, code);
    code.extend([
        W::ArraySet(array),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(i),
        W::Br(0),
        W::End,
        W::End,
    ]);
    primitive(stream, b'I', [W::LocalGet(count)], linker, code)?;
    primitive(
        stream,
        b'I',
        [
            W::LocalGet(head),
            W::LocalGet(count),
            W::I32Add,
            W::LocalGet(capacity),
            W::I32RemU,
        ],
        linker,
        code,
    )?;
    primitive(stream, b'I', [W::LocalGet(head)], linker, code)?;
    write_member([W::LocalGet(items)], linker, code);
    for slot in [queue::MUTEX, queue::NOT_EMPTY, queue::NOT_FULL] {
        let mut value = Vec::new();
        field(class, slot, 1, &mut value);
        write_member(value, linker, code);
    }
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    code.extend([W::LocalGet(mutex), W::Call(release), W::Return]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalGet(mutex),
        W::Call(release),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}
