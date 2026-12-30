//! Built-in stage registration and the guest entry points for Rust completions.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::archive_runtime::{self as abi, Import, future::*},
};

use super::{
    super::{
        Body, Signature, Value,
        classes::OBJECT,
        exceptions::{self, Builtin},
        link::{Linker, NULL_REF},
    },
    Class, PAYLOAD, TASK, cast, get,
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Support {
    Watch,
    Invoke,
    Wrap,
    WrapExecution,
    Cancel,
    CancelReading,
    Tick,
    Timer,
    HttpExecutor,
    Wait,
    WebSocketEvent,
}

impl Support {
    pub const EXPORTS: &'static [(Self, &'static str)] = &[
        (Self::Watch, abi::FUTURE_WATCH),
        (Self::Invoke, abi::FUTURE_ACTION),
        (Self::Wrap, abi::FUTURE_WRAP),
        (Self::Cancel, abi::FUTURE_CANCEL),
        (Self::Tick, abi::FUTURE_TICK),
        (Self::HttpExecutor, abi::FUTURE_HTTP_EXECUTOR),
    ];

    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let reference = Value::Ref(OBJECT);
        let mut code = Vec::new();
        let mut locals = Vec::new();
        let (params, result) = match self {
            Self::HttpExecutor => {
                let http = linker
                    .classes
                    .load_builtin(Builtin::Concurrent(Class::HttpFuture));
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(http)),
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                code.extend(get(http, HTTP_EXECUTOR, 0));
                code.extend([W::Else, W::RefNull(NULL_REF), W::End]);
                (vec![reference], Some(reference))
            }
            Self::Wait => {
                locals = super::super::http::executor::wait_on_future(linker, &mut code)?;
                (vec![reference, Value::Long], None)
            }
            Self::WebSocketEvent => {
                locals = super::super::http::websocket::frames::event(linker, &mut code)?;
                (vec![Value::Int, reference, reference, Value::Int], None)
            }
            Self::Watch => {
                if linker.classes.target_release() >= 11 {
                    use super::super::http::Class::{WebSocketFuture, WebSocketSendFuture};
                    for class in [WebSocketFuture, WebSocketSendFuture] {
                        let websocket = linker.builtin_instance(Builtin::Http(class));
                        code.extend([
                            W::LocalGet(0),
                            W::RefTestNonNull(HeapType::Concrete(websocket)),
                            W::If(BlockType::Empty),
                            W::LocalGet(0),
                            cast(websocket),
                        ]);
                        code.extend(get(websocket, super::super::http::websocket::TASK, 0));
                        code.extend([
                            W::LocalGet(1),
                            W::Call(linker.import(Import::FutureWatch)),
                            W::I32Const(1),
                            W::Return,
                            W::End,
                        ]);
                    }
                }
                let future = linker
                    .classes
                    .load_builtin(Builtin::Concurrent(Class::Completable));
                let http = linker
                    .classes
                    .load_builtin(Builtin::Concurrent(Class::HttpFuture));
                let handled = linker
                    .classes
                    .load_builtin(Builtin::Concurrent(Class::HandledHttpFuture));
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(http)),
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    cast(future),
                ]);
                code.extend(get(http, TASK, 0));
                code.extend([
                    W::LocalGet(1),
                    W::Call(linker.import(Import::FutureWatch)),
                    W::I32Const(1),
                    W::Else,
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(handled)),
                    W::End,
                ]);
                (vec![reference, Value::Int], Some(Value::Int))
            }
            Self::Invoke => {
                action(linker, &mut code)?;
                (
                    vec![Value::Int, reference, reference, reference],
                    Some(reference),
                )
            }
            Self::Wrap | Self::WrapExecution => {
                let completion = self == Self::Wrap;
                let exception = linker.exception(if completion {
                    Builtin::CompletionException
                } else {
                    Builtin::ExecutionException
                });
                if completion {
                    code.extend([
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(exception)),
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                    ]);
                }
                if linker.classes.target_release() >= 25 {
                    locals.extend([PAYLOAD, PAYLOAD]);
                    wrap_failure(exception, linker, &mut code)?;
                } else {
                    exceptions::wrap_cause(exception, 0, linker, &mut code)?;
                }
                (vec![reference], Some(reference))
            }
            Self::CancelReading => {
                locals.push(PAYLOAD);
                super::cancel_reading(linker, &mut code)?;
                (vec![reference], Some(Value::Int))
            }
            Self::Cancel => {
                if linker.classes.target_release() >= 11 {
                    let raw = linker
                        .classes
                        .load_builtin(Builtin::Concurrent(Class::HttpFuture));
                    let handled = linker
                        .classes
                        .load_builtin(Builtin::Concurrent(Class::HandledHttpFuture));
                    // A custom handler has its own stage between the network
                    // exchange and the user's dependent.
                    code.extend([
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(handled)),
                        W::If(BlockType::Empty),
                    ]);
                    if linker.classes.target_release() == 11 {
                        code.push(W::Return);
                    } else {
                        code.extend(get(handled, CANCEL_ORIGIN, 0));
                        code.extend([
                            W::RefTestNonNull(HeapType::Concrete(raw)),
                            W::If(BlockType::Empty),
                        ]);
                        code.extend(get(handled, CANCEL_ORIGIN, 0));
                        code.extend([W::LocalSet(0), W::End]);
                    }
                    code.extend([
                        W::End,
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(raw)),
                        W::If(BlockType::Empty),
                    ]);
                    if linker.classes.target_release() >= 16 {
                        code.extend(get(raw, TASK, 0));
                        code.push(W::Call(linker.import(Import::InterruptHttp)));
                    }
                    code.extend([W::Return, W::End]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(1),
                    W::Call(method(
                        Class::Completable.name(),
                        "cancel",
                        "(Z)Z",
                        false,
                        linker,
                    )?),
                    W::Drop,
                ]);
                (vec![reference], None)
            }
            Self::Timer => {
                super::deadlines::fire(linker, &mut code)?;
                (vec![Value::Int, reference, reference], None)
            }
            Self::Tick => {
                code.extend([
                    W::I64Const(0),
                    W::Call(linker.import(Import::FutureEvents)),
                    W::Drop,
                ]);
                (Vec::new(), None)
            }
        };
        code.push(W::End);
        Ok((Signature { params, result }, Body::new(locals, code)))
    }
}

// CompletableFuture must still publish the original failure if formatting
// its message throws. This does not change the public exception constructors.
fn wrap_failure<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (message, suppressed) = (1, 2);
    let text = method("java/lang/Throwable", "toString", "()Ljava/lang/String;", false, linker)?;
    let add = method("java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", false, linker)?;
    code.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(class),
        W::Call(linker.stack_capture(crate::wasm::bytecode::stack_trace::Capture::Ensure)),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([W::LocalGet(0), W::Call(text), W::LocalSet(message), W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(suppressed),
        W::Call(crate::wasm::bytecode::concat::word("", linker)),
        W::LocalSet(message),
        W::End,
    ]);
    code.extend(exceptions::new_throwable(class, W::LocalGet(0), W::LocalGet(message), true));
    code.extend([
        W::Call(linker.stack_capture(crate::wasm::bytecode::stack_trace::Capture::Ensure)),
        W::LocalSet(0),
        W::LocalGet(suppressed),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(suppressed),
        W::Call(add),
        W::End,
        W::LocalGet(0),
    ]);
    Ok(())
}

// Some OpenJDK paths submit a task even to propagate an exception. Capture
// readiness at registration, before either listener can process a completion.
fn listener_kind(kind: i32, future: u32, release: u16, code: &mut Vec<W<'static>>) {
    let base = kind & !ASYNC;
    let either = matches!(base, APPLY_EITHER | ACCEPT_EITHER | RUN_EITHER);
    let conditional = if is_pair(base) {
        release >= 11
    } else {
        base == COMPOSE && release == 11
    };
    if kind & ASYNC == 0 || !conditional {
        let relay = kind & ASYNC != 0 && either;
        code.push(W::I32Const(if relay {
            kind | ASYNC_RELAY_FAILURE
        } else {
            kind
        }));
        return;
    }
    code.extend([W::I32Const(kind | ASYNC_RELAY_FAILURE), W::I32Const(kind)]);
    code.extend(get(future, STATE, 0));
    if is_pair(base) {
        if !either {
            code.push(W::I32Eqz);
        }
        code.extend(get(future, STATE, 1));
        if either {
            // A pending race submits first and examines the outcome in run().
            code.extend([W::I32Or, W::I32Eqz]);
        } else {
            // Both stages must already be complete for the direct submission path.
            code.extend([W::I32Eqz, W::I32Or, W::I32Eqz]);
        }
    }
    code.push(W::Select);
}

// Since Java 9, a stage inherits its future type from the left-hand source.
// HttpClient uses this hook to protect dependent stages from obtrusion.
fn dependent<R: Read + Seek>(
    future: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() >= 9 {
        let new_future = method(
            Class::Completable.name(),
            "newIncompleteFuture",
            super::COMPLETABLE,
            false,
            linker,
        )?;
        code.extend([W::LocalGet(0), W::Call(new_future)]);
    } else {
        code.push(W::StructNewDefault(future));
    }
    Ok(())
}

pub(super) fn attach<R: Read + Seek>(
    kind: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    attach_to(kind, None, linker, code)
}

pub(super) fn attach_to<R: Read + Seek>(
    kind: i32,
    explicit: Option<Class>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    linker.future_refresh();
    for &(support, _) in Support::EXPORTS {
        linker.future_support(support);
    }
    let target = linker.builtin_instance(Builtin::Concurrent(Class::Completable));
    let node = linker.builtin_instance(Builtin::Concurrent(Class::Listener));
    if let Some(class) = explicit {
        code.push(W::StructNewDefault(linker.builtin_instance(Builtin::Concurrent(class))));
    } else {
        dependent(target, linker, code)?;
    }
    code.extend([
        W::LocalSet(2),
        W::RefNull(NULL_REF),
        W::LocalGet(0),
        W::LocalGet(2),
        W::LocalGet(1),
    ]);
    listener_kind(kind, target, linker.classes.target_release(), code);
    code.extend([
        W::RefNull(super::EXTERN_HEAP),
        W::StructNew(node),
        W::Call(linker.import(Import::FutureAttach)),
        W::LocalGet(2),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn attach_http_handler<R: Read + Seek>(
    exchange: u32,
    handler: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    linker.future_refresh();
    for &(support, _) in Support::EXPORTS {
        linker.future_support(support);
    }
    let target = linker.builtin_instance(Builtin::Concurrent(Class::HandledHttpFuture));
    let listener = linker.builtin_instance(Builtin::Concurrent(Class::Listener));
    let raw = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::HttpFuture));
    let context = linker
        .classes
        .load_builtin(Builtin::Http(super::super::http::Class::ExecutorContext));
    let async_stage = linker.builtin_instance(Builtin::Concurrent(Class::AsyncStage));
    code.extend(get(raw, HTTP_EXECUTOR, exchange));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    // The executor handle is released with the raw headers. Retain it on
    // the listener until the asynchronous body stage has also completed.
    for deferred in [false, true] {
        if deferred {
            code.push(W::Else);
        }
        code.extend([
            W::RefNull(NULL_REF),
            W::LocalGet(exchange),
            W::StructNewDefault(target),
        ]);
        if deferred {
            code.extend(get(raw, HTTP_EXECUTOR, exchange));
            code.extend([
                cast(context),
                W::StructGet {
                    struct_type_index: context,
                    field_index: 0,
                },
                W::LocalGet(handler),
                W::RefNull(NULL_REF),
                W::StructNew(async_stage),
                W::I32Const(HTTP_HANDLER | ASYNC),
            ]);
        } else {
            code.extend([W::LocalGet(handler), W::I32Const(HTTP_HANDLER)]);
        }
        code.extend([
            W::RefNull(super::EXTERN_HEAP),
            W::StructNew(listener),
            W::LocalSet(exchange),
        ]);
    }
    code.extend([W::End, W::LocalGet(exchange), cast(listener)]);
    code.extend(get(listener, TARGET, exchange));
    code.extend([
        W::LocalSet(exchange),
        W::Call(linker.import(Import::FutureAttach)),
    ]);
}

fn action<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    if linker.classes.target_release() >= 11 {
        crate::wasm::bytecode::http::handled::stage_actions(linker, code)?;
    }
    super::async_task::submit(linker, code)?;
    let function = method(
        "java/util/function/Function",
        "apply",
        "(Ljava/lang/Object;)Ljava/lang/Object;",
        true,
        linker,
    )?;
    let stage = method(
        Class::Stage.name(),
        "toCompletableFuture",
        "()Ljava/util/concurrent/CompletableFuture;",
        true,
        linker,
    )?;
    let stage_type = linker
        .classes
        .load_builtin(Builtin::Concurrent(Class::Stage));
    let accept = method(
        "java/util/function/Consumer",
        "accept",
        "(Ljava/lang/Object;)V",
        true,
        linker,
    )?;
    let run = method("java/lang/Runnable", "run", "()V", true, linker)?;
    let handle = method(
        "java/util/function/BiFunction",
        "apply",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        true,
        linker,
    )?;
    let observe = method(
        "java/util/function/BiConsumer",
        "accept",
        "(Ljava/lang/Object;Ljava/lang/Object;)V",
        true,
        linker,
    )?;
    let suppress = method(
        "java/lang/Throwable",
        "addSuppressed",
        "(Ljava/lang/Throwable;)V",
        false,
        linker,
    )?;
    for (kind, call, args, returns_object) in [
        (APPLY, function, &[1, 2][..], true),
        (COMPOSE, function, &[1, 2][..], true),
        (RECOVER, function, &[1, 3][..], true),
        (RECOVER_COMPOSE, function, &[1, 3][..], true),
        (ACCEPT, accept, &[1, 2][..], false),
        (RUN, run, &[1][..], false),
        (HANDLE, handle, &[1, 2, 3][..], true),
        (OBSERVE, observe, &[1, 2, 3][..], false),
        (SUPPRESS, suppress, &[1, 3][..], false),
    ] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(args.iter().copied().map(W::LocalGet));
        code.push(W::Call(call));
        if matches!(kind, COMPOSE | RECOVER_COMPOSE) {
            linker.checked_cast(stage_type, 1, code);
            code.push(W::Call(stage));
            exceptions::check_nonnull(code, 1, linker.exception(Builtin::NullPointerException));
        }
        if !returns_object {
            code.push(W::RefNull(NULL_REF));
        }
        code.extend([W::Return, W::End]);
    }
    code.push(W::Unreachable);
    Ok(())
}

pub(super) fn method<R: Read + Seek>(
    class: &str,
    name: &str,
    descriptor: &str,
    interface: bool,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let reference = MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(OBJECT, &reference, interface)?.0)
}

/// Both listeners share the inputs in argument order and a single callback.
pub(super) fn pair<R: Read + Seek>(
    kind: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (left, right, action, target, pair) = (0, 1, 2, 3, 4);
    let future = linker.builtin_instance(Builtin::Concurrent(Class::Completable));
    let node = linker.builtin_instance(Builtin::Concurrent(Class::Listener));
    let shared = linker.builtin_instance(Builtin::Concurrent(Class::StagePair));
    linker.future_refresh();
    for &(support, _) in Support::EXPORTS {
        linker.future_support(support);
    }
    super::nonnull(action, linker, code);
    super::nonnull(right, linker, code);
    let convert = method(
        Class::Stage.name(),
        "toCompletableFuture",
        "()Ljava/util/concurrent/CompletableFuture;",
        true,
        linker,
    )?;
    code.extend([W::LocalGet(right), W::Call(convert), W::LocalSet(right)]);
    super::nonnull(right, linker, code);
    dependent(future, linker, code)?;
    code.extend([
        W::LocalSet(target),
        W::LocalGet(left),
        W::LocalGet(right),
        W::LocalGet(action),
        W::StructNew(shared),
        W::LocalSet(pair),
    ]);
    for source in [left, right] {
        if source == right {
            code.extend([
                W::LocalGet(left),
                W::LocalGet(right),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
        }
        code.extend([
            W::RefNull(NULL_REF),
            W::LocalGet(source),
            W::LocalGet(target),
            W::LocalGet(pair),
        ]);
        listener_kind(kind, future, linker.classes.target_release(), code);
        code.extend([
            W::RefNull(super::EXTERN_HEAP),
            W::StructNew(node),
            W::Call(linker.import(Import::FutureAttach)),
        ]);
        if source == right {
            code.push(W::End);
        }
    }
    code.push(W::LocalGet(target));
    Ok(())
}

/// Snapshot the varargs array before a completion can invoke user code.
pub(super) fn aggregate<R: Read + Seek>(
    any: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (work, count, index, left, right, target) = (1, 2, 3, 4, 5, 6);
    let array = linker
        .classes
        .load("[Ljava/util/concurrent/CompletableFuture;")?;
    let future = linker.builtin_instance(Builtin::Concurrent(Class::Completable));
    let node = linker.builtin_instance(Builtin::Concurrent(Class::Listener));
    super::nonnull(0, linker, code);
    linker.future_refresh();
    for &(support, _) in Support::EXPORTS {
        linker.future_support(support);
    }
    code.extend([
        W::LocalGet(0),
        cast(array),
        W::ArrayLen,
        W::LocalTee(count),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(if any { PENDING } else { SUCCESS }),
        W::RefNull(NULL_REF),
    ]);
    super::empty_links(code);
    code.extend([
        W::StructNew(future),
        W::Return,
        W::End,
        W::LocalGet(count),
        W::ArrayNewDefault(array),
        W::LocalSet(work),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(left),
    ]);
    super::nonnull(left, linker, code);
    if any {
        // Java 8 validates all elements even after finding a completed input.
        code.extend(get(future, STATE, left));
        code.extend([W::I32Const(PENDING), W::I32Ne]);
        code.extend([
            W::LocalGet(right),
            W::RefIsNull,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(left),
            W::LocalSet(right),
        ]);
        if linker.classes.target_release() >= 11 {
            code.push(W::Br(2));
        }
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(work),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(left),
        W::ArraySet(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(index),
        W::LocalGet(count),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::End,
    ]);
    let locals = vec![
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ];
    if any {
        code.extend([
            W::StructNewDefault(future),
            W::LocalSet(target),
            W::LocalGet(right),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::LocalSet(index),
            W::Loop(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::LocalGet(work),
            cast(array),
            W::LocalGet(index),
            W::ArrayGet(array),
            W::LocalGet(target),
            W::LocalGet(work),
            W::I32Const(ANY_OF),
            W::RefNull(super::EXTERN_HEAP),
            W::StructNew(node),
            W::Call(linker.import(Import::FutureAttach)),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(index),
            W::LocalGet(count),
            W::I32LtU,
            W::BrIf(0),
            W::End,
            // Poll only after every pending input has its listener.
            W::I64Const(0),
            W::Call(linker.import(Import::FutureEvents)),
            W::Drop,
            W::Else,
            W::RefNull(NULL_REF),
            W::LocalGet(right),
            W::LocalGet(target),
            W::RefNull(NULL_REF),
            W::I32Const(RELAY),
            W::RefNull(super::EXTERN_HEAP),
            W::StructNew(node),
            W::Call(linker.import(Import::FutureAttach)),
            W::End,
            W::LocalGet(target),
        ]);
        return Ok(locals);
    }

    // Build an ordered tree of pairwise barriers in the private work array.
    code.extend([
        W::Loop(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(index),
        W::Loop(BlockType::Empty),
        W::LocalGet(work),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(left),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(count),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(work),
        cast(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(array),
        W::LocalSet(right),
        W::Else,
        W::LocalGet(left),
        W::LocalSet(right),
        W::End,
        W::StructNewDefault(future),
        W::LocalSet(target),
    ]);
    for (source, sibling, kind) in [(left, right, ALL_LEFT), (right, left, ALL_RIGHT)] {
        if kind == ALL_RIGHT {
            code.extend([
                W::LocalGet(left),
                W::LocalGet(right),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
        }
        code.extend([
            W::RefNull(NULL_REF),
            W::LocalGet(source),
            W::LocalGet(target),
            W::LocalGet(sibling),
            W::I32Const(kind),
            W::RefNull(super::EXTERN_HEAP),
            W::StructNew(node),
            W::Call(linker.import(Import::FutureAttach)),
        ]);
        if kind == ALL_RIGHT {
            code.push(W::End);
        }
    }
    code.extend([
        W::LocalGet(work),
        cast(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32ShrU,
        W::LocalGet(target),
        W::ArraySet(array),
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalTee(index),
        W::LocalGet(count),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32ShrU,
        W::LocalTee(count),
        W::I32Const(1),
        W::I32GtU,
        W::BrIf(0),
        W::End,
        W::LocalGet(target),
    ]);
    Ok(locals)
}
