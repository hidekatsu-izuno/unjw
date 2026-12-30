//! Bounded FIFO queues using the guest reentrant lock and its conditions.

use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{
    collections::Class as Collections,
    documents::{field, throw, virtual_call},
    link::CONSTRUCTOR,
};

const QUEUE: Builtin = Builtin::Concurrent(ArrayBlockingQueue);
const ENTRY: Builtin = Builtin::Concurrent(ArrayQueueEntry);
const CURSOR: Builtin = Builtin::Concurrent(ArrayQueueIterator);
const LOCK: Builtin = Builtin::Concurrent(ReentrantLock);
const CONDITION: Builtin = Builtin::Concurrent(Condition);
const TIME_UNIT: Builtin = Builtin::Concurrent(TimeUnit);
const DEQUE: Builtin = Builtin::Collections(Collections::ArrayDeque);
const COLLECTION: Builtin = Builtin::Collections(Collections::Collection);
const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
const NEXT: &str = "()Ljava/lang/Object;";
const ELEMENT: &str = "(Ljava/lang/Object;)Z";
const TIMED_OFFER: &str = "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z";
const TIMED_POLL: &str = "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;";
const WITH_ITERATOR: &str = "()Ljava/util/Iterator;";
const SPLIT: &str = "()Ljava/util/Spliterator;";
const DRAIN: &str = "(Ljava/util/Collection;)I";
const DRAIN_N: &str = "(Ljava/util/Collection;I)I";
const ARRAY: &str = "()[Ljava/lang/Object;";

pub(in crate::wasm::bytecode) const ITEMS: u32 = 0;
pub(in crate::wasm::bytecode) const CAPACITY: u32 = 1;
pub(in crate::wasm::bytecode) const MUTEX: u32 = 2;
pub(in crate::wasm::bytecode) const NOT_EMPTY: u32 = 3;
pub(in crate::wasm::bytecode) const NOT_FULL: u32 = 4;
const OWNER: u32 = 0;
const SNAPSHOT: u32 = 1;
const POSITION: u32 = 2;
const LAST: u32 = 3;

// Keep the logical ring position for Java serialization. The backing deque
// can resize or compact independently of the fixed-capacity Java array.
pub(in crate::wasm::bytecode) const HEAD: u32 = 5;
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];
pub(super) const ENTRY_FIELDS: &[ValType] = &[PAYLOAD];
pub(super) const ITERATOR_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Wait {
    Immediate,
    Indefinite,
    Timed,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init(u8),
    Change { read: bool, wait: Wait },
    Size(bool),
    Peek,
    Find(bool),
    Clear,
    Drain(bool),
    Iterator,
    Split,
    HasNext,
    Next,
    RemoveEntry,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ArrayBlockingQueue, "<init>", "(I)V") => Self::Init(1),
        (ArrayBlockingQueue, "<init>", "(IZ)V") => Self::Init(2),
        (ArrayBlockingQueue, "<init>", "(IZLjava/util/Collection;)V") => Self::Init(3),
        (ArrayBlockingQueue, "offer", ELEMENT) => Self::Change { read: false, wait: Wait::Immediate },
        (ArrayBlockingQueue, "put", "(Ljava/lang/Object;)V") => Self::Change { read: false, wait: Wait::Indefinite },
        (ArrayBlockingQueue, "offer", TIMED_OFFER) => Self::Change { read: false, wait: Wait::Timed },
        (ArrayBlockingQueue, "poll", NEXT) => Self::Change { read: true, wait: Wait::Immediate },
        (ArrayBlockingQueue, "take", NEXT) => Self::Change { read: true, wait: Wait::Indefinite },
        (ArrayBlockingQueue, "poll", TIMED_POLL) => Self::Change { read: true, wait: Wait::Timed },
        (ArrayBlockingQueue, "peek", NEXT) => Self::Peek,
        (ArrayBlockingQueue, "size" | "remainingCapacity", "()I") => Self::Size(name == "remainingCapacity"),
        (ArrayBlockingQueue, "contains" | "remove", ELEMENT) => Self::Find(name == "remove"),
        (ArrayBlockingQueue, "clear", "()V") => Self::Clear,
        (ArrayBlockingQueue, "drainTo", DRAIN | DRAIN_N) => Self::Drain(descriptor == DRAIN_N),
        (ArrayBlockingQueue, "iterator", WITH_ITERATOR) => Self::Iterator,
        (ArrayBlockingQueue, "spliterator", SPLIT) => Self::Split,
        (ArrayQueueIterator, "hasNext", "()Z") => Self::HasNext,
        (ArrayQueueIterator, "next", NEXT) => Self::Next,
        (ArrayQueueIterator, "remove", "()V") => Self::RemoveEntry,
    }

    pub(super) fn guard(self) -> Option<Guard> {
        let (element, unit, interruptible, owner) = match self {
            Self::Init(_) | Self::HasNext | Self::Next | Self::Split => return None,
            Self::Change { read, wait } => (
                !read,
                matches!(wait, Wait::Timed).then_some(if read { 2 } else { 3 }),
                !matches!(wait, Wait::Immediate),
                None,
            ),
            Self::RemoveEntry => (false, None, false, Some(QUEUE)),
            _ => (false, None, false, None),
        };
        Some(Guard {
            element,
            unit,
            interruptible,
            owner,
        })
    }
}

pub(in crate::wasm::bytecode) struct Guard {
    pub(super) element: bool,
    pub(super) unit: Option<u32>,
    pub(super) interruptible: bool,
    pub(super) owner: Option<Builtin>,
}

impl Guard {
    pub(in crate::wasm::bytecode) fn wrap<R: Read + Seek>(
        self,
        class: u32,
        signature: &Signature,
        target: u32,
        linker: &mut Linker<R>,
    ) -> Result<Body> {
        let lock = signature.params.len() as u32;
        let failure = lock + 1;
        let mut code = Vec::new();
        nonnull(0, linker, &mut code);
        if self.element {
            nonnull(1, linker, &mut code);
        }
        if let Some(unit) = self.unit {
            nonnull(unit, linker, &mut code);
        }
        let acquire = if self.interruptible {
            "lockInterruptibly"
        } else {
            "lock"
        };
        if let Some(owner) = self.owner {
            let queue = linker.classes.load_builtin(owner);
            field(class, OWNER, 0, &mut code);
            code.extend([
                cast(queue),
                W::StructGet {
                    struct_type_index: queue,
                    field_index: MUTEX,
                },
            ]);
        } else {
            field(class, MUTEX, 0, &mut code);
        }
        code.extend([
            W::LocalTee(lock),
            W::Call(virtual_call(LOCK, acquire, "()V", linker)?),
        ]);
        let release = virtual_call(LOCK, "unlock", "()V", linker)?;
        exceptions::open_catch(&mut code);
        code.extend((0..lock).map(W::LocalGet));
        code.extend([
            W::Call(target),
            W::LocalGet(lock),
            W::Call(release),
            W::Return,
        ]);
        exceptions::close_catch(&mut code);
        code.extend([
            W::LocalSet(failure),
            W::LocalGet(lock),
            W::Call(release),
            W::LocalGet(failure),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        Ok(Body::new([PAYLOAD; 2], code))
    }
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(parameters) => init(class, parameters, linker, code),
            Self::Change { read, wait } => change(class, read, wait, linker, code),
            Self::Size(remaining) => {
                if remaining {
                    field(class, CAPACITY, 0, code);
                }
                field(class, ITEMS, 0, code);
                code.push(W::Call(virtual_call(DEQUE, "size", "()I", linker)?));
                if remaining {
                    code.push(W::I32Sub);
                }
                Ok(vec![])
            }
            Self::Peek => {
                field(class, ITEMS, 0, code);
                code.extend([
                    W::Call(virtual_call(DEQUE, "peek", NEXT, linker)?),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                ]);
                field(linker.classes.load_builtin(ENTRY), 0, 1, code);
                code.push(W::End);
                Ok(vec![PAYLOAD])
            }
            Self::Find(remove) => find(class, remove, linker, code),
            Self::Clear => {
                let mut size = Vec::new();
                field(class, ITEMS, 0, &mut size);
                size.push(W::Call(virtual_call(DEQUE, "size", "()I", linker)?));
                advance_head(class, 0, size, code);
                field(class, ITEMS, 0, code);
                code.push(W::Call(virtual_call(DEQUE, "clear", "()V", linker)?));
                signal(class, 0, NOT_FULL, true, linker, code)?;
                Ok(vec![])
            }
            Self::Drain(limited) => drain(class, limited, linker, code),
            Self::Iterator => {
                code.push(W::LocalGet(0));
                snapshot(class, linker, code)?;
                code.extend([
                    W::I32Const(0),
                    W::RefNull(NULL_REF),
                    W::StructNew(linker.builtin_instance(CURSOR)),
                ]);
                Ok(vec![])
            }
            Self::Split => {
                let factory = MethodRef {
                    class: "java/util/Spliterators".into(),
                    name: "spliterator".into(),
                    descriptor: "(Ljava/util/Collection;I)Ljava/util/Spliterator;".into(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(0x1110), // CONCURRENT | NONNULL | ORDERED
                    W::Call(linker.call(class, &factory, false)?),
                ]);
                Ok(vec![])
            }
            Self::HasNext | Self::Next => iterate(class, matches!(self, Self::Next), linker, code),
            Self::RemoveEntry => remove_entry(class, linker, code),
        }
    }
}

fn init<R: Read + Seek>(
    class: u32,
    parameters: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let lock = u32::from(parameters) + 1;
    let deque = lock + 1;
    let iterator = lock + 2;
    let value = lock + 3;
    let lock_type = linker.builtin_instance(LOCK);
    let deque_type = linker.builtin_instance(DEQUE);
    let lock_init = constructor(class, LOCK, "(Z)V", linker)?;
    let deque_init = constructor(class, DEQUE, "()V", linker)?;
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::End,
        W::StructNewDefault(lock_type),
        W::LocalTee(lock),
        if parameters >= 2 {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
        W::Call(lock_init),
        W::StructNewDefault(deque_type),
        W::LocalTee(deque),
        W::Call(deque_init),
    ]);
    store(class, 0, ITEMS, W::LocalGet(deque), code);
    store(class, 0, CAPACITY, W::LocalGet(1), code);
    store(class, 0, MUTEX, W::LocalGet(lock), code);
    let condition = virtual_call(
        LOCK,
        "newCondition",
        "()Ljava/util/concurrent/locks/Condition;",
        linker,
    )?;
    for slot in [NOT_EMPTY, NOT_FULL] {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(lock),
            W::Call(condition),
            set(class, slot),
        ]);
    }
    if parameters == 3 {
        let iterate = virtual_call(COLLECTION, "iterator", WITH_ITERATOR, linker)?;
        let has_next = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
        let next = virtual_call(ITERATOR, "next", NEXT, linker)?;
        let size = virtual_call(DEQUE, "size", "()I", linker)?;
        let add = virtual_call(DEQUE, "add", ELEMENT, linker)?;
        let entry = linker.builtin_instance(ENTRY);
        code.extend([
            W::LocalGet(3),
            W::Call(iterate),
            W::LocalSet(iterator),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(iterator),
            W::Call(has_next),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(iterator),
            W::Call(next),
            W::LocalSet(value),
        ]);
        nonnull(value, linker, code);
        code.extend([
            W::LocalGet(deque),
            W::Call(size),
            W::LocalGet(1),
            W::I32GeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.extend([
            W::End,
            W::LocalGet(deque),
            W::LocalGet(value),
            W::StructNew(entry),
            W::Call(add),
            W::Drop,
            W::Br(0),
            W::End,
            W::End,
        ]);
        Ok(vec![PAYLOAD; 4])
    } else {
        Ok(vec![PAYLOAD; 2])
    }
}

fn change<R: Read + Seek>(
    class: u32,
    read: bool,
    wait: Wait,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = matches!(wait, Wait::Timed);
    let blocking = !matches!(wait, Wait::Immediate);
    let result = 1 + u32::from(!read) + if timed { 2 } else { 0 };
    let nanos = result + u32::from(read);
    if timed {
        let unit = result - 1;
        code.extend([
            W::LocalGet(unit),
            W::LocalGet(unit - 1),
            W::Call(virtual_call(TIME_UNIT, "toNanos", "(J)J", linker)?),
            W::LocalSet(nanos),
        ]);
    }
    if blocking {
        code.push(W::Loop(BlockType::Empty));
    }
    field(class, ITEMS, 0, code);
    if read {
        code.extend([
            W::Call(virtual_call(DEQUE, "poll", NEXT, linker)?),
            W::LocalTee(result),
            W::RefIsNull,
            W::I32Eqz,
        ]);
    } else {
        code.push(W::Call(virtual_call(DEQUE, "size", "()I", linker)?));
        field(class, CAPACITY, 0, code);
        code.push(W::I32LtS);
    }
    code.push(W::If(BlockType::Empty));
    if !read {
        field(class, ITEMS, 0, code);
        code.extend([
            W::LocalGet(1),
            W::StructNew(linker.builtin_instance(ENTRY)),
            W::Call(virtual_call(DEQUE, "add", ELEMENT, linker)?),
            W::Drop,
        ]);
    }
    if read {
        advance_head(class, 0, [W::I32Const(1)], code);
    }
    let awakened = if read { NOT_FULL } else { NOT_EMPTY };
    signal(class, 0, awakened, false, linker, code)?;
    if read {
        field(linker.classes.load_builtin(ENTRY), 0, result, code);
    } else if !matches!(wait, Wait::Indefinite) {
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);

    let condition = if read { NOT_EMPTY } else { NOT_FULL };
    if timed {
        code.extend([
            W::LocalGet(nanos),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        unavailable(read, code);
        code.extend([W::Return, W::End]);
        field(class, condition, 0, code);
        code.extend([
            W::LocalGet(nanos),
            W::Call(virtual_call(CONDITION, "awaitNanos", "(J)J", linker)?),
            W::LocalSet(nanos),
        ]);
    } else if blocking {
        field(class, condition, 0, code);
        code.push(W::Call(virtual_call(CONDITION, "await", "()V", linker)?));
    }
    if blocking {
        code.extend([W::Br(0), W::End, W::Unreachable]);
    } else {
        unavailable(read, code);
    }
    let mut locals = Vec::new();
    if read {
        locals.push(PAYLOAD);
    }
    if timed {
        locals.push(ValType::I64);
    }
    Ok(locals)
}

fn unavailable(read: bool, code: &mut Vec<W<'static>>) {
    code.push(if read {
        W::RefNull(NULL_REF)
    } else {
        W::I32Const(0)
    });
}

fn find<R: Read + Seek>(
    class: u32,
    remove: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CONTENTS: u32 = 2;
    const INDEX: u32 = 3;
    const ELEMENT_NODE: u32 = 4;
    let references = reference_array(linker)?;
    let entry = linker.classes.load_builtin(ENTRY);
    let equals = virtual_call(Builtin::Object, "equals", ELEMENT, linker)?;
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    snapshot(class, linker, code)?;
    code.extend([
        W::LocalSet(CONTENTS),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    has_index(CONTENTS, INDEX, references, code);
    code.extend([
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CONTENTS),
        cast(references),
        W::LocalGet(INDEX),
        W::ArrayGet(references),
        W::LocalSet(ELEMENT_NODE),
        W::LocalGet(1),
    ]);
    field(entry, 0, ELEMENT_NODE, code);
    code.extend([W::Call(equals), W::If(BlockType::Empty)]);
    if remove {
        remove_node(class, 0, ELEMENT_NODE, linker, code)?;
    } else {
        code.push(W::I32Const(1));
    }
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn drain<R: Read + Seek>(
    class: u32,
    limited: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let count = if limited { 3 } else { 2 };
    let item = count + 1;
    let peek = virtual_call(DEQUE, "peek", NEXT, linker)?;
    let poll = virtual_call(DEQUE, "poll", NEXT, linker)?;
    let add = virtual_call(COLLECTION, "add", ELEMENT, linker)?;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    if limited {
        code.extend([W::LocalGet(count), W::LocalGet(2), W::I32GeS, W::BrIf(1)]);
    }
    field(class, ITEMS, 0, code);
    code.extend([
        W::Call(peek),
        W::LocalTee(item),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(1),
    ]);
    field(linker.classes.load_builtin(ENTRY), 0, item, code);
    code.extend([W::Call(add), W::Drop]);
    field(class, ITEMS, 0, code);
    code.extend([W::Call(poll), W::Drop]);
    advance_head(class, 0, [W::I32Const(1)], code);
    signal(class, 0, NOT_FULL, false, linker, code)?;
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
    Ok(vec![ValType::I32, PAYLOAD])
}

fn iterate<R: Read + Seek>(
    class: u32,
    next: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let references = reference_array(linker)?;
    field(class, SNAPSHOT, 0, code);
    code.push(W::LocalSet(1));
    field(class, POSITION, 0, code);
    code.push(W::LocalSet(2));
    has_index(1, 2, references, code);
    if !next {
        return Ok(vec![PAYLOAD, ValType::I32]);
    }
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    throw(Builtin::NoSuchElementException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(1),
        cast(references),
        W::LocalGet(2),
        W::ArrayGet(references),
        W::LocalSet(3),
    ]);
    store(class, 0, LAST, W::LocalGet(3), code);
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        set(class, POSITION),
    ]);
    field(linker.classes.load_builtin(ENTRY), 0, 3, code);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn remove_entry<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, LAST, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    throw(Builtin::IllegalStateException, linker, code);
    code.push(W::End);
    store(class, 0, LAST, W::RefNull(NULL_REF), code);
    field(class, OWNER, 0, code);
    code.push(W::LocalSet(2));
    remove_node(linker.classes.load_builtin(QUEUE), 2, 1, linker, code)?;
    code.push(W::Drop);
    Ok(vec![PAYLOAD; 2])
}

fn advance_head(
    class: u32,
    queue: u32,
    distance: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(queue), cast(class)]);
    field(class, HEAD, queue, code);
    code.extend(distance);
    code.push(W::I32Add);
    field(class, CAPACITY, queue, code);
    code.extend([W::I32RemU, set(class, HEAD)]);
}

fn remove_node<R: Read + Seek>(
    class: u32,
    queue: u32,
    node: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, ITEMS, queue, code);
    code.extend([
        W::Call(virtual_call(DEQUE, "peek", NEXT, linker)?),
        W::LocalGet(node),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    advance_head(class, queue, [W::I32Const(1)], code);
    code.push(W::End);
    field(class, ITEMS, queue, code);
    code.extend([
        W::LocalGet(node),
        W::Call(virtual_call(DEQUE, "remove", ELEMENT, linker)?),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    signal(class, queue, NOT_FULL, false, linker, code)?;
    code.extend([W::I32Const(1), W::Else, W::I32Const(0), W::End]);
    Ok(())
}

fn snapshot<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, ITEMS, 0, code);
    code.push(W::Call(virtual_call(DEQUE, "toArray", ARRAY, linker)?));
    Ok(())
}

fn has_index(contents: u32, index: u32, references: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(index),
        W::LocalGet(contents),
        cast(references),
        W::ArrayLen,
        W::I32LtU,
    ]);
}

fn reference_array<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.classes.load("[Ljava/lang/Object;")?;
    Ok(linker
        .classes
        .reference_array()
        .expect("array queue snapshot storage"))
}

pub(super) fn signal<R: Read + Seek>(
    class: u32,
    queue: u32,
    which: u32,
    all: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, which, queue, code);
    code.push(W::Call(virtual_call(
        CONDITION,
        if all { "signalAll" } else { "signal" },
        "()V",
        linker,
    )?));
    Ok(())
}

pub(super) fn constructor<R: Read + Seek>(
    caller: u32,
    builtin: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let owner = linker.classes.load_builtin(builtin);
    let reference = MethodRef {
        class: builtin.name().into(),
        name: CONSTRUCTOR.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker
        .construct(caller, &reference, owner, owner)?
        .expect("blocking queue component constructor"))
}

fn store(class: u32, receiver: u32, slot: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(receiver), cast(class), value, set(class, slot)]);
}
