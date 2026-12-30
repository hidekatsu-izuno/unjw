//! Reentrant shared and exclusive locks backed by the scheduler's lock queue.

use super::*;
use crate::wasm::bytecode::{boxing::Primitive, collections};

pub(in crate::wasm::bytecode) const READ_TOTAL: u32 = 4;
const READ_HOLDS: u32 = 5;
pub(in crate::wasm::bytecode) const READ_VIEW: u32 = 6;
pub(in crate::wasm::bytecode) const WRITE_VIEW: u32 = 7;
pub(in crate::wasm::bytecode) const WIRE_SYNC: u32 = 8;
// Transient link from the serialized synchronizer back to the runtime lock.
pub(in crate::wasm::bytecode) const SYNC_LOCK: u32 = 3;
const SYNCHRONIZER: u32 = 0;

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
pub(in crate::wasm::bytecode) const VIEW_FIELDS: &[ValType] = &[PAYLOAD];

const RWLOCK: Builtin = Builtin::Concurrent(ReentrantReadWriteLock);
const MAP: Builtin = Builtin::Collections(collections::Class::Map);
const IDENTITY_MAP: Builtin = Builtin::Collections(collections::Class::IdentityHashMap);
const READ: &str = "()Ljava/util/concurrent/locks/ReentrantReadWriteLock$ReadLock;";
const WRITE: &str = "()Ljava/util/concurrent/locks/ReentrantReadWriteLock$WriteLock;";
const LOCK: &str = "()Ljava/util/concurrent/locks/Lock;";
const LOCK_ARG: &str = "(Ljava/util/concurrent/locks/ReentrantReadWriteLock;)V";
const OWNER_ARG: &str = "(Ljava/lang/Thread;)Z";
const MAP_KEY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const MAP_PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Method {
    Init(bool),
    InitView,
    View(bool, bool),
    Acquire(bool, Acquire),
    Unlock(bool),
    Fair,
    ReadCount,
    ReadHold,
    Owner,
    IsWriteLocked,
    IsHeldByCurrent(bool),
    WriteHold(bool),
    QueueCount(bool),
    QueuedThread,
    Queued(Option<bool>),
    ReadCondition,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ReentrantReadWriteLock, "<init>", "()V" | "(Z)V") => Self::Init(descriptor == "(Z)V"),
        (ReadLock | WriteLock, "<init>", LOCK_ARG) => Self::InitView,
        (ReadWriteLock, "readLock", LOCK) => Self::View(true, false),
        (ReentrantReadWriteLock, "readLock", READ | LOCK) => Self::View(true, descriptor == LOCK),
        (ReadWriteLock, "writeLock", LOCK) => Self::View(false, false),
        (ReentrantReadWriteLock, "writeLock", WRITE | LOCK) => Self::View(false, descriptor == LOCK),
        (ReadLock | WriteLock, "lock", "()V") => Self::Acquire(class == ReadLock, Acquire::Lock),
        (ReadLock | WriteLock, "lockInterruptibly", "()V") => Self::Acquire(class == ReadLock, Acquire::Interruptibly),
        (ReadLock | WriteLock, "tryLock", "()Z") => Self::Acquire(class == ReadLock, Acquire::Immediate),
        (ReadLock | WriteLock, "tryLock", TIMED) => Self::Acquire(class == ReadLock, Acquire::Timed),
        (ReadLock | WriteLock, "unlock", "()V") => Self::Unlock(class == ReadLock),
        (ReadLock | WriteLock | ReentrantReadWriteLock, "toString", "()Ljava/lang/String;") => Self::Text,
        (ReadLock, "newCondition", CONDITION) => Self::ReadCondition,
        (ReentrantReadWriteLock, "isFair", "()Z") => Self::Fair,
        (ReentrantReadWriteLock, "getReadLockCount", "()I") => Self::ReadCount,
        (ReentrantReadWriteLock, "getReadHoldCount", "()I") => Self::ReadHold,
        (ReentrantReadWriteLock, "getOwner", "()Ljava/lang/Thread;") => Self::Owner,
        (ReentrantReadWriteLock, "isWriteLocked", "()Z") => Self::IsWriteLocked,
        (ReentrantReadWriteLock, "isWriteLockedByCurrentThread", "()Z") => Self::IsHeldByCurrent(false),
        (WriteLock, "isHeldByCurrentThread", "()Z") => Self::IsHeldByCurrent(true),
        (ReentrantReadWriteLock, "getWriteHoldCount", "()I") => Self::WriteHold(false),
        (WriteLock, "getHoldCount", "()I") => Self::WriteHold(true),
        (ReentrantReadWriteLock, "hasQueuedThreads", "()Z") => Self::QueueCount(true),
        (ReentrantReadWriteLock, "getQueueLength", "()I") => Self::QueueCount(false),
        (ReentrantReadWriteLock, "hasQueuedThread", OWNER_ARG) => Self::QueuedThread,
        (ReentrantReadWriteLock, "getQueuedThreads", COLLECTION) => Self::Queued(None),
        (ReentrantReadWriteLock, "getQueuedReaderThreads", COLLECTION) => Self::Queued(Some(true)),
        (ReentrantReadWriteLock, "getQueuedWriterThreads", COLLECTION) => Self::Queued(Some(false)),
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::InitView | Self::Owner | Self::Queued(_) => PROTECTED,
            Self::View(_, true) => {
                PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
            }
            Self::Fair | Self::QueueCount(_) | Self::QueuedThread => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let layout = Layout::for_lock(RWLOCK, linker);
        Ok(match self {
            Self::Init(fair) => init(layout, fair, linker, code)?,
            Self::InitView => {
                nonnull(1, linker, code);
                store(class, SYNCHRONIZER, 0, W::LocalGet(1), code);
                Vec::new()
            }
            Self::View(read, _) => {
                code.extend(get(
                    layout.lock,
                    if read { READ_VIEW } else { WRITE_VIEW },
                    0,
                ));
                Vec::new()
            }
            Self::Acquire(read, mode) => acquire_view(layout, class, read, mode, linker, code)?,
            Self::Unlock(read) => unlock_view(layout, class, read, linker, code)?,
            Self::Text => return display(class, layout, linker, code),
            Self::ReadCondition => {
                throw(Builtin::UnsupportedOperationException, linker, code);
                Vec::new()
            }
            Self::Fair | Self::Owner | Self::ReadCount | Self::IsWriteLocked => {
                let field = match self {
                    Self::Fair => FAIR,
                    Self::ReadCount => READ_TOTAL,
                    _ => OWNER,
                };
                code.extend(get(layout.lock, field, 0));
                if matches!(self, Self::IsWriteLocked) {
                    code.extend([W::RefIsNull, W::I32Eqz]);
                }
                Vec::new()
            }
            Self::ReadHold => {
                code.extend([W::Call(linker.current_thread()), W::LocalSet(1)]);
                read_hold(layout, 0, 1, 2, linker, code)?;
                vec![PAYLOAD, PAYLOAD]
            }
            Self::IsHeldByCurrent(view) | Self::WriteHold(view) => {
                let lock = if view {
                    code.extend(get(class, SYNCHRONIZER, 0));
                    code.push(W::LocalSet(1));
                    1
                } else {
                    0
                };
                code.extend(get(layout.lock, OWNER, lock));
                code.extend([W::Call(linker.current_thread()), W::RefEq]);
                if matches!(self, Self::WriteHold(_)) {
                    code.push(W::If(BlockType::Result(ValType::I32)));
                    code.extend(get(layout.lock, DEPTH, lock));
                    code.extend([W::Else, W::I32Const(0), W::End]);
                }
                vec![PAYLOAD; usize::from(view)]
            }
            Self::QueueCount(predicate) => {
                code.extend(get(layout.lock, WAITERS, 0));
                queue_count(layout, 1, code);
                if predicate {
                    code.extend([W::I32Eqz, W::I32Eqz]);
                }
                vec![PAYLOAD]
            }
            Self::QueuedThread => has_queued(layout, linker, code),
            Self::Queued(mode) => {
                code.extend(get(layout.lock, WAITERS, 0));
                queue_snapshot_mode(layout, queue::TAIL, queue::PREVIOUS, 1, mode, linker, code)?
            }
        })
    }
}

fn init<R: Read + Seek>(
    layout: Layout,
    fair: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if fair {
        store(layout.lock, FAIR, 0, W::LocalGet(1), code);
    }
    for (field, view) in [(READ_VIEW, ReadLock), (WRITE_VIEW, WriteLock)] {
        let class = linker.builtin_instance(Builtin::Concurrent(view));
        code.extend([
            W::LocalGet(0),
            cast(layout.lock),
            W::LocalGet(0),
            W::StructNew(class),
            set(layout.lock, field),
        ]);
    }
    let map = linker.builtin_instance(IDENTITY_MAP);
    let init = linker
        .construct(
            layout.lock,
            &MethodRef {
                class: IDENTITY_MAP.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            map,
            map,
        )?
        .expect("IdentityHashMap constructor");
    let local = if fair { 2 } else { 1 };
    code.extend([W::StructNewDefault(map), W::LocalTee(local), W::Call(init)]);
    store(layout.lock, READ_HOLDS, 0, W::LocalGet(local), code);
    Ok(vec![PAYLOAD])
}

fn read_hold<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    current: u32,
    wrapper: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let find = virtual_call(MAP, "get", MAP_KEY, linker)?;
    let unbox = virtual_call(Builtin::Wrapper(Primitive::Int), "intValue", "()I", linker)?;
    code.extend(get(layout.lock, READ_HOLDS, lock));
    code.extend([
        W::LocalGet(current),
        W::Call(find),
        W::LocalTee(wrapper),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(wrapper),
        W::Call(unbox),
        W::End,
    ]);
    Ok(())
}

fn set_read_hold<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    current: u32,
    depth: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let remove = virtual_call(MAP, "remove", MAP_KEY, linker)?;
    let put = virtual_call(MAP, "put", MAP_PUT, linker)?;
    code.extend([W::LocalGet(depth), W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(get(layout.lock, READ_HOLDS, lock));
    code.extend([W::LocalGet(current), W::Call(remove), W::Drop, W::Else]);
    code.extend(get(layout.lock, READ_HOLDS, lock));
    code.extend([
        W::LocalGet(current),
        W::LocalGet(depth),
        W::Call(linker.wrapper_factory(Primitive::Int)),
        W::Call(put),
        W::Drop,
        W::End,
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
struct Access {
    lock: u32,
    current: u32,
    queue: u32,
    waiter: u32,
    wrapper: u32,
    depth: u32,
}

fn acquire_view<R: Read + Seek>(
    layout: Layout,
    view: u32,
    read: bool,
    mode: Acquire,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let timed = mode == Acquire::Timed;
    let lock = if timed { 3 } else { 1 };
    let access = Access {
        lock,
        current: lock + 1,
        queue: lock + 2,
        waiter: lock + 3,
        wrapper: lock + 4,
        depth: lock + 5,
    };
    let wait = Wait {
        lock,
        current: access.current,
        queue: access.queue,
        waiter: access.waiter,
        deadline: access.depth + 1,
        now: access.depth + 2,
    };
    let mut locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];
    if timed {
        locals.extend([ValType::I64; 2]);
        nanos(1, 2, linker, code)?;
        code.push(W::LocalSet(wait.deadline));
    }
    code.extend(get(view, SYNCHRONIZER, 0));
    code.push(W::LocalSet(lock));
    acquire_with(
        layout,
        mode,
        read,
        wait,
        linker,
        code,
        |eligibility, linker, code| attempt(layout, access, read, eligibility, linker, code),
    )?;
    Ok(locals)
}

fn attempt<R: Read + Seek>(
    layout: Layout,
    access: Access,
    read: bool,
    eligibility: Eligibility,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if read {
        return attempt_read(layout, access, eligibility, linker, code);
    }
    code.extend(get(layout.lock, OWNER, access.lock));
    code.extend([
        W::LocalGet(access.current),
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    max_count(layout, DEPTH, access.lock, linker, code);
    code.extend([W::I32Const(1), W::Else]);
    code.extend(get(layout.lock, READ_TOTAL, access.lock));
    code.extend([W::I32Eqz, W::End, W::If(BlockType::Result(ValType::I32))]);
    try_acquire(
        layout,
        access.lock,
        access.current,
        access.depth,
        eligibility,
        linker,
        code,
    );
    code.extend([W::Else, W::I32Const(0), W::End]);
    Ok(())
}

fn attempt_read<R: Read + Seek>(
    layout: Layout,
    access: Access,
    eligibility: Eligibility,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    read_hold(
        layout,
        access.lock,
        access.current,
        access.wrapper,
        linker,
        code,
    )?;
    code.push(W::LocalSet(access.depth));
    code.extend(get(layout.lock, OWNER, access.lock));
    code.extend([
        W::LocalTee(access.wrapper),
        W::RefIsNull,
        W::LocalGet(access.wrapper),
        W::LocalGet(access.current),
        W::RefEq,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(access.wrapper),
        W::LocalGet(access.current),
        W::RefEq,
        W::LocalGet(access.depth),
        W::I32Eqz,
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    match eligibility {
        Eligibility::Head { queue, waiter } => {
            code.extend(get(layout.queue, queue::HEAD, queue));
            code.extend([W::LocalGet(waiter), W::RefEq]);
        }
        Eligibility::Unqueued {
            honor_fairness: false,
            ..
        } => code.push(W::I32Const(1)),
        Eligibility::Unqueued {
            honor_fairness: true,
            scratch,
        } => {
            code.extend(get(layout.lock, WAITERS, access.lock));
            code.extend([
                W::LocalTee(scratch),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(1),
                W::Else,
            ]);
            code.extend(get(layout.queue, queue::HEAD, scratch));
            code.extend([
                W::LocalTee(scratch),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(1),
                W::Else,
            ]);
            code.extend(get(layout.lock, FAIR, access.lock));
            code.push(W::I32Eqz);
            code.extend(get(layout.waiter, queue::SHARED, scratch));
            code.extend([W::I32And, W::End, W::End]);
        }
    }
    code.extend([W::End, W::Else, W::I32Const(0), W::End]);
    code.push(W::If(BlockType::Result(ValType::I32)));
    max_count(layout, READ_TOTAL, access.lock, linker, code);
    code.extend([
        W::LocalGet(access.depth),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(access.depth),
    ]);
    set_read_hold(
        layout,
        access.lock,
        access.current,
        access.depth,
        linker,
        code,
    )?;
    change_read_total(layout, access.lock, 1, code);
    code.extend([W::I32Const(1), W::Else, W::I32Const(0), W::End]);
    Ok(())
}

fn unlock_view<R: Read + Seek>(
    layout: Layout,
    view: u32,
    read: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LOCK: u32 = 1;
    const CURRENT: u32 = 2;
    const DEPTH_LOCAL: u32 = 3;
    const WRAPPER: u32 = 4;
    code.extend(get(view, SYNCHRONIZER, 0));
    code.extend([
        W::LocalSet(LOCK),
        W::Call(linker.current_thread()),
        W::LocalSet(CURRENT),
    ]);
    if !read {
        layout.require_owner(LOCK, CURRENT, linker, code);
        code.extend(get(layout.lock, DEPTH, LOCK));
        code.extend([W::I32Const(1), W::I32Sub, W::LocalSet(DEPTH_LOCAL)]);
        store(layout.lock, DEPTH, LOCK, W::LocalGet(DEPTH_LOCAL), code);
        code.extend([W::LocalGet(DEPTH_LOCAL), W::I32Eqz, W::If(BlockType::Empty)]);
        layout.release_owner(LOCK, linker, code);
        code.push(W::End);
        return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
    }
    read_hold(layout, LOCK, CURRENT, WRAPPER, linker, code)?;
    code.extend([W::LocalTee(DEPTH_LOCAL), W::I32Eqz, W::If(BlockType::Empty)]);
    raise(
        Builtin::IllegalMonitorStateException,
        "attempt to unlock read lock, not locked by current thread",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(DEPTH_LOCAL),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(DEPTH_LOCAL),
    ]);
    set_read_hold(layout, LOCK, CURRENT, DEPTH_LOCAL, linker, code)?;
    change_read_total(layout, LOCK, -1, code);
    code.extend(get(layout.lock, READ_TOTAL, LOCK));
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    wake(layout, LOCK, linker, code);
    code.push(W::End);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn max_count<R: Read + Seek>(
    layout: Layout,
    field: u32,
    lock: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let limit = if linker.classes.target_release() >= 25 {
        i32::MAX
    } else {
        65535
    };
    code.extend(get(layout.lock, field, lock));
    code.extend([W::I32Const(limit), W::I32Eq, W::If(BlockType::Empty)]);
    raise(Builtin::Error, "Maximum lock count exceeded", linker, code);
    code.push(W::End);
}

fn change_read_total(layout: Layout, lock: u32, delta: i32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(lock), cast(layout.lock)]);
    code.extend(get(layout.lock, READ_TOTAL, lock));
    code.extend([W::I32Const(delta), W::I32Add, set(layout.lock, READ_TOTAL)]);
}

fn wake<R: Read + Seek>(
    layout: Layout,
    lock: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(layout.lock, WAITERS, lock));
    code.push(W::Call(linker.lock_queue(QueueOp::WakeFirst)));
}

fn display<R: Read + Seek>(
    class: u32,
    layout: Layout,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let display = l
        .special_call(
            class,
            &MethodRef {
                class: Builtin::Object.name().into(),
                name: "toString".into(),
                descriptor: "()Ljava/lang/String;".into(),
            },
            false,
        )?
        .0;
    c.extend([W::LocalGet(0), W::Call(display)]);
    let view = class != layout.lock;
    if view {
        c.extend(get(class, SYNCHRONIZER, 0));
        c.push(W::LocalSet(1));
    }
    if l.classes.builtin(class) == Some(Builtin::Concurrent(WriteLock)) {
        c.extend(get(layout.lock, OWNER, 1));
        c.extend([
            W::LocalTee(1),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word("[Unlocked]", l)),
            W::Else,
            W::Call(concat::word("[Locked by thread ", l)),
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Thread,
                "getName",
                "()Ljava/lang/String;",
                l,
            )?),
            W::Call(concat::word("]", l)),
            W::Call(l.concatenate_strings(3)),
            W::End,
            W::Call(l.concatenate_strings(2)),
        ]);
    } else {
        let number = crate::wasm::bytecode::instant::static_call(
            class,
            Builtin::Wrapper(Primitive::Int),
            "toString",
            "(I)Ljava/lang/String;",
            l,
        )?;
        if !view {
            c.push(W::Call(concat::word("[Write locks = ", l)));
            c.extend(get(layout.lock, DEPTH, 0));
            c.push(W::Call(number));
        }
        c.push(W::Call(concat::word(
            if view {
                "[Read locks = "
            } else {
                ", Read locks = "
            },
            l,
        )));
        c.extend(get(layout.lock, READ_TOTAL, u32::from(view)));
        c.extend([
            W::Call(number),
            W::Call(concat::word("]", l)),
            W::Call(l.concatenate_strings(if view { 4 } else { 6 })),
        ]);
    }
    Ok(vec![PAYLOAD])
}
