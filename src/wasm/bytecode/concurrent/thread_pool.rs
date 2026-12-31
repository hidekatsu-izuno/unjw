//! Guest ThreadPoolExecutor and fixed-size executor factories.

mod configuration;
mod counted;
pub(in crate::wasm::bytecode) mod delegated;
mod execute;
pub(super) mod fork_join;
pub(in crate::wasm::bytecode) mod fork_queue;
mod fork_task;
mod lifecycle;
mod per_task;
mod scheduled;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{MethodRef, PROTECTED, PUBLIC, STATIC},
    wasm::bytecode::{
        collections::Class as Collections,
        documents::{cast, field, nonnull, throw, virtual_call},
        exceptions::{Builtin, PAYLOAD},
        link::Linker,
        sam,
    },
};

use super::Class;

const STATE: u32 = 0;
const CORE: u32 = 1;
const MAXIMUM: u32 = 2;
const KEEP_ALIVE: u32 = 3;
const CORE_TIMEOUT: u32 = 4;
const QUEUE: u32 = 5;
const FACTORY: u32 = 6;
const HANDLER: u32 = 7;
const LOCK: u32 = 8;
const WORKERS: u32 = 9;
const ACTIVE: u32 = 10;
const LARGEST: u32 = 11;
const COMPLETED: u32 = 12;
const RUNNING: i32 = 0;
const DRAINING: i32 = 1;
const STOPPING: i32 = 2;
const TIDYING: i32 = 3;
const TERMINATED: i32 = 4;

const OWNER: u32 = 0;
const FIRST_TASK: u32 = 1;
const THREAD: u32 = 2;
const BUSY: u32 = 3;

const INIT: &str = "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;)V";
const INIT_FACTORY: &str = "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;)V";
const INIT_HANDLER: &str = "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/RejectedExecutionHandler;)V";
const INIT_COMPLETE: &str = "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V";
const REJECT: &str = "(Ljava/lang/Runnable;Ljava/util/concurrent/ThreadPoolExecutor;)V";
const EXECUTE: &str = "(Ljava/lang/Runnable;)V";
const BEFORE: &str = "(Ljava/lang/Thread;Ljava/lang/Runnable;)V";
const AFTER: &str = "(Ljava/lang/Runnable;Ljava/lang/Throwable;)V";
const WAIT: &str = "(JLjava/util/concurrent/TimeUnit;)Z";
const ADD_WORKER: &str = "(Ljava/lang/Runnable;Z)Z";
const WORKER_EXIT: &str = "(Ljava/util/concurrent/ThreadPoolExecutor$Worker;Z)V";
const NEW_FIXED: &str = "(I)Ljava/util/concurrent/ExecutorService;";
const NEW_FIXED_FACTORY: &str =
    "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;";
const NEW_CACHED: &str = "()Ljava/util/concurrent/ExecutorService;";
const NEW_CACHED_FACTORY: &str =
    "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;";
const THREAD_FACTORY: &str = "()Ljava/util/concurrent/ThreadFactory;";
const QUEUE_TYPE: &str = "()Ljava/util/concurrent/BlockingQueue;";
const REJECTION_HANDLER: &str = "()Ljava/util/concurrent/RejectedExecutionHandler;";
const ARRAY_LIST: Builtin = Builtin::Collections(Collections::ArrayList);
const COLLECTION: Builtin = Builtin::Collections(Collections::Collection);
const UNIT: Builtin = Builtin::Concurrent(Class::TimeUnit);
const LINKED_QUEUE: Builtin = Builtin::Concurrent(Class::LinkedBlockingQueue);
const BLOCKING_QUEUE: Builtin = Builtin::Concurrent(Class::BlockingQueue);

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Kind {
    ForkPool,
    ForkFactory,
    ManagedBlocker,
    DefaultForkFactory,
    ForkThread,
    ForkAdapter,
    ForkTask,
    SubmittedTask,
    RecursiveTask,
    RecursiveAction,
    CountedCompleter,
    TaskComputation,
    ForkSubmission,
    ForkTimeout,
    AdaptedCallable,
    Pool,
    Worker,
    PerTaskPool,
    PerTaskRunner,
    Handler,
    Abort,
    CallerRuns,
    Discard,
    DiscardOldest,
    Delegated,
    DelegatedScheduled,
    FinalizableSingle,
    AutoShutdownSingle,
    AutoShutdownAction,
    ScheduledService,
    ScheduledFuture,
    RunnableScheduled,
    ScheduledPool,
    ScheduledTask,
    DelayedWorkQueue,
}

use Kind::*;

pub(in crate::wasm::bytecode) const FORK_POOL: Builtin = builtin(ForkPool);
pub(in crate::wasm::bytecode) const FORK_FACTORY: Builtin = builtin(ForkFactory);
pub(in crate::wasm::bytecode) const DEFAULT_FORK_FACTORY: Builtin = builtin(DefaultForkFactory);

pub(in crate::wasm::bytecode) const fn builtin(kind: Kind) -> Builtin {
    Builtin::Concurrent(Class::Pool(kind))
}

pub(in crate::wasm::bytecode) fn class_signature(owner: &str) -> Option<&'static str> {
    scheduled::class_signature(owner)
}

pub(in crate::wasm::bytecode) fn signature(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static str> {
    if (owner, name, descriptor)
        == (
            "java/util/concurrent/ThreadPoolExecutor",
            "getQueue",
            QUEUE_TYPE,
        )
    {
        return Some("()Ljava/util/concurrent/BlockingQueue<Ljava/lang/Runnable;>;");
    }
    scheduled::signature(owner, name, descriptor)
}

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            PerTaskPool => "unjw/internal/ThreadPerTaskExecutor",
            PerTaskRunner => "unjw/internal/ThreadPerTaskRunner",
            ForkPool => "java/util/concurrent/ForkJoinPool",
            ForkFactory => "java/util/concurrent/ForkJoinPool$ForkJoinWorkerThreadFactory",
            ManagedBlocker => "java/util/concurrent/ForkJoinPool$ManagedBlocker",
            DefaultForkFactory => {
                "java/util/concurrent/ForkJoinPool$DefaultForkJoinWorkerThreadFactory"
            }
            ForkThread => "java/util/concurrent/ForkJoinWorkerThread",
            ForkAdapter => "unjw/internal/ForkJoinThreadFactory",
            ForkTask => "java/util/concurrent/ForkJoinTask",
            SubmittedTask => "unjw/internal/SubmittedForkJoinTask",
            RecursiveTask => "java/util/concurrent/RecursiveTask",
            RecursiveAction => "java/util/concurrent/RecursiveAction",
            CountedCompleter => "java/util/concurrent/CountedCompleter",
            TaskComputation => "unjw/internal/ForkTaskComputation",
            ForkSubmission => "unjw/internal/ForkSubmission",
            ForkTimeout => "unjw/internal/ForkTimeout",
            AdaptedCallable => "unjw/internal/ForkAdaptedCallable",
            Pool => "java/util/concurrent/ThreadPoolExecutor",
            Worker => "java/util/concurrent/ThreadPoolExecutor$Worker",
            Handler => "java/util/concurrent/RejectedExecutionHandler",
            Abort => "java/util/concurrent/ThreadPoolExecutor$AbortPolicy",
            CallerRuns => "java/util/concurrent/ThreadPoolExecutor$CallerRunsPolicy",
            Discard => "java/util/concurrent/ThreadPoolExecutor$DiscardPolicy",
            DiscardOldest => "java/util/concurrent/ThreadPoolExecutor$DiscardOldestPolicy",
            Delegated => "java/util/concurrent/Executors$DelegatedExecutorService",
            DelegatedScheduled => {
                "java/util/concurrent/Executors$DelegatedScheduledExecutorService"
            }
            FinalizableSingle => {
                "java/util/concurrent/Executors$FinalizableDelegatedExecutorService"
            }
            AutoShutdownSingle => {
                "java/util/concurrent/Executors$AutoShutdownDelegatedExecutorService"
            }
            AutoShutdownAction => "unjw/internal/ExecutorShutdownAction",
            ScheduledService => "java/util/concurrent/ScheduledExecutorService",
            ScheduledFuture => "java/util/concurrent/ScheduledFuture",
            RunnableScheduled => "java/util/concurrent/RunnableScheduledFuture",
            ScheduledPool => "java/util/concurrent/ScheduledThreadPoolExecutor",
            ScheduledTask => "java/util/concurrent/ScheduledThreadPoolExecutor$ScheduledFutureTask",
            DelayedWorkQueue => "java/util/concurrent/ScheduledThreadPoolExecutor$DelayedWorkQueue",
        }
    }

    pub(super) fn parent(self) -> Builtin {
        match self {
            ForkThread => Builtin::Thread,
            SubmittedTask | RecursiveTask | RecursiveAction | CountedCompleter => builtin(ForkTask),
            Pool | ForkPool | PerTaskPool => Builtin::Concurrent(Class::AbstractExecutorService),
            DelegatedScheduled | FinalizableSingle | AutoShutdownSingle => builtin(Delegated),
            ScheduledPool => builtin(Pool),
            ScheduledTask => super::future_task::TASK,
            DelayedWorkQueue => Builtin::Collections(Collections::AbstractQueue),
            _ => Builtin::Object,
        }
    }

    pub(super) fn access(self) -> u16 {
        use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE};
        match self {
            ForkTask | RecursiveTask | RecursiveAction | CountedCompleter => PUBLIC | ABSTRACT,
            DefaultForkFactory | ForkAdapter | SubmittedTask | TaskComputation
            | AdaptedCallable => FINAL,
            ForkFactory | ManagedBlocker | Handler | ScheduledService | ScheduledFuture
            | RunnableScheduled => PUBLIC | ABSTRACT | INTERFACE,
            Worker | PerTaskPool | PerTaskRunner | ScheduledTask | AutoShutdownAction
            | ForkSubmission | ForkTimeout => FINAL,
            Delegated | DelegatedScheduled | FinalizableSingle | AutoShutdownSingle
            | DelayedWorkQueue => 0,
            _ => PUBLIC,
        }
    }

    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            DefaultForkFactory => &[Builtin::Concurrent(Class::Pool(ForkFactory))],
            ForkAdapter => &[Builtin::Sam(sam::THREAD_FACTORY)],
            ForkTask => &[Builtin::Concurrent(Class::Future), Builtin::Serializable],
            SubmittedTask => &[super::executor::RUNNABLE_FUTURE],
            TaskComputation => &[Builtin::Sam(sam::CALLABLE), Builtin::Sam(sam::RUNNABLE)],
            AdaptedCallable => &[Builtin::Sam(sam::CALLABLE)],
            Worker | PerTaskRunner | AutoShutdownAction | ForkSubmission | ForkTimeout => {
                &[Builtin::Sam(sam::RUNNABLE)]
            }
            Delegated | ScheduledService => &[super::executor::EXECUTOR_SERVICE],
            ScheduledFuture => &[
                Builtin::Concurrent(Class::Delayed),
                Builtin::Concurrent(Class::Future),
            ],
            RunnableScheduled => &[
                super::executor::RUNNABLE_FUTURE,
                Builtin::Concurrent(Class::Pool(ScheduledFuture)),
            ],
            DelegatedScheduled | ScheduledPool => {
                &[Builtin::Concurrent(Class::Pool(ScheduledService))]
            }
            ScheduledTask => &[Builtin::Concurrent(Class::Pool(RunnableScheduled))],
            DelayedWorkQueue => &[BLOCKING_QUEUE],
            Abort | CallerRuns | Discard | DiscardOldest => {
                &[Builtin::Concurrent(Class::Pool(Handler))]
            }
            _ => &[],
        }
    }

    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            ForkPool => fork_join::FIELDS,
            ForkSubmission => &[PAYLOAD; 5],
            PerTaskPool => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            PerTaskRunner | ForkTimeout => &[PAYLOAD; 2],
            ForkThread => &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            ForkAdapter | TaskComputation | AdaptedCallable => &[PAYLOAD],
            RecursiveTask => &[PAYLOAD],
            CountedCompleter => &[PAYLOAD, ValType::I32],
            SubmittedTask => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD],
            ForkTask => &[PAYLOAD, ValType::I32, ValType::I32, PAYLOAD],
            Pool => &[
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I64,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I64,
            ],
            Worker => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Delegated | DelegatedScheduled | AutoShutdownSingle | AutoShutdownAction => &[PAYLOAD],
            ScheduledPool => scheduled::POOL_FIELDS,
            ScheduledTask => scheduled::TASK_FIELDS,
            DelayedWorkQueue => scheduled::QUEUE_FIELDS,
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool, bool),
    Factory { cached: bool, supplied: bool },
    PerTask(bool),
    StartTask,
    RunTask,
    TrackTask(bool),
    StopTasks(bool),
    AwaitTasks,
    Reject(Kind),
    PolicyInit,
    Execute,
    Work,
    Shutdown(bool),
    Await,
    ShutdownState(bool),
    Terminating,
    Get(u32),
    Set(u32),
    PoolSize,
    RunHook,
    CoreTimeout,
    KeepAlive(bool),
    AddWorker,
    TryTerminate,
    WorkerExit,
    OnShutdown,
    EnsurePrestart,
    Prestart(bool),
    Resize(bool),
    Remove,
    Purge,
    TaskCount,
    Text,
    Delegate(delegated::Operation),
    Scheduled(scheduled::Method),
    Fork(fork_join::Method),
    Task(fork_task::Method),
    Counted(counted::Method),
    Queue(fork_queue::Method),
}

impl Method {
    pub(super) fn since(self) -> u16 {
        match self {
            Self::PerTask(_)
            | Self::StartTask
            | Self::RunTask
            | Self::TrackTask(_)
            | Self::StopTasks(_)
            | Self::AwaitTasks => 21,
            Self::Fork(method) => method.since(),
            Self::Queue(fork_queue::Method::WorkerSubmission) => 9,
            Self::Task(method) => method.since(),
            Self::Delegate(method) => method.since(),
            _ => 8,
        }
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| fork_queue::Method::operation(class, name, descriptor).map(Self::Queue))
            .or_else(|| counted::Method::operation(class, name, descriptor).map(Self::Counted))
            .or_else(|| fork_task::Method::operation(class, name, descriptor).map(Self::Task))
            .or_else(|| fork_join::Method::operation(class, name, descriptor).map(Self::Fork))
            .or_else(|| delegated::Operation::find(class, name, descriptor).map(Self::Delegate))
            .or_else(|| scheduled::Method::find(class, name, descriptor).map(Self::Scheduled))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(fork_join::Method::operation_signatures(class))
            .chain(fork_task::Method::operation_signatures(class))
            .chain(counted::Method::operation_signatures(class))
            .chain(fork_queue::Method::operation_signatures(class))
            .chain(delegated::Operation::signatures(class))
            .chain(scheduled::Method::signatures(class))
    }

    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Executors, "newFixedThreadPool", NEW_FIXED | NEW_FIXED_FACTORY) => Self::Factory { cached: false, supplied: descriptor == NEW_FIXED_FACTORY },
        (Class::Executors, "newThreadPerTaskExecutor", NEW_CACHED_FACTORY) => Self::PerTask(false),
        (Class::Executors, "newVirtualThreadPerTaskExecutor", NEW_CACHED) => Self::PerTask(true),
        (Class::Pool(Pool), "finalize", "()V") => Self::RunHook,
        (Class::Executors, "newCachedThreadPool", NEW_CACHED | NEW_CACHED_FACTORY) => Self::Factory { cached: true, supplied: descriptor == NEW_CACHED_FACTORY },
        (Class::Pool(Pool), "<init>", INIT | INIT_FACTORY | INIT_HANDLER | INIT_COMPLETE) =>
            Self::Init(matches!(descriptor, INIT_FACTORY | INIT_COMPLETE), matches!(descriptor, INIT_HANDLER | INIT_COMPLETE)),
        (Class::Pool(PerTaskPool), "execute", EXECUTE) => Self::StartTask,
        (Class::Pool(PerTaskRunner), "run", "()V") => Self::RunTask,
        (Class::Pool(PerTaskPool), "register" | "finish", "(Ljava/lang/Thread;)V") => Self::TrackTask(name == "register"),
        (Class::Pool(PerTaskPool), "shutdown", "()V") => Self::StopTasks(false),
        (Class::Pool(PerTaskPool), "shutdownNow", "()Ljava/util/List;") => Self::StopTasks(true),
        (Class::Pool(PerTaskPool), "awaitTermination", WAIT) => Self::AwaitTasks,
        (Class::Pool(Pool), "execute", EXECUTE) => Self::Execute,
        (Class::Pool(Pool), "addWorker", ADD_WORKER) => Self::AddWorker,
        (Class::Pool(Pool), "tryTerminate", "()V") => Self::TryTerminate,
        (Class::Pool(Pool), "onShutdown", "()V") => Self::OnShutdown,
        (Class::Pool(Pool), "ensurePrestart", "()V") => Self::EnsurePrestart,
        (Class::Pool(Pool), "processWorkerExit", WORKER_EXIT) => Self::WorkerExit,
        (Class::Pool(Worker), "run", "()V") => Self::Work,
        (Class::Pool(Pool | ScheduledPool), "shutdown", "()V") => Self::Shutdown(false),
        (Class::Pool(Pool | ScheduledPool), "shutdownNow", "()Ljava/util/List;") => Self::Shutdown(true),
        (Class::Pool(Pool | PerTaskPool), "isShutdown", "()Z") => Self::ShutdownState(false),
        (Class::Pool(Pool | PerTaskPool), "isTerminated", "()Z") => Self::ShutdownState(true),
        (Class::Pool(Pool), "isTerminating", "()Z") => Self::Terminating,
        (Class::Pool(Pool), "awaitTermination", WAIT) => Self::Await,
        (Class::Pool(Pool), "getPoolSize", "()I") => Self::PoolSize,
        (Class::Pool(Pool), "getActiveCount", "()I") => Self::Get(ACTIVE),
        (Class::Pool(Pool), "getLargestPoolSize", "()I") => Self::Get(LARGEST),
        (Class::Pool(Pool), "getCorePoolSize", "()I") => Self::Get(CORE),
        (Class::Pool(Pool), "getMaximumPoolSize", "()I") => Self::Get(MAXIMUM),
        (Class::Pool(Pool), "getCompletedTaskCount", "()J") => Self::Get(COMPLETED),
        (Class::Pool(Pool), "getTaskCount", "()J") => Self::TaskCount,
        (Class::Pool(Pool), "setCorePoolSize", "(I)V") => Self::Resize(true),
        (Class::Pool(Pool), "setMaximumPoolSize", "(I)V") => Self::Resize(false),
        (Class::Pool(Pool), "prestartCoreThread", "()Z") => Self::Prestart(false),
        (Class::Pool(Pool), "prestartAllCoreThreads", "()I") => Self::Prestart(true),
        (Class::Pool(Pool), "remove", "(Ljava/lang/Runnable;)Z") => Self::Remove,
        (Class::Pool(Pool), "purge", "()V") => Self::Purge,
        (Class::Pool(Pool), "toString", "()Ljava/lang/String;") => Self::Text,
        (Class::Pool(Pool), "allowsCoreThreadTimeOut", "()Z") => Self::Get(CORE_TIMEOUT),
        (Class::Pool(Pool), "allowCoreThreadTimeOut", "(Z)V") => Self::CoreTimeout,
        (Class::Pool(Pool), "getKeepAliveTime", "(Ljava/util/concurrent/TimeUnit;)J") => Self::KeepAlive(false),
        (Class::Pool(Pool), "setKeepAliveTime", "(JLjava/util/concurrent/TimeUnit;)V") => Self::KeepAlive(true),
        (Class::Pool(Pool | ScheduledPool), "getQueue", QUEUE_TYPE) => Self::Get(QUEUE),
        (Class::Pool(Pool), "getThreadFactory", THREAD_FACTORY) => Self::Get(FACTORY),
        (Class::Pool(Pool), "getRejectedExecutionHandler", REJECTION_HANDLER) => Self::Get(HANDLER),
        (Class::Pool(Pool), "setThreadFactory", "(Ljava/util/concurrent/ThreadFactory;)V") => Self::Set(FACTORY),
        (Class::Pool(Pool), "setRejectedExecutionHandler", "(Ljava/util/concurrent/RejectedExecutionHandler;)V") => Self::Set(HANDLER),
        (Class::Pool(Pool), "beforeExecute", BEFORE) => Self::RunHook,
        (Class::Pool(Pool), "afterExecute", AFTER) => Self::RunHook,
        (Class::Pool(Pool), "terminated", "()V") => Self::RunHook,
        (Class::Pool(Abort | CallerRuns | Discard | DiscardOldest), "<init>", "()V") => Self::PolicyInit,
        (Class::Pool(_kind @ (Handler | Abort | CallerRuns | Discard | DiscardOldest)), "rejectedExecution", REJECT) => Self::Reject(_kind),
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::PerTask(_) | Self::Factory { .. } => PUBLIC | STATIC,
            Self::Reject(Handler) => PUBLIC | crate::java::classfile::ABSTRACT,
            Self::RunHook => PROTECTED,
            Self::Fork(method) => method.flags(),
            Self::Task(method) => method.flags(),
            Self::Counted(method) => method.flags(),
            Self::Queue(method) => method.flags(),
            Self::Delegate(method) => method.flags(),
            Self::Scheduled(method) => method.flags(),
            Self::AddWorker | Self::WorkerExit => crate::java::classfile::PRIVATE,
            Self::TryTerminate => crate::java::classfile::FINAL,
            Self::OnShutdown | Self::EnsurePrestart => 0,
            _ => PUBLIC,
        }
    }

    pub(super) fn lock(self) -> Option<u32> {
        match self {
            Self::Execute
            | Self::AddWorker
            | Self::TryTerminate
            | Self::EnsurePrestart
            | Self::WorkerExit
            | Self::Shutdown(_)
            | Self::Await
            | Self::CoreTimeout
            | Self::KeepAlive(true)
            | Self::Prestart(_)
            | Self::Resize(_)
            | Self::Remove
            | Self::Purge
            | Self::TaskCount
            | Self::Set(_) => Some(LOCK),
            Self::TrackTask(_) | Self::StopTasks(_) | Self::AwaitTasks => Some(per_task::MONITOR),
            Self::Scheduled(method) => method.lock(),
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
            Self::Fork(method) => method.emit(class, linker, code),
            Self::Task(method) => method.emit(class, linker, code),
            Self::Counted(method) => method.emit(class, linker, code),
            Self::Queue(method) => method.emit(class, linker, code),
            Self::Init(factory, handler) => init(class, factory, handler, linker, code),
            Self::Factory { cached, supplied } => factory(cached, supplied, linker, code),
            Self::PerTask(virtual_threads) => {
                let mut locals = Vec::new();
                if virtual_threads {
                    let builder = linker.call(
                        class,
                        &MethodRef {
                            class: "java/lang/Thread".into(),
                            name: "ofVirtual".into(),
                            descriptor: "()Ljava/lang/Thread$Builder$OfVirtual;".into(),
                        },
                        false,
                    )?;
                    let make = virtual_call(
                        Builtin::ThreadBuilder(
                            crate::wasm::bytecode::threads::builder::Class::Builder,
                        ),
                        "factory",
                        THREAD_FACTORY,
                        linker,
                    )?;
                    code.extend([W::Call(builder), W::Call(make), W::LocalSet(0)]);
                    locals.push(PAYLOAD);
                }
                nonnull(0, linker, code);
                per_task::create(class, linker, code)?;
                locals.push(PAYLOAD);
                code.push(W::StructNew(linker.builtin_instance(builtin(Delegated))));
                Ok(locals)
            }
            Self::PolicyInit | Self::RunHook | Self::OnShutdown => Ok(Vec::new()),
            Self::Reject(kind) => execute::reject(kind, linker, code),
            Self::Execute => execute::submit(class, linker, code),
            Self::AddWorker => execute::add_worker(class, linker, code),
            Self::Work => lifecycle::work(class, linker, code),
            Self::TryTerminate => lifecycle::try_terminate(class, linker, code),
            Self::EnsurePrestart => execute::ensure_prestart(class, linker, code),
            Self::WorkerExit => lifecycle::worker_exit(class, linker, code),
            Self::Shutdown(stop) => lifecycle::shutdown(class, stop, linker, code),
            Self::StartTask => per_task::execute(class, linker, code),
            Self::RunTask => per_task::run(class, linker, code),
            Self::TrackTask(register) => per_task::track(class, register, linker, code),
            Self::StopTasks(now) => per_task::shutdown(class, now, linker, code),
            Self::AwaitTasks => {
                lifecycle::await_termination(class, per_task::MONITOR, linker, code)
            }
            Self::Await => lifecycle::await_termination(class, LOCK, linker, code),
            Self::CoreTimeout => lifecycle::core_timeout(class, linker, code),
            Self::KeepAlive(write) => lifecycle::keep_alive(class, write, linker, code),
            Self::Prestart(all) => configuration::prestart(class, all, linker, code),
            Self::Resize(core) => configuration::resize(class, core, linker, code),
            Self::Remove => configuration::remove(class, linker, code),
            Self::Purge => configuration::purge(class, linker, code),
            Self::TaskCount => configuration::task_count(class, linker, code),
            Self::Text => configuration::text(class, linker, code),
            Self::Delegate(method) => method.emit(class, linker, code),
            Self::Scheduled(method) => method.emit(class, linker, code),
            Self::Get(slot) => {
                field(class, slot, 0, code);
                Ok(Vec::new())
            }
            Self::Set(slot) => {
                require_argument(1, if slot == FACTORY { "threadFactory" } else { "handler" }, linker, code);
                store(class, 0, slot, W::LocalGet(1), code);
                Ok(Vec::new())
            }
            Self::PoolSize => {
                worker_count(class, 0, linker, code)?;
                Ok(Vec::new())
            }
            Self::ShutdownState(terminated) => {
                field(class, STATE, 0, code);
                code.extend([
                    W::I32Const(if terminated { TERMINATED } else { RUNNING }),
                    if terminated { W::I32Eq } else { W::I32Ne },
                ]);
                Ok(Vec::new())
            }
            Self::Terminating => {
                field(class, STATE, 0, code);
                code.extend([
                    W::I32Const(1),
                    W::I32Sub,
                    W::I32Const(TIDYING - 1),
                    W::I32LeU,
                ]);
                Ok(Vec::new())
            }
        }
    }
}

const NEGATIVE_CORE: &str = "corePoolSize must be non-negative";
const INVALID_MAX: &str = "maximumPoolSize must be positive";
const SMALL_MAX: &str = "maximumPoolSize must be greater than or equal to corePoolSize";

fn reject_invalid<R: Read + Seek>(
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::If(BlockType::Empty));
    argument_exception(Builtin::IllegalArgumentException, message, linker, code);
    code.push(W::End);
}

pub(super) fn require_argument<R: Read + Seek>(
    local: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    argument_exception(Builtin::NullPointerException, name, linker, code);
    code.push(W::End);
}

fn argument_exception<R: Read + Seek>(
    kind: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if linker.classes.target_release() >= 25 {
        let text = crate::wasm::bytecode::concat::word(message, linker);
        crate::wasm::bytecode::exceptions::throw_new_with_message(linker.exception(kind), W::Call(text), code);
    } else {
        throw(kind, linker, code);
    }
}

fn init<R: Read + Seek>(
    class: u32,
    has_factory: bool,
    has_handler: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    for (left, right, compare, message) in [
        (1, W::I32Const(0), W::I32LtS, NEGATIVE_CORE),
        (2, W::I32Const(0), W::I32LeS, INVALID_MAX),
        (2, W::LocalGet(1), W::I32LtS, SMALL_MAX),
        (3, W::I64Const(0), W::I64LtS, "keepAliveTime must be non-negative"),
    ] {
        code.extend([W::LocalGet(left), right, compare]);
        reject_invalid(message, linker, code);
    }
    require_argument(4, "unit", linker, code);
    require_argument(5, "workQueue", linker, code);
    if has_factory {
        require_argument(6, "threadFactory", linker, code);
    }
    if has_handler {
        require_argument(6 + u32::from(has_factory), "handler", linker, code);
    }
    let lock = linker.builtin_instance(Builtin::Object);
    let (workers, workers_init) = construct(class, ARRAY_LIST, "()V", linker)?;
    let temporary = 6 + u32::from(has_factory) + u32::from(has_handler);
    for (member, value) in [
        (CORE, W::LocalGet(1)),
        (MAXIMUM, W::LocalGet(2)),
        (QUEUE, W::LocalGet(5)),
        (LOCK, W::StructNewDefault(lock)),
    ] {
        store(class, 0, member, value, code);
    }
    code.extend([W::LocalGet(0), cast(class), W::LocalGet(4), W::LocalGet(3)]);
    code.extend([
        W::Call(virtual_call(UNIT, "toNanos", "(J)J", linker)?),
        W::StructSet {
            struct_type_index: class,
            field_index: KEEP_ALIVE,
        },
        W::LocalGet(0),
        cast(class),
        W::StructNewDefault(workers),
        W::LocalTee(temporary),
        W::Call(workers_init),
        W::LocalGet(temporary),
        W::StructSet {
            struct_type_index: class,
            field_index: WORKERS,
        },
    ]);
    let factory = if has_factory {
        W::LocalGet(6)
    } else {
        W::Call(default_factory(linker)?)
    };
    store(class, 0, FACTORY, factory, code);
    if has_handler {
        store(
            class,
            0,
            HANDLER,
            W::LocalGet(6 + u32::from(has_factory)),
            code,
        );
    } else {
        let policy = linker.builtin_instance(builtin(Abort));
        store(class, 0, HANDLER, W::StructNewDefault(policy), code);
    }
    Ok(vec![PAYLOAD])
}

fn factory<R: Read + Seek>(
    cached: bool,
    has_factory: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = u32::from(!cached) + u32::from(has_factory);
    let caller = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::Executors));
    let queue = if cached {
        Builtin::Concurrent(Class::SynchronousQueue)
    } else {
        LINKED_QUEUE
    };
    let (queue, init_queue) = construct(caller, queue, "()V", linker)?;
    let (pool, init_pool) = construct(
        caller,
        builtin(Pool),
        if has_factory { INIT_FACTORY } else { INIT },
        linker,
    )?;
    let unit = linker.object_constant(UNIT, if cached { "SECONDS" } else { "MILLISECONDS" });
    code.extend([
        W::StructNewDefault(pool),
        W::LocalTee(scratch),
        if cached {
            W::I32Const(0)
        } else {
            W::LocalGet(0)
        },
        if cached {
            W::I32Const(i32::MAX)
        } else {
            W::LocalGet(0)
        },
        W::I64Const(if cached { 60 } else { 0 }),
        W::Call(linker.initialize(unit.owner)),
        W::GlobalGet(unit.index),
        W::StructNewDefault(queue),
        W::LocalTee(scratch + 1),
        W::Call(init_queue),
        W::LocalGet(scratch + 1),
    ]);
    if has_factory {
        code.push(W::LocalGet(u32::from(!cached)));
    }
    code.extend([W::Call(init_pool), W::LocalGet(scratch)]);
    Ok(vec![PAYLOAD; 2])
}

fn default_factory<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: "java/util/concurrent/Executors".into(),
            name: "defaultThreadFactory".into(),
            descriptor: THREAD_FACTORY.into(),
        },
        false,
    )
}

fn construct<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let class = linker.builtin_instance(owner);
    let init = linker
        .construct(
            caller,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            class,
            class,
        )?
        .expect("executor constructor");
    Ok((class, init))
}

fn worker_count<R: Read + Seek>(
    pool: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(pool, WORKERS, local, code);
    code.push(W::Call(virtual_call(COLLECTION, "size", "()I", linker)?));
    Ok(())
}

fn store(class: u32, local: u32, member: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: member,
        },
    ]);
}

fn private_call<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .special_call(
            class,
            &MethodRef {
                class: builtin(Pool).name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}

fn hook<R: Read + Seek>(
    pool: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .virtual_call(
            pool,
            &MethodRef {
                class: builtin(Pool).name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}
