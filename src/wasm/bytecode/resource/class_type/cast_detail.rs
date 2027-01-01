//! HotSpot checkcast diagnostics, computed only on the failing branch.
use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::{boxing::Primitive, documents::virtual_call, language, resource};

const SOURCE: u32 = 0;
const TARGET: u32 = 1;
const LOADER: u32 = 2;
const LABEL: u32 = 3;
const MODULE: u32 = 4;

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let signature = Signature {
        params: vec![Value::Ref(OBJECT), Value::Ref(mirror)],
        result: Some(Value::Ref(linker.runtime_string())),
    };
    let mut code = vec![
        W::LocalGet(SOURCE),
        W::Call(linker.object_class_function()),
        W::LocalSet(SOURCE),
    ];
    if linker.classes.target_release() == 8 {
        code.extend(field(mirror, SOURCE, NAME));
        code.push(W::Call(concat::word(" cannot be cast to ", linker)));
        code.extend(field(mirror, TARGET, NAME));
        code.extend([W::Call(linker.concatenate_strings(3)), W::End]);
        return Ok((signature, Body::new([], code)));
    }
    code.push(W::Call(concat::word("class ", linker)));
    code.extend(field(mirror, SOURCE, NAME));
    code.push(W::Call(concat::word(" cannot be cast to class ", linker)));
    code.extend(field(mirror, TARGET, NAME));
    code.push(W::Call(concat::word(" (", linker)));
    code.extend(field(mirror, SOURCE, NAME));
    same_module(mirror, linker, &mut code);
    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.push(W::Call(concat::word(" and ", linker)));
    code.extend(field(mirror, TARGET, NAME));
    code.push(W::Call(concat::word(" are in ", linker)));
    code.push(W::Call(linker.concatenate_strings(3)));
    code.push(W::Else);
    code.push(W::Call(concat::word(" is in ", linker)));
    location(mirror, SOURCE, linker, &mut code)?;
    code.push(W::Call(concat::word("; ", linker)));
    code.extend(field(mirror, TARGET, NAME));
    code.push(W::Call(concat::word(" is in ", linker)));
    code.extend([W::Call(linker.concatenate_strings(5)), W::End]);
    location(mirror, TARGET, linker, &mut code)?;
    code.extend([
        W::Call(concat::word(")", linker)),
        W::Call(linker.concatenate_strings(9)),
        W::End,
    ]);
    Ok((signature, Body::new([PAYLOAD; 3], code)))
}

// Only used while formatting a failed cast. A late image can have its own
// module metadata (including image-local numeric IDs). A defining loader
// can own at most one module of a given name, and one unnamed module.
fn same_module<R: Read + Seek>(mirror: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let shared = linker.classes.shared_builtin_state();
    let (left, right, name) = (LOADER, LABEL, MODULE);
    code.extend(field(mirror, SOURCE, resource::lookup::MODULE));
    if shared {
        code.push(W::LocalTee(left));
    }
    code.extend(field(mirror, TARGET, resource::lookup::MODULE));
    if !shared {
        code.push(W::RefEq);
        return;
    }
    let module = linker
        .classes
        .load_builtin(Builtin::Language(language::Class::Module));
    code.extend([
        W::LocalTee(right),
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(left),
        W::RefIsNull,
        W::LocalGet(right),
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    code.extend(field(module, left, language::module::LOADER));
    code.extend(field(module, right, language::module::LOADER));
    code.extend([W::RefEq, W::If(BlockType::Result(ValType::I32))]);
    code.extend(field(module, left, 0));
    code.extend([
        W::LocalTee(name),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    code.extend(field(module, right, 0));
    code.extend([
        W::RefIsNull,
        W::Else,
        W::LocalGet(name),
        W::RefCastNonNull(HeapType::Concrete(linker.runtime_string())),
    ]);
    code.extend(field(module, right, 0));
    code.extend([
        W::Call(linker.string_equals()),
        W::End,
        W::Else,
        W::I32Const(0),
        W::End,
        W::End,
        W::End,
    ]);
}

fn location<R: Read + Seek>(
    mirror: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let module = linker
        .classes
        .load_builtin(Builtin::Language(language::Class::Module));
    code.extend(field(mirror, local, resource::lookup::MODULE));
    code.extend([
        W::LocalTee(MODULE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(field(module, MODULE, 0));
    code.extend([
        W::LocalSet(MODULE),
        W::End,
        W::LocalGet(MODULE),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("unnamed module", linker)),
        W::Else,
        W::Call(concat::word("module ", linker)),
        W::LocalGet(MODULE),
        W::Call(linker.concatenate_strings(2)),
        W::End,
        W::Call(concat::word(" of loader ", linker)),
    ]);
    // Static mirrors store a loader scope, dynamically defined classes a loader object.
    code.push(W::LocalGet(local));
    code.push(W::Call(virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        linker,
    )?));
    code.extend([
        W::LocalTee(LOADER),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("'bootstrap'", linker)),
        W::Else,
    ]);
    loader_label(LOADER, LABEL, linker, code)?;
    code.extend([
        W::End,
        W::Call(linker.concatenate_strings(3)),
    ]);
    Ok(())
}

// The caller handles the bootstrap loader, whose spelling depends on
// the exception. All non-null loaders use the same JDK name and identity.
pub(in crate::wasm::bytecode) fn loader_label<R: Read + Seek>(
    owner: u32,
    label: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    code.extend(field(loader, owner, resource::LOADER_DIAGNOSTIC_NAME));
    code.extend([
        W::LocalTee(label),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(owner),
        W::Call(linker.object_class_function()),
        W::RefCastNonNull(HeapType::Concrete(mirror)),
        W::StructGet {
            struct_type_index: mirror,
            field_index: NAME,
        },
        W::Else,
        W::Call(concat::word("'", linker)),
        W::LocalGet(label),
        W::Call(concat::word("'", linker)),
        W::Call(linker.concatenate_strings(3)),
        W::End,
        W::LocalSet(label),
    ]);
    // Custom loaders can use the same name as a built-in loader.
    for scope in [resource::SYSTEM, resource::PLATFORM] {
        code.extend(field(loader, owner, resource::LOADER_SCOPE));
        code.extend([W::I32Const(i32::from(scope)), W::I32Eq]);
    }
    let identity = linker.call(
        OBJECT,
        &MethodRef {
            class: Builtin::System.name().into(),
            name: "identityHashCode".into(),
            descriptor: "(Ljava/lang/Object;)I".into(),
        },
        false,
    )?;
    let hex = linker.call(
        OBJECT,
        &MethodRef {
            class: Primitive::Int.wrapper().into(),
            name: "toHexString".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )?;
    code.extend([
        W::I32Or,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(label),
        W::Else,
        W::LocalGet(label),
        W::Call(concat::word(" @", linker)),
        W::LocalGet(owner),
        W::Call(identity),
        W::Call(hex),
        W::Call(linker.concatenate_strings(3)),
        W::End,
    ]);
    Ok(())
}
