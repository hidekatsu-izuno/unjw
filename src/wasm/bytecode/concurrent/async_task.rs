//! Executor submissions for CompletableFuture factories and completeAsync.
use super::super::instant::static_call;
use super::*;
use crate::java::classfile::MethodRef;
use stages::method;

pub(super) fn common<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(static_call(
        class,
        thread_pool::FORK_POOL,
        "commonPool",
        "()Ljava/util/concurrent/ForkJoinPool;",
        linker,
    )?));
    Ok(())
}

pub(super) fn schedule<R: Read + Seek>(
    class: u32,
    task: Class,
    existing: bool,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let action = u32::from(existing);
    let target = if existing { 0 } else { 1 + u32::from(explicit) };
    if explicit {
        nonnull(action + 1, linker, code);
        code.push(W::LocalGet(action + 1));
    } else if existing {
        code.extend([
            W::LocalGet(0),
            W::Call(method(
                Completable.name(),
                "defaultExecutor",
                "()Ljava/util/concurrent/Executor;",
                false,
                linker,
            )?),
        ]);
    } else {
        common(class, linker, code)?;
    }
    nonnull(action, linker, code);
    if !existing {
        code.extend([W::StructNewDefault(class), W::LocalSet(target)]);
    }
    // The executor may run this task in a different image. Only the
    // submitting image necessarily knows the callback's concrete class.
    let dispatch = if task == AsyncSupply {
        method("java/util/function/Supplier", "get", "()Ljava/lang/Object;", true, linker)?
    } else {
        method("java/lang/Runnable", "run", "()V", true, linker)?
    };
    code.extend([
        W::LocalGet(target),
        W::LocalGet(action),
        W::RefFunc(dispatch),
        W::StructNew(linker.builtin_instance(Builtin::Concurrent(task))),
        W::Call(method(
            "java/util/concurrent/Executor",
            "execute",
            "(Ljava/lang/Runnable;)V",
            true,
            linker,
        )?),
        W::LocalGet(target),
    ]);
    Ok(if existing { vec![] } else { vec![PAYLOAD] })
}

pub(super) fn run<R: Read + Seek>(
    class: u32,
    supply: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let future = linker.builtin_instance(Builtin::Concurrent(Completable));
    let mut finish = |name: &str, descriptor: &str| {
        linker
            .special_call(
                future,
                &MethodRef {
                    class: Completable.name().into(),
                    name: name.into(),
                    descriptor: descriptor.into(),
                },
                false,
            )
            .map(|(index, _)| index)
    };
    let success = finish("complete", "(Ljava/lang/Object;)Z")?;
    let failure = finish("completeExceptionally", "(Ljava/lang/Throwable;)Z")?;
    // Consume both references before invoking user code, including reentrant run().
    code.extend(get(class, 0, 0));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    code.extend(get(class, 1, 0));
    code.push(W::LocalSet(2));
    for slot in 0..2 {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::RefNull(NULL_REF),
            set(class, slot),
        ]);
    }
    code.extend(get(future, STATE, 1));
    code.extend([
        W::I32Const(PENDING),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(code);
    code.push(W::LocalGet(2));
    let signature = if supply { super::super::body::SUPPLIER_CALL } else { super::super::body::RUNNABLE_CALL };
    code.extend(get(class, 2, 0));
    code.extend([
        W::RefCastNonNull(HeapType::Concrete(signature)),
        W::CallRef(signature),
    ]);
    if !supply {
        code.push(W::RefNull(NULL_REF));
    }
    code.extend([
        W::LocalSet(2),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(success),
        W::Drop,
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::Call(linker.future_support(stages::Support::Wrap)),
        W::LocalSet(2),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(failure),
        W::Drop,
    ]);
    Ok(vec![PAYLOAD; 2])
}

// CompletionStage returns the interface type. CompletableFuture also has
// covariant overloads, including a bridge for every interface descriptor.
type Entry = (&'static str, &'static str, i32, bool, bool);
macro_rules! async_methods {
    ($(($name:literal, $args:literal, $kind:ident)),+ $(,)?) => {
        const METHODS: &[Entry] = &[$(
            ($name, concat!("(", $args, ")Ljava/util/concurrent/CompletionStage;"), $kind, false, false),
            ($name, concat!("(", $args, ")Ljava/util/concurrent/CompletableFuture;"), $kind, false, true),
            ($name, concat!("(", $args, "Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletionStage;"), $kind, true, false),
            ($name, concat!("(", $args, "Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;"), $kind, true, true),
        )+];
    };
}
async_methods! {
    ("thenApplyAsync", "Ljava/util/function/Function;", APPLY),
    ("thenAcceptAsync", "Ljava/util/function/Consumer;", ACCEPT),
    ("thenRunAsync", "Ljava/lang/Runnable;", RUN),
    ("thenComposeAsync", "Ljava/util/function/Function;", COMPOSE),
    ("handleAsync", "Ljava/util/function/BiFunction;", HANDLE),
    ("whenCompleteAsync", "Ljava/util/function/BiConsumer;", OBSERVE),
    ("exceptionallyAsync", "Ljava/util/function/Function;", RECOVER),
    ("exceptionallyComposeAsync", "Ljava/util/function/Function;", RECOVER_COMPOSE),
    ("thenCombineAsync", "Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiFunction;", COMBINE),
    ("thenAcceptBothAsync", "Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiConsumer;", ACCEPT_BOTH),
    ("runAfterBothAsync", "Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;", RUN_BOTH),
    ("applyToEitherAsync", "Ljava/util/concurrent/CompletionStage;Ljava/util/function/Function;", APPLY_EITHER),
    ("acceptEitherAsync", "Ljava/util/concurrent/CompletionStage;Ljava/util/function/Consumer;", ACCEPT_EITHER),
    ("runAfterEitherAsync", "Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;", RUN_EITHER),
}

pub(super) fn methods(class: Class) -> impl Iterator<Item = Entry> {
    METHODS
        .iter()
        .copied()
        .filter(move |entry| class == Completable || (class == Stage && !entry.4))
}

pub(super) fn prepare<R: Read + Seek>(
    class: u32,
    kind: i32,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let action = if is_pair(kind) { 2 } else { 1 };
    if explicit {
        nonnull(action + 1, linker, code);
        code.push(W::LocalGet(action + 1));
    } else if linker.classes.target_release() >= 9 {
        code.extend([
            W::LocalGet(0),
            W::Call(method(
                Completable.name(),
                "defaultExecutor",
                "()Ljava/util/concurrent/Executor;",
                false,
                linker,
            )?),
        ]);
    } else {
        common(class, linker, code)?;
    }
    nonnull(action, linker, code);
    code.extend([
        W::LocalGet(action),
        W::RefNull(NULL_REF),
        W::StructNew(linker.builtin_instance(Builtin::Concurrent(AsyncStage))),
        W::LocalSet(action),
    ]);
    Ok(())
}

// The executor owns the runnable until run() is called. Only then resume
// the listener in the owning store, without blocking the submitting thread.
pub(super) fn submit<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let task = linker.classes.load_builtin(Builtin::Concurrent(AsyncStage));
    code.extend([
        W::LocalGet(0),
        W::I32Const(SUBMIT),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        cast(task),
        W::LocalGet(2),
        set(task, ASYNC_NODE),
    ]);
    code.extend(get(task, ASYNC_EXECUTOR, 1));
    code.extend([
        W::LocalGet(1),
        W::Call(method(
            "java/util/concurrent/Executor",
            "execute",
            "(Ljava/lang/Runnable;)V",
            true,
            linker,
        )?),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    Ok(())
}
