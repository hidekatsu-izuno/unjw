//! Bulk ExecutorService submissions and cancellation of unfinished tasks.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        collections::Class as Collections,
        concat,
        documents::{cast, field, nonnull, throw, virtual_call},
        exceptions::{self, Builtin, PAYLOAD, TAG},
        link::{Linker, NULL_REF},
        monitor, sam,
    },
};

use super::{Class, executor::TASK_FROM_CALLABLE, future_task};

const LIST: Builtin = Builtin::Collections(Collections::List);
const ARRAY_LIST: Builtin = Builtin::Collections(Collections::ArrayList);
const COLLECTION: Builtin = Builtin::Collections(Collections::Collection);
const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
const FUTURE: Builtin = Builtin::Concurrent(Class::Future);
const UNIT: Builtin = Builtin::Concurrent(Class::TimeUnit);
const QUEUE: Builtin = Builtin::Collections(Collections::Queue);
const ARRAY_DEQUE: Builtin = Builtin::Collections(Collections::ArrayDeque);
const QUEUEING: Builtin = Builtin::Concurrent(Class::QueueingFuture);
const COMPLETION_TASK: u32 = future_task::FIELDS.len() as u32;
const COMPLETION_QUEUE: u32 = COMPLETION_TASK + 1;

use future_task::clock;

struct Locals {
    list: u32,
    iterator: u32,
    future: u32,
    failure: u32,
    index: u32,
    start_cancel: u32,
    duration: u32,
    deadline: u32,
}

impl Locals {
    fn new(first: u32) -> Self {
        Self {
            list: first,
            iterator: first + 1,
            future: first + 2,
            failure: first + 3,
            index: first + 4,
            start_cancel: first + 5,
            duration: first + 6,
            deadline: first + 7,
        }
    }
    fn types() -> Vec<ValType> {
        vec![
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I64,
            ValType::I64,
        ]
    }
}

pub(super) enum AllWait {
    Interruptible,
    Timed,
    ForkJoin,
}

pub(super) fn invoke_all<R: Read + Seek>(
    receiver: u32,
    mode: AllWait,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use super::thread_pool::{FORK_POOL, Kind::ForkTask, builtin};
    let timed = matches!(mode, AllWait::Timed);
    let join = matches!(mode, AllWait::ForkJoin);
    let locals = Locals::new(if timed { 4 } else { 2 });
    let legacy = linker.classes.target_release() == 8;
    super::thread_pool::require_argument(1, "tasks", linker, code);
    if timed {
        super::thread_pool::require_argument(3, "unit", linker, code);
        let nanos = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
        code.extend([
            W::LocalGet(3),
            W::LocalGet(2),
            W::Call(nanos),
            W::LocalSet(locals.duration),
        ]);
        if !legacy {
            set_deadline(&locals, linker, code);
        }
    }
    let list = linker.builtin_instance(ARRAY_LIST);
    let init = linker
        .construct(
            receiver,
            &MethodRef {
                class: ARRAY_LIST.name().into(),
                name: "<init>".into(),
                descriptor: "(I)V".into(),
            },
            list,
            list,
        )?
        .expect("ArrayList constructor");
    let size = virtual_call(COLLECTION, "size", "()I", linker)?;
    let iter = virtual_call(COLLECTION, "iterator", "()Ljava/util/Iterator;", linker)?;
    let has_next = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", "()Ljava/lang/Object;", linker)?;
    let add = virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?;
    let (new_task, execute) = if join {
        let adapt = crate::wasm::bytecode::instant::static_call(
            receiver,
            builtin(ForkTask),
            "adapt",
            "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/ForkJoinTask;",
            linker,
        )?;
        let execute = linker
            .special_call(
                receiver,
                &MethodRef {
                    class: FORK_POOL.name().into(),
                    name: "execute".into(),
                    descriptor: "(Ljava/util/concurrent/ForkJoinTask;)V".into(),
                },
                false,
            )?
            .0;
        (adapt, execute)
    } else {
        let new_task = linker
            .virtual_call(
                receiver,
                &MethodRef {
                    class: "java/util/concurrent/AbstractExecutorService".into(),
                    name: "newTaskFor".into(),
                    descriptor: TASK_FROM_CALLABLE.into(),
                },
                false,
            )?
            .0;
        let execute = virtual_call(
            Builtin::Sam(sam::EXECUTOR),
            "execute",
            "(Ljava/lang/Runnable;)V",
            linker,
        )?;
        (new_task, execute)
    };
    code.extend([
        W::StructNewDefault(list),
        W::LocalTee(locals.list),
        W::LocalGet(1),
        W::Call(size),
        W::Call(init),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(1),
        W::Call(iter),
        W::LocalSet(locals.iterator),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(locals.iterator),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(locals.list),
    ]);
    if !join {
        code.push(W::LocalGet(0));
    }
    code.extend([W::LocalGet(locals.iterator), W::Call(next)]);
    let callable = linker.classes.load_builtin(Builtin::Sam(sam::CALLABLE));
    linker.checked_cast(callable, locals.future, code);
    code.extend([
        W::Call(new_task),
        W::LocalTee(locals.future),
        W::Call(add),
        W::Drop,
    ]);
    if !timed {
        code.extend([W::LocalGet(0), W::LocalGet(locals.future), W::Call(execute)]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    if timed {
        if legacy {
            set_deadline(&locals, linker, code);
        }
        loop_over_list(&locals, linker, code)?;
        if !legacy {
            code.extend([
                W::LocalGet(locals.index),
                W::I32Eqz,
                W::If(BlockType::Result(ValType::I64)),
                W::LocalGet(locals.duration),
                W::Else,
            ]);
            time_left(&locals, linker, code);
            code.extend([W::End, W::I64Const(0), W::I64LeS, W::BrIf(4)]);
        }
        code.extend([W::LocalGet(0), W::LocalGet(locals.future), W::Call(execute)]);
        if legacy {
            time_left(&locals, linker, code);
            code.extend([W::I64Const(0), W::I64LeS, W::BrIf(4)]);
        }
        repeat(&locals, code);
        code.extend([W::I32Const(0), W::LocalSet(locals.index)]);
    }

    if join {
        // Java 8 and 11 join in input order. Later versions join the
        // newest submissions first. The returned list stays in input order.
        let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?;
        let join_task = virtual_call(builtin(ForkTask), "quietlyJoin", "()V", linker)?;
        if linker.classes.target_release() <= 11 {
            loop_over_list(&locals, linker, code)?;
            code.extend([W::LocalGet(locals.future), W::Call(join_task)]);
            repeat(&locals, code);
        } else {
            code.extend([
                W::LocalGet(locals.list),
                W::Call(size),
                W::LocalSet(locals.index),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(locals.index),
                W::I32Eqz,
                W::BrIf(1),
                W::LocalGet(locals.list),
                W::LocalGet(locals.index),
                W::I32Const(1),
                W::I32Sub,
                W::LocalTee(locals.index),
                W::Call(get),
                W::Call(join_task),
                W::Br(0),
                W::End,
                W::End,
            ]);
        }
    } else {
        await_futures(&locals, timed, linker, code)?;
    }
    code.extend([W::LocalGet(locals.list), W::Return]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(locals.failure),
        W::I32Const(0),
        W::LocalSet(locals.index),
    ]);
    cancel_remaining(&locals, linker, code)?;
    code.extend([
        W::LocalGet(locals.failure),
        W::Throw(TAG),
        W::End,
        W::LocalGet(locals.start_cancel),
        W::LocalSet(locals.index),
    ]);
    if timed {
        cancel_remaining(&locals, linker, code)?;
    }
    code.push(W::LocalGet(locals.list));
    Ok(Locals::types())
}

fn await_futures<R: Read + Seek>(
    locals: &Locals,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    loop_over_list(locals, linker, code)?;
    let done = virtual_call(FUTURE, "isDone", "()Z", linker)?;
    code.extend([
        W::RefNull(NULL_REF),
        W::LocalSet(locals.failure),
        W::LocalGet(locals.future),
        W::Call(done),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.push(W::LocalGet(locals.future));
    if timed {
        time_left(locals, linker, code);
        let nanos = linker.object_constant(UNIT, "NANOSECONDS");
        code.extend([
            W::Call(linker.initialize(nanos.owner)),
            W::GlobalGet(nanos.index),
        ]);
    }
    let get = virtual_call(
        FUTURE,
        "get",
        if timed {
            "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;"
        } else {
            "()Ljava/lang/Object;"
        },
        linker,
    )?;
    code.extend([W::Call(get), W::Drop, W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([W::LocalSet(locals.failure), W::End, W::End]);
    if timed {
        let timeout = linker.exception(Builtin::TimeoutException);
        code.extend([
            W::LocalGet(locals.failure),
            W::RefTestNonNull(HeapType::Concrete(timeout)),
            W::If(BlockType::Empty),
            W::LocalGet(locals.index),
            W::LocalSet(locals.start_cancel),
            W::Br(5),
            W::End,
        ]);
    }
    code.extend([W::LocalGet(locals.failure), W::RefIsNull, W::I32Eqz]);
    for ignored in [Builtin::CancellationException, Builtin::ExecutionException] {
        let class = linker.exception(ignored);
        code.extend([
            W::LocalGet(locals.failure),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32Eqz,
            W::I32And,
        ]);
    }
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(locals.failure),
        W::Throw(TAG),
        W::End,
    ]);
    repeat(locals, code);
    Ok(())
}

fn time_left<R: Read + Seek>(locals: &Locals, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(locals.deadline));
    clock(linker, code);
    code.push(W::I64Sub);
}

fn set_deadline<R: Read + Seek>(
    locals: &Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    clock(linker, code);
    code.extend([
        W::LocalGet(locals.duration),
        W::I64Add,
        W::LocalSet(locals.deadline),
    ]);
}

fn loop_over_list<R: Read + Seek>(
    locals: &Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let size = virtual_call(LIST, "size", "()I", linker)?;
    let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(locals.index),
        W::LocalGet(locals.list),
        W::Call(size),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(locals.list),
        W::LocalGet(locals.index),
        W::Call(get),
        W::LocalSet(locals.future),
    ]);
    Ok(())
}

fn repeat(locals: &Locals, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(locals.index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(locals.index),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

fn cancel_remaining<R: Read + Seek>(
    locals: &Locals,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let cancel = virtual_call(FUTURE, "cancel", "(Z)Z", linker)?;
    loop_over_list(locals, linker, code)?;
    code.extend([
        W::LocalGet(locals.future),
        W::I32Const(1),
        W::Call(cancel),
        W::Drop,
    ]);
    repeat(locals, code);
    Ok(())
}

struct Completion {
    queue: u32,
    wrapper: u32,
    result: u32,
    error: u32,
    remaining: u32,
    active: u32,
    wait_start: u32,
    wait_left: u32,
}

impl Completion {
    fn new(first: u32) -> Self {
        Self {
            queue: first,
            wrapper: first + 1,
            result: first + 2,
            error: first + 3,
            remaining: first + 4,
            active: first + 5,
            wait_start: first + 6,
            wait_left: first + 7,
        }
    }

    fn types() -> [ValType; 8] {
        [
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I64,
            ValType::I64,
        ]
    }
}

pub(super) fn invoke_any<R: Read + Seek>(
    receiver: u32,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let first = if timed { 4 } else { 2 };
    let locals = Locals::new(first);
    let completion = Completion::new(first + Locals::types().len() as u32);
    if timed {
        nonnull(3, linker, code);
        let nanos = virtual_call(UNIT, "toNanos", "(J)J", linker)?;
        code.extend([
            W::LocalGet(3),
            W::LocalGet(2),
            W::Call(nanos),
            W::LocalSet(locals.duration),
        ]);
    }
    super::thread_pool::require_argument(1, "tasks", linker, code);
    let count = virtual_call(COLLECTION, "size", "()I", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(count),
        W::LocalTee(completion.remaining),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let illegal_argument = linker.exception(Builtin::IllegalArgumentException);
    if linker.classes.target_release() >= 25 {
        let message = concat::word("tasks is empty", linker);
        exceptions::throw_new_with_message(illegal_argument, W::Call(message), code);
    } else {
        code.extend(exceptions::throw_new(illegal_argument));
    }
    code.push(W::End);
    let (list, init_list) = construct(receiver, ARRAY_LIST, "(I)V", linker)?;
    let (queue, init_queue) = construct(receiver, ARRAY_DEQUE, "()V", linker)?;
    code.extend([
        W::StructNewDefault(list),
        W::LocalTee(locals.list),
        W::LocalGet(completion.remaining),
        W::Call(init_list),
        W::StructNewDefault(queue),
        W::LocalTee(completion.queue),
        W::Call(init_queue),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    if timed {
        set_deadline(&locals, linker, code);
    }
    let iter = virtual_call(COLLECTION, "iterator", "()Ljava/util/Iterator;", linker)?;
    code.extend([W::LocalGet(1), W::Call(iter), W::LocalSet(locals.iterator)]);
    enqueue(receiver, &locals, &completion, linker, code)?;
    let poll = virtual_call(QUEUE, "poll", "()Ljava/lang/Object;", linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(completion.queue),
        W::Call(poll),
        W::LocalTee(locals.future),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(completion.remaining),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    enqueue(receiver, &locals, &completion, linker, code)?;
    code.extend([
        W::Br(2),
        W::End,
        W::LocalGet(completion.active),
        W::I32Eqz,
        W::BrIf(2),
    ]);
    wait_for_queue(&locals, &completion, timed, poll, linker, code)?;
    if timed {
        time_left(&locals, linker, code);
        code.push(W::LocalSet(locals.duration));
    }
    code.extend([
        W::End,
        W::LocalGet(completion.active),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(completion.active),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    let get = virtual_call(FUTURE, "get", "()Ljava/lang/Object;", linker)?;
    code.extend([
        W::LocalGet(locals.future),
        W::Call(get),
        W::LocalSet(completion.result),
        W::Br(7),
    ]);
    exceptions::close_catch(code);
    let execution = linker.exception(Builtin::ExecutionException);
    let runtime = linker.exception(Builtin::RuntimeException);
    code.extend([
        W::LocalTee(completion.error),
        W::RefTestNonNull(HeapType::Concrete(execution)),
        W::If(BlockType::Empty),
        W::LocalGet(completion.error),
        W::LocalSet(locals.failure),
        W::Else,
        W::LocalGet(completion.error),
        W::RefTestNonNull(HeapType::Concrete(runtime)),
        W::If(BlockType::Empty),
    ]);
    exceptions::wrap_cause(execution, completion.error, linker, code)?;
    code.extend([
        W::LocalSet(locals.failure),
        W::Else,
        W::LocalGet(completion.error),
        W::Throw(TAG),
        W::End,
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(locals.failure),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(execution));
    code.extend([W::End, W::LocalGet(locals.failure), W::Throw(TAG)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(locals.failure));
    cancel_remaining(&locals, linker, code)?;
    code.extend([W::LocalGet(locals.failure), W::Throw(TAG), W::End]);
    cancel_remaining(&locals, linker, code)?;
    code.push(W::LocalGet(completion.result));
    let mut types = Locals::types();
    types.extend(Completion::types());
    Ok(types)
}

fn construct<R: Read + Seek>(
    caller: u32,
    builtin: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let class = linker.builtin_instance(builtin);
    let init = linker
        .construct(
            caller,
            &MethodRef {
                class: builtin.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            class,
            class,
        )?
        .expect("executor dependency constructor");
    Ok((class, init))
}

// Both invokeAny and ExecutorCompletionService enqueue the original
// future only after its enclosing FutureTask has run to completion.
pub(super) fn wrap<R: Read + Seek>(
    receiver: u32, future: u32, queue: u32, wrapper: u32,
    linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<()> {
    let alloc = linker.builtin_instance(QUEUEING);
    let future_task = linker.classes.load_builtin(future_task::TASK);
    let init = linker
        .construct(
            receiver,
            &MethodRef {
                class: future_task::TASK.name().into(),
                name: "<init>".into(),
                descriptor: future_task::RUNNABLE_CTOR.into(),
            },
            future_task,
            alloc,
        )?
        .expect("FutureTask constructor");
    code.extend([
        W::StructNewDefault(alloc),
        W::LocalTee(wrapper),
        W::LocalGet(future),
        W::RefNull(NULL_REF),
        W::Call(init),
    ]);
    for (index, local) in [
        (COMPLETION_TASK, future),
        (COMPLETION_QUEUE, queue),
    ] {
        code.extend([
            W::LocalGet(wrapper),
            cast(alloc),
            W::LocalGet(local),
            W::StructSet {
                struct_type_index: alloc,
                field_index: index,
            },
        ]);
    }
    Ok(())
}

fn enqueue<R: Read + Seek>(
    receiver: u32,
    locals: &Locals,
    completion: &Completion,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let next = virtual_call(ITERATOR, "next", "()Ljava/lang/Object;", linker)?;
    let task = linker
        .virtual_call(
            receiver,
            &MethodRef {
                class: "java/util/concurrent/AbstractExecutorService".into(),
                name: "newTaskFor".into(),
                descriptor: TASK_FROM_CALLABLE.into(),
            },
            false,
        )?
        .0;
    let execute = virtual_call(
        Builtin::Sam(sam::EXECUTOR),
        "execute",
        "(Ljava/lang/Runnable;)V",
        linker,
    )?;
    let add = virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([W::LocalGet(0), W::LocalGet(locals.iterator), W::Call(next)]);
    let callable = linker.classes.load_builtin(Builtin::Sam(sam::CALLABLE));
    linker.checked_cast(callable, locals.future, code);
    super::thread_pool::require_argument(locals.future, "task", linker, code);
    code.extend([
        W::Call(task),
        W::LocalSet(locals.future),
    ]);
    wrap(receiver, locals.future, completion.queue, completion.wrapper, linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(completion.wrapper),
        W::Call(execute),
        W::LocalGet(locals.list),
        W::LocalGet(locals.future),
        W::Call(add),
        W::Drop,
        W::LocalGet(completion.remaining),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(completion.remaining),
        W::LocalGet(completion.active),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(completion.active),
    ]);
    Ok(())
}

pub(super) fn queue_done<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let add = virtual_call(QUEUE, "add", "(Ljava/lang/Object;)Z", linker)?;
    field(class, COMPLETION_QUEUE, 0, code);
    field(class, COMPLETION_TASK, 0, code);
    code.extend([W::Call(add), W::Drop]);
    future_task::notify(|code| field(class, COMPLETION_QUEUE, 0, code), linker, code)?;
    Ok(Vec::new())
}

fn wait_for_queue<R: Read + Seek>(
    locals: &Locals,
    completion: &Completion,
    timed: bool,
    poll: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if timed {
        clock(linker, code);
        code.push(W::LocalSet(completion.wait_start));
    }
    code.extend([
        W::LocalGet(completion.queue),
        W::Call(linker.monitor(monitor::Operation::Enter)),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.push(W::Loop(BlockType::Empty));
    let interrupted = linker.call(
        0,
        &MethodRef {
            class: "java/lang/Thread".into(),
            name: "interrupted".into(),
            descriptor: "()Z".into(),
        },
        false,
    )?;
    code.extend([W::Call(interrupted), W::If(BlockType::Empty)]);
    throw(Builtin::InterruptedException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(completion.queue),
        W::Call(poll),
        W::LocalTee(locals.future),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(3),
    ]);
    if timed {
        code.extend([
            W::LocalGet(locals.duration),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::TimeoutException, linker, code);
        code.extend([W::End, W::LocalGet(locals.duration)]);
        clock(linker, code);
        code.extend([
            W::LocalGet(completion.wait_start),
            W::I64Sub,
            W::I64Sub,
            W::LocalTee(completion.wait_left),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::TimeoutException, linker, code);
        let wait = virtual_call(Builtin::Object, "wait", "(JI)V", linker)?;
        code.extend([
            W::End,
            W::LocalGet(completion.queue),
            W::LocalGet(completion.wait_left),
            W::I64Const(1_000_000),
            W::I64DivU,
            W::LocalGet(completion.wait_left),
            W::I64Const(1_000_000),
            W::I64RemU,
            W::I32WrapI64,
            W::Call(wait),
        ]);
    } else {
        let wait = virtual_call(Builtin::Object, "wait", "()V", linker)?;
        code.extend([W::LocalGet(completion.queue), W::Call(wait)]);
    }
    code.extend([W::Br(0), W::End]);
    exceptions::close_catch(code);
    let exit = linker.monitor(monitor::Operation::Exit);
    code.extend([
        W::LocalSet(completion.error),
        W::LocalGet(completion.queue),
        W::Call(exit),
        W::LocalGet(completion.error),
        W::Throw(TAG),
        W::End,
        W::LocalGet(completion.queue),
        W::Call(exit),
    ]);
    Ok(())
}
