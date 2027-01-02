//! Key factory and generator selection. Keep the provider reference on the
//! engine so removing a registration cannot change an existing engine.
use super::*;
use W::*;
const API: Builtin = Builtin::SecurityDomain(Security::Provider);
const MISSING: Builtin = Builtin::Crypto(NoAlgorithm);
const EMPTY: BlockType = BlockType::Empty;

pub(super) fn open<R: Read + Seek>(
    caller: u32,
    generator: bool,
    mode: u8,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let provider = if mode == 0 { 1 } else { 2 };
    let spi = provider + 1;
    let kind = spi + 1;
    let status = kind + 1;
    nonnull(0, l, c);
    if mode != 0 {
        let concat = virtual_call(
            Builtin::String,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?;
        crate::wasm::bytecode::crypto::factory::resolve_provider(
            caller,
            mode,
            [1, provider, spi],
            concat,
            l,
            c,
        )?;
        c.extend([
            LocalGet(provider),
            literal(
                if generator {
                    "KeyPairGenerator"
                } else {
                    "KeyFactory"
                },
                l,
            ),
            LocalGet(0),
            Call(virtual_call(
                API,
                "getService",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;",
                l,
            )?),
            LocalTee(spi),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(spi),
            NULL,
            Call(virtual_call(
                Builtin::SecurityDomain(Security::ProviderService),
                "newInstance",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            LocalTee(spi),
            RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Crypto(
                if generator {
                    KeyPairGeneratorSpi
                } else {
                    AsymmetricKeyFactorySpi
                },
            )))),
            I32Eqz,
        ]);
        fail_if(MISSING, l, c);
        if generator {
            let base = l.classes.load_builtin(Builtin::Crypto(KeyPairGenerator));
            c.extend([
                LocalGet(spi),
                RefTestNonNull(HeapType::Concrete(base)),
                If(EMPTY),
                LocalGet(spi),
                cast(base),
                LocalGet(provider),
                StructSet {
                    struct_type_index: base,
                    field_index: GENERATOR_PROVIDER,
                },
                LocalGet(spi),
                Return,
                End,
            ]);
        }
        c.extend([I32Const(-1), LocalSet(kind), Else]);
    }
    open_arguments(false, l, c)?;
    c.extend([Call(l.import(Import::AsymmetricOpen)), LocalSet(kind)]);
    open_status(status, l, c);
    if generator {
        use crate::wasm::archive_runtime::crypto::asymmetric;
        c.extend([
            I32Const(asymmetric::KEY_PAIR),
            LocalGet(kind),
            Call(l.import(Import::AsymmetricAvailable)),
            I32Eqz,
        ]);
        fail_if(MISSING, l, c);
    }
    select_builtin(caller, mode, provider, kind, true, l, c)?;
    if mode != 0 {
        c.push(End);
    }
    c.extend([LocalGet(0), LocalGet(kind)]);
    let target = if generator {
        c.extend([I32Const(0), RefNull(HeapType::EXTERN), NULL]);
        KeyPairGeneratorImpl
    } else {
        AsymmetricKeyFactory
    };
    c.extend([
        LocalGet(provider),
        LocalGet(spi),
        StructNew(instance(target, l)),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

pub(super) fn forward_generator<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, KIND, 0, c);
    c.extend([I32Const(-1), I32Eq, If(EMPTY)]);
    field(class, GENERATOR_PROVIDER + 1, 0, c);
    c.extend([RefIsNull, If(EMPTY)]);
    if desc == GENERATE {
        c.push(NULL);
    }
    c.extend([Return, End]);
    field(class, GENERATOR_PROVIDER + 1, 0, c);
    if desc != GENERATE {
        c.extend([LocalGet(1), LocalGet(2)]);
    }
    c.extend([
        Call(virtual_call(
            Builtin::Crypto(KeyPairGeneratorSpi),
            name,
            desc,
            l,
        )?),
        Return,
        End,
    ]);
    Ok(())
}
