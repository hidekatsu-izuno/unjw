//! ExecutorService wrappers that expose no pool configuration methods.

use super::*;
use crate::wasm::bytecode::concurrent::executor::EXECUTOR_SERVICE;
use crate::wasm::bytecode::{link::CONSTRUCTOR, references::Class as Reference};

const SINGLE: &str = "()Ljava/util/concurrent/ExecutorService;";
const SINGLE_FACTORY: &str =
    "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;";
const WRAP: &str = "(Ljava/util/concurrent/ExecutorService;)Ljava/util/concurrent/ExecutorService;";
const SINGLE_SCHEDULED: &str = "()Ljava/util/concurrent/ScheduledExecutorService;";
const SINGLE_SCHEDULED_FACTORY: &str =
    "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;";
const WRAP_SCHEDULED: &str = "(Ljava/util/concurrent/ScheduledExecutorService;)Ljava/util/concurrent/ScheduledExecutorService;";
const INIT_DELEGATE: &str = "(Ljava/util/concurrent/ExecutorService;)V";
const INIT_SCHEDULED: &str = "(Ljava/util/concurrent/ScheduledExecutorService;)V";
const DELEGATE: u32 = 0;
const SCHEDULED_DELEGATE: u32 = 1;
const CLEANABLE: u32 = 1;
const EXECUTOR: u32 = 0;
const SHUTDOWN: &str = "()V";
const SHUTDOWN_NOW: &str = "()Ljava/util/List;";

type ForwardedMethod = (&'static str, &'static str, u32);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Operation {
    Single(bool),
    SingleScheduled(bool),
    Wrap(Kind),
    Init(Kind),
    Forward(Kind, &'static str, &'static str, u32),
    Finalize,
    AutoInit,
    AutoShutdown(bool),
    CleanExecutor,
}

pub(in crate::wasm::bytecode) const FORWARDED: &[ForwardedMethod] = &[
    ("execute", EXECUTE, 1),
    ("shutdown", "()V", 0),
    ("shutdownNow", "()Ljava/util/List;", 0),
    ("isShutdown", "()Z", 0),
    ("isTerminated", "()Z", 0),
    ("awaitTermination", WAIT, 2),
    (
        "submit",
        "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
        1,
    ),
    (
        "submit",
        "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;",
        2,
    ),
    (
        "submit",
        "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
        1,
    ),
    ("invokeAll", "(Ljava/util/Collection;)Ljava/util/List;", 1),
    (
        "invokeAll",
        "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/util/List;",
        3,
    ),
    ("invokeAny", "(Ljava/util/Collection;)Ljava/lang/Object;", 1),
    (
        "invokeAny",
        "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;",
        3,
    ),
];

pub(in crate::wasm::bytecode) const SCHEDULED: &[ForwardedMethod] = &[
    ("schedule", scheduled::SCHEDULE_RUNNABLE, 3),
    ("schedule", scheduled::SCHEDULE_CALLABLE, 3),
    ("scheduleAtFixedRate", scheduled::REPEAT, 4),
    ("scheduleWithFixedDelay", scheduled::REPEAT, 4),
];

const FACTORIES: &[(&str, &str, Operation)] = &[
    ("newSingleThreadExecutor", SINGLE, Operation::Single(false)),
    (
        "newSingleThreadExecutor",
        SINGLE_FACTORY,
        Operation::Single(true),
    ),
    (
        "unconfigurableExecutorService",
        WRAP,
        Operation::Wrap(Delegated),
    ),
    (
        "newSingleThreadScheduledExecutor",
        SINGLE_SCHEDULED,
        Operation::SingleScheduled(false),
    ),
    (
        "newSingleThreadScheduledExecutor",
        SINGLE_SCHEDULED_FACTORY,
        Operation::SingleScheduled(true),
    ),
    (
        "unconfigurableScheduledExecutorService",
        WRAP_SCHEDULED,
        Operation::Wrap(DelegatedScheduled),
    ),
];

fn delegate_methods(class: Class) -> Option<(Kind, &'static str, &'static [ForwardedMethod])> {
    match class {
        Class::Pool(Delegated) => Some((Delegated, INIT_DELEGATE, FORWARDED)),
        Class::Pool(DelegatedScheduled) => Some((DelegatedScheduled, INIT_SCHEDULED, SCHEDULED)),
        _ => None,
    }
}

impl Operation {
    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        match class {
            Class::Executors => FACTORIES.iter().find_map(|&(method, signature, op)| {
                ((method, signature) == (name, descriptor)).then_some(op)
            }),
            Class::Pool(FinalizableSingle) if (name, descriptor) == ("finalize", "()V") => {
                Some(Self::Finalize)
            }
            Class::Pool(AutoShutdownSingle) => match (name, descriptor) {
                (CONSTRUCTOR, INIT_DELEGATE) => Some(Self::AutoInit),
                ("shutdown", SHUTDOWN) => Some(Self::AutoShutdown(false)),
                ("shutdownNow", SHUTDOWN_NOW) => Some(Self::AutoShutdown(true)),
                _ => None,
            },
            Class::Pool(AutoShutdownAction) if (name, descriptor) == ("run", "()V") => {
                Some(Self::CleanExecutor)
            }
            _ => delegate_methods(class).and_then(|(kind, ctor, methods)| {
                if (name, descriptor) == ("<init>", ctor) {
                    Some(Self::Init(kind))
                } else {
                    methods.iter().find_map(|&(method, signature, args)| {
                        ((method, signature) == (name, descriptor))
                            .then_some(Self::Forward(kind, method, signature, args))
                    })
                }
            }),
        }
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        FACTORIES
            .iter()
            .filter(move |_| class == Class::Executors)
            .map(|&(name, descriptor, _)| (name, descriptor))
            .chain(
                delegate_methods(class)
                    .into_iter()
                    .flat_map(|(_, ctor, methods)| {
                        std::iter::once(("<init>", ctor)).chain(
                            methods
                                .iter()
                                .map(|&(name, descriptor, _)| (name, descriptor)),
                        )
                    }),
            )
            .chain((class == Class::Pool(FinalizableSingle)).then_some(("finalize", "()V")))
            .chain(
                [
                    (CONSTRUCTOR, INIT_DELEGATE),
                    ("shutdown", SHUTDOWN),
                    ("shutdownNow", SHUTDOWN_NOW),
                ]
                .into_iter()
                .filter(move |_| class == Class::Pool(AutoShutdownSingle)),
            )
            .chain((class == Class::Pool(AutoShutdownAction)).then_some(("run", "()V")))
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::AutoShutdown(true) => 25,
            Self::AutoInit | Self::AutoShutdown(false) | Self::CleanExecutor => 21,
            _ => 8,
        }
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Single(_) | Self::SingleScheduled(_) | Self::Wrap(_) => PUBLIC | STATIC,
            Self::Init(_) | Self::AutoInit => 0,
            Self::Finalize => PROTECTED,
            Self::Forward(..) | Self::AutoShutdown(_) | Self::CleanExecutor => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        owner: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Single(factory) => single(owner, factory, linker, code),
            Self::SingleScheduled(factory) => {
                let locals = scheduled::construct_pool(owner, factory, true, linker, code)?;
                let wrapper = linker.builtin_instance(builtin(DelegatedScheduled));
                let pool = u32::from(factory);
                code.extend([W::LocalGet(pool), W::StructNew(wrapper)]);
                Ok(locals)
            }
            Self::Wrap(kind) => {
                nonnull(0, linker, code);
                let wrapper = linker.builtin_instance(builtin(kind));
                code.push(W::LocalGet(0));
                if kind == DelegatedScheduled {
                    code.push(W::LocalGet(0));
                }
                code.push(W::StructNew(wrapper));
                Ok(Vec::new())
            }
            Self::Init(kind) => {
                store(owner, 0, DELEGATE, W::LocalGet(1), code);
                if kind == DelegatedScheduled {
                    store(owner, 0, SCHEDULED_DELEGATE, W::LocalGet(1), code);
                }
                Ok(Vec::new())
            }
            Self::Forward(kind, name, descriptor, count) => {
                let (slot, contract) = match (kind, name) {
                    (DelegatedScheduled, _) => (SCHEDULED_DELEGATE, builtin(ScheduledService)),
                    (_, "execute") => (DELEGATE, Builtin::Sam(sam::EXECUTOR)),
                    _ => (DELEGATE, EXECUTOR_SERVICE),
                };
                field(owner, slot, 0, code);
                code.extend((1..=count).map(W::LocalGet));
                code.push(W::Call(virtual_call(contract, name, descriptor, linker)?));
                Ok(Vec::new())
            }
            Self::Finalize => {
                field(owner, DELEGATE, 0, code);
                code.push(W::Call(virtual_call(
                    EXECUTOR_SERVICE,
                    "shutdown",
                    "()V",
                    linker,
                )?));
                Ok(Vec::new())
            }
            Self::AutoInit => init_auto_shutdown(owner, linker, code),
            Self::AutoShutdown(immediate) => shutdown_and_clean(owner, immediate, linker, code),
            Self::CleanExecutor => {
                field(owner, EXECUTOR, 0, code);
                code.extend([
                    W::Call(virtual_call(EXECUTOR_SERVICE, "isShutdown", "()Z", linker)?),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                field(owner, EXECUTOR, 0, code);
                code.extend([
                    W::Call(virtual_call(
                        EXECUTOR_SERVICE,
                        "shutdown",
                        SHUTDOWN,
                        linker,
                    )?),
                    W::End,
                ]);
                Ok(Vec::new())
            }
        }
    }
}

fn single<R: Read + Seek>(
    caller: u32,
    supplied_factory: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let pool = u32::from(supplied_factory);
    let queue = pool + 1;
    let (pool_class, init_pool) = construct(caller, builtin(Pool), INIT_FACTORY, linker)?;
    let (queue_class, init_queue) = construct(caller, LINKED_QUEUE, "()V", linker)?;
    let unit = linker.object_constant(UNIT, "MILLISECONDS");
    code.extend([
        W::StructNewDefault(pool_class),
        W::LocalTee(pool),
        W::I32Const(1),
        W::I32Const(1),
        W::I64Const(0),
        W::Call(linker.initialize(unit.owner)),
        W::GlobalGet(unit.index),
        W::StructNewDefault(queue_class),
        W::LocalTee(queue),
        W::Call(init_queue),
        W::LocalGet(queue),
        if supplied_factory {
            W::LocalGet(0)
        } else {
            W::Call(default_factory(linker)?)
        },
        W::Call(init_pool),
    ]);
    if linker.classes.target_release() >= 21 {
        let (wrapper, constructor) =
            construct(caller, builtin(AutoShutdownSingle), INIT_DELEGATE, linker)?;
        code.extend([
            W::StructNewDefault(wrapper),
            W::LocalTee(queue),
            W::LocalGet(pool),
            W::Call(constructor),
            W::LocalGet(queue),
        ]);
    } else {
        let wrapper = linker.builtin_instance(builtin(FinalizableSingle));
        code.extend([W::LocalGet(pool), W::StructNew(wrapper)]);
        let object = linker.classes.load_builtin(Builtin::Object);
        let registration = linker.construct(
            caller,
            &MethodRef {
                class: Builtin::Object.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            object,
            wrapper,
        )?;
        if let Some(register) = registration {
            code.extend([W::LocalTee(pool), W::Call(register), W::LocalGet(pool)]);
        }
    }
    Ok(vec![PAYLOAD; 2])
}

fn init_auto_shutdown<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let cleaner = linker.call(
        class,
        &MethodRef {
            class: Builtin::Reference(Reference::CleanerFactory).name().into(),
            name: "cleaner".into(),
            descriptor: "()Ljava/lang/ref/Cleaner;".into(),
        },
        false,
    )?;
    let register = virtual_call(
        Builtin::Reference(Reference::Cleaner),
        "register",
        "(Ljava/lang/Object;Ljava/lang/Runnable;)Ljava/lang/ref/Cleaner$Cleanable;",
        linker,
    )?;
    let action = linker.builtin_instance(builtin(AutoShutdownAction));
    store(class, 0, DELEGATE, W::LocalGet(1), code);
    code.extend([
        W::Call(cleaner),
        W::LocalGet(0),
        W::LocalGet(1),
        W::StructNew(action),
        W::Call(register),
        W::LocalSet(2),
    ]);
    store(class, 0, CLEANABLE, W::LocalGet(2), code);
    Ok(vec![PAYLOAD])
}

fn shutdown_and_clean<R: Read + Seek>(
    class: u32,
    immediate: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (name, descriptor) = if immediate {
        ("shutdownNow", SHUTDOWN_NOW)
    } else {
        ("shutdown", SHUTDOWN)
    };
    field(class, DELEGATE, 0, code);
    code.push(W::Call(virtual_call(
        EXECUTOR_SERVICE,
        name,
        descriptor,
        linker,
    )?));
    if immediate {
        code.push(W::LocalSet(1));
    }
    field(class, CLEANABLE, 0, code);
    code.push(W::Call(virtual_call(
        Builtin::Reference(Reference::Cleanable),
        "clean",
        "()V",
        linker,
    )?));
    if immediate {
        code.push(W::LocalGet(1));
        Ok(vec![PAYLOAD])
    } else {
        Ok(Vec::new())
    }
}
