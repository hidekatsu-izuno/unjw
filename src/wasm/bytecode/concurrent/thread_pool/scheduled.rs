//! Scheduled executors and their delayed runnable futures.

mod queue;
mod tasks;

use super::*;

const SCHEDULED: Builtin = builtin(ScheduledPool);
const RUNNABLE_SCHEDULED: Builtin = builtin(RunnableScheduled);
const TASK: Builtin = builtin(ScheduledTask);
const DELAYED_QUEUE: Builtin = builtin(DelayedWorkQueue);

const CONTINUE_PERIODIC: u32 = 13;
const EXECUTE_DELAYED: u32 = 14;
const REMOVE_CANCELLED: u32 = 15;
const SEQUENCE: u32 = 16;
pub(super) const POOL_FIELDS: &[ValType] =
    &[ValType::I32, ValType::I32, ValType::I32, ValType::I64];

const SCHEDULER: u32 = crate::wasm::bytecode::concurrent::future_task::FIELDS.len() as u32;
pub(super) const DEADLINE: u32 = SCHEDULER + 1;
const PERIOD: u32 = DEADLINE + 1;
const ORDER: u32 = PERIOD + 1;
const DECORATED: u32 = ORDER + 1;
pub(super) const TASK_FIELDS: &[ValType] =
    &[PAYLOAD, ValType::I64, ValType::I64, ValType::I64, PAYLOAD];
pub(super) const QUEUE_FIELDS: &[ValType] = &[PAYLOAD];

const INIT_CORE: &str = "(I)V";
const INIT_CORE_FACTORY: &str = "(ILjava/util/concurrent/ThreadFactory;)V";
const INIT_CORE_HANDLER: &str = "(ILjava/util/concurrent/RejectedExecutionHandler;)V";
const INIT_CORE_COMPLETE: &str =
    "(ILjava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V";
const CREATE: &str = "(I)Ljava/util/concurrent/ScheduledExecutorService;";
const CREATE_FACTORY: &str =
    "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;";
pub(super) const SCHEDULE_RUNNABLE: &str =
    "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;";
pub(super) const SCHEDULE_CALLABLE: &str = "(Ljava/util/concurrent/Callable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;";
pub(super) const REPEAT: &str =
    "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;";
const SUBMIT_RUNNABLE: &str = "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;";
const SUBMIT_RESULT: &str = "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;";
const SUBMIT_CALLABLE: &str = "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;";
const DECORATE_RUNNABLE: &str = "(Ljava/lang/Runnable;Ljava/util/concurrent/RunnableScheduledFuture;)Ljava/util/concurrent/RunnableScheduledFuture;";
const DECORATE_CALLABLE: &str = "(Ljava/util/concurrent/Callable;Ljava/util/concurrent/RunnableScheduledFuture;)Ljava/util/concurrent/RunnableScheduledFuture;";
const ENQUEUE: &str = "(Ljava/util/concurrent/RunnableScheduledFuture;)V";
const KEEP_TASK: &str = "(Ljava/util/concurrent/RunnableScheduledFuture;)Z";
const GET_DELAY: &str = "(Ljava/util/concurrent/TimeUnit;)J";
const COMPARE_DELAYED: &str = "(Ljava/util/concurrent/Delayed;)I";

pub(super) fn class_signature(owner: &str) -> Option<&'static str> {
    match owner {
        "java/util/concurrent/ScheduledFuture" => Some(
            "<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/Delayed;Ljava/util/concurrent/Future<TV;>;",
        ),
        "java/util/concurrent/RunnableScheduledFuture" => Some(
            "<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/RunnableFuture<TV;>;Ljava/util/concurrent/ScheduledFuture<TV;>;",
        ),
        _ => None,
    }
}

pub(super) fn signature(owner: &str, name: &str, descriptor: &str) -> Option<&'static str> {
    if !matches!(
        owner,
        "java/util/concurrent/ScheduledExecutorService"
            | "java/util/concurrent/ScheduledThreadPoolExecutor"
            | "java/util/concurrent/Executors$DelegatedScheduledExecutorService"
    ) {
        return None;
    }
    match (name, descriptor) {
        ("schedule", SCHEDULE_RUNNABLE) => Some(
            "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture<*>;",
        ),
        ("schedule", SCHEDULE_CALLABLE) => Some(
            "<V:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TV;>;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture<TV;>;",
        ),
        ("scheduleAtFixedRate" | "scheduleWithFixedDelay", REPEAT) => Some(
            "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture<*>;",
        ),
        ("decorateTask", DECORATE_RUNNABLE) => Some(
            "<V:Ljava/lang/Object;>(Ljava/lang/Runnable;Ljava/util/concurrent/RunnableScheduledFuture<TV;>;)Ljava/util/concurrent/RunnableScheduledFuture<TV;>;",
        ),
        ("decorateTask", DECORATE_CALLABLE) => Some(
            "<V:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TV;>;Ljava/util/concurrent/RunnableScheduledFuture<TV;>;)Ljava/util/concurrent/RunnableScheduledFuture<TV;>;",
        ),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Work {
    Runnable,
    Callable,
    WithResult,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Timing {
    Immediate,
    Delayed,
    Rate,
    FixedDelay,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Method {
    Abstract,
    Init(bool, bool),
    Factory(bool),
    Submit(Work, Timing, bool),
    Decorate,
    OnShutdown,
    CanRun,
    Enqueue,
    Policy(u32, bool),
    Delay,
    Compare(bool),
    Periodic,
    Run,
    Cancel,
    Queue(queue::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Pool(ScheduledService), "schedule", SCHEDULE_RUNNABLE | SCHEDULE_CALLABLE) => Self::Abstract,
        (Class::Pool(ScheduledService), "scheduleAtFixedRate" | "scheduleWithFixedDelay", REPEAT) => Self::Abstract,
        (Class::Pool(RunnableScheduled), "isPeriodic", "()Z") => Self::Abstract,
        (Class::Executors, "newScheduledThreadPool", CREATE | CREATE_FACTORY) => Self::Factory(descriptor == CREATE_FACTORY),
        (Class::Pool(ScheduledPool), "<init>", INIT_CORE | INIT_CORE_FACTORY | INIT_CORE_HANDLER | INIT_CORE_COMPLETE) =>
            Self::Init(matches!(descriptor, INIT_CORE_FACTORY | INIT_CORE_COMPLETE), matches!(descriptor, INIT_CORE_HANDLER | INIT_CORE_COMPLETE)),
        (Class::Pool(ScheduledPool), "schedule", SCHEDULE_RUNNABLE) => Self::Submit(Work::Runnable, Timing::Delayed, true),
        (Class::Pool(ScheduledPool), "schedule", SCHEDULE_CALLABLE) => Self::Submit(Work::Callable, Timing::Delayed, true),
        (Class::Pool(ScheduledPool), "scheduleAtFixedRate", REPEAT) => Self::Submit(Work::Runnable, Timing::Rate, true),
        (Class::Pool(ScheduledPool), "scheduleWithFixedDelay", REPEAT) => Self::Submit(Work::Runnable, Timing::FixedDelay, true),
        (Class::Pool(ScheduledPool), "submit", SUBMIT_RUNNABLE) => Self::Submit(Work::Runnable, Timing::Immediate, true),
        (Class::Pool(ScheduledPool), "submit", SUBMIT_RESULT) => Self::Submit(Work::WithResult, Timing::Immediate, true),
        (Class::Pool(ScheduledPool), "submit", SUBMIT_CALLABLE) => Self::Submit(Work::Callable, Timing::Immediate, true),
        (Class::Pool(ScheduledPool), "execute", EXECUTE) => Self::Submit(Work::Runnable, Timing::Immediate, false),
        (Class::Pool(ScheduledPool), "decorateTask", DECORATE_RUNNABLE | DECORATE_CALLABLE) => Self::Decorate,
        (Class::Pool(ScheduledPool), "onShutdown", "()V") => Self::OnShutdown,
        (Class::Pool(ScheduledPool), "canRunInCurrentRunState", KEEP_TASK) => Self::CanRun,
        (Class::Pool(ScheduledPool), "delayedExecute", ENQUEUE) => Self::Enqueue,
        (Class::Pool(ScheduledPool), "getContinueExistingPeriodicTasksAfterShutdownPolicy", "()Z") => Self::Policy(CONTINUE_PERIODIC, false),
        (Class::Pool(ScheduledPool), "getExecuteExistingDelayedTasksAfterShutdownPolicy", "()Z") => Self::Policy(EXECUTE_DELAYED, false),
        (Class::Pool(ScheduledPool), "getRemoveOnCancelPolicy", "()Z") => Self::Policy(REMOVE_CANCELLED, false),
        (Class::Pool(ScheduledPool), "setContinueExistingPeriodicTasksAfterShutdownPolicy", "(Z)V") => Self::Policy(CONTINUE_PERIODIC, true),
        (Class::Pool(ScheduledPool), "setExecuteExistingDelayedTasksAfterShutdownPolicy", "(Z)V") => Self::Policy(EXECUTE_DELAYED, true),
        (Class::Pool(ScheduledPool), "setRemoveOnCancelPolicy", "(Z)V") => Self::Policy(REMOVE_CANCELLED, true),
        (Class::Pool(ScheduledTask), "getDelay", GET_DELAY) => Self::Delay,
        (Class::Pool(ScheduledTask), "compareTo", COMPARE_DELAYED | "(Ljava/lang/Object;)I") =>
            Self::Compare(descriptor != COMPARE_DELAYED),
        (Class::Pool(ScheduledTask), "isPeriodic", "()Z") => Self::Periodic,
        (Class::Pool(ScheduledTask), "run", "()V") => Self::Run,
        (Class::Pool(ScheduledTask), "cancel", "(Z)Z") => Self::Cancel,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| queue::Method::find(class, name, descriptor).map(Self::Queue))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(queue::Method::signatures(class))
    }

    pub(super) fn flags(self) -> u16 {
        use crate::java::classfile::{ABSTRACT, BRIDGE, PRIVATE, SYNTHETIC};
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Factory(_) => PUBLIC | STATIC,
            Self::Decorate => PROTECTED,
            Self::CanRun | Self::OnShutdown => 0,
            Self::Enqueue => PRIVATE,
            Self::Compare(true) => PUBLIC | BRIDGE | SYNTHETIC,
            Self::Queue(method) => method.flags(),
            _ => PUBLIC,
        }
    }

    pub(super) fn lock(self) -> Option<u32> {
        match self {
            Self::Enqueue | Self::OnShutdown | Self::Policy(_, true) => Some(LOCK),
            _ => None,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => unreachable!("abstract scheduled operation"),
            Self::Init(factory, handler) => init(class, factory, handler, linker, code),
            Self::Factory(factory) => construct_pool(class, factory, false, linker, code),
            Self::Submit(work, timing, result) => {
                tasks::submit(class, work, timing, result, linker, code)
            }
            Self::CanRun => tasks::can_run(class, linker, code),
            Self::Enqueue => tasks::enqueue(class, linker, code),
            Self::OnShutdown => tasks::clean_queue(class, linker, code),
            Self::Decorate => {
                code.push(W::LocalGet(2));
                Ok(Vec::new())
            }
            Self::Policy(slot, enabled) => policy(class, slot, enabled, linker, code),
            Self::Delay => tasks::delay(class, linker, code),
            Self::Compare(bridge) => tasks::compare(class, bridge, linker, code),
            Self::Periodic => {
                field(class, PERIOD, 0, code);
                code.extend([W::I64Const(0), W::I64Ne]);
                Ok(Vec::new())
            }
            Self::Run => tasks::run(class, linker, code),
            Self::Cancel => tasks::cancel(class, linker, code),
            Self::Queue(method) => method.emit(class, linker, code),
        }
    }
}

fn init<R: Read + Seek>(
    caller: u32,
    factory: bool,
    handler: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let pool = linker.classes.load_builtin(builtin(Pool));
    let parent = match (factory, handler) {
        (false, false) => INIT,
        (true, false) => INIT_FACTORY,
        (false, true) => INIT_HANDLER,
        (true, true) => INIT_COMPLETE,
    };
    let init = linker
        .construct(
            caller,
            &MethodRef {
                class: builtin(Pool).name().into(),
                name: "<init>".into(),
                descriptor: parent.into(),
            },
            pool,
            caller,
        )?
        .expect("ThreadPoolExecutor constructor");
    let (queue, init_queue) = construct(caller, DELAYED_QUEUE, "()V", linker)?;
    let scratch = 2 + u32::from(factory) + u32::from(handler);
    let unit = linker.object_constant(UNIT, "MILLISECONDS");
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(i32::MAX),
        W::I64Const(if linker.classes.target_release() >= 11 {
            10
        } else {
            0
        }),
        W::Call(linker.initialize(unit.owner)),
        W::GlobalGet(unit.index),
        W::StructNewDefault(queue),
        W::LocalTee(scratch),
        W::Call(init_queue),
        W::LocalGet(scratch),
    ]);
    if factory {
        code.push(W::LocalGet(2));
    }
    if handler {
        code.push(W::LocalGet(2 + u32::from(factory)));
    }
    code.push(W::Call(init));
    store(caller, 0, EXECUTE_DELAYED, W::I32Const(1), code);
    Ok(vec![PAYLOAD])
}

pub(super) fn construct_pool<R: Read + Seek>(
    caller: u32,
    factory: bool,
    single: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (class, init) = construct(
        caller,
        SCHEDULED,
        if factory {
            INIT_CORE_FACTORY
        } else {
            INIT_CORE
        },
        linker,
    )?;
    let first = u32::from(!single);
    let scratch = first + u32::from(factory);
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(scratch),
        if single {
            W::I32Const(1)
        } else {
            W::LocalGet(0)
        },
    ]);
    if factory {
        code.push(W::LocalGet(first));
    }
    code.extend([W::Call(init), W::LocalGet(scratch)]);
    Ok(vec![PAYLOAD])
}

fn policy<R: Read + Seek>(
    class: u32,
    slot: u32,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if !set {
        field(class, slot, 0, code);
    } else {
        store(class, 0, slot, W::LocalGet(1), code);
        if slot != REMOVE_CANCELLED {
            let shutdown = virtual_call(builtin(Pool), "isShutdown", "()Z", linker)?;
            let clean = hook(class, "onShutdown", "()V", linker)?;
            code.extend([
                W::LocalGet(1),
                W::I32Eqz,
                W::LocalGet(0),
                W::Call(shutdown),
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(clean),
                W::End,
            ]);
        }
    }
    Ok(Vec::new())
}
