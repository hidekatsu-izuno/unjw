//! Runnable and callable adapters plus recursive fork/join computations.
//! A task and its pool submissions share a FutureTask for single execution,
//! completion notification, cancellation, and propagation of exceptions.
use super::super::future_task::{CALLABLE_CTOR, TASK as FUTURE_TASK};
use super::fork_join::{INTERRUPTIBLE, TASK_TAG};
use super::*;
use crate::java::classfile::{ABSTRACT, FINAL};
use crate::wasm::bytecode::{exceptions, instant::static_call, link::NULL_REF};

const TASK: Builtin = builtin(ForkTask);
const DELEGATE: u32 = 0;
const RESULT: u32 = 4;
const ACTION: u32 = 5;
const IS_CALLABLE: u32 = 6;
pub(super) const TIMER: u32 = 8;
pub(super) const REPORT_FAILURE: u32 = 7;
const GET: &str = "()Ljava/lang/Object;";
const VALUE: &str = "(Ljava/lang/Object;)V";
const CALL: &str = "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/ForkJoinTask;";
const RUN: &str = "(Ljava/lang/Runnable;)Ljava/util/concurrent/ForkJoinTask;";
const RUN_RESULT: &str =
    "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/ForkJoinTask;";
const POOL: &str = "()Ljava/util/concurrent/ForkJoinPool;";
const PAIR: &str = "(Ljava/util/concurrent/ForkJoinTask;Ljava/util/concurrent/ForkJoinTask;)V";
const TASKS: &str = "([Ljava/util/concurrent/ForkJoinTask;)V";
const GROUP: &str = "(Ljava/util/Collection;)Ljava/util/Collection;";
const EXECUTE_TASK: &str = "(Ljava/util/concurrent/ForkJoinTask;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Method {
    Init,
    Abstract(bool),
    Adapt {
        callable: bool,
        result: bool,
        interruptible: bool,
    },
    Complete(bool),
    Exceptional,
    Reinitialize,
    Invoke(bool),
    Fork,
    Submit(bool, bool),
    Compute,
    RunComputation,
    Exec(bool),
    Raw,
    ReadVoid,
    SetRaw(bool),
    Run,
    RunAdapted,
    CallAdapted,
    Pair,
    Group(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Pool(ForkTask), "invokeAll", PAIR) => Self::Pair,
        (Class::Pool(ForkTask), "invokeAll", TASKS | GROUP) => Self::Group(descriptor == GROUP),
        (Class::Pool(AdaptedCallable), "call", GET) => Self::CallAdapted,
        (Class::Pool(ForkTask), "adapt" | "adaptInterruptible", CALL | RUN | RUN_RESULT) => Self::Adapt {
            callable: descriptor == CALL, result: descriptor == RUN_RESULT, interruptible: name == "adaptInterruptible"
        },
        (Class::Pool(ForkTask), "complete", VALUE) => Self::Complete(true),
        (Class::Pool(ForkTask), "quietlyComplete", "()V") => Self::Complete(false),
        (Class::Pool(ForkTask), "completeExceptionally", "(Ljava/lang/Throwable;)V") => Self::Exceptional,
        (Class::Pool(ForkTask), "reinitialize", "()V") => Self::Reinitialize,
        (Class::Pool(ForkTask), "fork", "()Ljava/util/concurrent/ForkJoinTask;") => Self::Fork,
        (Class::Pool(ForkTask), "invoke", GET) => Self::Invoke(false),
        (Class::Pool(ForkTask), "quietlyInvoke", "()V") => Self::Invoke(true),
        (Class::Pool(ForkTask), "getRawResult", GET) => Self::Abstract(false),
        (Class::Pool(ForkTask), "setRawResult", VALUE) => Self::Abstract(true),
        (Class::Pool(ForkTask), "exec", "()Z") => Self::Abstract(true),
        (Class::Pool(ForkPool), "submit", "(Ljava/util/concurrent/ForkJoinTask;)Ljava/util/concurrent/ForkJoinTask;") => Self::Submit(true, false),
        (Class::Pool(ForkPool), "execute", EXECUTE_TASK) => Self::Submit(false, false),
        (Class::Pool(ForkPool), "invoke", "(Ljava/util/concurrent/ForkJoinTask;)Ljava/lang/Object;") => Self::Submit(false, true),
        (Class::Pool(SubmittedTask), "exec", "()Z") => Self::RunAdapted,
        (Class::Pool(SubmittedTask), "run", "()V") => Self::Run,
        (Class::Pool(SubmittedTask), "getRawResult", GET) => Self::Raw,
        (Class::Pool(SubmittedTask), "setRawResult", VALUE) => Self::SetRaw(true),
        (Class::Pool(ForkTask | RecursiveTask | RecursiveAction), "<init>", "()V") => Self::Init,
        (Class::Pool(RecursiveTask), "compute", GET) => Self::Abstract(true),
        (Class::Pool(RecursiveAction), "compute", "()V") => Self::Abstract(true),
        (Class::Pool(RecursiveTask | RecursiveAction), "exec", "()Z") => Self::Exec(class == Class::Pool(RecursiveAction)),
        (Class::Pool(RecursiveTask), "getRawResult", GET) => Self::Raw,
        (Class::Pool(RecursiveTask), "setRawResult", VALUE) => Self::SetRaw(true),
        (Class::Pool(RecursiveAction), "getRawResult", GET | "()Ljava/lang/Void;") => Self::ReadVoid,
        (Class::Pool(RecursiveAction), "setRawResult", VALUE | "(Ljava/lang/Void;)V") => Self::SetRaw(false),
        (Class::Pool(TaskComputation), "call", GET) => Self::Compute,
        (Class::Pool(TaskComputation), "run", "()V") => Self::RunComputation,
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Adapt {
                interruptible: true,
                callable: true,
                ..
            } => 19,
            Self::Adapt {
                interruptible: true,
                ..
            } => 25,
            _ => 8,
        }
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Group(false) => PUBLIC | STATIC | crate::java::classfile::VARARGS,
            Self::Pair | Self::Group(true) | Self::Adapt { .. } => PUBLIC | STATIC,
            Self::Abstract(hidden) => ABSTRACT | if hidden { PROTECTED } else { PUBLIC },
            Self::Exec(_) | Self::SetRaw(_) => PROTECTED | FINAL,
            Self::Raw
            | Self::ReadVoid
            | Self::Complete(false)
            | Self::RunAdapted
            | Self::Fork
            | Self::Invoke(_)
            | Self::Run => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract(_) => unreachable!(),
            Self::Init | Self::Reinitialize => {
                if matches!(self, Self::Reinitialize) {
                    store(class, 0, TASK_TAG, W::I32Const(0), code);
                }
                initialize(class, 0, 1, linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Adapt {
                callable,
                result,
                interruptible,
            } => {
                let scratch = if result { 2 } else { 1 };
                let task = linker.builtin_instance(builtin(SubmittedTask));
                nonnull(0, linker, code);
                code.extend([W::StructNewDefault(task), W::LocalSet(scratch)]);
                store(
                    task,
                    scratch,
                    INTERRUPTIBLE,
                    W::I32Const(i32::from(interruptible)),
                    code,
                );
                store(
                    task,
                    scratch,
                    IS_CALLABLE,
                    W::I32Const(i32::from(callable)),
                    code,
                );
                if result {
                    store(task, scratch, RESULT, W::LocalGet(1), code);
                }
                code.extend([W::LocalGet(scratch), cast(task), W::LocalGet(0)]);
                if callable && (!interruptible || linker.classes.target_release() < 25) {
                    code.push(W::StructNew(
                        linker.builtin_instance(builtin(AdaptedCallable)),
                    ));
                }
                code.push(W::StructSet {
                    struct_type_index: task,
                    field_index: ACTION,
                });
                initialize(task, scratch, scratch + 1, linker, code)?;
                code.push(W::LocalGet(scratch));
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Complete(write) => {
                let future = linker.classes.load_builtin(FUTURE_TASK);
                if write {
                    code.extend([
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::Call(protected(class, TASK, "setRawResult", VALUE, linker)?),
                    ]);
                }
                field(class, DELEGATE, 0, code);
                // The delegate holds completion state. get() reads the task's
                // raw result only after observing successful completion.
                code.extend([
                    W::RefNull(NULL_REF),
                    W::Call(protected(future, FUTURE_TASK, "set", VALUE, linker)?),
                ]);
            }
            Self::Exceptional => {
                let runtime = linker.exception(Builtin::RuntimeException);
                let error = linker.classes.load_builtin(Builtin::Error);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(runtime)),
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(error)),
                    W::I32Or,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                exceptions::wrap_cause(runtime, 1, linker, code)?;
                code.extend([W::LocalSet(1), W::End]);
                counted::fail(0, 1, 2, linker, code)?;
                return Ok(vec![PAYLOAD; 2]);
            }
            Self::Pair => return pair(linker, code),
            Self::Group(collection) => return group(class, collection, linker, code),
            Self::CallAdapted => {
                exceptions::open_catch(code);
                field(class, 0, 0, code);
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Sam(sam::CALLABLE),
                        "call",
                        GET,
                        linker,
                    )?),
                    W::Return,
                ]);
                exceptions::close_catch(code);
                let runtime = linker.exception(Builtin::RuntimeException);
                let exception = linker.classes.load_builtin(Builtin::Exception);
                code.extend([
                    W::LocalTee(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(runtime)),
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(exception)),
                    W::I32Eqz,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Throw(exceptions::TAG),
                    W::End,
                ]);
                exceptions::wrap_cause(runtime, 1, linker, code)?;
                code.push(W::Throw(exceptions::TAG));
                return Ok(vec![PAYLOAD]);
            }
            Self::Fork => {
                let current = static_call(class, TASK, "getPool", POOL, linker)?;
                let common = static_call(class, FORK_POOL, "commonPool", POOL, linker)?;
                code.extend([
                    W::Call(current),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(common),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                    W::LocalGet(0),
                    W::Call(virtual_call(FORK_POOL, "execute", EXECUTE_TASK, linker)?),
                    W::LocalGet(0),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Submit(submit, invoke) => {
                nonnull(1, linker, code);
                fork_queue::enqueue(class, false, linker, code)?;
                if submit || invoke {
                    code.push(W::LocalGet(1));
                }
                if invoke {
                    code.push(W::Call(virtual_call(TASK, "join", GET, linker)?));
                }
                return Ok(vec![PAYLOAD; 3]);
            }
            Self::Invoke(quiet) => {
                code.extend([
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(builtin(TaskComputation))),
                ]);
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Sam(sam::RUNNABLE),
                        "run",
                        "()V",
                        linker,
                    )?),
                    W::LocalGet(0),
                ]);
                let (name, desc) = if quiet {
                    ("quietlyJoin", "()V")
                } else {
                    ("join", GET)
                };
                code.push(W::Call(virtual_call(TASK, name, desc, linker)?));
            }
            Self::Run => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(TASK, "invoke", GET, linker)?),
                W::Drop,
            ]),
            Self::RunAdapted => {
                let interrupted =
                    static_call(class, Builtin::Thread, "interrupted", "()Z", linker)?;
                let clear = |code: &mut Vec<W<'static>>| {
                    field(class, INTERRUPTIBLE, 0, code);
                    code.extend([
                        W::If(BlockType::Empty),
                        W::Call(interrupted),
                        W::Drop,
                        W::End,
                    ]);
                };
                clear(code);
                let clear_on_exit = linker.classes.target_release() == 21;
                code.push(W::Block(BlockType::Empty));
                exceptions::open_catch(code);
                field(class, IS_CALLABLE, 0, code);
                code.extend([W::If(BlockType::Empty), W::LocalGet(0), cast(class)]);
                field(class, ACTION, 0, code);
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Sam(sam::CALLABLE),
                        "call",
                        GET,
                        linker,
                    )?),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: RESULT,
                    },
                    W::Else,
                ]);
                field(class, ACTION, 0, code);
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Sam(sam::RUNNABLE),
                        "run",
                        "()V",
                        linker,
                    )?),
                    W::End,
                ]);
                code.push(W::Br(2));
                exceptions::close_catch(code);
                code.push(W::LocalSet(1));
                field(class, REPORT_FAILURE, 0, code);
                code.extend([
                    W::If(BlockType::Empty),
                    W::Call(linker.current_thread()),
                    W::LocalSet(2),
                ]);
                crate::wasm::bytecode::threads::dispatch_uncaught(1, 2, 3, linker, code)?;
                code.push(W::End);
                if clear_on_exit {
                    clear(code);
                }
                code.extend([W::LocalGet(1), W::Throw(exceptions::TAG), W::End]);
                if clear_on_exit {
                    clear(code);
                }
                code.push(W::I32Const(1));
                return Ok(vec![PAYLOAD; 3]);
            }
            Self::RunComputation => {
                // runAndReset supplies runner ownership and interruption, while
                // exec() decides whether the owner actually completes.
                let task = linker.classes.load_builtin(TASK);
                let future = linker.classes.load_builtin(FUTURE_TASK);
                field(class, 0, 0, code);
                code.push(W::LocalSet(1));
                field(task, DELEGATE, 1, code);
                code.extend([
                    W::Call(protected(
                        future,
                        FUTURE_TASK,
                        "runAndReset",
                        "()Z",
                        linker,
                    )?),
                    W::Drop,
                ]);
                if linker.classes.target_release() >= 25 {
                    let submitted = linker.classes.load_builtin(builtin(SubmittedTask));
                    code.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(submitted)),
                        W::If(BlockType::Empty),
                    ]);
                    field(submitted, TIMER, 1, code);
                    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                    field(submitted, TIMER, 1, code);
                    code.extend([
                        W::I32Const(0),
                        W::Call(virtual_call(
                            Builtin::Concurrent(Class::Future),
                            "cancel",
                            "(Z)Z",
                            linker,
                        )?),
                        W::Drop,
                    ]);
                    store(submitted, 1, TIMER, W::RefNull(NULL_REF), code);
                    code.extend([W::End, W::End]);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Compute => {
                let task = linker.classes.load_builtin(TASK);
                field(class, 0, 0, code);
                code.push(W::LocalSet(1));
                exceptions::open_catch(code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(protected(task, TASK, "exec", "()Z", linker)?),
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(TASK, "quietlyComplete", "()V", linker)?),
                    W::End,
                    W::RefNull(NULL_REF),
                    W::Return,
                ]);
                exceptions::close_catch(code);
                code.push(W::LocalSet(2));
                counted::fail(1, 2, 3, linker, code)?;
                code.push(W::RefNull(NULL_REF));
                return Ok(vec![PAYLOAD; 4]);
            }
            Self::Exec(action) => {
                let (owner, desc) = if action {
                    (builtin(RecursiveAction), "()V")
                } else {
                    (builtin(RecursiveTask), GET)
                };
                if !action {
                    code.extend([W::LocalGet(0), cast(class)]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::Call(protected(class, owner, "compute", desc, linker)?),
                ]);
                if !action {
                    code.push(W::StructSet {
                        struct_type_index: class,
                        field_index: RESULT,
                    });
                }
                code.push(W::I32Const(1));
            }
            Self::Raw => field(class, RESULT, 0, code),
            Self::ReadVoid => code.push(W::RefNull(NULL_REF)),
            Self::SetRaw(write) => {
                if write {
                    store(class, 0, RESULT, W::LocalGet(1), code)
                }
            }
        }
        Ok(vec![])
    }
}

// Reinitialization replaces the completion state while retaining the same
// operation and raw result, including for tasks returned by pool.submit.
pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    task: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (future, init) = construct(class, FUTURE_TASK, CALLABLE_CTOR, linker)?;
    let computation = linker.builtin_instance(builtin(TaskComputation));
    code.extend([
        W::StructNewDefault(future),
        W::LocalTee(scratch),
        W::LocalGet(task),
        W::StructNew(computation),
        W::Call(init),
    ]);
    store(class, task, DELEGATE, W::LocalGet(scratch), code);
    store(class, task, fork_join::THROWER, W::RefNull(NULL_REF), code);
    Ok(())
}

pub(super) fn protected<R: Read + Seek>(
    class: u32,
    owner: Builtin,
    name: &str,
    desc: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .virtual_call(
            class,
            &MethodRef {
                class: owner.name().into(),
                name: name.into(),
                descriptor: desc.into(),
            },
            false,
        )?
        .0)
}

fn pair<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let legacy = linker.classes.target_release() <= 11;
    if !legacy {
        nonnull(0, linker, code);
    }
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            TASK,
            "fork",
            "()Ljava/util/concurrent/ForkJoinTask;",
            linker,
        )?),
        W::Drop,
    ]);
    if legacy {
        // Earlier JDKs fork the second task before even inspecting the first.
        nonnull(0, linker, code);
    } else {
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(TASK, "invoke", GET, linker)?),
        W::Drop,
    ]);
    if !legacy {
        code.push(W::Br(2));
        exceptions::close_catch(code);
        code.extend([
            W::LocalSet(2),
            W::LocalGet(1),
            W::I32Const(0),
            W::Call(virtual_call(TASK, "cancel", "(Z)Z", linker)?),
            W::Drop,
            W::LocalGet(2),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(TASK, "join", GET, linker)?),
        W::Drop,
    ]);
    Ok(vec![PAYLOAD])
}

// Invoke the first task locally, fork the others in reverse order, then join
// in encounter order. Keep the original exception while cancelling siblings.
fn group<R: Read + Seek>(
    class: u32,
    collection: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LEN: u32 = 1;
    const INDEX: u32 = 2;
    const ITEM: u32 = 3;
    const ERROR: u32 = 4;
    let legacy = linker.classes.target_release() <= 11;
    let list = Builtin::Collections(Collections::List);
    let array = linker
        .classes
        .load("[Ljava/util/concurrent/ForkJoinTask;")?;
    let refs = linker.classes.reference_array().expect("fork/join array");
    nonnull(0, linker, code);
    if collection {
        for kind in [list, Builtin::Collections(Collections::RandomAccess)] {
            let marker = linker.classes.load_builtin(kind);
            code.push(W::LocalGet(0));
            linker.type_test(marker, code);
        }
        code.extend([
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::I32Const(0),
            linker.new_array(array),
            W::Call(virtual_call(
                COLLECTION,
                "toArray",
                "([Ljava/lang/Object;)[Ljava/lang/Object;",
                linker,
            )?),
            W::Call(static_call(class, TASK, "invokeAll", TASKS, linker)?),
            W::LocalGet(0),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(virtual_call(list, "size", "()I", linker)?),
        ]);
    } else {
        code.extend([W::LocalGet(0), cast(refs), W::ArrayLen]);
    }
    let mut read = vec![W::LocalGet(0)];
    if collection {
        let task = linker.classes.load_builtin(TASK);
        read.extend([
            W::LocalGet(INDEX),
            W::Call(virtual_call(list, "get", "(I)Ljava/lang/Object;", linker)?),
            W::LocalTee(ITEM),
            W::RefIsNull,
            W::LocalGet(ITEM),
            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(task)),
            W::I32Or,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::ClassCastException, linker, &mut read);
        read.push(W::End);
    } else {
        read.extend([
            cast(refs),
            W::LocalGet(INDEX),
            W::ArrayGet(refs),
            W::LocalSet(ITEM),
        ]);
    }
    code.extend([
        W::LocalTee(LEN),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(INDEX),
    ]);
    code.extend_from_slice(&read);
    if legacy {
        // The original loop records a null entry but continues toward index 0.
        code.extend([
            W::LocalGet(ITEM),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(linker.exception(Builtin::NullPointerException)),
            W::LocalSet(ERROR),
            W::Br(1),
            W::End,
        ]);
    } else {
        nonnull(ITEM, linker, code);
    }
    code.extend([
        W::LocalGet(INDEX),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ITEM),
        W::Call(virtual_call(TASK, "invoke", GET, linker)?),
        W::Drop,
        W::Else,
        W::LocalGet(ITEM),
        W::Call(virtual_call(
            TASK,
            "fork",
            "()Ljava/util/concurrent/ForkJoinTask;",
            linker,
        )?),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(ERROR),
        W::End,
        W::I32Const(1),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LEN),
        W::I32GeU,
        W::BrIf(1),
    ]);
    code.extend_from_slice(&read);
    code.extend([
        W::LocalGet(ITEM),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(ITEM),
        W::Call(virtual_call(TASK, "join", GET, linker)?),
        W::Drop,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(ERROR),
        W::End,
        W::Else,
        W::LocalGet(ITEM),
        W::I32Const(0),
        W::Call(virtual_call(TASK, "cancel", "(Z)Z", linker)?),
        W::Drop,
        W::End,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    if collection {
        code.push(W::LocalGet(0));
    }
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}
