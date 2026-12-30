//! Flow publisher. The publisher and its subscriptions share a private monitor.
//! Each subscription has its own FIFO and at most one scheduled delivery task.
use super::{Class, Class::*, future_task, thread_pool};
use crate::wasm::bytecode::{
    Code,
    collections::{self, Class as C},
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    http::Class as Http,
    instant::static_call,
    link::{Linker, NULL_REF},
    sam,
};
use W::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const J: ValType = ValType::I64;
const NULL: W<'static> = RefNull(NULL_REF);
const PUB: Builtin = Builtin::Concurrent(SubmissionPublisher);
const SUB: Builtin = Builtin::Concurrent(PublisherSubscription);
const SINK: Builtin = Builtin::Http(Http::FlowSubscriber);
const TOKEN: Builtin = Builtin::Http(Http::FlowSubscription);
const EXEC: Builtin = Builtin::Sam(sam::EXECUTOR);
const LIST: Builtin = Builtin::Collections(C::ArrayList);
const QUEUE: Builtin = Builtin::Collections(C::ArrayDeque);
const COLL: Builtin = Builtin::Collections(C::Collection);
const FUTURE: Builtin = Builtin::Concurrent(Completable);
const ADD: &str = "(Ljava/lang/Object;)Z";
const VALUE: &str = "(Ljava/lang/Object;)V";
const ERROR_ARG: &str = "(Ljava/lang/Throwable;)V";
const SUBSCRIBE: &str = "(Ljava/util/concurrent/Flow$Subscriber;)V";
const ON_SUB: &str = "(Ljava/util/concurrent/Flow$Subscription;)V";
const LOCK: u32 = 0;
const EXECUTOR: u32 = 1;
const CAP: u32 = 2;
const CLIENTS: u32 = 3;
const CLOSED: u32 = 4;
const ERROR: u32 = 5;
const HANDLER: u32 = 6;
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, I, PAYLOAD, I, PAYLOAD, PAYLOAD];
const OWNER: u32 = 1;
const TARGET: u32 = 2;
const BUFFER: u32 = 3;
const DEMAND: u32 = 4;
const BUSY: u32 = 5;
const STARTED: u32 = 6;
const DONE: u32 = 7;
const FAILURE: u32 = 8;
pub(super) const SUB_FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, J, I, I, I, PAYLOAD];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(u8),
    Read(u32),
    Count(bool),
    Subscribe,
    Find,
    Subscribers,
    Estimate(bool),
    Close(bool),
    Publish(u8),
    Request,
    Cancel,
    Run,
    Consume,
    Receive,
    Next,
    Finish(bool),
}
impl Method {
    runtime_methods! {
       [pub(super) fn] class,name,descriptor=>Self;
       (SubmissionPublisher,"<init>","()V")=>Self::Init(0),
       (SubmissionPublisher,"<init>","(Ljava/util/concurrent/Executor;I)V")=>Self::Init(2),
       (SubmissionPublisher,"<init>","(Ljava/util/concurrent/Executor;ILjava/util/function/BiConsumer;)V")=>Self::Init(3),
       (SubmissionPublisher,"getExecutor","()Ljava/util/concurrent/Executor;")=>Self::Read(EXECUTOR),
       (SubmissionPublisher,"getMaxBufferCapacity","()I")=>Self::Read(CAP),
       (SubmissionPublisher,"getClosedException","()Ljava/lang/Throwable;")=>Self::Read(ERROR),
       (SubmissionPublisher,"isClosed","()Z")=>Self::Read(CLOSED),
       (SubmissionPublisher,"hasSubscribers","()Z")=>Self::Count(true),
       (SubmissionPublisher,"getNumberOfSubscribers","()I")=>Self::Count(false),
       (SubmissionPublisher,"getSubscribers","()Ljava/util/List;")=>Self::Subscribers,
       (SubmissionPublisher,"isSubscribed","(Ljava/util/concurrent/Flow$Subscriber;)Z")=>Self::Find,
       (SubmissionPublisher,"estimateMinimumDemand","()J")=>Self::Estimate(true),
       (SubmissionPublisher,"estimateMaximumLag","()I")=>Self::Estimate(false),
       (SubmissionPublisher,"subscribe",SUBSCRIBE)=>Self::Subscribe,
       (SubmissionPublisher,"close","()V")=>Self::Close(false),
       (SubmissionPublisher,"closeExceptionally",ERROR_ARG)=>Self::Close(true),
       (SubmissionPublisher,"submit","(Ljava/lang/Object;)I")=>Self::Publish(0),
       (SubmissionPublisher,"offer","(Ljava/lang/Object;Ljava/util/function/BiPredicate;)I")=>Self::Publish(1),
       (SubmissionPublisher,"offer","(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;Ljava/util/function/BiPredicate;)I")=>Self::Publish(2),
       (SubmissionPublisher,"consume","(Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletableFuture;")=>Self::Consume,
       (PublisherSubscription,"request","(J)V")=>Self::Request,
       (PublisherSubscription,"cancel","()V")=>Self::Cancel,
       (PublisherSubscription,"run","()V")=>Self::Run,
       (PublisherConsumer,"onSubscribe",ON_SUB)=>Self::Receive,
       (PublisherConsumer,"onNext",VALUE)=>Self::Next,
       (PublisherConsumer,"onError",ERROR_ARG)=>Self::Finish(true),
       (PublisherConsumer,"onComplete","()V")=>Self::Finish(false),
    }
    pub(super) fn lock(self) -> Option<u32> {
        match self {
            Self::Init(_) | Self::Receive | Self::Next | Self::Finish(_) => None,
            _ => Some(LOCK),
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        let p = l.builtin_instance(PUB);
        let s = l.builtin_instance(SUB);
        match self {
            Self::Init(n) => {
                let tmp = u32::from(n) + 1;
                if n != 0 {
                    c.extend([LocalGet(2), I32Const(0), I32LeS, If(E)]);
                    throw(Builtin::IllegalArgumentException, l, c);
                    c.push(End);
                    nonnull(1, l, c);
                }
                put(
                    p,
                    0,
                    LOCK,
                    StructNewDefault(l.builtin_instance(Builtin::Object)),
                    c,
                );
                let executor = if n == 0 {
                    Call(static_call(
                        id,
                        thread_pool::FORK_POOL,
                        "commonPool",
                        "()Ljava/util/concurrent/ForkJoinPool;",
                        l,
                    )?)
                } else {
                    LocalGet(1)
                };
                put(p, 0, EXECUTOR, executor, c);
                if n == 3 {
                    put(p, 0, HANDLER, LocalGet(3), c);
                }
                // Capacity rounds up to the next power of two, capped at 2^30.
                if n == 0 {
                    put(p, 0, CAP, I32Const(256), c);
                } else {
                    c.extend([
                        I32Const(1),
                        LocalSet(tmp + 1),
                        Block(E),
                        Loop(E),
                        LocalGet(tmp + 1),
                        LocalGet(2),
                        I32GeS,
                        BrIf(1),
                        LocalGet(tmp + 1),
                        I32Const(1 << 30),
                        I32Eq,
                        BrIf(1),
                        LocalGet(tmp + 1),
                        I32Const(1),
                        I32Shl,
                        LocalSet(tmp + 1),
                        Br(0),
                        End,
                        End,
                    ]);
                    put(p, 0, CAP, LocalGet(tmp + 1), c);
                }
                make(id, LIST, tmp, l, c)?;
                put(p, 0, CLIENTS, LocalGet(tmp), c);
                return Ok(vec![PAYLOAD, I]);
            }
            Self::Read(slot) => field(p, slot, 0, c),
            Self::Count(any) => {
                field(p, CLIENTS, 0, c);
                c.push(Call(virtual_call(COLL, "size", "()I", l)?));
                if any {
                    c.extend([I32Const(0), I32Ne]);
                }
            }
            Self::Request => {
                field(s, DONE, 0, c);
                c.extend([If(E), Return, End, LocalGet(1), I64Const(0), I64LeS, If(E)]);
                put(
                    s,
                    0,
                    FAILURE,
                    StructNewDefault(l.exception(Builtin::IllegalArgumentException)),
                    c,
                );
                c.push(Else);
                field(s, DEMAND, 0, c);
                c.extend([
                    LocalGet(1),
                    I64Add,
                    LocalTee(1),
                    I64Const(0),
                    I64LtS,
                    If(E),
                    I64Const(i64::MAX),
                    LocalSet(1),
                    End,
                ]);
                put(s, 0, DEMAND, LocalGet(1), c);
                c.push(End);
                dispatch(s, 0, l, c)?;
            }
            Self::Cancel => cancel(s, 0, l, c)?,
            Self::Run => return run(s, l, c),
            Self::Consume => {
                nonnull(1, l, c);
                make(id, FUTURE, 2, l, c)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    NULL,
                    StructNew(l.builtin_instance(Builtin::Concurrent(PublisherConsumer))),
                    Call(virtual_call(PUB, "subscribe", SUBSCRIBE, l)?),
                    LocalGet(2),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Receive => {
                put(id, 0, 2, LocalGet(1), c);
                c.extend([
                    LocalGet(1),
                    I64Const(i64::MAX),
                    Call(virtual_call(TOKEN, "request", "(J)V", l)?),
                ]);
            }
            Self::Next => {
                field(id, 1, 0, c);
                c.extend([Call(virtual_call(FUTURE, "isDone", "()Z", l)?), If(E)]);
                field(id, 2, 0, c);
                c.extend([Call(virtual_call(TOKEN, "cancel", "()V", l)?), Return, End]);
                field(id, 0, 0, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        Builtin::Sam(sam::CONSUMER),
                        "accept",
                        VALUE,
                        l,
                    )?),
                ]);
            }
            Self::Finish(error) => {
                field(id, 1, 0, c);
                let (value, name, desc) = if error {
                    (
                        LocalGet(1),
                        "completeExceptionally",
                        "(Ljava/lang/Throwable;)Z",
                    )
                } else {
                    (NULL, "complete", ADD)
                };
                c.extend([value, Call(virtual_call(FUTURE, name, desc, l)?), Drop]);
            }
            _ => return clients(self, p, s, l, c),
        }
        Ok(vec![])
    }
}
fn put(id: u32, obj: u32, slot: u32, value: W<'static>, c: &mut Code) {
    c.extend([
        LocalGet(obj),
        cast(id),
        value,
        StructSet {
            struct_type_index: id,
            field_index: slot,
        },
    ]);
}
fn make<R: Read + Seek>(
    id: u32,
    kind: Builtin,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (ty, init) = collections::constructor(id, kind, "()V", l)?;
    c.extend([StructNewDefault(ty), LocalTee(tmp), Call(init)]);
    Ok(())
}
fn owner_field<R: Read + Seek>(s: u32, node: u32, slot: u32, l: &mut Linker<R>, c: &mut Code) {
    let p = l.builtin_instance(PUB);
    field(s, OWNER, node, c);
    c.extend([
        cast(p),
        StructGet {
            struct_type_index: p,
            field_index: slot,
        },
    ]);
}
fn dispatch<R: Read + Seek>(s: u32, node: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(s, BUSY, node, c);
    field(s, DONE, node, c);
    c.extend([I32Or, I32Eqz, If(E)]);
    put(s, node, BUSY, I32Const(1), c);
    c.push(Block(E));
    exceptions::open_catch(c);
    owner_field(s, node, EXECUTOR, l, c);
    c.extend([
        LocalGet(node),
        Call(virtual_call(EXEC, "execute", "(Ljava/lang/Runnable;)V", l)?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    cancel(s, node, l, c)?;
    c.extend([Throw(TAG), End, End]);
    Ok(())
}
fn cancel<R: Read + Seek>(s: u32, node: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    put(s, node, DONE, I32Const(1), c);
    owner_field(s, node, CLIENTS, l, c);
    c.extend([
        LocalGet(node),
        Call(virtual_call(COLL, "remove", ADD, l)?),
        Drop,
    ]);
    field(s, BUFFER, node, c);
    c.push(Call(virtual_call(COLL, "clear", "()V", l)?));
    signal(s, node, l, c)
}
fn signal<R: Read + Seek>(s: u32, node: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(s, LOCK, node, c);
    c.push(Call(virtual_call(Builtin::Object, "notifyAll", "()V", l)?));
    Ok(())
}

// Iterate a stable audience so a direct executor can cancel or subscribe from a callback.
fn clients<R: Read + Seek>(
    op: Method,
    p: u32,
    s: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    use Method::*;
    let a = match op {
        Publish(2) => 5,
        Publish(1) => 3,
        Publish(0) | Subscribe | Find | Close(true) => 2,
        _ => 1,
    };
    let node = a + 1;
    let tmp = a + 2;
    let idx = a + 3;
    let result = a + 4;
    let n = a + 5;
    let minimum = a + 6;
    let timeout = a + 7;
    let start = a + 8;
    let left = a + 9;
    let size = virtual_call(COLL, "size", "()I", l)?;
    let add = virtual_call(COLL, "add", ADD, l)?;
    match op {
        Subscribe | Find => nonnull(1, l, c),
        Publish(mode) => {
            nonnull(1, l, c);
            if mode == 2 {
                nonnull(3, l, c);
                c.extend([
                    LocalGet(3),
                    LocalGet(2),
                    Call(virtual_call(
                        Builtin::Concurrent(TimeUnit),
                        "toNanos",
                        "(J)J",
                        l,
                    )?),
                    LocalSet(timeout),
                ]);
            }
            field(p, CLOSED, 0, c);
            c.push(If(E));
            throw(Builtin::IllegalStateException, l, c);
            c.push(End);
            // With no subscribers the lag is zero. Avoid allocating an
            // empty snapshot for every submission after cancellation.
            field(p, CLIENTS, 0, c);
            c.extend([Call(size), I32Eqz, If(E), I32Const(0), Return, End]);
        }
        Close(error) => {
            if error {
                nonnull(1, l, c);
            }
            field(p, CLOSED, 0, c);
            c.extend([If(E), Return, End]);
            if error {
                put(p, 0, ERROR, LocalGet(1), c);
            }
            put(p, 0, CLOSED, I32Const(1), c);
        }
        Subscribers => make(p, LIST, tmp, l, c)?,
        _ => {}
    }
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    field(p, CLIENTS, 0, c);
    c.extend([
        Call(virtual_call(COLL, "toArray", "()[Ljava/lang/Object;", l)?),
        LocalSet(a),
    ]);
    if matches!(op, Close(_)) {
        field(p, CLIENTS, 0, c);
        c.push(Call(virtual_call(COLL, "clear", "()V", l)?));
    }
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(idx),
        LocalGet(a),
        cast(arr),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(a),
        cast(arr),
        LocalGet(idx),
        ArrayGet(arr),
        LocalSet(node),
        LocalGet(idx),
        I32Const(1),
        I32Add,
        LocalSet(idx),
    ]);
    field(s, DONE, node, c);
    c.push(BrIf(0));
    match op {
        Subscribe | Find => {
            c.push(LocalGet(1));
            field(s, TARGET, node, c);
            c.extend([
                Call(virtual_call(Builtin::Object, "equals", ADD, l)?),
                If(E),
            ]);
            if matches!(op, Find) {
                c.push(I32Const(1));
            } else {
                put(
                    s,
                    node,
                    FAILURE,
                    StructNewDefault(l.exception(Builtin::IllegalStateException)),
                    c,
                );
                dispatch(s, node, l, c)?;
            }
            c.extend([Return, End]);
        }
        Subscribers => {
            c.push(LocalGet(tmp));
            field(s, TARGET, node, c);
            c.extend([Call(add), Drop]);
        }
        Close(_) => dispatch(s, node, l, c)?,
        Estimate(demand) => {
            field(s, BUFFER, node, c);
            c.extend([Call(size), LocalSet(n)]);
            if demand {
                field(s, DEMAND, node, c);
                c.extend([
                    LocalGet(n),
                    I64ExtendI32U,
                    I64Sub,
                    LocalTee(left),
                    LocalGet(minimum),
                    I64LtS,
                    LocalGet(idx),
                    I32Const(1),
                    I32Eq,
                    I32Or,
                    If(E),
                    LocalGet(left),
                    LocalSet(minimum),
                    End,
                ]);
            } else {
                max_lag(n, result, c);
            }
        }
        Publish(mode) => {
            if mode == 2 {
                future_task::clock(l, c);
                c.push(LocalSet(start));
            }
            // A full queue permits one retry after the drop handler returns true.
            c.extend([I32Const(0), LocalSet(n), Block(E), Loop(E)]);
            field(s, DONE, node, c);
            c.push(BrIf(2));
            field(s, BUFFER, node, c);
            c.push(Call(size));
            field(p, CAP, 0, c);
            c.extend([I32LtU, BrIf(1)]);
            if mode == 0 {
                field(p, LOCK, 0, c);
                c.extend([
                    Call(virtual_call(Builtin::Object, "wait", "()V", l)?),
                    Br(0),
                ]);
            } else {
                let pred = if mode == 2 { 4 } else { 2 };
                if mode == 2 {
                    c.push(LocalGet(timeout));
                    future_task::clock(l, c);
                    c.extend([
                        LocalGet(start),
                        I64Sub,
                        I64Sub,
                        LocalTee(left),
                        I64Const(0),
                        I64GtS,
                        If(E),
                    ]);
                    field(p, LOCK, 0, c);
                    c.extend([
                        LocalGet(left),
                        I64Const(1_000_000),
                        I64DivU,
                        LocalGet(left),
                        I64Const(1_000_000),
                        I64RemU,
                        I32WrapI64,
                        Call(virtual_call(Builtin::Object, "wait", "(JI)V", l)?),
                        Br(1),
                        End,
                    ]);
                }
                let predicate = Builtin::Sam(
                    sam::Sam::by_name("java/util/function/BiPredicate").expect("BiPredicate"),
                );
                c.extend([
                    LocalGet(n),
                    LocalGet(pred),
                    RefIsNull,
                    I32Or,
                    I32Eqz,
                    If(E),
                    I32Const(1),
                    LocalSet(n),
                    LocalGet(pred),
                ]);
                field(s, TARGET, node, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        predicate,
                        "test",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                        l,
                    )?),
                    BrIf(1),
                    End,
                    LocalGet(result),
                    I32Const(0),
                    I32GeS,
                    If(E),
                    I32Const(0),
                    LocalSet(result),
                    End,
                    LocalGet(result),
                    I32Const(1),
                    I32Sub,
                    LocalSet(result),
                    Br(2),
                ]);
            }
            c.extend([End, End]);
            field(s, BUFFER, node, c);
            c.extend([LocalGet(1), Call(add), Drop]);
            field(s, BUFFER, node, c);
            c.extend([
                Call(size),
                LocalSet(n),
                LocalGet(result),
                I32Const(0),
                I32GeS,
                If(E),
            ]);
            max_lag(n, result, c);
            c.push(End);
            field(s, DEMAND, node, c);
            c.extend([I64Const(0), I64GtS, If(E)]);
            dispatch(s, node, l, c)?;
            c.push(End);
        }
        _ => unreachable!(),
    }
    c.extend([Br(0), End, End]);
    match op {
        Subscribe => {
            make(p, QUEUE, tmp, l, c)?;
            field(p, LOCK, 0, c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(tmp),
                I64Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                NULL,
                StructNew(s),
                LocalSet(node),
            ]);
            field(p, CLOSED, 0, c);
            c.extend([I32Eqz, If(E)]);
            field(p, CLIENTS, 0, c);
            c.extend([LocalGet(node), Call(add), Drop, End]);
            dispatch(s, node, l, c)?;
        }
        Find => c.push(I32Const(0)),
        Subscribers => c.push(LocalGet(tmp)),
        Estimate(true) => c.push(LocalGet(minimum)),
        Estimate(false) | Publish(_) => c.push(LocalGet(result)),
        Close(_) => {}
        _ => unreachable!(),
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, J, J, J, J])
}
fn max_lag(n: u32, result: u32, c: &mut Code) {
    c.extend([
        LocalGet(n),
        LocalGet(result),
        I32GtS,
        If(E),
        LocalGet(n),
        LocalSet(result),
        End,
    ]);
}

// A reentrant request just increases demand; the active task keeps draining.
// Normal close waits for buffered values, exceptional close discards them.
fn run<R: Read + Seek>(s: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    const ITEM: u32 = 1;
    const ERR: u32 = 2;
    const NEXT: u32 = 3;
    c.push(Block(E));
    exceptions::open_catch(c);
    field(s, DONE, 0, c);
    c.extend([If(E), Return, End]);
    field(s, STARTED, 0, c);
    c.extend([I32Eqz, If(E)]);
    put(s, 0, STARTED, I32Const(1), c);
    field(s, TARGET, 0, c);
    c.extend([
        LocalGet(0),
        Call(virtual_call(SINK, "onSubscribe", ON_SUB, l)?),
        End,
        Block(E),
        Loop(E),
    ]);
    field(s, DONE, 0, c);
    c.extend([If(E), Return, End]);
    field(s, FAILURE, 0, c);
    c.extend([LocalTee(ERR), RefIsNull, I32Eqz, BrIf(1)]);
    owner_field(s, 0, ERROR, l, c);
    c.extend([LocalTee(ERR), RefIsNull, I32Eqz, BrIf(1)]);
    field(s, BUFFER, 0, c);
    c.extend([Call(virtual_call(COLL, "isEmpty", "()Z", l)?), If(E)]);
    owner_field(s, 0, CLOSED, l, c);
    c.extend([BrIf(2), Else]);
    field(s, DEMAND, 0, c);
    c.extend([I64Const(0), I64GtS, If(E)]);
    field(s, BUFFER, 0, c);
    c.extend([
        Call(virtual_call(QUEUE, "poll", "()Ljava/lang/Object;", l)?),
        LocalSet(ITEM),
    ]);
    c.extend([LocalGet(0), cast(s)]);
    field(s, DEMAND, 0, c);
    c.extend([
        I64Const(1),
        I64Sub,
        StructSet {
            struct_type_index: s,
            field_index: DEMAND,
        },
    ]);
    signal(s, 0, l, c)?;
    c.extend([I32Const(1), LocalSet(NEXT)]);
    field(s, TARGET, 0, c);
    c.extend([
        LocalGet(ITEM),
        Call(virtual_call(SINK, "onNext", VALUE, l)?),
        I32Const(0),
        LocalSet(NEXT),
        Br(2),
        End,
        End,
    ]);
    put(s, 0, BUSY, I32Const(0), c);
    c.extend([Return, End, End, Br(2)]);
    exceptions::close_catch(c);
    c.extend([LocalSet(ERR), LocalGet(NEXT), If(E)]);
    owner_field(s, 0, HANDLER, l, c);
    c.extend([LocalTee(ITEM), RefIsNull, I32Eqz, If(E), Block(E)]);
    exceptions::open_catch(c);
    c.push(LocalGet(ITEM));
    field(s, TARGET, 0, c);
    c.extend([
        LocalGet(ERR),
        Call(virtual_call(
            Builtin::Sam(sam::BI_CONSUMER),
            "accept",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([Drop, End, End, End, End]);
    cancel(s, 0, l, c)?;
    exceptions::open_catch(c);
    c.extend([LocalGet(ERR), RefIsNull, If(E)]);
    field(s, TARGET, 0, c);
    c.extend([Call(virtual_call(SINK, "onComplete", "()V", l)?), Else]);
    field(s, TARGET, 0, c);
    c.extend([
        LocalGet(ERR),
        Call(virtual_call(SINK, "onError", ERROR_ARG, l)?),
        End,
        Return,
    ]);
    exceptions::close_catch(c);
    c.push(Drop);
    Ok(vec![PAYLOAD, PAYLOAD, I])
}
