//! Shared charset coding results and their exception conversions.

use super::*;
use crate::wasm::bytecode::{
    Value,
    boxing::Primitive,
    collections,
    concat::word,
    documents::{field, virtual_call},
    instant::static_call,
};
use crate::{java::classfile::MethodRef, wasm::archive_runtime::charset_encoder as abi};

pub(super) const BUILTIN: Builtin = Builtin::Nio(Class::CoderResult);
pub(in crate::wasm::bytecode) const CONSTANTS: &[&str] = &["UNDERFLOW", "OVERFLOW"];
pub(super) const FIELDS: &[ValType] = &[ValType::I32, ValType::I32];
pub(super) const KIND: u32 = 0;
pub(super) const LENGTH: u32 = 1;
const NAMES: &[&str] = &["UNDERFLOW", "OVERFLOW", "MALFORMED", "UNMAPPABLE"];
const PROTOTYPE: &str = "(I)Ljava/nio/charset/CoderResult;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Is(i32),
    Error,
    Length,
    Factory(bool),
    Throw,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (CoderResult, "isUnderflow", "()Z") => Self::Is(abi::UNDERFLOW),
        (CoderResult, "isOverflow", "()Z") => Self::Is(abi::OVERFLOW),
        (CoderResult, "isMalformed", "()Z") => Self::Is(abi::MALFORMED),
        (CoderResult, "isUnmappable", "()Z") => Self::Is(abi::UNMAPPABLE),
        (CoderResult, "isError", "()Z") => Self::Error,
        (CoderResult, "length", "()I") => Self::Length,
        (CoderResult, "malformedForLength" | "unmappableForLength", PROTOTYPE) =>
            Self::Factory(name == "unmappableForLength"),
        (CoderResult, "throwException", "()V") => Self::Throw,
        (CoderResult, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Factory(_)) {
            STATIC
        } else {
            0
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Is(kind) => {
                field(class, KIND, 0, code);
                code.extend([W::I32Const(kind), W::I32Eq]);
            }
            Self::Error | Self::Length => {
                field(class, KIND, 0, code);
                code.extend([W::I32Const(abi::MALFORMED), W::I32GeU]);
                if matches!(self, Self::Length) {
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::UnsupportedOperationException),
                    ));
                    code.push(W::End);
                    field(class, LENGTH, 0, code);
                }
            }
            Self::Factory(unmappable) => return factory(class, unmappable, linker, code),
            Self::Throw => {
                for (status, error) in [
                    (abi::UNDERFLOW, Builtin::BufferUnderflowException),
                    (abi::OVERFLOW, Builtin::BufferOverflowException),
                ] {
                    field(class, KIND, 0, code);
                    code.extend([W::I32Const(status), W::I32Eq, W::If(BlockType::Empty)]);
                    code.extend(exceptions::throw_new(linker.exception(error)));
                    code.push(W::End);
                }
                field(class, LENGTH, 0, code);
                code.push(W::I32Const(0));
                field(class, LENGTH, 0, code);
                code.push(W::I32Sub);
                field(class, KIND, 0, code);
                code.extend([
                    W::I32Const(abi::MALFORMED),
                    W::I32Eq,
                    W::Select,
                    W::LocalSet(1),
                ]);
                exceptions::io::coding_error(class, 1, 2, linker, code)?;
                return Ok(vec![ValType::I32, PAYLOAD]);
            }
            Self::Text => {
                for (kind, name) in NAMES.iter().enumerate() {
                    field(class, KIND, 0, code);
                    code.extend([W::I32Const(kind as i32), W::I32Eq, W::If(BlockType::Empty)]);
                    code.push(W::Call(word(name, linker)));
                    if kind >= abi::MALFORMED as usize {
                        code.push(W::Call(word("[", linker)));
                        field(class, LENGTH, 0, code);
                        let string = static_call(
                            class,
                            Builtin::Wrapper(Primitive::Int),
                            "toString",
                            "(I)Ljava/lang/String;",
                            linker,
                        )?;
                        code.extend([
                            W::Call(string),
                            W::Call(word("]", linker)),
                            W::Call(linker.concatenate_strings(4)),
                        ]);
                    }
                    code.extend([W::Return, W::End]);
                }
                code.push(W::Unreachable);
            }
        }
        Ok(Vec::new())
    }
}

fn factory<R: Read + Seek>(
    class: u32,
    unmappable: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const KEY: u32 = 1;
    const CACHE: u32 = 2;
    const RESULT: u32 = 3;
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
    ]);
    let invalid = linker.exception(Builtin::IllegalArgumentException);
    let message = W::Call(word("Non-positive length", linker));
    exceptions::throw_new_with_message(invalid, message, code);
    code.push(W::End);

    let map = Builtin::Collections(collections::Class::HashMap);
    let map_class = linker.builtin_instance(map);
    let key = if unmappable {
        "java/nio/charset/CoderResult/unmappable"
    } else {
        "java/nio/charset/CoderResult/malformed"
    };
    let global = linker.builtin_global(key, Value::Ref(map_class));
    let constructor = MethodRef {
        class: map.name().into(),
        name: "<init>".into(),
        descriptor: "()V".into(),
    };
    let init = linker
        .construct(class, &constructor, map_class, map_class)?
        .expect("HashMap constructor");
    let get = virtual_call(map, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", linker)?;
    let put = virtual_call(
        map,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    let box_int = linker.wrapper_factory(Primitive::Int);
    let kind = if unmappable {
        abi::UNMAPPABLE
    } else {
        abi::MALFORMED
    };
    code.extend([
        W::LocalGet(0),
        W::Call(box_int),
        W::LocalSet(KEY),
        W::GlobalGet(global),
        W::LocalTee(CACHE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(map_class),
        W::LocalTee(CACHE),
        W::Call(init),
        W::LocalGet(CACHE),
        cast(map_class),
        W::GlobalSet(global),
        W::End,
        W::LocalGet(CACHE),
        W::LocalGet(KEY),
        W::Call(get),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(CACHE),
        W::LocalGet(KEY),
        W::I32Const(kind),
        W::LocalGet(0),
        W::StructNew(linker.builtin_instance(BUILTIN)),
        W::LocalTee(RESULT),
        W::Call(put),
        W::Drop,
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(vec![PAYLOAD; 3])
}

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let kind = if name == "OVERFLOW" {
        abi::OVERFLOW
    } else {
        abi::UNDERFLOW
    };
    code.extend([
        W::I32Const(kind),
        W::I32Const(0),
        W::StructNew(linker.builtin_instance(BUILTIN)),
    ]);
}

pub(super) fn common<R: Read + Seek>(
    kind: usize,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let slot = linker.object_constant(BUILTIN, CONSTANTS[kind]);
    code.extend([
        W::Call(linker.initialize(slot.owner)),
        W::GlobalGet(slot.index),
    ]);
}

pub(super) fn from_step<R: Read + Seek>(
    from: u32,
    kind: u32,
    length: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for state in [abi::UNDERFLOW, abi::OVERFLOW] {
        code.extend([
            W::LocalGet(kind),
            W::I32Const(state),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        common(state as usize, linker, code);
        code.extend([W::Return, W::End]);
    }
    code.extend([
        W::LocalGet(kind),
        W::I32Const(abi::MALFORMED),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    for (factory, tail) in [
        ("malformedForLength", W::Else),
        ("unmappableForLength", W::End),
    ] {
        code.push(W::LocalGet(length));
        code.extend([
            W::Call(static_call(from, BUILTIN, factory, PROTOTYPE, linker)?),
            tail,
        ]);
    }
    Ok(())
}
