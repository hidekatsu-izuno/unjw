//! Task submission, deadlines, periodic completion, and shutdown policies.

use super::*;
use crate::wasm::bytecode::{concurrent::future_task, link::NULL_REF};
use wasm_encoder::HeapType;

const FUTURE: Builtin = Builtin::Concurrent(Class::Future);
const DELAYED: Builtin = Builtin::Concurrent(Class::Delayed);
const LIST: Builtin = Builtin::Collections(Collections::List);
const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
const INSERT: &str = "(Ljava/lang/Object;)Z";
const CANCEL: &str = "(Z)Z";

// Leave room for the signed difference between an overdue task and a
// distant deadline, as in ScheduledThreadPoolExecutor.triggerTime.
fn limit_delay(scratch: u32, code: &mut Vec<W<'static>>) {
    const MAX_NANOS: i64 = (i64::MAX >> 1) - 1;
    code.extend([
        W::LocalTee(scratch),
        W::I64Const(MAX_NANOS),
        W::LocalGet(scratch),
        W::I64Const(MAX_NANOS),
        W::I64LeS,
        W::Select,
    ]);
}

pub(super) fn submit<R: Read + Seek>(
    scheduler: u32,
    work: Work,
    timing: Timing,
    result: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let parameters = match timing {
        Timing::Immediate => 2 + u32::from(matches!(work, Work::WithResult)),
        Timing::Delayed => 4,
        Timing::Rate | Timing::FixedDelay => 5,
    };
    let task_local = parameters;
    let wrapped = parameters + 1;
    let deadline = parameters + 2;
    let period = parameters + 3;
    let order = parameters + 4;
    nonnull(1, linker, code);
    if matches!(timing, Timing::Rate | Timing::FixedDelay) {
        code.extend([
            W::LocalGet(3),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    if matches!(timing, Timing::Immediate) {
        future_task::clock(linker, code);
    } else {
        let unit = parameters - 1;
        nonnull(unit, linker, code);
        let nanos = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
        if matches!(timing, Timing::Rate | Timing::FixedDelay) {
            if matches!(timing, Timing::FixedDelay) {
                code.push(W::I64Const(0));
            }
            code.extend([W::LocalGet(unit), W::LocalGet(3), W::Call(nanos)]);
            if matches!(timing, Timing::FixedDelay) {
                limit_delay(period, code);
                code.push(W::I64Sub);
            }
            code.push(W::LocalSet(period));
        }
        future_task::clock(linker, code);
        code.extend([
            W::LocalGet(unit),
            W::LocalGet(2),
            W::I64Const(0),
            W::LocalGet(2),
            W::I64Const(0),
            W::I64GeS,
            W::Select,
            W::Call(nanos),
        ]);
        limit_delay(deadline, code);
        code.push(W::I64Add);
    }
    code.push(W::LocalSet(deadline));
    field(scheduler, SEQUENCE, 0, code);
    code.extend([
        W::LocalSet(order),
        W::LocalGet(0),
        cast(scheduler),
        W::LocalGet(order),
        W::I64Const(1),
        W::I64Add,
        W::StructSet {
            struct_type_index: scheduler,
            field_index: SEQUENCE,
        },
    ]);

    let task = linker.builtin_instance(TASK);
    let future = linker.classes.load_builtin(future_task::TASK);
    let callable = matches!(work, Work::Callable);
    let init = linker
        .construct(
            scheduler,
            &MethodRef {
                class: future_task::TASK.name().into(),
                name: "<init>".into(),
                descriptor: if callable {
                    future_task::CALLABLE_CTOR
                } else {
                    future_task::RUNNABLE_CTOR
                }
                .into(),
            },
            future,
            task,
        )?
        .expect("FutureTask constructor");
    code.extend([
        W::StructNewDefault(task),
        W::LocalTee(task_local),
        W::LocalGet(1),
    ]);
    if !callable {
        code.push(if matches!(work, Work::WithResult) {
            W::LocalGet(2)
        } else {
            W::RefNull(NULL_REF)
        });
    }
    code.push(W::Call(init));
    for (member, local) in [
        (SCHEDULER, 0),
        (DEADLINE, deadline),
        (PERIOD, period),
        (ORDER, order),
    ] {
        store(task, task_local, member, W::LocalGet(local), code);
    }
    let decorate = scheduler_call(
        scheduler,
        "decorateTask",
        if callable {
            DECORATE_CALLABLE
        } else {
            DECORATE_RUNNABLE
        },
        true,
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(task_local),
        W::Call(decorate),
        W::LocalSet(wrapped),
    ]);
    store(task, task_local, DECORATED, W::LocalGet(wrapped), code);
    let enqueue = scheduler_call(scheduler, "delayedExecute", ENQUEUE, false, linker)?;
    code.extend([W::LocalGet(0), W::LocalGet(wrapped), W::Call(enqueue)]);
    if result {
        code.push(W::LocalGet(wrapped));
    }
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I64,
        ValType::I64,
        ValType::I64,
    ])
}

fn scheduler_call<R: Read + Seek>(
    caller: u32,
    name: &str,
    descriptor: &str,
    virtual_dispatch: bool,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let reference = MethodRef {
        class: SCHEDULED.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(if virtual_dispatch {
        linker.virtual_call(caller, &reference, false)?.0
    } else {
        linker.special_call(caller, &reference, false)?.0
    })
}

pub(super) fn can_run<R: Read + Seek>(
    scheduler: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(scheduler, STATE, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    field(scheduler, STATE, 0, code);
    code.extend([
        W::I32Const(STOPPING),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    let periodic = virtual_call(RUNNABLE_SCHEDULED, "isPeriodic", "()Z", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(periodic),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(scheduler, CONTINUE_PERIODIC, 0, code);
    code.push(W::Else);
    field(scheduler, EXECUTE_DELAYED, 0, code);
    if linker.classes.target_release() >= 17 {
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
        ]);
        nanos_delay(1, linker, code)?;
        code.extend([W::I64Const(0), W::I64LeS, W::End]);
    }
    code.push(W::End);
    Ok(Vec::new())
}

pub(super) fn enqueue<R: Read + Seek>(
    scheduler: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(scheduler, STATE, 0, code);
    code.extend([W::I32Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    field(scheduler, HANDLER, 0, code);
    let reject = virtual_call(builtin(Handler), "rejectedExecution", REJECT, linker)?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(reject),
        W::Return,
        W::End,
    ]);
    add(scheduler, 0, 1, linker, code)?;
    let can_run = scheduler_call(
        scheduler,
        "canRunInCurrentRunState",
        KEEP_TASK,
        true,
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(can_run),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let remove = virtual_call(builtin(Pool), "remove", "(Ljava/lang/Runnable;)Z", linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(remove),
        W::If(BlockType::Empty),
    ]);
    cancel_task(1, linker, code)?;
    code.extend([W::Return, W::End, W::End]);
    ensure_prestart(0, linker, code)?;
    Ok(Vec::new())
}

fn add<R: Read + Seek>(
    scheduler: u32,
    local: u32,
    task: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(scheduler, QUEUE, local, code);
    let add = virtual_call(BLOCKING_QUEUE, "add", INSERT, linker)?;
    code.extend([W::LocalGet(task), W::Call(add), W::Drop]);
    Ok(())
}

fn ensure_prestart<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let pool = linker.classes.load_builtin(builtin(Pool));
    let ensure = private_call(pool, "ensurePrestart", "()V", linker)?;
    code.extend([W::LocalGet(local), W::Call(ensure)]);
    Ok(())
}

fn cancel_task<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let cancel = virtual_call(FUTURE, "cancel", CANCEL, linker)?;
    code.extend([W::LocalGet(local), W::I32Const(0), W::Call(cancel), W::Drop]);
    Ok(())
}

pub(super) fn delay<R: Read + Seek>(
    task: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    let convert = virtual_call(
        UNIT,
        "convert",
        "(JLjava/util/concurrent/TimeUnit;)J",
        linker,
    )?;
    let nanos = linker.object_constant(UNIT, "NANOSECONDS");
    code.push(W::LocalGet(1));
    field(task, DEADLINE, 0, code);
    future_task::clock(linker, code);
    code.extend([
        W::I64Sub,
        W::Call(linker.initialize(nanos.owner)),
        W::GlobalGet(nanos.index),
        W::Call(convert),
    ]);
    Ok(Vec::new())
}

fn nanos_delay<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get = virtual_call(DELAYED, "getDelay", GET_DELAY, linker)?;
    let nanos = linker.object_constant(UNIT, "NANOSECONDS");
    code.extend([
        W::LocalGet(local),
        W::Call(linker.initialize(nanos.owner)),
        W::GlobalGet(nanos.index),
        W::Call(get),
    ]);
    Ok(())
}

pub(super) fn compare<R: Read + Seek>(
    task: u32,
    bridge: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if bridge {
        let target = linker.classes.load_builtin(DELAYED);
        let compare = linker
            .virtual_call(
                task,
                &MethodRef {
                    class: TASK.name().into(),
                    name: "compareTo".into(),
                    descriptor: COMPARE_DELAYED.into(),
                },
                false,
            )?
            .0;
        code.extend([W::LocalGet(0), W::LocalGet(1)]);
        linker.checked_cast(target, 2, code);
        code.push(W::Call(compare));
        return Ok(vec![PAYLOAD]);
    }
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(task)),
        W::If(BlockType::Result(ValType::I64)),
    ]);
    field(task, DEADLINE, 0, code);
    field(task, DEADLINE, 1, code);
    code.extend([
        W::I64Sub,
        W::LocalTee(2),
        W::I64Eqz,
        W::If(BlockType::Empty),
    ]);
    field(task, ORDER, 0, code);
    field(task, ORDER, 1, code);
    code.extend([
        W::I64LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
        W::I32Const(1),
        W::End,
        W::Return,
        W::End,
    ]);
    code.extend([W::LocalGet(2), W::Else]);
    nanos_delay(0, linker, code)?;
    nanos_delay(1, linker, code)?;
    code.extend([
        W::I64Sub,
        W::End,
        W::LocalTee(2),
        W::I64Const(0),
        W::I64GtS,
        W::LocalGet(2),
        W::I64Const(0),
        W::I64LtS,
        W::I32Sub,
    ]);
    Ok(vec![ValType::I64])
}

pub(super) fn cancel<R: Read + Seek>(
    task: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scheduler = linker.classes.load_builtin(SCHEDULED);
    let super_cancel = super_call(task, "cancel", CANCEL, linker)?;
    let remove = virtual_call(builtin(Pool), "remove", "(Ljava/lang/Runnable;)Z", linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(super_cancel),
        W::LocalTee(2),
        W::If(BlockType::Empty),
    ]);
    field(task, SCHEDULER, 0, code);
    code.push(W::LocalSet(3));
    field(scheduler, REMOVE_CANCELLED, 3, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(0),
        W::Call(remove),
        W::Drop,
        W::End,
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}

pub(super) fn run<R: Read + Seek>(
    task: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scheduler = linker.classes.load_builtin(SCHEDULED);
    let can_run = scheduler_call(task, "canRunInCurrentRunState", KEEP_TASK, true, linker)?;
    field(task, SCHEDULER, 0, code);
    code.extend([
        W::LocalTee(1),
        W::LocalGet(0),
        W::Call(can_run),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    cancel_task(0, linker, code)?;
    code.extend([W::Return, W::End]);
    field(task, PERIOD, 0, code);
    code.extend([W::LocalTee(3), W::I64Eqz, W::If(BlockType::Empty)]);
    code.extend([
        W::LocalGet(0),
        W::Call(super_call(task, "run", "()V", linker)?),
        W::Return,
        W::End,
    ]);
    code.extend([
        W::LocalGet(0),
        W::Call(super_call(task, "runAndReset", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(task),
        W::LocalGet(3),
        W::I64Const(0),
        W::I64GtS,
        W::If(BlockType::Result(ValType::I64)),
    ]);
    field(task, DEADLINE, 0, code);
    code.extend([W::LocalGet(3), W::I64Add, W::Else]);
    future_task::clock(linker, code);
    code.extend([
        W::LocalGet(3),
        W::I64Sub,
        W::End,
        W::StructSet {
            struct_type_index: task,
            field_index: DEADLINE,
        },
    ]);
    field(task, DECORATED, 0, code);
    code.extend([
        W::LocalSet(2),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(can_run),
        W::If(BlockType::Empty),
    ]);
    add(scheduler, 1, 2, linker, code)?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(can_run),
        W::If(BlockType::Empty),
    ]);
    ensure_prestart(1, linker, code)?;
    code.extend([W::Return, W::End]);
    let remove = virtual_call(builtin(Pool), "remove", "(Ljava/lang/Runnable;)Z", linker)?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(remove),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    ensure_prestart(1, linker, code)?;
    code.extend([W::Return, W::End, W::End]);
    cancel_task(2, linker, code)?;
    code.push(W::End);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I64])
}

fn super_call<R: Read + Seek>(
    task: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .special_call(
            task,
            &MethodRef {
                class: future_task::TASK.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}

pub(super) fn clean_queue<R: Read + Seek>(
    scheduler: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (copy, init) = construct(scheduler, ARRAY_LIST, "(Ljava/util/Collection;)V", linker)?;
    let iter = virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", linker)?;
    let more = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", "()Ljava/lang/Object;", linker)?;
    let remove = virtual_call(BLOCKING_QUEUE, "remove", INSERT, linker)?;
    let cancelled = virtual_call(FUTURE, "isCancelled", "()Z", linker)?;
    let allowed = scheduler_call(
        scheduler,
        "canRunInCurrentRunState",
        KEEP_TASK,
        true,
        linker,
    )?;
    let runnable = linker.classes.load_builtin(RUNNABLE_SCHEDULED);
    code.extend([W::StructNewDefault(copy), W::LocalTee(1)]);
    field(scheduler, QUEUE, 0, code);
    code.extend([
        W::Call(init),
        W::LocalGet(1),
        W::Call(iter),
        W::LocalSet(1),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::Call(next),
        W::LocalTee(2),
    ]);
    linker.type_test(runnable, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(cancelled),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(allowed),
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    field(scheduler, QUEUE, 0, code);
    code.extend([W::LocalGet(2), W::Call(remove), W::If(BlockType::Empty)]);
    cancel_task(2, linker, code)?;
    code.extend([W::End, W::End, W::End, W::Br(0), W::End, W::End]);
    let pool = linker.classes.load_builtin(builtin(Pool));
    code.extend([
        W::LocalGet(0),
        W::Call(private_call(pool, "tryTerminate", "()V", linker)?),
    ]);
    Ok(vec![PAYLOAD; 2])
}
