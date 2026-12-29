//! JSON-P defaults dispatch through the guest interfaces, including custom values.
use super::*;
use crate::wasm::bytecode::{classes::OBJECT, collections::Class as Collection, sam};

pub(super) fn pointer<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let create = linker.call(
        OBJECT,
        &MethodRef {
            class: Class::Json.name().into(),
            name: "createPointer".into(),
            descriptor: "(Ljava/lang/String;)Ljakarta/json/JsonPointer;".into(),
        },
        false,
    )?;
    let get = virtual_call(
        Builtin::Document(Class::Pointer),
        "getValue",
        "(Ljakarta/json/JsonStructure;)Ljakarta/json/JsonValue;",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::Call(create),
        W::LocalGet(0),
        W::Call(get),
    ]);
    Ok(())
}

pub(super) fn string_compare<R: Read + Seek>(
    equals: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = Builtin::Document(Class::String);
    let read = virtual_call(string, "getString", STRING, linker)?;
    if equals {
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
        let ty = linker.classes.load_builtin(string);
        linker.type_test(ty, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(0), W::Call(read)]);
    if equals {
        code.extend([
            W::LocalGet(1),
            W::Call(read),
            W::Call(linker.string_equals()),
        ]);
    } else {
        code.push(W::Call(virtual_call(
            Builtin::String,
            "hashCode",
            "()I",
            linker,
        )?));
    }
    Ok(())
}

// Compare arrays as ordered lists, including when nested in an object.
// Use the immutable view so iterators cannot modify the JSON document.
pub(super) fn list_method<R: Read + Seek>(
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let value = linker.classes.load_builtin(Builtin::Document(Class::Value));
    let view = virtual_call(
        Builtin::Document(Class::Array),
        "getValuesAs",
        "(Ljava/lang/Class;)Ljava/util/List;",
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.class_mirror(value).1),
        W::Call(view),
    ]);
    if !descriptor.starts_with("()") {
        code.push(W::LocalGet(1));
    }
    let owner = if matches!(name, "equals" | "hashCode") {
        Builtin::Object
    } else {
        Builtin::Collections(Collection::List)
    };
    code.push(W::Call(virtual_call(owner, name, descriptor, linker)?));
    Ok(())
}

pub(super) fn values<R: Read + Seek>(
    map: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 2;
    const SIZE: u32 = 3;
    const INDEX: u32 = 4;
    let array = Builtin::Document(Class::Array);
    let list = Builtin::Collections(Collection::ArrayList);
    let ty = linker.builtin_instance(list);
    let init = linker
        .construct(
            ty,
            &MethodRef {
                class: list.name().into(),
                name: "<init>".into(),
                descriptor: "(I)V".into(),
            },
            ty,
            ty,
        )?
        .expect("ArrayList capacity constructor");
    let add = virtual_call(list, "add", "(Ljava/lang/Object;)Z", linker)?;
    let size = virtual_call(array, "size", "()I", linker)?;
    let get = virtual_call(array, "get", "(I)Ljava/lang/Object;", linker)?;
    if map {
        nonnull(1, linker, code);
    }
    code.extend([
        W::StructNewDefault(ty),
        W::LocalTee(RESULT),
        W::LocalGet(0),
        W::Call(size),
        W::LocalTee(SIZE),
        W::Call(init),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(SIZE),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(RESULT),
    ]);
    if map {
        code.push(W::LocalGet(1));
    }
    code.extend([W::LocalGet(0), W::LocalGet(INDEX), W::Call(get)]);
    if map {
        code.push(W::Call(virtual_call(
            Builtin::Sam(sam::FUNCTION),
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?));
    }
    code.extend([
        W::Call(add),
        W::Drop,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(RESULT),
    ]);
    // Parsson returns an immutable list without eagerly casting each value.
    if !map {
        code.push(W::Call(linker.call(
            OBJECT,
            &MethodRef {
                class: "java/util/Collections".into(),
                name: "unmodifiableList".into(),
                descriptor: "(Ljava/util/List;)Ljava/util/List;".into(),
            },
            false,
        )?));
    }
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32])
}
