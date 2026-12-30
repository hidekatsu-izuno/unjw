//! ThreadLocalRandom samples from state owned by the current Java thread.

mod integer;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{FINAL, MethodRef, PRIVATE, PROTECTED, PUBLIC, STATIC},
    wasm::bytecode::{
        Value,
        collections::{
            Class as Collection,
            random::{
                self,
                stream::{Kind, Source},
            },
        },
        documents::{cast, field, throw, virtual_call},
        exceptions::{Builtin, PAYLOAD},
        instant::static_call,
        link::Linker,
        threads,
    },
};

use super::Class;

const OWNER: Builtin = Builtin::Concurrent(Class::ThreadLocalRandom);
const CURRENT: &str = "()Ljava/util/concurrent/ThreadLocalRandom;";
const STEP: i64 = 0x9e3779b97f4a7c15_u64 as i64;
const SEED_INCREMENT: i64 = 0xbb67ae8584caa73b_u64 as i64;

#[derive(Clone, Copy)]
pub(super) enum Method {
    Current,
    ReadResolve,
    Constructor,
    SetSeed,
    Seed,
    Next,
    Int,
    Long,
    Float,
    Double,
    Boolean,
    Floating { wide: bool, ranged: bool },
    Stream(Source),
    Range(integer::Width, bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::ThreadLocalRandom, "current", CURRENT) => Self::Current,
        (Class::ThreadLocalRandom, "readResolve", "()Ljava/lang/Object;") => Self::ReadResolve,
        (Class::ThreadLocalRandom, "<init>", "()V") => Self::Constructor,
        (Class::ThreadLocalRandom, "setSeed", "(J)V") => Self::SetSeed,
        (Class::ThreadLocalRandom, "nextSeed", "()J") => Self::Seed,
        (Class::ThreadLocalRandom, "next", "(I)I") => Self::Next,
        (Class::ThreadLocalRandom, "nextInt", "()I") => Self::Int,
        (Class::ThreadLocalRandom, "nextLong", "()J") => Self::Long,
        (Class::ThreadLocalRandom, "nextBoolean", "()Z") => Self::Boolean,
        (Class::ThreadLocalRandom, "nextFloat", "(F)F" | "(FF)F") =>
            Self::Floating { wide: false, ranged: descriptor == "(FF)F" },
        (Class::ThreadLocalRandom, "nextDouble", "(D)D" | "(DD)D") =>
            Self::Floating { wide: true, ranged: descriptor == "(DD)D" },
        (Class::ThreadLocalRandom, "ints", "()Ljava/util/stream/IntStream;" | "(J)Ljava/util/stream/IntStream;" | "(II)Ljava/util/stream/IntStream;" | "(JII)Ljava/util/stream/IntStream;") =>
            Self::Stream(Source::new(Kind::Int, Collection::Random, descriptor)),
        (Class::ThreadLocalRandom, "longs", "()Ljava/util/stream/LongStream;" | "(J)Ljava/util/stream/LongStream;" | "(JJ)Ljava/util/stream/LongStream;" | "(JJJ)Ljava/util/stream/LongStream;") =>
            Self::Stream(Source::new(Kind::Long, Collection::Random, descriptor)),
        (Class::ThreadLocalRandom, "doubles", "()Ljava/util/stream/DoubleStream;" | "(J)Ljava/util/stream/DoubleStream;" | "(DD)Ljava/util/stream/DoubleStream;" | "(JDD)Ljava/util/stream/DoubleStream;") =>
            Self::Stream(Source::new(Kind::Double, Collection::Random, descriptor)),
        (Class::ThreadLocalRandom, "nextFloat", "()F") => Self::Float,
        (Class::ThreadLocalRandom, "nextDouble", "()D") => Self::Double,
        (Class::ThreadLocalRandom, "nextInt", "(I)I" | "(II)I") => Self::Range(integer::Width::Int, descriptor == "(II)I"),
        (Class::ThreadLocalRandom, "nextLong", "(J)J" | "(JJ)J") => Self::Range(integer::Width::Long, descriptor == "(JJ)J"),
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Current => PUBLIC | STATIC,
            Self::Constructor | Self::ReadResolve => PRIVATE,
            Self::Seed => FINAL,
            Self::Next => PROTECTED,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Current | Self::ReadResolve => {
                let instance = linker.builtin_instance(OWNER);
                let singleton = linker.builtin_global(
                    "java/util/concurrent/ThreadLocalRandom/instance",
                    Value::Ref(instance),
                );
                crate::wasm::bytecode::resource::load_or_init_default(instance, singleton, code);
            }
            Self::Constructor => {}
            Self::SetSeed => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::Seed => return seed(class, linker, code),
            Self::Next => {
                let next = virtual_call(OWNER, "nextInt", "()I", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(next),
                    W::I32Const(32),
                    W::LocalGet(1),
                    W::I32Sub,
                    W::I32ShrU,
                ]);
            }
            Self::Int | Self::Long => {
                let (next, _) = linker.special_call(
                    class,
                    &MethodRef {
                        class: OWNER.name().into(),
                        name: "nextSeed".into(),
                        descriptor: "()J".into(),
                    },
                    false,
                )?;
                code.extend([W::LocalGet(0), W::Call(next), W::LocalSet(1)]);
                let int = matches!(self, Self::Int);
                mix(1, !int, code);
                if int {
                    code.extend([W::I64Const(32), W::I64ShrU, W::I32WrapI64]);
                }
                return Ok(vec![ValType::I64]);
            }
            Self::Float => {
                let next = virtual_call(OWNER, "nextInt", "()I", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(next),
                    W::I32Const(8),
                    W::I32ShrU,
                    W::F32ConvertI32U,
                    W::F32Const((1.0 / 16_777_216.0_f32).into()),
                    W::F32Mul,
                ]);
            }
            Self::Double => {
                let next = virtual_call(OWNER, "nextLong", "()J", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(next),
                    W::I64Const(11),
                    W::I64ShrU,
                    W::F64ConvertI64U,
                    W::F64Const((1.0 / 9_007_199_254_740_992.0_f64).into()),
                    W::F64Mul,
                ]);
            }
            Self::Boolean => {
                let next = virtual_call(OWNER, "nextInt", "()I", linker)?;
                code.extend([W::LocalGet(0), W::Call(next), W::I32Const(0), W::I32LtS]);
            }
            Self::Floating { wide, ranged } => {
                return random::floating(wide, ranged, class, linker, code);
            }
            Self::Stream(source) => return source.emit(linker, code),
            Self::Range(width, interval) => return integer::bounded(width, interval, linker, code),
        }
        Ok(vec![])
    }
}

fn seed<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const THREAD: u32 = 1;
    const SEED: u32 = 2;
    let class = linker.builtin_instance(Builtin::Thread);
    let counter = linker.builtin_global("java/util/concurrent/ThreadLocalRandom/seeder", Value::Long);
    code.extend([W::Call(linker.current_thread()), W::LocalSet(THREAD)]);
    field(class, threads::RANDOM_INITIALIZED, THREAD, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let nano_time = static_call(caller, Builtin::System, "nanoTime", "()J", linker)?;
    let current_time = static_call(caller, Builtin::System, "currentTimeMillis", "()J", linker)?;
    code.extend([
        W::GlobalGet(counter),
        W::LocalTee(SEED),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::Call(nano_time),
        W::Call(current_time),
        W::I64Xor,
        W::LocalSet(SEED),
        W::End,
        W::LocalGet(SEED),
        W::I64Const(SEED_INCREMENT),
        W::I64Add,
        W::GlobalSet(counter),
        W::LocalGet(THREAD),
        cast(class),
    ]);
    mix(SEED, true, code);
    code.extend([
        W::StructSet {
            struct_type_index: class,
            field_index: threads::RANDOM_SEED,
        },
        W::LocalGet(THREAD),
        cast(class),
        W::I32Const(1),
        W::StructSet {
            struct_type_index: class,
            field_index: threads::RANDOM_INITIALIZED,
        },
        W::End,
        W::LocalGet(THREAD),
        cast(class),
    ]);
    field(class, threads::RANDOM_SEED, THREAD, code);
    if linker.classes.target_release() >= 17 {
        field(class, threads::ID, THREAD, code);
        code.extend([W::I64Const(1), W::I64Shl, W::I64Add]);
    }
    code.extend([
        W::I64Const(STEP),
        W::I64Add,
        W::LocalTee(SEED),
        W::StructSet {
            struct_type_index: class,
            field_index: threads::RANDOM_SEED,
        },
        W::LocalGet(SEED),
    ]);
    Ok(vec![PAYLOAD, ValType::I64])
}

fn mix(value: u32, full: bool, code: &mut Vec<W<'static>>) {
    for multiplier in [0xff51afd7ed558ccd_u64, 0xc4ceb9fe1a85ec53] {
        code.extend([
            W::LocalGet(value),
            W::LocalGet(value),
            W::I64Const(33),
            W::I64ShrU,
            W::I64Xor,
            W::I64Const(multiplier as i64),
            W::I64Mul,
            W::LocalSet(value),
        ]);
    }
    code.push(W::LocalGet(value));
    if full {
        code.extend([W::LocalGet(value), W::I64Const(33), W::I64ShrU, W::I64Xor]);
    }
}
