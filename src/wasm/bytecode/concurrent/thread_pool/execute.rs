//! Worker admission, queue submission, and rejection handlers.

use super::*;
use crate::wasm::bytecode::{
    builder::TextBuilder,
    concat,
    exceptions::{self, TAG},
};

const INSERT: &str = "(Ljava/lang/Object;)Z";
const NEW_THREAD: &str = "(Ljava/lang/Runnable;)Ljava/lang/Thread;";

pub(super) fn submit<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_argument(1, "command", linker, code);
    let add = private_call(pool, "addWorker", ADD_WORKER, linker)?;
    let offer = virtual_call(BLOCKING_QUEUE, "offer", INSERT, linker)?;
    let remove = virtual_call(BLOCKING_QUEUE, "remove", INSERT, linker)?;
    let reject = virtual_call(builtin(Handler), "rejectedExecution", REJECT, linker)?;

    worker_count(pool, 0, linker, code)?;
    field(pool, CORE, 0, code);
    code.extend([
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(1),
        W::Call(add),
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::End,
    ]);
    field(pool, STATE, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    field(pool, QUEUE, 0, code);
    code.extend([W::LocalGet(1), W::Call(offer), W::If(BlockType::Empty)]);
    field(pool, STATE, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    worker_count(pool, 0, linker, code)?;
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::RefNull(super::super::NULL_REF),
        W::I32Const(0),
        W::Call(add),
        W::Drop,
        W::End,
        W::Else,
    ]);
    field(pool, QUEUE, 0, code);
    code.extend([W::LocalGet(1), W::Call(remove), W::If(BlockType::Empty)]);
    dispatch_reject(pool, reject, code);
    code.extend([W::End, W::End, W::Return, W::End, W::End]);

    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(0),
        W::Call(add),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    dispatch_reject(pool, reject, code);
    code.push(W::End);
    Ok(Vec::new())
}

fn dispatch_reject(pool: u32, reject: u32, code: &mut Vec<W<'static>>) {
    field(pool, HANDLER, 0, code);
    code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(reject)]);
}

pub(super) fn add_worker<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const WORKER: u32 = 3;
    const JAVA_THREAD: u32 = 4;
    const FAILURE: u32 = 5;
    const COUNT: u32 = 6;
    allow_worker(pool, linker, code)?;
    worker_count(pool, 0, linker, code)?;
    code.extend([W::LocalGet(2), W::If(BlockType::Result(ValType::I32))]);
    field(pool, CORE, 0, code);
    code.push(W::Else);
    field(pool, MAXIMUM, 0, code);
    code.extend([
        W::End,
        W::I32GeS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    let worker = linker.builtin_instance(builtin(Worker));
    code.extend([W::StructNewDefault(worker), W::LocalSet(WORKER)]);
    store(worker, WORKER, OWNER, W::LocalGet(0), code);
    store(worker, WORKER, FIRST_TASK, W::LocalGet(1), code);
    let maker = virtual_call(
        Builtin::Sam(sam::THREAD_FACTORY),
        "newThread",
        NEW_THREAD,
        linker,
    )?;
    field(pool, FACTORY, 0, code);
    code.extend([
        W::LocalGet(WORKER),
        W::Call(maker),
        W::LocalTee(JAVA_THREAD),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    allow_worker(pool, linker, code)?;
    store(worker, WORKER, THREAD, W::LocalGet(JAVA_THREAD), code);
    let add = virtual_call(COLLECTION, "add", INSERT, linker)?;
    let remove = virtual_call(COLLECTION, "remove", INSERT, linker)?;
    let start = virtual_call(Builtin::Thread, "start", "()V", linker)?;
    field(pool, WORKERS, 0, code);
    code.extend([
        W::LocalGet(WORKER),
        W::Call(add),
        W::Drop,
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([W::LocalGet(JAVA_THREAD), W::Call(start), W::Br(2)]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(FAILURE));
    field(pool, WORKERS, 0, code);
    code.extend([
        W::LocalGet(WORKER),
        W::Call(remove),
        W::Drop,
        W::LocalGet(0),
        W::Call(private_call(pool, "tryTerminate", "()V", linker)?),
        W::LocalGet(FAILURE),
        W::Throw(TAG),
        W::End,
    ]);
    worker_count(pool, 0, linker, code)?;
    code.push(W::LocalTee(COUNT));
    field(pool, LARGEST, 0, code);
    code.extend([W::I32GtS, W::If(BlockType::Empty)]);
    store(pool, 0, LARGEST, W::LocalGet(COUNT), code);
    code.extend([W::End, W::I32Const(1)]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn allow_worker<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(pool, STATE, 0, code);
    code.extend([W::I32Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    field(pool, STATE, 0, code);
    code.extend([
        W::I32Const(DRAINING),
        W::I32Eq,
        W::LocalGet(1),
        W::RefIsNull,
        W::I32And,
    ]);
    field(pool, QUEUE, 0, code);
    let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
    code.extend([
        W::Call(empty),
        W::I32Eqz,
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn ensure_prestart<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let add = private_call(pool, "addWorker", ADD_WORKER, linker)?;
    worker_count(pool, 0, linker, code)?;
    code.push(W::LocalTee(1));
    field(pool, CORE, 0, code);
    code.extend([
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::RefNull(super::super::NULL_REF),
        W::I32Const(1),
        W::Call(add),
        W::Drop,
        W::Else,
        W::LocalGet(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::RefNull(super::super::NULL_REF),
        W::I32Const(0),
        W::Call(add),
        W::Drop,
        W::End,
        W::End,
    ]);
    Ok(vec![ValType::I32])
}

pub(super) fn reject<R: Read + Seek>(
    kind: Kind,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if kind == Discard {
        return Ok(Vec::new());
    }
    if kind == Abort {
        let builder = TextBuilder::start(3, linker, code)?;
        let stringify = linker.call(
            0,
            &MethodRef {
                class: Builtin::String.name().into(),
                name: "valueOf".into(),
                descriptor: "(Ljava/lang/Object;)Ljava/lang/String;".into(),
            },
            false,
        )?;
        for (prefix, local) in [("Task ", 1), (" rejected from ", 2)] {
            builder.append([W::Call(concat::word(prefix, linker))], code);
            builder.append([W::LocalGet(local), W::Call(stringify)], code);
        }
        builder.finish(code);
        code.push(W::LocalSet(4));
        let rejected = linker.exception(Builtin::RejectedExecutionException);
        exceptions::throw_new_with_message(rejected, W::LocalGet(4), code);
        return Ok(vec![PAYLOAD; 2]);
    }
    let pool = linker.classes.load_builtin(builtin(Pool));
    let shutdown = virtual_call(builtin(Pool), "isShutdown", "()Z", linker)?;
    code.extend([
        W::LocalGet(2),
        W::Call(shutdown),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if kind == CallerRuns {
        let runnable = virtual_call(Builtin::Sam(sam::RUNNABLE), "run", "()V", linker)?;
        code.extend([W::LocalGet(1), W::Call(runnable)]);
    } else if kind == DiscardOldest {
        field(pool, QUEUE, 2, code);
        let poll = virtual_call(
            Builtin::Collections(Collections::Queue),
            "poll",
            "()Ljava/lang/Object;",
            linker,
        )?;
        let execute = virtual_call(builtin(Pool), "execute", EXECUTE, linker)?;
        code.extend([
            W::Call(poll),
            W::Drop,
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(execute),
        ]);
    }
    code.push(W::End);
    Ok(Vec::new())
}
