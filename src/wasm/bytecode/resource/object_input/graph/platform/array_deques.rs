//! Rebuild a deque from the encoded size and first-to-last elements.

use super::*;
use crate::wasm::bytecode::collections::deque::wire as deque;

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(Builtin::Collections(Collection::ArrayDeque));
    let block = linker.classes.load_builtin(BLOCK);
    let release = linker.classes.target_release();
    let (input, size, index) = (3, 4, 5);
    let read_object = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::Drop,
    ];
    begin_custom(stream, block, input, linker, &mut code)?;
    code.extend([W::LocalTee(size), W::I32Const(0), W::I32LtS]);
    if release > 8 {
        code.extend([W::LocalGet(size), W::I32Const(i32::MAX), W::I32Eq, W::I32Or]);
    }
    code.push(W::If(BlockType::Empty));
    if (9..21).contains(&release) {
        raise(Builtin::NegativeArraySizeException, linker, &mut code);
    } else {
        fail(CORRUPTED, "Array length is negative", linker, &mut code);
    }
    code.push(W::End);

    code.extend(check_array(
        OBJECT_ARRAY,
        [W::LocalGet(size), W::I32Const(1), W::I32Add],
        linker,
    )?);
    deque::restore(
        2,
        size,
        index,
        [W::LocalGet(0), W::Call(read_object)],
        linker,
        &mut code,
    )?;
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
        Body::new([PAYLOAD, ValType::I32, ValType::I32], code),
    ))
}

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read_blocking<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    use crate::wasm::bytecode::{
        collections::constructor,
        concurrent::{Class, array_blocking_queue as queue},
    };
    let class = linker.builtin_instance(Builtin::Concurrent(Class::ArrayBlockingQueue));
    let entry = linker.builtin_instance(Builtin::Concurrent(Class::ArrayQueueEntry));
    let condition = linker.builtin_instance(Builtin::Concurrent(Class::LockCondition));
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let (size, tail, head, capacity, items, store, i, value, lock) = (2, 3, 4, 5, 6, 7, 8, 9, 10);
    let mut code = Vec::new();
    for local in [size, tail, head] {
        scalar(stream, 4, linker, &mut code)?;
        code.push(W::LocalSet(local));
    }
    let read = linker.object_graph(Helper::Read);
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(read),
        W::LocalTee(items),
        W::RefTestNonNull(HeapType::Concrete(array)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "invalid queue array", linker, &mut code);
    code.extend([
        W::End,
        W::LocalGet(items),
        cast(array),
        W::ArrayLen,
        W::LocalSet(capacity),
        W::LocalGet(head),
        W::LocalGet(capacity),
        W::I32GeU,
        W::LocalGet(size),
        W::LocalGet(capacity),
        W::I32GtU,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "invalid queue indices", linker, &mut code);
    code.extend([
        W::End,
        W::LocalGet(head),
        W::LocalGet(size),
        W::I32Add,
        W::LocalGet(capacity),
        W::I32RemU,
        W::LocalGet(tail),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "invalid queue tail", linker, &mut code);
    code.push(W::End);
    let deque = Builtin::Collections(Collection::ArrayDeque);
    let (ty, init) = constructor(class, deque, "()V", linker)?;
    code.extend([W::StructNewDefault(ty), W::LocalTee(store), W::Call(init)]);
    put(class, queue::ITEMS, 1, [W::LocalGet(store)], &mut code);
    put(
        class,
        queue::CAPACITY,
        1,
        [W::LocalGet(capacity)],
        &mut code,
    );
    put(class, queue::HEAD, 1, [W::LocalGet(head)], &mut code);
    fields::loop_over(i, size, &mut code);
    code.extend([
        W::LocalGet(items),
        cast(array),
        W::LocalGet(head),
        W::LocalGet(i),
        W::I32Add,
        W::LocalGet(capacity),
        W::I32RemU,
        W::ArrayGet(array),
        W::LocalTee(value),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "null queue element", linker, &mut code);
    code.extend([
        W::End,
        W::LocalGet(store),
        W::LocalGet(value),
        W::StructNew(entry),
        W::Call(virtual_call(deque, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
    ]);
    fields::next(i, &mut code);
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(read),
        W::LocalSet(lock),
    ]);
    put(class, queue::MUTEX, 1, [W::LocalGet(lock)], &mut code);
    for slot in [queue::NOT_EMPTY, queue::NOT_FULL] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(read),
            W::LocalSet(value),
        ]);
        put(condition, 0, value, [W::LocalGet(lock)], &mut code);
        put(class, slot, 1, [W::LocalGet(value)], &mut code);
    }
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(class)],
            result: None,
        },
        Body::new(
            [
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ],
            code,
        ),
    ))
}
