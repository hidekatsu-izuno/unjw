//! A phaser tree shares one monitor and one root phase. Child counts are
//! refreshed lazily, so advancing the tree never requires enumerating children.
use super::thread_pool::fork_join::{COMPENSATION, compensated};
use super::{Builtin, Class, Linker, PAYLOAD, cast, future_task::clock, get, nonnull, set};
use crate::java::classfile::{FINAL, MethodRef, PROTECTED, PUBLIC};
use crate::wasm::bytecode::{
    concat,
    documents::{throw, virtual_call},
    exceptions::{self, TAG},
    instant::static_call,
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

const ROOT: u32 = 0;
const PARENT: u32 = 1;
const LOCK: u32 = 2;
const PHASE: u32 = 3;
const PARTIES: u32 = 4;
const LEFT: u32 = 5;
const MAX: i32 = 65535;
const TYPE: &str = "()Ljava/util/concurrent/Phaser;";
const TIMED: &str = "(IJLjava/util/concurrent/TimeUnit;)I";
const OWNER: Builtin = Builtin::Concurrent(Class::Phaser);
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool, bool),
    Read(u32),
    Phase,
    Terminated,
    Arrived,
    Register(bool),
    Arrive(bool, bool),
    Advance,
    Terminate,
    Wait(bool, bool),
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Phaser, "<init>", "()V" | "(I)V") => Self::Init(false, descriptor == "(I)V"),
        (Class::Phaser, "<init>", "(Ljava/util/concurrent/Phaser;)V" | "(Ljava/util/concurrent/Phaser;I)V") => Self::Init(true, descriptor.ends_with("I)V")),
        (Class::Phaser, "register", "()I") => Self::Register(false),
        (Class::Phaser, "bulkRegister", "(I)I") => Self::Register(true),
        (Class::Phaser, "arrive" | "arriveAndDeregister" | "arriveAndAwaitAdvance", "()I") => Self::Arrive(name == "arriveAndDeregister", name == "arriveAndAwaitAdvance"),
        (Class::Phaser, "awaitAdvance", "(I)I") => Self::Wait(false, false),
        (Class::Phaser, "awaitAdvanceInterruptibly", "(I)I" | TIMED) => Self::Wait(true, descriptor == TIMED),
        (Class::Phaser, "forceTermination", "()V") => Self::Terminate,
        (Class::Phaser, "isTerminated", "()Z") => Self::Terminated,
        (Class::Phaser, "getPhase", "()I") => Self::Phase,
        (Class::Phaser, "getRegisteredParties", "()I") => Self::Read(PARTIES),
        (Class::Phaser, "getArrivedParties", "()I") => Self::Arrived,
        (Class::Phaser, "getUnarrivedParties", "()I") => Self::Read(LEFT),
        (Class::Phaser, "getRoot", TYPE) => Self::Read(ROOT),
        (Class::Phaser, "getParent", TYPE) => Self::Read(PARENT),
        (Class::Phaser, "onAdvance", "(II)Z") => Self::Advance,
        (Class::Phaser, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Advance => PROTECTED,
            Self::Phase => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn lock(self) -> Option<u32> {
        matches!(
            self,
            Self::Register(_) | Self::Arrive(..) | Self::Wait(..) | Self::Terminate
        )
        .then_some(LOCK)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let read = |slot| get(class, slot, 0);
        let write = |slot, v| [W::LocalGet(0), cast(class), v, set(class, slot)];
        let notify = |code: &mut Vec<W<'static>>, linker: &mut Linker<R>| -> Result<()> {
            code.extend(read(LOCK));
            code.push(W::Call(virtual_call(
                Builtin::Object,
                "notifyAll",
                "()V",
                linker,
            )?));
            Ok(())
        };
        match self {
            Self::Init(parent, count) => {
                let n = if parent { 2 } else { 1 };
                if count {
                    code.extend([
                        W::LocalGet(n),
                        W::I32Const(MAX),
                        W::I32GtU,
                        W::If(BlockType::Empty),
                    ]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalArgumentException),
                        W::Call(concat::word("Illegal number of parties", linker)),
                        code,
                    );
                    code.push(W::End);
                    for field in [PARTIES, LEFT] {
                        code.extend(write(field, W::LocalGet(n)));
                    }
                }
                if parent {
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(write(PARENT, W::LocalGet(1)));
                    for slot in [ROOT, LOCK] {
                        code.extend([W::LocalGet(0), cast(class)]);
                        code.extend(get(class, slot, 1));
                        code.push(set(class, slot));
                    }
                    code.extend([W::LocalGet(0), cast(class)]);
                    code.extend(read(PARTIES));
                    code.extend([
                        W::If(BlockType::Result(ValType::I32)),
                        W::LocalGet(1),
                        W::Call(direct(class, "register", "()I", linker)?),
                        W::Else,
                    ]);
                    phase(class, code);
                    code.extend([W::End, set(class, PHASE), W::Return, W::End]);
                }
                code.extend(write(ROOT, W::LocalGet(0)));
                code.extend(write(
                    LOCK,
                    W::StructNewDefault(linker.builtin_instance(Builtin::Object)),
                ));
            }
            Self::Read(slot) => {
                if slot == LEFT {
                    refresh(class, code);
                }
                code.extend(read(slot));
            }
            Self::Arrived => {
                refresh(class, code);
                code.extend(read(PARTIES));
                code.extend(read(LEFT));
                code.push(W::I32Sub);
            }
            Self::Phase => phase(class, code),
            Self::Terminated => {
                phase(class, code);
                code.extend([W::I32Const(0), W::I32LtS]);
            }
            Self::Advance => code.extend([W::LocalGet(2), W::I32Eqz]),
            Self::Terminate => {
                code.extend(read(ROOT));
                code.push(cast(class));
                phase(class, code);
                code.extend([W::I32Const(i32::MIN), W::I32Or, set(class, PHASE)]);
                notify(code, linker)?;
            }
            Self::Register(bulk) => {
                let n = || if bulk { W::LocalGet(1) } else { W::I32Const(1) };
                if bulk {
                    code.extend([n(), W::I32Const(0), W::I32LtS, W::If(BlockType::Empty)]);
                    throw(Builtin::IllegalArgumentException, linker, code);
                    code.extend([W::End, n(), W::I32Eqz, W::If(BlockType::Empty)]);
                    phase(class, code);
                    code.extend([W::Return, W::End]);
                }
                code.extend([W::I32Const(MAX)]);
                code.extend(read(PARTIES));
                code.extend([W::I32Sub, n(), W::I32LtS, W::If(BlockType::Empty)]);
                bad_state(
                    class,
                    "Attempt to register more than 65535 parties for ",
                    linker,
                    code,
                )?;
                code.push(W::End);
                refresh(class, code);
                // A fully arrived child can accept new parties only in the next phase.
                code.extend(read(LEFT));
                code.push(W::I32Eqz);
                code.extend(read(PARTIES));
                code.extend([
                    W::I32Eqz,
                    W::I32Eqz,
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                ]);
                phase(class, code);
                code.extend([
                    W::Call(direct(class, "awaitAdvance", "(I)I", linker)?),
                    W::Drop,
                    W::End,
                ]);
                refresh(class, code);
                early_termination(class, code);
                code.extend(read(PARTIES));
                code.push(W::I32Eqz);
                code.extend(read(PARENT));
                code.extend([
                    W::RefIsNull,
                    W::I32Eqz,
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    cast(class),
                ]);
                code.extend(read(PARENT));
                code.extend([
                    W::Call(direct(class, "register", "()I", linker)?),
                    set(class, PHASE),
                    W::End,
                ]);
                early_termination(class, code);
                for slot in [PARTIES, LEFT] {
                    code.extend([W::LocalGet(0), cast(class)]);
                    code.extend(read(slot));
                    code.extend([n(), W::I32Add, set(class, slot)]);
                }
                phase(class, code);
            }
            Self::Arrive(remove, wait) => {
                refresh(class, code);
                early_termination(class, code);
                code.extend(read(LEFT));
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                bad_state(
                    class,
                    "Attempted arrival of unregistered party for ",
                    linker,
                    code,
                )?;
                code.push(W::End);
                code.extend(read(PHASE));
                code.push(W::LocalSet(1));
                for slot in [PARTIES, LEFT] {
                    if slot == PARTIES && !remove {
                        continue;
                    }
                    code.extend([W::LocalGet(0), cast(class)]);
                    code.extend(read(slot));
                    code.extend([W::I32Const(1), W::I32Sub, set(class, slot)]);
                }
                code.extend(read(LEFT));
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                code.extend(read(PARENT));
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                // Only the root invokes the user hook and releases the tree.
                let hook = linker
                    .virtual_call(
                        class,
                        &MethodRef {
                            class: OWNER.name().into(),
                            name: "onAdvance".into(),
                            descriptor: "(II)Z".into(),
                        },
                        false,
                    )?
                    .0;
                code.extend([
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::I32Add,
                    W::I32Const(i32::MAX),
                    W::I32And,
                    W::LocalSet(2),
                    W::LocalGet(0),
                    W::LocalGet(1),
                ]);
                code.extend(read(PARTIES));
                code.push(W::Call(hook));
                early_termination(class, code);
                code.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(2),
                    W::I32Const(i32::MIN),
                    W::I32Or,
                    set(class, PHASE),
                    W::Else,
                ]);
                code.extend(write(PHASE, W::LocalGet(2)));
                code.extend([W::LocalGet(0), cast(class)]);
                code.extend(read(PARTIES));
                code.extend([set(class, LEFT), W::End]);
                notify(code, linker)?;
                code.extend([W::LocalGet(if wait { 2 } else { 1 }), W::Return, W::Else]);
                code.extend(read(PARTIES));
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                code.extend(read(PARENT));
                code.extend([
                    W::Call(direct(class, "arriveAndDeregister", "()I", linker)?),
                    W::Return,
                    W::Else,
                ]);
                code.extend(read(PARENT));
                code.extend([
                    W::Call(direct(
                        class,
                        if wait {
                            "arriveAndAwaitAdvance"
                        } else {
                            "arrive"
                        },
                        "()I",
                        linker,
                    )?),
                    W::Return,
                    W::End,
                    W::End,
                    W::End,
                ]);
                if wait {
                    code.push(W::LocalGet(0));
                }
                code.push(W::LocalGet(1));
                if wait {
                    code.push(W::Call(direct(class, "awaitAdvance", "(I)I", linker)?));
                }
                return Ok(vec![ValType::I32; 2]);
            }
            Self::Wait(interruptible, timed) => {
                return wait(class, interruptible, timed, linker, code);
            }
            Self::Text => {
                refresh(class, code);
                let format = linker
                    .special_call(
                        class,
                        &MethodRef {
                            class: "java/lang/Object".into(),
                            name: "toString".into(),
                            descriptor: "()Ljava/lang/String;".into(),
                        },
                        false,
                    )?
                    .0;
                let decimal = static_call(
                    class,
                    Builtin::String,
                    "valueOf",
                    "(I)Ljava/lang/String;",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(format),
                    W::Call(concat::word("[phase = ", linker)),
                ]);
                phase(class, code);
                code.extend([
                    W::Call(decimal),
                    W::Call(concat::word(" parties = ", linker)),
                ]);
                code.extend(read(PARTIES));
                code.extend([
                    W::Call(decimal),
                    W::Call(concat::word(" arrived = ", linker)),
                ]);
                code.extend(read(PARTIES));
                code.extend(read(LEFT));
                code.extend([
                    W::I32Sub,
                    W::Call(decimal),
                    W::Call(concat::word("]", linker)),
                    W::Call(linker.concatenate_strings(8)),
                ]);
            }
        }
        Ok(vec![])
    }
}

fn direct<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .special_call(
            class,
            &MethodRef {
                class: OWNER.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}

fn bad_state<R: Read + Seek>(
    class: u32,
    msg: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let text = direct(class, "toString", "()Ljava/lang/String;", linker)?;
    let [cause, suppressed, _, flags, trace, object] = exceptions::new_throwable(
        linker.exception(Builtin::IllegalStateException),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::Nop,
        true,
    );
    code.extend([
        cause,
        suppressed,
        W::Call(concat::word(msg, linker)),
        W::LocalGet(0),
        W::Call(text),
        W::Call(linker.concatenate_strings(2)),
        flags,
        trace,
        object,
        W::Throw(TAG),
    ]);
    Ok(())
}

fn phase(class: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(class, ROOT, 0));
    code.extend([
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: PHASE,
        },
    ]);
}

fn early_termination(class: u32, code: &mut Vec<W<'static>>) {
    phase(class, code);
    code.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Empty)]);
    phase(class, code);
    code.extend([W::Return, W::End]);
}

fn refresh(class: u32, code: &mut Vec<W<'static>>) {
    phase(class, code);
    code.extend(get(class, PHASE, 0));
    code.push(W::I32Ne);
    phase(class, code);
    code.extend([
        W::I32Const(0),
        W::I32GeS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    phase(class, code);
    code.extend([set(class, PHASE), W::LocalGet(0), cast(class)]);
    code.extend(get(class, PARTIES, 0));
    code.extend([set(class, LEFT), W::End]);
}

fn wait<R: Read + Seek>(
    class: u32,
    interruptible: bool,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (duration, start, left) = (4, 5, 6);
    if timed {
        nonnull(3, linker, code);
        let convert = virtual_call(
            Builtin::Concurrent(Class::TimeUnit),
            "toNanos",
            "(J)J",
            linker,
        )?;
        code.extend([
            W::LocalGet(3),
            W::LocalGet(2),
            W::Call(convert),
            W::LocalSet(duration),
        ]);
        clock(linker, code);
        code.push(W::LocalSet(start));
    }
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    phase(class, code);
    code.extend([W::LocalGet(1), W::I32Ne, W::BrIf(1)]);
    if interruptible {
        let interrupted = static_call(class, Builtin::Thread, "interrupted", "()Z", linker)?;
        code.extend([W::Call(interrupted), W::If(BlockType::Empty)]);
        throw(Builtin::InterruptedException, linker, code);
        code.push(W::End);
    }
    if timed {
        code.push(W::LocalGet(duration));
        clock(linker, code);
        code.extend([
            W::LocalGet(start),
            W::I64Sub,
            W::I64Sub,
            W::I64Const(0),
            W::I64LeS,
            W::LocalGet(duration),
            W::I64Const(0),
            W::I64LeS,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::TimeoutException, linker, code);
        code.push(W::End);
    }
    if !interruptible {
        exceptions::open_catch(code);
    }
    let scratch = if timed {
        7
    } else if interruptible {
        2
    } else {
        4
    };
    compensated(class, scratch, false, linker, code, |linker, code| {
        // A saturation predicate may advance this phaser reentrantly.
        // Do not miss its notification or restart the timeout afterwards.
        phase(class, code);
        code.extend([W::LocalGet(1), W::I32Eq]);
        if timed {
            code.push(W::LocalGet(duration));
            clock(linker, code);
            code.extend([
                W::LocalGet(start),
                W::I64Sub,
                W::I64Sub,
                W::LocalTee(left),
                W::I64Const(0),
                W::I64GtS,
                W::I32And,
            ]);
        }
        code.push(W::If(BlockType::Empty));
        code.extend(get(class, LOCK, 0));
        if timed {
            code.extend([
                W::LocalGet(left),
                W::I64Const(1_000_000),
                W::I64DivU,
                W::LocalGet(left),
                W::I64Const(1_000_000),
                W::I64RemU,
                W::I32WrapI64,
                W::Call(virtual_call(Builtin::Object, "wait", "(JI)V", linker)?),
            ]);
        } else {
            code.push(W::Call(virtual_call(
                Builtin::Object,
                "wait",
                "()V",
                linker,
            )?));
        }
        code.push(W::End);
        Ok(())
    })?;
    if !interruptible {
        code.push(W::Br(2));
        exceptions::close_catch(code);
        code.extend([
            W::LocalTee(3),
            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
                linker.exception(Builtin::InterruptedException),
            )),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(3),
            W::Throw(TAG),
            W::End,
            W::I32Const(1),
            W::LocalSet(2),
        ]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    if !interruptible {
        code.extend([
            W::LocalGet(2),
            W::If(BlockType::Empty),
            W::Call(linker.current_thread()),
            W::Call(virtual_call(Builtin::Thread, "interrupt", "()V", linker)?),
            W::End,
        ]);
    }
    phase(class, code);
    let mut locals = if timed {
        vec![ValType::I64; 3]
    } else if interruptible {
        vec![]
    } else {
        vec![ValType::I32, PAYLOAD]
    };
    locals.extend_from_slice(COMPENSATION);
    Ok(locals)
}
