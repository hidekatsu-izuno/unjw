//! Live system properties and integration with the launch property table.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::archive_runtime::{Import, system_properties as abi},
};

use super::{
    Value, collections,
    documents::{cast, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    language::environment as env,
    link::{Linker, NULL_REF},
    standard,
};

const PROPERTIES: Builtin = Builtin::Collections(collections::Class::Properties);
const MAP: Builtin = Builtin::Collections(collections::Class::Map);
const UNMODIFIABLE_MAP: Builtin = Builtin::Collections(collections::Class::UnmodifiableMap);
const COLLECTIONS: Builtin = Builtin::Collections(collections::Class::Collections);
const SET: &str = "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const GET_DEFAULT: &str = "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";

pub(super) fn get_all<R: Read + Seek>(
    from: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    lookup(linker, code);
    code.extend([
        W::LocalTee(0),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    fill_snapshot(from, Snapshot::Properties, linker, code)?;
    code.extend([
        W::I32Const(abi::INSTALL),
        W::LocalGet(0),
        W::Call(linker.import(Import::SystemPropertiesMap)),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

pub(super) fn environment<R: Read + Seek>(
    from: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let map = linker.classes.load_builtin(UNMODIFIABLE_MAP);
    let cache = linker.builtin_global("java/lang/System/environment", Value::Ref(map));
    code.extend([W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)]);
    fill_snapshot(from, Snapshot::Environment, linker, code)?;
    let wrap = linker.call(
        from,
        &MethodRef {
            class: COLLECTIONS.name().into(),
            name: "unmodifiableMap".into(),
            descriptor: "(Ljava/util/Map;)Ljava/util/Map;".into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(wrap),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

enum Snapshot {
    Properties,
    Environment,
}

fn fill_snapshot<R: Read + Seek>(
    from: u32,
    kind: Snapshot,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (target, parent, import) = match kind {
        Snapshot::Properties => (PROPERTIES, PROPERTIES, Import::SystemPropertiesSnapshot),
        Snapshot::Environment => (env::MAP, env::PARENT, Import::SystemEnvironmentSnapshot),
    };
    let (map_local, entries, length, index) = (0, 1, 2, 3);
    let map = linker.builtin_instance(target);
    let parent_class = linker.classes.load_builtin(parent);
    let ctor = linker
        .construct(
            from,
            &MethodRef {
                class: parent.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            parent_class,
            map,
        )?
        .expect("snapshot map constructor");
    let chars = linker.classes.load("[C")?;
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let storage = linker.classes.reference_array().expect("reference array");
    let string = linker.runtime_string();
    let put = virtual_call(
        MAP,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    code.extend([
        W::StructNewDefault(map),
        W::LocalTee(map_local),
        W::Call(ctor),
        W::ArrayNewFixed {
            array_type_index: objects,
            array_size: 0,
        },
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::StructNewDefault(string),
    ]);
    if matches!(kind, Snapshot::Properties) {
        code.push(W::I32Const(i32::from(linker.classes.target_release())));
    }
    code.extend([
        W::Call(linker.import(import)),
        W::LocalTee(entries),
        cast(objects),
        W::ArrayLen,
        W::LocalSet(length),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(map_local),
        W::LocalGet(entries),
        cast(storage),
        W::LocalGet(index),
        W::ArrayGet(storage),
        W::LocalGet(entries),
        cast(storage),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(storage),
        W::Call(put),
        W::Drop,
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn replace<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(abi::REPLACE),
        W::LocalGet(0),
        W::Call(linker.import(Import::SystemPropertiesMap)),
        W::Drop,
    ]);
}

pub(super) fn named<R: Read + Seek>(
    setter: Option<bool>,
    default: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let result = if default || setter == Some(false) {
        2
    } else {
        1
    };
    nonnull(0, linker, code);
    code.extend(standard::text(0, string, chars));
    code.extend([W::ArrayLen, W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    code.push(W::End);
    if setter == Some(false) {
        nonnull(1, linker, code);
    }

    lookup(linker, code);
    code.extend([
        W::LocalTee(result),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(result),
        W::LocalGet(0),
    ]);
    if default || setter == Some(false) {
        code.push(W::LocalGet(1));
    }
    let operation = match setter {
        Some(false) => virtual_call(PROPERTIES, "setProperty", SET, linker)?,
        Some(true) => virtual_call(
            MAP,
            "remove",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?,
        None => virtual_call(
            PROPERTIES,
            "getProperty",
            if default { GET_DEFAULT } else { GET },
            linker,
        )?,
    };
    code.push(W::Call(operation));
    if setter.is_some() {
        named_host(setter, chars, string, linker, code);
        code.extend([W::Drop, W::LocalTee(result)]);
        linker.checked_cast(string, result, code);
    }
    code.extend([W::Return, W::End]);

    named_host(setter, chars, string, linker, code);
    code.extend([
        W::LocalTee(result),
        W::RefIsNull,
        W::If(BlockType::Empty),
        if default {
            W::LocalGet(1)
        } else {
            W::RefNull(NULL_REF)
        },
        W::Return,
        W::End,
        W::LocalGet(result),
        W::StructNew(string),
    ]);
    Ok(vec![PAYLOAD])
}

fn named_host<R: Read + Seek>(
    setter: Option<bool>,
    chars: u32,
    string: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(standard::text(0, string, chars));
    let operation = match setter {
        Some(true) => {
            code.push(W::RefNull(wasm_encoder::HeapType::Concrete(chars)));
            Import::SetSystemProperty
        }
        Some(false) => {
            code.extend(standard::text(1, string, chars));
            Import::SetSystemProperty
        }
        None => Import::SystemProperty,
    };
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(operation)),
    ]);
}

fn lookup<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(abi::CURRENT),
        W::RefNull(NULL_REF),
        W::Call(linker.import(Import::SystemPropertiesMap)),
    ]);
}
