//! Platform provider instances used by native security engines.

mod algorithms;
mod filter;
mod jsse;
mod properties;
pub(in crate::wasm::bytecode) use properties::defaulted as default_security_property;
pub(super) mod random;

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    concat::word,
    instant::static_call,
};

use super::{Builtin, Class, Linker, NULL_REF, PAYLOAD, virtual_call};

const SUN: Builtin = Builtin::SecurityDomain(Class::SunProvider);
const PROVIDER: Builtin = Builtin::SecurityDomain(Class::Provider);
const SERVICE: Builtin = Builtin::SecurityDomain(Class::ProviderService);
const LOOKUP: Builtin = Builtin::SecurityDomain(Class::Security);
const COLLECTIONS: Builtin = Builtin::Collections(Collection::Collections);
const SERVICE_CTOR: &str = "(Ljava/security/Provider;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/List;Ljava/util/Map;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Lookup,
    Insert(bool),
    Remove,
    Algorithms,
    Providers,
    Filter(bool),
    AlgorithmProperty,
    Property(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Security, "addProvider", "(Ljava/security/Provider;)I") => Self::Insert(false),
        (Class::Security, "insertProviderAt", "(Ljava/security/Provider;I)I") => Self::Insert(true),
        (Class::Security, "removeProvider", "(Ljava/lang/String;)V") => Self::Remove,
        (Class::Security, "getProvider", "(Ljava/lang/String;)Ljava/security/Provider;") => Self::Lookup,
        (Class::Security, "getAlgorithms", "(Ljava/lang/String;)Ljava/util/Set;") => Self::Algorithms,
        (Class::Security, "getAlgorithmProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;") => Self::AlgorithmProperty,
        (Class::Security, "getProviders", "(Ljava/lang/String;)[Ljava/security/Provider;") => Self::Filter(true),
        (Class::Security, "getProviders", "(Ljava/util/Map;)[Ljava/security/Provider;") => Self::Filter(false),
        (Class::Security, "getProviders", "()[Ljava/security/Provider;") => Self::Providers,
        (Class::Security, "getProperty", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Property(false),
        (Class::Security, "setProperty", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Property(true),
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use W::*;
        const E: BlockType = BlockType::Empty;
        match self {
            Self::Filter(true) => return filter::string(class,linker,code),
            Self::Filter(false) | Self::AlgorithmProperty => return filter::search(class,matches!(self, Self::AlgorithmProperty),linker,code),
            Self::Algorithms => return algorithms::emit(class, linker, code),
            Self::Property(set) => return properties::emit(class, set, linker, code),
            _ => {}
        }
        let registry = linker.object_constant(LOOKUP, "installedProviders").index;
        let array = linker.classes.load("[Ljava/security/Provider;")?;
        let cast = || RefCastNonNull(wasm_encoder::HeapType::Concrete(array));
        let copy = || ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        };
        // Build the platform list once per deployment. Never expose the mutable
        // registry to callers of Security.getProviders().
        if matches!(self, Self::Providers) {
            use crate::wasm::archive_runtime::{Import, crypto::provider_order as order};
            // Local 1 and 2 are scratch space for provider constructors.
            let (slots, position) = (3, 4);
            code.extend([
                GlobalGet(registry), RefIsNull, If(E),
                I32Const(i32::from(linker.classes.target_release())),
                Call(linker.import(Import::SecurityProviderOrder)),
                LocalSet(slots), LocalSet(position),
            ]);
            properties::check_status(position, 0, linker, code);
            code.extend([
                LocalGet(slots), I32Const(order::MASK), I32And,
                ArrayNewDefault(array), LocalSet(0),
            ]);
            for (shift, owner) in [
                (order::SUN, Class::SunProvider),
                (order::RSA, Class::SunRsaSign),
                (order::EC, Class::SunEc),
                (order::JSSE, Class::SunJsse),
                (order::JCE, Class::SunJce),
            ] {
                code.extend([
                    LocalGet(slots), I32Const(shift), I32ShrU, I32Const(order::MASK),
                    I32And, LocalTee(position), If(E),
                    LocalGet(0), cast(), LocalGet(position), I32Const(1), I32Sub,
                ]);
                if matches!(owner, Class::SunProvider) {
                    sun(class, linker, code)?;
                } else {
                    jsse::instance(owner, linker, code)?;
                }
                code.extend([ArraySet(array), End]);
            }
            code.extend([
                LocalGet(0),
                GlobalSet(registry),
                End,
                GlobalGet(registry),
                cast(),
                ArrayLen,
                ArrayNewDefault(array),
                LocalTee(0),
                cast(),
                I32Const(0),
                GlobalGet(registry),
                cast(),
                I32Const(0),
                GlobalGet(registry),
                cast(),
                ArrayLen,
                copy(),
                LocalGet(0),
            ]);
            return Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
        }
        let (snapshot, name, entry, index, len) = (2, 3, 4, 5, 6);
        let mut locals = if matches!(self, Self::Insert(true)) {
            vec![]
        } else {
            vec![PAYLOAD]
        };
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
        let get_name = virtual_call(PROVIDER, "getName", "()Ljava/lang/String;", linker)?;
        code.push(LocalGet(0));
        if matches!(self, Self::Insert(_)) {
            code.push(Call(get_name));
        }
        code.extend([
            LocalSet(name),
            Call(static_call(
                class,
                LOOKUP,
                "getProviders",
                "()[Ljava/security/Provider;",
                linker,
            )?),
            LocalTee(snapshot),
            cast(),
            ArrayLen,
            LocalSet(len),
            Block(E),
            Loop(E),
            LocalGet(index),
            LocalGet(len),
            I32GeU,
            BrIf(1),
            LocalGet(snapshot),
            cast(),
            LocalGet(index),
            ArrayGet(array),
            LocalTee(entry),
            Call(get_name),
            LocalGet(name),
            Call(linker.string_equals()),
            If(E),
        ]);
        match self {
            Self::Lookup => code.extend([LocalGet(entry), Return]),
            Self::Insert(_) => code.extend([I32Const(-1), Return]),
            Self::Remove => code.extend([Br(2)]),
            _ => unreachable!(),
        }
        code.extend([
            End,
            LocalGet(index),
            I32Const(1),
            I32Add,
            LocalSet(index),
            Br(0),
            End,
            End,
        ]);
        let insert = match self {
            Self::Lookup => {
                code.push(RefNull(NULL_REF));
                return Ok(locals);
            }
            Self::Remove => {
                code.extend([LocalGet(index), LocalGet(len), I32Eq, If(E), Return, End]);
                false
            }
            Self::Insert(positioned) => {
                if positioned {
                    code.extend([
                        LocalGet(1),
                        I32Const(1),
                        I32Sub,
                        LocalGet(len),
                        I32LtU,
                        If(E),
                        LocalGet(1),
                        I32Const(1),
                        I32Sub,
                        LocalSet(index),
                        End,
                    ]);
                }
                true
            }
            _ => unreachable!(),
        };
        // Splice the selected slot and publish only the completed array.
        code.extend([
            LocalGet(len),
            I32Const(if insert { 1 } else { -1 }),
            I32Add,
            ArrayNewDefault(array),
            LocalTee(entry),
            cast(),
            I32Const(0),
            LocalGet(snapshot),
            cast(),
            I32Const(0),
            LocalGet(index),
            copy(),
        ]);
        if insert {
            code.extend([
                LocalGet(entry),
                cast(),
                LocalGet(index),
                LocalGet(0),
                ArraySet(array),
            ]);
        }
        code.extend([
            LocalGet(entry),
            cast(),
            LocalGet(index),
            I32Const(insert as i32),
            I32Add,
            LocalGet(snapshot),
            cast(),
            LocalGet(index),
            I32Const(!insert as i32),
            I32Add,
            LocalGet(len),
            LocalGet(index),
            I32Sub,
            I32Const(!insert as i32),
            I32Sub,
            copy(),
            LocalGet(entry),
            GlobalSet(registry),
        ]);
        if insert {
            code.extend([LocalGet(index), I32Const(1), I32Add]);
        }
        Ok(locals)
    }
}

fn sun<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const INSTANCE: u32 = 1;
    const SERVICE_LOCAL: u32 = 2;
    let cache = linker.object_constant(LOOKUP, "sunProvider").index;
    let sun = linker.builtin_instance(SUN);
    let base = linker.classes.load_builtin(PROVIDER);
    let release = linker.classes.target_release();
    let modern = release >= 11;
    let init = linker
        .construct(
            sun,
            &MethodRef {
                class: PROVIDER.name().into(),
                name: "<init>".into(),
                descriptor: if modern {
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                } else {
                    "(Ljava/lang/String;DLjava/lang/String;)V"
                }
                .into(),
            },
            base,
            sun,
        )?
        .context("SUN provider initializer")?;
    let (service, init_service) = collections::constructor(caller, SERVICE, SERVICE_CTOR, linker)?;
    let aliases = static_call(
        caller,
        COLLECTIONS,
        "singletonList",
        "(Ljava/lang/Object;)Ljava/util/List;",
        linker,
    )?;
    let thread_safe = if modern {
        Some(static_call(
            caller,
            COLLECTIONS,
            "singletonMap",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;",
            linker,
        )?)
    } else {
        None
    };
    let (put_service, _) = linker.special_call(
        sun,
        &MethodRef {
            class: PROVIDER.name().into(),
            name: "putService".into(),
            descriptor: "(Ljava/security/Provider$Service;)V".into(),
        },
        false,
    )?;
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(sun),
        W::LocalTee(INSTANCE),
        W::Call(word("SUN", linker)),
    ]);
    code.push(if modern {
        W::Call(word(&release.to_string(), linker))
    } else {
        W::F64Const(1.8.into())
    });
    code.extend([
        W::Call(word(
            "SUN (X.509 certificates, PKIX and secure random)",
            linker,
        )),
        W::Call(init),
    ]);
    for (kind, algorithm, implementation, alias) in [
        ("KeyStore", "JKS", "sun.security.provider.JavaKeyStore$DualFormatJKS", None),
        ("KeyStore", "UNJW-Signing", "unjw.security.SigningKeyStore", None),
        ("KeyStore", "CaseExactJKS", "sun.security.provider.JavaKeyStore$CaseExactJKS", None),
        ("KeyStore", "DKS", "sun.security.provider.DomainKeyStore$DKS", None),
        ("KeyStore", "PKCS12", "sun.security.pkcs12.PKCS12KeyStore$DualFormatPKCS12", None),
        (
            "CertificateFactory",
            "X.509",
            "sun.security.provider.X509Factory",
            Some("X509"),
        ),
        (
            "CertPathValidator",
            "PKIX",
            "sun.security.provider.certpath.PKIXCertPathValidator",
            None,
        ),
        (
            "CertPathBuilder",
            "PKIX",
            "sun.security.provider.certpath.SunCertPathBuilder",
            None,
        ),
        (
            "CertStore",
            "Collection",
            "sun.security.provider.certpath.CollectionCertStore",
            None,
        ),
        (
            "SecureRandom",
            "SHA1PRNG",
            "sun.security.provider.SecureRandom",
            None,
        ),
        (
            "SecureRandom",
            "NativePRNG",
            "sun.security.provider.NativePRNG",
            None,
        ),
    ] {
        if !modern && algorithm == "PKCS12" {
            continue;
        }
        code.extend([
            W::StructNewDefault(service),
            W::LocalTee(SERVICE_LOCAL),
            W::LocalGet(INSTANCE),
            W::Call(word(kind, linker)),
            W::Call(word(algorithm, linker)),
            W::Call(word(implementation, linker)),
        ]);
        if let Some(alias) = alias {
            code.extend([W::Call(word(alias, linker)), W::Call(aliases)]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        if let Some(attributes) = thread_safe.filter(|_| kind == "SecureRandom") {
            code.extend([
                W::Call(word("ThreadSafe", linker)),
                W::Call(word("true", linker)),
                W::Call(attributes),
            ]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        code.extend([
            W::Call(init_service),
            W::LocalGet(INSTANCE),
            W::LocalGet(SERVICE_LOCAL),
            W::Call(put_service),
        ]);
    }
    code.extend([
        W::LocalGet(INSTANCE),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(())
}
