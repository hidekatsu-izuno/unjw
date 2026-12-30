//! LinkedBlockingDeque with double-ended storage and scheduler-backed waits.

mod cursor;
mod storage;
pub(super) mod unbounded;

use super::{
    Class,
    Class::*,
    array_blocking_queue::{Guard, constructor, signal},
};
use crate::{
    java::classfile::{ABSTRACT, MethodRef, PUBLIC},
    wasm::bytecode::{
        collections::Class as Collections,
        concat,
        documents::{cast, field, nonnull, throw, virtual_call},
        exceptions::{self, Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
    },
};
use anyhow::Result;
use std::io::{Read, Seek};
use storage::{ITEM, Layout, NEXT, PREVIOUS, Side, put};
use wasm_encoder::{BlockType, Instruction as W, ValType};

const FIRST: u32 = 0;
const LAST: u32 = 1;
pub(in crate::wasm::bytecode) const MUTEX: u32 = 2;
pub(in crate::wasm::bytecode) const NOT_EMPTY: u32 = 3;
pub(in crate::wasm::bytecode) const NOT_FULL: u32 = 4;
const SIZE: u32 = 5;
pub(in crate::wasm::bytecode) const CAPACITY: u32 = 6;

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
];
pub(super) use cursor::FIELDS as CURSOR_FIELDS;
pub(super) use storage::NODE_FIELDS;

const LOCK: Builtin = Builtin::Concurrent(ReentrantLock);
const CONDITION: Builtin = Builtin::Concurrent(Condition);
const TIME_UNIT: Builtin = Builtin::Concurrent(TimeUnit);
const DEQUE: Builtin = Builtin::Concurrent(LinkedBlockingDeque);
const COLLECTION: Builtin = Builtin::Collections(Collections::Collection);
const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
pub(super) const ELEMENT: &str = "(Ljava/lang/Object;)Z";
pub(super) const OBJECT: &str = "()Ljava/lang/Object;";
pub(super) const INSERT: &str = "(Ljava/lang/Object;)V";
pub(super) const OFFER_TIMED: &str = "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z";
pub(super) const POLL_TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;";
const WITH_ITERATOR: &str = "()Ljava/util/Iterator;";
const WITH_SPLITERATOR: &str = "()Ljava/util/Spliterator;";
const DRAIN: &str = "(Ljava/util/Collection;)I";
const DRAIN_N: &str = "(Ljava/util/Collection;I)I";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Initial {
    Default,
    Bounded,
    Collection,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum ReadEnd {
    Peek,
    Get,
    Poll,
    Remove,
    Take,
    Timed,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum WriteEnd {
    Offer,
    Add,
    AddVoid,
    Put,
    Timed,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Init(Initial),
    AddAll,
    Read(Side, ReadEnd),
    Write(Side, WriteEnd),
    Size(bool),
    Find(Side, bool),
    Clear,
    Drain(bool),
    Iterator(Side),
    Spliterator,
    Cursor(cursor::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (BlockingDeque, "add" | "offer" | "offerFirst" | "offerLast" | "contains" | "remove" | "removeFirstOccurrence" | "removeLastOccurrence", ELEMENT) => Self::Abstract,
        (BlockingDeque, "peek" | "poll" | "element" | "remove" | "take", OBJECT) => Self::Abstract,
        (BlockingDeque, "size", "()I") => Self::Abstract,
        (BlockingDeque, "iterator", WITH_ITERATOR) => Self::Abstract,
        (BlockingDeque, "put" | "addFirst" | "addLast" | "push" | "putFirst" | "putLast", INSERT) => Self::Abstract,
        (BlockingDeque, "offer" | "offerFirst" | "offerLast", OFFER_TIMED) => Self::Abstract,
        (BlockingDeque, "takeFirst" | "takeLast", OBJECT) => Self::Abstract,
        (BlockingDeque, "poll" | "pollFirst" | "pollLast", POLL_TIMED) => Self::Abstract,
        (LinkedBlockingDeque, "<init>", "()V") => Self::Init(Initial::Default),
        (LinkedBlockingDeque, "<init>", "(I)V") => Self::Init(Initial::Bounded),
        (LinkedBlockingDeque, "<init>", "(Ljava/util/Collection;)V") => Self::Init(Initial::Collection),
        (LinkedBlockingDeque, "peek" | "peekFirst" | "peekLast", OBJECT) => Self::Read(end(name), ReadEnd::Peek),
        (LinkedBlockingDeque, "element" | "getFirst" | "getLast", OBJECT) => Self::Read(end(name), ReadEnd::Get),
        (LinkedBlockingDeque, "poll" | "pollFirst" | "pollLast", OBJECT) => Self::Read(end(name), ReadEnd::Poll),
        (LinkedBlockingDeque, "remove" | "pop" | "removeFirst" | "removeLast", OBJECT) => Self::Read(end(name), ReadEnd::Remove),
        (LinkedBlockingDeque, "take" | "takeFirst" | "takeLast", OBJECT) => Self::Read(end(name), ReadEnd::Take),
        (LinkedBlockingDeque, "poll" | "pollFirst" | "pollLast", POLL_TIMED) => Self::Read(end(name), ReadEnd::Timed),
        (LinkedBlockingDeque, "offer" | "offerFirst" | "offerLast", ELEMENT) => Self::Write(insert_end(name), WriteEnd::Offer),
        (LinkedBlockingDeque, "addAll", "(Ljava/util/Collection;)Z") => Self::AddAll,
        (LinkedBlockingDeque, "add", ELEMENT) => Self::Write(Side::Last, WriteEnd::Add),
        (LinkedBlockingDeque, "push" | "addFirst" | "addLast", INSERT) => Self::Write(insert_end(name), WriteEnd::AddVoid),
        (LinkedBlockingDeque, "put" | "putFirst" | "putLast", INSERT) => Self::Write(insert_end(name), WriteEnd::Put),
        (LinkedBlockingDeque, "offer" | "offerFirst" | "offerLast", OFFER_TIMED) => Self::Write(insert_end(name), WriteEnd::Timed),
        (LinkedBlockingDeque, "size" | "remainingCapacity", "()I") => Self::Size(name == "remainingCapacity"),
        (LinkedBlockingDeque, "contains", ELEMENT) => Self::Find(Side::First, false),
        (LinkedBlockingDeque, "remove" | "removeFirstOccurrence" | "removeLastOccurrence", ELEMENT) => Self::Find(if name == "removeLastOccurrence" { Side::Last } else { Side::First }, true),
        (LinkedBlockingDeque, "clear", "()V") => Self::Clear,
        (LinkedBlockingDeque, "drainTo", DRAIN | DRAIN_N) => Self::Drain(descriptor == DRAIN_N),
        (LinkedBlockingDeque, "iterator" | "descendingIterator", WITH_ITERATOR) => Self::Iterator(if name == "iterator" { Side::First } else { Side::Last }),
        (LinkedBlockingDeque, "spliterator", WITH_SPLITERATOR) => Self::Spliterator,
        (LinkedDequeIterator | LinkedDequeDescendingIterator, "hasNext", "()Z") => Self::Cursor(cursor::Method::HasNext),
        (LinkedDequeIterator, "next", OBJECT) => Self::Cursor(cursor::Method::Next(Side::First)),
        (LinkedDequeDescendingIterator, "next", OBJECT) => Self::Cursor(cursor::Method::Next(Side::Last)),
        (LinkedDequeIterator | LinkedDequeDescendingIterator, "remove", "()V") => Self::Cursor(cursor::Method::Remove),
    }

    pub(super) fn flags(self) -> u16 {
        if matches!(self, Self::Abstract) {
            PUBLIC | ABSTRACT
        } else {
            PUBLIC
        }
    }

    pub(super) fn guard(self) -> Option<Guard> {
        let (element, unit, owner) = match self {
            Self::Abstract
            | Self::AddAll
            | Self::Init(_)
            | Self::Cursor(cursor::Method::HasNext)
            | Self::Spliterator => return None,
            Self::Read(_, ReadEnd::Timed) => (false, Some(2), None),
            Self::Write(_, WriteEnd::Timed) => (true, Some(3), None),
            Self::Write(_, _) => (true, None, None),
            Self::Cursor(_) => (false, None, Some(DEQUE)),
            _ => (false, None, None),
        };
        // JDK put/take acquire the lock normally and check interruption only
        // if the caller has to wait. Timed variants acquire interruptibly.
        Some(Guard {
            element,
            unit,
            interruptible: unit.is_some(),
            owner,
        })
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let layout = Layout::load(linker);
        match self {
            Self::Abstract => unreachable!("abstract deque method"),
            Self::Init(initial) => init(layout, initial, linker, code),
            Self::AddAll => add_all(layout, linker, code),
            Self::Read(side, mode) => read(layout, side, mode, linker, code),
            Self::Write(side, mode) => write(layout, side, mode, linker, code),
            Self::Size(remaining) => {
                if remaining {
                    field(class, CAPACITY, 0, code);
                }
                field(class, SIZE, 0, code);
                if remaining {
                    code.push(W::I32Sub);
                }
                Ok(vec![])
            }
            Self::Find(side, remove) => find(layout, side, remove, linker, code),
            Self::Clear => clear(layout, linker, code),
            Self::Drain(limited) => drain(layout, limited, linker, code),
            Self::Iterator(side) => Ok(cursor::create(layout, side, linker, code)),
            Self::Cursor(method) => method.emit(class, layout, linker, code),
            Self::Spliterator => {
                let factory = MethodRef {
                    class: "java/util/Spliterators".into(),
                    name: "spliterator".into(),
                    descriptor: "(Ljava/util/Collection;I)Ljava/util/Spliterator;".into(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(0x1110),
                    W::Call(linker.call(class, &factory, false)?),
                ]);
                Ok(vec![])
            }
        }
    }
}

fn end(method: &str) -> Side {
    if method.ends_with("Last") {
        Side::Last
    } else {
        Side::First
    }
}

fn insert_end(method: &str) -> Side {
    if method.ends_with("First") || method == "push" {
        Side::First
    } else {
        Side::Last
    }
}

fn init<R: Read + Seek>(
    layout: Layout,
    initial: Initial,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = if matches!(initial, Initial::Default) {
        1
    } else {
        2
    };
    let bounded = matches!(initial, Initial::Bounded);
    if bounded {
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    let lock = linker.builtin_instance(LOCK);
    let init = constructor(layout.deque, LOCK, "(Z)V", linker)?;
    code.extend([
        W::StructNewDefault(lock),
        W::LocalTee(scratch),
        W::I32Const(0),
        W::Call(init),
    ]);
    put(layout.deque, MUTEX, 0, W::LocalGet(scratch), code);
    put(
        layout.deque,
        CAPACITY,
        0,
        if bounded {
            W::LocalGet(1)
        } else {
            W::I32Const(i32::MAX)
        },
        code,
    );
    let new_condition = virtual_call(
        LOCK,
        "newCondition",
        "()Ljava/util/concurrent/locks/Condition;",
        linker,
    )?;
    for slot in [NOT_EMPTY, NOT_FULL] {
        code.extend([
            W::LocalGet(0),
            cast(layout.deque),
            W::LocalGet(scratch),
            W::Call(new_condition),
            W::StructSet {
                struct_type_index: layout.deque,
                field_index: slot,
            },
        ]);
    }
    if !matches!(initial, Initial::Collection) {
        return Ok(vec![PAYLOAD]);
    }
    let iterate = virtual_call(COLLECTION, "iterator", WITH_ITERATOR, linker)?;
    let has_next = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", OBJECT, linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(iterate),
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(2),
        W::Call(next),
        W::LocalSet(3),
    ]);
    nonnull(3, linker, code);
    layout.append(Side::Last, 0, 3, 4, 5, code);
    code.extend([W::Br(0), W::End, W::End]);
    Ok(vec![PAYLOAD; 4])
}

// Build and validate the entire chain before locking the destination. This
// avoids nested deque locks and leaves the destination unchanged on nulls.
fn add_all<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    const CHAIN: u32 = 2;
    const HEAD: u32 = 3;
    const TAIL: u32 = 4;
    const OLD: u32 = 5;
    const GUARD: u32 = 6;
    const COUNT: u32 = 7;
    let class = layout.deque;
    let parent = MethodRef {
        class: "java/util/AbstractQueue".into(),
        name: "addAll".into(),
        descriptor: "(Ljava/util/Collection;)Z".into(),
    };
    let fallback = linker.special_call(class, &parent, false)?.0;
    if linker.classes.target_release() == 8 {
        code.extend([LocalGet(0), LocalGet(1), Call(fallback)]);
        return Ok(vec![]);
    }

    nonnull(1, linker, code);
    code.extend([LocalGet(0), LocalGet(1), RefEq, If(BlockType::Empty)]);
    throw(Builtin::IllegalArgumentException, linker, code);
    let create = constructor(class, DEQUE, "(Ljava/util/Collection;)V", linker)?;
    code.extend([
        End,
        StructNewDefault(linker.builtin_instance(DEQUE)),
        LocalTee(CHAIN),
        LocalGet(1),
        Call(create),
    ]);
    field(class, SIZE, CHAIN, code);
    code.extend([
        LocalTee(COUNT),
        I32Eqz,
        If(BlockType::Empty),
        I32Const(0),
        Return,
        End,
    ]);
    field(class, FIRST, CHAIN, code);
    code.push(LocalSet(HEAD));
    field(class, LAST, CHAIN, code);
    code.push(LocalSet(TAIL));
    let lock = virtual_call(LOCK, "lock", "()V", linker)?;
    let unlock = virtual_call(LOCK, "unlock", "()V", linker)?;
    field(class, MUTEX, 0, code);
    code.extend([LocalTee(GUARD), Call(lock)]);
    field(class, CAPACITY, 0, code);
    field(class, SIZE, 0, code);
    code.extend([
        I32Sub,
        LocalGet(COUNT),
        I32LtS,
        If(BlockType::Empty),
        // Preserve AbstractQueue's partial insertion on overflow.
        LocalGet(GUARD),
        Call(unlock),
        LocalGet(0),
        LocalGet(1),
        Call(fallback),
        Return,
        End,
    ]);
    exceptions::open_catch(code);
    field(class, LAST, 0, code);
    code.extend([LocalTee(OLD), RefIsNull, If(BlockType::Empty)]);
    put(class, FIRST, 0, LocalGet(HEAD), code);
    code.push(Else);
    put(layout.node, NEXT, OLD, LocalGet(HEAD), code);
    put(layout.node, PREVIOUS, HEAD, LocalGet(OLD), code);
    code.push(End);
    put(class, LAST, 0, LocalGet(TAIL), code);
    code.extend([LocalGet(0), cast(class)]);
    field(class, SIZE, 0, code);
    code.extend([
        LocalGet(COUNT),
        I32Add,
        StructSet {
            struct_type_index: class,
            field_index: SIZE,
        },
    ]);
    signal(class, 0, NOT_EMPTY, true, linker, code)?;
    code.extend([LocalGet(GUARD), Call(unlock), I32Const(1), Return]);
    exceptions::close_catch(code);
    code.extend([LocalGet(GUARD), Call(unlock), Throw(exceptions::TAG)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

fn read<R: Read + Seek>(
    layout: Layout,
    side: Side,
    mode: ReadEnd,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = matches!(mode, ReadEnd::Timed);
    let blocking = timed || matches!(mode, ReadEnd::Take);
    let cell = if timed { 3 } else { 1 };
    let result = cell + 1;
    let previous = cell + 2;
    let next = cell + 3;
    let nanos = cell + 4;
    if timed {
        convert_timeout(1, nanos, linker, code)?;
    }
    if blocking {
        code.push(W::Loop(BlockType::Empty));
    }
    field(layout.deque, side.end(), 0, code);
    code.extend([
        W::LocalTee(cell),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(layout.node, ITEM, cell, code);
    if matches!(mode, ReadEnd::Peek | ReadEnd::Get) {
        code.push(W::Return);
    } else {
        code.push(W::LocalSet(result));
        layout.unlink(0, cell, [previous, next], Some(side), code);
        if layout.bounded {
            signal(layout.deque, 0, NOT_FULL, false, linker, code)?;
        }
        code.extend([W::LocalGet(result), W::Return]);
    }
    code.push(W::End);
    if matches!(mode, ReadEnd::Get | ReadEnd::Remove) {
        throw(Builtin::NoSuchElementException, linker, code);
    } else if blocking {
        wait(
            layout.deque,
            NOT_EMPTY,
            timed.then_some(nanos),
            W::RefNull(NULL_REF),
            linker,
            code,
        )?;
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    let mut locals = vec![PAYLOAD; 4];
    if timed {
        locals.push(ValType::I64);
    }
    Ok(locals)
}

fn write<R: Read + Seek>(
    layout: Layout,
    side: Side,
    mode: WriteEnd,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = matches!(mode, WriteEnd::Timed);
    let blocking = timed || matches!(mode, WriteEnd::Put);
    let old = if timed { 4 } else { 2 };
    let nanos = old + 2;
    if timed {
        convert_timeout(2, nanos, linker, code)?;
    }
    if blocking {
        code.push(W::Loop(BlockType::Empty));
    }
    field(layout.deque, SIZE, 0, code);
    field(layout.deque, CAPACITY, 0, code);
    code.extend([W::I32LtS, W::If(BlockType::Empty)]);
    layout.append(side, 0, 1, old, old + 1, code);
    signal(layout.deque, 0, NOT_EMPTY, false, linker, code)?;
    if !matches!(mode, WriteEnd::AddVoid | WriteEnd::Put) {
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);
    if matches!(mode, WriteEnd::Add | WriteEnd::AddVoid) {
        let message = concat::word("Deque full", linker);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalStateException),
            W::Call(message),
            code,
        );
    } else if blocking {
        wait(
            layout.deque,
            NOT_FULL,
            timed.then_some(nanos),
            W::I32Const(0),
            linker,
            code,
        )?;
    } else {
        code.push(W::I32Const(0));
    }
    let mut locals = vec![PAYLOAD; 2];
    if timed {
        locals.push(ValType::I64);
    }
    Ok(locals)
}

fn convert_timeout<R: Read + Seek>(
    millis: u32,
    nanos: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(millis + 1),
        W::LocalGet(millis),
        W::Call(virtual_call(TIME_UNIT, "toNanos", "(J)J", linker)?),
        W::LocalSet(nanos),
    ]);
    Ok(())
}

fn wait<R: Read + Seek>(
    class: u32,
    slot: u32,
    timeout: Option<u32>,
    unavailable: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(nanos) = timeout {
        code.extend([
            W::LocalGet(nanos),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
            unavailable,
            W::Return,
            W::End,
        ]);
        field(class, slot, 0, code);
        code.extend([
            W::LocalGet(nanos),
            W::Call(virtual_call(CONDITION, "awaitNanos", "(J)J", linker)?),
            W::LocalSet(nanos),
        ]);
    } else {
        field(class, slot, 0, code);
        code.push(W::Call(virtual_call(CONDITION, "await", "()V", linker)?));
    }
    code.extend([W::Br(0), W::End, W::Unreachable]);
    Ok(())
}

fn find<R: Read + Seek>(
    layout: Layout,
    side: Side,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(layout.deque, side.end(), 0, code);
    code.extend([
        W::LocalSet(2),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(1),
    ]);
    field(layout.node, ITEM, 2, code);
    code.extend([
        W::Call(virtual_call(Builtin::Object, "equals", ELEMENT, linker)?),
        W::If(BlockType::Empty),
    ]);
    if remove {
        layout.unlink(0, 2, [3, 4], None, code);
        signal(layout.deque, 0, NOT_FULL, false, linker, code)?;
    }
    code.extend([W::I32Const(1), W::Return, W::End]);
    field(layout.node, side.advance(), 2, code);
    code.extend([W::LocalSet(2), W::Br(0), W::End, W::End, W::I32Const(0)]);
    Ok(vec![PAYLOAD; 3])
}

fn clear<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(layout.deque, FIRST, 0, code);
    code.extend([
        W::LocalSet(1),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(layout.node, NEXT, 1, code);
    code.push(W::LocalSet(2));
    for slot in [ITEM, PREVIOUS, NEXT] {
        put(layout.node, slot, 1, W::RefNull(NULL_REF), code);
    }
    code.extend([W::LocalGet(2), W::LocalSet(1), W::Br(0), W::End, W::End]);
    for slot in [FIRST, LAST] {
        put(layout.deque, slot, 0, W::RefNull(NULL_REF), code);
    }
    put(layout.deque, SIZE, 0, W::I32Const(0), code);
    signal(layout.deque, 0, NOT_FULL, true, linker, code)?;
    Ok(vec![PAYLOAD; 2])
}

fn drain<R: Read + Seek>(
    layout: Layout,
    limited: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let count = if limited { 3 } else { 2 };
    let limit = count + 1;
    let node = count + 2;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.push(W::End);
    field(layout.deque, SIZE, 0, code);
    code.push(W::LocalSet(limit));
    if limited {
        code.extend([
            W::LocalGet(2),
            W::LocalGet(limit),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::LocalSet(limit),
            W::End,
        ]);
    }
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(count),
        W::LocalGet(limit),
        W::I32GeS,
        W::BrIf(1),
    ]);
    field(layout.deque, FIRST, 0, code);
    code.extend([W::LocalTee(node), W::RefIsNull, W::BrIf(1), W::LocalGet(1)]);
    field(layout.node, ITEM, node, code);
    code.extend([
        W::Call(virtual_call(COLLECTION, "add", ELEMENT, linker)?),
        W::Drop,
    ]);
    layout.unlink(0, node, [node + 1, node + 2], Some(Side::First), code);
    signal(layout.deque, 0, NOT_FULL, false, linker, code)?;
    code.extend([
        W::LocalGet(count),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(count),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(count),
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD])
}
