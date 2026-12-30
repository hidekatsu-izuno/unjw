//! Linked queues terminate the element sequence with TC_NULL, without a size block.
use super::*;
use crate::wasm::bytecode::{
    concurrent::{Class, locks},
    link::NULL_REF,
};

pub(super) fn synchronizer<R: Read + Seek>(
    builtin: Builtin,
    target: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let lock = linker.classes.load_builtin(platform::REENTRANT_LOCK);
    let (owner, sync) = (2, 3);
    if builtin == platform::REENTRANT_LOCK {
        code.extend([W::LocalGet(1), W::LocalSet(owner)]);
    } else {
        // User-defined synchronizers already have their own wire identity.
        field(target, 0, 1, code);
        code.extend([
            W::LocalTee(owner),
            W::RefTestNonNull(HeapType::Concrete(lock)),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        write_member([W::LocalGet(owner)], linker, code);
        code.extend([W::Return, W::End]);
    }
    field(lock, locks::WIRE_SYNC, owner, code);
    code.extend([W::LocalTee(sync), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([W::LocalGet(owner), cast(lock)]);
    field(lock, locks::FAIR, owner, code);
    code.push(W::If(BlockType::Result(PAYLOAD)));
    for kind in [Class::LockFairSync, Class::LockNonfairSync] {
        if kind == Class::LockNonfairSync {
            code.push(W::Else);
        }
        code.push(W::StructNewDefault(
            linker.builtin_instance(Builtin::Concurrent(kind)),
        ));
    }
    code.extend([
        W::End,
        W::LocalTee(sync),
        W::StructSet {
            struct_type_index: lock,
            field_index: locks::WIRE_SYNC,
        },
        W::End,
    ]);
    let aqs = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::QueuedSynchronizer));
    code.extend([W::LocalGet(sync), cast(aqs)]);
    field(lock, locks::DEPTH, owner, code);
    code.push(W::StructSet {
        struct_type_index: aqs,
        field_index: locks::DEPTH,
    });
    write_member([W::LocalGet(sync)], linker, code);
    Ok(vec![PAYLOAD, PAYLOAD])
}

// The two lock views and the enclosing lock share one Sync on the wire.
pub(super) fn read_write_lock<R: Read + Seek>(
    builtin: Builtin,
    target: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use locks::read_write as rw;
    let root = Builtin::Concurrent(Class::ReentrantReadWriteLock);
    let lock = linker.classes.load_builtin(root);
    let (owner, sync) = (2, 3);
    if builtin == root {
        code.push(W::LocalGet(1));
    } else {
        field(target, 0, 1, code);
    }
    code.push(W::LocalSet(owner));
    field(lock, rw::WIRE_SYNC, owner, code);
    code.extend([W::LocalTee(sync), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([W::LocalGet(owner), cast(lock)]);
    field(lock, locks::FAIR, owner, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::StructNewDefault(linker.builtin_instance(Builtin::Concurrent(Class::ReadWriteFairSync))),
        W::Else,
        W::StructNewDefault(
            linker.builtin_instance(Builtin::Concurrent(Class::ReadWriteNonfairSync)),
        ),
        W::End,
        W::LocalTee(sync),
        W::StructSet {
            struct_type_index: lock,
            field_index: rw::WIRE_SYNC,
        },
        W::End,
    ]);
    let aqls = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::LongSynchronizer));
    code.extend([W::LocalGet(sync), cast(aqls)]);
    field(lock, rw::READ_TOTAL, owner, code);
    code.extend([W::I64ExtendI32U, W::I64Const(32), W::I64Shl]);
    field(lock, locks::DEPTH, owner, code);
    code.extend([
        W::I64ExtendI32U,
        W::I64Or,
        W::StructSet {
            struct_type_index: aqls,
            field_index: locks::DEPTH,
        },
    ]);
    let view = |slot| {
        let mut value = Vec::new();
        field(lock, slot, owner, &mut value);
        value
    };
    if builtin == root {
        write_member(view(rw::READ_VIEW), linker, code);
    }
    write_member([W::LocalGet(sync)], linker, code);
    if builtin == root {
        write_member(view(rw::WRITE_VIEW), linker, code);
    }
    Ok(vec![PAYLOAD, PAYLOAD])
}

pub(super) fn entries<R: Read + Seek>(
    stream: u32,
    builtin: Builtin,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iterator = linker
        .special_call(
            class,
            &MethodRef {
                class: builtin.name().into(),
                name: "iterator".into(),
                descriptor: "()Ljava/util/Iterator;".into(),
            },
            false,
        )?
        .0;
    code.extend([W::LocalGet(1), W::Call(iterator)]);
    write_iterator(stream, linker, code)?;
    Ok(vec![PAYLOAD])
}

// LinkedBlockingQueue uses a single private monitor in the guest. Recreate
// the JDK's two held locks and the associated condition identities on the wire.
pub(super) fn blocking_queue<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{collections::constructor, concurrent::blocking_queue};
    let (snapshot, take, put) = (2, 3, 4);
    let list = Builtin::Collections(Collection::ArrayList);
    let (array, copy) = constructor(class, list, "(Ljava/util/Collection;)V", linker)?;
    code.extend([W::StructNewDefault(array), W::LocalTee(snapshot)]);
    field(class, blocking_queue::ITEMS, 1, code);
    code.push(W::Call(copy));
    let mut capacity = vec![];
    field(class, blocking_queue::CAPACITY, 1, &mut capacity);
    primitive(stream, b'I', capacity, linker, code)?;
    let size = virtual_call(list, "size", "()I", linker)?;
    let count = linker.builtin_instance(Builtin::Concurrent(Class::AtomicInteger));
    write_member(
        [W::LocalGet(snapshot), W::Call(size), W::StructNew(count)],
        linker,
        code,
    );
    let lock = platform::REENTRANT_LOCK;
    let (ty, init) = constructor(class, lock, "()V", linker)?;
    let condition = virtual_call(
        lock,
        "newCondition",
        "()Ljava/util/concurrent/locks/Condition;",
        linker,
    )?;
    for local in [take, put] {
        code.extend([
            W::StructNewDefault(ty),
            W::LocalTee(local),
            W::Call(init),
            W::LocalGet(local),
            cast(ty),
            W::I32Const(1),
            W::StructSet {
                struct_type_index: ty,
                field_index: locks::DEPTH,
            },
        ]);
        write_member([W::LocalGet(local), W::Call(condition)], linker, code);
    }
    for local in [put, take] {
        write_member([W::LocalGet(local)], linker, code);
    }
    let iterator = virtual_call(list, "iterator", "()Ljava/util/Iterator;", linker)?;
    code.extend([W::LocalGet(snapshot), W::Call(iterator)]);
    write_iterator(stream, linker, code)?;
    Ok(vec![PAYLOAD; 3])
}

fn write_iterator<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let cursor = 2;
    let it = Builtin::Collections(Collection::Iterator);
    let more = virtual_call(it, "hasNext", "()Z", linker)?;
    let next = virtual_call(it, "next", "()Ljava/lang/Object;", linker)?;
    code.extend([
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    write_member([W::LocalGet(cursor), W::Call(next)], linker, code);
    code.extend([W::Br(0), W::End, W::End]);
    write_member([W::RefNull(NULL_REF)], linker, code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)
}

// The two empty wait queue markers carry the fairness policy in the JDK stream.
pub(super) fn synchronous<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{collections::constructor, concurrent::synchronous_queue::FAIR};
    let (ty, init) = constructor(class, platform::REENTRANT_LOCK, "(Z)V", linker)?;
    code.extend([W::StructNewDefault(ty), W::LocalTee(2)]);
    field(class, FAIR, 1, code);
    code.push(W::Call(init));
    write_member([W::LocalGet(2)], linker, code);
    let fifo = linker.builtin_instance(Builtin::Concurrent(Class::SyncFifoWaitQueue));
    let lifo = linker.builtin_instance(Builtin::Concurrent(Class::SyncLifoWaitQueue));
    for _ in 0..2 {
        let mut marker = Vec::new();
        field(class, FAIR, 1, &mut marker);
        marker.extend([
            W::If(BlockType::Result(PAYLOAD)),
            W::StructNewDefault(fifo),
            W::Else,
            W::StructNewDefault(lifo),
            W::End,
        ]);
        write_member(marker, linker, code);
    }
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![PAYLOAD])
}
