//! Factories for native Java keystores.

use super::*;
use crate::wasm::bytecode::{
    documents::virtual_call,
    instant::static_call,
    security_domain::{self, Class as SecurityClass},
};

const SECURITY: Builtin = Builtin::SecurityDomain(SecurityClass::Security);
const PROVIDER: Builtin = Builtin::SecurityDomain(SecurityClass::Provider);
const STORE_TYPE: u32 = 0;
const SELECTED_PROVIDER: u32 = 1;

pub(super) const PROVIDER_FIELD: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::wasm::bytecode::crypto) enum Selection {
    Preferred,
    Named,
    Supplied,
}

pub(super) fn open<R: Read + Seek>(
    selection: Selection,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let modern = linker.classes.target_release() >= 11;
    let lookup = static_call(
        class,
        SECURITY,
        "getProvider",
        "(Ljava/lang/String;)Ljava/security/Provider;",
        linker,
    )?;
    if modern {
        code.extend([
            W::LocalGet(STORE_TYPE),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        raise(
            Builtin::NullPointerException,
            "null type name",
            linker,
            code,
        );
        code.push(W::End);
    }
    let explicit = selection != Selection::Preferred;
    let scratch = if explicit { 2 } else { 1 };
    if explicit {
        resolve_provider(selection, lookup, scratch, linker, code)?;
    }
    if !modern {
        nonnull(STORE_TYPE, linker, code);
    }

    let provider = scratch + 1;
    store_spi::lookup(class, explicit, scratch, linker, code)?;
    security_domain::algorithm_case(STORE_TYPE, true, linker, code)?;
    let equals = linker.string_equals();
    let sun = linker.classes.load_builtin(Builtin::SecurityDomain(SecurityClass::SunProvider));
    code.extend([
        W::LocalTee(scratch),
        literal("DKS", linker),
        W::Call(equals),
        W::If(BlockType::Result(EXTERN)),
        W::Call(linker.import(Import::KeyStoreDomainOpen)),
        W::Else,
        W::LocalGet(scratch),
        literal("UNJW-SIGNING", linker),
        W::Call(equals),
        W::If(BlockType::Result(EXTERN)),
        W::I32Const(jca::KEYSTORE_SIGNING),
        W::Call(linker.import(Import::KeyStoreOpenCompatible)),
        W::Else,
        W::LocalGet(scratch),
        literal("CASEEXACTJKS", linker),
        W::Call(equals),
        W::If(BlockType::Result(EXTERN)),
        W::I32Const(jca::KEYSTORE_JKS | jca::KEYSTORE_CASE_EXACT),
        W::Call(linker.import(Import::KeyStoreOpenCompatible)),
        W::Else,
        W::LocalGet(scratch),
        literal("JKS", linker),
        W::Call(equals),
        W::If(BlockType::Result(EXTERN)),
    ]);
    open_compatible(class, true, linker, code)?;
    code.push(W::Else);
    // Only SUN's PKCS12 service supports the dual-format reader.
    if modern {
        code.extend([
            W::LocalGet(provider),
            W::RefTestNonNull(HeapType::Concrete(sun)),
            W::If(BlockType::Result(EXTERN)),
        ]);
        open_compatible(class, false, linker, code)?;
        code.push(W::Else);
    }
    code.push(W::Call(linker.import(Import::KeyStoreOpen)));
    if modern {
        code.push(W::End);
    }
    code.extend([
        W::End, W::End, W::End, W::End,
        W::LocalGet(STORE_TYPE),
        W::LocalGet(provider),
        NULL.clone(),
        W::I32Const(0),
        W::StructNew(instance(KeyStore, linker)),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn resolve_provider<R: Read + Seek>(
    selection: Selection,
    lookup: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(SELECTED_PROVIDER),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    raise(
        Builtin::IllegalArgumentException,
        "missing provider",
        linker,
        code,
    );
    code.push(W::End);
    if selection == Selection::Named {
        let empty = virtual_call(Builtin::String, "isEmpty", "()Z", linker)?;
        code.extend([
            W::LocalGet(SELECTED_PROVIDER),
            W::Call(empty),
            W::If(BlockType::Empty),
        ]);
        raise(
            Builtin::IllegalArgumentException,
            "missing provider",
            linker,
            code,
        );
        code.extend([
            W::End,
            W::LocalGet(SELECTED_PROVIDER),
            W::Call(lookup),
            W::LocalTee(scratch),
            W::RefIsNull,
            W::If(BlockType::Empty),
            literal("no such provider: ", linker),
            W::LocalGet(SELECTED_PROVIDER),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(scratch),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::Crypto(NoProvider)),
            W::LocalGet(scratch),
            code,
        );
        code.extend([W::End, W::LocalGet(scratch), W::LocalSet(SELECTED_PROVIDER)]);
    }
    Ok(())
}

pub(super) fn missing_type<R: Read + Seek>(
    explicit: bool,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if explicit {
        let get_name = virtual_call(PROVIDER, "getName", STRING, linker)?;
        code.extend([
            literal("no such algorithm: ", linker),
            W::LocalGet(STORE_TYPE),
            literal(" for provider ", linker),
            W::LocalGet(SELECTED_PROVIDER),
            W::Call(get_name),
            W::Call(linker.concatenate_strings(4)),
        ]);
    } else {
        code.extend([
            W::LocalGet(STORE_TYPE),
            literal(" KeyStore not available", linker),
            W::Call(linker.concatenate_strings(2)),
        ]);
    }
    let no_algorithm = linker.exception(Builtin::Crypto(NoAlgorithm));
    let key_store = linker.exception(Builtin::Crypto(KeyStoreException));
    code.push(W::LocalSet(scratch));
    code.extend(exceptions::new_throwable(
        no_algorithm,
        NULL.clone(),
        W::LocalGet(scratch),
        false,
    ));
    code.extend([
        W::LocalSet(scratch),
        W::LocalGet(STORE_TYPE),
        literal(" not found", linker),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(STORE_TYPE),
    ]);
    code.extend(exceptions::new_throwable(
        key_store,
        W::LocalGet(scratch),
        W::LocalGet(STORE_TYPE),
        true,
    ));
    code.push(W::Throw(exceptions::TAG));
    Ok(())
}

fn raise<R: Read + Seek>(
    class: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    exceptions::throw_new_with_message(linker.exception(class), literal(message, linker), code);
}

fn open_compatible<R: Read + Seek>(
    class: u32,
    jks: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get = static_call(
        class,
        SECURITY,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let matches = virtual_call(
        Builtin::String,
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        literal("true", linker),
        literal("keystore.type.compat", linker),
        W::Call(get),
        W::Call(matches),
        W::I32Const(jca::KEYSTORE_COMPATIBLE),
        W::I32Mul,
        W::I32Const(if jks { jca::KEYSTORE_JKS } else { 0 }),
        W::I32Or,
        W::Call(linker.import(Import::KeyStoreOpenCompatible)),
    ]);
    Ok(())
}

pub(super) fn load_status<R: Read + Seek>(
    status: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    for (error, message) in [
        (
            jca::JKS_STORE_PASSWORD,
            "Keystore was tampered with, or password was incorrect",
        ),
        (
            jca::PKCS12_STORE_PASSWORD,
            "keystore password was incorrect",
        ),
    ] {
        code.extend([
            W::LocalGet(status),
            W::I32Const(error),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let cause = linker.exception(Builtin::Crypto(UnrecoverableKey));
        let io = linker.exception(Builtin::IOException);
        code.extend(exceptions::new_throwable(
            cause,
            W::RefNull(super::super::super::link::NULL_REF),
            literal("Password verification failed", linker),
            true,
        ));
        let null = W::RefNull(super::super::super::link::NULL_REF);
        code.extend([
            null.clone(),
            literal(message, linker),
            W::I32Const(exceptions::CAUSE_LOCKED),
            null,
            W::StructNew(io),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(status),
        W::I32Const(jca::JKS_FORMAT),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    raise(
        Builtin::IOException,
        "Invalid keystore format",
        linker,
        code,
    );
    code.extend([W::End, W::LocalGet(status)]);
    fail_if(Builtin::IOException, linker, code);
}

pub(super) fn recover_status<R: Read + Seek>(
    status: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let error = Builtin::Crypto(UnrecoverableKey);
    for (expected, message) in [
        (jca::JKS_KEY_PASSWORD, "Cannot recover key"),
        (jca::JKS_NULL_PASSWORD, "Password must not be null"),
    ] {
        code.extend([
            W::LocalGet(status),
            W::I32Const(expected),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        raise(error, message, linker, code);
        code.push(W::End);
    }
    code.push(W::LocalGet(status));
    fail_if(error, linker, code);
}
