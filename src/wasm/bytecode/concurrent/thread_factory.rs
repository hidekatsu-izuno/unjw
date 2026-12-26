//! Executors' default platform-thread factory.

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{Instruction as W, ValType};

use crate::java::classfile::{MethodRef, PRIVATE, PUBLIC, STATIC};

use super::Class::{
    ActionAdapter, CheckedActionAdapter, LoaderCallable, PrivilegedCallable, RunnableAdapter,
};
use super::{Builtin, Class, Linker, PAYLOAD, Value};
use crate::wasm::bytecode::{
    concat,
    documents::nonnull,
    documents::{cast, field, virtual_call},
    exceptions,
    link::CONSTRUCTOR,
    link::NULL_REF,
    sam::Sam,
    threads::group::NORMAL_PRIORITY,
};

const FACTORY: Builtin = Builtin::Concurrent(Class::DefaultThreadFactory);
const GROUP: u32 = 0;
const PREFIX: u32 = 1;
const SEQUENCE: u32 = 2;
const FACTORY_RETURN: &str = "()Ljava/util/concurrent/ThreadFactory;";
const THREAD_CONSTRUCTOR: &str =
    "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;J)V";
const THREAD_RETURN: &str = "(Ljava/lang/Runnable;)Ljava/lang/Thread;";

const CONTEXT: u32 = 3;
const PRIVILEGED: u32 = 4;
const WRAP: &str = "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Callable;";
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(super) enum Method {
    UtilityConstructor,
    Factory(bool),
    Adapt(Class, bool),
    Call(Class),
    Run,
    Init,
    Thread,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Executors, "<init>", "()V") => Self::UtilityConstructor,
        (Class::Executors, "defaultThreadFactory", FACTORY_RETURN) => Self::Factory(false),
        (Class::Executors, "privilegedThreadFactory", FACTORY_RETURN) => Self::Factory(true),
        (Class::Executors, "callable", "(Ljava/lang/Runnable;)Ljava/util/concurrent/Callable;") => Self::Adapt(RunnableAdapter,false),
        (Class::Executors, "callable", "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Callable;") => Self::Adapt(RunnableAdapter,true),
        (Class::Executors, "callable", "(Ljava/security/PrivilegedAction;)Ljava/util/concurrent/Callable;") => Self::Adapt(ActionAdapter,false),
        (Class::Executors, "callable", "(Ljava/security/PrivilegedExceptionAction;)Ljava/util/concurrent/Callable;") => Self::Adapt(CheckedActionAdapter,false),
        (Class::Executors, "privilegedCallable", WRAP) => Self::Adapt(PrivilegedCallable,false),
        (Class::Executors, "privilegedCallableUsingCurrentClassLoader", WRAP) => Self::Adapt(LoaderCallable,false),
        (RunnableAdapter | ActionAdapter | CheckedActionAdapter | PrivilegedCallable | LoaderCallable, "call", "()Ljava/lang/Object;") => Self::Call(class),
        (Class::LoaderRunnable, "run", "()V") => Self::Run,
        (Class::DefaultThreadFactory, "<init>", "()V") => Self::Init,
        (Class::DefaultThreadFactory, "newThread", THREAD_RETURN) => Self::Thread,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::UtilityConstructor => PRIVATE,
            Self::Adapt(..) | Self::Factory(_) => PUBLIC | STATIC,
            Self::Call(_) | Self::Run => PUBLIC,
            Self::Init => 0,
            Self::Thread => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::UtilityConstructor => Ok(Vec::new()),
            Self::Adapt(kind, result) => {
                nonnull(0, linker, code);
                code.push(W::LocalGet(0));
                if result {
                    code.push(W::LocalGet(1));
                } else if kind == LoaderCallable {
                    capture_loader(linker, code)?;
                } else {
                    code.push(W::RefNull(NULL_REF));
                }
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Concurrent(kind)),
                ));
                Ok(Vec::new())
            }
            Self::Call(kind) => invoke_adapter(kind, class, linker, code),
            Self::Factory(privileged) => {
                let (factory, init) = constructor(class, FACTORY, "()V", linker)?;
                code.extend([
                    W::Call(linker.initialize(factory)),
                    W::StructNewDefault(factory),
                    W::LocalTee(0),
                    W::Call(init),
                ]);
                if privileged {
                    code.extend([W::LocalGet(0), cast(factory)]);
                    capture_loader(linker, code)?;
                    code.push(W::StructSet {
                        struct_type_index: factory,
                        field_index: CONTEXT,
                    });
                    code.extend([
                        W::LocalGet(0),
                        cast(factory),
                        W::I32Const(1),
                        W::StructSet {
                            struct_type_index: factory,
                            field_index: PRIVILEGED,
                        },
                    ]);
                }
                code.push(W::LocalGet(0));
                Ok(vec![PAYLOAD])
            }
            Self::Init => {
                let current = linker.current_thread();
                let group = virtual_call(
                    Builtin::Thread,
                    "getThreadGroup",
                    "()Ljava/lang/ThreadGroup;",
                    linker,
                )?;
                let decimal = decimal(class, linker)?;
                let pool = linker.builtin_global(
                    "java/util/concurrent/Executors$DefaultThreadFactory/poolNumber",
                    Value::Int,
                );
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::Call(current),
                    W::Call(group),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: GROUP,
                    },
                    W::GlobalGet(pool),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalTee(1),
                    W::GlobalSet(pool),
                    W::LocalGet(0),
                    cast(class),
                    W::Call(concat::word("pool-", linker)),
                    W::LocalGet(1),
                    W::Call(decimal),
                    W::Call(concat::word("-thread-", linker)),
                    W::Call(linker.concatenate_strings(3)),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: PREFIX,
                    },
                ]);
                Ok(vec![ValType::I32])
            }
            Self::Run => {
                code.push(W::Call(linker.current_thread()));
                field(class, 1, 0, code);
                code.push(W::Call(set_loader(linker)?));
                field(class, 0, 0, code);
                code.push(W::Call(virtual_call(
                    Builtin::Sam(crate::wasm::bytecode::sam::RUNNABLE),
                    "run",
                    "()V",
                    linker,
                )?));
                Ok(Vec::new())
            }
            Self::Thread => {
                let (thread, init) =
                    constructor(class, Builtin::Thread, THREAD_CONSTRUCTOR, linker)?;
                let decimal = decimal(class, linker)?;
                let daemon = virtual_call(Builtin::Thread, "setDaemon", "(Z)V", linker)?;
                let priority = virtual_call(Builtin::Thread, "setPriority", "(I)V", linker)?;
                code.extend([W::LocalGet(0), cast(class)]);
                field(class, SEQUENCE, 0, code);
                code.extend([
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalTee(3),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: SEQUENCE,
                    },
                    W::Call(linker.initialize(thread)),
                    W::StructNewDefault(thread),
                    W::LocalTee(2),
                ]);
                field(class, GROUP, 0, code);
                // Inherit the creator's loader until run() starts.
                field(class, PRIVILEGED, 0, code);
                code.extend([
                    W::If(wasm_encoder::BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                ]);
                field(class, CONTEXT, 0, code);
                code.extend([
                    W::StructNew(
                        linker.builtin_instance(Builtin::Concurrent(Class::LoaderRunnable)),
                    ),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                ]);
                field(class, PREFIX, 0, code);
                code.extend([
                    W::LocalGet(3),
                    W::Call(decimal),
                    W::Call(linker.concatenate_strings(2)),
                    W::I64Const(0),
                    W::Call(init),
                    W::LocalGet(2),
                    W::I32Const(0),
                    W::Call(daemon),
                    W::LocalGet(2),
                    W::I32Const(NORMAL_PRIORITY),
                    W::Call(priority),
                ]);
                code.push(W::LocalGet(2));
                Ok(vec![PAYLOAD, ValType::I32])
            }
        }
    }
}

fn constructor<R: Read + Seek>(
    caller: u32,
    builtin: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let class = linker.builtin_instance(builtin);
    let init = linker
        .construct(
            caller,
            &MethodRef {
                class: builtin.name().into(),
                name: CONSTRUCTOR.into(),
                descriptor: descriptor.into(),
            },
            class,
            class,
        )?
        .with_context(|| format!("{} constructor for the thread factory", builtin.name()))?;
    Ok((class, init))
}

fn decimal<R: Read + Seek>(caller: u32, linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        caller,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )
}

fn capture_loader<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get = virtual_call(
        Builtin::Thread,
        "getContextClassLoader",
        "()Ljava/lang/ClassLoader;",
        linker,
    )?;
    code.extend([W::Call(linker.current_thread()), W::Call(get)]);
    Ok(())
}

fn set_loader<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(
        Builtin::Thread,
        "setContextClassLoader",
        "(Ljava/lang/ClassLoader;)V",
        linker,
    )
}

fn invoke_adapter<R: Read + Seek>(
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let sam = Sam::by_name(match kind {
        RunnableAdapter => "java/lang/Runnable",
        ActionAdapter => "java/security/PrivilegedAction",
        CheckedActionAdapter => "java/security/PrivilegedExceptionAction",
        _ => "java/util/concurrent/Callable",
    })
    .expect("executor callback");
    let target = virtual_call(Builtin::Sam(sam), sam.method, sam.descriptor, linker)?;
    if kind != LoaderCallable {
        field(class, 0, 0, code);
        code.push(W::Call(target));
        if kind == RunnableAdapter {
            field(class, 1, 0, code);
        }
        return Ok(Vec::new());
    }

    // Restore the invoking thread's context even if the callback throws.
    let set = set_loader(linker)?;
    capture_loader(linker, code)?;
    code.extend([W::LocalSet(1), W::Call(linker.current_thread())]);
    field(class, 1, 0, code);
    code.extend([W::Call(set), W::Block(wasm_encoder::BlockType::Empty)]);
    exceptions::open_catch(code);
    field(class, 0, 0, code);
    code.extend([W::Call(target), W::LocalSet(2), W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(3),
        W::End,
        W::Call(linker.current_thread()),
        W::LocalGet(1),
        W::Call(set),
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(wasm_encoder::BlockType::Empty),
        W::LocalGet(3),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![PAYLOAD; 3])
}
