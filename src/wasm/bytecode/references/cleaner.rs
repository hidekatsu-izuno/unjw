//! Java Cleaner and the phantom registrations owned by its daemon.

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, FINAL, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC},
    wasm::{
        archive_runtime::Import,
        bytecode::{
            Body, Value, concat,
            documents::virtual_call,
            exceptions::{self, Builtin, PAYLOAD},
            link::{CONSTRUCTOR, Linker, NULL_REF},
            resource::SYSTEM,
            sam, threads,
        },
    },
};

use super::{Class, REFERENCE_FIELDS, get, put};
use Class::{
    Cleanable, Cleaner, CleanerAction, CleanerFactory, CleanerPhantom, CleanerSentinel,
    CleanerState, Queue,
};

const CLEANER_IMPL: u32 = 0;
const QUEUE: u32 = 0;
const HEAD: u32 = 1;
const DEFAULT_THREAD: u32 = 2;
const OWNER: u32 = REFERENCE_FIELDS.len() as u32;
const PREVIOUS: u32 = OWNER + 1;
const NEXT: u32 = PREVIOUS + 1;
const ACTION: u32 = NEXT + 1;
const CLEAN: &str = "()V";
const CREATE: &str = "()Ljava/lang/ref/Cleaner;";
const CREATE_WITH_FACTORY: &str = "(Ljava/util/concurrent/ThreadFactory;)Ljava/lang/ref/Cleaner;";
const REGISTER: &str = "(Ljava/lang/Object;Ljava/lang/Runnable;)Ljava/lang/ref/Cleaner$Cleanable;";
const TRACK: &str = "(Ljava/lang/Object;Ljava/lang/ref/Cleaner;)V";
const ACTION_CTOR: &str = "(Ljava/lang/Object;Ljava/lang/ref/Cleaner;Ljava/lang/Runnable;)V";
const SENTINEL_CTOR: &str = "(Ljava/lang/ref/Cleaner;)V";
const TIMED_REMOVE: &str = "(J)Ljava/lang/ref/Reference;";

const fn builtin(class: Class) -> Builtin {
    Builtin::Reference(class)
}

pub(super) const fn fields(class: Class) -> &'static [ValType] {
    match class {
        Cleaner | CleanerAction => &[PAYLOAD],
        CleanerState => &[PAYLOAD, PAYLOAD, ValType::I32],
        CleanerPhantom => &[PAYLOAD, PAYLOAD, PAYLOAD],
        _ => &[],
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Create(bool),
    Common,
    Init,
    Register,
    Run,
    Track,
    InitAction,
    InitSentinel,
    Abstract,
    Perform(bool),
    Remove(bool),
    Unsupported(&'static str, bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Cleaner, "create", CREATE | CREATE_WITH_FACTORY) => Self::Create(descriptor == CREATE_WITH_FACTORY),
        (CleanerFactory, "cleaner", CREATE) => Self::Common,
        (Cleaner, "<init>", "()V") => Self::Init,
        (Cleaner, "register", REGISTER) => Self::Register,
        (CleanerState, "run", CLEAN) => Self::Run,
        (CleanerPhantom, "<init>", TRACK) => Self::Track,
        (CleanerAction, "<init>", ACTION_CTOR) => Self::InitAction,
        (CleanerSentinel, "<init>", SENTINEL_CTOR) => Self::InitSentinel,
        (Cleanable, "clean", CLEAN) => Self::Abstract,
        (CleanerPhantom, "performCleanup", CLEAN) => Self::Abstract,
        (CleanerPhantom, "clean" | "clear", CLEAN) => Self::Remove(name == "clean"),
        (CleanerAction | CleanerSentinel, "performCleanup", CLEAN) => Self::Perform(class == CleanerAction),
        (CleanerPhantom, "enqueue", "()Z") => Self::Unsupported("enqueue", true),
        (CleanerPhantom, "isEnqueued", "()Z") => Self::Unsupported("isEnqueued", true),
        (CleanerAction, "get", "()Ljava/lang/Object;") => Self::Unsupported("get", false),
        (CleanerAction, "clear", CLEAN) => Self::Unsupported("clear", false),
    }

    pub(super) fn access(self, class: Class) -> u16 {
        match self {
            Self::Create(_) | Self::Common => PUBLIC | STATIC,
            Self::Init => PRIVATE,
            Self::InitSentinel => 0,
            Self::Abstract if class == CleanerPhantom => PROTECTED | ABSTRACT,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Perform(_) => PROTECTED,
            Self::Remove(true) | Self::Unsupported(_, true) => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Create(factory) => create(class, factory, false, linker, &mut code)?,
            Self::Common => {
                let cleaner = linker.builtin_instance(builtin(Cleaner));
                let shared = linker.builtin_global(
                    "jdk/internal/ref/CleanerFactory/commonCleaner",
                    Value::Ref(cleaner),
                );
                code.extend([W::GlobalGet(shared), W::RefIsNull, W::If(BlockType::Empty)]);
                let locals = create(cleaner, false, true, linker, &mut code)?;
                code.extend([W::GlobalSet(shared), W::End, W::GlobalGet(shared)]);
                locals
            }
            Self::Init => init(class, linker, &mut code)?,
            Self::Register => register(class, linker, &mut code)?,
            Self::Run => run(class, linker, &mut code)?,
            Self::Track => track(class, linker, &mut code),
            Self::InitAction | Self::InitSentinel => {
                let action = matches!(self, Self::InitAction);
                let (_, track) = constructor(class, builtin(CleanerPhantom), TRACK, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(if action { 2 } else { 1 }),
                    W::Call(track),
                ]);
                if action {
                    put(class, 0, ACTION, W::LocalGet(3), &mut code);
                }
                Vec::new()
            }
            Self::Abstract => unreachable!("abstract cleaning operation"),
            Self::Perform(action) => {
                if action {
                    code.extend(get(class, 0, ACTION));
                    code.push(W::Call(virtual_call(
                        Builtin::Sam(sam::RUNNABLE),
                        "run",
                        CLEAN,
                        linker,
                    )?));
                }
                Vec::new()
            }
            Self::Remove(clean) => remove(class, clean, linker, &mut code)?,
            Self::Unsupported(name, _) => {
                let message = concat::word(name, linker);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::UnsupportedOperationException),
                    W::Call(message),
                    &mut code,
                );
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn init<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (queue, init) = constructor(class, builtin(Queue), "()V", linker)?;
    let state = linker.builtin_instance(builtin(CleanerState));
    code.extend([
        W::StructNewDefault(queue),
        W::LocalTee(1),
        W::Call(init),
        W::LocalGet(1),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::StructNew(state),
        W::LocalSet(1),
    ]);
    put(class, 0, CLEANER_IMPL, W::LocalGet(1), code);
    Ok(vec![PAYLOAD])
}

fn create<R: Read + Seek>(
    class: u32,
    factory: bool,
    common: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if factory {
        require(0, "threadFactory", linker, code);
    }
    let cleaner = u32::from(factory);
    let state_local = cleaner + 1;
    let worker = state_local + 1;
    let (_, init) = constructor(class, builtin(Cleaner), "()V", linker)?;
    let state = linker.builtin_instance(builtin(CleanerState));
    let (sentinel, start_tracking) =
        constructor(state, builtin(CleanerSentinel), SENTINEL_CTOR, linker)?;
    code.extend([
        W::StructNewDefault(class),
        W::LocalTee(cleaner),
        W::Call(init),
        W::StructNewDefault(sentinel),
        W::LocalGet(cleaner),
        W::Call(start_tracking),
    ]);
    code.extend(get(class, cleaner, CLEANER_IMPL));
    code.push(W::LocalSet(state_local));
    if factory {
        let new_thread = virtual_call(
            Builtin::Sam(sam::THREAD_FACTORY),
            "newThread",
            "(Ljava/lang/Runnable;)Ljava/lang/Thread;",
            linker,
        )?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(state_local),
            W::Call(new_thread),
        ]);
        exceptions::check_nonnull(
            code,
            worker,
            linker.exception(Builtin::NullPointerException),
        );
    } else {
        put(state, state_local, DEFAULT_THREAD, W::I32Const(1), code);
        create_default_thread(class, state_local, worker, common, linker, code)?;
        code.push(W::LocalGet(worker));
    }
    code.extend([
        W::LocalSet(worker),
        W::LocalGet(worker),
        W::I32Const(1),
        W::Call(virtual_call(Builtin::Thread, "setDaemon", "(Z)V", linker)?),
        W::LocalGet(worker),
        W::Call(virtual_call(Builtin::Thread, "start", "()V", linker)?),
        W::LocalGet(cleaner),
    ]);
    Ok(vec![PAYLOAD; 3])
}

fn create_default_thread<R: Read + Seek>(
    caller: u32,
    state: u32,
    worker: u32,
    common: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (thread, init) = constructor(
        caller,
        Builtin::Thread,
        "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;JZ)V",
        linker,
    )?;
    let names = (!common).then(|| {
        linker.builtin_global("java/lang/ref/Cleaner/threadNumber", Value::Int)
    });
    code.extend([
        W::StructNewDefault(thread),
        W::LocalTee(worker),
        W::RefNull(NULL_REF),
        W::LocalGet(state),
    ]);
    if let Some(names) = names {
        let decimal = linker.call(
            caller,
            &MethodRef {
                class: "java/lang/String".into(),
                name: "valueOf".into(),
                descriptor: "(I)Ljava/lang/String;".into(),
            },
            false,
        )?;
        code.extend([
            W::Call(concat::word("Cleaner-", linker)),
            W::GlobalGet(names),
            W::Call(decimal),
            W::Call(linker.concatenate_strings(2)),
        ]);
    } else {
        code.push(W::Call(concat::word("Common-Cleaner", linker)));
    }
    code.extend([W::I64Const(0), W::I32Const(0), W::Call(init)]);
    if let Some(names) = names {
        code.extend([
            W::GlobalGet(names),
            W::I32Const(1),
            W::I32Add,
            W::GlobalSet(names),
        ]);
    }
    code.extend([
        W::LocalGet(worker),
        W::I32Const(8),
        W::Call(virtual_call(
            Builtin::Thread,
            "setPriority",
            "(I)V",
            linker,
        )?),
    ]);
    put(
        thread,
        worker,
        threads::LOADER,
        if common {
            W::RefNull(NULL_REF)
        } else {
            W::Call(linker.loader(SYSTEM))
        },
        code,
    );
    Ok(())
}

fn register<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require(1, "obj", linker, code);
    require(2, "action", linker, code);
    let (registration, init) = constructor(class, builtin(CleanerAction), ACTION_CTOR, linker)?;
    code.extend([
        W::StructNewDefault(registration),
        W::LocalTee(3),
        W::LocalGet(1),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(init),
        W::LocalGet(3),
    ]);
    Ok(vec![PAYLOAD])
}

fn track<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    require(1, "referent", linker, code);
    require(2, "cleaner", linker, code);
    let cleaner = linker.builtin_instance(builtin(Cleaner));
    let state = linker.builtin_instance(builtin(CleanerState));
    code.extend(get(cleaner, 2, CLEANER_IMPL));
    code.push(W::LocalSet(3));
    code.extend(get(state, 3, QUEUE));
    code.push(W::LocalSet(4));
    super::register_reference(Some(4), Import::PhantomReference, linker, code);

    put(class, 0, OWNER, W::LocalGet(3), code);
    code.extend(get(state, 3, HEAD));
    code.push(W::LocalSet(4));
    put(class, 0, NEXT, W::LocalGet(4), code);
    code.extend([
        W::LocalGet(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    put(class, 4, PREVIOUS, W::LocalGet(0), code);
    code.push(W::End);
    put(state, 3, HEAD, W::LocalGet(0), code);
    let fence = linker.import(Import::ReachabilityFence);
    code.extend([
        W::LocalGet(1),
        W::Call(fence),
        W::LocalGet(2),
        W::Call(fence),
    ]);
    vec![PAYLOAD; 2]
}

fn remove<R: Read + Seek>(
    class: u32,
    clean: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let state = linker.builtin_instance(builtin(CleanerState));
    code.extend(get(class, 0, OWNER));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    code.extend(get(class, 0, NEXT));
    code.push(W::LocalSet(2));
    code.extend(get(class, 0, PREVIOUS));
    code.extend([W::LocalTee(3), W::RefIsNull, W::If(BlockType::Empty)]);
    put(state, 1, HEAD, W::LocalGet(2), code);
    code.push(W::Else);
    put(class, 3, NEXT, W::LocalGet(2), code);
    code.extend([
        W::End,
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    put(class, 2, PREVIOUS, W::LocalGet(3), code);
    code.push(W::End);
    for member in [OWNER, PREVIOUS, NEXT] {
        put(class, 0, member, W::RefNull(NULL_REF), code);
    }
    code.extend(get(class, 0, super::HANDLE));
    code.push(W::Call(linker.import(Import::WeakClear)));
    if clean {
        let target = MethodRef {
            class: builtin(CleanerPhantom).name().into(),
            name: "performCleanup".into(),
            descriptor: CLEAN.into(),
        };
        let operation = linker.virtual_call(class, &target, false)?.0;
        code.extend([W::LocalGet(0), W::Call(operation)]);
    }
    Ok(vec![PAYLOAD; 3])
}

fn run<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let thread = linker.builtin_instance(Builtin::Thread);
    // init() creates this private queue with exactly ReferenceQueue's layout.
    // Suspend the daemon directly on its scheduler, without a host callback.
    let queue = linker.builtin_instance(builtin(Queue));
    let (remove, _) = linker.special_call(
        queue,
        &MethodRef {
            class: builtin(Queue).name().into(),
            name: "remove".into(),
            descriptor: TIMED_REMOVE.into(),
        },
        false,
    )?;
    let clean = virtual_call(builtin(Cleanable), "clean", CLEAN, linker)?;
    code.push(W::Loop(BlockType::Empty));
    code.extend(get(class, 0, HEAD));
    code.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
    code.extend(get(class, 0, DEFAULT_THREAD));
    code.extend([
        W::If(BlockType::Empty),
        W::Call(linker.current_thread()),
        W::LocalSet(1),
    ]);
    for member in [threads::THREAD_LOCALS, threads::INHERITABLE_LOCALS] {
        put(thread, 1, member, W::RefNull(NULL_REF), code);
    }
    code.push(W::End);
    exceptions::open_catch(code);
    code.extend(get(class, 0, QUEUE));
    code.extend([
        W::I64Const(60_000),
        W::Call(remove),
        W::LocalTee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(clean),
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([W::Drop, W::Br(0), W::End]);
    Ok(vec![PAYLOAD])
}

fn require<R: Read + Seek>(
    local: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(concat::word(name, linker)),
        code,
    );
    code.push(W::End);
}

fn constructor<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let class = linker.builtin_instance(owner);
    let reference = MethodRef {
        class: owner.name().into(),
        name: CONSTRUCTOR.into(),
        descriptor: descriptor.into(),
    };
    let init = linker
        .construct(caller, &reference, class, class)?
        .with_context(|| format!("missing {} constructor for cleaning", owner.name()))?;
    Ok((class, init))
}
