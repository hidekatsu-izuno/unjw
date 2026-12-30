use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{boxing::Primitive, documents::virtual_call, sam::Sam};

use super::{
    ATOMIC_VALUE, Builtin, Class,
    Class::{
        DoubleAccumulator, DoubleAccumulatorProxy, DoubleAdder, DoubleAdderProxy,
        LongAccumulator, LongAccumulatorProxy, LongAdder, LongAdderProxy,
    },
    Linker, PAYLOAD, cast, get, nonnull, set,
};

#[derive(Clone, Copy)]
enum Operation {
    Initialize,
    Substitute(Class),
    Accumulate,
    Add,
    Step(i64),
    Sum { reset: bool },
    Reset,
    Value(Primitive),
    Text,
}

#[derive(Clone, Copy)]
pub(super) struct Method(Operation, Class);

// Striped64 supplies the first (ATOMIC_VALUE) field.
const FUNCTION: u32 = 1;
const IDENTITY: u32 = 2;

impl Method {
    pub(super) fn is_serialization_hook(self) -> bool {
        matches!(self.0, Operation::Substitute(_))
    }

    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (LongAdder, "writeReplace", "()Ljava/lang/Object;") => Self(Operation::Substitute(LongAdderProxy), class),
        (DoubleAdder, "writeReplace", "()Ljava/lang/Object;") => Self(Operation::Substitute(DoubleAdderProxy), class),
        (LongAdderProxy, "readResolve", "()Ljava/lang/Object;") => Self(Operation::Substitute(LongAdder), class),
        (DoubleAdderProxy, "readResolve", "()Ljava/lang/Object;") => Self(Operation::Substitute(DoubleAdder), class),
        (LongAccumulator, "writeReplace", "()Ljava/lang/Object;") => Self(Operation::Substitute(LongAccumulatorProxy), class),
        (DoubleAccumulator, "writeReplace", "()Ljava/lang/Object;") => Self(Operation::Substitute(DoubleAccumulatorProxy), class),
        (LongAccumulatorProxy, "readResolve", "()Ljava/lang/Object;") => Self(Operation::Substitute(LongAccumulator), class),
        (DoubleAccumulatorProxy, "readResolve", "()Ljava/lang/Object;") => Self(Operation::Substitute(DoubleAccumulator), class),
        (LongAdder | DoubleAdder, "<init>", "()V") => Self(Operation::Initialize, class),
        (LongAccumulator, "<init>", "(Ljava/util/function/LongBinaryOperator;J)V") => Self(Operation::Initialize, class),
        (DoubleAccumulator, "<init>", "(Ljava/util/function/DoubleBinaryOperator;D)V") => Self(Operation::Initialize, class),
        (LongAccumulator, "accumulate", "(J)V") => Self(Operation::Accumulate, class),
        (DoubleAccumulator, "accumulate", "(D)V") => Self(Operation::Accumulate, class),
        (LongAccumulator, "get" | "getThenReset", "()J") => Self(Operation::Sum { reset: name == "getThenReset" }, class),
        (DoubleAccumulator, "get" | "getThenReset", "()D") => Self(Operation::Sum { reset: name == "getThenReset" }, class),
        (LongAdder, "add", "(J)V") => Self(Operation::Add, class),
        (DoubleAdder, "add", "(D)V") => Self(Operation::Add, class),
        (LongAdder, "increment" | "decrement", "()V") => Self(Operation::Step(if name == "increment" { 1 } else { -1 }), class),
        (LongAdder, "sum", "()J") => Self(Operation::Sum { reset: false }, class),
        (DoubleAdder, "sum", "()D") => Self(Operation::Sum { reset: false }, class),
        (LongAdder, "sumThenReset", "()J") => Self(Operation::Sum { reset: true }, class),
        (DoubleAdder, "sumThenReset", "()D") => Self(Operation::Sum { reset: true }, class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "reset", "()V") => Self(Operation::Reset, class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "intValue", "()I") => Self(Operation::Value(Primitive::Int), class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "longValue", "()J") => Self(Operation::Value(Primitive::Long), class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "floatValue", "()F") => Self(Operation::Value(Primitive::Float), class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "doubleValue", "()D") => Self(Operation::Value(Primitive::Double), class),
        (LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator, "toString", "()Ljava/lang/String;") => Self(Operation::Text, class),
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let double = matches!(self.1, DoubleAdder | DoubleAccumulator);
        let accumulator = matches!(self.1, LongAccumulator | DoubleAccumulator);
        let read = |code: &mut Vec<W<'static>>| {
            code.extend(get(class, ATOMIC_VALUE, 0));
            if double {
                code.push(W::F64ReinterpretI64);
            }
        };
        let reset = |code: &mut Vec<W<'static>>| {
            code.extend([W::LocalGet(0), cast(class)]);
            if accumulator {
                code.extend(get(class, IDENTITY, 0));
            } else {
                code.push(W::I64Const(0));
            }
            code.push(set(class, ATOMIC_VALUE));
        };
        let primitive = if double {
            Primitive::Double
        } else {
            Primitive::Long
        };
        let owner = Builtin::Concurrent(self.1);
        match self.0 {
            Operation::Substitute(target) => {
                // Only the proxy's current double value is typed as D. Both
                // identities and the Striped64 base store raw long bits.
                let target = linker.builtin_instance(Builtin::Concurrent(target));
                code.extend(get(class, ATOMIC_VALUE, 0));
                match self.1 {
                    DoubleAdder | DoubleAccumulator => code.push(W::F64ReinterpretI64),
                    DoubleAdderProxy | DoubleAccumulatorProxy => code.push(W::I64ReinterpretF64),
                    _ => {}
                }
                if accumulator || matches!(self.1, LongAccumulatorProxy | DoubleAccumulatorProxy) {
                    code.extend(get(class, FUNCTION, 0));
                    code.extend(get(class, IDENTITY, 0));
                }
                code.push(W::StructNew(target));
            }
            Operation::Initialize => {
                if accumulator {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(1),
                        set(class, FUNCTION),
                    ]);
                    code.extend([W::LocalGet(0), cast(class), W::LocalGet(2)]);
                    if double {
                        code.push(W::I64ReinterpretF64);
                    }
                    code.push(set(class, IDENTITY));
                    reset(code);
                }
            }
            Operation::Accumulate => {
                let operator = Sam::by_name(if double {
                    "java/util/function/DoubleBinaryOperator"
                } else {
                    "java/util/function/LongBinaryOperator"
                })
                .unwrap();
                let apply = virtual_call(
                    Builtin::Sam(operator),
                    operator.method,
                    operator.descriptor,
                    linker,
                )?;
                let (function, previous, next) = (2, 3, 4);
                code.extend(get(class, FUNCTION, 0));
                code.push(W::LocalSet(function));
                nonnull(function, linker, code);
                code.extend([W::Loop(BlockType::Empty), W::LocalGet(function)]);
                code.extend(get(class, ATOMIC_VALUE, 0));
                code.push(W::LocalTee(previous));
                if double {
                    code.push(W::F64ReinterpretI64);
                }
                code.extend([W::LocalGet(1), W::Call(apply)]);
                if double {
                    code.push(W::I64ReinterpretF64);
                }
                // Compare raw bits, including NaN payloads and the sign of zero.
                // A callback may have yielded to a different guest thread.
                code.extend([
                    W::LocalTee(next),
                    W::LocalGet(previous),
                    W::I64Eq,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                code.extend(get(class, ATOMIC_VALUE, 0));
                code.extend([
                    W::LocalGet(previous),
                    W::I64Ne,
                    W::BrIf(0),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(next),
                    set(class, ATOMIC_VALUE),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD, ValType::I64, ValType::I64]);
            }
            Operation::Add => {
                code.extend([W::LocalGet(0), cast(class)]);
                read(code);
                code.push(W::LocalGet(1));
                if double {
                    code.extend([W::F64Add, W::I64ReinterpretF64]);
                } else {
                    code.push(W::I64Add);
                }
                code.push(set(class, ATOMIC_VALUE));
            }
            Operation::Step(delta) => {
                let add = virtual_call(owner, "add", "(J)V", linker)?;
                code.extend([W::LocalGet(0), W::I64Const(delta), W::Call(add)]);
            }
            Operation::Sum { reset: clear } => {
                read(code);
                if clear {
                    reset(code);
                }
            }
            Operation::Reset => reset(code),
            Operation::Value(_) | Operation::Text => {
                let sum = virtual_call(
                    owner,
                    if accumulator { "get" } else { "sum" },
                    if double { "()D" } else { "()J" },
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(sum)]);
                if let Operation::Value(target) = self.0 {
                    primitive.convert(target, code);
                } else {
                    let value_of = linker.call(
                        class,
                        &MethodRef {
                            class: Builtin::String.name().into(),
                            name: "valueOf".into(),
                            descriptor: format!("({})Ljava/lang/String;", primitive.descriptor()),
                        },
                        false,
                    )?;
                    code.push(W::Call(value_of));
                }
            }
        }
        Ok(Vec::new())
    }
}
