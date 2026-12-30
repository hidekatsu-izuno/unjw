//! Java thread objects and calls into the cooperative scheduler.

pub(super) mod builder;
pub(super) mod contention;
pub(super) mod counts;
pub(super) mod group;
pub(super) mod local;
pub(super) mod lock_support;
pub(super) mod scheduler;
pub(super) mod shutdown;
mod stop;
mod trace;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{FINAL, PUBLIC, STATIC};

use self::scheduler::Operation;
use super::{
    Body, Value, concat,
    documents::{field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
};

pub(super) const LOADER: u32 = 0;
pub(super) const NAME: u32 = 1;
pub(super) const TARGET: u32 = 2;
pub(super) const ID: u32 = 3;
pub(super) const DAEMON: u32 = 4;
pub(super) const STATE: u32 = 5;
pub(super) const INTERRUPTED: u32 = 6;
pub(super) const WAIT_TARGET: u32 = 7;
pub(super) const DEADLINE: u32 = 8;
pub(super) const WAIT_INTERRUPTED: u32 = 9;
pub(super) const THREAD_LOCALS: u32 = 10;
pub(super) const INHERITABLE_LOCALS: u32 = 11;
pub(super) const GROUP: u32 = 12;
pub(super) const PRIORITY: u32 = 13;
const STACK_TRACE: u32 = 14;
const PARK_PERMIT: u32 = 15;
const PARK_BLOCKER: u32 = 16;
pub(super) const WAITING_SYNCHRONIZER: u32 = 17;
pub(super) const START_ORDER: u32 = 18;
const HANDLER: u32 = 19;
pub(super) const RANDOM_SEED: u32 = 20;
pub(super) const RANDOM_INITIALIZED: u32 = 21;
const STOP_REQUEST: u32 = 22;
pub(super) const SCOPED_BINDINGS: u32 = 30;
pub(super) const SCOPES: u32 = 31;
pub(super) const SUBJECT: u32 = 32;
pub(super) const IO_CHANNEL: u32 = 33;
pub(super) const SCOPED_CACHE: u32 = 34;

pub(super) const NEW: i32 = 0;
pub(super) const RUNNABLE: i32 = 1;
pub(super) const SLEEPING: i32 = 2;
pub(super) const JOINING: i32 = 3;
pub(super) const BLOCKED: i32 = 4;
pub(super) const WAITING: i32 = 5;
pub(super) const TERMINATED: i32 = 6;
pub(super) const PARKED_UNINTERRUPTIBLY: i32 = 7;
pub(super) const WAITING_REFERENCE: i32 = 8;
pub(super) const WAITING_FINALIZER: i32 = 9;
const PARKED: i32 = 10;
// HotSpot reports class initialization waits as RUNNABLE. The scheduler
// must still wait for the initializer, even when the thread is interrupted.
const WAITING_INITIALIZATION: i32 = 11;
pub(super) const STATES: [&str; 6] = [
    "NEW",
    "RUNNABLE",
    "BLOCKED",
    "WAITING",
    "TIMED_WAITING",
    "TERMINATED",
];

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    ValType::I64,
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    ValType::I32,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
const THREAD_FIELD_COUNT: usize = FIELDS.len();

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(Init),
    Group,
    Priority,
    Builder(bool),
    StartVirtual,
    Virtual,
    Handler(bool),
    DefaultHandler(bool),
    Duration(bool),
    SpinWait,

    Run,
    Start,
    Stop,
    Alive,
    Get(u32),
    Name,
    Text,
    Daemon,
    Id(bool),
    Interrupt,
    Interrupted(bool),
    Join(u8),
    Sleep(bool),
    Yield,
    StackTrace(bool),
    GroupThreads(bool),
    DumpStack,
    Clone,
    CheckAccess,
    State,
    StateEnum(bool),
}

impl Method {
    const METHODS: &[(&str, &str, Self)] = &[
        (
            "<init>",
            "()V",
            Self::Init(Init::new(false, false, false, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/String;)V",
            Self::Init(Init::new(false, false, true, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/Runnable;)V",
            Self::Init(Init::new(false, true, false, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/Runnable;Ljava/lang/String;)V",
            Self::Init(Init::new(false, true, true, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/ThreadGroup;Ljava/lang/String;)V",
            Self::Init(Init::new(true, false, true, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;)V",
            Self::Init(Init::new(true, true, false, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;)V",
            Self::Init(Init::new(true, true, true, false, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;J)V",
            Self::Init(Init::new(true, true, true, true, false)),
        ),
        (
            "<init>",
            "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;JZ)V",
            Self::Init(Init::new(true, true, true, true, true)),
        ),
        ("activeCount", "()I", Self::GroupThreads(false)),
        (
            "enumerate",
            "([Ljava/lang/Thread;)I",
            Self::GroupThreads(true),
        ),
        ("checkAccess", "()V", Self::CheckAccess),
        ("clone", "()Ljava/lang/Object;", Self::Clone),
        ("dumpStack", "()V", Self::DumpStack),
        ("getThreadGroup", "()Ljava/lang/ThreadGroup;", Self::Group),
        ("ofPlatform", builder::OF_PLATFORM, Self::Builder(false)),
        ("ofVirtual", builder::OF_VIRTUAL, Self::Builder(true)),
        (
            "startVirtualThread",
            builder::THREAD_TASK,
            Self::StartVirtual,
        ),
        ("isVirtual", "()Z", Self::Virtual),
        (
            "setUncaughtExceptionHandler",
            "(Ljava/lang/Thread$UncaughtExceptionHandler;)V",
            Self::Handler(true),
        ),
        (
            "getUncaughtExceptionHandler",
            "()Ljava/lang/Thread$UncaughtExceptionHandler;",
            Self::Handler(false),
        ),
        (
            "setDefaultUncaughtExceptionHandler",
            "(Ljava/lang/Thread$UncaughtExceptionHandler;)V",
            Self::DefaultHandler(true),
        ),
        (
            "getDefaultUncaughtExceptionHandler",
            "()Ljava/lang/Thread$UncaughtExceptionHandler;",
            Self::DefaultHandler(false),
        ),
        ("getPriority", "()I", Self::Get(PRIORITY)),
        ("setPriority", "(I)V", Self::Priority),
        ("run", "()V", Self::Run),
        ("start", "()V", Self::Start),
        ("stop", "()V", Self::Stop),
        ("isAlive", "()Z", Self::Alive),
        ("getName", "()Ljava/lang/String;", Self::Get(NAME)),
        ("toString", "()Ljava/lang/String;", Self::Text),
        ("setName", "(Ljava/lang/String;)V", Self::Name),
        ("isDaemon", "()Z", Self::Get(DAEMON)),
        ("setDaemon", "(Z)V", Self::Daemon),
        ("getId", "()J", Self::Id(false)),
        ("threadId", "()J", Self::Id(true)),
        ("interrupt", "()V", Self::Interrupt),
        ("isInterrupted", "()Z", Self::Interrupted(false)),
        ("interrupted", "()Z", Self::Interrupted(true)),
        ("join", "()V", Self::Join(0)),
        ("join", "(J)V", Self::Join(1)),
        ("join", "(JI)V", Self::Join(2)),
        ("join", "(Ljava/time/Duration;)Z", Self::Duration(true)),
        ("sleep", "(J)V", Self::Sleep(false)),
        ("sleep", "(JI)V", Self::Sleep(true)),
        ("sleep", "(Ljava/time/Duration;)V", Self::Duration(false)),
        ("yield", "()V", Self::Yield),
        ("onSpinWait", "()V", Self::SpinWait),
        (
            "getStackTrace",
            "()[Ljava/lang/StackTraceElement;",
            Self::StackTrace(false),
        ),
        (
            "getAllStackTraces",
            "()Ljava/util/Map;",
            Self::StackTrace(true),
        ),
        ("getState", "()Ljava/lang/Thread$State;", Self::State),
    ];
    const STATE_METHODS: &[(&str, &str, Self)] = &[
        (
            "values",
            "()[Ljava/lang/Thread$State;",
            Self::StateEnum(false),
        ),
        (
            "valueOf",
            "(Ljava/lang/String;)Ljava/lang/Thread$State;",
            Self::StateEnum(true),
        ),
    ];

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::METHODS
            .iter()
            .find_map(|&(n, d, method)| ((name, descriptor) == (n, d)).then_some(method))
    }

    pub fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::METHODS
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
    }

    pub fn find_state(name: &str, descriptor: &str) -> Option<Self> {
        Self::STATE_METHODS
            .iter()
            .find_map(|&(n, d, method)| ((name, descriptor) == (n, d)).then_some(method))
    }

    pub fn state_signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::STATE_METHODS
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Builder(_) | Self::StartVirtual | Self::Virtual => 21,
            Self::Duration(_) => 19,
            Self::SpinWait => 9,
            Self::Id(true) => 19,
            Self::Init(init) if init.explicit_inheritance => 9,
            _ => 8,
        }
    }

    pub fn access(self) -> u16 {
        if matches!(self, Self::Clone) {
            return crate::java::classfile::PROTECTED;
        }
        PUBLIC
            | match self {
                Self::Sleep(_)
                | Self::Builder(_)
                | Self::StartVirtual
                | Self::DefaultHandler(_)
                | Self::Duration(false)
                | Self::SpinWait
                | Self::Yield
                | Self::Interrupted(true)
                | Self::GroupThreads(_)
                | Self::DumpStack
                | Self::StackTrace(true)
                | Self::StateEnum(_) => STATIC,
                Self::Alive
                | Self::CheckAccess
                | Self::Group
                | Self::Priority
                | Self::Get(_)
                | Self::Name
                | Self::Daemon
                | Self::Virtual
                | Self::Stop
                | Self::Duration(true)
                | Self::Id(true)
                | Self::Join(_) => FINAL,
                _ => 0,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Init(init) => init.emit(class, linker, &mut code)?,
            Self::Builder(virtual_) => {
                builder::open(virtual_, linker, &mut code);
                Vec::new()
            }
            Self::StartVirtual => builder::start_virtual(linker, &mut code)?,
            Self::Virtual => {
                builder::is_virtual(0, linker, &mut code);
                Vec::new()
            }
            Self::Handler(true) => {
                // The launcher may dispatch on this thread in another Wasm image.
                linker.publish_shared_object(1, &mut code);
                store(class, 0, HANDLER, W::LocalGet(1), &mut code);
                Vec::new()
            }
            Self::Handler(false) => {
                uncaught_handler(class, 0, 1, &mut code);
                vec![PAYLOAD]
            }
            Self::DefaultHandler(set_handler) => {
                let global = linker.thread_globals().default_handler;
                if set_handler {
                    linker.publish_shared_object(0, &mut code);
                    code.extend([W::LocalGet(0), W::GlobalSet(global)]);
                } else {
                    code.push(W::GlobalGet(global));
                }
                Vec::new()
            }
            Self::Duration(join) => scheduler::duration(class, join, linker, &mut code)?,
            Self::SpinWait | Self::CheckAccess => Vec::new(),
            Self::Clone => {
                throw(Builtin::CloneNotSupportedException, linker, &mut code);
                Vec::new()
            }
            Self::GroupThreads(enumerate) => {
                // Use virtual dispatch so a user-defined ThreadGroup observes both calls.
                code.push(W::Call(linker.current_thread()));
                code.extend([
                    cast(class),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: GROUP,
                    },
                ]);
                let (name, descriptor) = if enumerate {
                    code.push(W::LocalGet(0));
                    ("enumerate", "([Ljava/lang/Thread;)I")
                } else {
                    ("activeCount", "()I")
                };
                code.push(W::Call(virtual_call(
                    Builtin::ThreadGroup,
                    name,
                    descriptor,
                    linker,
                )?));
                Vec::new()
            }
            Self::DumpStack => {
                trace::dump(linker, &mut code)?;
                Vec::new()
            }
            Self::Group => {
                field(class, STATE, 0, &mut code);
                code.extend([
                    W::I32Const(TERMINATED),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                ]);
                field(class, GROUP, 0, &mut code);
                Vec::new()
            }
            Self::Priority => {
                group::valid_priority(1, &mut code);
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::IllegalArgumentException, linker, &mut code);
                code.push(W::End);
                if linker.classes.target_release() >= 21 {
                    builder::is_virtual(0, linker, &mut code);
                    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
                }
                field(class, GROUP, 0, &mut code);
                code.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                code.extend([W::LocalGet(0), cast(class)]);
                let group = linker.classes.load_builtin(Builtin::ThreadGroup);
                group::clamp(group, 2, 1, 3, &mut code);
                code.push(set(class, PRIORITY));
                vec![PAYLOAD, ValType::I32]
            }
            Self::Run => {
                run_task(class, 0, 1, linker, &mut code)?;
                vec![PAYLOAD]
            }
            Self::Alive => {
                alive(class, 0, &mut code);
                Vec::new()
            }
            Self::Get(index) => {
                field(class, index, 0, &mut code);
                Vec::new()
            }
            Self::Id(_) => {
                field(class, ID, 0, &mut code);
                Vec::new()
            }
            Self::Text => {
                thread_text(false, linker, &mut code)?;
                Vec::new()
            }
            Self::Name => {
                nonnull(1, linker, &mut code);
                store(class, 0, NAME, W::LocalGet(1), &mut code);
                Vec::new()
            }
            Self::Daemon => {
                if linker.classes.target_release() >= 21 {
                    builder::is_virtual(0, linker, &mut code);
                    code.extend([
                        W::LocalGet(1),
                        W::I32Eqz,
                        W::I32And,
                        W::If(BlockType::Empty),
                    ]);
                    super::exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalArgumentException),
                        W::Call(concat::word(
                            "'false' not legal for virtual threads",
                            linker,
                        )),
                        &mut code,
                    );
                    code.push(W::End);
                }
                alive(class, 0, &mut code);
                code.push(W::If(BlockType::Empty));
                throw(Builtin::IllegalThreadStateException, linker, &mut code);
                code.push(W::End);
                store(class, 0, DAEMON, W::LocalGet(1), &mut code);
                Vec::new()
            }
            Self::Start => {
                field(class, STATE, 0, &mut code);
                code.extend([W::I32Const(NEW), W::I32Ne, W::If(BlockType::Empty)]);
                throw(Builtin::IllegalThreadStateException, linker, &mut code);
                code.push(W::End);
                let globals = linker.thread_globals();
                code.extend([
                    W::GlobalGet(globals.current),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::UnsupportedOperationException, linker, &mut code);
                code.push(W::End);
                store(class, 0, STATE, W::I32Const(RUNNABLE), &mut code);
                let worker = linker.thread_op(Operation::Worker);
                scheduler::spawn(0, worker, linker, &mut code);
                Vec::new()
            }
            Self::Stop => {
                if stop::legacy(linker) {
                    stop::request(class, linker, &mut code)
                } else {
                    throw(Builtin::UnsupportedOperationException, linker, &mut code);
                    Vec::new()
                }
            }
            Self::Interrupt => {
                alive(class, 0, &mut code);
                // New threads on modern Java retain an interrupt made before start.
                if linker.classes.target_release() >= 11 {
                    field(class, STATE, 0, &mut code);
                    code.extend([W::I32Eqz, W::I32Or]);
                }
                code.push(W::If(BlockType::Empty));
                store(class, 0, INTERRUPTED, W::I32Const(1), &mut code);
                field(class, STATE, 0, &mut code);
                code.extend([W::I32Const(WAITING), W::I32Eq, W::If(BlockType::Empty)]);
                store(class, 0, WAIT_INTERRUPTED, W::I32Const(1), &mut code);
                store(class, 0, STATE, W::I32Const(RUNNABLE), &mut code);
                linker.thread_globals().clear_wait_prefix(&mut code);
                code.push(W::End);
                // Interrupting a blocked adapter closes it before interrupt returns.
                // Clear the registration first so a reentrant close is harmless.
                use super::{
                    exceptions,
                    filesystem::path::{Class, channel::Kind},
                };
                field(class, IO_CHANNEL, 0, &mut code);
                code.extend([W::LocalTee(1), W::RefIsNull, W::I32Eqz]);
                if linker.classes.target_release() > 8 {
                    code.extend([
                        W::Call(linker.current_thread()),
                        W::LocalGet(0),
                        W::RefEq,
                        W::I32Eqz,
                        W::I32And,
                    ]);
                }
                code.push(W::If(BlockType::Empty));
                store(class, 0, IO_CHANNEL, W::RefNull(NULL_REF), &mut code);
                // AbstractSelector.begin registers the selector on the same
                // thread slot. An interrupt wakes it without closing it.
                let selector = Builtin::NioPath(Class::Channel(Kind::Socket(
                    super::filesystem::path::channel::socket::Kind::Selector,
                )));
                let selector_type = linker.classes.load_builtin(selector);
                code.push(W::LocalGet(1));
                linker.type_test(selector_type, &mut code);
                code.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        selector,
                        "wakeup",
                        "()Ljava/nio/channels/Selector;",
                        linker,
                    )?),
                    W::Drop,
                    W::Else,
                ]);
                code.push(W::Block(BlockType::Empty));
                exceptions::open_catch(&mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::NioPath(Class::Channel(Kind::AbstractInterruptible)),
                        "close",
                        "()V",
                        linker,
                    )?),
                    W::Br(2),
                ]);
                exceptions::close_catch(&mut code);
                code.push(W::LocalTee(1));
                let io = linker.classes.load_builtin(Builtin::IOException);
                linker.type_test(io, &mut code);
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::End,
                    W::End,
                ]);
                code.extend([W::End, W::End]);
                vec![PAYLOAD]
            }
            Self::Interrupted(false) => {
                field(class, INTERRUPTED, 0, &mut code);
                Vec::new()
            }
            Self::Interrupted(true) => {
                let current = linker.current_thread();
                code.extend([W::Call(current), W::LocalSet(0)]);
                field(class, INTERRUPTED, 0, &mut code);
                store(class, 0, INTERRUPTED, W::I32Const(0), &mut code);
                vec![PAYLOAD]
            }
            Self::Join(args) => scheduler::join(class, args, linker, &mut code),
            Self::Sleep(nanos) => scheduler::sleep(class, nanos, linker, &mut code),
            Self::Yield => {
                code.push(W::Call(linker.thread_op(Operation::Tick)));
                Vec::new()
            }
            Self::StackTrace(false) => trace::get(class, linker, &mut code)?,
            Self::StackTrace(true) => trace::all(class, linker, &mut code)?,
            Self::State => {
                state(class, false, linker, &mut code);
                Vec::new()
            }
            Self::StateEnum(value_of) => {
                if value_of {
                    super::enums::value_of(Builtin::ThreadState, linker, &mut code);
                } else {
                    super::enums::values(Builtin::ThreadState, linker, &mut code)?;
                }
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

/// Run the handler on the failing thread while its group is still available.
pub(super) fn dispatch_uncaught<R: Read + Seek>(
    exception: u32,
    current: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::{arrays::ARRAY_HEAP, exceptions, sam::UNCAUGHT_EXCEPTION_HANDLER};
    use crate::wasm::archive_runtime::{Import, TEXT_LINE};

    let thread = linker.classes.load_builtin(Builtin::Thread);
    let handler = virtual_call(
        Builtin::Sam(UNCAUGHT_EXCEPTION_HANDLER),
        "uncaughtException",
        "(Ljava/lang/Thread;Ljava/lang/Throwable;)V",
        linker,
    )?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    uncaught_handler(thread, current, scratch, code);
    code.extend([
        W::LocalGet(current),
        W::LocalGet(exception),
        W::Call(handler),
        W::Br(2),
    ]);
    exceptions::close_catch(code);

    // A secondary exception is reported directly to stderr, without invoking
    // the handler again or going through a user-provided System.err.
    code.extend([
        W::LocalSet(scratch),
        W::I32Const(2),
        W::Call(concat::word("\nException: ", linker)),
        W::LocalGet(scratch),
        W::Call(linker.object_class_function()),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::Call(concat::word(
            " thrown from the UncaughtExceptionHandler in thread \"",
            linker,
        )),
    ]);
    field(thread, NAME, current, code);
    code.extend([
        W::Call(concat::word("\"", linker)),
        W::Call(linker.concatenate_strings(5)),
        W::LocalSet(scratch),
    ]);
    field(linker.runtime_string(), 0, scratch, code);
    code.extend([
        W::RefCastNullable(ARRAY_HEAP),
        W::I32Const(TEXT_LINE),
        W::Call(linker.import(Import::PrintText)),
        W::End,
    ]);
    Ok(())
}

fn uncaught_handler(class: u32, thread: u32, chosen: u32, code: &mut Vec<W<'static>>) {
    field(class, HANDLER, thread, code);
    code.extend([
        W::LocalTee(chosen),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(class, STATE, thread, code);
    code.extend([
        W::I32Const(TERMINATED),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    field(class, GROUP, thread, code);
    code.extend([W::End, W::Else, W::LocalGet(chosen), W::End]);
}

fn run_task<R: Read + Seek>(
    class: u32,
    thread: u32,
    target: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, TARGET, thread, code);
    code.extend([
        W::LocalTee(target),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(target),
        W::Call(virtual_call(
            Builtin::Sam(super::sam::RUNNABLE),
            "run",
            "()V",
            linker,
        )?),
        W::End,
    ]);
    Ok(())
}

// All guest virtual threads run on one cooperative scheduler worker.
// Use the same logical carrier name in diagnostics and mounted thread text.
pub(super) const CARRIER_NAME: &str = "ForkJoinPool-1-worker-1";

fn thread_text<R: Read + Seek>(
    virtual_thread: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.classes.load_builtin(Builtin::Thread);
    let modern = linker.classes.target_release() >= 21;
    let prefix = if virtual_thread {
        "VirtualThread[#"
    } else if modern {
        "Thread[#"
    } else {
        "Thread["
    };
    code.push(W::Call(concat::word(prefix, linker)));
    if modern {
        field(class, ID, 0, code);
        code.push(W::Call(super::instant::static_call(
            class,
            Builtin::String,
            "valueOf",
            "(J)Ljava/lang/String;",
            linker,
        )?));
    }
    let comma = concat::word(",", linker);
    if virtual_thread {
        field(class, NAME, 0, code);
        code.extend([
            W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", linker)?),
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word("", linker)),
            W::Else,
            W::Call(comma),
        ]);
        field(class, NAME, 0, code);
        code.extend([
            W::Call(linker.concatenate_strings(2)),
            W::End,
            W::Call(concat::word("]/", linker)),
            W::LocalGet(0),
            W::Call(linker.current_thread()),
            W::RefEq,
        ]);
        // A virtual thread waiting for class initialization remains mounted.
        field(class, STATE, 0, code);
        code.extend([
            W::I32Const(WAITING_INITIALIZATION),
            W::I32Eq,
            W::I32Or,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word(&format!("runnable@{CARRIER_NAME}"), linker)),
            W::Else,
        ]);
        state(class, true, linker, code);
        code.extend([W::End, W::Call(linker.concatenate_strings(5))]);
    } else {
        if modern {
            code.push(W::Call(comma));
        }
        field(class, NAME, 0, code);
        code.push(W::Call(comma));
        field(class, PRIORITY, 0, code);
        code.extend([
            W::Call(super::instant::static_call(
                class,
                Builtin::String,
                "valueOf",
                "(I)Ljava/lang/String;",
                linker,
            )?),
            W::Call(comma),
        ]);
        field(class, STATE, 0, code);
        code.extend([
            W::I32Const(TERMINATED),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word("", linker)),
            W::Else,
        ]);
        field(class, GROUP, 0, code);
        code.extend([
            W::Call(virtual_call(
                Builtin::ThreadGroup,
                "getName",
                "()Ljava/lang/String;",
                linker,
            )?),
            W::End,
            W::Call(concat::word("]", linker)),
            W::Call(linker.concatenate_strings(if modern { 9 } else { 7 })),
        ]);
    }
    Ok(())
}

fn state<R: Read + Seek>(
    thread: u32,
    text: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let values = if text {
        STATES.map(|name| W::Call(concat::word(&name.to_ascii_lowercase(), linker)))
    } else {
        let builtin = Builtin::ThreadState;
        let class = linker.classes.load_builtin(builtin);
        code.push(W::Call(linker.initialize(class)));
        STATES.map(|name| W::GlobalGet(linker.object_constant(builtin, name).index))
    };
    code.push(W::Block(BlockType::Result(PAYLOAD)));
    for (state, ordinal) in [
        (NEW, 0),
        (RUNNABLE, 1),
        (WAITING_INITIALIZATION, 1),
        (BLOCKED, 2),
        (SLEEPING, 4),
        (TERMINATED, 5),
    ] {
        field(thread, STATE, 0, code);
        code.extend([
            W::I32Const(state),
            W::I32Eq,
            W::If(BlockType::Empty),
            values[ordinal].clone(),
            W::Br(1),
            W::End,
        ]);
    }
    field(thread, DEADLINE, 0, code);
    code.extend([
        W::I64Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        values[3].clone(),
        W::Else,
        values[4].clone(),
        W::End,
        W::End,
    ]);
}

#[derive(Clone, Copy)]
pub(super) struct Init {
    group: bool,
    target: bool,
    name: bool,
    stack_size: bool,
    explicit_inheritance: bool,
}

impl Init {
    const fn new(
        group: bool,
        target: bool,
        name: bool,
        stack_size: bool,
        explicit_inheritance: bool,
    ) -> Self {
        Self {
            group,
            target,
            name,
            stack_size,
            explicit_inheritance,
        }
    }

    fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let target = 1 + u32::from(self.group);
        let name = target + u32::from(self.target);
        if self.name {
            nonnull(name, linker, code);
        }
        let parent = name
            + u32::from(self.name)
            + u32::from(self.stack_size)
            + u32::from(self.explicit_inheritance);
        let (chosen_group, priority, limit) = (parent + 2, parent + 3, parent + 4);
        code.extend([W::Call(linker.current_thread()), W::LocalSet(parent)]);
        code.extend([W::LocalGet(0), cast(class)]);
        field(class, LOADER, parent, code);
        code.push(set(class, LOADER));
        code.extend([W::LocalGet(0), cast(class)]);
        field(class, DAEMON, parent, code);
        code.push(set(class, DAEMON));
        if self.group {
            code.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
        }
        field(class, GROUP, parent, code);
        if self.group {
            code.extend([W::Else, W::LocalGet(1), W::End]);
        }
        code.push(W::LocalSet(chosen_group));
        store(class, 0, GROUP, W::LocalGet(chosen_group), code);
        field(class, PRIORITY, parent, code);
        code.push(W::LocalSet(priority));
        code.extend([W::LocalGet(0), cast(class)]);
        let group = linker.classes.load_builtin(Builtin::ThreadGroup);
        group::check_live(group, chosen_group, linker, code);
        group::clamp(group, chosen_group, priority, limit, code);
        code.push(set(class, PRIORITY));
        if self.target {
            // A thread may be started by a different image from its creator.
            linker.publish_shared_object(target, code);
            store(class, 0, TARGET, W::LocalGet(target), code);
        }
        let ids = linker.thread_globals().identifiers;
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::GlobalGet(ids),
            W::I64Const(1),
            W::I64Add,
            W::LocalTee(parent + 1),
            W::GlobalSet(ids),
            W::LocalGet(parent + 1),
            W::I64Const(1),
            W::I64Add,
            set(class, ID),
        ]);
        if self.name {
            store(class, 0, NAME, W::LocalGet(name), code);
        } else {
            code.extend([W::LocalGet(0), cast(class)]);
            next_name(class, linker, code)?;
            code.push(set(class, NAME));
        }
        let mut locals = vec![PAYLOAD, ValType::I64, PAYLOAD, ValType::I32, ValType::I32];
        if self.explicit_inheritance {
            code.extend([W::LocalGet(parent - 1), W::If(BlockType::Empty)]);
        }
        locals.extend(local::inherit(class, parent, parent + 5, linker, code)?);
        if self.explicit_inheritance {
            code.push(W::End);
        }
        Ok(locals)
    }
}

fn next_name<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let names = linker.thread_globals().names;
    let decimal = super::instant::static_call(
        class,
        Builtin::String,
        "valueOf",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::Call(concat::word("Thread-", linker)),
        W::GlobalGet(names),
        W::Call(decimal),
        W::Call(linker.concatenate_strings(2)),
        W::GlobalGet(names),
        W::I32Const(1),
        W::I32Add,
        W::GlobalSet(names),
    ]);
    Ok(())
}

pub(super) fn main_fields(loader: u32, name: u32, group: u32) -> [W<'static>; THREAD_FIELD_COUNT] {
    initial_fields(
        W::Call(loader),
        W::Call(name),
        W::I64Const(1),
        false,
        group,
        group::NORMAL_PRIORITY,
    )
}

pub(super) fn daemon_fields(
    name: u32,
    identifiers: u32,
    group: u32,
    priority: i32,
) -> [W<'static>; THREAD_FIELD_COUNT] {
    system_worker_fields(W::Call(name), identifiers, group, priority)
}

pub(super) fn system_worker_fields(
    name: W<'static>,
    identifiers: u32,
    group: u32,
    priority: i32,
) -> [W<'static>; THREAD_FIELD_COUNT] {
    initial_fields(
        W::RefNull(NULL_REF),
        name,
        W::GlobalGet(identifiers),
        true,
        group,
        priority,
    )
}

fn initial_fields(
    loader: W<'static>,
    name: W<'static>,
    id: W<'static>,
    daemon: bool,
    group: u32,
    priority: i32,
) -> [W<'static>; THREAD_FIELD_COUNT] {
    [
        loader,
        name,
        W::RefNull(NULL_REF),
        id,
        W::I32Const(i32::from(daemon)),
        W::I32Const(RUNNABLE),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::I64Const(0),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::Call(group),
        W::I32Const(priority),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I64Const(0),
        W::RefNull(NULL_REF),
        W::I64Const(0),
        W::I32Const(0),
        W::I32Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::I64Const(0),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]
}

pub(super) fn alive(class: u32, local: u32, code: &mut Vec<W<'static>>) {
    field(class, STATE, local, code);
    code.extend([W::I32Const(NEW), W::I32Ne]);
    field(class, STATE, local, code);
    code.extend([W::I32Const(TERMINATED), W::I32Ne, W::I32And]);
}

pub(super) fn platform_alive<R: Read + Seek>(
    class: u32,
    thread: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    alive(class, thread, code);
    if linker.classes.target_release() >= 21 {
        builder::is_virtual(thread, linker, code);
        code.extend([W::I32Eqz, W::I32And]);
    }
}

pub(super) fn store(
    class: u32,
    object: u32,
    index: u32,
    value: W<'static>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(object), cast(class), value, set(class, index)]);
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}
