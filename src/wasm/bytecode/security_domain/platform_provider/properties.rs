//! Security properties scoped to the current Java runtime.

use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        documents::nonnull,
        exceptions::{self, io},
        standard,
    },
};
use wasm_encoder::HeapType;

pub(super) fn check_status<R: Read + Seek>(
    status: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let release = linker.classes.target_release();
    if release >= 11 {
        code.extend([W::LocalGet(status), W::If(BlockType::Empty)]);
        let error = if release >= 25 {
            code.extend([
                W::LocalGet(status),
                W::I32Const(2),
                W::I32Eq,
                W::If(BlockType::Result(PAYLOAD)),
                W::StructNewDefault(linker.exception(Builtin::IoException(io::Class::NoSuchFile))),
                W::Else,
                W::RefNull(NULL_REF),
                W::End,
            ]);
            Builtin::InternalError
        } else {
            code.push(W::StructNewDefault(
                linker.exception(Builtin::IllegalArgumentException),
            ));
            Builtin::ExceptionInInitializerError
        };
        code.push(W::LocalSet(value));
        code.extend(exceptions::new_throwable(
            linker.exception(error),
            W::LocalGet(value),
            W::RefNull(NULL_REF),
            true,
        ));
        code.extend([W::Throw(exceptions::TAG), W::End]);
    }
}

fn file_property<R: Read + Seek>(
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let value = if set { 2 } else { 1 };
    let status = value + 1;
    let release = linker.classes.target_release();
    code.extend(standard::text(0, string, chars));
    code.extend([
        W::I32Const(i32::from(release)),
        W::I32Const(i32::from(set)),
        W::Call(linker.import(Import::SecurityProperty)),
        W::LocalSet(value),
        W::LocalSet(status),
    ]);
    check_status(status, value, linker, code);
    if !set {
        code.extend([
            W::LocalGet(value),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::LocalGet(value),
            W::RefCastNonNull(HeapType::Concrete(chars)),
            W::StructNew(string),
            W::LocalSet(value),
        ]);
    }
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PROPERTIES: Builtin = Builtin::Collections(Collection::Properties);
    let field = linker.object_constant(LOOKUP, "securityProperties").index;
    nonnull(0, linker, code);
    if linker.classes.target_release() >= 25 {
        code.extend([
            W::LocalGet(0),
            W::Call(word("include", linker)),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::Call(word(
                "Key 'include' is reserved and cannot be used as a Security property name.",
                linker,
            )),
            code,
        );
        code.push(W::End);
    }
    if set {
        nonnull(1, linker, code);
        file_property(true, linker, code)?;
        let (properties, init) = collections::constructor(class, PROPERTIES, "()V", linker)?;
        let put = virtual_call(
            PROPERTIES,
            "setProperty",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;",
            linker,
        )?;
        code.extend([
            W::GlobalGet(field),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(properties),
            W::LocalTee(2),
            W::Call(init),
            W::LocalGet(2),
            W::GlobalSet(field),
            W::End,
            W::GlobalGet(field),
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(put),
            W::Drop,
        ]);
        let chars = linker.classes.load("[C")?;
        for slot in [0, 1] {
            code.extend(standard::text(slot, linker.runtime_string(), chars));
        }
        code.push(W::Call(linker.import(Import::SecurityPropertyChanged)));
        return Ok(vec![PAYLOAD, ValType::I32]);
    }
    let get = virtual_call(
        PROPERTIES,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let trim = virtual_call(Builtin::String, "trim", "()Ljava/lang/String;", linker)?;
    code.extend([
        W::GlobalGet(field),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::GlobalGet(field),
        W::LocalGet(0),
        W::Call(get),
        W::End,
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    file_property(false, linker, code)?;
    code.extend([W::End, W::LocalGet(1), W::Call(trim)]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(in crate::wasm::bytecode) fn defaulted<R: Read + Seek>(
    class: u32,
    property: &str,
    fallback: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let get = static_call(
        class,
        LOOKUP,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::Call(word(property, linker)),
        W::Call(get),
        W::LocalTee(0),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word(fallback, linker)),
        W::Else,
        W::LocalGet(0),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}
