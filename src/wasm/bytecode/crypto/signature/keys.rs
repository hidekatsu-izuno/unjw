//! Key pair generation, encoded key specs, and OpenSSL key wrappers.

use super::*;
use crate::java::classfile::PROTECTED;
use crate::wasm::bytecode::documents::virtual_call_from;
mod provider;
const INIT_SIZE: &str = "(ILjava/security/SecureRandom;)V";
const INIT_PARAMS: &str =
    "(Ljava/security/spec/AlgorithmParameterSpec;Ljava/security/SecureRandom;)V";
const GENERATE: &str = "()Ljava/security/KeyPair;";
const PRIVATE_SPEC: &str = "(Ljava/security/spec/KeySpec;)Ljava/security/PrivateKey;";
const PUBLIC_SPEC: &str = "(Ljava/security/spec/KeySpec;)Ljava/security/PublicKey;";
const CONVERT: &str = "(Ljava/security/Key;Ljava/lang/Class;)Ljava/security/spec/KeySpec;";
const TRANSLATE: &str = "(Ljava/security/Key;)Ljava/security/Key;";
const FACTORY_PROVIDER: u32 = 2;
const GENERATOR_PROVIDER: u32 = 5;
use crate::wasm::bytecode::crypto::{clone_array, literal, set_field, throw};
use crate::wasm::bytecode::{instant::static_call, streams};

const ALGORITHM: u32 = 0;
const KIND: u32 = 1;
const CONFIGURATION: u32 = 2;
const DOMAIN_PARAMS: u32 = 3;
const DH_RANDOM: u32 = 4;
const KEY_SPEC_ERROR: Builtin = Builtin::Crypto(InvalidKeySpec);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::crypto) enum Op {
    Open { generator: bool, provider: bool },
    Provider(bool),
    OpenObject(bool),
    FactoryInit,
    GeneratorInit,
    SpiInit,
    Unsupported,
    ProtectedAbstract,
    GenKeyPair,
    Algorithm,
    InitGenerator { named: bool, random: bool },
    Generate,
    Decode(bool),
    Spec,
    Translate,
    PairInit,
    PairKey(bool),
    PublicKey(bool),
    KeyValue(bool),
    EncodedInit,
    Encoded,
    Format,
    NamedInit,
    Name,
    Abstract,
}

impl Op {
    runtime_methods! {
        class, name, descriptor => Self;
        (KeyPairGeneratorSpi | AsymmetricKeyFactorySpi, "<init>", "()V") => Self::SpiInit,
        (KeyPairGeneratorSpi, "initialize", INIT_SIZE) => Self::Abstract,
        (KeyPairGeneratorSpi, "initialize", INIT_PARAMS) => Self::Unsupported,
        (KeyPairGeneratorSpi, "generateKeyPair", GENERATE) => Self::Abstract,
        (KeyPairGenerator, "<init>", "(Ljava/lang/String;)V") => Self::GeneratorInit,
        (KeyPairGenerator, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyPairGenerator;") => Self::OpenObject(true),
        (AsymmetricKeyFactory, "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyFactory;") => Self::OpenObject(false),
        (AsymmetricKeyFactory, "<init>", "(Ljava/security/KeyFactorySpi;Ljava/security/Provider;Ljava/lang/String;)V") => Self::FactoryInit,
        (AsymmetricKeyFactory | KeyPairGenerator, "getProvider", "()Ljava/security/Provider;") => Self::Provider(class == KeyPairGenerator),
        (AsymmetricKeyFactorySpi, "engineGeneratePrivate", PRIVATE_SPEC) => Self::ProtectedAbstract,
        (AsymmetricKeyFactorySpi, "engineGeneratePublic", PUBLIC_SPEC) => Self::ProtectedAbstract,
        (AsymmetricKeyFactorySpi, "engineGetKeySpec", CONVERT) => Self::ProtectedAbstract,
        (AsymmetricKeyFactorySpi, "engineTranslateKey", TRANSLATE) => Self::ProtectedAbstract,
        (KeyPairGenerator, "getInstance", "(Ljava/lang/String;)Ljava/security/KeyPairGenerator;") => Self::Open { generator: true, provider: false },
        (KeyPairGenerator, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyPairGenerator;") => Self::Open { generator: true, provider: true },
        (KeyPairGenerator, "getAlgorithm", "()Ljava/lang/String;") => Self::Algorithm,
        (KeyPairGenerator, "initialize", "(I)V") => Self::InitGenerator { named: false, random: false },
        (KeyPairGenerator, "initialize", "(ILjava/security/SecureRandom;)V") => Self::InitGenerator { named: false, random: true },
        (KeyPairGenerator, "initialize", "(Ljava/security/spec/AlgorithmParameterSpec;)V") => Self::InitGenerator { named: true, random: false },
        (KeyPairGenerator, "initialize", "(Ljava/security/spec/AlgorithmParameterSpec;Ljava/security/SecureRandom;)V") => Self::InitGenerator { named: true, random: true },
        (KeyPairGenerator, "generateKeyPair", "()Ljava/security/KeyPair;") => Self::Generate,
        (KeyPairGenerator, "genKeyPair", GENERATE) => Self::GenKeyPair,
        (KeyPair, "<init>", "(Ljava/security/PublicKey;Ljava/security/PrivateKey;)V") => Self::PairInit,
        (KeyPair, "getPublic", "()Ljava/security/PublicKey;") => Self::PairKey(false),
        (KeyPair, "getPrivate", "()Ljava/security/PrivateKey;") => Self::PairKey(true),
        (AsymmetricKeyFactory, "getInstance", "(Ljava/lang/String;)Ljava/security/KeyFactory;") => Self::Open { generator: false, provider: false },
        (AsymmetricKeyFactory, "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyFactory;") => Self::Open { generator: false, provider: true },
        (AsymmetricKeyFactory, "getAlgorithm", "()Ljava/lang/String;") => Self::Algorithm,
        (AsymmetricKeyFactory, "generatePrivate", "(Ljava/security/spec/KeySpec;)Ljava/security/PrivateKey;") => Self::Decode(true),
        (AsymmetricKeyFactory, "generatePublic", "(Ljava/security/spec/KeySpec;)Ljava/security/PublicKey;") => Self::Decode(false),
        (AsymmetricKeyFactory, "getKeySpec", "(Ljava/security/Key;Ljava/lang/Class;)Ljava/security/spec/KeySpec;") => Self::Spec,
        (AsymmetricKeyFactory, "translateKey", "(Ljava/security/Key;)Ljava/security/Key;") => Self::Translate,
        (PublicKeyImpl, "getAlgorithm", "()Ljava/lang/String;") => Self::PublicKey(false),
        (PublicKeyImpl, "getEncoded", "()[B") => Self::PublicKey(true),
        (PublicKeyImpl, "getFormat", "()Ljava/lang/String;") => Self::Format,
        (PublicKeyImpl | PrivateKeyImpl, "equals", "(Ljava/lang/Object;)Z") => Self::KeyValue(true),
        (PublicKeyImpl | PrivateKeyImpl, "hashCode", "()I") => Self::KeyValue(false),
        (Pkcs8KeySpec | X509KeySpec, "<init>", "([B)V") => Self::EncodedInit,
        (EncodedKeySpec, "getEncoded", "()[B") => Self::Encoded,
        (EncodedKeySpec, "getFormat", "()Ljava/lang/String;") => Self::Abstract,
        (Pkcs8KeySpec | X509KeySpec, "getFormat", "()Ljava/lang/String;") => Self::Format,
        (EcGenParameterSpec | NamedParameterSpec, "<init>", "(Ljava/lang/String;)V") => Self::NamedInit,
        (EcGenParameterSpec | NamedParameterSpec, "getName", "()Ljava/lang/String;") => Self::Name,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Open { .. } | Self::OpenObject(_) => PUBLIC | STATIC,
            Self::Decode(_)
            | Self::Spec
            | Self::Translate
            | Self::Provider(_)
            | Self::GenKeyPair => PUBLIC | FINAL,
            Self::GeneratorInit | Self::FactoryInit => PROTECTED,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::ProtectedAbstract => PROTECTED | ABSTRACT,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let delegate = match self {
            Self::Decode(true) => Some(("engineGeneratePrivate", PRIVATE_SPEC, 1)),
            Self::Decode(false) => Some(("engineGeneratePublic", PUBLIC_SPEC, 1)),
            Self::Spec => Some(("engineGetKeySpec", CONVERT, 2)),
            Self::Translate => Some(("engineTranslateKey", TRANSLATE, 1)),
            _ => None,
        };
        if let Some((name, desc, count)) = delegate {
            field(class, FACTORY_PROVIDER + 1, 0, code);
            code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            field(class, FACTORY_PROVIDER + 1, 0, code);
            code.extend((1..=count).map(W::LocalGet));
            code.extend([
                W::Call(virtual_call_from(
                    class,
                    Builtin::Crypto(AsymmetricKeyFactorySpi),
                    name,
                    desc,
                    linker,
                )?),
                W::Return,
                W::End,
            ]);
        }
        match self {
            Self::Open {
                generator,
                provider,
            } => provider::open(class, generator, u8::from(provider), linker, code),
            Self::OpenObject(generator) => provider::open(class, generator, 2, linker, code),
            Self::Provider(generator) => {
                field(
                    class,
                    if generator {
                        GENERATOR_PROVIDER
                    } else {
                        FACTORY_PROVIDER
                    },
                    0,
                    code,
                );
                Ok(vec![])
            }
            Self::FactoryInit => {
                set_field(class, ALGORITHM, [W::LocalGet(3)], code);
                set_field(class, FACTORY_PROVIDER, [W::LocalGet(2)], code);
                set_field(class, FACTORY_PROVIDER + 1, [W::LocalGet(1)], code);
                Ok(vec![])
            }
            Self::GeneratorInit => {
                set_field(class, ALGORITHM, [W::LocalGet(1)], code);
                set_field(class, KIND, [W::I32Const(-1)], code);
                Ok(vec![])
            }
            Self::SpiInit => Ok(vec![]),
            Self::Unsupported => {
                throw(Builtin::UnsupportedOperationException, linker, code);
                Ok(vec![])
            }
            Self::GenKeyPair => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Crypto(KeyPairGenerator),
                        "generateKeyPair",
                        GENERATE,
                        linker,
                    )?),
                ]);
                Ok(vec![])
            }
            Self::Algorithm | Self::Name => {
                field(class, ALGORITHM, 0, code);
                Ok(vec![])
            }
            Self::NamedInit => {
                nonnull(1, linker, code);
                set_field(class, ALGORITHM, [W::LocalGet(1)], code);
                Ok(vec![])
            }
            Self::InitGenerator { named, random } => {
                if !random {
                    let (ty, init) = crate::wasm::bytecode::collections::constructor(
                        class,
                        Builtin::Crypto(SecureRandom),
                        "()V",
                        linker,
                    )?;
                    code.extend([
                        W::StructNewDefault(ty),
                        W::LocalTee(2),
                        W::Call(init),
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(virtual_call(
                            Builtin::Crypto(KeyPairGenerator),
                            "initialize",
                            if named { INIT_PARAMS } else { INIT_SIZE },
                            linker,
                        )?),
                    ]);
                    // Preserve virtual dispatch above. Only the default supplied by
                    // this overload can be replaced by the native DH provider RNG.
                    field(class, KIND, 0, code);
                    code.extend([W::I32Const(sig::DH), W::I32Eq, W::If(BlockType::Empty)]);
                    field(class, DH_RANDOM, 0, code);
                    code.extend([W::LocalGet(2), W::RefEq, W::If(BlockType::Empty)]);
                    set_field(class, DH_RANDOM, [NULL], code);
                    code.extend([W::End, W::End]);
                    return Ok(vec![PAYLOAD]);
                }
                provider::forward_generator(
                    class,
                    "initialize",
                    if named { INIT_PARAMS } else { INIT_SIZE },
                    linker,
                    code,
                )?;
                initialize_generator(class, named, random, linker, code)
            }
            Self::Generate => {
                provider::forward_generator(class, "generateKeyPair", GENERATE, linker, code)?;
                generate(class, linker, code)
            }
            Self::Decode(private) => decode(class, private, linker, code),
            Self::Spec => key_conversion(class, true, linker, code),
            Self::Translate => key_conversion(class, false, linker, code),
            Self::PairInit => {
                set_field(class, 0, [W::LocalGet(1)], code);
                set_field(class, 1, [W::LocalGet(2)], code);
                Ok(vec![])
            }
            Self::PairKey(private) => {
                field(class, u32::from(private), 0, code);
                Ok(vec![])
            }
            Self::KeyValue(compare) => key_value(class, compare, linker, code),
            Self::PublicKey(encoded) => {
                native(class, code);
                let array = linker.classes.load(if encoded { "[B" } else { "[C" })?;
                let import = if encoded {
                    Import::PublicKeyEncode
                } else {
                    Import::PublicKeyAlgorithm
                };
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(array),
                    W::Call(linker.import(import)),
                ]);
                if !encoded {
                    code.push(W::StructNew(linker.runtime_string()));
                }
                Ok(vec![])
            }
            Self::EncodedInit => {
                nonnull(1, linker, code);
                let bytes = linker.classes.load("[B")?;
                clone_array(bytes, 1, 2, 3, false, code);
                set_field(class, 0, [W::LocalGet(2)], code);
                Ok(vec![PAYLOAD, ValType::I32])
            }
            Self::Encoded => {
                let bytes = linker.classes.load("[B")?;
                field(class, 0, 0, code);
                code.push(W::LocalSet(1));
                clone_array(bytes, 1, 2, 3, false, code);
                code.push(W::LocalGet(2));
                Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
            }
            Self::Format => {
                code.push(literal(
                    if owner == Pkcs8KeySpec {
                        "PKCS#8"
                    } else {
                        "X.509"
                    },
                    linker,
                ));
                Ok(vec![])
            }
            Self::Abstract | Self::ProtectedAbstract => {
                code.push(W::Unreachable);
                Ok(vec![])
            }
        }
    }
}

fn initialize_generator<R: Read + Seek>(
    class: u32,
    named: bool,
    random: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let local = if random { 3 } else { 2 };
    let spec_error = Builtin::Crypto(InvalidParameters);
    if named {
        field(class, KIND, 0, code);
        code.extend([W::I32Const(sig::DSA), W::I32Eq, W::If(BlockType::Empty)]);
        let spec = instance(DsaParameterSpec, linker);
        code.push(W::LocalGet(1));
        linker.type_test(spec, code);
        code.push(W::I32Eqz);
        fail_if(spec_error, linker, code);
        let big = instance(BigInteger, linker);
        for getter in ["getP", "getQ", "getG"] {
            code.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    Builtin::Crypto(DsaParameterSpec),
                    getter,
                    "()Ljava/math/BigInteger;",
                    linker,
                )?),
                W::LocalSet(local),
            ]);
            nonnull(local, linker, code);
            field(big, 0, local, code);
            code.push(W::RefAsNonNull);
        }
        code.extend([
            W::Call(linker.import(Import::DsaConfigure)),
            W::LocalTee(local + 2),
            W::RefIsNull,
        ]);
        fail_if(Builtin::Crypto(InvalidParameter), linker, code);
        set_field(class, DOMAIN_PARAMS, [W::LocalGet(local + 2)], code);
        code.extend([W::Return, W::End]);
    }
    field(class, KIND, 0, code);
    code.extend([W::I32Const(sig::DH), W::I32Eq, W::If(BlockType::Empty)]);
    if named {
        let spec = linker.classes.load_builtin(Builtin::Crypto(DhParameters));
        code.push(W::LocalGet(1));
        linker.type_test(spec, code);
        code.push(W::I32Eqz);
        fail_if(spec_error, linker, code);
        let big = instance(BigInteger, linker);
        for i in 0..2 {
            field(spec, i, 1, code);
            code.push(W::LocalSet(local));
            nonnull(local, linker, code);
            field(big, 0, local, code);
        }
        field(spec, 2, 1, code);
    } else {
        code.extend([
            W::RefNull(HeapType::EXTERN),
            W::RefNull(HeapType::EXTERN),
            W::LocalGet(1),
        ]);
    }
    let config = local + u32::from(named);
    code.extend([
        W::Call(linker.import(Import::DhConfigure)),
        W::LocalSet(config),
        W::LocalTee(config + 1),
        W::RefIsNull,
    ]);
    fail_if(
        if named {
            spec_error
        } else {
            Builtin::Crypto(InvalidParameter)
        },
        linker,
        code,
    );
    set_field(class, DOMAIN_PARAMS, [W::LocalGet(config + 1)], code);
    set_field(class, CONFIGURATION, [W::LocalGet(config)], code);
    set_field(
        class,
        DH_RANDOM,
        [if random { W::LocalGet(2) } else { NULL }],
        code,
    );
    code.extend([W::Return, W::End]);
    field(class, KIND, 0, code);
    if named {
        code.push(W::I32Const(0));
        let ec = linker
            .classes
            .load_builtin(Builtin::Crypto(EcGenParameterSpec));
        code.push(W::LocalGet(1));
        linker.type_test(ec, code);
        code.push(W::If(BlockType::Empty));
        field(ec, 0, 1, code);
        code.extend([W::LocalSet(local), W::Else]);
        if linker.classes.target_release() >= 11 {
            let named = linker
                .classes
                .load_builtin(Builtin::Crypto(NamedParameterSpec));
            code.push(W::LocalGet(1));
            linker.type_test(named, code);
            code.push(W::I32Eqz);
            fail_if(spec_error, linker, code);
            field(named, 0, 1, code);
            code.push(W::LocalSet(local));
        } else {
            throw(spec_error, linker, code);
        }
        code.push(W::End);
        chars(local, linker, code)?;
    } else {
        code.extend([W::LocalGet(1), NULL]);
    }
    let configuration = local + u32::from(named);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::AsymmetricParams)),
        W::LocalTee(configuration),
        W::I32Eqz,
    ]);
    fail_if(
        if named {
            spec_error
        } else {
            Builtin::Crypto(InvalidParameter)
        },
        linker,
        code,
    );
    set_field(class, CONFIGURATION, [W::LocalGet(configuration)], code);
    set_field(class, DOMAIN_PARAMS, [W::RefNull(HeapType::EXTERN)], code);
    Ok(if named {
        vec![PAYLOAD, ValType::I32, EXTERN]
    } else {
        vec![ValType::I32, EXTERN]
    })
}

fn key_value<R: Read + Seek>(
    class: u32,
    compare: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let private = linker.classes.builtin(class) == Some(Builtin::Crypto(PrivateKeyImpl));
    let key = Builtin::Crypto(Key);
    let arrays = Builtin::Streams(streams::Class::Arrays);
    let encoded = virtual_call(key, "getEncoded", "()[B", linker)?;
    if compare {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(1),
        ]);
        let key = linker.classes.load_builtin(key);
        linker.type_test(key, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(encoded),
            W::LocalGet(1),
            W::Call(encoded),
        ]);
        let (owner, name) = if private {
            (Builtin::Crypto(MessageDigest), "isEqual")
        } else {
            (arrays, "equals")
        };
        code.push(W::Call(static_call(
            class, owner, name, "([B[B)Z", linker,
        )?));
    } else if !private && linker.classes.target_release() < 25 {
        return legacy_public_key_hash(encoded, linker, code);
    } else {
        let hash = static_call(class, arrays, "hashCode", "([B)I", linker)?;
        code.extend([W::LocalGet(0), W::Call(encoded), W::Call(hash)]);
    }
    Ok(Vec::new())
}

fn legacy_public_key_hash<R: Read + Seek>(
    encoded: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const DATA: u32 = 1;
    const LENGTH: u32 = 2;
    const INDEX: u32 = 3;
    const HASH: u32 = 4;
    let bytes = linker.classes.load("[B")?;
    code.extend([
        W::LocalGet(0),
        W::Call(encoded),
        W::LocalTee(DATA),
        cast(bytes),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::LocalSet(HASH),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(HASH),
        W::LocalGet(DATA),
        cast(bytes),
        W::LocalGet(INDEX),
        W::ArrayGetU(bytes),
        W::I32Const(37),
        W::I32Mul,
        W::I32Add,
        W::LocalSet(HASH),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(HASH),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, ValType::I32])
}

fn generate<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let bytes = linker.classes.load("[B")?;
    field(class, DOMAIN_PARAMS, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    field(class, KIND, 0, code);
    field(class, CONFIGURATION, 0, code);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::AsymmetricGenerate)),
        W::LocalSet(1),
        W::LocalSet(2),
        W::Else,
    ]);
    field(class, KIND, 0, code);
    code.extend([W::I32Const(sig::DSA), W::I32Eq, W::If(BlockType::Empty)]);
    field(class, DOMAIN_PARAMS, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::Call(linker.import(Import::DsaGenerate)),
        W::LocalSet(1),
        W::LocalSet(2),
        W::Else,
        W::Loop(BlockType::Empty),
    ]);
    field(class, DH_RANDOM, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, DH_RANDOM, 0, code);
    field(class, CONFIGURATION, 0, code);
    code.extend([
        W::I32Const(7),
        W::I32Add,
        W::I32Const(3),
        W::I32ShrU,
        W::ArrayNewDefault(bytes),
        W::LocalTee(3),
        W::Call(virtual_call(
            Builtin::Crypto(SecureRandom),
            "nextBytes",
            "([B)V",
            linker,
        )?),
        W::End,
    ]);
    field(class, DOMAIN_PARAMS, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(3),
        W::RefCastNullable(HeapType::Concrete(bytes)),
        W::Call(linker.import(Import::DhGenerate)),
        W::LocalSet(4),
        W::LocalSet(1),
        W::LocalSet(2),
        W::LocalGet(4),
        W::BrIf(0),
        W::End,
        W::End,
        W::End,
        W::LocalGet(2),
        W::RefIsNull,
    ]);
    fail_if(PROVIDER_ERROR, linker, code);
    wrap_key(1, false, linker, code);
    wrap_key(2, true, linker, code);
    code.push(W::StructNew(instance(KeyPair, linker)));
    Ok(vec![EXTERN, EXTERN, PAYLOAD, ValType::I32])
}

fn decode<R: Read + Seek>(
    class: u32,
    private: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let raw = instance(if private { DhPrivateSpec } else { DhPublicSpec }, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(raw)),
        W::If(BlockType::Empty),
    ]);
    field(class, KIND, 0, code);
    code.extend([W::I32Const(sig::DH), W::I32Ne]);
    fail_if(KEY_SPEC_ERROR, linker, code);
    code.push(W::I32Const(private as i32));
    let big = instance(BigInteger, linker);
    for i in 0..3 {
        field(raw, i, 1, code);
        code.push(W::RefIsNull);
        fail_if(KEY_SPEC_ERROR, linker, code);
        field(raw, i, 1, code);
        code.extend([
            cast(big),
            W::StructGet {
                struct_type_index: big,
                field_index: 0,
            },
            W::RefAsNonNull,
        ]);
    }
    code.extend([
        W::Call(linker.import(Import::DhImport)),
        W::LocalTee(2),
        W::RefIsNull,
    ]);
    fail_if(KEY_SPEC_ERROR, linker, code);
    code.extend([
        W::LocalGet(2),
        W::StructNew(instance(
            if private { DhPrivateImpl } else { DhPublicImpl },
            linker,
        )),
        W::Return,
        W::End,
    ]);
    let spec = instance(if private { Pkcs8KeySpec } else { X509KeySpec }, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(spec)),
        W::I32Eqz,
    ]);
    fail_if(KEY_SPEC_ERROR, linker, code);
    field(class, KIND, 0, code);
    code.push(W::I32Const(if private {
        sig::PRIVATE
    } else {
        sig::PUBLIC
    }));
    field(spec, 0, 1, code);
    let bytes = linker.classes.load("[B")?;
    code.extend([
        cast(bytes),
        W::Call(linker.import(Import::AsymmetricDecode)),
        W::LocalTee(2),
        W::RefIsNull,
    ]);
    fail_if(KEY_SPEC_ERROR, linker, code);
    wrap_key(2, private, linker, code);
    Ok(vec![EXTERN])
}

fn key_conversion<R: Read + Seek>(
    class: u32,
    specification: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let encoded = if specification { 3 } else { 2 };
    let kind = encoded + 1;
    let handle = encoded + 2;
    let error = if specification {
        KEY_SPEC_ERROR
    } else {
        INVALID_KEY
    };
    let private = linker.classes.load_builtin(Builtin::Crypto(PrivateKey));
    let public = linker.classes.load_builtin(Builtin::Crypto(PublicKey));
    code.push(W::LocalGet(1));
    linker.type_test(private, code);
    code.push(W::If(BlockType::Result(ValType::I32)));
    code.extend([W::I32Const(sig::PRIVATE), W::Else, W::LocalGet(1)]);
    linker.type_test(public, code);
    code.push(W::I32Eqz);
    fail_if(error, linker, code);
    code.extend([W::I32Const(sig::PUBLIC), W::End, W::LocalSet(kind)]);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Crypto(Key),
            "getEncoded",
            "()[B",
            linker,
        )?),
        W::LocalSet(encoded),
    ]);
    nonnull_with(encoded, error, linker, code);
    field(class, KIND, 0, code);
    code.extend([
        W::LocalGet(kind),
        W::LocalGet(encoded),
        cast(linker.classes.load("[B")?),
        W::Call(linker.import(Import::AsymmetricDecode)),
        W::LocalTee(handle),
        W::RefIsNull,
    ]);
    fail_if(error, linker, code);
    code.extend([
        W::LocalGet(kind),
        W::I32Const(sig::PRIVATE),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    for (index, key) in [PrivateKeyImpl, PublicKeyImpl].into_iter().enumerate() {
        if index > 0 {
            code.push(W::Else);
        }
        if specification {
            let raw = instance(
                if index == 0 {
                    DhPrivateSpec
                } else {
                    DhPublicSpec
                },
                linker,
            );
            field(class, KIND, 0, code);
            code.extend([
                W::I32Const(sig::DH),
                W::I32Eq,
                W::LocalGet(2),
                W::Call(linker.class_mirror(raw).1),
                W::RefEq,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            for i in [2, 0, 1] {
                code.extend([W::LocalGet(handle), W::RefAsNonNull]);
                super::super::key_specs::component(index == 0, i, linker, code);
            }
            code.extend([W::StructNew(raw), W::Return, W::End]);
            let spec = instance(
                if index == 0 {
                    Pkcs8KeySpec
                } else {
                    X509KeySpec
                },
                linker,
            );
            let base = linker.classes.load_builtin(Builtin::Crypto(EncodedKeySpec));
            let interface = linker.classes.load_builtin(Builtin::Crypto(KeySpec));
            for (index, accepted) in [spec, base, interface].into_iter().enumerate() {
                code.extend([
                    W::LocalGet(2),
                    W::Call(linker.class_mirror(accepted).1),
                    W::RefEq,
                ]);
                if index > 0 {
                    code.push(W::I32Or);
                }
            }
            code.push(W::I32Eqz);
            fail_if(error, linker, code);
            clone_array(
                linker.classes.load("[B")?,
                encoded,
                encoded + 3,
                encoded + 4,
                false,
                code,
            );
            code.extend([
                W::LocalGet(encoded + 3),
                W::RefNull(crate::wasm::bytecode::link::NULL_REF),
                W::StructNew(spec),
            ]);
        } else {
            wrap_key(handle, key == PrivateKeyImpl, linker, code);
        }
    }
    code.push(W::End);
    let mut locals = vec![PAYLOAD, ValType::I32, EXTERN];
    if specification {
        locals.extend([PAYLOAD, ValType::I32]);
    }
    Ok(locals)
}
