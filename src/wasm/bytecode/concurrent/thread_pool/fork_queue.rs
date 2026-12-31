//! Pool submissions shared by executor workers and local fork/join helpers.
//! The submitting thread identifies the local stack within a pool. Removing
//! a submission clears the task before running guest code, so the executor
//! safely skips an item already claimed by helpComplete or tryUnfork.

use super::fork_join::{ASYNC, HEAD, QUIESCING, TAIL, THREAD_POOL};
use super::*;
use crate::java::classfile::FINAL;
use crate::wasm::bytecode::{Body, Value, exceptions, instant::static_call, link::NULL_REF};

const TASK: u32 = 0;
const OWNER: u32 = 1;
const SUBMITTER: u32 = 2;
const OLDER: u32 = 3;
const NEWER: u32 = 4;
// Worker endpoints point into the pool's existing list. This avoids two
// extra links on every submission and retains the pool-wide drain order.
const LOCAL_HEAD: u32 = THREAD_POOL + 2;
const LOCAL_TAIL: u32 = THREAD_POOL + 3;
pub(super) const LOCAL_COUNT: u32 = THREAD_POOL + 4;
const CURRENT_STEAL: u32 = THREAD_POOL + 5;
const DELEGATE: u32 = 0;
const NEXT_TASK: &str = "()Ljava/util/concurrent/ForkJoinTask;";
const POOL_TYPE: &str = "()Ljava/util/concurrent/ForkJoinPool;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Method {
    Run,
    Help,
    Unfork,
    Count,
    Peek,
    PollLocal,
    Poll,
    WorkerSubmission,
    IsQuiescent,
    AwaitQuiescence,
    HelpQuiesce,
    Pool(PoolOperation),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum PoolOperation {
    Tasks,
    Submissions,
    HasSubmissions,
    PollSubmission,
    Drain,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Pool(ForkPool), "isQuiescent", "()Z") => Self::IsQuiescent,
        (Class::Pool(ForkPool), "awaitQuiescence", WAIT) => Self::AwaitQuiescence,
        (Class::Pool(ForkTask), "helpQuiesce", "()V") => Self::HelpQuiesce,
        (Class::Pool(ForkPool), "getQueuedTaskCount", "()J") => Self::Pool(PoolOperation::Tasks),
        (Class::Pool(ForkPool), "getQueuedSubmissionCount", "()I") => Self::Pool(PoolOperation::Submissions),
        (Class::Pool(ForkPool), "hasQueuedSubmissions", "()Z") => Self::Pool(PoolOperation::HasSubmissions),
        (Class::Pool(ForkPool), "pollSubmission", NEXT_TASK) => Self::Pool(PoolOperation::PollSubmission),
        (Class::Pool(ForkPool), "drainTasksTo", "(Ljava/util/Collection;)I") => Self::Pool(PoolOperation::Drain),
        (Class::Pool(ForkTask), "pollSubmission", NEXT_TASK) => Self::WorkerSubmission,
        (Class::Pool(ForkSubmission), "run", "()V") => Self::Run,
        (Class::Pool(CountedCompleter), "helpComplete", "(I)V") => Self::Help,
        (Class::Pool(ForkTask), "tryUnfork", "()Z") => Self::Unfork,
        (Class::Pool(ForkTask), "peekNextLocalTask", NEXT_TASK) => Self::Peek,
        (Class::Pool(ForkTask), "pollNextLocalTask", NEXT_TASK) => Self::PollLocal,
        (Class::Pool(ForkTask), "pollTask", NEXT_TASK) => Self::Poll,
        (Class::Pool(ForkTask), "getQueuedTaskCount", "()I") => Self::Count,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Run | Self::Unfork => PUBLIC,
            Self::Help => PUBLIC | FINAL,
            Self::Count | Self::HelpQuiesce => PUBLIC | STATIC,
            Self::IsQuiescent | Self::AwaitQuiescence => PUBLIC,
            Self::Pool(PoolOperation::PollSubmission | PoolOperation::Drain) => PROTECTED,
            Self::Pool(_) => PUBLIC,
            Self::WorkerSubmission | Self::Peek | Self::PollLocal | Self::Poll => {
                PROTECTED | STATIC
            }
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let pool = linker.classes.load_builtin(FORK_POOL);
        if matches!(self, Self::IsQuiescent) {
            idle(pool, linker, code);
            return Ok(Vec::new());
        }
        if matches!(self, Self::AwaitQuiescence | Self::HelpQuiesce) {
            return quiesce(pool, matches!(self, Self::AwaitQuiescence), linker, code);
        }
        if let Self::Pool(operation) = self {
            return operation.emit(pool, linker, code);
        }
        if matches!(self, Self::WorkerSubmission) {
            code.extend([
                W::Call(static_call(
                    class,
                    builtin(ForkTask),
                    "getPool",
                    POOL_TYPE,
                    linker,
                )?),
                W::LocalTee(0),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
                W::LocalGet(0),
                W::Call(fork_task::protected(
                    pool,
                    FORK_POOL,
                    "pollSubmission",
                    NEXT_TASK,
                    linker,
                )?),
                W::End,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        if matches!(self, Self::Run) {
            field(class, TASK, 0, code);
            code.extend([
                W::LocalTee(1),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
            ]);
            field(class, SUBMITTER, 0, code);
            code.extend([
                W::Call(linker.current_thread()),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            let legacy = linker.classes.target_release() == 8;
            let worker = linker.classes.load_builtin(builtin(ForkThread));
            if legacy {
                code.extend([
                    W::Call(linker.current_thread()),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(worker)),
                    W::If(BlockType::Empty),
                    W::Call(linker.current_thread()),
                    W::LocalSet(2),
                ]);
                store(worker, 2, CURRENT_STEAL, W::LocalGet(1), code);
                code.push(W::End);
            }
            field(class, OWNER, 0, code);
            code.push(cast(pool));
            field(class, OWNER, 0, code);
            code.extend([
                cast(pool),
                W::StructGet {
                    struct_type_index: pool,
                    field_index: fork_join::STEALS,
                },
                W::I64Const(1),
                W::I64Add,
                W::StructSet {
                    struct_type_index: pool,
                    field_index: fork_join::STEALS,
                },
                W::End,
            ]);
            code.extend([W::LocalGet(0), W::Call(linker.unlink_fork())]);
            code.extend([
                W::LocalGet(1),
                W::StructNew(linker.builtin_instance(builtin(TaskComputation))),
                W::Call(virtual_call(
                    Builtin::Sam(sam::RUNNABLE),
                    "run",
                    "()V",
                    linker,
                )?),
            ]);
            if legacy {
                code.extend([
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                store(worker, 2, CURRENT_STEAL, W::RefNull(NULL_REF), code);
                code.push(W::End);
                return Ok(vec![PAYLOAD; 2]);
            }
            return Ok(vec![PAYLOAD]);
        }

        const POOL: u32 = 2;
        const THREAD: u32 = 3;
        const NODE: u32 = 4;
        const CANDIDATE: u32 = 5;
        const TEMP: u32 = 6;
        const COUNT: u32 = 8;
        let first = match self {
            Self::Count | Self::Peek | Self::PollLocal | Self::Poll => 0,
            Self::Unfork => 1,
            _ => 2,
        };
        let mut locals = vec![PAYLOAD; 8 - first];
        locals.push(ValType::I32);

        let node = linker.classes.load_builtin(builtin(ForkSubmission));
        let current = static_call(class, builtin(ForkTask), "getPool", POOL_TYPE, linker)?;
        let common = linker.common_fork_pool(pool);
        code.extend([
            W::Call(current),
            W::LocalTee(POOL),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        // Only workers may remove tasks. An external caller can still
        // inspect its common-pool submission queue.
        if matches!(self, Self::PollLocal | Self::Poll) {
            code.extend([W::RefNull(NULL_REF), W::Return]);
        }
        code.extend([
            W::GlobalGet(common),
            W::LocalSet(POOL),
            W::End,
            W::Call(linker.current_thread()),
            W::LocalSet(THREAD),
            W::Block(BlockType::Empty),
            W::LocalGet(POOL),
            W::RefIsNull,
            W::BrIf(0),
        ]);
        if matches!(self, Self::Help) {
            code.extend([
                W::Loop(BlockType::Empty),
                W::LocalGet(1),
                W::I32Const(0),
                W::I32LeS,
                W::BrIf(1),
                W::LocalGet(0),
                W::Call(virtual_call(builtin(ForkTask), "isDone", "()Z", linker)?),
                W::BrIf(1),
            ]);
        }

        let worker = linker.classes.load_builtin(builtin(ForkThread));
        code.extend([
            W::LocalGet(THREAD),
            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(worker)),
            W::If(BlockType::Empty),
        ]);
        if matches!(self, Self::Count) {
            field(worker, LOCAL_COUNT, THREAD, code);
            code.push(W::Return);
        } else {
            field(worker, LOCAL_HEAD, THREAD, code);
            code.push(W::LocalSet(NODE));
            if matches!(self, Self::Peek | Self::PollLocal | Self::Poll) {
                field(pool, ASYNC, POOL, code);
                code.push(W::If(BlockType::Empty));
                field(worker, LOCAL_TAIL, THREAD, code);
                code.extend([W::LocalSet(NODE), W::End]);
                if matches!(self, Self::Poll) {
                    // With no local tasks the pool tail is the oldest foreign task.
                    code.extend([W::LocalGet(NODE), W::RefIsNull, W::If(BlockType::Empty)]);
                    field(pool, TAIL, POOL, code);
                    code.extend([W::LocalSet(NODE), W::End]);
                }
            }
        }
        if !matches!(self, Self::PollLocal | Self::Poll) {
            // Non-workers have no local fields. They may inspect their own
            // external submissions to the common pool.
            code.push(W::Else);
            field(pool, HEAD, POOL, code);
            code.extend([
                W::LocalSet(NODE),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(NODE),
                W::RefIsNull,
                W::BrIf(1),
            ]);
            field(node, SUBMITTER, NODE, code);
            code.extend([W::LocalGet(THREAD), W::RefEq]);
            if matches!(self, Self::Count) {
                code.extend([W::LocalGet(COUNT), W::I32Add, W::LocalSet(COUNT)]);
            } else {
                code.push(W::BrIf(1));
            }
            field(node, OLDER, NODE, code);
            code.extend([W::LocalSet(NODE), W::Br(0), W::End, W::End]);
        }
        code.push(W::End);
        if matches!(self, Self::Peek | Self::PollLocal | Self::Poll) {
            code.extend([W::LocalGet(NODE), W::RefIsNull, W::BrIf(0)]);
            field(node, TASK, NODE, code);
            if !matches!(self, Self::Peek) {
                code.extend([W::LocalGet(NODE), W::Call(linker.unlink_fork())]);
            }
            code.extend([W::Return, W::End, W::RefNull(NULL_REF)]);
            return Ok(locals);
        }
        match self {
            Self::IsQuiescent
            | Self::AwaitQuiescence
            | Self::HelpQuiesce
            | Self::Run
            | Self::Peek
            | Self::PollLocal
            | Self::Poll
            | Self::WorkerSubmission
            | Self::Pool(_) => unreachable!(),
            Self::Count => code.extend([W::End, W::LocalGet(COUNT)]),
            Self::Unfork => {
                code.extend([W::LocalGet(NODE), W::RefIsNull, W::BrIf(0)]);
                field(node, TASK, NODE, code);
                code.extend([W::LocalGet(0), W::RefEq, W::I32Eqz, W::BrIf(0)]);
                code.extend([W::LocalGet(NODE), W::Call(linker.unlink_fork())]);
                code.extend([W::I32Const(1), W::Return, W::End, W::I32Const(0)]);
            }
            Self::Help => {
                let counted = linker.classes.load_builtin(builtin(CountedCompleter));
                code.extend([W::LocalGet(NODE), W::RefIsNull, W::BrIf(1)]);
                let eligible = |code: &mut Vec<W<'static>>| {
                    field(node, TASK, NODE, code);
                    code.extend([
                        W::LocalTee(CANDIDATE),
                        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(counted)),
                        W::If(BlockType::Result(ValType::I32)),
                        W::Block(BlockType::Result(ValType::I32)),
                        W::Loop(BlockType::Empty),
                        W::I32Const(1),
                        W::LocalGet(CANDIDATE),
                        W::LocalGet(0),
                        W::RefEq,
                        W::BrIf(1),
                        W::Drop,
                    ]);
                    field(counted, counted::PARENT, CANDIDATE, code);
                    code.extend([
                        W::LocalTee(CANDIDATE),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::BrIf(0),
                        W::End,
                        W::I32Const(0),
                        W::End,
                        W::Else,
                        W::I32Const(0),
                        W::End,
                    ]);
                };
                eligible(code);
                if linker.classes.target_release() == 8 {
                    // Java 8 also polls the oldest local task when an
                    // unrelated task at the top prevents a pop.
                    code.extend([
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(1),
                        W::Else,
                        W::LocalGet(NODE),
                        W::LocalSet(TEMP),
                        W::Block(BlockType::Empty),
                        W::Loop(BlockType::Empty),
                    ]);
                    field(node, OLDER, TEMP, code);
                    code.extend([W::LocalTee(TEMP), W::RefIsNull, W::BrIf(1)]);
                    field(node, SUBMITTER, TEMP, code);
                    code.extend([
                        W::LocalGet(THREAD),
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::LocalGet(TEMP),
                        W::LocalSet(NODE),
                        W::End,
                        W::Br(0),
                        W::End,
                        W::End,
                    ]);
                    eligible(code);
                    code.push(W::End);
                }
                code.extend([
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(NODE),
                    W::Call(virtual_call(
                        Builtin::Sam(sam::RUNNABLE),
                        "run",
                        "()V",
                        linker,
                    )?),
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::I32Sub,
                    W::LocalSet(1),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
        }
        Ok(locals)
    }
}

// shutdownNow drains executor wrappers, but the caller holds the original
// tasks. Unlink each submission before invoking potentially reentrant cancel.
// A failing override must not prevent cancellation of the remaining tasks.
pub(super) fn cancel_pending<R: Read + Seek>(
    pool: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let node = linker.classes.load_builtin(builtin(ForkSubmission));
    let cancel = virtual_call(builtin(ForkTask), "cancel", "(Z)Z", linker)?;
    let interrupt = matches!(linker.classes.target_release(), 17 | 21);
    // Java 8 cancels the worker's current stolen task too. Later releases
    // interrupt it and let the callable report its own outcome.
    if linker.classes.target_release() == 8 {
        let delegate = linker.classes.load_builtin(builtin(Pool));
        let worker = linker.classes.load_builtin(builtin(Worker));
        let thread = linker.classes.load_builtin(builtin(ForkThread));
        let iterator = Builtin::Collections(Collections::Iterator);
        field(pool, DELEGATE, 0, code);
        code.push(W::LocalSet(2));
        field(delegate, WORKERS, 2, code);
        code.extend([
            W::Call(virtual_call(
                COLLECTION,
                "iterator",
                "()Ljava/util/Iterator;",
                linker,
            )?),
            W::LocalSet(2),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(2),
            W::Call(virtual_call(iterator, "hasNext", "()Z", linker)?),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(2),
            W::Call(virtual_call(
                iterator,
                "next",
                "()Ljava/lang/Object;",
                linker,
            )?),
            W::LocalSet(1),
        ]);
        field(worker, THREAD, 1, code);
        code.push(W::LocalSet(1));
        field(thread, CURRENT_STEAL, 1, code);
        code.extend([W::LocalSet(3), W::LocalGet(3), W::RefIsNull, W::BrIf(0)]);
        store(thread, 1, CURRENT_STEAL, W::RefNull(NULL_REF), code);
        cancel_and_continue(cancel, 3, false, code);
        code.extend([W::End, W::End]);
    }
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    field(pool, TAIL, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::BrIf(1)]);
    field(node, TASK, 1, code);
    code.extend([
        W::LocalGet(1),
        W::Call(linker.unlink_fork()),
        W::LocalSet(1),
    ]);
    cancel_and_continue(cancel, 1, interrupt, code);
    code.extend([W::End, W::End]);
    Ok(())
}

fn cancel_and_continue(cancel: u32, task: u32, interrupt: bool, code: &mut Vec<W<'static>>) {
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(task),
        W::I32Const(i32::from(interrupt)),
        W::Call(cancel),
        W::Drop,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::Drop, W::Br(0)]);
}

// Unlike tryUnfork, a wait can claim its target below newer submissions.
// Use the existing submission runner so unlink, completion and exception
// handling are identical to a normally dequeued task.
pub(super) fn help_target<R: Read + Seek>(
    thread: u32,
    item: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let worker = linker.classes.load_builtin(builtin(ForkThread));
    let node = linker.classes.load_builtin(builtin(ForkSubmission));
    let run = virtual_call(Builtin::Sam(sam::RUNNABLE), "run", "()V", linker)?;
    code.extend([
        W::Call(linker.current_thread()),
        W::LocalTee(thread),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(worker)),
        W::If(BlockType::Empty),
    ]);
    field(worker, LOCAL_HEAD, thread, code);
    code.extend([
        W::LocalSet(item),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(item),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(node, TASK, item, code);
    code.extend([W::LocalGet(0), W::RefEq, W::If(BlockType::Empty)]);
    field(node, SUBMITTER, item, code);
    code.extend([
        W::LocalGet(thread),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(item),
        W::Call(run),
        W::Br(3),
        W::End,
        W::End,
    ]);
    field(worker, LOCAL_TAIL, thread, code);
    code.extend([W::LocalGet(item), W::RefEq, W::BrIf(1)]);
    field(node, OLDER, item, code);
    code.extend([W::LocalSet(item), W::Br(0), W::End, W::End, W::End]);
    Ok(())
}

pub(super) fn enqueue<R: Read + Seek>(
    pool: u32,
    external: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const NODE: u32 = 2;
    const OLD: u32 = 3;
    const ERROR: u32 = 4;
    let node = linker.builtin_instance(builtin(ForkSubmission));
    code.extend([
        W::LocalGet(1),
        W::LocalGet(0),
        if external {
            W::RefNull(NULL_REF)
        } else {
            W::Call(linker.current_thread())
        },
    ]);
    field(pool, HEAD, 0, code);
    code.extend([
        W::LocalTee(OLD),
        W::RefNull(NULL_REF),
        W::StructNew(node),
        W::LocalSet(NODE),
        W::LocalGet(OLD),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    store(node, OLD, NEWER, W::LocalGet(NODE), code);
    code.push(W::Else);
    store(pool, 0, TAIL, W::LocalGet(NODE), code);
    code.push(W::End);
    store(pool, 0, HEAD, W::LocalGet(NODE), code);

    let worker = linker.classes.load_builtin(builtin(ForkThread));
    field(node, SUBMITTER, NODE, code);
    code.push(W::LocalSet(OLD));
    local_worker(worker, OLD, 0, code);
    code.push(W::If(BlockType::Empty));
    field(worker, LOCAL_COUNT, OLD, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    store(worker, OLD, LOCAL_TAIL, W::LocalGet(NODE), code);
    code.push(W::End);
    store(worker, OLD, LOCAL_HEAD, W::LocalGet(NODE), code);
    change_count(worker, OLD, 1, code);
    code.push(W::End);

    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    field(pool, DELEGATE, 0, code);
    code.extend([
        W::LocalGet(NODE),
        W::Call(virtual_call(builtin(Pool), "execute", EXECUTE, linker)?),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(ERROR));
    field(node, TASK, NODE, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend([
        W::LocalGet(NODE),
        W::Call(linker.unlink_fork()),
        W::End,
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

fn local_worker(worker: u32, thread: u32, owner: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(thread),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(worker)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(worker, THREAD_POOL, thread, code);
    code.extend([
        W::LocalGet(owner),
        W::RefEq,
        W::Else,
        W::I32Const(0),
        W::End,
    ]);
}

fn change_count(worker: u32, thread: u32, delta: i32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(thread), cast(worker)]);
    field(worker, LOCAL_COUNT, thread, code);
    code.extend([
        W::I32Const(delta),
        W::I32Add,
        W::StructSet {
            struct_type_index: worker,
            field_index: LOCAL_COUNT,
        },
    ]);
}

// All ways of claiming, draining or rejecting a node go through this helper.
pub(in crate::wasm::bytecode) fn unlink<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> (crate::wasm::bytecode::Signature, Body) {
    let node = linker.classes.load_builtin(builtin(ForkSubmission));
    let pool = linker.classes.load_builtin(FORK_POOL);
    let worker = linker.classes.load_builtin(builtin(ForkThread));
    let (item, owner, thread, scratch) = (0, 1, 2, 3);
    let mut body = Vec::new();
    let code = &mut body;
    field(node, OWNER, item, code);
    code.push(W::LocalSet(owner));
    field(node, SUBMITTER, item, code);
    code.push(W::LocalSet(thread));
    local_worker(worker, thread, owner, code);
    code.push(W::If(BlockType::Empty));
    change_count(worker, thread, -1, code);
    field(worker, LOCAL_COUNT, thread, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    for end in [LOCAL_HEAD, LOCAL_TAIL] {
        store(worker, thread, end, W::RefNull(NULL_REF), code);
    }
    code.push(W::Else);
    for (end, direction) in [(LOCAL_HEAD, OLDER), (LOCAL_TAIL, NEWER)] {
        field(worker, end, thread, code);
        code.extend([
            W::LocalGet(item),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(item),
            W::LocalSet(scratch),
            W::Loop(BlockType::Empty),
        ]);
        field(node, direction, scratch, code);
        code.push(W::LocalSet(scratch));
        field(node, SUBMITTER, scratch, code);
        code.extend([W::LocalGet(thread), W::RefEq, W::I32Eqz, W::BrIf(0), W::End]);
        store(worker, thread, end, W::LocalGet(scratch), code);
        code.push(W::End);
    }
    code.extend([W::End, W::End]);
    let (older, newer) = (scratch, scratch + 1);
    field(node, OLDER, item, code);
    code.push(W::LocalSet(older));
    field(node, NEWER, item, code);
    code.extend([W::LocalTee(newer), W::RefIsNull, W::If(BlockType::Empty)]);
    store(pool, owner, HEAD, W::LocalGet(older), code);
    code.push(W::Else);
    store(node, newer, OLDER, W::LocalGet(older), code);
    code.extend([
        W::End,
        W::LocalGet(older),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    store(node, older, NEWER, W::LocalGet(newer), code);
    code.push(W::Else);
    store(pool, owner, TAIL, W::LocalGet(newer), code);
    code.push(W::End);
    for slot in [TASK, OWNER, SUBMITTER, OLDER, NEWER] {
        store(node, item, slot, W::RefNull(NULL_REF), code);
    }
    code.push(W::End);
    (
        crate::wasm::bytecode::Signature {
            params: vec![Value::Ref(node)],
            result: None,
        },
        Body::new([PAYLOAD; 4], body),
    )
}

impl PoolOperation {
    fn emit<R: Read + Seek>(
        self,
        pool: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        const NODE: u32 = 2;
        const TEMP: u32 = 3;
        const COUNT: u32 = 5;
        let node = linker.classes.load_builtin(builtin(ForkSubmission));
        let drain = matches!(self, Self::Drain);
        let mut locals = vec![PAYLOAD; if drain { 3 } else { 4 }];
        locals.push(ValType::I32);

        field(pool, TAIL, 0, code);
        code.extend([
            W::LocalSet(NODE),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(NODE),
            W::RefIsNull,
            W::BrIf(1),
        ]);
        if drain {
            // Remove before calling user code. Read the tail again afterwards,
            // as Collection.add may submit more work or modify the queue.
            code.push(W::LocalGet(1));
            field(node, TASK, NODE, code);
            code.extend([W::LocalGet(NODE), W::Call(linker.unlink_fork())]);
            code.extend([
                W::Call(virtual_call(
                    COLLECTION,
                    "add",
                    "(Ljava/lang/Object;)Z",
                    linker,
                )?),
                W::Drop,
                W::LocalGet(COUNT),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(COUNT),
            ]);
            field(pool, TAIL, 0, code);
        } else {
            // A worker submitting into a different pool is an external caller.
            let worker = linker.classes.load_builtin(builtin(ForkThread));
            field(node, SUBMITTER, NODE, code);
            code.extend([
                W::LocalTee(TEMP),
                W::RefTestNonNull(wasm_encoder::HeapType::Concrete(worker)),
                W::If(BlockType::Result(ValType::I32)),
            ]);
            field(worker, THREAD_POOL, TEMP, code);
            code.extend([W::LocalGet(0), W::RefEq, W::Else, W::I32Const(0), W::End]);
            if !matches!(self, Self::Tasks) {
                code.push(W::I32Eqz);
            }
            match self {
                Self::Tasks | Self::Submissions => {
                    code.extend([W::LocalGet(COUNT), W::I32Add, W::LocalSet(COUNT)])
                }
                Self::HasSubmissions => {
                    code.extend([W::If(BlockType::Empty), W::I32Const(1), W::Return, W::End])
                }
                Self::PollSubmission => {
                    code.push(W::If(BlockType::Empty));
                    field(node, TASK, NODE, code);
                    code.extend([W::LocalGet(NODE), W::Call(linker.unlink_fork())]);
                    code.extend([W::Return, W::End]);
                }
                Self::Drain => unreachable!(),
            }
            field(node, NEWER, NODE, code);
        }
        code.extend([W::LocalSet(NODE), W::Br(0), W::End, W::End]);
        match self {
            Self::PollSubmission => code.push(W::RefNull(NULL_REF)),
            Self::Tasks => code.extend([W::LocalGet(COUNT), W::I64ExtendI32U]),
            _ => code.push(W::LocalGet(COUNT)),
        }
        Ok(locals)
    }
}

// An idle helper is still counted as active by the underlying executor.
fn idle<R: Read + Seek>(pool: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let delegate = linker.classes.load_builtin(builtin(Pool));
    field(pool, HEAD, 0, code);
    code.push(W::RefIsNull);
    field(pool, DELEGATE, 0, code);
    code.extend([
        cast(delegate),
        W::StructGet {
            struct_type_index: delegate,
            field_index: ACTIVE,
        },
    ]);
    field(pool, QUIESCING, 0, code);
    code.extend([W::I32LeS, W::I32And]);
}

fn quiesce<R: Read + Seek>(
    pool: u32,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::concurrent::future_task::clock;
    const TASK: u32 = 3;
    const WORKER: u32 = 4;
    const START: u32 = 5;
    const DURATION: u32 = 6;
    const PAUSE: u32 = 7;
    let task = linker.classes.load_builtin(builtin(ForkTask));
    let get_pool = static_call(task, builtin(ForkTask), "getPool", POOL_TYPE, linker)?;
    let poll = static_call(task, builtin(ForkTask), "pollTask", NEXT_TASK, linker)?;
    let run = virtual_call(Builtin::Sam(sam::RUNNABLE), "run", "()V", linker)?;
    let park = static_call(
        pool,
        Builtin::Concurrent(Class::LockSupport),
        "parkNanos",
        "(J)V",
        linker,
    )?;
    let mut locals = vec![PAYLOAD; if timed { 1 } else { 4 }];
    locals.extend([ValType::I32, ValType::I64, ValType::I64, ValType::I64]);

    if timed {
        nonnull(2, linker, code);
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(virtual_call(UNIT, "toNanos", "(J)J", linker)?),
            W::LocalSet(DURATION),
            W::Call(get_pool),
            W::LocalGet(0),
            W::RefEq,
            W::LocalSet(WORKER),
        ]);
        clock(linker, code);
        code.push(W::LocalSet(START));
    } else {
        code.extend([
            W::Call(get_pool),
            W::LocalTee(0),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Call(static_call(
                task,
                FORK_POOL,
                "commonPool",
                POOL_TYPE,
                linker,
            )?),
            W::LocalSet(0),
            W::Else,
            W::I32Const(1),
            W::LocalSet(WORKER),
            W::End,
        ]);
    }

    // Run a claimed task once, without joining it. A CountedCompleter may
    // require additional queued tasks before it is ready to complete.
    code.extend([
        W::Loop(BlockType::Empty),
        W::LocalGet(WORKER),
        W::If(BlockType::Empty),
        W::Call(poll),
        W::LocalTee(TASK),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TASK),
        W::StructNew(linker.builtin_instance(builtin(TaskComputation))),
        W::Call(run),
        W::Br(2),
        W::End,
        W::Else,
    ]);
    field(pool, TAIL, 0, code);
    code.extend([
        W::LocalTee(TASK),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TASK),
        W::Call(run),
        W::Br(2),
        W::End,
        W::End,
    ]);

    let mark = |delta, code: &mut Vec<W<'static>>| {
        code.extend([W::LocalGet(0), cast(pool)]);
        field(pool, QUIESCING, 0, code);
        code.extend([
            W::LocalGet(WORKER),
            delta,
            W::StructSet {
                struct_type_index: pool,
                field_index: QUIESCING,
            },
        ]);
    };
    mark(W::I32Add, code);
    idle(pool, linker, code);
    mark(W::I32Sub, code);
    code.push(W::If(BlockType::Empty));
    if timed {
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);
    // No runnable work. Yield to the scheduler without clearing interruption.
    if timed {
        clock(linker, code);
        code.extend([
            W::LocalGet(START),
            W::I64Sub,
            W::LocalTee(PAUSE),
            W::LocalGet(DURATION),
            W::I64GeS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
            W::LocalGet(DURATION),
            W::LocalGet(PAUSE),
            W::I64Sub,
            W::LocalTee(PAUSE),
            W::I64Const(100_000),
            W::I64GtS,
            W::If(BlockType::Empty),
            W::I64Const(100_000),
            W::LocalSet(PAUSE),
            W::End,
        ]);
    } else {
        code.extend([W::I64Const(100_000), W::LocalSet(PAUSE)]);
    }
    mark(W::I32Add, code);
    code.extend([
        W::Call(static_call(pool, Builtin::Thread, "yield", "()V", linker)?),
        W::LocalGet(PAUSE),
        W::Call(park),
    ]);
    mark(W::I32Sub, code);
    code.extend([W::Br(0), W::End]);
    if timed {
        code.push(W::I32Const(0));
    }
    Ok(locals)
}
