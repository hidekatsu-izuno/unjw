//! Java's seeded Random generator and inherited primitive operations.

mod distribution;
mod factory;
mod jumps;
mod xoshiro;
use jumps::Operation as Jump;
use xoshiro::Operation as Xor;
mod lxm;
mod lxm64;
use factory::Operation as Factory;
use lxm::Operation as Lxm;
mod generators;
use generators::Operation as Modern;
mod range;
pub(in crate::wasm::bytecode) use range::floating;
mod split;
pub(in crate::wasm::bytecode) mod stream;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{MethodRef, PROTECTED, PUBLIC, SYNCHRONIZED},
    wasm::{
        archive_runtime::Import,
        bytecode::{
            Body, Value,
            concat::word,
            documents::{cast, field, nonnull, virtual_call},
            exceptions::{Builtin, throw_new_with_message},
            instant::static_call,
            link::Linker,
        },
    },
};

use super::{Class, Class::Random};
pub(in crate::wasm::bytecode) const OWNER: Builtin = Builtin::Collections(Random);
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] =
    &[ValType::I64, ValType::F64, ValType::I32];
pub(in crate::wasm::bytecode) const SEED: u32 = 0;
pub(in crate::wasm::bytecode) const GAUSSIAN: u32 = 1;
pub(in crate::wasm::bytecode) const HAS_GAUSSIAN: u32 = 2;
const MULTIPLIER: i64 = 0x5deece66d;
const MASK: i64 = (1 << 48) - 1;
const ADDEND: i64 = 11;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    From,
    Delegate(&'static str, &'static str),
    IsDeprecated,
    UnsupportedSeed,
    UnsupportedNext,
    WrapperString,
    Stream(stream::Source),
    Supply(bool),
    Split(split::Operation),
    GeneratorInt,
    Integer(range::Integer, bool),
    Floating { wide: bool, ranged: bool },
    GeneratorBytes,
    SplitBytes,
    Modern(Modern),
    Factory(Factory),
    Lxm(Lxm),
    Jump(Jump),
    Xor(Xor),
    XorBridge,
    GeneratorBoolean,
    GeneratorDouble,
    GeneratorFloat,
    Init(bool),
    Seed,
    Next,
    Int(bool),
    Long,
    Float,
    Double,
    Boolean,
    Bytes,
    Distribution { normal: bool, scaled: bool },
    EquiDoubles,
    Gaussian,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Random, "from", "(Ljava/util/random/RandomGenerator;)Ljava/util/Random;") => Self::From,
        (Class::JumpableGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::LeapableGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator$LeapableGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::ArbitrarilyJumpableGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator$ArbitrarilyJumpableGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::Xoroshiro128, "copy", "()Ljdk/random/Xoroshiro128PlusPlus;") => Self::Xor(Xor::Copy),
        (Class::InternalXoroshiro128, "copy", "()Ljdk/internal/random/Xoroshiro128PlusPlus;") => Self::Xor(Xor::Copy),
        (Class::Xoshiro256, "copy", "()Ljdk/random/Xoshiro256PlusPlus;") => Self::Xor(Xor::Copy),
        (Class::InternalXoshiro256, "copy", "()Ljdk/internal/random/Xoshiro256PlusPlus;") => Self::Xor(Xor::Copy),
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "copy", "()Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::XorBridge,
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "copy", "()Ljava/util/random/RandomGenerator$LeapableGenerator;") => Self::XorBridge,
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "<init>", "()V" | "(J)V" | "([B)V") => Self::Xor(Xor::Init(factory::Seed::from_descriptor(descriptor))),
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "nextLong", "()J") => Self::Xor(Xor::Long),
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "jump" | "leap", "()V") => Self::Xor(Xor::Jump(name == "leap")),
        (Class::Xoroshiro128 | Class::InternalXoroshiro128 | Class::Xoshiro256 | Class::InternalXoshiro256, "jumpDistance" | "leapDistance", "()D") => Self::Xor(Xor::Distance(name == "leapDistance")),
        (Class::JumpableGenerator, "copyAndJump", "()Ljava/util/random/RandomGenerator;") => Self::Jump(Jump::Copy(class)),
        (Class::JumpableGenerator, "jumps", "()Ljava/util/stream/Stream;" | "(J)Ljava/util/stream/Stream;") => Self::Jump(Jump::Stream(class, descriptor.starts_with("(J"))),
        (Class::LeapableGenerator, "copy", "()Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::Jump(Jump::Bridge(class)),
        (Class::LeapableGenerator, "copyAndLeap", "()Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::Jump(Jump::Copy(class)),
        (Class::LeapableGenerator, "leaps", "()Ljava/util/stream/Stream;" | "(J)Ljava/util/stream/Stream;") => Self::Jump(Jump::Stream(class, descriptor.starts_with("(J"))),
        (Class::ArbitrarilyJumpableGenerator, "copy", "()Ljava/util/random/RandomGenerator$JumpableGenerator;") => Self::Jump(Jump::Bridge(class)),
        (Class::ArbitrarilyJumpableGenerator, "copy", "()Ljava/util/random/RandomGenerator$LeapableGenerator;") => Self::Jump(Jump::Bridge(class)),
        (Class::ArbitrarilyJumpableGenerator, "copyAndJump", "(D)Ljava/util/random/RandomGenerator$ArbitrarilyJumpableGenerator;") => Self::Jump(Jump::Copy(class)),
        (Class::ArbitrarilyJumpableGenerator, "jumps", "(D)Ljava/util/stream/Stream;" | "(JD)Ljava/util/stream/Stream;") => Self::Jump(Jump::Stream(class, descriptor.starts_with("(J"))),
        (Class::JumpableGenerator, "rngs", "()Ljava/util/stream/Stream;" | "(J)Ljava/util/stream/Stream;") => Self::Jump(Jump::Rngs(descriptor.starts_with("(J"))),
        (Class::ArbitrarilyJumpableGenerator, "jump" | "leap", "()V") => Self::Jump(Jump::Advance(name == "leap")),
        (Class::JumpSupplier, "get", "()Ljava/lang/Object;") => Self::Jump(Jump::Get),
        (Class::RandomGeneratorFactory, "all", "()Ljava/util/stream/Stream;") => Self::Factory(Factory::All),
        (Class::RandomGeneratorFactory, "getDefault", "()Ljava/util/random/RandomGeneratorFactory;") => Self::Factory(Factory::Default(true)),
        (Class::RandomGenerator, "getDefault", "()Ljava/util/random/RandomGenerator;") => Self::Factory(Factory::Default(false)),
        (Class::L32X64 | Class::InternalL32X64 | Class::L64X128 | Class::InternalL64X128 | Class::L64X128StarStar | Class::InternalL64X128StarStar | Class::L64X256 | Class::InternalL64X256 | Class::L64X1024 | Class::InternalL64X1024 | Class::L128X128 | Class::InternalL128X128 | Class::L128X256 | Class::InternalL128X256 | Class::L128X1024 | Class::InternalL128X1024, "<init>", "()V" | "(J)V" | "([B)V") => Self::Lxm(Lxm::Init(factory::Seed::from_descriptor(descriptor))),
        (Class::L32X64 | Class::InternalL32X64, "nextInt", "()I") => Self::Lxm(Lxm::Int),
        (Class::L32X64 | Class::InternalL32X64 | Class::L64X128 | Class::InternalL64X128 | Class::L64X128StarStar | Class::InternalL64X128StarStar | Class::L64X256 | Class::InternalL64X256 | Class::L64X1024 | Class::InternalL64X1024 | Class::L128X128 | Class::InternalL128X128 | Class::L128X256 | Class::InternalL128X256 | Class::L128X1024 | Class::InternalL128X1024, "nextLong", "()J") => Self::Lxm(Lxm::Long),
        (Class::L32X64 | Class::InternalL32X64 | Class::L64X128 | Class::InternalL64X128 | Class::L64X128StarStar | Class::InternalL64X128StarStar | Class::L64X256 | Class::InternalL64X256 | Class::L64X1024 | Class::InternalL64X1024 | Class::L128X128 | Class::InternalL128X128 | Class::L128X256 | Class::InternalL128X256 | Class::L128X1024 | Class::InternalL128X1024, "split", "()Ljava/util/random/RandomGenerator$SplittableGenerator;" | "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/random/RandomGenerator$SplittableGenerator;") => Self::Lxm(Lxm::Split(!descriptor.starts_with("()"))),
        (Class::RandomGeneratorFactory, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGeneratorFactory;") => Self::Factory(Factory::Of(class)),
        (Class::RandomGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::StreamableGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator$StreamableGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::SplittableGenerator, "of", "(Ljava/lang/String;)Ljava/util/random/RandomGenerator$SplittableGenerator;") => Self::Factory(Factory::Of(class)),
        (Class::RandomGeneratorFactory, "create", "()Ljava/util/random/RandomGenerator;" | "(J)Ljava/util/random/RandomGenerator;" | "([B)Ljava/util/random/RandomGenerator;") => Self::Factory(Factory::Create(factory::Seed::from_descriptor(descriptor))),
        (Class::RandomGeneratorFactory, "name", "()Ljava/lang/String;") => Self::Factory(Factory::Name),
        (Class::RandomGeneratorFactory, "group", "()Ljava/lang/String;") => Self::Factory(Factory::Group),
        (Class::RandomGeneratorFactory, "period", "()Ljava/math/BigInteger;") => Self::Factory(Factory::Period),
        (Class::RandomGeneratorFactory, "stateBits", "()I") => Self::Factory(Factory::Property(factory::Property::StateBits)),
        (Class::RandomGeneratorFactory, "equidistribution", "()I") => Self::Factory(Factory::Property(factory::Property::Equidistribution)),
        (Class::RandomGeneratorFactory, "isStatistical", "()Z") => Self::Factory(Factory::Property(factory::Property::Statistical)),
        (Class::RandomGeneratorFactory, "isStochastic", "()Z") => Self::Factory(Factory::Property(factory::Property::Stochastic)),
        (Class::RandomGeneratorFactory, "isSplittable", "()Z") => Self::Factory(Factory::Property(factory::Property::Splittable)),
        (Class::RandomGeneratorFactory, "isStreamable", "()Z") => Self::Factory(Factory::Property(factory::Property::Streamable)),
        (Class::RandomGeneratorFactory, "isJumpable" | "isLeapable", "()Z") => Self::Factory(Factory::Property(factory::Property::Jumpable)),
        (Class::RandomGeneratorFactory, "isHardware" | "isDeprecated" | "isArbitrarilyJumpable", "()Z") => Self::Factory(Factory::Property(factory::Property::False)),
        (Class::RandomGenerator, "isDeprecated", "()Z") => Self::IsDeprecated,
        (Class::RandomWrapper, "setSeed", "(J)V") => Self::UnsupportedSeed,
        (Class::RandomWrapper, "next", "(I)I") => Self::UnsupportedNext,
        (Class::RandomWrapper, "toString", "()Ljava/lang/String;") => Self::WrapperString,
        (Class::RandomSupplier | Class::SplitRandomSupplier, "getAsLong", "()J") => Self::Supply(class==Class::SplitRandomSupplier),
        (Class::SplittableRandom, "<init>", "()V")=>Self::Split(split::Operation::Default),
        (Class::SplittableRandom, "<init>", "(J)V")=>Self::Split(split::Operation::Seeded),
        (Class::SplittableRandom, "split", "()Ljava/util/SplittableRandom;")=>Self::Split(split::Operation::Split),
        (Class::SplittableRandom, "nextBytes", "([B)V") => Self::SplitBytes,
        (Class::SplittableRandom, "split", "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/SplittableRandom;") => Self::Modern(Modern::FromSource),
        (Class::SplittableRandom, "split", "()Ljava/util/random/RandomGenerator$SplittableGenerator;" | "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/random/RandomGenerator$SplittableGenerator;") => Self::Modern(Modern::Bridge(!descriptor.starts_with("()"))),
        (Class::SplittableRandom | Class::L32X64 | Class::InternalL32X64 | Class::L64X128 | Class::InternalL64X128 | Class::L64X128StarStar | Class::InternalL64X128StarStar | Class::L64X256 | Class::InternalL64X256 | Class::L64X1024 | Class::InternalL64X1024 | Class::L128X128 | Class::InternalL128X128 | Class::L128X256 | Class::InternalL128X256 | Class::L128X1024 | Class::InternalL128X1024, "splits", "()Ljava/util/stream/Stream;" | "(J)Ljava/util/stream/Stream;" | "(Ljava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/stream/Stream;" | "(JLjava/util/random/RandomGenerator$SplittableGenerator;)Ljava/util/stream/Stream;") => Self::Modern(Modern::Stream{ salted:class!=Class::SplittableRandom, sized:descriptor.starts_with("(J"), explicit:descriptor.contains("$SplittableGenerator") }),
        (Class::SplittableGenerator, "splits", "()Ljava/util/stream/Stream;") => Self::Modern(Modern::DefaultSplits),
        (Class::SplittableGenerator, "rngs", "()Ljava/util/stream/Stream;" | "(J)Ljava/util/stream/Stream;") => Self::Modern(Modern::Rngs(descriptor.starts_with("(J"))),
        (Class::StreamableGenerator, "rngs", "(J)Ljava/util/stream/Stream;") => Self::Modern(Modern::Limited),
        (Class::GeneratorSpliterator, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Modern(Modern::Advance(false)),
        (Class::GeneratorSpliterator, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Modern(Modern::Advance(true)),
        (Class::GeneratorSpliterator, "trySplit", "()Ljava/util/Spliterator;") => Self::Modern(Modern::Bisect),
        (Class::GeneratorSpliterator, "estimateSize", "()J") => Self::Modern(Modern::Estimate),
        (Class::GeneratorSpliterator, "characteristics", "()I") => Self::Modern(Modern::Flags),
        (Class::SplittableRandom, "nextInt", "()I")=>Self::Split(split::Operation::Int),
        (Class::SplittableRandom, "nextLong", "()J")=>Self::Split(split::Operation::Long),
        (Class::SplittableRandom, "nextBoolean", "()Z")=>Self::Split(split::Operation::Boolean),
        (Class::SplittableRandom, "nextDouble", "()D")=>Self::Split(split::Operation::Double),
        (Random | Class::SplittableRandom | Class::RandomGenerator, "ints", "()Ljava/util/stream/IntStream;" | "(J)Ljava/util/stream/IntStream;" | "(II)Ljava/util/stream/IntStream;" | "(JII)Ljava/util/stream/IntStream;") => Self::Stream(stream::Source::new(stream::Kind::Int, class, descriptor)),
        (Random | Class::SplittableRandom | Class::RandomGenerator, "longs", "()Ljava/util/stream/LongStream;" | "(J)Ljava/util/stream/LongStream;" | "(JJ)Ljava/util/stream/LongStream;" | "(JJJ)Ljava/util/stream/LongStream;") => Self::Stream(stream::Source::new(stream::Kind::Long, class, descriptor)),
        (Random | Class::SplittableRandom | Class::RandomGenerator, "doubles", "()Ljava/util/stream/DoubleStream;" | "(J)Ljava/util/stream/DoubleStream;" | "(DD)Ljava/util/stream/DoubleStream;" | "(JDD)Ljava/util/stream/DoubleStream;") => Self::Stream(stream::Source::new(stream::Kind::Double, class, descriptor)),
        (Class::RandomGenerator, "nextInt", "()I") => Self::GeneratorInt,
        (Class::SplittableRandom | Class::RandomGenerator, "nextInt", "(I)I" | "(II)I") =>
            Self::Integer(range::Integer::Int, descriptor == "(II)I"),
        (Class::SplittableRandom | Class::RandomGenerator, "nextLong", "(J)J" | "(JJ)J") =>
            Self::Integer(range::Integer::Long, descriptor == "(JJ)J"),
        (Class::RandomGenerator, "nextFloat", "(F)F" | "(FF)F") =>
            Self::Floating { wide: false, ranged: descriptor == "(FF)F" },
        (Class::SplittableRandom | Class::RandomGenerator, "nextDouble", "(D)D" | "(DD)D") =>
            Self::Floating { wide: true, ranged: descriptor == "(DD)D" },
        (Class::RandomGenerator, "nextBytes", "([B)V") => Self::GeneratorBytes,
        (Class::RandomGenerator, "nextBoolean", "()Z") => Self::GeneratorBoolean,
        (Class::RandomGenerator, "nextDouble", "()D") => Self::GeneratorDouble,
        (Class::RandomGenerator, "nextFloat", "()F") => Self::GeneratorFloat,
        (Random, "<init>", "()V") => Self::Init(false),
        (Random, "<init>", "(J)V") => Self::Init(true),
        (Random, "setSeed", "(J)V") => Self::Seed,
        (Random, "next", "(I)I") => Self::Next,
        (Random, "nextInt", "()I") => Self::Int(false),
        (Random, "nextInt", "(I)I") => Self::Int(true),
        (Random, "nextLong", "()J") => Self::Long,
        (Random, "nextFloat", "()F") => Self::Float,
        (Random, "nextDouble", "()D") => Self::Double,
        (Random, "nextBoolean", "()Z") => Self::Boolean,
        (Random, "nextBytes", "([B)V") => Self::Bytes,
        (Class::RandomGenerator, "equiDoubles", "(DDZZ)Ljava/util/stream/DoubleStream;") => Self::EquiDoubles,
        (Class::RandomGenerator, "nextGaussian", "()D" | "(DD)D") =>
            Self::Distribution { normal: true, scaled: descriptor == "(DD)D" },
        (Class::RandomGenerator, "nextExponential", "()D") =>
            Self::Distribution { normal: false, scaled: false },
        (Random, "nextGaussian", "()D") => Self::Gaussian,
    }

    fn delegates() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(Class::RandomGenerator)
            .filter(|&(name, _)| !matches!(name, "of" | "getDefault" | "equiDoubles"))
            .chain([("nextLong", "()J")])
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(
            (class == Class::RandomWrapper)
                .then(Self::delegates)
                .into_iter()
                .flatten(),
        )
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if class == Class::RandomWrapper
            && let Some((n, d)) = Self::delegates().find(|&(n, d)| n == name && d == descriptor)
        {
            return Some(Self::Delegate(n, d));
        }
        Self::operation(class, name, descriptor)
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::XorBridge | Self::Jump(Jump::Bridge(_)) | Self::Modern(Modern::Bridge(_)) => {
                PUBLIC | 0x0040 | 0x1000
            }
            Self::Factory(Factory::All | Factory::Of(_) | Factory::Default(_)) | Self::From => {
                PUBLIC | crate::java::classfile::STATIC
            }
            Self::Next | Self::UnsupportedNext => PROTECTED,
            Self::Seed | Self::Gaussian => PUBLIC | SYNCHRONIZED,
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
            Self::From => {
                nonnull(0, linker, &mut code);
                let random = linker.classes.load_builtin(OWNER);
                let wrapper = linker.builtin_instance(Builtin::Collections(Class::RandomWrapper));
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(random)),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                    W::I64Const(0),
                    W::F64Const(0.0.into()),
                    W::I32Const(0),
                    W::LocalGet(0),
                    W::StructNew(wrapper),
                ]);
                vec![]
            }
            Self::Delegate(name, descriptor) => {
                field(class, FIELDS.len() as u32, 0, &mut code);
                let count = linker.signature(descriptor)?.params.len() as u32;
                code.extend((1..=count).map(W::LocalGet));
                code.push(W::Call(virtual_call(
                    Builtin::Collections(Class::RandomGenerator),
                    name,
                    descriptor,
                    linker,
                )?));
                vec![]
            }
            Self::WrapperString => {
                code.push(W::Call(word("RandomWrapper[", linker)));
                field(class, FIELDS.len() as u32, 0, &mut code);
                code.extend([
                    W::Call(virtual_call(
                        Builtin::Object,
                        "toString",
                        "()Ljava/lang/String;",
                        linker,
                    )?),
                    W::Call(word("]", linker)),
                    W::Call(linker.concatenate_strings(3)),
                ]);
                vec![]
            }
            Self::UnsupportedSeed | Self::UnsupportedNext => {
                code.extend(crate::wasm::bytecode::exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                vec![]
            }
            Self::IsDeprecated => {
                let deprecated = linker.classes.load("java/lang/Deprecated")?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        linker,
                    )?),
                    W::Call(linker.class_mirror(deprecated).1),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "isAnnotationPresent",
                        "(Ljava/lang/Class;)Z",
                        linker,
                    )?),
                ]);
                vec![]
            }
            Self::Stream(source) => source.emit(linker, &mut code)?,
            Self::EquiDoubles => stream::equidistant(linker, &mut code)?,
            Self::Supply(split) => stream::supply(class, split, linker, &mut code)?,
            Self::Split(op) => op.emit(class, linker, &mut code)?,
            Self::Integer(kind, ranged) => range::integer(kind, ranged, class, linker, &mut code)?,
            Self::Floating { wide, ranged } => {
                range::floating(wide, ranged, class, linker, &mut code)?
            }
            Self::GeneratorInt | Self::GeneratorDouble => {
                let next = virtual_call(
                    Builtin::Collections(Class::RandomGenerator),
                    "nextLong",
                    "()J",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(next)]);
                if matches!(self, Self::GeneratorDouble) {
                    code.extend([
                        W::I64Const(11),
                        W::I64ShrU,
                        W::F64ConvertI64U,
                        W::F64Const((1.0 / 9_007_199_254_740_992.0_f64).into()),
                        W::F64Mul,
                    ]);
                } else {
                    code.extend([W::I64Const(32), W::I64ShrU, W::I32WrapI64]);
                }
                vec![]
            }
            Self::GeneratorFloat | Self::GeneratorBoolean => {
                let next = virtual_call(
                    Builtin::Collections(Class::RandomGenerator),
                    "nextInt",
                    "()I",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(next)]);
                if matches!(self, Self::GeneratorFloat) {
                    code.extend([
                        W::I32Const(8),
                        W::I32ShrU,
                        W::F32ConvertI32U,
                        W::F32Const((1.0 / 16_777_216.0_f32).into()),
                        W::F32Mul,
                    ]);
                } else {
                    code.extend([W::I32Const(0), W::I32LtS]);
                }
                vec![]
            }
            Self::Init(explicit) => {
                let set_seed = virtual_call(OWNER, "setSeed", "(J)V", linker)?;
                code.push(W::LocalGet(0));
                if explicit {
                    code.push(W::LocalGet(1));
                    code.push(W::Call(set_seed));
                    vec![]
                } else {
                    let seed_counter =
                        linker.builtin_global("java/util/Random/seedUniquifier", Value::Long);
                    let clock = static_call(class, Builtin::System, "nanoTime", "()J", linker)?;
                    code.extend([
                        W::GlobalGet(seed_counter),
                        W::LocalTee(1),
                        W::I64Eqz,
                        W::If(BlockType::Result(ValType::I64)),
                        W::I64Const(8_682_522_807_148_012),
                        W::Else,
                        W::LocalGet(1),
                        W::End,
                        W::I64Const(if linker.classes.target_release() == 8 {
                            181_783_497_276_652_981
                        } else {
                            1_181_783_497_276_652_981
                        }),
                        W::I64Mul,
                        W::LocalTee(1),
                        W::GlobalSet(seed_counter),
                        W::LocalGet(1),
                        W::Call(clock),
                        W::I64Xor,
                        W::Call(set_seed),
                    ]);
                    vec![ValType::I64]
                }
            }
            Self::Seed => {
                store(
                    class,
                    SEED,
                    [
                        W::LocalGet(1),
                        W::I64Const(MULTIPLIER),
                        W::I64Xor,
                        W::I64Const(MASK),
                        W::I64And,
                    ],
                    &mut code,
                );
                store(class, HAS_GAUSSIAN, [W::I32Const(0)], &mut code);
                vec![]
            }
            Self::Next => {
                code.extend([W::LocalGet(0), cast(class)]);
                field(class, SEED, 0, &mut code);
                code.extend([
                    W::I64Const(MULTIPLIER),
                    W::I64Mul,
                    W::I64Const(ADDEND),
                    W::I64Add,
                    W::I64Const(MASK),
                    W::I64And,
                    W::LocalTee(2),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: SEED,
                    },
                    W::LocalGet(2),
                    W::I32Const(48),
                    W::LocalGet(1),
                    W::I32Sub,
                    W::I32Const(63),
                    W::I32And,
                    W::I64ExtendI32U,
                    W::I64ShrU,
                    W::I32WrapI64,
                ]);
                vec![ValType::I64]
            }
            Self::Int(false) | Self::Boolean => {
                let next = next_call(class, linker)?;
                draw(
                    if matches!(self, Self::Boolean) { 1 } else { 32 },
                    next,
                    &mut code,
                );
                vec![]
            }
            Self::Int(true) => {
                range::integer(range::Integer::RandomInt, false, class, linker, &mut code)?
            }
            Self::Long => {
                let next = next_call(class, linker)?;
                draw(32, next, &mut code);
                code.extend([W::I64ExtendI32S, W::I64Const(32), W::I64Shl]);
                draw(32, next, &mut code);
                code.extend([W::I64ExtendI32S, W::I64Add]);
                vec![]
            }
            Self::Float => {
                let next = next_call(class, linker)?;
                draw(24, next, &mut code);
                code.extend([
                    W::F32ConvertI32S,
                    W::F32Const((1.0 / 16_777_216.0_f32).into()),
                    W::F32Mul,
                ]);
                vec![]
            }
            Self::Double => {
                let next = next_call(class, linker)?;
                draw(26, next, &mut code);
                code.extend([W::I64ExtendI32S, W::I64Const(27), W::I64Shl]);
                draw(27, next, &mut code);
                code.extend([
                    W::I64ExtendI32S,
                    W::I64Add,
                    W::F64ConvertI64S,
                    W::F64Const((1.0 / 9_007_199_254_740_992.0_f64).into()),
                    W::F64Mul,
                ]);
                vec![]
            }
            Self::Jump(op) => op.emit(class, linker, &mut code)?,
            Self::Xor(op) => op.emit(class, linker, &mut code)?,
            Self::XorBridge => Xor::Copy.emit(class, linker, &mut code)?,
            Self::Lxm(op) => op.emit(class, linker, &mut code)?,
            Self::Factory(op) => op.emit(class, linker, &mut code)?,
            Self::Modern(op) => op.emit(class, linker, &mut code)?,
            Self::Bytes | Self::GeneratorBytes | Self::SplitBytes => {
                let wide = !matches!(self, Self::Bytes);
                fill(wide, matches!(self, Self::SplitBytes), linker, &mut code)?;
                vec![
                    ValType::I32,
                    ValType::I32,
                    if wide { ValType::I64 } else { ValType::I32 },
                    ValType::I32,
                ]
            }
            Self::Distribution { normal, scaled } => {
                distribution::sample(normal, scaled, linker, &mut code)?
            }
            Self::Gaussian => {
                gaussian(class, linker, &mut code)?;
                vec![ValType::F64; 3]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn next_call<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    let target = MethodRef {
        class: OWNER.name().into(),
        name: "next".into(),
        descriptor: "(I)I".into(),
    };
    Ok(linker.virtual_call(class, &target, false)?.0)
}

fn draw(bits: i32, next: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(0), W::I32Const(bits), W::Call(next)]);
}

fn fill<R: Read + Seek>(
    wide: bool,
    split: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[B")?;
    let next = if split {
        virtual_call(split::OWNER_SPLIT, "nextLong", "()J", linker)?
    } else if wide {
        virtual_call(
            Builtin::Collections(Class::RandomGenerator),
            "nextLong",
            "()J",
            linker,
        )?
    } else {
        virtual_call(OWNER, "nextInt", "()I", linker)?
    };
    let chunk = if wide { 8 } else { 4 };
    let [length, offset, word, limit] = [2, 3, 4, 5];
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        cast(array),
        W::ArrayLen,
        W::LocalSet(length),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(offset),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(0),
        W::Call(next),
        W::LocalSet(word),
        W::LocalGet(length),
        W::LocalGet(offset),
        W::I32Sub,
        W::LocalTee(limit),
        W::I32Const(chunk),
        W::LocalGet(limit),
        W::I32Const(chunk),
        W::I32LtU,
        W::Select,
        W::LocalGet(offset),
        W::I32Add,
        W::LocalSet(limit),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(offset),
        W::LocalGet(limit),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        cast(array),
        W::LocalGet(offset),
        W::LocalGet(word),
    ]);
    if wide {
        code.push(W::I32WrapI64);
    }
    code.extend([
        W::ArraySet(array),
        W::LocalGet(word),
        if wide { W::I64Const(8) } else { W::I32Const(8) },
        if wide { W::I64ShrU } else { W::I32ShrU },
        W::LocalSet(word),
        W::LocalGet(offset),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(offset),
        W::Br(0),
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn gaussian<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let next = virtual_call(OWNER, "nextDouble", "()D", linker)?;
    field(class, HAS_GAUSSIAN, 0, code);
    code.push(W::If(BlockType::Empty));
    store(class, HAS_GAUSSIAN, [W::I32Const(0)], code);
    field(class, GAUSSIAN, 0, code);
    code.extend([W::Return, W::End, W::Loop(BlockType::Empty)]);
    for coordinate in [1, 2] {
        code.extend([
            W::F64Const(2.0.into()),
            W::LocalGet(0),
            W::Call(next),
            W::F64Mul,
            W::F64Const(1.0.into()),
            W::F64Sub,
            W::LocalSet(coordinate),
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::LocalGet(1),
        W::F64Mul,
        W::LocalGet(2),
        W::LocalGet(2),
        W::F64Mul,
        W::F64Add,
        W::LocalTee(3),
        W::F64Const(1.0.into()),
        W::F64Ge,
        W::LocalGet(3),
        W::F64Const(0.0.into()),
        W::F64Eq,
        W::I32Or,
        W::BrIf(0),
        W::End,
        W::LocalGet(3),
        W::Call(linker.import(Import::RandomGaussianScale)),
        W::LocalSet(3),
    ]);
    store(
        class,
        GAUSSIAN,
        [W::LocalGet(2), W::LocalGet(3), W::F64Mul],
        code,
    );
    store(class, HAS_GAUSSIAN, [W::I32Const(1)], code);
    code.extend([W::LocalGet(1), W::LocalGet(3), W::F64Mul]);
    Ok(())
}

fn store(
    class: u32,
    slot: u32,
    value: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(0), cast(class)]);
    code.extend(value);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: slot,
    });
}
