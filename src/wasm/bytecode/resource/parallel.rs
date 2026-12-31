//! Registration and class-name monitors for parallel-capable class loaders.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{Body, classes::OBJECT, documents};
use crate::wasm::dynamic_class::{MIRROR_KIND, PARALLEL_LOADER_KIND};

use super::{
    Builtin, LOADER_CACHE, LOADER_PARALLEL, Linker, PAYLOAD, class_map_call, ensure_class_map,
    exceptions, loader_method,
};

const LOADING_LOCK: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
const REGISTRATION: &str = "registerAsParallelCapable";

pub(in crate::wasm::bytecode) fn is_registration(method: &MethodRef) -> bool {
    method.name == REGISTRATION && method.descriptor == "()Z"
}

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::LocalGet(0),
        W::Call(linker.object_class_function()),
    ]);
    status(linker, code);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: LOADER_PARALLEL,
    });
}

pub(in crate::wasm::bytecode) fn builtin_kind(class: Option<Builtin>) -> i32 {
    match class {
        Some(
            Builtin::ClassLoader
            | Builtin::SecureClassLoader
            | Builtin::UrlClassLoader
            | Builtin::FactoryUrlClassLoader
            | Builtin::ArchiveClassLoader
            | Builtin::LayerClassLoader
            | Builtin::BootClassLoader
            | Builtin::BootJarUrlClassLoader,
        ) => PARALLEL_LOADER_KIND,
        _ => 0,
    }
}

pub(super) fn status<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let mirror = linker.builtin_instance(Builtin::Class);
    code.extend([
        W::RefCastNonNull(HeapType::Concrete(mirror)),
        W::StructGet {
            struct_type_index: mirror,
            field_index: MIRROR_KIND,
        },
        W::I32Const(PARALLEL_LOADER_KIND),
        W::I32And,
        W::I32Eqz,
        W::I32Eqz,
    ]);
}

pub(in crate::wasm::bytecode) fn register<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
) -> Body {
    let base = linker.classes.load_builtin(Builtin::ClassLoader);
    let mut code = Vec::new();
    if caller == base {
        code.push(W::I32Const(1));
    } else if linker.classes.is_subclass(caller, base) {
        let parent = linker.classes.parent(caller).expect("loader superclass");
        let mirror = linker.builtin_instance(Builtin::Class);
        code.push(W::Call(linker.class_mirror(parent).1));
        status(linker, &mut code);
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::Call(linker.class_mirror(caller).1),
            W::LocalTee(0),
            W::RefCastNonNull(HeapType::Concrete(mirror)),
        ]);
        documents::field(mirror, MIRROR_KIND, 0, &mut code);
        code.extend([
            W::I32Const(PARALLEL_LOADER_KIND),
            W::I32Or,
            W::StructSet {
                struct_type_index: mirror,
                field_index: MIRROR_KIND,
            },
            W::I32Const(1),
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
        code.push(W::End);
        return Body::new([PAYLOAD], code);
    } else {
        let error = if linker.classes.target_release() == 8 {
            Builtin::ClassCastException
        } else {
            Builtin::IllegalCallerException
        };
        code.extend(exceptions::throw_new(linker.exception(error)));
    }
    code.push(W::End);
    Body::new([], code)
}

pub(in crate::wasm::bytecode) fn monitor<R: Read + Seek>(
    class: u32,
    name: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    Ok(vec![
        W::LocalGet(0),
        W::LocalGet(name),
        W::Call(loader_method(
            linker,
            class,
            "getClassLoadingLock",
            LOADING_LOCK,
        )?),
    ])
}

pub(super) fn lock<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MAP: u32 = 2;
    const LOCK: u32 = 3;
    let get = class_map_call(linker, "get", "(Ljava/lang/Object;)Ljava/lang/Object;")?;
    let put = class_map_call(
        linker,
        "putIfAbsent",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    documents::field(class, LOADER_PARALLEL, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    documents::nonnull(1, linker, code);
    ensure_class_map(LOADER_CACHE, MAP, linker, code)?;
    code.extend([
        W::LocalGet(MAP),
        W::LocalGet(1),
        W::Call(get),
        W::LocalTee(LOCK),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(LOCK),
        W::Return,
        W::End,
        W::LocalGet(MAP),
        W::LocalGet(1),
        W::StructNewDefault(OBJECT),
        W::LocalTee(LOCK),
        W::Call(put),
        W::LocalTee(MAP),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(LOCK),
        W::Else,
        W::LocalGet(MAP),
        W::End,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD])
}
