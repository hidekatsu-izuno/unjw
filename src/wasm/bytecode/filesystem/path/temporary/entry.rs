//! Initial POSIX modes and exclusive creation through filesystem providers.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use super::super::{Class, Layout, attributes, cast, directory, input};
use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::Import,
        bytecode::{
            collections, concat,
            documents::{nonnull, virtual_call},
            exceptions::{self, Builtin, PAYLOAD},
            link::Linker,
        },
    },
};

pub(in crate::wasm::bytecode::filesystem::path) const LOCALS: [ValType; 9] = [
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

pub(super) fn file<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let layout = Layout::new(linker)?;
    nonnull(0, linker, code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(layout.path)),
        W::If(BlockType::Empty),
    ]);
    native(0, 1, false, false, 2, &layout, linker, code)?;
    code.push(W::Else);
    provider_file(0, 1, linker, code)?;
    code.extend([W::End, W::LocalGet(0)]);
    Ok(LOCALS.to_vec())
}

pub(super) fn provider_file<R: Read + Seek>(
    path: u32,
    attributes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let open = input::call(super::FILES, "newByteChannel", input::CHANNEL_SET, linker)?;
    let close = virtual_call(Builtin::Closeable, "close", "()V", linker)?;
    code.push(W::LocalGet(path));
    for name in ["CREATE_NEW", "WRITE"] {
        let option = linker.object_constant(Builtin::NioPath(Class::StandardOpenOption), name);
        code.extend([
            W::Call(linker.initialize(option.owner)),
            W::GlobalGet(option.index),
        ]);
    }
    if linker.classes.target_release() >= 9 {
        code.push(W::Call(linker.call(
            0,
            &MethodRef {
                class: collections::Class::Set.name().into(),
                name: "of".into(),
                descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;".into(),
            },
            true,
        )?));
    } else {
        let enum_set = input::call(
            Builtin::Collections(collections::Class::EnumSet),
            "of",
            "(Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;",
            linker,
        )?;
        let immutable = input::call(
            Builtin::Collections(collections::Class::Collections),
            "unmodifiableSet",
            "(Ljava/util/Set;)Ljava/util/Set;",
            linker,
        )?;
        code.extend([W::Call(enum_set), W::Call(immutable)]);
    }
    code.extend([W::LocalGet(attributes), W::Call(open), W::Call(close)]);
    Ok(())
}

pub(super) fn temporary_attributes<R: Read + Seek>(
    attributes: u32,
    first: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let index = first + 1;
    let seen_posix = first + 2;
    let attribute = first + 4;
    let value = first + 5;
    let array = linker
        .classes
        .load("[Ljava/nio/file/attribute/FileAttribute;")?;
    let name = virtual_call(
        Builtin::NioPath(Class::FileAttribute),
        "name",
        "()Ljava/lang/String;",
        linker,
    )?;
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    nonnull(attributes, linker, code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(attributes),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(attributes),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(attribute),
    ]);
    nonnull(attribute, linker, code);
    code.extend([W::LocalGet(attribute), W::Call(name), W::LocalSet(value)]);
    nonnull(value, linker, code);
    code.extend([
        W::LocalGet(value),
        W::Call(concat::word("posix:permissions", linker)),
        W::Call(equals),
        W::LocalTee(seen_posix),
        W::BrIf(1),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(in crate::wasm::bytecode::filesystem::path) fn native<R: Read + Seek>(
    path: u32,
    attributes: u32,
    directory: bool,
    temporary: bool,
    first: u32,
    layout: &Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let mode = first;
    let index = first + 1;
    let seen_posix = first + 2;
    let status = first + 3;
    let attribute = first + 4;
    let value = first + 5;
    let iterator = first + 6;
    let element = first + 7;
    let failure = first + 8;
    let kind = Builtin::NioPath(Class::FileAttribute);
    let name = virtual_call(kind, "name", "()Ljava/lang/String;", linker)?;
    let read_value = virtual_call(kind, "value", "()Ljava/lang/Object;", linker)?;
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let set = linker
        .classes
        .load_builtin(Builtin::Collections(collections::Class::Set));
    let array = linker
        .classes
        .load("[Ljava/nio/file/attribute/FileAttribute;")?;
    let default_mode = match (temporary, directory) {
        (true, true) => 0o700,
        (true, false) => 0o600,
        (false, true) => 0o777,
        (false, false) => crate::wasm::archive_runtime::filesystem::temporary::DEFAULT_FILE_MODE,
    };

    nonnull(attributes, linker, code);
    code.extend([
        W::I32Const(default_mode),
        W::LocalSet(mode),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(attributes),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(attributes),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(attribute),
    ]);
    nonnull(attribute, linker, code);
    code.extend([W::LocalGet(attribute), W::Call(name), W::LocalSet(value)]);
    nonnull(value, linker, code);
    code.extend([
        W::LocalGet(value),
        W::Call(concat::word("posix:permissions", linker)),
        W::Call(equals),
        W::LocalGet(value),
        W::Call(concat::word("unix:permissions", linker)),
        W::Call(equals),
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word("'", linker)),
        W::LocalGet(attribute),
        W::Call(name),
        W::LocalSet(value),
    ]);
    concat::object_string(value, linker, code)?;
    code.extend([
        W::Call(concat::word("' not supported as initial attribute", linker)),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(value),
    ]);
    let unsupported = linker.exception(Builtin::UnsupportedOperationException);
    exceptions::throw_new_with_message(unsupported, W::LocalGet(value), code);
    code.extend([
        W::End,
        W::LocalGet(attribute),
        W::Call(read_value),
        W::LocalSet(value),
        W::LocalGet(value),
    ]);
    linker.checked_cast(set, value, code);
    code.push(W::LocalSet(value));
    nonnull(value, linker, code);
    attributes::permissions_mask(value, iterator, element, mode, linker, code)?;
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    layout.path_units(path, code);
    code.push(W::I32Const(i32::from(directory)));
    code.push(W::LocalGet(mode));
    if temporary {
        code.extend([
            W::I32Const(default_mode),
            W::LocalGet(seen_posix),
            W::Select,
        ]);
    }
    code.extend([
        W::Call(linker.import(Import::NioCreateEntry)),
        W::LocalSet(status),
    ]);
    directory::path_errors(layout, path, status, failure, linker, code)
}
