//! Secure randomness and the Java seeded SHA1PRNG algorithm.

mod provider;
mod spi;

use crate::java::classfile::{MethodRef, PROTECTED};
use crate::wasm::bytecode::{arrays, concat, exceptions, link::NULL_REF};

use super::*;

const SECURE: Builtin = Builtin::Crypto(SecureRandom);
const SPI_CLASS: Builtin = Builtin::Crypto(SecureRandomSpi);
const ALGORITHM: u32 = super::super::collections::random::FIELDS.len() as u32;
const HANDLE: u32 = ALGORITHM + 1;
const PROVIDER: u32 = HANDLE + 1;
const SPI: u32 = PROVIDER + 1;
const THREAD_SAFE: u32 = SPI + 1;
const BYTES: &str = "([B)V";
const INT: &str = "(I)I";
const PARAMS: &str = "(Ljava/security/SecureRandomParameters;)V";
const GET_PARAMS: &str = "()Ljava/security/SecureRandomParameters;";
const NEXT_PARAMS: &str = "([BLjava/security/SecureRandomParameters;)V";
const SEED: &str = "(I)[B";
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, EXTERN, PAYLOAD, PAYLOAD, ValType::I32];

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init(bool),
    Instance(provider::Selection),
    Parameterized(provider::Selection),
    Strong,
    SpiParamsInit,
    SpiUnsupported,
    Parameters(bool),
    Reseed(bool),
    NextParams,
    Text(bool),
    SpiInit,
    SpiAbstract,
    ProtectedInit,
    Provider,
    Algorithm,
    SeedBytes,
    SeedLong,
    GetSeed,
    GenerateSeed,
    NextBytes,
    NextBits,
    NextInt(bool),
    NextLong,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, _name, _descriptor => Self;
        (SecureRandom, "<init>", "()V") => Self::Init(false),
        (SecureRandom, "<init>", BYTES) => Self::Init(true),
        (SecureRandom, "<init>", "(Ljava/security/SecureRandomSpi;Ljava/security/Provider;)V") => Self::ProtectedInit,
        (SecureRandom, "getInstance", "(Ljava/lang/String;)Ljava/security/SecureRandom;") => Self::Instance(provider::Selection::Preferred),
        (SecureRandom, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/SecureRandom;") => Self::Instance(provider::Selection::Named),
        (SecureRandom, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/SecureRandom;") => Self::Instance(provider::Selection::Object),
        (SecureRandom, "getInstanceStrong", "()Ljava/security/SecureRandom;") => Self::Strong,
        (SecureRandom, "getInstance", "(Ljava/lang/String;Ljava/security/SecureRandomParameters;)Ljava/security/SecureRandom;") => Self::Parameterized(provider::Selection::Preferred),
        (SecureRandom, "getInstance", "(Ljava/lang/String;Ljava/security/SecureRandomParameters;Ljava/lang/String;)Ljava/security/SecureRandom;") => Self::Parameterized(provider::Selection::Named),
        (SecureRandom, "getInstance", "(Ljava/lang/String;Ljava/security/SecureRandomParameters;Ljava/security/Provider;)Ljava/security/SecureRandom;") => Self::Parameterized(provider::Selection::Object),
        (SecureRandom, "getParameters", GET_PARAMS) => Self::Parameters(false),
        (SecureRandom, "reseed", "()V") => Self::Reseed(false),
        (SecureRandom, "reseed", PARAMS) => Self::Reseed(true),
        (SecureRandom, "nextBytes", NEXT_PARAMS) => Self::NextParams,
        (SecureRandom, "toString", STRING) => Self::Text(false),
        (SecureRandomSpi, "toString", STRING) => Self::Text(true),
        (SecureRandomSpi, "<init>", PARAMS) => Self::SpiParamsInit,
        (SecureRandomSpi, "engineGetParameters", GET_PARAMS) => Self::Parameters(true),
        (SecureRandomSpi, "engineReseed", PARAMS) => Self::SpiUnsupported,
        (SecureRandomSpi, "engineNextBytes", NEXT_PARAMS) => Self::SpiUnsupported,
        (SecureRandom, "getProvider", "()Ljava/security/Provider;") => Self::Provider,
        (SecureRandomSpi, "<init>", "()V") => Self::SpiInit,
        (SecureRandomSpi, "engineSetSeed", BYTES) => Self::SpiAbstract,
        (SecureRandomSpi, "engineNextBytes", BYTES) => Self::SpiAbstract,
        (SecureRandomSpi, "engineGenerateSeed", SEED) => Self::SpiAbstract,
        (SecureRandom, "getAlgorithm", "()Ljava/lang/String;") => Self::Algorithm,
        (SecureRandom, "setSeed", BYTES) => Self::SeedBytes,
        (SecureRandom, "setSeed", "(J)V") => Self::SeedLong,
        (SecureRandom, "getSeed", SEED) => Self::GetSeed,
        (SecureRandom, "generateSeed", SEED) => Self::GenerateSeed,
        (SecureRandom, "nextBytes", BYTES) => Self::NextBytes,
        (SecureRandom, "next", INT) => Self::NextBits,
        (SecureRandom, "nextInt", "()I") => Self::NextInt(false),
        (SecureRandom, "nextInt", INT) => Self::NextInt(true),
        (SecureRandom, "nextLong", "()J") => Self::NextLong,
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Parameterized(_)
            | Self::SpiParamsInit
            | Self::SpiUnsupported
            | Self::Parameters(_)
            | Self::Reseed(_)
            | Self::NextParams
            | Self::Text(_) => 9,
            _ => 8,
        }
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Instance(_) | Self::GetSeed | Self::Strong | Self::Parameterized(_) => {
                PUBLIC | STATIC
            }
            Self::Provider => PUBLIC | FINAL,
            Self::ProtectedInit
            | Self::SpiParamsInit
            | Self::SpiUnsupported
            | Self::Parameters(true) => PROTECTED,
            Self::SpiAbstract => PROTECTED | ABSTRACT,
            Self::NextBits => PROTECTED | FINAL,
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
            Self::Init(seeded) => {
                set_field(
                    class,
                    ALGORITHM,
                    [W::Call(concat::word("NativePRNG", linker))],
                    code,
                );
                if seeded {
                    native_seed(class, linker, code)?;
                }
            }
            Self::Instance(selection) => return provider::factory(selection, linker, code),
            Self::Parameterized(selection) => {
                return provider::parameterized(selection, linker, code);
            }
            Self::Strong => {
                // NativePRNG uses the host OpenSSL RAND_bytes service.
                code.extend([
                    W::Call(concat::word("NativePRNG", linker)),
                    W::Call(linker.call(
                        class,
                        &provider::reference(
                            SECURE,
                            "getInstance",
                            "(Ljava/lang/String;)Ljava/security/SecureRandom;",
                        ),
                        false,
                    )?),
                ]);
            }
            Self::SpiParamsInit => {}
            Self::SpiUnsupported => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::Parameters(is_spi) => {
                if !is_spi {
                    spi::Operation::Params.invoke_if_present(class, linker, code)?;
                }
                code.push(W::RefNull(NULL_REF));
            }
            Self::Reseed(explicit) => {
                if explicit {
                    require_parameters(1, linker, code);
                }
                spi::Operation::Reseed(explicit).invoke_if_present(class, linker, code)?;
                throw(Builtin::UnsupportedOperationException, linker, code);
            }
            Self::NextParams => {
                require_parameters(2, linker, code);
                nonnull(1, linker, code);
                spi::Operation::NextWithParams.invoke_if_present(class, linker, code)?;
                throw(Builtin::UnsupportedOperationException, linker, code);
            }
            Self::Text(true) => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.object_class_function()),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getSimpleName",
                        STRING,
                        linker,
                    )?),
                ]);
            }
            Self::Text(false) => {
                spi::Operation::Text.invoke_if_present(class, linker, code)?;
                field(class, HANDLE, 0, code);
                code.extend([
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word("NativePRNG", linker)),
                    W::Else,
                    W::Call(concat::word("SecureRandom", linker)),
                    W::End,
                ]);
            }
            Self::Provider => provider::get(class, linker, code)?,
            Self::SpiInit => {}
            Self::SpiAbstract => code.push(W::Unreachable),
            Self::ProtectedInit => {
                set_field(class, SPI, [W::LocalGet(1)], code);
                set_field(class, PROVIDER, [W::LocalGet(2)], code);
            }
            Self::Algorithm => {
                field(class, ALGORITHM, 0, code);
                code.extend([
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word("unknown", linker)),
                    W::Else,
                ]);
                field(class, ALGORITHM, 0, code);
                code.push(W::End);
            }
            Self::SeedBytes => {
                if linker.classes.target_release() >= 21 {
                    nonnull(1, linker, code);
                }
                spi::Operation::SetSeed.invoke_if_present(class, linker, code)?;
                native_seed(class, linker, code)?;
            }
            Self::SeedLong => seed_long(class, linker, code)?,
            Self::GetSeed => {
                check_seed_count(0, linker, code);
                return native_generate_seed(0, 1, linker, code);
            }
            Self::GenerateSeed => {
                let validate_before_spi = linker.classes.target_release() >= 11;
                if validate_before_spi {
                    check_seed_count(1, linker, code);
                }
                spi::Operation::GenerateSeed.invoke_if_present(class, linker, code)?;
                if !validate_before_spi {
                    check_seed_count(1, linker, code);
                }
                return native_generate_seed(1, 2, linker, code);
            }
            Self::NextBytes => {
                if linker.classes.target_release() >= 21 {
                    nonnull(1, linker, code);
                }
                spi::Operation::NextBytes.invoke_if_present(class, linker, code)?;
                nonnull(1, linker, code);
                field(class, HANDLE, 0, code);
                code.extend([
                    W::LocalGet(1),
                    cast(linker.classes.load("[B")?),
                    W::Call(linker.import(Import::SecureRandomBytes)),
                ]);
                fail_if(Builtin::Crypto(ProviderException), linker, code);
            }
            Self::NextBits => return next_bits(linker, code),
            Self::NextInt(bounded) => return next_int(bounded, class, linker, code),
            Self::NextLong => {
                let next = next_call(class, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(32),
                    W::Call(next),
                    W::I64ExtendI32S,
                    W::I64Const(32),
                    W::I64Shl,
                    W::LocalGet(0),
                    W::I32Const(32),
                    W::Call(next),
                    W::I64ExtendI32S,
                    W::I64Add,
                ]);
            }
        }
        Ok(vec![])
    }
}

fn native_seed<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    field(class, HANDLE, 0, code);
    code.extend([
        W::LocalGet(1),
        cast(linker.classes.load("[B")?),
        W::I64Const(0),
        W::Call(linker.import(Import::SecureRandomSeed)),
    ]);
    Ok(())
}

fn seed_long<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(1),
        W::I64Eqz,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() == 8 {
        spi::Operation::SetLongSeed.invoke_if_present(class, linker, code)?;
        field(class, HANDLE, 0, code);
        code.extend([
            W::RefNull(arrays::ARRAY_HEAP),
            W::LocalGet(1),
            W::Call(linker.import(Import::SecureRandomSeed)),
        ]);
    } else {
        let seed = linker
            .virtual_call(class, &provider::reference(SECURE, "setSeed", BYTES), false)?
            .0;
        code.push(W::LocalGet(0));
        long_bytes(linker, code)?;
        code.push(W::Call(seed));
    }
    code.push(W::End);
    Ok(())
}

fn long_bytes<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let bytes = linker.classes.load("[B")?;
    for shift in (0..64).step_by(8) {
        code.extend([
            W::LocalGet(1),
            W::I64Const(shift),
            W::I64ShrU,
            W::I32WrapI64,
        ]);
    }
    code.push(W::ArrayNewFixed {
        array_type_index: bytes,
        array_size: 8,
    });
    Ok(())
}

fn check_seed_count<R: Read + Seek>(
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if linker.classes.target_release() >= 11 {
        code.extend([
            W::LocalGet(count),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        raise(
            Builtin::IllegalArgumentException,
            "numBytes cannot be negative",
            linker,
            code,
        );
        code.push(W::End);
    } else {
        let error = linker.exception(Builtin::NegativeArraySizeException);
        arrays::check_negative(count, error, code);
    }
}

fn native_generate_seed<R: Read + Seek>(
    count: u32,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(count),
        W::I32Const(i32::MAX - 1),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    raise(
        Builtin::OutOfMemoryError,
        "Requested array size exceeds VM limit",
        linker,
        code,
    );
    code.push(W::End);

    let bytes = linker.classes.load("[B")?;
    code.extend([
        W::LocalGet(count),
        W::ArrayNewDefault(bytes),
        W::LocalTee(result),
        cast(bytes),
        W::Call(linker.import(Import::CryptoRandomBytes)),
    ]);
    fail_if(Builtin::Crypto(ProviderException), linker, code);
    code.push(W::LocalGet(result));
    Ok(vec![PAYLOAD])
}

fn next_bits<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (count, payload, index, bits) = (2, 3, 4, 5);
    let bytes = linker.classes.load("[B")?;
    let fill = virtual_call(SECURE, "nextBytes", BYTES, linker)?;
    code.extend([
        W::LocalGet(1),
        W::I32Const(7),
        W::I32Add,
        W::I32Const(8),
        W::I32DivS,
        W::LocalSet(count),
    ]);
    let error = linker.exception(Builtin::NegativeArraySizeException);
    arrays::check_negative(count, error, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(count),
        W::ArrayNewDefault(bytes),
        W::LocalTee(payload),
        W::Call(fill),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(count),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(bits),
        W::I32Const(8),
        W::I32Shl,
        W::LocalGet(payload),
        cast(bytes),
        W::LocalGet(index),
        W::ArrayGetU(bytes),
        W::I32Or,
        W::LocalSet(bits),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(bits),
        W::LocalGet(count),
        W::I32Const(8),
        W::I32Mul,
        W::LocalGet(1),
        W::I32Sub,
        W::I32ShrU,
    ]);
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32, ValType::I32])
}

fn next_int<R: Read + Seek>(
    bounded: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let next = next_call(class, linker)?;
    if !bounded {
        code.extend([W::LocalGet(0), W::I32Const(32), W::Call(next)]);
        return Ok(vec![]);
    }
    let (mask, bits, remainder) = (2, 3, 4);
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
    ]);
    raise(
        Builtin::IllegalArgumentException,
        "bound must be positive",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(0),
        W::I32Const(31),
        W::Call(next),
        W::LocalSet(bits),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(mask),
        W::LocalGet(1),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I64ExtendI32U,
        W::LocalGet(bits),
        W::I64ExtendI32U,
        W::I64Mul,
        W::I64Const(31),
        W::I64ShrU,
        W::I32WrapI64,
        W::Return,
        W::End,
        W::Loop(BlockType::Empty),
        W::LocalGet(bits),
        W::LocalGet(bits),
        W::LocalGet(1),
        W::I32RemU,
        W::LocalTee(remainder),
        W::I32Sub,
        W::LocalGet(mask),
        W::I32Add,
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(remainder),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::I32Const(31),
        W::Call(next),
        W::LocalSet(bits),
        W::Br(0),
        W::End,
        W::Unreachable,
    ]);
    Ok(vec![ValType::I32, ValType::I32, ValType::I32])
}

fn next_call<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    let method = MethodRef {
        class: SECURE.name().into(),
        name: "next".into(),
        descriptor: INT.into(),
    };
    Ok(linker.virtual_call(class, &method, false)?.0)
}

fn raise<R: Read + Seek>(
    exception: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(linker.exception(exception), W::Call(message), code);
}

fn require_parameters<R: Read + Seek>(
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(index), W::RefIsNull, W::If(BlockType::Empty)]);
    raise(
        Builtin::IllegalArgumentException,
        "params cannot be null",
        linker,
        code,
    );
    code.push(W::End);
}

pub(super) fn require_native_default<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = linker.classes.load_builtin(SECURE);
    code.extend([
        W::LocalGet(local), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty),
        W::LocalGet(local), W::Call(linker.object_class_function()),
        W::Call(linker.class_mirror(ty).1), W::RefEq,
    ]);
    field(ty, SPI, local, code);
    code.extend([W::RefIsNull, W::I32And, W::Call(concat::word("NativePRNG", linker))]);
    field(ty, ALGORITHM, local, code);
    code.extend([W::Call(linker.string_equals()), W::I32And, W::I32Eqz]);
    fail_if(Builtin::Crypto(KeyManagement), linker, code);
    code.push(W::End);
    Ok(())
}
