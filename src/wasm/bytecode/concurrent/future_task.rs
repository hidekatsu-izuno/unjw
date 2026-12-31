//! Runnable futures executed by guest threads and completed through Java monitors.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{MethodRef, PROTECTED, PUBLIC},
    wasm::{
        archive_runtime::Import,
        bytecode::{
            documents::{cast, field, nonnull, throw, virtual_call},
            exceptions::{self, Builtin, PAYLOAD, TAG},
            link::{Linker, NULL_REF},
            monitor, sam,
        },
    },
};

use super::Class;

pub(super) const TASK: Builtin = Builtin::Concurrent(Class::FutureTask);
pub(super) const CALLABLE_CTOR: &str = "(Ljava/util/concurrent/Callable;)V";
pub(super) const RUNNABLE_CTOR: &str = "(Ljava/lang/Runnable;Ljava/lang/Object;)V";
pub(super) const STATE: u32 = 0;
pub(super) const CALLABLE: u32 = 1;
pub(super) const RUNNABLE: u32 = 2;
const RESULT: u32 = 3;
const RUNNER: u32 = 4;
pub(super) const OUTCOME: u32 = 5;
const WAIT_LOCK: u32 = 6;
const PENDING: i32 = 0;
const SUCCESS: i32 = 1;
const FAILED: i32 = 2;
const CANCELLED: i32 = 3;

pub(super) const FIELDS: &[ValType] = &[
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool),
    Run(bool),
    Done,
    Complete(bool),
    Query(bool),
    Cancel,
    Get(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::FutureTask, "<init>", CALLABLE_CTOR) => Self::Init(false),
        (Class::FutureTask, "<init>", RUNNABLE_CTOR) => Self::Init(true),
        (Class::FutureTask, "run", "()V") => Self::Run(false),
        (Class::FutureTask, "runAndReset", "()Z") => Self::Run(true),
        (Class::FutureTask, "done", "()V") => Self::Done,
        (Class::FutureTask, "set", "(Ljava/lang/Object;)V") => Self::Complete(false),
        (Class::FutureTask, "setException", "(Ljava/lang/Throwable;)V") => Self::Complete(true),
        (Class::FutureTask, "isDone", "()Z") => Self::Query(false),
        (Class::FutureTask, "isCancelled", "()Z") => Self::Query(true),
        (Class::FutureTask, "cancel", "(Z)Z") => Self::Cancel,
        (Class::FutureTask, "get", "()Ljava/lang/Object;") => Self::Get(false),
        (Class::FutureTask, "get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => Self::Get(true),
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Run(true) | Self::Done | Self::Complete(_) => PROTECTED,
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
            Self::Init(runnable) => {
                nonnull(1, linker, code);
                let lock = linker.builtin_instance(Builtin::Object);
                store(class, WAIT_LOCK, W::StructNewDefault(lock), code);
                store(
                    class,
                    if runnable { RUNNABLE } else { CALLABLE },
                    W::LocalGet(1),
                    code,
                );
                if runnable {
                    store(class, RESULT, W::LocalGet(2), code);
                }
            }
            Self::Run(reset) => return run(class, reset, linker, code),
            Self::Done => {}
            Self::Complete(failed) => {
                pending(class, code);
                code.push(W::If(BlockType::Empty));
                store(class, OUTCOME, W::LocalGet(1), code);
                store(
                    class,
                    STATE,
                    W::I32Const(if failed { FAILED } else { SUCCESS }),
                    code,
                );
                completed(class, linker, code)?;
                code.push(W::End);
            }
            Self::Query(cancelled) => {
                field(class, STATE, 0, code);
                code.extend([
                    W::I32Const(if cancelled { CANCELLED } else { PENDING }),
                    if cancelled { W::I32Eq } else { W::I32Ne },
                ]);
            }
            Self::Cancel => {
                pending(class, code);
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                store(class, STATE, W::I32Const(CANCELLED), code);
                code.extend([W::LocalGet(1), W::If(BlockType::Empty)]);
                interrupt_runner(class, 0, linker, code)?;
                code.push(W::End);
                completed(class, linker, code)?;
                code.push(W::I32Const(1));
            }
            Self::Get(timed) => return get(class, timed, linker, code),
        }
        Ok(Vec::new())
    }
}

pub(super) fn interrupt_runner<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, RUNNER, local, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, RUNNER, local, code);
    code.extend([
        W::Call(virtual_call(Builtin::Thread, "interrupt", "()V", linker)?),
        W::End,
    ]);
    Ok(())
}

fn store(class: u32, member: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: member,
        },
    ]);
}

fn pending(class: u32, code: &mut Vec<W<'static>>) {
    field(class, STATE, 0, code);
    code.push(W::I32Eqz);
}

pub(super) fn notify<R: Read + Seek>(
    load_lock: impl Fn(&mut Vec<W<'static>>),
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let notify = virtual_call(Builtin::Object, "notifyAll", "()V", linker)?;
    for operation in [
        linker.monitor(monitor::Operation::Enter),
        notify,
        linker.monitor(monitor::Operation::Exit),
    ] {
        load_lock(code);
        code.push(W::Call(operation));
    }
    Ok(())
}

fn completed<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    notify(|code| field(class, WAIT_LOCK, 0, code), linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::Call(task_method(class, "done", "()V", linker)?),
    ]);
    for member in [CALLABLE, RUNNABLE, RESULT] {
        store(class, member, W::RefNull(NULL_REF), code);
    }
    Ok(())
}

fn run<R: Read + Seek>(
    class: u32,
    reset: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT_VALUE: u32 = 1;
    const FAILURE: u32 = 2;
    pending(class, code);
    field(class, RUNNER, 0, code);
    code.extend([W::RefIsNull, W::I32And, W::I32Eqz, W::If(BlockType::Empty)]);
    if reset {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
    let thread = linker.current_thread();
    store(class, RUNNER, W::Call(thread), code);

    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    field(class, CALLABLE, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
    field(class, RUNNABLE, 0, code);
    code.push(W::Call(virtual_call(
        Builtin::Sam(sam::RUNNABLE),
        "run",
        "()V",
        linker,
    )?));
    field(class, RESULT, 0, code);
    code.push(W::Else);
    field(class, CALLABLE, 0, code);
    code.push(W::Call(virtual_call(
        Builtin::Sam(sam::CALLABLE),
        "call",
        "()Ljava/lang/Object;",
        linker,
    )?));
    code.extend([W::End, W::LocalSet(RESULT_VALUE), W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([W::LocalSet(FAILURE), W::End]);

    store(class, RUNNER, W::RefNull(NULL_REF), code);
    code.extend([W::LocalGet(FAILURE), W::RefIsNull, W::If(BlockType::Empty)]);
    if !reset {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(RESULT_VALUE),
            W::Call(task_method(class, "set", "(Ljava/lang/Object;)V", linker)?),
        ]);
    }
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::LocalGet(FAILURE),
        W::Call(task_method(
            class,
            "setException",
            "(Ljava/lang/Throwable;)V",
            linker,
        )?),
        W::End,
    ]);
    if reset {
        pending(class, code);
        code.extend([W::LocalGet(FAILURE), W::RefIsNull, W::I32And]);
    }
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn call<R: Read + Seek>(
    kind: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: kind.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn task_method<R: Read + Seek>(
    owner: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .virtual_call(
            owner,
            &MethodRef {
                class: TASK.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}

fn get<R: Read + Seek>(
    class: u32,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let caught = if timed { 3 } else { 1 };
    let lock = caught + 1;
    let duration = caught + 2;
    let start = caught + 3;
    let remaining = caught + 4;
    let unit = Builtin::Concurrent(Class::TimeUnit);
    if timed {
        nonnull(2, linker, code);
        let convert = virtual_call(unit, "toNanos", "(J)J", linker)?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(convert),
            W::LocalSet(duration),
        ]);
        clock(linker, code);
        code.push(W::LocalSet(start));
    }

    pending(class, code);
    code.push(W::If(BlockType::Empty));
    field(class, WAIT_LOCK, 0, code);
    code.extend([
        W::LocalTee(lock),
        W::Call(linker.monitor(monitor::Operation::Enter)),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.push(W::Loop(BlockType::Empty));
    pending(class, code);
    code.extend([W::I32Eqz, W::BrIf(3)]);
    let interrupted = call(Builtin::Thread, "interrupted", "()Z", linker)?;
    code.extend([W::Call(interrupted), W::If(BlockType::Empty)]);
    throw(Builtin::InterruptedException, linker, code);
    code.push(W::End);
    if timed {
        code.extend([
            W::LocalGet(duration),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::TimeoutException, linker, code);
        code.push(W::End);
        code.push(W::LocalGet(duration));
        clock(linker, code);
        code.extend([
            W::LocalGet(start),
            W::I64Sub,
            W::I64Sub,
            W::LocalTee(remaining),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::TimeoutException, linker, code);
        code.extend([
            W::End,
            W::LocalGet(lock),
            W::LocalGet(remaining),
            W::I64Const(1_000_000),
            W::I64DivU,
            W::LocalGet(remaining),
            W::I64Const(1_000_000),
            W::I64RemU,
            W::I32WrapI64,
            W::Call(virtual_call(Builtin::Object, "wait", "(JI)V", linker)?),
        ]);
    } else {
        code.extend([
            W::LocalGet(lock),
            W::Call(virtual_call(Builtin::Object, "wait", "()V", linker)?),
        ]);
    }
    code.extend([W::Br(0), W::End]);
    exceptions::close_catch(code);
    let exit = linker.monitor(monitor::Operation::Exit);
    code.extend([
        W::LocalSet(caught),
        W::LocalGet(lock),
        W::Call(exit),
        W::LocalGet(caught),
        W::Throw(TAG),
        W::End,
        W::LocalGet(lock),
        W::Call(exit),
        W::End,
    ]);

    field(class, STATE, 0, code);
    code.extend([W::I32Const(CANCELLED), W::I32Eq, W::If(BlockType::Empty)]);
    throw(Builtin::CancellationException, linker, code);
    code.push(W::End);
    field(class, STATE, 0, code);
    code.extend([W::I32Const(FAILED), W::I32Eq, W::If(BlockType::Empty)]);
    let wrapper = linker.exception(Builtin::ExecutionException);
    field(class, OUTCOME, 0, code);
    code.push(W::LocalSet(caught));
    exceptions::wrap_cause(wrapper, caught, linker, code)?;
    code.extend([W::Throw(TAG), W::End]);
    field(class, OUTCOME, 0, code);
    Ok(if timed {
        vec![PAYLOAD, PAYLOAD, ValType::I64, ValType::I64, ValType::I64]
    } else {
        vec![PAYLOAD; 2]
    })
}

pub(super) fn clock<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([W::I32Const(1), W::Call(linker.import(Import::SystemTime))]);
}
