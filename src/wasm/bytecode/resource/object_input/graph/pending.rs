//! A back-reference can be a key before its owner has its fields. Keep
//! insertions on that owner's frame until STORE, before readResolve and
//! validation. Ordinary keys are inserted immediately.
use super::*;
use crate::wasm::bytecode::collections::map::wire::insert_without_eviction;

const ACTIVE: u32 = 13;
// Frame: parent, incomplete object, first and last pending entry.
// Entry: backing map, key, value, next entry.
const PARENT: i32 = 0;
const OWNER: i32 = 1;
const FIRST: i32 = 2;
const LAST: i32 = 3;
const NEXT: i32 = 3;

fn get(array: u32, local: u32, index: i32) -> [W<'static>; 4] {
    [
        W::LocalGet(local),
        cast(array),
        W::I32Const(index),
        W::ArrayGet(array),
    ]
}

fn set(array: u32, local: u32, index: i32, value: u32) -> [W<'static>; 5] {
    [
        W::LocalGet(local),
        cast(array),
        W::I32Const(index),
        W::LocalGet(value),
        W::ArraySet(array),
    ]
}

fn node(array: u32) -> W<'static> {
    W::ArrayNewFixed {
        array_type_index: array,
        array_size: 4,
    }
}

pub(super) fn enter(stream: u32, array: u32, value: u32, frame: u32, code: &mut Vec<W<'static>>) {
    field(stream, ACTIVE, 0, code);
    code.extend([
        W::LocalGet(value),
        null(),
        null(),
        node(array),
        W::LocalSet(frame),
    ]);
    put(stream, ACTIVE, 0, [W::LocalGet(frame)], code);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
}

pub(super) fn finish<R: Read + Seek>(
    stream: u32,
    array: u32,
    frame: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::Br(2));
    exceptions::close_catch(code);
    put(stream, ACTIVE, 0, get(array, frame, PARENT), code);
    code.extend([W::Throw(exceptions::TAG), W::End]);
    put(stream, ACTIVE, 0, get(array, frame, PARENT), code);
    code.extend(get(array, frame, FIRST));
    code.extend([
        W::LocalSet(entry),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(entry),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    for index in 0..3 {
        code.extend(get(array, entry, index));
    }
    code.extend([W::Call(insert_without_eviction(linker)), W::Drop]);
    code.extend(get(array, entry, NEXT));
    code.extend([W::LocalSet(entry), W::Br(0), W::End, W::End]);
}

// The caller supplies map, key and value on the stack. The first scratch
// local persists across this collection's loop: later entries must wait at
// least as long to preserve LinkedHashMap and LinkedHashSet iteration order.
pub(super) fn insert<R: Read + Seek>(
    stream: u32,
    base: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let (wait, cursor, map, key, value) = (base, base + 1, base + 2, base + 3, base + 4);
    code.extend([W::LocalSet(value), W::LocalSet(key), W::LocalSet(map)]);
    // Walk from the innermost frame out, retaining the outermost
    // dependency of this key and all preceding keys in the collection.
    let previous = base + 5;
    code.extend([W::LocalGet(wait), W::LocalSet(previous)]);
    field(stream, ACTIVE, 0, code);
    code.extend([
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(cursor),
        W::LocalGet(previous),
        W::RefEq,
    ]);
    code.extend(get(array, cursor, OWNER));
    code.extend([
        W::LocalGet(key),
        W::RefEq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(cursor),
        W::LocalSet(wait),
        W::End,
    ]);
    code.extend(get(array, cursor, PARENT));
    code.extend([
        W::LocalSet(cursor),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(wait),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(map),
        W::LocalGet(key),
        W::LocalGet(value),
        W::Call(insert_without_eviction(linker)),
        W::Drop,
        W::Else,
        W::LocalGet(map),
        W::LocalGet(key),
        W::LocalGet(value),
        null(),
        node(array),
        W::LocalSet(cursor),
    ]);
    code.extend(get(array, wait, LAST));
    code.extend([W::LocalTee(map), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(set(array, wait, FIRST, cursor));
    code.push(W::Else);
    code.extend(set(array, map, NEXT, cursor));
    code.push(W::End);
    code.extend(set(array, wait, LAST, cursor));
    code.push(W::End);
    Ok(())
}
