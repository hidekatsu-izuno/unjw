//! Pool workers, draining, shutdown, and termination waits.

use wasm_encoder::HeapType;

use super::*;
use crate::wasm::bytecode::{
    Value,
    concurrent::future_task::clock,
    exceptions::{self, TAG},
    link::NULL_REF,
};

const LIST: Builtin = Builtin::Collections(Collections::List);
const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
const POLL: &str = "()Ljava/lang/Object;";
const POLL_TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;";
const CHANGE: &str = "(Ljava/lang/Object;)Z";

const POOL_LOCAL: u32 = 1;
const TASK_LOCAL: u32 = 2;
const FAILURE_LOCAL: u32 = 3;
const USER_FAILURE: u32 = 4;
const TIMED_LOCAL: u32 = 5;

pub(super) fn work<R: Read + Seek>(
    worker: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let pool = linker.classes.load_builtin(builtin(Pool));
    // A thread factory may run this worker in a different image from
    // the one that constructed its owner. Keep the executor hooks and
    // queue operations reachable in that image.
    if linker.classes.shared_mirrors() {
        linker.retain_callback_receiver(Value::Ref(pool));
        let scheduled = linker.classes.load_builtin(builtin(ScheduledPool));
        linker.retain_callback_receiver(Value::Ref(scheduled));
        let queue = linker.classes.load_builtin(LINKED_QUEUE);
        linker.retain_callback_receiver(Value::Ref(queue));
    }
    field(worker, OWNER, 0, code);
    code.push(W::LocalSet(POOL_LOCAL));
    field(worker, FIRST_TASK, 0, code);
    code.push(W::LocalSet(TASK_LOCAL));
    store(worker, 0, FIRST_TASK, W::RefNull(NULL_REF), code);

    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(TASK_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    next_task(pool, linker, code)?;
    code.push(W::End);
    run_task(pool, worker, linker, code)?;
    code.extend([
        W::LocalGet(FAILURE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(1),
        W::RefNull(NULL_REF),
        W::LocalSet(TASK_LOCAL),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(POOL_LOCAL),
        W::LocalGet(0),
        W::LocalGet(FAILURE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::Call(private_call(
            pool,
            "processWorkerExit",
            WORKER_EXIT,
            linker,
        )?),
        W::LocalGet(FAILURE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FAILURE_LOCAL),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn next_task<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(pool, STATE, POOL_LOCAL, code);
    code.extend([W::I32Const(STOPPING), W::I32GeS, W::BrIf(2)]);
    field(pool, STATE, POOL_LOCAL, code);
    code.extend([W::I32Const(DRAINING), W::I32Eq, W::If(BlockType::Empty)]);
    field(pool, QUEUE, POOL_LOCAL, code);
    let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
    code.extend([W::Call(empty), W::BrIf(3), W::End]);
    worker_count(pool, POOL_LOCAL, linker, code)?;
    field(pool, CORE, POOL_LOCAL, code);
    code.push(W::I32GtS);
    field(pool, CORE_TIMEOUT, POOL_LOCAL, code);
    code.extend([
        W::I32Or,
        W::LocalSet(TIMED_LOCAL),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([W::LocalGet(TIMED_LOCAL), W::If(BlockType::Result(PAYLOAD))]);
    field(pool, QUEUE, POOL_LOCAL, code);
    field(pool, KEEP_ALIVE, POOL_LOCAL, code);
    let nanos = linker.object_constant(UNIT, "NANOSECONDS");
    let timed = virtual_call(BLOCKING_QUEUE, "poll", POLL_TIMED, linker)?;
    code.extend([
        W::Call(linker.initialize(nanos.owner)),
        W::GlobalGet(nanos.index),
        W::Call(timed),
        W::Else,
    ]);
    field(pool, QUEUE, POOL_LOCAL, code);
    code.extend([
        W::Call(virtual_call(BLOCKING_QUEUE, "take", POLL, linker)?),
        W::End,
        W::LocalSet(TASK_LOCAL),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    let interrupted = linker.exception(Builtin::InterruptedException);
    code.extend([
        W::LocalTee(FAILURE_LOCAL),
        W::RefTestNonNull(HeapType::Concrete(interrupted)),
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(FAILURE_LOCAL),
        W::Br(3),
        W::End,
        W::Br(3),
        W::End,
        W::LocalGet(TASK_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    worker_count(pool, POOL_LOCAL, linker, code)?;
    code.extend([W::I32Const(1), W::I32GtS]);
    field(pool, QUEUE, POOL_LOCAL, code);
    code.extend([W::Call(empty), W::I32Or, W::BrIf(3), W::Br(2), W::End]);
    Ok(())
}

fn run_task<R: Read + Seek>(
    pool: u32,
    worker: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    store(worker, 0, BUSY, W::I32Const(1), code);
    add_counter(pool, ACTIVE, false, 1, code);
    field(pool, STATE, POOL_LOCAL, code);
    code.extend([W::I32Const(STOPPING), W::I32GeS, W::If(BlockType::Empty)]);
    field(worker, THREAD, 0, code);
    code.extend([
        W::Call(virtual_call(Builtin::Thread, "interrupt", "()V", linker)?),
        W::Else,
    ]);
    let clear_interrupt = interrupted(linker)?;
    code.extend([W::Call(clear_interrupt), W::Drop, W::End]);

    let before = hook(pool, "beforeExecute", BEFORE, linker)?;
    let after = hook(pool, "afterExecute", AFTER, linker)?;
    let run = virtual_call(Builtin::Sam(sam::RUNNABLE), "run", "()V", linker)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.push(W::LocalGet(POOL_LOCAL));
    field(worker, THREAD, 0, code);
    code.extend([
        W::LocalGet(TASK_LOCAL),
        W::Call(before),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([W::LocalGet(TASK_LOCAL), W::Call(run), W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(USER_FAILURE),
        W::LocalGet(POOL_LOCAL),
        W::LocalGet(TASK_LOCAL),
        W::LocalGet(USER_FAILURE),
        W::Call(after),
        W::LocalGet(USER_FAILURE),
        W::Throw(TAG),
        W::End,
        W::LocalGet(POOL_LOCAL),
        W::LocalGet(TASK_LOCAL),
        W::RefNull(NULL_REF),
        W::Call(after),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::LocalSet(FAILURE_LOCAL), W::End]);
    store(worker, 0, BUSY, W::I32Const(0), code);
    add_counter(pool, ACTIVE, false, -1, code);
    add_counter(pool, COMPLETED, true, 1, code);
    Ok(())
}

fn add_counter(pool: u32, member: u32, long: bool, delta: i32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(POOL_LOCAL), cast(pool)]);
    field(pool, member, POOL_LOCAL, code);
    code.extend(if long {
        [W::I64Const(i64::from(delta)), W::I64Add]
    } else {
        [W::I32Const(delta), W::I32Add]
    });
    code.push(W::StructSet {
        struct_type_index: pool,
        field_index: member,
    });
}

pub(super) fn worker_exit<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let remove = virtual_call(COLLECTION, "remove", CHANGE, linker)?;
    field(pool, WORKERS, 0, code);
    code.extend([W::LocalGet(1), W::Call(remove), W::Drop]);
    let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
    field(pool, STATE, 0, code);
    code.extend([W::I32Const(DRAINING), W::I32Eq, W::If(BlockType::Empty)]);
    field(pool, QUEUE, 0, code);
    code.extend([W::Call(empty), W::If(BlockType::Empty)]);
    interrupt_workers(pool, false, 3, linker, code)?;
    code.extend([W::End, W::End, W::LocalGet(0)]);
    code.push(W::Call(private_call(pool, "tryTerminate", "()V", linker)?));
    field(pool, STATE, 0, code);
    code.extend([W::I32Const(STOPPING), W::I32LtS, W::If(BlockType::Empty)]);
    field(pool, QUEUE, 0, code);
    code.extend([W::Call(empty), W::I32Eqz]);
    worker_count(pool, 0, linker, code)?;
    code.extend([
        W::I32Eqz,
        W::I32And,
        W::LocalGet(2),
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    let add = private_call(pool, "addWorker", ADD_WORKER, linker)?;
    code.extend([
        W::LocalGet(0),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::Call(add),
        W::Drop,
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn shutdown<R: Read + Seek>(
    pool: u32,
    stop: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let target = if stop { STOPPING } else { DRAINING };
    field(pool, STATE, 0, code);
    code.extend([W::I32Const(target), W::I32LtS, W::If(BlockType::Empty)]);
    store(pool, 0, STATE, W::I32Const(target), code);
    code.push(W::End);
    interrupt_workers(pool, stop, 1, linker, code)?;
    if stop {
        let (list, init) = construct(pool, ARRAY_LIST, "()V", linker)?;
        code.extend([W::StructNewDefault(list), W::LocalTee(3), W::Call(init)]);
        field(pool, QUEUE, 0, code);
        let drain = virtual_call(
            BLOCKING_QUEUE,
            "drainTo",
            "(Ljava/util/Collection;)I",
            linker,
        )?;
        code.extend([W::LocalGet(3), W::Call(drain), W::Drop]);
        drain_unready(pool, linker, code)?;
    } else {
        code.extend([
            W::LocalGet(0),
            W::Call(hook(pool, "onShutdown", "()V", linker)?),
        ]);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(private_call(pool, "tryTerminate", "()V", linker)?),
    ]);
    if stop {
        code.push(W::LocalGet(3));
    }
    Ok(vec![PAYLOAD; if stop { 3 } else { 2 }])
}

fn drain_unready<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const ITERATOR_LOCAL: u32 = 1;
    const TASK: u32 = 2;
    const RESULT: u32 = 3;
    let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
    field(pool, QUEUE, 0, code);
    code.extend([W::Call(empty), W::I32Eqz, W::If(BlockType::Empty)]);
    let (copy, init) = construct(pool, ARRAY_LIST, "(Ljava/util/Collection;)V", linker)?;
    let iterator = virtual_call(COLLECTION, "iterator", "()Ljava/util/Iterator;", linker)?;
    let has_next = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", POLL, linker)?;
    let remove = virtual_call(COLLECTION, "remove", CHANGE, linker)?;
    let add = virtual_call(COLLECTION, "add", CHANGE, linker)?;
    code.extend([W::StructNewDefault(copy), W::LocalTee(ITERATOR_LOCAL)]);
    field(pool, QUEUE, 0, code);
    code.extend([
        W::Call(init),
        W::LocalGet(ITERATOR_LOCAL),
        W::Call(iterator),
        W::LocalSet(ITERATOR_LOCAL),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITERATOR_LOCAL),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ITERATOR_LOCAL),
        W::Call(next),
        W::LocalSet(TASK),
    ]);
    field(pool, QUEUE, 0, code);
    code.extend([
        W::LocalGet(TASK),
        W::Call(remove),
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::LocalGet(TASK),
        W::Call(add),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn interrupt_workers<R: Read + Seek>(
    pool: u32,
    all: bool,
    iterator_local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let worker = iterator_local + 1;
    let iterator = virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", linker)?;
    let more = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", POLL, linker)?;
    let java_interrupt = virtual_call(Builtin::Thread, "interrupt", "()V", linker)?;
    let kind = linker.classes.load_builtin(builtin(Worker));
    field(pool, WORKERS, 0, code);
    code.extend([
        W::Call(iterator),
        W::LocalSet(iterator_local),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iterator_local),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(iterator_local),
        W::Call(next),
        W::LocalSet(worker),
    ]);
    if !all {
        field(kind, BUSY, worker, code);
        code.push(W::BrIf(0));
    }
    field(kind, THREAD, worker, code);
    code.extend([W::Call(java_interrupt), W::Br(0), W::End, W::End]);
    Ok(())
}

pub(super) fn try_terminate<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(pool, STATE, 0, code);
    code.extend([
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(1),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    worker_count(pool, 0, linker, code)?;
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    field(pool, STATE, 0, code);
    code.extend([W::I32Const(DRAINING), W::I32Eq, W::If(BlockType::Empty)]);
    field(pool, QUEUE, 0, code);
    let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
    code.extend([
        W::Call(empty),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::End,
    ]);
    store(pool, 0, STATE, W::I32Const(TIDYING), code);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(hook(pool, "terminated", "()V", linker)?),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::LocalSet(1), W::End]);
    store(pool, 0, STATE, W::I32Const(TERMINATED), code);
    field(pool, LOCK, 0, code);
    let notify = virtual_call(Builtin::Object, "notifyAll", "()V", linker)?;
    code.extend([
        W::Call(notify),
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn await_termination<R: Read + Seek>(
    pool: u32,
    monitor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const DURATION: u32 = 3;
    const START: u32 = 4;
    const REMAINING: u32 = 5;
    nonnull(2, linker, code);
    if linker.classes.builtin(pool) == Some(builtin(PerTaskPool)) {
        // An already terminated per-task executor never enters the latch
        // wait, so it leaves the caller's interrupt status intact.
        field(pool, STATE, 0, code);
        code.extend([
            W::I32Const(TERMINATED),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
        ]);
    }
    let nanos = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
    let wait = virtual_call(Builtin::Object, "wait", "(JI)V", linker)?;
    code.extend([W::Call(interrupted(linker)?), W::If(BlockType::Empty)]);
    throw(Builtin::InterruptedException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(nanos),
        W::LocalSet(DURATION),
    ]);
    clock(linker, code);
    code.extend([W::LocalSet(START), W::Loop(BlockType::Empty)]);
    field(pool, STATE, 0, code);
    code.extend([
        W::I32Const(TERMINATED),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(DURATION),
        W::I64Const(0),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(DURATION),
    ]);
    clock(linker, code);
    code.extend([
        W::LocalGet(START),
        W::I64Sub,
        W::I64Sub,
        W::LocalTee(REMAINING),
        W::I64Const(0),
        W::I64LeS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(pool, monitor, 0, code);
    code.extend([
        W::LocalGet(REMAINING),
        W::I64Const(1_000_000),
        W::I64DivU,
        W::LocalGet(REMAINING),
        W::I64Const(1_000_000),
        W::I64RemU,
        W::I32WrapI64,
        W::Call(wait),
        W::Br(0),
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![ValType::I64; 3])
}

pub(super) fn core_timeout<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.push(W::LocalGet(1));
    field(pool, KEEP_ALIVE, 0, code);
    code.extend([W::I64Eqz, W::I32And, W::If(BlockType::Empty)]);
    let error = linker.exception(Builtin::IllegalArgumentException);
    let text = crate::wasm::bytecode::concat::word(
        "Core threads must have nonzero keep alive times",
        linker,
    );
    exceptions::throw_new_with_message(error, W::Call(text), code);
    code.push(W::End);
    store(pool, 0, CORE_TIMEOUT, W::LocalGet(1), code);
    code.extend([W::LocalGet(1), W::If(BlockType::Empty)]);
    interrupt_workers(pool, false, 2, linker, code)?;
    code.push(W::End);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn keep_alive<R: Read + Seek>(
    pool: u32,
    write: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if write {
        code.extend([
            W::LocalGet(1),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
        ]);
        argument_exception(Builtin::IllegalArgumentException, "time must be non-negative", linker, code);
        code.extend([W::End, W::LocalGet(1), W::I64Eqz]);
        field(pool, CORE_TIMEOUT, 0, code);
        code.extend([W::I32And, W::If(BlockType::Empty)]);
        let error = linker.exception(Builtin::IllegalArgumentException);
        let text = crate::wasm::bytecode::concat::word(
            "Core threads must have nonzero keep alive times",
            linker,
        );
        exceptions::throw_new_with_message(error, W::Call(text), code);
        code.push(W::End);
        require_argument(2, "unit", linker, code);
        let nanos = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(nanos),
            W::LocalTee(3),
        ]);
        field(pool, KEEP_ALIVE, 0, code);
        code.push(W::I64LtS);
        store(pool, 0, KEEP_ALIVE, W::LocalGet(3), code);
        code.push(W::If(BlockType::Empty));
        interrupt_workers(pool, false, 4, linker, code)?;
        code.push(W::End);
        Ok(vec![ValType::I64, PAYLOAD, PAYLOAD])
    } else {
        nonnull(1, linker, code);
        let convert = virtual_call(
            UNIT,
            "convert",
            "(JLjava/util/concurrent/TimeUnit;)J",
            linker,
        )?;
        code.push(W::LocalGet(1));
        field(pool, KEEP_ALIVE, 0, code);
        let nanos = linker.object_constant(UNIT, "NANOSECONDS");
        code.extend([
            W::Call(linker.initialize(nanos.owner)),
            W::GlobalGet(nanos.index),
            W::Call(convert),
        ]);
        Ok(Vec::new())
    }
}

fn interrupted<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: Builtin::Thread.name().into(),
            name: "interrupted".into(),
            descriptor: "()Z".into(),
        },
        false,
    )
}
