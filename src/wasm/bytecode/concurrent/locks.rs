//! Reentrant locks with a FIFO acquisition queue in the owning WasmGC store.

mod condition;
pub(in crate::wasm::bytecode) mod queue;
pub(in crate::wasm::bytecode) mod read_write;
mod semaphore;
mod synchronizer;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{FINAL, MethodRef, PROTECTED, PUBLIC},
    wasm::bytecode::{
        concat,
        documents::{throw, virtual_call},
        threads::{self, scheduler},
    },
};

use super::{
    Body, Builtin, Class, Class::*, Import, Linker, NULL_REF, PAYLOAD, cast, exceptions, get,
    nonnull, set,
};
use queue::Operation as QueueOp;
pub(super) use read_write::{FIELDS as READ_WRITE_FIELDS, VIEW_FIELDS as READ_WRITE_VIEW_FIELDS};
pub(super) const SEMAPHORE_FIELDS: &[ValType] = semaphore::FIELDS;
pub(super) use synchronizer::{
    FIELDS as SYNCHRONIZER_FIELDS, OWNER_FIELDS as SYNCHRONIZER_OWNER_FIELDS,
};

pub(in crate::wasm::bytecode) const OWNER: u32 = 0;
const WAITERS: u32 = 1;
pub(in crate::wasm::bytecode) const DEPTH: u32 = 2;
pub(in crate::wasm::bytecode) const FAIR: u32 = 3;

// Lazily materialized for ObjectOutputStream and shared by the lock and its conditions.
pub(in crate::wasm::bytecode) const WIRE_SYNC: u32 = 4;

const TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Z";
const CONDITION: &str = "()Ljava/util/concurrent/locks/Condition;";
const COLLECTION: &str = "()Ljava/util/Collection;";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Acquire {
    Lock,
    Interruptibly,
    Immediate,
    Timed,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool),
    Acquire(Acquire),
    Unlock,
    Count,
    Owner,
    Held,
    Locked,
    Fair,
    Queued,
    QueueCount,
    HasQueued,
    QueuedThreads,
    Text,
    Condition(condition::Method),
    ReadWrite(read_write::Method),
    Synchronizer(synchronizer::Method),
    Semaphore(semaphore::Method),
}

impl Method {
    runtime_methods! {
        [fn] class, name, descriptor => Self;
        (ReentrantLock, "<init>", "()V" | "(Z)V") => Self::Init(descriptor == "(Z)V"),
        (Lock | ReentrantLock, "lock", "()V") => Self::Acquire(Acquire::Lock),
        (Lock | ReentrantLock, "lockInterruptibly", "()V") => Self::Acquire(Acquire::Interruptibly),
        (Lock | ReentrantLock, "tryLock", "()Z") => Self::Acquire(Acquire::Immediate),
        (Lock | ReentrantLock, "tryLock", TIMED) => Self::Acquire(Acquire::Timed),
        (Lock | ReentrantLock, "unlock", "()V") => Self::Unlock,
        (ReentrantLock, "getHoldCount", "()I") => Self::Count,
        (ReentrantLock, "getOwner", "()Ljava/lang/Thread;") => Self::Owner,
        (ReentrantLock, "isHeldByCurrentThread", "()Z") => Self::Held,
        (ReentrantLock, "isLocked", "()Z") => Self::Locked,
        (ReentrantLock, "isFair", "()Z") => Self::Fair,
        (ReentrantLock, "hasQueuedThreads", "()Z") => Self::Queued,
        (ReentrantLock, "getQueueLength", "()I") => Self::QueueCount,
        (ReentrantLock, "hasQueuedThread", "(Ljava/lang/Thread;)Z") => Self::HasQueued,
        (ReentrantLock, "getQueuedThreads", COLLECTION) => Self::QueuedThreads,
        (ReentrantLock, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| condition::Method::operation(class, name, descriptor).map(Self::Condition))
            .or_else(|| read_write::Method::operation(class, name, descriptor).map(Self::ReadWrite))
            .or_else(|| {
                synchronizer::Method::operation(class, name, descriptor).map(Self::Synchronizer)
            })
            .or_else(|| semaphore::Method::operation(class, name, descriptor).map(Self::Semaphore))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(condition::Method::operation_signatures(class))
            .chain(read_write::Method::operation_signatures(class))
            .chain(synchronizer::Method::operation_signatures(class))
            .chain(semaphore::Method::operation_signatures(class))
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Owner | Self::QueuedThreads => PROTECTED,
            Self::Fair | Self::Queued | Self::QueueCount | Self::HasQueued => PUBLIC | FINAL,
            Self::Condition(method) => method.flags(),
            Self::ReadWrite(method) => method.flags(),
            Self::Synchronizer(method) => method.flags(),
            Self::Semaphore(method) => method.flags(),
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if let Self::Init(fair) = self {
            if fair {
                store(class, FAIR, 0, W::LocalGet(1), code);
            }
            return Ok(Vec::new());
        }
        if let Self::ReadWrite(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::Synchronizer(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::Semaphore(method) = self {
            return method.emit(class, linker, code);
        }
        let layout = Layout::new(linker);
        Ok(match self {
            Self::Init(_) | Self::ReadWrite(_) | Self::Synchronizer(_) | Self::Semaphore(_) => {
                unreachable!()
            }
            Self::Acquire(mode) => acquire(layout, mode, linker, code)?,
            Self::Unlock => layout.unlock(linker, code),
            Self::Owner | Self::Locked => {
                code.extend(get(layout.lock, OWNER, 0));
                if matches!(self, Self::Locked) {
                    code.extend([W::RefIsNull, W::I32Eqz]);
                }
                Vec::new()
            }
            Self::Fair => {
                code.extend(get(layout.lock, FAIR, 0));
                Vec::new()
            }
            Self::Held | Self::Count => {
                code.extend(get(layout.lock, OWNER, 0));
                code.extend([W::Call(linker.current_thread()), W::RefEq]);
                if matches!(self, Self::Count) {
                    code.push(W::If(BlockType::Result(ValType::I32)));
                    code.extend(get(layout.lock, DEPTH, 0));
                    code.extend([W::Else, W::I32Const(0), W::End]);
                }
                Vec::new()
            }
            Self::Queued | Self::QueueCount => {
                code.extend(get(layout.lock, WAITERS, 0));
                queue_count(layout, 1, code);
                if matches!(self, Self::Queued) {
                    code.extend([W::I32Eqz, W::I32Eqz]);
                }
                vec![PAYLOAD]
            }
            Self::HasQueued => has_queued(layout, linker, code),
            Self::QueuedThreads => {
                code.extend(get(layout.lock, WAITERS, 0));
                queue_snapshot(layout, queue::TAIL, queue::PREVIOUS, 1, linker, code)?
            }
            Self::Text => text(layout, linker, code)?,
            Self::Condition(method) => method.emit(layout, class, linker, code)?,
        })
    }
}

#[derive(Clone, Copy)]
struct Layout {
    lock: u32,
    queue: u32,
    waiter: u32,
    thread: u32,
}

impl Layout {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self::for_lock(Builtin::Concurrent(ReentrantLock), linker)
    }

    fn for_lock<R: Read + Seek>(builtin: Builtin, linker: &mut Linker<R>) -> Self {
        Self::for_type(linker.builtin_instance(builtin), linker)
    }

    fn for_type<R: Read + Seek>(lock: u32, linker: &mut Linker<R>) -> Self {
        Self {
            lock,
            queue: linker.builtin_instance(Builtin::Concurrent(LockQueue)),
            waiter: linker.builtin_instance(Builtin::Concurrent(LockWaiter)),
            thread: linker.builtin_instance(Builtin::Thread),
        }
    }

    fn unlock<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Vec<ValType> {
        code.extend([W::Call(linker.current_thread()), W::LocalSet(1)]);
        self.require_owner(0, 1, linker, code);
        code.extend(get(self.lock, DEPTH, 0));
        code.extend([W::I32Const(1), W::I32Sub, W::LocalSet(2)]);
        store(self.lock, DEPTH, 0, W::LocalGet(2), code);
        code.extend([W::LocalGet(2), W::I32Eqz, W::If(BlockType::Empty)]);
        self.release_owner(0, linker, code);
        code.push(W::End);
        vec![PAYLOAD, ValType::I32]
    }

    fn require_owner<R: Read + Seek>(
        self,
        lock: u32,
        current: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend(get(self.lock, OWNER, lock));
        code.extend([
            W::LocalGet(current),
            W::RefEq,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalMonitorStateException, linker, code);
        code.push(W::End);
    }

    fn release_owner<R: Read + Seek>(
        self,
        lock: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        set_owner(self.lock, lock, W::RefNull(NULL_REF), linker, code);
        code.extend(get(self.lock, WAITERS, lock));
        code.push(W::Call(linker.lock_queue(QueueOp::WakeFirst)));
    }

    fn ensure_queue(
        self,
        class: u32,
        field: u32,
        owner: u32,
        queue: u32,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend(get(class, field, owner));
        code.extend([
            W::LocalTee(queue),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(self.queue),
            W::LocalSet(queue),
        ]);
        store(class, field, owner, W::LocalGet(queue), code);
        code.push(W::End);
    }

    fn new_waiter(self, current: u32, shared: bool, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(current),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::I32Const(i32::from(shared)),
            W::StructNew(self.waiter),
        ]);
    }
}

#[derive(Clone, Copy)]
enum Eligibility {
    Unqueued { honor_fairness: bool, scratch: u32 },
    Head { queue: u32, waiter: u32 },
}

fn try_acquire<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    current: u32,
    depth: u32,
    eligibility: Eligibility,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(layout.lock, OWNER, lock));
    code.extend([
        W::LocalGet(current),
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    code.extend(get(layout.lock, DEPTH, lock));
    code.extend([
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(depth),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    raise(Builtin::Error, "Maximum lock count exceeded", linker, code);
    code.push(W::End);
    store(layout.lock, DEPTH, lock, W::LocalGet(depth), code);
    code.extend([W::I32Const(1), W::Else]);
    code.extend(get(layout.lock, OWNER, lock));
    code.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
    match eligibility {
        Eligibility::Unqueued {
            honor_fairness: false,
            ..
        } => code.push(W::I32Const(1)),
        Eligibility::Unqueued {
            honor_fairness: true,
            scratch,
        } => {
            code.extend(get(layout.lock, FAIR, lock));
            code.push(W::If(BlockType::Result(ValType::I32)));
            code.extend(get(layout.lock, WAITERS, lock));
            queue_count(layout, scratch, code);
            code.extend([W::I32Eqz, W::Else, W::I32Const(1), W::End]);
        }
        Eligibility::Head { queue, waiter } => {
            code.extend(get(layout.queue, queue::HEAD, queue));
            code.extend([W::LocalGet(waiter), W::RefEq]);
        }
    }
    code.extend([W::Else, W::I32Const(0), W::End]);
    code.push(W::If(BlockType::Result(ValType::I32)));
    set_owner(layout.lock, lock, W::LocalGet(current), linker, code);
    store(layout.lock, DEPTH, lock, W::I32Const(1), code);
    code.extend([W::I32Const(1), W::Else, W::I32Const(0), W::End, W::End]);
}

fn set_owner<R: Read + Seek>(
    class: u32,
    lock: u32,
    owner: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalGet(lock));
    code.extend(get(class, OWNER, lock));
    code.extend([
        owner.clone(),
        W::Call(linker.lock_queue(QueueOp::TrackOwner)),
    ]);
    store(class, OWNER, lock, owner, code);
}

fn acquire<R: Read + Seek>(
    layout: Layout,
    mode: Acquire,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = mode == Acquire::Timed;
    let current = if timed { 3 } else { 1 };
    let wait = Wait {
        lock: 0,
        current,
        queue: current + 1,
        waiter: current + 2,
        deadline: current + 4,
        now: current + 5,
    };
    let depth = current + 3;
    let mut locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];
    if timed {
        locals.extend([ValType::I64; 2]);
        nanos(1, 2, linker, code)?;
        code.push(W::LocalSet(wait.deadline));
    }
    acquire_with(
        layout,
        mode,
        false,
        wait,
        linker,
        code,
        |eligibility, linker, code| {
            try_acquire(layout, 0, current, depth, eligibility, linker, code);
            Ok(())
        },
    )?;
    Ok(locals)
}

#[derive(Clone, Copy)]
struct Wait {
    lock: u32,
    current: u32,
    queue: u32,
    waiter: u32,
    deadline: u32,
    now: u32,
}

fn acquire_with<R: Read + Seek>(
    layout: Layout,
    mode: Acquire,
    shared: bool,
    wait: Wait,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
    mut attempt: impl FnMut(Eligibility, &mut Linker<R>, &mut Vec<W<'static>>) -> Result<()>,
) -> Result<()> {
    let Wait {
        lock,
        current,
        queue,
        waiter,
        deadline,
        now,
    } = wait;
    let timed = mode == Acquire::Timed;
    let interruptible = matches!(mode, Acquire::Timed | Acquire::Interruptibly);
    let returns_bool = timed || mode == Acquire::Immediate;
    code.extend([W::Call(linker.current_thread()), W::LocalSet(current)]);
    if interruptible {
        interrupt(layout, lock, current, None, linker, code);
    }
    attempt(
        Eligibility::Unqueued {
            honor_fairness: mode != Acquire::Immediate,
            scratch: queue,
        },
        linker,
        code,
    )?;
    if mode == Acquire::Immediate {
        return Ok(());
    }
    code.push(W::If(BlockType::Empty));
    return_success(returns_bool, code);
    code.push(W::End);
    if timed {
        code.extend([
            W::LocalGet(deadline),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
        set_deadline(deadline, now, linker, code);
    }

    require_scheduler(linker, code);
    layout.ensure_queue(layout.lock, WAITERS, lock, queue, code);
    layout.new_waiter(current, shared, code);
    code.extend([
        W::LocalSet(waiter),
        W::LocalGet(queue),
        W::LocalGet(waiter),
        W::Call(linker.lock_queue(QueueOp::Append)),
        W::Loop(BlockType::Empty),
    ]);
    if interruptible {
        interrupt(layout, lock, current, Some((queue, waiter)), linker, code);
    }
    attempt(Eligibility::Head { queue, waiter }, linker, code)?;
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(waiter),
        W::Call(linker.lock_queue(QueueOp::Detach)),
    ]);
    if shared {
        code.extend([
            W::LocalGet(queue),
            W::Call(linker.lock_queue(QueueOp::WakeFirst)),
        ]);
    }
    return_success(returns_bool, code);
    code.push(W::End);
    if timed {
        clock(true, linker, code);
        code.extend([W::LocalGet(deadline), W::I64GeS, W::If(BlockType::Empty)]);
        cancel_wait(layout, lock, queue, waiter, linker, code);
        code.extend([W::I32Const(0), W::Return, W::End]);
    }
    store(
        layout.thread,
        threads::WAITING_SYNCHRONIZER,
        current,
        W::LocalGet(lock),
        code,
    );
    park(
        if timed {
            W::LocalGet(deadline)
        } else {
            W::I64Const(0)
        },
        interruptible,
        linker,
        code,
    );
    store(
        layout.thread,
        threads::WAITING_SYNCHRONIZER,
        current,
        W::RefNull(NULL_REF),
        code,
    );
    code.extend([W::Br(0), W::End, W::Unreachable]);
    Ok(())
}

fn return_success(returns_bool: bool, code: &mut Vec<W<'static>>) {
    if returns_bool {
        code.push(W::I32Const(1));
    }
    code.push(W::Return);
}

fn interrupt<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    current: u32,
    queued: Option<(u32, u32)>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(layout.thread, threads::INTERRUPTED, current));
    code.push(W::If(BlockType::Empty));
    store(
        layout.thread,
        threads::INTERRUPTED,
        current,
        W::I32Const(0),
        code,
    );
    if let Some((queue, waiter)) = queued {
        cancel_wait(layout, lock, queue, waiter, linker, code);
    }
    throw(Builtin::InterruptedException, linker, code);
    code.push(W::End);
}

fn cancel_wait<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    queue: u32,
    waiter: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(waiter),
        W::Call(linker.lock_queue(QueueOp::Detach)),
    ]);
    code.extend(get(layout.lock, OWNER, lock));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(queue),
        W::Call(linker.lock_queue(QueueOp::WakeFirst)),
        W::End,
    ]);
}

fn park<R: Read + Seek>(
    deadline: W<'static>,
    interruptible: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        deadline,
        W::I32Const(i32::from(interruptible)),
        W::Call(linker.thread_op(scheduler::Operation::ParkLock)),
    ]);
}

fn require_scheduler<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::GlobalGet(linker.thread_globals().current),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::UnsupportedOperationException, linker, code);
    code.push(W::End);
}

fn nanos<R: Read + Seek>(
    value: u32,
    unit: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let convert = virtual_call(Builtin::Concurrent(TimeUnit), "toNanos", "(J)J", linker)?;
    code.extend([W::LocalGet(unit), W::LocalGet(value), W::Call(convert)]);
    Ok(())
}

fn clock<R: Read + Seek>(monotonic: bool, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(i32::from(monotonic)),
        W::Call(linker.import(Import::SystemTime)),
    ]);
}

fn set_deadline<R: Read + Seek>(
    duration: u32,
    now: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    clock(true, linker, code);
    code.extend([
        W::LocalSet(now),
        W::LocalGet(duration),
        W::I64Const(i64::MAX),
        W::LocalGet(now),
        W::I64Sub,
        W::I64GtS,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(i64::MAX),
        W::Else,
        W::LocalGet(duration),
        W::LocalGet(now),
        W::I64Add,
        W::End,
        W::LocalSet(duration),
    ]);
}

fn queue_count(layout: Layout, queue: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(queue),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    code.extend(get(layout.queue, queue::COUNT, queue));
    code.push(W::End);
}

fn has_queued<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    const NODE: u32 = 2;
    nonnull(1, linker, code);
    code.extend(get(layout.lock, WAITERS, 0));
    start_queue_walk(layout, queue::HEAD, NODE, code);
    code.extend(get(layout.waiter, queue::THREAD, NODE));
    code.extend([
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    finish_queue_walk(layout, queue::NEXT, NODE, code);
    code.push(W::I32Const(0));
    vec![PAYLOAD]
}

fn start_queue_walk(layout: Layout, first: u32, node: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(node),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(layout.queue, first, node));
    code.extend([
        W::LocalSet(node),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(node),
        W::RefIsNull,
        W::BrIf(1),
    ]);
}

fn finish_queue_walk(layout: Layout, next: u32, node: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(layout.waiter, next, node));
    code.extend([W::LocalSet(node), W::Br(0), W::End, W::End, W::End]);
}

fn queue_snapshot<R: Read + Seek>(
    layout: Layout,
    first: u32,
    next: u32,
    node: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    queue_snapshot_mode(layout, first, next, node, None, linker, code)
}

fn queue_snapshot_mode<R: Read + Seek>(
    layout: Layout,
    first: u32,
    next: u32,
    node: u32,
    shared: Option<bool>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let result = node + 1;
    let list = Builtin::Collections(super::super::collections::Class::ArrayList);
    let class = linker.builtin_instance(list);
    let init = linker
        .construct(
            layout.lock,
            &MethodRef {
                class: list.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            class,
            class,
        )?
        .expect("ArrayList constructor");
    let add = virtual_call(list, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(result),
        W::Call(init),
    ]);
    start_queue_walk(layout, first, node, code);
    if let Some(shared) = shared {
        code.extend(get(layout.waiter, queue::SHARED, node));
        code.extend([
            W::I32Const(i32::from(shared)),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
    }
    code.push(W::LocalGet(result));
    code.extend(get(layout.waiter, queue::THREAD, node));
    code.extend([W::Call(add), W::Drop]);
    if shared.is_some() {
        code.push(W::End);
    }
    finish_queue_walk(layout, next, node, code);
    code.push(W::LocalGet(result));
    Ok(vec![PAYLOAD; 2])
}

fn text<R: Read + Seek>(
    layout: Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let object_to_string = MethodRef {
        class: Builtin::Object.name().into(),
        name: "toString".into(),
        descriptor: "()Ljava/lang/String;".into(),
    };
    let (display, _) = linker.special_call(layout.lock, &object_to_string, false)?;
    let name = virtual_call(Builtin::Thread, "getName", "()Ljava/lang/String;", linker)?;
    code.extend([W::LocalGet(0), W::Call(display)]);
    code.extend(get(layout.lock, OWNER, 0));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("[Unlocked]", linker)),
        W::Else,
        W::Call(concat::word("[Locked by thread ", linker)),
        W::LocalGet(1),
        W::Call(name),
        W::Call(concat::word("]", linker)),
        W::Call(linker.concatenate_strings(3)),
        W::End,
        W::Call(linker.concatenate_strings(2)),
    ]);
    Ok(vec![PAYLOAD])
}

fn raise<R: Read + Seek>(
    class: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let text = W::Call(concat::word(message, linker));
    exceptions::throw_new_with_message(linker.exception(class), text, code);
}

fn store(class: u32, field: u32, receiver: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(receiver), cast(class), value, set(class, field)]);
}
