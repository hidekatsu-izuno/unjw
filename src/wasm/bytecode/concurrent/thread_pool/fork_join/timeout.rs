//! Java 25 timeout actions must run even when every pool worker is blocked.
//! Reuse a single scheduled guest daemon per pool, created on first use.
use super::*;

const FLAG: &str = "(Z)Ljava/lang/Thread$Builder$OfPlatform;";
const FACTORY: &str =
    "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;";
const POLICY: &str = "setExecuteExistingDelayedTasksAfterShutdownPolicy";

pub(super) fn submit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use threads::builder::Class::{Builder, OfPlatform};
    let platform = Builtin::ThreadBuilder(OfPlatform);
    let scheduler = builtin(ScheduledPool);
    let task = linker.classes.load_builtin(builtin(SubmittedTask));
    nonnull(1, linker, code);
    nonnull(3, linker, code);
    forward(class, builtin(Pool), "isShutdown", "()Z", 0, linker, code)?;
    code.push(W::If(BlockType::Empty));
    throw(Builtin::RejectedExecutionException, linker, code);
    code.push(W::End);
    field(class, TIMER_POOL, 0, code);
    code.extend([
        W::LocalTee(6),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Call(static_call(
            class,
            Builtin::Thread,
            "ofPlatform",
            "()Ljava/lang/Thread$Builder$OfPlatform;",
            linker,
        )?),
        W::I32Const(1),
        W::Call(virtual_call(platform, "daemon", FLAG, linker)?),
        W::I32Const(0),
        W::Call(virtual_call(
            platform,
            "inheritInheritableThreadLocals",
            FLAG,
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::ThreadBuilder(Builder),
            "factory",
            "()Ljava/util/concurrent/ThreadFactory;",
            linker,
        )?),
        W::Call(static_call(
            class,
            Builtin::Concurrent(Class::Executors),
            "newScheduledThreadPool",
            FACTORY,
            linker,
        )?),
        W::LocalTee(6),
        W::I32Const(1),
        W::Call(virtual_call(
            scheduler,
            "setRemoveOnCancelPolicy",
            "(Z)V",
            linker,
        )?),
        W::LocalGet(6),
    ]);
    field(class, DELEGATE, 0, code);
    code.extend([
        W::Call(virtual_call(
            scheduler,
            "getExecuteExistingDelayedTasksAfterShutdownPolicy",
            "()Z",
            linker,
        )?),
        W::Call(virtual_call(scheduler, POLICY, "(Z)V", linker)?),
    ]);
    store(class, 0, TIMER_POOL, W::LocalGet(6), code);
    code.extend([
        W::End,
        W::LocalGet(1),
        W::Call(static_call(
            class,
            builtin(ForkTask),
            "adaptInterruptible",
            CALL,
            linker,
        )?),
        W::LocalTee(5),
        cast(task),
        W::LocalGet(6),
        W::LocalGet(5),
        W::LocalGet(4),
        W::StructNew(linker.builtin_instance(builtin(ForkTimeout))),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(virtual_call(
            scheduler,
            "schedule",
            SCHEDULE_RUNNABLE,
            linker,
        )?),
        W::StructSet {
            struct_type_index: task,
            field_index: fork_task::TIMER,
        },
    ]);
    // Submission may itself fail (for example in a user worker factory).
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(5),
        W::Call(virtual_call(
            FORK_POOL,
            "externalSubmit",
            SUBMIT_TASK,
            linker,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(6));
    field(task, fork_task::TIMER, 5, code);
    code.extend([
        W::I32Const(0),
        W::Call(virtual_call(
            Builtin::Concurrent(Class::Future),
            "cancel",
            "(Z)Z",
            linker,
        )?),
        W::Drop,
        W::LocalGet(6),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![PAYLOAD; 2])
}

// The worker queue also holds ordinary submissions wrapped as immediate
// scheduled futures. Inspect deadlines only on a nonempty monitoring query,
// never while submitting or running the tasks themselves.
pub(super) fn count<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use super::super::scheduled::DEADLINE;
    const ITEMS: u32 = 1;
    const ITEM: u32 = 2;
    const NOW: u32 = 3;
    const TOTAL: u32 = 4;
    let queue = virtual_call(builtin(Pool), "getQueue", QUEUE_TYPE, linker)?;
    let size = virtual_call(COLLECTION, "size", "()I", linker)?;
    let iterator = Builtin::Collections(Collections::Iterator);
    let task = linker.classes.load_builtin(builtin(ScheduledTask));
    field(class, TIMER_POOL, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, TIMER_POOL, 0, code);
    code.extend([
        W::Call(queue),
        W::Call(size),
        W::I64ExtendI32U,
        W::LocalSet(TOTAL),
        W::End,
    ]);
    field(class, DELEGATE, 0, code);
    code.extend([
        W::Call(queue),
        W::LocalTee(ITEMS),
        W::Call(size),
        W::If(BlockType::Empty),
    ]);
    super::super::super::future_task::clock(linker, code);
    code.extend([
        W::LocalSet(NOW),
        W::LocalGet(ITEMS),
        W::Call(virtual_call(
            COLLECTION,
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(ITEMS),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITEMS),
        W::Call(virtual_call(iterator, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ITEMS),
        W::Call(virtual_call(
            iterator,
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalSet(ITEM),
    ]);
    field(task, DEADLINE, ITEM, code);
    code.extend([
        W::LocalGet(NOW),
        W::I64Sub,
        W::I64Const(0),
        W::I64LeS,
        W::BrIf(0),
        W::LocalGet(ITEM),
        W::Call(virtual_call(
            Builtin::Concurrent(Class::Future),
            "isCancelled",
            "()Z",
            linker,
        )?),
        W::BrIf(0),
        W::LocalGet(TOTAL),
        W::I64Const(1),
        W::I64Add,
        W::LocalSet(TOTAL),
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::LocalGet(TOTAL),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I64, ValType::I64])
}

pub(super) fn cancel_on_shutdown<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let policy = virtual_call(builtin(ScheduledPool), POLICY, "(Z)V", linker)?;
    field(class, DELEGATE, 0, code);
    code.extend([W::I32Const(0), W::Call(policy)]);
    field(class, TIMER_POOL, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, TIMER_POOL, 0, code);
    code.extend([W::I32Const(0), W::Call(policy), W::End]);
    Ok(())
}

pub(super) fn shutdown<R: Read + Seek>(
    class: u32,
    now: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() < 25 {
        return Ok(());
    }
    field(class, TIMER_POOL, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, TIMER_POOL, 0, code);
    if now {
        code.push(W::Call(virtual_call(
            builtin(Pool),
            "shutdownNow",
            "()Ljava/util/List;",
            linker,
        )?));
        cancel_drained_tasks(linker, code)?;
    } else {
        code.push(W::Call(virtual_call(
            builtin(Pool),
            "shutdown",
            "()V",
            linker,
        )?));
    }
    code.push(W::End);
    Ok(())
}
