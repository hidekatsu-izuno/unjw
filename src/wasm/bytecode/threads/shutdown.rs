//! Runtime shutdown hooks and the command scheduler's orderly exit state.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::STATIC;
use crate::wasm::archive_runtime::Import;
use crate::wasm::bytecode::{Signature, classes::OBJECT, exceptions, language::Class};

use super::{
    Body, Builtin, Linker, NEW, NULL_REF, PAYLOAD, RUNNABLE, STATE, Value, alive, concat, field,
    scheduler, store,
};

pub(in crate::wasm::bytecode) const RUNTIME: Builtin = Builtin::Language(Class::Runtime);
pub(super) const REQUESTED: i32 = 1;
pub(super) const SHUTTING_DOWN: i32 = 2;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Globals {
    pub(super) phase: u32,
    pub(super) running: u32,
    pub(super) exit_pause: u32,
    status: u32,
    hooks: u32,
    registered: u32,
}

impl Globals {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>, status: u32) -> Self {
        Self {
            phase: linker.builtin_global("java/lang/Runtime/shutdownPhase", Value::Int),
            running: linker.builtin_global("java/lang/Runtime/runningHooks", Value::Int),
            exit_pause: linker.builtin_global("java/lang/Runtime/exitPause", Value::Int),
            status,
            hooks: linker.builtin_global("java/lang/Runtime/shutdownHooks", Value::Ref(OBJECT)),
            registered: linker.builtin_global("java/lang/Runtime/registeredHooks", Value::Int),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Current,
    Hook(bool),
    Exit,
    Halt,
    Exec { array: bool, extra: u32 },
}

impl Method {
    pub const METHODS: [(&'static str, &'static str, Self); 11] = [
        ("getRuntime", "()Ljava/lang/Runtime;", Self::Current),
        ("addShutdownHook", "(Ljava/lang/Thread;)V", Self::Hook(true)),
        (
            "removeShutdownHook",
            "(Ljava/lang/Thread;)Z",
            Self::Hook(false),
        ),
        ("exit", "(I)V", Self::Exit),
        ("halt", "(I)V", Self::Halt),
        (
            "exec",
            "([Ljava/lang/String;)Ljava/lang/Process;",
            Self::Exec {
                array: true,
                extra: 0,
            },
        ),
        (
            "exec",
            "(Ljava/lang/String;)Ljava/lang/Process;",
            Self::Exec {
                array: false,
                extra: 0,
            },
        ),
        (
            "exec",
            "([Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;",
            Self::Exec {
                array: true,
                extra: 1,
            },
        ),
        (
            "exec",
            "(Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;",
            Self::Exec {
                array: false,
                extra: 1,
            },
        ),
        (
            "exec",
            "([Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;",
            Self::Exec {
                array: true,
                extra: 2,
            },
        ),
        (
            "exec",
            "(Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;",
            Self::Exec {
                array: false,
                extra: 2,
            },
        ),
    ];

    pub fn flags(self) -> u16 {
        if matches!(self, Self::Current) {
            STATIC
        } else {
            0
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Current => code.push(W::Call(linker.runtime_instance())),
            Self::Exit => {
                code.extend([W::LocalGet(1), W::Call(linker.guest_exit()), W::Unreachable])
            }
            Self::Halt => code.extend([
                W::LocalGet(1),
                W::Call(linker.import(Import::Exit)),
                W::Unreachable,
            ]),
            Self::Hook(add) => return hook(add, linker, code),
            Self::Exec { array, extra } => {
                let runtime = linker.classes.load_builtin(RUNTIME);
                return super::super::process::runtime_exec(runtime, array, extra, linker, code);
            }
        }
        Ok(Vec::new())
    }
}

fn hook<R: Read + Seek>(
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const HOOK: u32 = 1;
    const ARRAY: u32 = 2;
    const INDEX: u32 = 3;
    const COUNT: u32 = 4;
    const LARGER: u32 = 5;

    let globals = linker.shutdown_globals();
    linker.thread_op(scheduler::Operation::Drive);
    if add {
        linker.thread_op(scheduler::Operation::StartHooks);
    }
    let array = linker.classes.load("[Ljava/lang/Thread;")?;
    let thread = linker.classes.load_builtin(Builtin::Thread);

    code.extend([W::GlobalGet(globals.phase), W::If(BlockType::Empty)]);
    raise(
        Builtin::IllegalStateException,
        "Shutdown in progress",
        linker,
        code,
    );
    code.extend([W::End, W::LocalGet(HOOK)]);
    exceptions::check_nonnull(code, HOOK, linker.exception(Builtin::NullPointerException));
    code.push(W::Drop);
    if add {
        // OpenJDK accepts a terminated thread, whose run method cannot be restarted.
        alive(thread, HOOK, code);
        code.push(W::If(BlockType::Empty));
        raise(
            Builtin::IllegalArgumentException,
            "Hook already running",
            linker,
            code,
        );
        code.push(W::End);
    }

    code.extend([
        W::GlobalGet(globals.hooks),
        W::LocalSet(ARRAY),
        W::GlobalGet(globals.registered),
        W::LocalSet(COUNT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
    array_ref(array, ARRAY, code);
    code.extend([
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalGet(HOOK),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    if add {
        raise(
            Builtin::IllegalArgumentException,
            "Hook previously registered",
            linker,
            code,
        );
    } else {
        code.extend([
            W::LocalGet(COUNT),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(COUNT),
            W::GlobalSet(globals.registered),
        ]);
        array_ref(array, ARRAY, code);
        code.push(W::LocalGet(INDEX));
        array_ref(array, ARRAY, code);
        code.extend([W::LocalGet(COUNT), W::ArrayGet(array), W::ArraySet(array)]);
        array_ref(array, ARRAY, code);
        code.extend([
            W::LocalGet(COUNT),
            W::RefNull(NULL_REF),
            W::ArraySet(array),
            W::I32Const(1),
            W::Return,
        ]);
    }
    code.extend([
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    if !add {
        code.push(W::I32Const(0));
        return Ok(vec![PAYLOAD, ValType::I32, ValType::I32]);
    }

    code.extend([
        W::LocalGet(ARRAY),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(4),
        W::ArrayNewDefault(array),
        W::LocalTee(ARRAY),
        W::GlobalSet(globals.hooks),
        W::End,
    ]);
    array_ref(array, ARRAY, code);
    code.extend([
        W::ArrayLen,
        W::LocalGet(COUNT),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(COUNT),
        W::I32Const(2),
        W::I32Mul,
        W::ArrayNewDefault(array),
        W::LocalSet(LARGER),
    ]);
    array_ref(array, LARGER, code);
    code.push(W::I32Const(0));
    array_ref(array, ARRAY, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(COUNT),
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        },
        W::LocalGet(LARGER),
        W::LocalTee(ARRAY),
        W::GlobalSet(globals.hooks),
        W::End,
    ]);
    // The main scheduler may run an override from the registering image.
    linker.publish_shared_object(HOOK, code);
    array_ref(array, ARRAY, code);
    code.extend([
        W::LocalGet(COUNT),
        W::LocalGet(HOOK),
        W::ArraySet(array),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::GlobalSet(globals.registered),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, PAYLOAD])
}

pub(super) fn begin<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Body> {
    const ARRAY: u32 = 0;
    const INDEX: u32 = 1;
    const HOOK: u32 = 2;
    let globals = linker.shutdown_globals();
    let array = linker.classes.load("[Ljava/lang/Thread;")?;
    let thread = linker.classes.load_builtin(Builtin::Thread);
    let worker = linker.thread_op(scheduler::Operation::Worker);
    let mut code = vec![
        W::GlobalGet(globals.hooks),
        W::LocalSet(ARRAY),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::GlobalGet(globals.registered),
        W::I32GeU,
        W::BrIf(1),
    ];
    array_ref(array, ARRAY, &mut code);
    code.extend([W::LocalGet(INDEX), W::ArrayGet(array), W::LocalSet(HOOK)]);
    field(thread, STATE, HOOK, &mut code);
    code.extend([W::I32Const(NEW), W::I32Eq, W::If(BlockType::Empty)]);
    store(thread, HOOK, STATE, W::I32Const(RUNNABLE), &mut code);
    scheduler::spawn_hook(HOOK, worker, linker, &mut code);
    code.extend([
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::RefNull(NULL_REF),
        W::GlobalSet(globals.hooks),
        W::I32Const(0),
        W::GlobalSet(globals.registered),
        W::End,
    ]);
    Ok(Body::new([PAYLOAD, ValType::I32, PAYLOAD], code))
}

pub(in crate::wasm::bytecode) fn exit(
    globals: Globals,
    current: u32,
    host_exit: u32,
    drive: Option<u32>,
    delete: Option<u32>,
) -> (Signature, Body) {
    let code = if let Some(drive) = drive {
        let mut code = vec![
            W::GlobalGet(globals.phase),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::GlobalSet(globals.status),
            W::I32Const(REQUESTED),
            W::GlobalSet(globals.phase),
            W::End,
        ];
        // Without continuations, enter shutdown directly even from a worker.
        if crate::wasm::NATIVE_CONTINUATIONS {
            code.extend([W::GlobalGet(current), W::RefIsNull, W::If(BlockType::Empty)]);
        }
        code.push(W::Call(drive));
        code.extend(delete.map(W::Call));
        code.extend([
            W::GlobalGet(globals.status),
            W::Call(host_exit),
            W::Unreachable,
        ]);
        if crate::wasm::NATIVE_CONTINUATIONS {
            code.extend([
                W::End,
                W::I32Const(1),
                W::GlobalSet(globals.exit_pause),
                W::Suspend(scheduler::PAUSE),
                W::Unreachable,
            ]);
        }
        code.push(W::End);
        code
    } else {
        let mut code = Vec::new();
        code.extend(delete.map(W::Call));
        code.extend([W::LocalGet(0), W::Call(host_exit), W::Unreachable, W::End]);
        code
    };
    (
        Signature {
            params: vec![Value::Int],
            result: None,
        },
        Body::new([], code),
    )
}

fn array_ref(array: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefCastNonNull(HeapType::Concrete(array)),
    ]);
}

fn raise<R: Read + Seek>(
    error: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.exception(error);
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(class, W::Call(message), code);
}
