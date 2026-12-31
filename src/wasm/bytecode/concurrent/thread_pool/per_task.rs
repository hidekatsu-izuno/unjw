//! One guest thread per task. No hand-off queue, worker reuse or automatic
//! replacement after an uncaught exception. The executor owns only live threads.
use super::*;
use crate::wasm::bytecode::{
    documents::virtual_call_from,
    exceptions::{self, TAG},
    instant::static_call,
};

pub(super) const MONITOR: u32 = 1;
const MAKER: u32 = 2;
const LIVE: u32 = 3;
const CHANGE: &str = "(Ljava/lang/Object;)Z";
const THREAD_ARG: &str = "(Ljava/lang/Thread;)V";

pub(super) fn create<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (set, init) = construct(
        caller,
        Builtin::Collections(Collections::HashSet),
        "()V",
        linker,
    )?;
    code.extend([
        W::I32Const(RUNNING),
        W::StructNewDefault(linker.builtin_instance(Builtin::Object)),
        W::LocalGet(0),
        W::StructNewDefault(set),
        W::LocalTee(1),
        W::Call(init),
        W::LocalGet(1),
        W::StructNew(linker.builtin_instance(builtin(PerTaskPool))),
    ]);
    Ok(())
}

fn require_running<R: Read + Seek>(pool: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    field(pool, STATE, 0, code);
    code.push(W::If(BlockType::Empty));
    throw(Builtin::RejectedExecutionException, linker, code);
    code.push(W::End);
}

pub(super) fn execute<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    require_running(pool, linker, code);
    field(pool, MAKER, 0, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::StructNew(linker.builtin_instance(builtin(PerTaskRunner))),
        W::Call(virtual_call(
            Builtin::Sam(sam::THREAD_FACTORY),
            "newThread",
            "(Ljava/lang/Runnable;)Ljava/lang/Thread;",
            linker,
        )?),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::RejectedExecutionException, linker, code);
    code.push(W::End);
    // The application factory runs outside the lock and may itself shut
    // down the executor. Check admission again while registering the thread.
    code.extend([
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call_from(
            pool,
            builtin(PerTaskPool),
            "register",
            THREAD_ARG,
            linker,
        )?),
    ]);
    // The JDK thread container starts the factory's thread directly. An
    // application override of Thread.start() is not a submission callback.
    let thread = linker.classes.load_builtin(Builtin::Thread);
    let start = linker
        .special_call(
            thread,
            &MethodRef {
                class: Builtin::Thread.name().into(),
                name: "start".into(),
                descriptor: "()V".into(),
            },
            false,
        )?
        .0;
    exceptions::open_catch(code);
    code.extend([W::LocalGet(2), W::Call(start), W::Return]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(3),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call_from(
            pool,
            builtin(PerTaskPool),
            "finish",
            THREAD_ARG,
            linker,
        )?),
        W::LocalGet(3),
        W::Throw(TAG),
    ]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn run<R: Read + Seek>(
    runner: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    field(runner, 1, 0, code);
    code.extend([
        W::Call(virtual_call(
            Builtin::Sam(sam::RUNNABLE),
            "run",
            "()V",
            linker,
        )?),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::LocalSet(1), W::End]);
    field(runner, 0, 0, code);
    code.extend([
        W::Call(linker.current_thread()),
        W::Call(virtual_call_from(
            runner,
            builtin(PerTaskPool),
            "finish",
            THREAD_ARG,
            linker,
        )?),
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::Throw(TAG),
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn track<R: Read + Seek>(
    pool: u32,
    register: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if register {
        require_running(pool, linker, code);
    }
    let change = if register { "add" } else { "remove" };
    field(pool, LIVE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(COLLECTION, change, CHANGE, linker)?),
        W::Drop,
    ]);
    if !register {
        terminate_if_idle(pool, linker, code)?;
    }
    Ok(vec![])
}

fn terminate_if_idle<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(pool, STATE, 0, code);
    code.extend([W::I32Const(DRAINING), W::I32Eq, W::If(BlockType::Empty)]);
    field(pool, LIVE, 0, code);
    code.extend([
        W::Call(virtual_call(COLLECTION, "isEmpty", "()Z", linker)?),
        W::If(BlockType::Empty),
    ]);
    store(pool, 0, STATE, W::I32Const(TERMINATED), code);
    field(pool, MONITOR, 0, code);
    code.extend([
        W::Call(virtual_call(Builtin::Object, "notifyAll", "()V", linker)?),
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn shutdown<R: Read + Seek>(
    pool: u32,
    now: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(pool, STATE, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    store(pool, 0, STATE, W::I32Const(DRAINING), code);
    terminate_if_idle(pool, linker, code)?;
    code.push(W::End);
    if !now {
        return Ok(vec![]);
    }
    let iterator = Builtin::Collections(Collections::Iterator);
    field(pool, LIVE, 0, code);
    code.extend([
        W::Call(virtual_call(
            COLLECTION,
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(1),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(iterator, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::Call(virtual_call(
            iterator,
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::Call(virtual_call(Builtin::Thread, "interrupt", "()V", linker)?),
        W::Br(0),
        W::End,
        W::End,
        W::Call(static_call(
            pool,
            Builtin::Collections(Collections::Collections),
            "emptyList",
            "()Ljava/util/List;",
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD])
}
