//! Unbounded blocking queue with Java's binary heap ordering.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    documents::{cast, field, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};

use super::{Class, blocking_queue::Wait, delay_queue};

mod split;

pub(super) use split::FIELDS as SPLITERATOR_FIELDS;
use split::{ADVANCE, COVARIANT_SPLIT, EACH, SPLIT};

pub(in crate::wasm::bytecode) const HEAP: u32 = 0;
const LOCK: u32 = 1;
const ARRAY: u32 = 1;
const CURSOR: u32 = 2;
const LAST: u32 = 3;
const REF: &str = "()Ljava/lang/Object;";
const INSERT: &str = "(Ljava/lang/Object;)Z";
const IGNORE: &str = "(Ljava/lang/Object;)V";
const DRAIN: &str = "(Ljava/util/Collection;)I";
const LIMITED: &str = "(Ljava/util/Collection;I)I";
const COPY: &str = "(Ljava/util/Collection;)V";
const COMPARATOR: &str = "(ILjava/util/Comparator;)V";
const TYPED_ARRAY: &str = "([Ljava/lang/Object;)[Ljava/lang/Object;";
const ARRAY_RESULT: &str = "()[Ljava/lang/Object;";
const QUEUE: Builtin = Builtin::Concurrent(Class::PriorityBlockingQueue);
const PRIORITY: Builtin = Builtin::Collections(Collection::PriorityQueue);
const ITERATOR: Builtin = Builtin::Concurrent(Class::PriorityBlockingIterator);
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(&'static str, u32),
    Add(bool),
    Take(Wait),
    Capacity,
    Delegate(&'static str, &'static str, bool),
    Drain(bool),
    Iterator,
    HasNext,
    Next,
    Remove,
    RemoveIdentity,
    IteratorRemaining,
    Spliterator(split::Method),
    CovariantSplit,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::PriorityBlockingQueue, "<init>", "()V") => Self::Init("()V", 0),
        (Class::PriorityBlockingQueue, "<init>", "(I)V") => Self::Init("(I)V", 1),
        (Class::PriorityBlockingQueue, "<init>", COMPARATOR) => Self::Init(COMPARATOR, 2),
        (Class::PriorityBlockingQueue, "<init>", COPY) => Self::Init(COPY, 1),
        (Class::PriorityBlockingQueue, "add" | "offer", INSERT) => Self::Add(false),
        (Class::PriorityBlockingQueue, "offer", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z") => Self::Add(false),
        (Class::PriorityBlockingQueue, "put", IGNORE) => Self::Add(true),
        (Class::PriorityBlockingQueue, "poll", REF) => Self::Take(Wait::Never),
        (Class::PriorityBlockingQueue, "take", REF) => Self::Take(Wait::UntilReady),
        (Class::PriorityBlockingQueue, "poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => Self::Take(Wait::Timed),
        (Class::PriorityBlockingQueue, "remainingCapacity", "()I") => Self::Capacity,
        (Class::PriorityBlockingQueue, "size", "()I") => Self::Delegate("size", "()I", false),
        (Class::PriorityBlockingQueue, "clear", "()V") => Self::Delegate("clear", "()V", false),
        (Class::PriorityBlockingQueue, "peek", REF) => Self::Delegate("peek", REF, false),
        (Class::PriorityBlockingQueue, "comparator", "()Ljava/util/Comparator;") =>
            Self::Delegate("comparator", "()Ljava/util/Comparator;", false),
        (Class::PriorityBlockingQueue, "remove" | "contains", INSERT) =>
            Self::Delegate(if name == "remove" { "remove" } else { "contains" }, INSERT, true),
        (Class::PriorityBlockingQueue, "toArray", ARRAY_RESULT) => Self::Delegate("toArray", ARRAY_RESULT, false),
        (Class::PriorityBlockingQueue, "toArray", TYPED_ARRAY) => Self::Delegate("toArray", TYPED_ARRAY, true),
        (Class::PriorityBlockingQueue, "drainTo", DRAIN | LIMITED) => Self::Drain(descriptor == LIMITED),
        (Class::PriorityBlockingQueue, "iterator", "()Ljava/util/Iterator;") => Self::Iterator,
        (Class::PriorityBlockingQueue, "spliterator", SPLIT) => Self::Spliterator(split::Method::Create),
        (Class::PriorityBlockingQueue, "removeEQ", IGNORE) => Self::RemoveIdentity,
        (Class::PriorityBlockingIterator, "hasNext", "()Z") => Self::HasNext,
        (Class::PriorityBlockingIterator, "next", REF) => Self::Next,
        (Class::PriorityBlockingIterator, "remove", "()V") => Self::Remove,
        (Class::PriorityBlockingIterator, "forEachRemaining", EACH) => Self::IteratorRemaining,
        (Class::PriorityBlockingSpliterator, "trySplit", SPLIT) => Self::Spliterator(split::Method::Split),
        (Class::PriorityBlockingSpliterator, "trySplit", COVARIANT_SPLIT) => Self::CovariantSplit,
        (Class::PriorityBlockingSpliterator, "estimateSize", "()J") => Self::Spliterator(split::Method::Estimate),
        (Class::PriorityBlockingSpliterator, "characteristics", "()I") => Self::Spliterator(split::Method::Characteristics),
        (Class::PriorityBlockingSpliterator, "tryAdvance", ADVANCE) => Self::Spliterator(split::Method::Advance(false)),
        (Class::PriorityBlockingSpliterator, "forEachRemaining", EACH) => Self::Spliterator(split::Method::Advance(true)),
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::IteratorRemaining | Self::CovariantSplit => 11,
            _ => 8,
        }
    }

    pub(super) fn flags(self) -> u16 {
        if matches!(self, Self::RemoveIdentity) {
            0
        } else {
            crate::java::classfile::PUBLIC
        }
    }

    pub(super) fn lock(self) -> Option<u32> {
        matches!(
            self,
            Self::Add(_)
                | Self::Take(_)
                | Self::Delegate(..)
                | Self::Drain(_)
                | Self::RemoveIdentity
        )
        .then_some(LOCK)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        queue: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(descriptor, count) => init(queue, descriptor, count, linker, code),
            Self::Add(discard) => {
                let offer = virtual_call(PRIORITY, "offer", INSERT, linker)?;
                let signal = virtual_call(Builtin::Object, "notifyAll", "()V", linker)?;
                field(queue, HEAP, 0, code);
                code.extend([W::LocalGet(1), W::Call(offer), W::Drop]);
                field(queue, LOCK, 0, code);
                code.push(W::Call(signal));
                if !discard {
                    code.push(W::I32Const(1));
                }
                Ok(vec![])
            }
            Self::Take(wait) => delay_queue::take(queue, wait, false, linker, code),
            Self::Drain(limited) => delay_queue::drain(queue, limited, false, linker, code),
            Self::Capacity => {
                code.push(W::I32Const(i32::MAX));
                Ok(vec![])
            }
            Self::Delegate(name, descriptor, argument) => {
                let call = virtual_call(PRIORITY, name, descriptor, linker)?;
                field(queue, HEAP, 0, code);
                if argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(call));
                Ok(vec![])
            }
            Self::Iterator => {
                let snapshot = virtual_call(QUEUE, "toArray", ARRAY_RESULT, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::Call(snapshot),
                    W::I32Const(0),
                    W::I32Const(-1),
                    W::StructNew(linker.builtin_instance(ITERATOR)),
                ]);
                Ok(vec![])
            }
            Self::RemoveIdentity => {
                let remove = collections::priority_queue_remove_identity(linker)?;
                field(queue, HEAP, 0, code);
                code.extend([W::LocalGet(1), W::Call(remove)]);
                Ok(vec![])
            }
            Self::HasNext | Self::Next | Self::Remove => iterate(self, queue, linker, code),
            Self::IteratorRemaining => split::iterator_remaining(queue, linker, code),
            Self::Spliterator(operation) => split::emit(operation, queue, linker, code),
            Self::CovariantSplit => split::emit(split::Method::Split, queue, linker, code),
        }
    }
}

fn init<R: Read + Seek>(
    queue: u32,
    descriptor: &str,
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (heap, initialize) = collections::constructor(queue, PRIORITY, descriptor, linker)?;
    let local = count + 1;
    code.extend([
        W::LocalGet(0),
        cast(queue),
        W::StructNewDefault(heap),
        W::LocalTee(local),
    ]);
    if descriptor == COPY {
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(queue)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        field(queue, HEAP, 1, code);
        code.extend([W::Else, W::LocalGet(1), W::End]);
    } else {
        code.extend((1..=count).map(W::LocalGet));
    }
    code.extend([
        W::Call(initialize),
        W::LocalGet(local),
        W::StructSet {
            struct_type_index: queue,
            field_index: HEAP,
        },
        W::LocalGet(0),
        cast(queue),
        W::StructNewDefault(linker.builtin_instance(Builtin::Object)),
        W::StructSet {
            struct_type_index: queue,
            field_index: LOCK,
        },
    ]);
    Ok(vec![PAYLOAD])
}

fn iterate<R: Read + Seek>(
    operation: Method,
    iterator: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = split::reference_array(linker)?;
    if matches!(operation, Method::Remove) {
        field(iterator, LAST, 0, code);
        code.extend([
            W::LocalTee(1),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalStateException, linker, code);
        code.push(W::End);
        let method = crate::java::classfile::MethodRef {
            class: QUEUE.name().into(),
            name: "removeEQ".into(),
            descriptor: IGNORE.into(),
        };
        let remove = linker.virtual_call(iterator, &method, false)?.0;
        field(iterator, 0, 0, code);
        field(iterator, ARRAY, 0, code);
        code.extend([
            cast(array),
            W::LocalGet(1),
            W::ArrayGet(array),
            W::Call(remove),
        ]);
        code.extend([
            W::LocalGet(0),
            cast(iterator),
            W::I32Const(-1),
            W::StructSet {
                struct_type_index: iterator,
                field_index: LAST,
            },
        ]);
        return Ok(vec![ValType::I32]);
    }
    field(iterator, CURSOR, 0, code);
    if matches!(operation, Method::Next) {
        code.push(W::LocalTee(1));
    }
    field(iterator, ARRAY, 0, code);
    code.extend([cast(array), W::ArrayLen, W::I32LtU]);
    if matches!(operation, Method::HasNext) {
        return Ok(vec![]);
    }
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    throw(Builtin::NoSuchElementException, linker, code);
    code.push(W::End);
    code.extend([
        W::LocalGet(0),
        cast(iterator),
        W::LocalGet(1),
        W::StructSet {
            struct_type_index: iterator,
            field_index: LAST,
        },
        W::LocalGet(0),
        cast(iterator),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Add,
        W::StructSet {
            struct_type_index: iterator,
            field_index: CURSOR,
        },
    ]);
    field(iterator, ARRAY, 0, code);
    code.extend([cast(array), W::LocalGet(1), W::ArrayGet(array)]);
    Ok(vec![ValType::I32])
}
