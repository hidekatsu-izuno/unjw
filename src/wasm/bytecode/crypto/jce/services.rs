//! Guest JCE provider services. Service instances belong to individual engines.
use super::*;

pub(super) const KEY: &str = "(Ljava/security/Key;)V";
pub(super) const WITH_RANDOM: &str = "(Ljava/security/Key;Ljava/security/SecureRandom;)V";
pub(super) const SPEC: &str = "(Ljava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V";
pub(super) const SPEC_RANDOM: &str =
    "(Ljava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;Ljava/security/SecureRandom;)V";
pub(super) const PARAMETERS: &str = "(Ljava/security/Key;Ljava/security/AlgorithmParameters;)V";
pub(super) const PHASE: &str = "(Ljava/security/Key;Z)Ljava/security/Key;";
pub(super) const SECRET: &str = "(Ljava/lang/String;)Ljavax/crypto/SecretKey;";

pub(in crate::wasm::bytecode::crypto) fn open_service<R: Read + Seek>(
    owner: Class,
    mode: u8,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (kind, spi) = match owner {
        AlgorithmParameterGenerator => (
            "AlgorithmParameterGenerator",
            AlgorithmParameterGeneratorSpi,
        ),
        AlgorithmParameters => ("AlgorithmParameters", AlgorithmParametersSpi),
        KeyAgreement => ("KeyAgreement", KeyAgreementSpi),
        ExemptionMechanism => ("ExemptionMechanism", ExemptionMechanismSpi),
        _ => unreachable!(),
    };
    let provider = if mode == 0 { 1 } else { 2 };
    let service = provider + 1;
    let providers = service + 1;
    let index = providers + 1;
    let native_kind = if mode == 0 { index + 1 } else { providers };
    nonnull(0, l, c);
    if mode == 0 {
        let storage = l.classes.load("[Ljava/security/Provider;")?;
        c.extend([
            Call(static_call(
                id,
                Builtin::SecurityDomain(Security::Security),
                "getProviders",
                "()[Ljava/security/Provider;",
                l,
            )?),
            LocalSet(providers),
            Block(E),
            Loop(E),
            LocalGet(index),
            LocalGet(providers),
            cast(storage),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(providers),
            cast(storage),
            LocalGet(index),
            ArrayGet(storage),
            LocalSet(provider),
            LocalGet(index),
            I32Const(1),
            I32Add,
            LocalSet(index),
        ]);
    } else {
        let concat = virtual_call(
            Builtin::String,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?;
        factory::resolve_provider(id, mode, [1, provider, service], concat, l, c)?;
    }
    if matches!(owner, AlgorithmParameters | AlgorithmParameterGenerator) {
        use crate::wasm::archive_runtime::crypto::cipher::{PARAM_DH, PARAM_DSA};
        for (provider_class, kind, aliases) in [
            (
                Security::SunJce,
                PARAM_DH,
                &[
                    "DiffieHellman",
                    "DH",
                    "1.2.840.113549.1.3.1",
                    "OID.1.2.840.113549.1.3.1",
                ][..],
            ),
            (
                Security::SunProvider,
                PARAM_DSA,
                &[
                    "DSA",
                    "1.2.840.10040.4.1",
                    "OID.1.2.840.10040.4.1",
                    "1.3.14.3.2.12",
                    "OID.1.3.14.3.2.12",
                ][..],
            ),
        ] {
            let native = l
                .classes
                .load_builtin(Builtin::SecurityDomain(provider_class));
            let equals = virtual_call(
                Builtin::String,
                "equalsIgnoreCase",
                "(Ljava/lang/String;)Z",
                l,
            )?;
            c.extend([
                LocalGet(provider),
                RefTestNonNull(HeapType::Concrete(native)),
                If(E),
            ]);
            for (i, &alias) in aliases.iter().enumerate() {
                c.extend([LocalGet(0), literal(alias, l), Call(equals)]);
                if i != 0 {
                    c.push(I32Or);
                }
            }
            if owner == AlgorithmParameterGenerator {
                use crate::wasm::archive_runtime::crypto::asymmetric;
                c.extend([
                    I32Const(asymmetric::PARAMETERS),
                    I32Const(kind),
                    Call(l.import(Import::AsymmetricAvailable)),
                    I32And,
                ]);
            }
            c.extend([If(E), LocalGet(0)]);
            if owner == AlgorithmParameters {
                c.extend([
                    I32Const(kind),
                    RefNull(NULL_REF),
                    I32Const(0),
                    LocalGet(provider),
                    RefNull(NULL_REF),
                ]);
            } else {
                let default_size = if kind == PARAM_DH && l.classes.target_release() >= 21 {
                    3072
                } else {
                    2048
                };
                c.extend([
                    LocalGet(provider),
                    RefNull(NULL_REF),
                    I32Const(default_size),
                    I32Const(0),
                    I32Const(kind),
                ]);
            }
            c.extend([StructNew(instance(owner, l)), Return, End, End]);
        }
    }
    if owner == AlgorithmParameters {
        // At the SunJCE position in the registered order, prefer its built-in
        // AES/GCM backend. Leave unsupported names to the next provider.
        let native = l
            .classes
            .load_builtin(Builtin::SecurityDomain(Security::SunJce));
        let string = l.runtime_string();
        let chars = l.classes.load("[C")?;
        c.extend([
            LocalGet(provider),
            RefTestNonNull(HeapType::Concrete(native)),
            If(E),
        ]);
        field(string, 0, 0, c);
        c.extend([
            cast(chars),
            RefNull(HeapType::Concrete(chars)),
            Call(l.import(Import::CipherParametersName)),
        ]);
        // Preserve the lookup index. Store the native kind separately.
        c.extend([
            LocalSet(native_kind),
            I32Eqz,
            If(E),
            LocalGet(0),
            LocalGet(native_kind),
            RefNull(NULL_REF),
            I32Const(0),
            LocalGet(provider),
            RefNull(NULL_REF),
            StructNew(instance(owner, l)),
            Return,
            End,
            End,
        ]);
    }
    let missing = Builtin::Crypto(NoAlgorithm);
    c.extend([
        LocalGet(provider),
        literal(kind, l),
        LocalGet(0),
        Call(virtual_call(
            PROVIDER,
            "getService",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;",
            l,
        )?),
        LocalTee(service),
        RefIsNull,
    ]);
    if mode == 0 {
        c.push(BrIf(0));
    } else {
        fail_if(missing, l, c);
    }
    c.extend([
        LocalGet(service),
        RefNull(NULL_REF),
        Call(virtual_call(
            Builtin::SecurityDomain(Security::ProviderService),
            "newInstance",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        LocalTee(service),
        RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::Crypto(spi)),
        )),
        I32Eqz,
    ]);
    if mode == 0 {
        c.push(BrIf(0));
    } else {
        fail_if(missing, l, c);
    }
    c.push(LocalGet(0));
    if owner == AlgorithmParameters {
        c.extend([I32Const(-1), RefNull(NULL_REF), I32Const(0)]);
    }
    c.extend([LocalGet(provider), LocalGet(service)]);
    if owner == AlgorithmParameterGenerator {
        c.extend([I32Const(0), I32Const(0), I32Const(0)]);
    }
    if owner == ExemptionMechanism {
        c.extend([RefNull(NULL_REF), I32Const(0)]);
    }
    c.push(StructNew(instance(owner, l)));
    if mode == 0 {
        c.extend([Return, End, End]);
        throw(missing, l, c);
    }
    let mut locals = if mode == 0 {
        vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]
    } else {
        vec![PAYLOAD; 2]
    };
    if owner == AlgorithmParameters {
        locals.push(ValType::I32);
    }
    Ok(locals)
}

pub(super) fn agreement<R: Read + Seek>(
    name: &str,
    desc: &str,
    implicit: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let count = match desc {
        SPEC_RANDOM => 3,
        WITH_RANDOM | PHASE | "([BI)I" => 2,
        SECRET => 1,
        "()[B" => 0,
        _ => unreachable!(),
    };
    if implicit {
        new_rng(id, count, l, c)?;
        c.push(Drop);
    }
    field(id, ENGINE, 0, c);
    c.extend((1..=count).map(LocalGet));
    c.push(Call(virtual_call_from(
        id,
        Builtin::Crypto(KeyAgreementSpi),
        name,
        desc,
        l,
    )?));
    Ok(if implicit { vec![PAYLOAD] } else { vec![] })
}

pub(super) fn exemption<R: Read + Seek>(
    op: Op,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    const STORED: u32 = 3;
    const STATE: u32 = 4;
    const SPI: Builtin = Builtin::Crypto(ExemptionMechanismSpi);
    match op {
        Op::ExemptionInit(desc) => {
            // A failed initialization invalidates the previous blob and key.
            set_field(id, STATE, [I32Const(0)], c);
            set_field(id, STORED, [LocalGet(1)], c);
            field(id, ENGINE, 0, c);
            c.push(LocalGet(1));
            if desc != KEY {
                c.push(LocalGet(2));
            }
            c.push(Call(virtual_call_from(id, SPI, "engineInit", desc, l)?));
            set_field(id, STATE, [I32Const(1)], c);
        }
        Op::Allowed => {
            field(id, STATE, 0, c);
            c.extend([
                I32Const(2),
                I32Ne,
                LocalGet(1),
                RefIsNull,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            field(id, STORED, 0, c);
            c.extend([
                LocalGet(1),
                Call(virtual_call(
                    Builtin::Object,
                    "equals",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
            ]);
        }
        Op::OutputSize | Op::Blob(_) => {
            field(id, STATE, 0, c);
            c.push(I32Eqz);
            fail_if(Builtin::IllegalStateException, l, c);
            if let Op::Blob(argc) = op {
                field(id, ENGINE, 0, c);
                c.extend((1..=argc).map(LocalGet));
                if argc == 1 {
                    c.push(I32Const(0));
                }
                let desc = if argc == 0 { "()[B" } else { "([BI)I" };
                c.push(Call(virtual_call_from(
                    id,
                    SPI,
                    "engineGenExemptionBlob",
                    desc,
                    l,
                )?));
                set_field(id, STATE, [I32Const(2)], c);
            } else {
                c.extend([LocalGet(1), I32Const(0), I32LtS]);
                fail_if(Builtin::IllegalArgumentException, l, c);
                field(id, ENGINE, 0, c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call_from(
                        id,
                        SPI,
                        "engineGetOutputSize",
                        "(I)I",
                        l,
                    )?),
                ]);
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}
