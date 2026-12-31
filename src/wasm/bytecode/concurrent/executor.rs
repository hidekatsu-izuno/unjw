//! ExecutorService methods shared by supplied and built-in executors.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, MethodRef, PROTECTED, PUBLIC},
    wasm::bytecode::{
        documents::virtual_call,
        exceptions::{self, Builtin, PAYLOAD, TAG},
        link::Linker,
    },
};

use super::{Class, future_task};

pub(super) const EXECUTOR_SERVICE: Builtin = Builtin::Concurrent(Class::ExecutorService);
pub(super) const RUNNABLE_FUTURE: Builtin = Builtin::Concurrent(Class::RunnableFuture);
pub(super) const TASK_FROM_CALLABLE: &str =
    "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/RunnableFuture;";
const TASK_FROM_RUNNABLE: &str =
    "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/RunnableFuture;";
const AWAIT: &str = "(JLjava/util/concurrent/TimeUnit;)Z";
const SHUTDOWN_NOW: &str = "()Ljava/util/List;";
const CALLABLE: &str = "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;";
const RUNNABLE: &str = "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;";
const RUNNABLE_WITH_RESULT: &str =
    "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;";
const INVOKE_ALL: &str = "(Ljava/util/Collection;)Ljava/util/List;";
const INVOKE_ALL_TIMED: &str =
    "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/util/List;";
const INVOKE_ANY: &str = "(Ljava/util/Collection;)Ljava/lang/Object;";
const INVOKE_ANY_TIMED: &str =
    "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;";

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Constructor,
    Close,
    Task(bool),
    Submit(Submit),
    InvokeAll(bool),
    InvokeAny(bool),
    QueueDone,
}

#[derive(Clone, Copy)]
pub(super) enum Submit {
    Callable,
    Runnable,
    WithResult,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::ExecutorService, "shutdown", "()V") => Self::Abstract,
        (Class::ExecutorService, "shutdownNow", SHUTDOWN_NOW) => Self::Abstract,
        (Class::ExecutorService, "isShutdown" | "isTerminated", "()Z") => Self::Abstract,
        (Class::ExecutorService, "awaitTermination", AWAIT) => Self::Abstract,
        (Class::ExecutorService, "submit", CALLABLE | RUNNABLE | RUNNABLE_WITH_RESULT) => Self::Abstract,
        (Class::ExecutorService, "invokeAll", INVOKE_ALL | INVOKE_ALL_TIMED) => Self::Abstract,
        (Class::ExecutorService, "invokeAny", INVOKE_ANY | INVOKE_ANY_TIMED) => Self::Abstract,
        (Class::ExecutorService, "close", "()V") => Self::Close,
        (Class::RunnableFuture, "run", "()V") => Self::Abstract,
        (Class::AbstractExecutorService, "<init>", "()V") => Self::Constructor,
        (Class::AbstractExecutorService, "newTaskFor", TASK_FROM_CALLABLE | TASK_FROM_RUNNABLE) => Self::Task(descriptor == TASK_FROM_RUNNABLE),
        (Class::AbstractExecutorService, "submit", CALLABLE) => Self::Submit(Submit::Callable),
        (Class::AbstractExecutorService, "submit", RUNNABLE) => Self::Submit(Submit::Runnable),
        (Class::AbstractExecutorService, "submit", RUNNABLE_WITH_RESULT) => Self::Submit(Submit::WithResult),
        (Class::AbstractExecutorService, "invokeAll", INVOKE_ALL | INVOKE_ALL_TIMED) => Self::InvokeAll(descriptor == INVOKE_ALL_TIMED),
        (Class::AbstractExecutorService, "invokeAny", INVOKE_ANY | INVOKE_ANY_TIMED) => Self::InvokeAny(descriptor == INVOKE_ANY_TIMED),
        (Class::QueueingFuture, "done", "()V") => Self::QueueDone,
    }

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::Task(_) | Self::QueueDone => return PROTECTED,
                Self::Constructor
                | Self::Close
                | Self::Submit(_)
                | Self::InvokeAll(_)
                | Self::InvokeAny(_) => 0,
            }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Close => 19,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => unreachable!("abstract executor operation"),
            Self::Constructor => Ok(Vec::new()),
            Self::Close => close(linker, code),
            Self::Task(runnable) => new_task(class, runnable, linker, code),
            Self::Submit(kind) => submit(class, kind, linker, code),
            Self::InvokeAll(timed) => {
                use super::executor_bulk::{AllWait, invoke_all};
                let mode = if timed {
                    AllWait::Timed
                } else {
                    AllWait::Interruptible
                };
                invoke_all(class, mode, linker, code)
            }
            Self::InvokeAny(timed) => super::executor_bulk::invoke_any(class, timed, linker, code),
            Self::QueueDone => super::executor_bulk::queue_done(class, linker, code),
        }
    }
}

fn new_task<R: Read + Seek>(
    caller: u32,
    runnable: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = if runnable { 3 } else { 2 };
    let task = linker.builtin_instance(future_task::TASK);
    let constructor = linker
        .construct(
            caller,
            &MethodRef {
                class: future_task::TASK.name().into(),
                name: "<init>".into(),
                descriptor: if runnable {
                    future_task::RUNNABLE_CTOR
                } else {
                    future_task::CALLABLE_CTOR
                }
                .into(),
            },
            task,
            task,
        )?
        .expect("FutureTask constructor");
    code.extend([
        W::StructNewDefault(task),
        W::LocalTee(scratch),
        W::LocalGet(1),
    ]);
    if runnable {
        code.push(W::LocalGet(2));
    }
    code.extend([W::Call(constructor), W::LocalGet(scratch)]);
    Ok(vec![PAYLOAD])
}

fn submit<R: Read + Seek>(
    class: u32,
    kind: Submit,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = if matches!(kind, Submit::WithResult) {
        3
    } else {
        2
    };
    super::thread_pool::require_argument(1, "task", linker, code);
    let descriptor = if matches!(kind, Submit::Callable) {
        TASK_FROM_CALLABLE
    } else {
        TASK_FROM_RUNNABLE
    };
    let task = linker
        .virtual_call(
            class,
            &MethodRef {
                class: "java/util/concurrent/AbstractExecutorService".into(),
                name: "newTaskFor".into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0;
    let execute = virtual_call(
        Builtin::Sam(crate::wasm::bytecode::sam::EXECUTOR),
        "execute",
        "(Ljava/lang/Runnable;)V",
        linker,
    )?;
    code.extend([W::LocalGet(0), W::LocalGet(0), W::LocalGet(1)]);
    match kind {
        Submit::Callable => {}
        Submit::Runnable => code.push(W::RefNull(crate::wasm::bytecode::link::NULL_REF)),
        Submit::WithResult => code.push(W::LocalGet(2)),
    }
    code.extend([
        W::Call(task),
        W::LocalTee(scratch),
        W::Call(execute),
        W::LocalGet(scratch),
    ]);
    Ok(vec![PAYLOAD])
}

fn close<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INTERRUPTED: u32 = 1;
    const TERMINATED: u32 = 2;
    const FAILURE: u32 = 3;
    let terminated = virtual_call(EXECUTOR_SERVICE, "isTerminated", "()Z", linker)?;
    let shutdown = virtual_call(EXECUTOR_SERVICE, "shutdown", "()V", linker)?;
    let force = virtual_call(EXECUTOR_SERVICE, "shutdownNow", SHUTDOWN_NOW, linker)?;
    let await_termination = virtual_call(EXECUTOR_SERVICE, "awaitTermination", AWAIT, linker)?;
    let days = linker.object_constant(Builtin::Concurrent(Class::TimeUnit), "DAYS");
    code.extend([
        W::LocalGet(0),
        W::Call(terminated),
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(shutdown),
        W::Call(linker.initialize(days.owner)),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::I64Const(1),
        W::GlobalGet(days.index),
        W::Call(await_termination),
        W::LocalSet(TERMINATED),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    let interrupted = linker.exception(Builtin::InterruptedException);
    code.extend([
        W::LocalTee(FAILURE),
        W::RefTestNonNull(HeapType::Concrete(interrupted)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FAILURE),
        W::Throw(TAG),
        W::End,
        W::LocalGet(INTERRUPTED),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(force),
        W::Drop,
        W::I32Const(1),
        W::LocalSet(INTERRUPTED),
        W::End,
        W::End,
        W::LocalGet(TERMINATED),
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
    ]);
    let current = linker.call(
        0,
        &MethodRef {
            class: "java/lang/Thread".into(),
            name: "currentThread".into(),
            descriptor: "()Ljava/lang/Thread;".into(),
        },
        false,
    )?;
    let interrupt = virtual_call(Builtin::Thread, "interrupt", "()V", linker)?;
    code.extend([
        W::LocalGet(INTERRUPTED),
        W::If(BlockType::Empty),
        W::Call(current),
        W::Call(interrupt),
        W::End,
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD])
}

pub(in crate::wasm::bytecode) fn class_signature(owner: &str) -> Option<&'static str> {
    match owner {
        "java/util/concurrent/CompletableFuture" => Some(
            "<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/Future<TT;>;Ljava/util/concurrent/CompletionStage<TT;>;",
        ),
        "java/util/concurrent/CompletionStage" => Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"),
        "java/util/concurrent/Future" => Some("<V:Ljava/lang/Object;>Ljava/lang/Object;"),
        "java/util/concurrent/FutureTask" => Some(
            "<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/RunnableFuture<TV;>;",
        ),
        "java/util/concurrent/RunnableFuture" => Some(
            "<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Runnable;Ljava/util/concurrent/Future<TV;>;",
        ),
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn signature(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static str> {
    if owner == "java/util/concurrent/CompletableFuture" {
        return match (name, descriptor) {
            ("completedFuture", "(Ljava/lang/Object;)Ljava/util/concurrent/CompletableFuture;") => {
                Some("<U:Ljava/lang/Object;>(TU;)Ljava/util/concurrent/CompletableFuture<TU;>;")
            }
            ("get" | "join" | "resultNow", "()Ljava/lang/Object;") => Some("()TT;"),
            ("get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => {
                Some("(JLjava/util/concurrent/TimeUnit;)TT;")
            }
            ("getNow", "(Ljava/lang/Object;)Ljava/lang/Object;") => Some("(TT;)TT;"),
            ("complete", "(Ljava/lang/Object;)Z") => Some("(TT;)Z"),
            ("toCompletableFuture" | "copy", "()Ljava/util/concurrent/CompletableFuture;") => {
                Some("()Ljava/util/concurrent/CompletableFuture<TT;>;")
            }
            _ => None,
        };
    }
    if owner == "java/util/concurrent/FutureTask" {
        return match (name, descriptor) {
            ("<init>", super::future_task::CALLABLE_CTOR) => {
                Some("(Ljava/util/concurrent/Callable<TV;>;)V")
            }
            ("<init>", super::future_task::RUNNABLE_CTOR) => Some("(Ljava/lang/Runnable;TV;)V"),
            ("set", "(Ljava/lang/Object;)V") => Some("(TV;)V"),
            ("get", "()Ljava/lang/Object;") => Some("()TV;"),
            ("get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => {
                Some("(JLjava/util/concurrent/TimeUnit;)TV;")
            }
            _ => None,
        };
    }
    if !matches!(
        owner,
        "java/util/concurrent/ExecutorService"
            | "java/util/concurrent/AbstractExecutorService"
            | "java/util/concurrent/Executors$DelegatedExecutorService"
            | "java/util/concurrent/ThreadPoolExecutor"
            | "java/util/concurrent/ScheduledThreadPoolExecutor"
    ) {
        return None;
    }
    match (name, descriptor) {
        ("newTaskFor", TASK_FROM_CALLABLE)
            if owner == "java/util/concurrent/AbstractExecutorService" =>
        {
            Some(
                "<T:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TT;>;)Ljava/util/concurrent/RunnableFuture<TT;>;",
            )
        }
        ("newTaskFor", TASK_FROM_RUNNABLE)
            if owner == "java/util/concurrent/AbstractExecutorService" =>
        {
            Some(
                "<T:Ljava/lang/Object;>(Ljava/lang/Runnable;TT;)Ljava/util/concurrent/RunnableFuture<TT;>;",
            )
        }
        ("shutdownNow", SHUTDOWN_NOW) => Some("()Ljava/util/List<Ljava/lang/Runnable;>;"),
        ("submit", CALLABLE) => Some(
            "<T:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TT;>;)Ljava/util/concurrent/Future<TT;>;",
        ),
        ("submit", RUNNABLE) => Some("(Ljava/lang/Runnable;)Ljava/util/concurrent/Future<*>;"),
        ("submit", RUNNABLE_WITH_RESULT) => Some(
            "<T:Ljava/lang/Object;>(Ljava/lang/Runnable;TT;)Ljava/util/concurrent/Future<TT;>;",
        ),
        ("invokeAll", INVOKE_ALL) => Some(
            "<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;)Ljava/util/List<Ljava/util/concurrent/Future<TT;>;>;",
        ),
        ("invokeAll", INVOKE_ALL_TIMED) => Some(
            "<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;JLjava/util/concurrent/TimeUnit;)Ljava/util/List<Ljava/util/concurrent/Future<TT;>;>;",
        ),
        ("invokeAny", INVOKE_ANY) => Some(
            "<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;)TT;",
        ),
        ("invokeAny", INVOKE_ANY_TIMED) => Some(
            "<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;JLjava/util/concurrent/TimeUnit;)TT;",
        ),
        _ => None,
    }
}

pub(in crate::wasm::bytecode) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    if owner == "java/util/concurrent/Phaser" && name == "awaitAdvanceInterruptibly" {
        return match descriptor {
            "(I)I" => Some(&["java/lang/InterruptedException"]),
            "(IJLjava/util/concurrent/TimeUnit;)I" => Some(&[
                "java/lang/InterruptedException",
                "java/util/concurrent/TimeoutException",
            ]),
            _ => None,
        };
    }
    if owner == "java/util/concurrent/CyclicBarrier" && name == "await" {
        return match descriptor {
            "()I" => Some(&[
                "java/lang/InterruptedException",
                "java/util/concurrent/BrokenBarrierException",
            ]),
            "(JLjava/util/concurrent/TimeUnit;)I" => Some(&[
                "java/lang/InterruptedException",
                "java/util/concurrent/BrokenBarrierException",
                "java/util/concurrent/TimeoutException",
            ]),
            _ => None,
        };
    }
    if owner == "java/util/concurrent/FutureTask" {
        return match (name, descriptor) {
            ("get", "()Ljava/lang/Object;") => Some(&[
                "java/lang/InterruptedException",
                "java/util/concurrent/ExecutionException",
            ]),
            ("get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => Some(&[
                "java/lang/InterruptedException",
                "java/util/concurrent/ExecutionException",
                "java/util/concurrent/TimeoutException",
            ]),
            _ => None,
        };
    }
    if !matches!(
        owner,
        "java/util/concurrent/ExecutorService"
            | "java/util/concurrent/AbstractExecutorService"
            | "java/util/concurrent/Executors$DelegatedExecutorService"
            | "java/util/concurrent/ThreadPoolExecutor"
    ) {
        return None;
    }
    match (name, descriptor) {
        ("awaitTermination", AWAIT) | ("invokeAll", INVOKE_ALL | INVOKE_ALL_TIMED) => {
            Some(&["java/lang/InterruptedException"])
        }
        ("invokeAny", INVOKE_ANY) => Some(&[
            "java/lang/InterruptedException",
            "java/util/concurrent/ExecutionException",
        ]),
        ("invokeAny", INVOKE_ANY_TIMED) => Some(&[
            "java/lang/InterruptedException",
            "java/util/concurrent/ExecutionException",
            "java/util/concurrent/TimeoutException",
        ]),
        _ => None,
    }
}
