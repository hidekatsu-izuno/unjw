//! Snapshot registrations for delivery. All sends are submitted before their
//! aggregate is awaited. Synchronous failures become failed stages as well.
use super::*;
const ARRAY_LIST: &str = "java/util/ArrayList";
const SINK_API: &str = "jakarta/ws/rs/sse/SseEventSink";
const STAGE: &str = "java/util/concurrent/CompletionStage";
const BI: &str = "java/util/function/BiConsumer";
const HANDLER: &str = "java/util/function/Consumer";
const OBJECTS: &str = "[Ljava/lang/Object;";
const FUTURES: &str = "[Ljava/util/concurrent/CompletableFuture;";

pub(super) fn create<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (list, init) = constructor(id, builtin(ARRAY_LIST), "()V", l)?;
    for _ in 0..3 {
        c.extend([StructNewDefault(list), LocalTee(1), Call(init), LocalGet(1)]);
    }
    c.extend([I32Const(0), StructNew(l.builtin_instance(builtin(FAN)))]);
    Ok(vec![PAYLOAD])
}

// locals 2 sink array, 3 current sink, 4 futures, 5 index, 6 stage,
// 7 throwable, 8 listener snapshot, 9 listener index.
pub(super) fn emit<R: Read + Seek>(
    id: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let close = name == "close";
    field(id, 3, 0, c);
    c.push(If(E));
    if close {
        c.push(Return);
    } else {
        throw(Builtin::IllegalStateException, l, c);
    }
    c.push(End);
    if close {
        store(id, 3, [I32Const(1)], c);
    } else {
        nonnull_with(1, INVALID, l, c);
        if name != "broadcast" {
            let slot = match name {
                "register" => 0,
                "onClose" => 1,
                "onError" => 2,
                _ => anyhow::bail!("unknown SSE broadcaster method {name}"),
            };
            field(id, slot, 0, c);
            c.extend([
                LocalGet(1),
                v(ARRAY_LIST, "add", "(Ljava/lang/Object;)Z", l)?,
                Drop,
            ]);
            return Ok(vec![]);
        }
    }
    let objects = l.classes.load(OBJECTS)?;
    let futures = l.classes.load(FUTURES)?;
    field(id, 0, 0, c);
    c.extend([
        v(ARRAY_LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        LocalSet(2),
    ]);
    if !close {
        c.extend([
            LocalGet(2),
            cast(objects),
            ArrayLen,
            ArrayNewDefault(futures),
            LocalSet(4),
        ]);
    } else if desc == "(Z)V" {
        c.extend([LocalGet(1), If(E)]);
    }
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(5),
        LocalGet(2),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(2),
        cast(objects),
        LocalGet(5),
        ArrayGet(objects),
        LocalSet(3),
    ]);
    if close {
        c.push(Block(E));
        ex::open_catch(c);
        c.extend([LocalGet(3), v(SINK_API, "close", "()V", l)?, Br(2)]);
        ex::close_catch(c);
        c.push(LocalSet(7));
        field(id, 2, 0, c);
        notify(true, l, c)?;
        c.push(End);
        field(id, 1, 0, c);
        notify(false, l, c)?;
    } else {
        c.extend([LocalGet(3), v(SINK_API, "isClosed", "()Z", l)?, If(E)]);
        field(id, 0, 0, c);
        c.extend([
            LocalGet(3),
            v(ARRAY_LIST, "remove", "(Ljava/lang/Object;)Z", l)?,
            Drop,
        ]);
        field(id, 1, 0, c);
        notify(false, l, c)?;
        c.extend([
            NULL,
            Call(static_call(
                id,
                builtin(FUTURE),
                "completedFuture",
                "(Ljava/lang/Object;)Ljava/util/concurrent/CompletableFuture;",
                l,
            )?),
            LocalSet(6),
            Else,
            Block(E),
        ]);
        ex::open_catch(c);
        c.extend([
            LocalGet(3),
            LocalGet(1),
            v(
                SINK_API,
                "send",
                "(Ljakarta/ws/rs/sse/OutboundSseEvent;)Ljava/util/concurrent/CompletionStage;",
                l,
            )?,
            v(
                STAGE,
                "toCompletableFuture",
                "()Ljava/util/concurrent/CompletableFuture;",
                l,
            )?,
            LocalSet(6),
            Br(2),
        ]);
        ex::close_catch(c);
        let (f, init) = constructor(id, builtin(FUTURE), "()V", l)?;
        c.extend([
            LocalSet(7),
            StructNewDefault(f),
            LocalTee(6),
            Call(init),
            LocalGet(6),
            LocalGet(7),
            v(
                FUTURE,
                "completeExceptionally",
                "(Ljava/lang/Throwable;)Z",
                l,
            )?,
            Drop,
            End,
            LocalGet(6),
            LocalGet(3),
        ]);
        field(id, 2, 0, c);
        c.extend([
            StructNew(l.builtin_instance(builtin(OBSERVER))),
            v(
                FUTURE,
                "whenComplete",
                "(Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletableFuture;",
                l,
            )?,
            LocalSet(6),
            End,
            LocalGet(4),
            cast(futures),
            LocalGet(5),
            LocalGet(6),
            ArraySet(futures),
        ]);
    }
    c.extend([
        LocalGet(5),
        I32Const(1),
        I32Add,
        LocalSet(5),
        Br(0),
        End,
        End,
    ]);
    if close {
        if desc == "(Z)V" {
            c.push(End);
        }
        for i in 0..3 {
            store(id, i, [NULL], c);
        }
    } else {
        c.extend([LocalGet(4),Call(static_call(id,builtin(FUTURE),"allOf","([Ljava/util/concurrent/CompletableFuture;)Ljava/util/concurrent/CompletableFuture;",l)?)]);
    }
    let mut locals = vec![PAYLOAD; if desc == "()V" { 4 } else { 3 }];
    locals.extend([ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
    Ok(locals)
}

pub(super) fn observe<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    c.extend([
        LocalGet(2),
        RefIsNull,
        If(E),
        Return,
        End,
        LocalGet(2),
        LocalSet(7),
    ]);
    field(id, 0, 0, c);
    c.push(LocalSet(3));
    field(id, 1, 0, c);
    notify(true, l, c)?;
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

fn notify<R: Read + Seek>(error: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load(OBJECTS)?;
    c.extend([
        v(ARRAY_LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        LocalSet(8),
        I32Const(0),
        LocalSet(9),
        Block(E),
        Loop(E),
        LocalGet(9),
        LocalGet(8),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(8),
        cast(objects),
        LocalGet(9),
        ArrayGet(objects),
        LocalGet(3),
    ]);
    if error {
        c.extend([
            LocalGet(7),
            v(BI, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", l)?,
        ]);
    } else {
        c.push(v(HANDLER, "accept", "(Ljava/lang/Object;)V", l)?);
    }
    c.extend([
        LocalGet(9),
        I32Const(1),
        I32Add,
        LocalSet(9),
        Br(0),
        End,
        End,
    ]);
    Ok(())
}
