//! Blocking queue operations over a guest-owned FIFO and a private monitor.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, MethodRef, PUBLIC},
    wasm::bytecode::{
        collections::Class as CollectionClass,
        documents::{cast, field, nonnull, throw, virtual_call},
        exceptions::{Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
    },
};

use super::{Class, future_task};

// Iterator traversal must tolerate concurrent unlinks and retain one prefetched item.
const DEQUE: Builtin = Builtin::Concurrent(Class::ConcurrentLinkedDeque);
const COLLECTION: Builtin = Builtin::Collections(CollectionClass::Collection);
const QUEUE: Builtin = Builtin::Collections(CollectionClass::Queue);
const UNIT: Builtin = Builtin::Concurrent(Class::TimeUnit);
pub(in crate::wasm::bytecode) const ITEMS: u32 = 0;
pub(in crate::wasm::bytecode) const CAPACITY: u32 = 1;
const LOCK: u32 = 2;
const INSERT: &str = "(Ljava/lang/Object;)Z";
const PUT: &str = "(Ljava/lang/Object;)V";
const OFFER_TIMED: &str = "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z";
const TAKE: &str = "()Ljava/lang/Object;";
const POLL_TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;";
const BULK: &str = "(Ljava/util/Collection;)Z";
const DRAIN: &str = "(Ljava/util/Collection;)I";
const DRAIN_LIMIT: &str = "(Ljava/util/Collection;I)I";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, PAYLOAD];

#[derive(Clone, Copy)]
pub(super) enum Wait {
    Never,
    UntilReady,
    Timed,
}

#[derive(Clone, Copy)]
pub(super) enum Initial {
    Default,
    Capacity,
    Collection,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Init(Initial),
    Offer(Wait),
    Poll(Wait),
    Capacity,
    Delegate(&'static str, &'static str),
    Filter(&'static str, &'static str),
    Remove,
    Clear,
    Drain(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::BlockingQueue, "add" | "offer" | "remove" | "contains", INSERT) => Self::Abstract,
        (Class::BlockingQueue, "put", PUT) => Self::Abstract,
        (Class::BlockingQueue, "offer", OFFER_TIMED) => Self::Abstract,
        (Class::BlockingQueue, "take", TAKE) => Self::Abstract,
        (Class::BlockingQueue, "poll", POLL_TIMED) => Self::Abstract,
        (Class::BlockingQueue, "remainingCapacity", "()I") => Self::Abstract,
        (Class::BlockingQueue, "drainTo", DRAIN | DRAIN_LIMIT) => Self::Abstract,
        (Class::LinkedBlockingQueue, "<init>", "()V") => Self::Init(Initial::Default),
        (Class::LinkedBlockingQueue, "<init>", "(I)V") => Self::Init(Initial::Capacity),
        (Class::LinkedBlockingQueue, "<init>", "(Ljava/util/Collection;)V") => Self::Init(Initial::Collection),
        (Class::LinkedBlockingQueue, "offer", INSERT) => Self::Offer(Wait::Never),
        (Class::LinkedBlockingQueue, "put", PUT) => Self::Offer(Wait::UntilReady),
        (Class::LinkedBlockingQueue, "offer", OFFER_TIMED) => Self::Offer(Wait::Timed),
        (Class::LinkedBlockingQueue, "poll", TAKE) => Self::Poll(Wait::Never),
        (Class::LinkedBlockingQueue, "take", TAKE) => Self::Poll(Wait::UntilReady),
        (Class::LinkedBlockingQueue, "poll", POLL_TIMED) => Self::Poll(Wait::Timed),
        (Class::LinkedBlockingQueue, "peek", TAKE) => Self::Delegate("peek", TAKE),
        (Class::LinkedBlockingQueue, "size", "()I") => Self::Delegate("size", "()I"),
        (Class::LinkedBlockingQueue, "contains", INSERT) => Self::Delegate("contains", INSERT),
        (Class::LinkedBlockingQueue, "iterator", "()Ljava/util/Iterator;") => Self::Delegate("iterator", "()Ljava/util/Iterator;"),
        (Class::LinkedBlockingQueue, "remove", INSERT) => Self::Remove,
        (Class::LinkedBlockingQueue, "removeAll", BULK) => Self::Filter("removeAll", BULK),
        (Class::LinkedBlockingQueue, "retainAll", BULK) => Self::Filter("retainAll", BULK),
        (Class::LinkedBlockingQueue, "removeIf", "(Ljava/util/function/Predicate;)Z") =>
            Self::Filter("removeIf", "(Ljava/util/function/Predicate;)Z"),
        (Class::LinkedBlockingQueue, "clear", "()V") => Self::Clear,
        (Class::LinkedBlockingQueue, "remainingCapacity", "()I") => Self::Capacity,
        (Class::LinkedBlockingQueue, "drainTo", DRAIN | DRAIN_LIMIT) => Self::Drain(descriptor == DRAIN_LIMIT),
    }

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Abstract) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(super) fn lock(self) -> Option<u32> {
        (!matches!(self, Self::Abstract | Self::Init(_))).then_some(LOCK)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => unreachable!("abstract queue operation"),
            Self::Init(initial) => init(class, initial, linker, code),
            Self::Offer(wait) => change(class, false, wait, linker, code),
            Self::Poll(wait) => change(class, true, wait, linker, code),
            Self::Capacity => {
                field(class, CAPACITY, 0, code);
                field(class, ITEMS, 0, code);
                code.extend([
                    W::Call(virtual_call(COLLECTION, "size", "()I", linker)?),
                    W::I32Sub,
                ]);
                Ok(Vec::new())
            }
            Self::Delegate(name, descriptor) => {
                let contract = if name == "peek" { QUEUE } else { COLLECTION };
                field(class, ITEMS, 0, code);
                if descriptor == INSERT {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(virtual_call(contract, name, descriptor, linker)?));
                Ok(Vec::new())
            }
            Self::Filter(name, descriptor) => {
                // The backing deque iterator does not know about the queue's
                // capacity monitor. Notify producers after freeing space.
                field(class, ITEMS, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(COLLECTION, name, descriptor, linker)?),
                    W::LocalTee(2),
                    W::If(BlockType::Empty),
                ]);
                signal(class, linker, code)?;
                code.extend([W::End, W::LocalGet(2)]);
                Ok(vec![ValType::I32])
            }
            Self::Remove => {
                // LinkedBlockingQueue accepts a null removal key, whereas
                // ConcurrentLinkedDeque.removeFirstOccurrence rejects it.
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                let remove = virtual_call(COLLECTION, "remove", INSERT, linker)?;
                field(class, ITEMS, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(remove),
                    W::LocalTee(2),
                    W::If(BlockType::Empty),
                ]);
                signal(class, linker, code)?;
                code.extend([W::End, W::LocalGet(2)]);
                Ok(vec![ValType::I32])
            }
            Self::Clear => {
                let clear = virtual_call(COLLECTION, "clear", "()V", linker)?;
                field(class, ITEMS, 0, code);
                code.push(W::Call(clear));
                signal(class, linker, code)?;
                Ok(Vec::new())
            }
            Self::Drain(limited) => drain(class, limited, linker, code),
        }
    }
}

fn init<R: Read + Seek>(
    class: u32,
    initial: Initial,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(initial, Initial::Capacity) {
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::I32LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    let lock = linker.builtin_instance(Builtin::Object);
    let deque = linker.builtin_instance(DEQUE);
    let constructor = linker
        .construct(
            class,
            &MethodRef {
                class: DEQUE.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            deque,
            deque,
        )?
        .expect("ConcurrentLinkedDeque constructor");
    let local = if matches!(initial, Initial::Default) {
        1
    } else {
        2
    };
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::StructNewDefault(deque),
        W::LocalTee(local),
        W::Call(constructor),
        W::LocalGet(local),
        W::StructSet {
            struct_type_index: class,
            field_index: ITEMS,
        },
        W::LocalGet(0),
        cast(class),
        W::StructNewDefault(lock),
        W::StructSet {
            struct_type_index: class,
            field_index: LOCK,
        },
        W::LocalGet(0),
        cast(class),
        if matches!(initial, Initial::Capacity) {
            W::LocalGet(1)
        } else {
            W::I32Const(i32::MAX)
        },
        W::StructSet {
            struct_type_index: class,
            field_index: CAPACITY,
        },
    ]);
    if matches!(initial, Initial::Collection) {
        let add = virtual_call(COLLECTION, "addAll", BULK, linker)?;
        code.extend([W::LocalGet(local), W::LocalGet(1), W::Call(add), W::Drop]);
    }
    Ok(vec![PAYLOAD])
}

fn change<R: Read + Seek>(
    class: u32,
    read: bool,
    wait: Wait,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = matches!(wait, Wait::Timed);
    let blocking = !matches!(wait, Wait::Never);
    let scratch = 1 + u32::from(!read) + if timed { 2 } else { 0 };
    let result = scratch;
    let timeout = scratch + 1;
    let start = scratch + 2;
    let remaining = scratch + 3;
    if !read {
        nonnull(1, linker, code);
    }
    if timed {
        let unit = scratch - 1;
        nonnull(unit, linker, code);
        let convert = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
        code.extend([
            W::LocalGet(unit),
            W::LocalGet(unit - 1),
            W::Call(convert),
            W::LocalSet(timeout),
        ]);
        future_task::clock(linker, code);
        code.push(W::LocalSet(start));
    }
    if blocking {
        let interrupted = linker.call(
            0,
            &MethodRef {
                class: "java/lang/Thread".into(),
                name: "interrupted".into(),
                descriptor: "()Z".into(),
            },
            false,
        )?;
        code.extend([W::Call(interrupted), W::If(BlockType::Empty)]);
        throw(Builtin::InterruptedException, linker, code);
        code.extend([W::End, W::Loop(BlockType::Empty)]);
    }
    field(class, ITEMS, 0, code);
    if read {
        let poll = virtual_call(QUEUE, "poll", TAKE, linker)?;
        code.extend([W::Call(poll), W::LocalTee(result), W::RefIsNull, W::I32Eqz]);
    } else {
        let size = virtual_call(COLLECTION, "size", "()I", linker)?;
        code.push(W::Call(size));
        field(class, CAPACITY, 0, code);
        code.push(W::I32LtS);
    }
    code.push(W::If(BlockType::Empty));
    if !read {
        let add = virtual_call(QUEUE, "add", INSERT, linker)?;
        field(class, ITEMS, 0, code);
        code.extend([W::LocalGet(1), W::Call(add), W::Drop]);
    }
    signal(class, linker, code)?;
    if read {
        code.push(W::LocalGet(result));
    } else if !matches!(wait, Wait::UntilReady) {
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);
    if timed {
        code.extend([
            W::LocalGet(timeout),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        reply_unavailable(read, code);
        code.extend([W::Return, W::End, W::LocalGet(timeout)]);
        future_task::clock(linker, code);
        code.extend([
            W::LocalGet(start),
            W::I64Sub,
            W::I64Sub,
            W::LocalTee(remaining),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        reply_unavailable(read, code);
        code.extend([W::Return, W::End]);
        let wait = virtual_call(Builtin::Object, "wait", "(JI)V", linker)?;
        field(class, LOCK, 0, code);
        code.extend([
            W::LocalGet(remaining),
            W::I64Const(1_000_000),
            W::I64DivU,
            W::LocalGet(remaining),
            W::I64Const(1_000_000),
            W::I64RemU,
            W::I32WrapI64,
            W::Call(wait),
        ]);
    } else if blocking {
        let wait = virtual_call(Builtin::Object, "wait", "()V", linker)?;
        field(class, LOCK, 0, code);
        code.push(W::Call(wait));
    }
    if blocking {
        code.extend([W::Br(0), W::End]);
    }
    if !matches!((read, wait), (false, Wait::UntilReady)) {
        reply_unavailable(read, code);
    }
    Ok(if timed {
        vec![PAYLOAD, ValType::I64, ValType::I64, ValType::I64]
    } else {
        vec![PAYLOAD]
    })
}

fn reply_unavailable(read: bool, code: &mut Vec<W<'static>>) {
    code.push(if read {
        W::RefNull(NULL_REF)
    } else {
        W::I32Const(0)
    });
}

fn signal<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let signal = virtual_call(Builtin::Object, "notifyAll", "()V", linker)?;
    field(class, LOCK, 0, code);
    code.push(W::Call(signal));
    Ok(())
}

fn drain<R: Read + Seek>(
    class: u32,
    limited: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let count = if limited { 3 } else { 2 };
    let item = count + 1;
    let size = count + 2;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.push(W::End);
    let length = virtual_call(COLLECTION, "size", "()I", linker)?;
    field(class, ITEMS, 0, code);
    code.extend([
        W::Call(length),
        W::LocalSet(size),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(count),
        W::LocalGet(size),
        W::I32GeS,
        W::BrIf(1),
    ]);
    if limited {
        code.extend([W::LocalGet(count), W::LocalGet(2), W::I32GeS, W::BrIf(1)]);
    }
    let peek = virtual_call(QUEUE, "peek", TAKE, linker)?;
    let poll = virtual_call(QUEUE, "poll", TAKE, linker)?;
    let add = virtual_call(COLLECTION, "add", INSERT, linker)?;
    field(class, ITEMS, 0, code);
    code.extend([
        W::Call(peek),
        W::LocalTee(item),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(item),
        W::Call(add),
        W::Drop,
    ]);
    field(class, ITEMS, 0, code);
    code.extend([W::Call(poll), W::Drop]);
    signal(class, linker, code)?;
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
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32])
}

pub(in crate::wasm::bytecode) fn class_signature(owner: &str) -> Option<&'static str> {
    match owner {
        "java/util/concurrent/TransferQueue" => Some(
            "<E:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/BlockingQueue<TE;>;",
        ),
        "java/util/concurrent/LinkedTransferQueue" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/TransferQueue<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/BlockingQueue" => {
            Some("<E:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Queue<TE;>;")
        }
        "java/util/concurrent/BlockingDeque" => Some(
            "<E:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/BlockingQueue<TE;>;Ljava/util/Deque<TE;>;",
        ),
        "java/util/concurrent/LinkedBlockingDeque" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/BlockingDeque<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/ConcurrentLinkedDeque" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractCollection<TE;>;Ljava/util/Deque<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/LinkedBlockingQueue" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/BlockingQueue<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/PriorityBlockingQueue" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/BlockingQueue<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/SynchronousQueue" => Some(
            "<E:Ljava/lang/Object;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/BlockingQueue<TE;>;Ljava/io/Serializable;",
        ),
        "java/util/concurrent/Delayed" => {
            Some("Ljava/lang/Object;Ljava/lang/Comparable<Ljava/util/concurrent/Delayed;>;")
        }
        "java/util/concurrent/DelayQueue" => Some(
            "<E::Ljava/util/concurrent/Delayed;>Ljava/util/AbstractQueue<TE;>;Ljava/util/concurrent/BlockingQueue<TE;>;",
        ),
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn signature(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static str> {
    class_signature(owner)?;
    match (name, descriptor) {
        ("<init>", "(Ljava/util/Collection;)V") => Some("(Ljava/util/Collection<+TE;>;)V"),
        ("tryTransfer" | "add" | "offer" | "offerFirst" | "offerLast", INSERT) => Some("(TE;)Z"),
        ("transfer" | "put" | "putFirst" | "putLast" | "addFirst" | "addLast" | "push", PUT) => {
            Some("(TE;)V")
        }
        ("tryTransfer" | "offer" | "offerFirst" | "offerLast", OFFER_TIMED) => {
            Some("(TE;JLjava/util/concurrent/TimeUnit;)Z")
        }
        (
            "take" | "peek" | "poll" | "remove" | "element" | "pop" | "takeFirst" | "takeLast"
            | "peekFirst" | "peekLast" | "pollFirst" | "pollLast" | "getFirst" | "getLast"
            | "removeFirst" | "removeLast",
            TAKE,
        ) => Some("()TE;"),
        ("poll" | "pollFirst" | "pollLast", POLL_TIMED) => {
            Some("(JLjava/util/concurrent/TimeUnit;)TE;")
        }
        ("drainTo", DRAIN) => Some("(Ljava/util/Collection<-TE;>;)I"),
        ("drainTo", DRAIN_LIMIT) => Some("(Ljava/util/Collection<-TE;>;I)I"),
        ("iterator" | "descendingIterator", "()Ljava/util/Iterator;") => {
            Some("()Ljava/util/Iterator<TE;>;")
        }
        ("spliterator", "()Ljava/util/Spliterator;") => Some("()Ljava/util/Spliterator<TE;>;"),
        ("add" | "offer", "(Ljava/util/concurrent/Delayed;)Z") => Some("(TE;)Z"),
        ("put", "(Ljava/util/concurrent/Delayed;)V") => Some("(TE;)V"),
        ("offer", "(Ljava/util/concurrent/Delayed;JLjava/util/concurrent/TimeUnit;)Z") => {
            Some("(TE;JLjava/util/concurrent/TimeUnit;)Z")
        }
        ("take" | "peek" | "poll", "()Ljava/util/concurrent/Delayed;") => Some("()TE;"),
        ("poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/Delayed;") => {
            Some("(JLjava/util/concurrent/TimeUnit;)TE;")
        }
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    class_signature(owner)?;
    if matches!(
        owner,
        "java/util/concurrent/LinkedTransferQueue" | "java/util/concurrent/TransferQueue"
    ) {
        return match (name, descriptor) {
            ("transfer", PUT)
            | ("tryTransfer", OFFER_TIMED)
            | ("take", TAKE)
            | ("poll", POLL_TIMED) => Some(&["java/lang/InterruptedException"]),
            _ => None,
        };
    }
    if owner == "java/util/concurrent/DelayQueue" {
        return match (name, descriptor) {
            ("take", "()Ljava/util/concurrent/Delayed;")
            | ("poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/Delayed;") => {
                Some(&["java/lang/InterruptedException"])
            }
            _ => None,
        };
    }
    if owner == "java/util/concurrent/PriorityBlockingQueue" {
        return match (name, descriptor) {
            ("take", TAKE) | ("poll", POLL_TIMED) => Some(&["java/lang/InterruptedException"]),
            _ => None,
        };
    }
    if owner == "java/util/concurrent/ConcurrentLinkedDeque" {
        return None;
    }
    match (name, descriptor) {
        ("put" | "putFirst" | "putLast", PUT)
        | ("offer" | "offerFirst" | "offerLast", OFFER_TIMED)
        | ("take" | "takeFirst" | "takeLast", TAKE)
        | ("poll" | "pollFirst" | "pollLast", POLL_TIMED) => {
            Some(&["java/lang/InterruptedException"])
        }
        _ => None,
    }
}
