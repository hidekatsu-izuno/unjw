//! Pool sizing and queue maintenance.

use super::*;
use crate::wasm::bytecode::{builder::TextBuilder, concat, link::NULL_REF};

const ITERATOR: Builtin = Builtin::Collections(Collections::Iterator);
const FUTURE: Builtin = Builtin::Concurrent(Class::Future);

pub(super) fn prestart<R: Read + Seek>(
    pool: u32,
    all: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let add = private_call(pool, "addWorker", ADD_WORKER, linker)?;
    if all {
        code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(0),
        W::RefNull(NULL_REF),
        W::I32Const(1),
        W::Call(add),
    ]);
    if all {
        code.extend([
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(1),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(1),
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(1),
        ]);
        Ok(vec![ValType::I32])
    } else {
        Ok(Vec::new())
    }
}

pub(super) fn resize<R: Read + Seek>(
    pool: u32,
    core: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const DELTA: u32 = 2;
    const QUEUED: u32 = 5;
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        if core { W::I32LtS } else { W::I32LeS },
    ]);
    reject_invalid(if core { NEGATIVE_CORE } else { INVALID_MAX }, linker, code);
    if !core || linker.classes.target_release() >= 11 {
        code.push(W::LocalGet(1));
        field(pool, if core { MAXIMUM } else { CORE }, 0, code);
        code.push(if core { W::I32GtS } else { W::I32LtS });
        let message = if core { "corePoolSize must be less than or equal to maximumPoolSize" } else { SMALL_MAX };
        reject_invalid(message, linker, code);
    }
    if core {
        code.push(W::LocalGet(1));
        field(pool, CORE, 0, code);
        code.extend([W::I32Sub, W::LocalSet(DELTA)]);
    }
    store(
        pool,
        0,
        if core { CORE } else { MAXIMUM },
        W::LocalGet(1),
        code,
    );
    worker_count(pool, 0, linker, code)?;
    code.extend([W::LocalGet(1), W::I32GtS, W::If(BlockType::Empty)]);
    super::lifecycle::interrupt_workers(pool, false, 3, linker, code)?;
    if core {
        let count = virtual_call(COLLECTION, "size", "()I", linker)?;
        let empty = virtual_call(COLLECTION, "isEmpty", "()Z", linker)?;
        let add = private_call(pool, "addWorker", ADD_WORKER, linker)?;
        code.extend([
            W::Else,
            W::LocalGet(DELTA),
            W::I32Const(0),
            W::I32GtS,
            W::If(BlockType::Empty),
        ]);
        field(pool, QUEUE, 0, code);
        code.extend([
            W::Call(count),
            W::LocalSet(QUEUED),
            W::LocalGet(QUEUED),
            W::LocalGet(DELTA),
            W::LocalGet(QUEUED),
            W::LocalGet(DELTA),
            W::I32LtS,
            W::Select,
            W::LocalSet(DELTA),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(DELTA),
            W::I32Eqz,
            W::BrIf(1),
        ]);
        field(pool, QUEUE, 0, code);
        code.extend([
            W::Call(empty),
            W::BrIf(1),
            W::LocalGet(0),
            W::RefNull(NULL_REF),
            W::I32Const(1),
            W::Call(add),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(DELTA),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(DELTA),
            W::Br(0),
            W::End,
            W::End,
            W::End,
        ]);
    }
    code.push(W::End);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn remove<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let remove = virtual_call(COLLECTION, "remove", "(Ljava/lang/Object;)Z", linker)?;
    let terminate = private_call(pool, "tryTerminate", "()V", linker)?;
    field(pool, QUEUE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(remove),
        W::LocalSet(2),
        W::LocalGet(0),
        W::Call(terminate),
        W::LocalGet(2),
    ]);
    Ok(vec![ValType::I32])
}

pub(super) fn purge<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iter = virtual_call(COLLECTION, "iterator", "()Ljava/util/Iterator;", linker)?;
    let more = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", "()Ljava/lang/Object;", linker)?;
    let remove = virtual_call(COLLECTION, "remove", "(Ljava/lang/Object;)Z", linker)?;
    let cancelled = virtual_call(FUTURE, "isCancelled", "()Z", linker)?;
    let terminate = private_call(pool, "tryTerminate", "()V", linker)?;
    let future = linker.classes.load_builtin(FUTURE);
    let (copy, init) = construct(pool, ARRAY_LIST, "(Ljava/util/Collection;)V", linker)?;
    code.extend([W::StructNewDefault(copy), W::LocalTee(1)]);
    field(pool, QUEUE, 0, code);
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
        W::LocalSet(2),
        W::LocalGet(2),
    ]);
    linker.type_test(future, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(cancelled),
        W::If(BlockType::Empty),
    ]);
    field(pool, QUEUE, 0, code);
    code.extend([
        W::LocalGet(2),
        W::Call(remove),
        W::Drop,
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::Call(terminate),
    ]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn task_count<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(pool, COMPLETED, 0, code);
    field(pool, ACTIVE, 0, code);
    code.extend([W::I64ExtendI32U, W::I64Add]);
    field(pool, QUEUE, 0, code);
    code.extend([
        W::Call(virtual_call(COLLECTION, "size", "()I", linker)?),
        W::I64ExtendI32U,
        W::I64Add,
    ]);
    Ok(Vec::new())
}

pub(super) fn text<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let builder = TextBuilder::start(1, linker, code)?;
    let base = linker
        .special_call(
            pool,
            &MethodRef {
                class: Builtin::Object.name().into(),
                name: "toString".into(),
                descriptor: "()Ljava/lang/String;".into(),
            },
            false,
        )?
        .0;
    builder.append([W::LocalGet(0), W::Call(base)], code);
    builder.append([W::Call(concat::word("[", linker))], code);
    let mut state = Vec::new();
    field(pool, STATE, 0, &mut state);
    state.extend([
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("Running", linker)),
        W::Else,
    ]);
    field(pool, STATE, 0, &mut state);
    state.extend([
        W::I32Const(TERMINATED),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("Terminated", linker)),
        W::Else,
        W::Call(concat::word("Shutting down", linker)),
        W::End,
        W::End,
    ]);
    builder.append(state, code);
    let int = decimal(linker, false)?;
    let long = decimal(linker, true)?;
    for (prefix, property) in [
        (", pool size = ", WORKERS),
        (", active threads = ", ACTIVE),
        (", queued tasks = ", QUEUE),
        (", completed tasks = ", COMPLETED),
    ] {
        let mut value = Vec::new();
        if property == WORKERS {
            worker_count(pool, 0, linker, &mut value)?;
        } else if property == QUEUE {
            field(pool, QUEUE, 0, &mut value);
            value.push(W::Call(virtual_call(COLLECTION, "size", "()I", linker)?));
        } else {
            field(pool, property, 0, &mut value);
        }
        value.push(W::Call(if property == COMPLETED { long } else { int }));
        builder.append([W::Call(concat::word(prefix, linker))], code);
        builder.append(value, code);
    }
    builder.append([W::Call(concat::word("]", linker))], code);
    builder.finish(code);
    Ok(vec![PAYLOAD])
}

pub(super) fn decimal<R: Read + Seek>(linker: &mut Linker<R>, long: bool) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: "java/lang/String".into(),
            name: "valueOf".into(),
            descriptor: if long {
                "(J)Ljava/lang/String;"
            } else {
                "(I)Ljava/lang/String;"
            }
            .into(),
        },
        false,
    )
}
