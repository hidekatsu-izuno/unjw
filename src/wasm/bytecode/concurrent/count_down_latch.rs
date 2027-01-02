//! A shared one-shot counter with interruptible waits.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;

use super::{Builtin, Class, Linker, PAYLOAD, future_task::clock};
use crate::wasm::bytecode::{
    concat,
    documents::{cast, field, virtual_call},
    exceptions,
};

pub(in crate::wasm::bytecode) const COUNT: u32 = 0;
pub(in crate::wasm::bytecode) const LOCK: u32 = 1;
const NANOS_PER_MILLI: i64 = 1_000_000;
pub(super) const TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Z";
pub(super) const FIELDS: &[ValType] = &[ValType::I32, PAYLOAD];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init,
    Count,
    Decrement,
    Await(bool),
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::CountDownLatch, "<init>", "(I)V") => Self::Init,
        (Class::CountDownLatch, "getCount", "()J") => Self::Count,
        (Class::CountDownLatch, "countDown", "()V") => Self::Decrement,
        (Class::CountDownLatch, "await", "()V" | TIMED) => Self::Await(descriptor == TIMED),
        (Class::CountDownLatch, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub(super) fn lock(self) -> Option<u32> {
        matches!(self, Self::Decrement | Self::Await(_)).then_some(LOCK)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init => {
                code.extend([
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::I32LtS,
                    W::If(BlockType::Empty),
                ]);
                raise(Builtin::IllegalArgumentException, "count < 0", linker, code);
                code.push(W::End);
                store(class, COUNT, W::LocalGet(1), code);
                let lock = linker.builtin_instance(Builtin::Object);
                store(class, LOCK, W::StructNewDefault(lock), code);
                Ok(Vec::new())
            }
            Self::Count => {
                field(class, COUNT, 0, code);
                code.push(W::I64ExtendI32S);
                Ok(Vec::new())
            }
            Self::Decrement => {
                field(class, COUNT, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                code.extend([W::LocalGet(1), W::I32Const(1), W::I32Sub, W::LocalSet(1)]);
                store(class, COUNT, W::LocalGet(1), code);
                code.extend([W::LocalGet(1), W::I32Eqz, W::If(BlockType::Empty)]);
                field(class, LOCK, 0, code);
                code.extend([
                    W::Call(virtual_call(Builtin::Object, "notifyAll", "()V", linker)?),
                    W::End,
                ]);
                Ok(vec![ValType::I32])
            }
            Self::Await(timed) => wait(class, timed, linker, code),
            Self::Text => {
                let (format, _) = linker.special_call(
                    class,
                    &MethodRef {
                        class: "java/lang/Object".into(),
                        name: "toString".into(),
                        descriptor: "()Ljava/lang/String;".into(),
                    },
                    false,
                )?;
                let decimal = linker.call(
                    class,
                    &MethodRef {
                        class: "java/lang/String".into(),
                        name: "valueOf".into(),
                        descriptor: "(I)Ljava/lang/String;".into(),
                    },
                    false,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(format),
                    W::Call(concat::word("[Count = ", linker)),
                ]);
                field(class, COUNT, 0, code);
                code.extend([
                    W::Call(decimal),
                    W::Call(concat::word("]", linker)),
                    W::Call(linker.concatenate_strings(4)),
                ]);
                Ok(Vec::new())
            }
        }
    }
}

fn wait<R: Read + Seek>(
    class: u32,
    timed: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const TIMEOUT: u32 = 3;
    const START: u32 = 4;
    const REMAINING: u32 = 5;
    if timed {
        code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
        let null_unit = match linker.classes.target_release() {
            17 => Some(
                "Cannot invoke \"java.util.concurrent.TimeUnit.toNanos(long)\" because \"<parameter2>\" is null",
            ),
            release if release >= 21 => Some(
                "Cannot invoke \"java.util.concurrent.TimeUnit.toNanos(long)\" because \"unit\" is null",
            ),
            _ => None,
        };
        if let Some(message) = null_unit {
            raise(Builtin::NullPointerException, message, linker, code);
        } else {
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NullPointerException),
            ));
        }
        code.push(W::End);
        let convert = virtual_call(
            Builtin::Concurrent(Class::TimeUnit),
            "toNanos",
            "(J)J",
            linker,
        )?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(convert),
            W::LocalSet(TIMEOUT),
        ]);
        clock(linker, code);
        code.push(W::LocalSet(START));
    }

    let interrupted = linker.call(
        class,
        &MethodRef {
            class: "java/lang/Thread".into(),
            name: "interrupted".into(),
            descriptor: "()Z".into(),
        },
        false,
    )?;
    code.extend([W::Call(interrupted), W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::InterruptedException),
    ));
    code.extend([W::End, W::Loop(BlockType::Empty)]);
    field(class, COUNT, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    if timed {
        code.push(W::I32Const(1));
    }
    code.extend([W::Return, W::End]);
    if timed {
        code.extend([
            W::LocalGet(TIMEOUT),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
            W::LocalGet(TIMEOUT),
        ]);
        clock(linker, code);
        code.extend([
            W::LocalGet(START),
            W::I64Sub,
            W::I64Sub,
            W::LocalTee(REMAINING),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
        field(class, LOCK, 0, code);
        code.extend([
            W::LocalGet(REMAINING),
            W::I64Const(NANOS_PER_MILLI),
            W::I64DivU,
            W::LocalGet(REMAINING),
            W::I64Const(NANOS_PER_MILLI),
            W::I64RemU,
            W::I32WrapI64,
            W::Call(virtual_call(Builtin::Object, "wait", "(JI)V", linker)?),
        ]);
    } else {
        field(class, LOCK, 0, code);
        code.push(W::Call(virtual_call(
            Builtin::Object,
            "wait",
            "()V",
            linker,
        )?));
    }
    code.extend([W::Br(0), W::End, W::Unreachable]);
    Ok(if timed {
        vec![ValType::I64; 3]
    } else {
        Vec::new()
    })
}

fn store(class: u32, slot: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
    ]);
}

fn raise<R: Read + Seek>(
    kind: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(linker.exception(kind), W::Call(message), code);
}
