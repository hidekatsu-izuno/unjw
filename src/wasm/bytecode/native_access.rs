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

fn loader_lookup(method: &MethodRef) -> bool {
    method.class == "java/lang/foreign/SymbolLookup"
        && method.name == "loaderLookup"
        && method.descriptor == "()Ljava/lang/foreign/SymbolLookup;"
}

pub(super) fn needs_caller(method: &MethodRef) -> bool {
    is_restricted(method) || loader_lookup(method)
}

// Pass the actual caller mirror as an extra argument to one shared body.
// The thread context loader need not be the caller's defining loader.
pub(super) fn caller_target<R: Read + Seek>(
    owner: u32,
    method: &MethodRef,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Option<u32> {
    let target = if loader_lookup(method) {
        l.native_loader_lookup()
    } else {
        if !matches!(method.name.as_str(), "load" | "loadLibrary")
            || method.descriptor != "(Ljava/lang/String;)V"
        {
            return None;
        }
        let system = match method.class.as_str() {
            "java/lang/System" => true,
            "java/lang/Runtime" => false,
            _ => return None,
        };
        l.native_load(system, method.name == "loadLibrary")
    };
    let caller = l.classes.defining_class(owner);
    c.push(Call(l.class_mirror(caller).1));
    Some(target)
}

fn check<R: Read + Seek>(owner: u32, method: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if l.classes.target_release() < 24 || l.classes.illegal_native_access() == "allow" {
        return Ok(());
    }
    if l.uses_runtime_modules() {
        let caller = l.classes.defining_class(owner);
        c.extend([
            Call(l.class_mirror(caller).1),
            Call(word(method, l)),
            Call(l.check_native_access()),
        ]);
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
        c.extend([Call(l.import(Import::NativeWarning)), Drop]);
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

fn scalar_signature(descriptor: &str) -> Option<(Vec<Primitive>, Primitive)> {
    let (params, ret) = descriptor.strip_prefix('(')?.split_once(')')?;
    let &[result] = ret.as_bytes() else {
        return None;
    };
    if params.contains('V') {
        return None;
    }
    let result = Primitive::of(result)?;
    let types = params
        .bytes()
        .map(Primitive::of)
        .collect::<Option<Vec<_>>>()?;
    Some((types, result))
}

#[cfg(test)]
#[test]
fn scalar_signature_rejects_invalid_descriptors() {
    for invalid in ["()", "(V)I", "(I)II", "(", "(Z)", "([I)V"] {
        assert!(scalar_signature(invalid).is_none());
    }
    assert!(scalar_signature("(JI)V").is_some());
    assert!(scalar_signature("()Z").is_some());
}

pub(super) fn jni<R: Read + Seek>(
    l: &mut Linker<R>,
    method: &MethodRef,
    class: &str,
    access: u16,
    c: &mut Code,
) -> Result<Option<ValType>> {
    let Some((types, result)) = scalar_signature(&method.descriptor) else {
        return Ok(None);
    };
    let Some([short, long]) =
        unjw_native_access::jni_names(class, &method.name, &method.descriptor)
    else {
        return Ok(None);
    };
    let is_static = access & STATIC != 0;
    let argument_count = types.len() as u32;
    let token = argument_count + u32::from(!is_static);
    // Only a successful binding requires native access. A missed lookup must
    // still report UnsatisfiedLinkError even in --illegal-native-access=deny.
    let owner = l.classes.load(class)?;
    c.push(Block(BlockType::Empty));
    for (i, name) in [short, long].iter().enumerate() {
        c.extend([Call(l.class_mirror(owner).1), Call(l.native_loader_id())]);
        text(name, l, c)?;
        c.extend([Call(l.import(Import::NativeFind)), LocalTee(token), I64Eqz]);
        if i == 0 {
            c.push(If(BlockType::Empty));
        } else {
            c.extend([BrIf(1), End]);
        }
    }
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
            array_size: argument_count,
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

// Scope symbol searches to the defining loader without keeping a host-side
// GC root for each loader. Reserve -1 for the bootstrap loader, zero for
// platform lookup and positive values for explicit FFM library handles.
pub(super) fn loader_id<R: Read + Seek>(l: &mut Linker<R>) -> Result<super::Body> {
    use super::{documents, resource::LOADER_NATIVE_ID};
    let loader = l.classes.load_builtin(Builtin::ClassLoader);
    let get = documents::virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        l,
    )?;
    let mut c = vec![
        LocalGet(0),
        Call(get),
        LocalTee(0),
        RefIsNull,
        If(BlockType::Empty),
        I32Const(unjw_native_access::LOADER),
        Return,
        End,
    ];
    documents::field(loader, LOADER_NATIVE_ID, 0, &mut c);
    c.extend([
        LocalTee(1),
        I32Eqz,
        If(BlockType::Empty),
        LocalGet(0),
        RefCastNonNull(wasm_encoder::HeapType::Concrete(loader)),
        Call(l.import(Import::NativeLoader)),
        LocalTee(1),
        I32Eqz,
        If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::OutOfMemoryError),
    ));
    c.extend([
        End,
        LocalGet(0),
        RefCastNonNull(wasm_encoder::HeapType::Concrete(loader)),
        LocalGet(1),
        StructSet {
            struct_type_index: loader,
            field_index: LOADER_NATIVE_ID,
        },
        End,
        LocalGet(1),
        End,
    ]);
    Ok(super::Body::new([ValType::I32], c))
}

// A defined class can belong to a child layer with its own controller.
// Ask the actual Module for its current grant before applying launch policy.
pub(super) fn check_caller<R: Read + Seek>(l: &mut Linker<R>) -> Result<super::Body> {
    use super::{documents::virtual_call, exceptions::PAYLOAD, language};
    let module = Builtin::Language(language::Class::Module);
    let get_module = virtual_call(Builtin::Class, "getModule", "()Ljava/lang/Module;", l)?;
    let allowed = virtual_call(module, "isNativeAccessEnabled", "()Z", l)?;
    let name = virtual_call(module, "getName", "()Ljava/lang/String;", l)?;
    let class_name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", l)?;
    let string = l.runtime_string();
    let chars = l.classes.load("[C")?;
    let mut c = vec![
        LocalGet(0),
        Call(get_module),
        LocalTee(2),
        Call(allowed),
        If(BlockType::Empty),
        Return,
        End,
        LocalGet(2),
        Call(name),
        LocalTee(2),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        Call(word("ALL-UNNAMED", l)),
        Else,
        LocalGet(2),
        End,
    ];
    c.extend(standard::backing(string, chars));
    c.extend([LocalGet(0), Call(class_name)]);
    c.extend(standard::backing(string, chars));
    c.extend(standard::text(1, string, chars));
    c.extend([Call(l.import(Import::NativeWarning)), If(BlockType::Empty)]);
    exceptions::throw_new_with_detail(
        l.exception(Builtin::IllegalCallerException),
        [
            LocalGet(2),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            Call(word("Illegal native access from: unnamed module", l)),
            Else,
            Call(word("Illegal native access from: module ", l)),
            LocalGet(2),
            Call(l.concatenate_strings(2)),
            End,
        ],
        &mut c,
    );
    c.extend([End, End]);
    Ok(super::Body::new([PAYLOAD], c))
}
