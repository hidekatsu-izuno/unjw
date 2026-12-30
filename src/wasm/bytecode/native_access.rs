//! Restricted calls are checked in Java's caller module. A JNI method is
//! checked in its declaring module when resolving its native implementation.
use super::{
    Code,
    boxing::Primitive,
    concat::word,
    exceptions::{self, Builtin},
    link::Linker,
    standard,
};
use crate::{
    java::classfile::{MethodRef, STATIC},
    wasm::archive_runtime::Import,
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction::*, ValType};

pub(super) fn is_restricted(method: &MethodRef) -> bool {
    matches!(
        (method.class.as_str(), method.name.as_str()),
        (
            "java/lang/System" | "java/lang/Runtime",
            "load" | "loadLibrary"
        ) | ("java/lang/foreign/Linker", "downcallHandle" | "upcallStub")
            | ("java/lang/foreign/SymbolLookup", "libraryLookup")
            | ("java/lang/foreign/AddressLayout", "withTargetLayout")
            | ("java/lang/foreign/MemorySegment", "reinterpret")
            | ("java/lang/ModuleLayer$Controller", "enableNativeAccess")
    )
}

pub(super) fn restricted<R: Read + Seek>(
    owner: u32,
    method: &MethodRef,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if is_restricted(method) {
        check(
            owner,
            &format!("{}::{}", method.class.replace('/', "."), method.name),
            l,
            c,
        )?;
    }
    Ok(())
}

fn check<R: Read + Seek>(owner: u32, method: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if l.classes.target_release() < 24 || l.classes.illegal_native_access() == "allow" {
        return Ok(());
    }
    let module = l.classes.module_name(owner);
    if l.classes.module_native_access(module) {
        return Ok(());
    }
    let label = module.unwrap_or("ALL-UNNAMED").to_owned();
    let class = l.classes.name(owner).replace('/', ".");
    if l.classes.illegal_native_access() == "deny" {
        let message = if label == "ALL-UNNAMED" {
            "Illegal native access from: unnamed module".to_owned()
        } else {
            format!("Illegal native access from: module {label}")
        };
        exceptions::throw_new_with_message(
            l.exception(Builtin::IllegalCallerException),
            Call(word(&message, l)),
            c,
        );
    } else {
        for value in [label.as_str(), class.as_str(), method] {
            text(value, l, c)?;
        }
        c.push(Call(l.import(Import::NativeWarning)));
    }
    Ok(())
}

fn text<R: Read + Seek>(s: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(Call(word(s, l)));
    c.extend(standard::backing(l.runtime_string(), l.classes.load("[C")?));
    Ok(())
}

pub(super) fn pack(p: Primitive, c: &mut Code) {
    match p {
        Primitive::Double => c.push(I64ReinterpretF64),
        Primitive::Float => c.extend([I32ReinterpretF32, I64ExtendI32U]),
        Primitive::Long => (),
        _ => c.push(I64ExtendI32S),
    }
}
pub(super) fn unpack(p: Primitive, c: &mut Code) {
    match p {
        Primitive::Double => c.push(F64ReinterpretI64),
        Primitive::Float => c.extend([I32WrapI64, F32ReinterpretI32]),
        Primitive::Long => (),
        Primitive::Void => c.push(Drop),
        _ => c.push(I32WrapI64),
    }
}

pub(super) fn jni<R: Read + Seek>(
    l: &mut Linker<R>,
    method: &MethodRef,
    class: &str,
    access: u16,
    c: &mut Code,
) -> Result<Option<ValType>> {
    let Some((params, ret)) = method
        .descriptor
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
    else {
        return Ok(None);
    };
    let Some(result) = Primitive::of(ret.as_bytes()[0]) else {
        return Ok(None);
    };
    let Some(types) = params
        .bytes()
        .map(Primitive::of)
        .collect::<Option<Vec<_>>>()
    else {
        return Ok(None);
    };
    let Some([short, long]) =
        unjw_native_access::jni_names(class, &method.name, &method.descriptor)
    else {
        return Ok(None);
    };
    let is_static = access & STATIC != 0;
    let token = types.len() as u32 + u32::from(!is_static);
    // Only a successful binding requires native access. A missed lookup must
    // still report UnsatisfiedLinkError even in --illegal-native-access=deny.
    c.push(Block(BlockType::Empty));
    for (i, name) in [short, long].iter().enumerate() {
        c.push(I32Const(unjw_native_access::LOADER));
        text(name, l, c)?;
        c.extend([Call(l.import(Import::NativeFind)), LocalTee(token), I64Eqz]);
        if i == 0 {
            c.push(If(BlockType::Empty));
        } else {
            c.extend([BrIf(1), End]);
        }
    }
    let owner = l.classes.load(class)?;
    check(
        owner,
        &format!("{}::{}", class.replace('/', "."), method.name),
        l,
        c,
    )?;
    c.push(LocalGet(token));
    text(&method.descriptor, l, c)?;
    for (i, p) in types.into_iter().enumerate() {
        c.push(LocalGet(i as u32 + u32::from(!is_static)));
        pack(p, c);
    }
    c.extend([
        ArrayNewFixed {
            array_type_index: l.classes.load("[J")?,
            array_size: params.len() as u32,
        },
        I32Const(l.classes.target_release() as i32),
        I32Const(i32::from(is_static)),
        Call(l.import(Import::NativeInvoke)),
        I32Eqz,
        BrIf(0),
    ]);
    unpack(result, c);
    c.extend([Return, End]);
    Ok(Some(ValType::I64))
}
