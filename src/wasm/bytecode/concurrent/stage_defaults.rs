//! CompletionStage's recovery defaults use only the public stage operations.
//! In particular the receiver need not be a CompletableFuture.
use super::*;
use stages::method;

const SOURCE: u32 = 0;
const FUNCTION: u32 = 1;
const EXECUTOR: u32 = 2;
const MODE: u32 = 3;

const APPLY_FAILURE: i32 = 0;
const COMPOSE_NOW: i32 = 1;
const COMPOSE_LATER: i32 = 2;
const WITH_EXECUTOR: i32 = 4;
const HANDLE_WITH_EXECUTOR: &str = "(Ljava/util/function/BiFunction;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletionStage;";

fn flatten<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let identity = super::super::instant::static_call(
        class,
        Builtin::Sam(super::super::sam::FUNCTION),
        "identity",
        super::super::sam::FUNCTION_FACTORY,
        linker,
    )?;
    code.extend([
        W::Call(identity),
        W::Call(method(
            Stage.name(),
            "thenCompose",
            STAGE_FUNCTION,
            true,
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn recover<R: Read + Seek>(
    class: u32,
    compose: bool,
    asynchronous: bool,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let adapter = linker.builtin_instance(Builtin::Concurrent(RecoveryHandler));
    let mode = if !asynchronous {
        COMPOSE_NOW
    } else if compose {
        COMPOSE_LATER
    } else {
        APPLY_FAILURE
    };
    code.extend([
        W::LocalGet(0),
        W::LocalGet(0),
        W::LocalGet(1),
        if explicit {
            W::LocalGet(2)
        } else {
            W::RefNull(NULL_REF)
        },
        W::I32Const(mode | if explicit { WITH_EXECUTOR } else { 0 }),
        W::StructNew(adapter),
        W::Call(method(
            Stage.name(),
            "handle",
            STAGE_BI_FUNCTION,
            true,
            linker,
        )?),
    ]);
    flatten(class, linker, code)
}

pub(super) fn apply<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let call = method(
        "java/util/function/Function",
        "apply",
        "(Ljava/lang/Object;)Ljava/lang/Object;",
        true,
        linker,
    )?;
    // The inner handler runs on the chosen executor. The synchronous
    // compose form applies the same function directly on failure.
    code.extend(get(class, SOURCE, 0));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(get(class, FUNCTION, 0));
    code.extend([W::LocalGet(2), W::Call(call), W::Return, W::End]);
    code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(get(class, SOURCE, 0));
    code.extend([W::Return, W::End]);
    code.extend(get(class, MODE, 0));
    code.extend([W::I32Const(COMPOSE_NOW), W::I32Eq, W::If(BlockType::Empty)]);
    code.extend(get(class, FUNCTION, 0));
    code.extend([W::LocalGet(2), W::Call(call)]);
    let stage = linker.classes.load_builtin(Builtin::Concurrent(Stage));
    linker.checked_cast(stage, 1, code);
    code.extend([W::Return, W::End]);

    code.extend(get(class, SOURCE, 0));
    code.push(W::RefNull(NULL_REF));
    code.extend(get(class, FUNCTION, 0));
    code.extend([
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::StructNew(class),
        W::LocalSet(1),
        W::LocalSet(2),
    ]);
    code.extend(get(class, MODE, 0));
    code.extend([
        W::I32Const(WITH_EXECUTOR),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(2),
        W::LocalGet(1),
    ]);
    code.extend(get(class, EXECUTOR, 0));
    code.extend([
        W::Call(method(
            Stage.name(),
            "handleAsync",
            HANDLE_WITH_EXECUTOR,
            true,
            linker,
        )?),
        W::Else,
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(method(
            Stage.name(),
            "handleAsync",
            STAGE_BI_FUNCTION,
            true,
            linker,
        )?),
        W::End,
        W::LocalSet(1),
    ]);
    code.extend(get(class, MODE, 0));
    code.extend([
        W::I32Const(COMPOSE_LATER),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    flatten(class, linker, code)?;
    code.extend([W::Return, W::End, W::LocalGet(1)]);
    Ok(())
}
