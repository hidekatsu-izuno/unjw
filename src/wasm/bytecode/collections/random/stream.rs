//! Lazy primitive sources. Only explicit sizes give Random sized spliterators. The
//! RandomGenerator defaults compose an unsized supplier with limit().
use super::*;
use crate::wasm::bytecode::{Signature, exceptions::PAYLOAD, streams};

const GENERATOR: Builtin = Builtin::Collections(Class::RandomGenerator);
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::wasm::bytecode) enum Kind {
    Int,
    Long,
    Double,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Source {
    kind: Kind,
    sized: bool,
    ranged: bool,
    default: bool,
    split: bool,
}

impl Kind {
    fn stream(self) -> streams::Class {
        match self {
            Self::Int => streams::Class::IntStream,
            Self::Long => streams::Class::LongStream,
            Self::Double => streams::Class::DoubleStream,
        }
    }

    pub(in crate::wasm::bytecode) fn range<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        let class = linker.classes.load_builtin(OWNER);
        let mut code = vec![];
        let (ty, locals) = match self {
            Self::Int => (
                Value::Int,
                range::integer(range::Integer::Int, true, class, linker, &mut code)?,
            ),
            Self::Long => (
                Value::Long,
                range::integer(range::Integer::Long, true, class, linker, &mut code)?,
            ),
            Self::Double => (
                Value::Double,
                range::floating(true, true, class, linker, &mut code)?,
            ),
        };
        code.push(W::End);
        Ok((
            Signature {
                params: vec![Value::Ref(class), ty, ty],
                result: Some(ty),
            },
            Body::new(locals, code),
        ))
    }
}

impl Source {
    pub(in crate::wasm::bytecode) fn new(kind: Kind, class: Class, desc: &str) -> Self {
        let args = desc.find(')').unwrap() - 1;
        Self {
            kind,
            sized: args % 2 == 1,
            ranged: args >= 2,
            default: class == Class::RandomGenerator,
            split: class == Class::SplittableRandom,
        }
    }
    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let first = 1 + u32::from(self.sized);
        let end = first + 1;
        if self.sized {
            code.extend([W::LocalGet(1), W::I64Const(0), W::I64GeS]);
            range::require("size must be non-negative", linker, code);
        }
        if self.ranged {
            code.extend([
                W::LocalGet(first),
                W::LocalGet(end),
                match self.kind {
                    Kind::Int => W::I32LtS,
                    Kind::Long => W::I64LtS,
                    Kind::Double => W::F64Lt,
                },
            ]);
            if self.kind == Kind::Double {
                match linker.classes.target_release() {
                    21.. => code.extend([
                        W::LocalGet(first),
                        W::F64Const(f64::NEG_INFINITY.into()),
                        W::F64Gt,
                        W::I32And,
                        W::LocalGet(end),
                        W::F64Const(f64::INFINITY.into()),
                        W::F64Lt,
                        W::I32And,
                    ]),
                    17..=20 => code.extend([
                        W::LocalGet(end),
                        W::LocalGet(first),
                        W::F64Sub,
                        W::F64Const(f64::INFINITY.into()),
                        W::F64Lt,
                        W::I32And,
                    ]),
                    _ => {}
                }
            }
            range::require(range::RANGE_ERROR, linker, code);
        }
        if self.default && self.sized {
            let (name, args) = match self.kind {
                Kind::Int => ("ints", "II"),
                Kind::Long => ("longs", "JJ"),
                Kind::Double => ("doubles", "DD"),
            };
            let stream = Builtin::Streams(self.kind.stream());
            let desc = format!(
                "({})L{};",
                if self.ranged { args } else { "" },
                stream.name()
            );
            code.push(W::LocalGet(0));
            if self.ranged {
                code.extend([W::LocalGet(first), W::LocalGet(end)]);
            }
            code.extend([
                W::Call(virtual_call(GENERATOR, name, &desc, linker)?),
                W::LocalGet(1),
                W::Call(virtual_call(
                    stream,
                    "limit",
                    &format!("(J)L{};", stream.name()),
                    linker,
                )?),
            ]);
            return Ok(vec![]);
        }
        let supplier = first + 2 * u32::from(self.ranged);
        let mode = if !self.ranged {
            0
        } else if self.default {
            2
        } else {
            1
        };
        code.extend([W::LocalGet(0), W::I32Const(self.kind as i32 * 3 + mode)]);
        for arg in [first, end] {
            if self.ranged {
                code.push(W::LocalGet(arg));
                match self.kind {
                    Kind::Int => code.push(W::I64ExtendI32S),
                    Kind::Long => (),
                    Kind::Double => code.push(W::I64ReinterpretF64),
                }
            } else {
                code.push(W::I64Const(0));
            }
        }
        code.extend([
            W::StructNew(linker.builtin_instance(Builtin::Collections(if self.split {
                Class::SplitRandomSupplier
            } else {
                Class::RandomSupplier
            }))),
            W::LocalSet(supplier),
        ]);
        // Long.MAX_VALUE is only an estimate unless a size was supplied.
        let size = (!self.default && self.sized).then_some(W::LocalGet(1));
        streams::random_source(self.kind, supplier, size, linker, code);
        Ok(vec![PAYLOAD])
    }
}

// Before RandomGenerator, a SplittableRandom prefix used its own child
// generator. Keep the original mode and bounds for subsequent nested splits.
pub(in crate::wasm::bytecode) fn split_prefix<R: Read + Seek>(
    prefix: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() >= 17 {
        return Ok(());
    }
    let class = linker.builtin_instance(Builtin::Collections(Class::SplitRandomSupplier));
    code.extend([
        W::LocalGet(prefix),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    field(class, 0, prefix, code);
    code.push(W::Call(virtual_call(
        split::OWNER_SPLIT,
        "split",
        "()Ljava/util/SplittableRandom;",
        linker,
    )?));
    for slot in 1..=3 {
        field(class, slot, prefix, code);
    }
    code.extend([W::StructNew(class), W::LocalSet(prefix), W::End]);
    Ok(())
}

pub(super) fn supply<R: Read + Seek>(
    class: u32,
    split: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let modern = linker.classes.target_release() >= 17;
    let owner = if split {
        split::OWNER_SPLIT
    } else if modern {
        GENERATOR
    } else {
        OWNER
    };
    for (kind, name, plain, ranged) in [
        (Kind::Int, "nextInt", "()I", "(II)I"),
        (Kind::Long, "nextLong", "()J", "(JJ)J"),
        (Kind::Double, "nextDouble", "()D", "(DD)D"),
    ] {
        for mode in 0..=if modern { 2 } else { 1 } {
            field(class, 1, 0, code);
            code.extend([
                W::I32Const(kind as i32 * 3 + mode),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            field(class, 0, 0, code);
            if mode != 0 {
                for slot in [2, 3] {
                    field(class, slot, 0, code);
                    match kind {
                        Kind::Int => code.push(W::I32WrapI64),
                        Kind::Double => code.push(W::F64ReinterpretI64),
                        Kind::Long => (),
                    }
                }
            }
            let draw = match mode {
                0 => virtual_call(owner, name, plain, linker)?,
                1 if !split => linker.stream_helper(streams::Helper::RandomRange(kind)),
                _ => virtual_call(owner, name, ranged, linker)?,
            };
            code.push(W::Call(draw));
            match kind {
                Kind::Int => code.push(W::I64ExtendI32S),
                Kind::Double => code.push(W::I64ReinterpretF64),
                Kind::Long => (),
            }
            code.extend([W::Return, W::End]);
        }
    }
    if !split && linker.classes.target_release() >= 22 {
        // Ordinary modes 0..8 returned above. The remaining mode is the
        // high word of the normalized equiDoubles step (see RandomGrid).
        field(class, 2, 0, code);
        field(class, 0, 0, code);
        field(class, 3, 0, code);
        code.extend([
            W::Call(virtual_call(GENERATOR, "nextLong", "(J)J", linker)?),
            W::I64Add,
            W::F64ConvertI64S,
        ]);
        field(class, 1, 0, code);
        code.extend([
            W::I64ExtendI32U,
            W::I64Const(32),
            W::I64Shl,
            W::F64ReinterpretI64,
            W::F64Const(f64::EPSILON.into()),
            W::F64Mul,
            W::F64Mul,
            W::I64ReinterpretF64,
            W::Return,
        ]);
    }
    code.push(W::Unreachable);
    Ok(vec![])
}

pub(super) fn equidistant<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 5;
    const MODE: u32 = 6;
    const LOW: u32 = 7;
    const COUNT: u32 = 8;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
        W::Call(linker.import(Import::RandomGrid)),
        W::LocalSet(COUNT),
        W::LocalSet(LOW),
        W::LocalTee(MODE),
    ]);
    range::require(
        "the boundaries must be finite and the interval must not be empty",
        linker,
        code,
    );
    code.extend([
        W::LocalGet(0),
        W::LocalGet(MODE),
        W::LocalGet(LOW),
        W::LocalGet(COUNT),
        W::StructNew(linker.builtin_instance(Builtin::Collections(Class::RandomSupplier))),
        W::LocalSet(SOURCE),
    ]);
    streams::random_source(Kind::Double, SOURCE, None, linker, code);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I64, ValType::I64])
}
