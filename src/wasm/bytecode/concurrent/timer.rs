//! Single-threaded Java timers and task state shared with their callers.

mod worker;

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{
    ABSTRACT, BRIDGE, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC, SYNCHRONIZED, SYNTHETIC,
};
use crate::wasm::bytecode::{
    Value,
    boxing::Primitive,
    collections,
    concat::word,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
    references::Class as Reference,
};

use super::{Class, Class::*};

const TASK: Builtin = Builtin::Concurrent(TimerTask);
const OWNER: Builtin = Builtin::Concurrent(Timer);
const WORKER: Builtin = Builtin::Concurrent(TimerWorker);
const ENTRY: Builtin = Builtin::Concurrent(TimerEntry);
const REAPER: Builtin = Builtin::Concurrent(TimerReaper);
const CLEANABLE: Builtin = Builtin::Reference(Reference::Cleanable);
const QUEUE: Builtin = Builtin::Collections(collections::Class::PriorityQueue);

const WORK: u32 = 0;
const CLEANUP: u32 = 1;
const TASK_STATE: u32 = 0;
const TASK_TIME: u32 = 1;
const TASK_PERIOD: u32 = 2;
const VIRGIN: i32 = 0;
const SCHEDULED: i32 = 1;
const EXECUTED: i32 = 2;
const CANCELLED: i32 = 3;

const TASK_RESULT: &str = "()Ljava/util/TimerTask;";
const ENQUEUE: &str = "(Ljava/util/TimerTask;JJ)V";

pub(super) const TIMER_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD];
pub(super) const TASK_FIELDS: &[ValType] = &[ValType::I32, ValType::I64, ValType::I64];
pub(super) const WORKER_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32];
pub(super) const ENTRY_FIELDS: &[ValType] = &[PAYLOAD];
pub(super) const REAPER_FIELDS: &[ValType] = &[PAYLOAD];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool, bool),
    Serial,
    Schedule {
        absolute: bool,
        periodic: bool,
        rate: bool,
    },
    Cancel,
    Purge,
    TaskInit,
    TaskRun,
    TaskCancel,
    TaskTime,
    EntryCompare(bool),
    Enqueue,
    WorkerCancel,
    WorkerStop,
    WorkerPurge,
    WorkerTake,
    WorkerWait,
    WorkerRun,
    Reap(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Timer, "<init>", "()V") => Self::Init(false, false),
        (Timer, "<init>", "(Z)V") => Self::Init(false, true),
        (Timer, "<init>", "(Ljava/lang/String;)V") => Self::Init(true, false),
        (Timer, "<init>", "(Ljava/lang/String;Z)V") => Self::Init(true, true),
        (Timer, "serialNumber", "()I") => Self::Serial,
        (Timer, "schedule", "(Ljava/util/TimerTask;J)V") => Self::Schedule { absolute: false, periodic: false, rate: false },
        (Timer, "schedule", "(Ljava/util/TimerTask;Ljava/util/Date;)V") => Self::Schedule { absolute: true, periodic: false, rate: false },
        (Timer, "schedule" | "scheduleAtFixedRate", ENQUEUE) => Self::Schedule { absolute: false, periodic: true, rate: name == "scheduleAtFixedRate" },
        (Timer, "schedule" | "scheduleAtFixedRate", "(Ljava/util/TimerTask;Ljava/util/Date;J)V") => Self::Schedule { absolute: true, periodic: true, rate: name == "scheduleAtFixedRate" },
        (Timer, "cancel", "()V") => Self::Cancel,
        (Timer, "purge", "()I") => Self::Purge,
        (TimerTask, "<init>", "()V") => Self::TaskInit,
        (TimerTask, "run", "()V") => Self::TaskRun,
        (TimerTask, "cancel", "()Z") => Self::TaskCancel,
        (TimerTask, "scheduledExecutionTime", "()J") => Self::TaskTime,
        (TimerEntry, "compareTo", "(Ljava/lang/Object;)I" | "(Lunjw/internal/TimerEntry;)I") => Self::EntryCompare(descriptor == "(Ljava/lang/Object;)I"),
        (TimerWorker, "enqueue", ENQUEUE) => Self::Enqueue,
        (TimerWorker, "cancel", "()V") => Self::WorkerCancel,
        (TimerWorker, "stopAccepting", "()V") => Self::WorkerStop,
        (TimerWorker, "purge", "()I") => Self::WorkerPurge,
        (TimerWorker, "take", TASK_RESULT) => Self::WorkerTake,
        (TimerWorker, "waitForWork", "(J)V") => Self::WorkerWait,
        (TimerWorker, "run", "()V") => Self::WorkerRun,
        (TimerReaper, "run" | "finalize", "()V") => Self::Reap(name == "finalize"),
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::TaskInit | Self::Reap(true) => PROTECTED,
            Self::TaskRun => PUBLIC | ABSTRACT,
            Self::Serial => PRIVATE | STATIC,
            Self::EntryCompare(true) => PUBLIC | BRIDGE | SYNTHETIC,
            Self::Enqueue
            | Self::WorkerCancel
            | Self::WorkerStop
            | Self::WorkerPurge
            | Self::WorkerTake => PUBLIC | SYNCHRONIZED,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(named, daemon) => initialize(class, named, daemon, linker, code),
            Self::Serial => {
                let serial = linker.builtin_global("java/util/Timer/nextSerialNumber", Value::Int);
                code.extend([
                    W::GlobalGet(serial),
                    W::GlobalGet(serial),
                    W::I32Const(1),
                    W::I32Add,
                    W::GlobalSet(serial),
                ]);
                Ok(Vec::new())
            }
            Self::Schedule {
                absolute,
                periodic,
                rate,
            } => schedule(class, absolute, periodic, rate, linker, code),
            Self::Cancel | Self::Purge => {
                field(class, WORK, 0, code);
                let (method, descriptor) = if matches!(self, Self::Cancel) {
                    ("cancel", "()V")
                } else {
                    ("purge", "()I")
                };
                code.push(W::Call(virtual_call(WORKER, method, descriptor, linker)?));
                if matches!(self, Self::Cancel) && linker.classes.target_release() >= 21 {
                    field(class, CLEANUP, 0, code);
                    code.push(W::Call(virtual_call(CLEANABLE, "clean", "()V", linker)?));
                }
                Ok(Vec::new())
            }
            Self::TaskInit => Ok(Vec::new()),
            Self::TaskRun => unreachable!("abstract TimerTask.run"),
            Self::TaskCancel => {
                field(class, TASK_STATE, 0, code);
                code.extend([W::I32Const(SCHEDULED), W::I32Eq]);
                set(class, 0, TASK_STATE, code, |code| {
                    code.push(W::I32Const(CANCELLED))
                });
                Ok(Vec::new())
            }
            Self::TaskTime => {
                field(class, TASK_TIME, 0, code);
                field(class, TASK_PERIOD, 0, code);
                code.extend([
                    W::I64Const(0),
                    W::I64LtS,
                    W::If(BlockType::Result(ValType::I64)),
                ]);
                field(class, TASK_PERIOD, 0, code);
                code.extend([W::Else, W::I64Const(0)]);
                field(class, TASK_PERIOD, 0, code);
                code.extend([W::I64Sub, W::End, W::I64Add]);
                Ok(Vec::new())
            }
            Self::EntryCompare(bridge) => entry_compare(class, bridge, linker, code),
            Self::Reap(_) => {
                field(class, WORK, 0, code);
                code.push(W::Call(virtual_call(
                    WORKER,
                    "stopAccepting",
                    "()V",
                    linker,
                )?));
                Ok(Vec::new())
            }
            _ => worker::emit(self, class, linker, code),
        }
    }
}

fn initialize<R: Read + Seek>(
    class: u32,
    named: bool,
    daemon: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let name = 1 + u32::from(named) + u32::from(daemon);
    let thread = name + 1;
    if named {
        code.push(W::LocalGet(1));
    } else {
        let serial = static_call(class, OWNER, "serialNumber", "()I", linker)?;
        let decimal = static_call(
            class,
            Builtin::Wrapper(Primitive::Int),
            "toString",
            "(I)Ljava/lang/String;",
            linker,
        )?;
        code.extend([
            W::Call(word("Timer-", linker)),
            W::Call(serial),
            W::Call(decimal),
            W::Call(linker.concatenate_strings(2)),
        ]);
    }
    code.push(W::LocalSet(name));

    let queue = linker.builtin_instance(QUEUE);
    let queue_constructor = constructor(class, QUEUE, "()V", linker)?;
    code.extend([
        W::StructNewDefault(queue),
        W::LocalTee(thread),
        W::Call(queue_constructor),
    ]);
    let worker = linker.builtin_instance(WORKER);
    set(class, 0, WORK, code, |code| {
        code.extend([W::LocalGet(thread), W::I32Const(1), W::StructNew(worker)]);
    });

    let thread_type = linker.builtin_instance(Builtin::Thread);
    let thread_constructor = constructor(
        class,
        Builtin::Thread,
        "(Ljava/lang/Runnable;Ljava/lang/String;)V",
        linker,
    )?;
    let set_daemon = virtual_call(Builtin::Thread, "setDaemon", "(Z)V", linker)?;
    let start = virtual_call(Builtin::Thread, "start", "()V", linker)?;
    code.extend([W::StructNewDefault(thread_type), W::LocalTee(thread)]);
    field(class, WORK, 0, code);
    code.extend([W::LocalGet(name), W::Call(thread_constructor)]);
    register_cleanup(class, name, linker, code)?;
    code.extend([
        W::LocalGet(thread),
        if daemon {
            W::LocalGet(1 + u32::from(named))
        } else {
            W::I32Const(0)
        },
        W::Call(set_daemon),
        W::LocalGet(thread),
        W::Call(start),
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn register_cleanup<R: Read + Seek>(
    timer: u32,
    action: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let reaper = linker.builtin_instance(REAPER);
    field(timer, WORK, 0, code);
    code.extend([W::StructNew(reaper), W::LocalSet(action)]);
    if linker.classes.target_release() >= 21 {
        let cleaner = Builtin::Reference(Reference::Cleaner);
        let factory = static_call(
            timer,
            Builtin::Reference(Reference::CleanerFactory),
            "cleaner",
            "()Ljava/lang/ref/Cleaner;",
            linker,
        )?;
        let register = virtual_call(
            cleaner,
            "register",
            "(Ljava/lang/Object;Ljava/lang/Runnable;)Ljava/lang/ref/Cleaner$Cleanable;",
            linker,
        )?;
        code.extend([
            W::Call(factory),
            W::LocalGet(0),
            W::LocalGet(action),
            W::Call(register),
            W::LocalSet(action),
        ]);
    } else {
        let object = linker.classes.load_builtin(Builtin::Object);
        let init = linker.construct(
            timer,
            &MethodRef {
                class: Builtin::Object.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            object,
            reaper,
        )?;
        if let Some(init) = init {
            code.extend([W::LocalGet(action), W::Call(init)]);
        }
    }
    set(timer, 0, CLEANUP, code, |code| {
        code.push(W::LocalGet(action))
    });
    Ok(())
}

fn schedule<R: Read + Seek>(
    class: u32,
    absolute: bool,
    periodic: bool,
    rate: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if !absolute {
        code.extend([
            W::LocalGet(2),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
        ]);
        fail(
            Builtin::IllegalArgumentException,
            "Negative delay.",
            linker,
            code,
        );
        code.push(W::End);
    }
    if periodic {
        code.extend([
            W::LocalGet(3),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        fail(
            Builtin::IllegalArgumentException,
            "Non-positive period.",
            linker,
            code,
        );
        code.push(W::End);
    }
    field(class, WORK, 0, code);
    code.push(W::LocalGet(1));
    if absolute {
        let get_time = virtual_call(Builtin::Date, "getTime", "()J", linker)?;
        code.extend([W::LocalGet(2), W::Call(get_time)]);
    } else {
        clock(class, linker, code)?;
        code.extend([W::LocalGet(2), W::I64Add]);
    }
    if periodic {
        code.extend([
            W::LocalGet(3),
            W::I64Const(i64::MAX >> 1),
            W::I64GtS,
            W::If(BlockType::Empty),
            W::LocalGet(3),
            W::I64Const(1),
            W::I64ShrS,
            W::LocalSet(3),
            W::End,
        ]);
        if !rate {
            code.push(W::I64Const(0));
        }
        code.push(W::LocalGet(3));
        if !rate {
            code.push(W::I64Sub);
        }
    } else {
        code.push(W::I64Const(0));
    }
    code.push(W::Call(virtual_call(WORKER, "enqueue", ENQUEUE, linker)?));
    Ok(Vec::new())
}

fn entry_compare<R: Read + Seek>(
    class: u32,
    bridge: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if bridge {
        code.push(W::LocalGet(1));
        linker.checked_cast(class, 1, code);
        code.push(W::Drop);
    }
    nonnull(1, linker, code);
    let task = linker.classes.load_builtin(TASK);
    for local in [0, 1] {
        field(class, 0, local, code);
        code.extend([
            cast(task),
            W::StructGet {
                struct_type_index: task,
                field_index: TASK_TIME,
            },
        ]);
    }
    code.push(W::Call(static_call(
        class,
        Builtin::Wrapper(Primitive::Long),
        "compare",
        "(JJ)I",
        linker,
    )?));
    Ok(Vec::new())
}

fn clock<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(static_call(
        class,
        Builtin::System,
        "currentTimeMillis",
        "()J",
        linker,
    )?));
    Ok(())
}

fn constructor<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let class = linker.builtin_instance(owner);
    let reference = MethodRef {
        class: owner.name().into(),
        name: "<init>".into(),
        descriptor: descriptor.into(),
    };
    linker
        .construct(caller, &reference, class, class)?
        .context("timer helper constructor")
}

fn set(
    class: u32,
    receiver: u32,
    slot: u32,
    code: &mut Vec<W<'static>>,
    value: impl FnOnce(&mut Vec<W<'static>>),
) {
    code.extend([W::LocalGet(receiver), cast(class)]);
    value(code);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: slot,
    });
}

fn fail<R: Read + Seek>(
    class: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let literal = word(message, linker);
    exceptions::throw_new_with_message(linker.exception(class), W::Call(literal), code);
}
