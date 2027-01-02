//! Java 17 named generator lookup and factory metadata for Legacy, LXM and leapable generators.
use super::*;
use crate::wasm::bytecode::{crypto, exceptions::PAYLOAD, streams};

// Name, owner, LCG width (zero for non-LXM), state bits, equidistribution.
const LEGACY: [(&str, Builtin, i32, i32, i32); 3] = [
    ("Random", OWNER, 0, 48, 0),
    ("SplittableRandom", split::OWNER_SPLIT, 0, 64, 1),
    (
        "SecureRandom",
        Builtin::Crypto(crypto::Class::SecureRandom),
        0,
        i32::MAX,
        i32::MAX,
    ),
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    All,
    Of(Class),
    Default(bool),
    Create(Seed),
    Name,
    Group,
    Period,
    Property(Property),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Property {
    StateBits,
    Equidistribution,
    Statistical,
    Stochastic,
    Splittable,
    Streamable,
    Jumpable,
    False,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Seed {
    Default,
    Long,
    Bytes,
}

impl Seed {
    pub(super) fn from_descriptor(desc: &str) -> Self {
        match desc.as_bytes()[1] {
            b'J' => Self::Long,
            b'[' => Self::Bytes,
            _ => Self::Default,
        }
    }
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let lxm = lxm::owner(linker.classes.target_release());
        let release = linker.classes.target_release();
        if let Self::Default(factory) = self {
            if factory {
                code.extend([
                    W::I32Const(LEGACY.len() as i32),
                    W::StructNew(
                        linker
                            .builtin_instance(Builtin::Collections(Class::RandomGeneratorFactory)),
                    ),
                ]);
                return Ok(vec![]);
            }
            construct(class, lxm, 0, "()V", None, linker, code)?;
            return Ok(vec![PAYLOAD]);
        }
        if let Self::Of(_) = self {
            nonnull(0, linker, code);
        }
        if let Self::Create(Seed::Bytes) = self {
            code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
            reject(
                Builtin::NullPointerException,
                "seed must not be null",
                linker,
                code,
            );
            code.push(W::End);
        }
        let tmp = if matches!(self, Self::Create(Seed::Long | Seed::Bytes)) {
            2
        } else {
            1
        };
        let algorithms = LEGACY.into_iter().chain([
            ("L32X64MixRandom", lxm, 32, 96, 1),
            ("L64X128MixRandom", lxm64::owner(release), 64, 192, 2),
            (
                "L64X128StarStarRandom",
                lxm64::star_owner(release),
                64,
                192,
                2,
            ),
            ("L64X256MixRandom", lxm64::x256_owner(release), 64, 320, 4),
            (
                "L64X1024MixRandom",
                lxm64::x1024_owner(release),
                64,
                1088,
                16,
            ),
            ("L128X128MixRandom", lxm64::l128_owner(release), 128, 256, 1),
            (
                "L128X256MixRandom",
                lxm64::l128x256_owner(release),
                128,
                384,
                1,
            ),
            (
                "L128X1024MixRandom",
                lxm64::l128x1024_owner(release),
                128,
                1152,
                1,
            ),
            (
                "Xoroshiro128PlusPlus",
                Builtin::Collections(if release >= 25 {
                    Class::InternalXoroshiro128
                } else {
                    Class::Xoroshiro128
                }),
                0,
                128,
                1,
            ),
            (
                "Xoshiro256PlusPlus",
                Builtin::Collections(if release >= 25 {
                    Class::InternalXoshiro256
                } else {
                    Class::Xoshiro256
                }),
                0,
                256,
                3,
            ),
        ]);
        if let Self::All = self {
            // Use the same indices as of() and create(). Each invocation gets a fresh stream.
            let factory =
                linker.builtin_instance(Builtin::Collections(Class::RandomGeneratorFactory));
            let count = algorithms.count() as u32;
            for index in 0..count {
                code.extend([W::I32Const(index as i32), W::StructNew(factory)]);
            }
            code.push(W::ArrayNewFixed {
                array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
                array_size: count,
            });
            code.push(W::Call(static_call(
                class,
                Builtin::Streams(streams::Class::Stream),
                "of",
                "([Ljava/lang/Object;)Ljava/util/stream/Stream;",
                linker,
            )?));
            return Ok(vec![]);
        }
        for (index, (name, owner, lcg_bits, bits, equidistribution)) in algorithms.enumerate() {
            let is_lxm = lcg_bits != 0;
            let jumpable = index >= LEGACY.len() && !is_lxm;
            let secure = owner == Builtin::Crypto(crypto::Class::SecureRandom);
            let splittable = is_lxm || owner == split::OWNER_SPLIT;
            if let Self::Of(_) = self {
                code.extend([
                    W::LocalGet(0),
                    W::Call(word(name, linker)),
                    W::Call(linker.string_equals()),
                ]);
            } else {
                field(class, 0, 0, code);
                code.extend([W::I32Const(index as i32), W::I32Eq]);
            }
            code.push(W::If(BlockType::Empty));
            match self {
                Self::Of(Class::RandomGeneratorFactory) => {
                    code.extend([
                        W::I32Const(index as i32),
                        W::StructNew(
                            linker.builtin_instance(Builtin::Collections(
                                Class::RandomGeneratorFactory,
                            )),
                        ),
                    ]);
                }
                Self::Of(kind)
                    if !match kind {
                        Class::RandomGenerator => true,
                        Class::StreamableGenerator => splittable || jumpable,
                        Class::SplittableGenerator => splittable,
                        Class::JumpableGenerator | Class::LeapableGenerator => jumpable,
                        Class::ArbitrarilyJumpableGenerator => false,
                        _ => unreachable!(),
                    } =>
                {
                    let kind = kind.name().rsplit('$').next().unwrap();
                    reject(
                        Builtin::IllegalArgumentException,
                        &format!(
                            "The random number generator algorithm \"{name}\" is not implemented with the interface \"{kind}\""
                        ),
                        linker,
                        code,
                    );
                }
                Self::Of(_) => construct(class, owner, tmp, "()V", None, linker, code)?,
                Self::Create(seed) => {
                    match (seed, secure) {
                        (Seed::Long, false) => construct(
                            class,
                            owner,
                            tmp,
                            "(J)V",
                            Some(W::LocalGet(1)),
                            linker,
                            code,
                        )?,
                        // OpenJDK 17's L128X256 byte constructor reads eight words
                        // from a six-word seed. Its factory retries without a seed.
                        (Seed::Bytes, _)
                            if release == 17 && owner == lxm64::l128x256_owner(release) =>
                        {
                            construct(class, owner, tmp, "()V", None, linker, code)?
                        }
                        (Seed::Bytes, _) if secure || is_lxm || jumpable => construct(
                            class,
                            owner,
                            tmp,
                            "([B)V",
                            Some(W::LocalGet(1)),
                            linker,
                            code,
                        )?,
                        // Legacy providers without a matching seeded constructor fell
                        // back to the no-arg constructor before the Java 25 profile.
                        (Seed::Default, _) => {
                            construct(class, owner, tmp, "()V", None, linker, code)?
                        }
                        _ if linker.classes.target_release() < 25 => {
                            construct(class, owner, tmp, "()V", None, linker, code)?
                        }
                        _ => {
                            let ty = if secure { "long" } else { "byte[]" };
                            reject(
                                Builtin::UnsupportedOperationException,
                                &format!("Random algorithm {name} does not support a {ty} seed"),
                                linker,
                                code,
                            );
                        }
                    }
                }
                Self::Name => code.push(W::Call(word(name, linker))),
                Self::Period => {
                    // Compute the constant at compilation. An LXM cycle has length
                    // 2^lcg_bits * (2^xbg_bits - 1). SecureRandom has no fixed period.
                    use num_bigint::BigUint;
                    let mut period = BigUint::default();
                    if !secure {
                        period = BigUint::from(1u8) << usize::try_from(bits)?;
                        if is_lxm || jumpable {
                            period -= BigUint::from(1u8) << usize::try_from(lcg_bits)?;
                        }
                    }
                    let decimal = period.to_string();
                    let text = word(&decimal, linker);
                    construct(
                        class,
                        Builtin::Crypto(crypto::Class::BigInteger),
                        tmp,
                        "(Ljava/lang/String;)V",
                        Some(W::Call(text)),
                        linker,
                        code,
                    )?;
                }
                Self::Property(property) => code.push(W::I32Const(match property {
                    Property::StateBits => bits,
                    Property::Equidistribution => equidistribution,
                    Property::Statistical => i32::from(!secure),
                    Property::Stochastic => i32::from(secure),
                    Property::Splittable => i32::from(splittable),
                    Property::Streamable => i32::from(splittable || jumpable),
                    Property::Jumpable => i32::from(jumpable),
                    Property::False => 0,
                })),
                Self::Group => {
                    let group = match owner {
                        Builtin::Collections(Class::Xoroshiro128 | Class::InternalXoroshiro128) => {
                            "Xoroshiro"
                        }
                        Builtin::Collections(Class::Xoshiro256 | Class::InternalXoshiro256) => {
                            "Xoshiro"
                        }
                        _ if is_lxm => "LXM",
                        _ => "Legacy",
                    };
                    code.push(W::Call(word(group, linker)))
                }
                Self::All | Self::Default(_) => unreachable!(),
            }
            code.extend([W::Return, W::End]);
        }
        if let Self::Of(_) = self {
            code.extend([
                W::Call(word(
                    "No implementation of the random number generator algorithm \"",
                    linker,
                )),
                W::LocalGet(0),
                W::Call(word("\" is available", linker)),
                W::Call(linker.concatenate_strings(3)),
                W::LocalSet(tmp),
            ]);
            throw_new_with_message(
                linker.exception(Builtin::IllegalArgumentException),
                W::LocalGet(tmp),
                code,
            );
        }
        code.push(W::Unreachable);
        Ok(
            if matches!(self, Self::Property(_) | Self::Name | Self::Group) {
                vec![]
            } else {
                vec![PAYLOAD]
            },
        )
    }
}

fn reject<R: Read + Seek>(
    exception: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    throw_new_with_message(
        linker.exception(exception),
        W::Call(word(message, linker)),
        code,
    );
}

fn construct<R: Read + Seek>(
    class: u32,
    owner: Builtin,
    tmp: u32,
    descriptor: &str,
    arg: Option<W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let instance = linker.builtin_instance(owner);
    let ctor = linker
        .construct(
            class,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            instance,
            instance,
        )?
        .expect("generator factory constructor");
    code.extend([W::StructNewDefault(instance), W::LocalTee(tmp)]);
    code.extend(arg);
    code.extend([W::Call(ctor), W::LocalGet(tmp)]);
    Ok(())
}
