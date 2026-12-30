//! Serialization entry points of sun.reflect.ReflectionFactory.
use crate::java::classfile::{
    ENUM, FINAL, FieldRef, INTERFACE, MethodRef, PRIVATE, PUBLIC, STATIC,
};
use crate::wasm::bytecode::{
    Body, Value,
    arrays::Helper as ArrayHelper,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{Builtin, PAYLOAD, io},
    language::lookup,
    link::{Linker, NULL_REF},
    reflection::{ACCESSIBLE, CLASS_ID},
    resource::{self, serialization::hooks},
};
use anyhow::{Context, Result};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

mod constructors;
mod defaults;
const HANDLE: &str = "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;";
const FINAL_METHOD: u16 = PUBLIC | FINAL;
pub(super) const API: &[(&str, &str, u16)] = &[
    (
        "getReflectionFactory",
        "()Lsun/reflect/ReflectionFactory;",
        PUBLIC | STATIC,
    ),
    (
        "newConstructorForExternalization",
        "(Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
        FINAL_METHOD,
    ),
    (
        "hasStaticInitializerForSerialization",
        "(Ljava/lang/Class;)Z",
        FINAL_METHOD,
    ),
    (
        "newOptionalDataExceptionForSerialization",
        "(Z)Ljava/io/OptionalDataException;",
        FINAL_METHOD,
    ),
    (
        "serialPersistentFields",
        "(Ljava/lang/Class;)[Ljava/io/ObjectStreamField;",
        FINAL_METHOD,
    ),
    (
        "newConstructorForSerialization",
        "(Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
        FINAL_METHOD,
    ),
    (
        "newConstructorForSerialization",
        "(Ljava/lang/Class;Ljava/lang/reflect/Constructor;)Ljava/lang/reflect/Constructor;",
        PUBLIC,
    ),
    ("defaultReadObjectForSerialization", HANDLE, FINAL_METHOD),
    ("defaultWriteObjectForSerialization", HANDLE, FINAL_METHOD),
    ("readObjectForSerialization", HANDLE, FINAL_METHOD),
    ("readObjectNoDataForSerialization", HANDLE, FINAL_METHOD),
    ("writeObjectForSerialization", HANDLE, FINAL_METHOD),
    ("readResolveForSerialization", HANDLE, FINAL_METHOD),
    ("writeReplaceForSerialization", HANDLE, FINAL_METHOD),
];

pub(super) fn since(name: &str) -> u16 {
    if name == "serialPersistentFields" || name.starts_with("default") {
        24
    } else {
        8
    }
}

pub(super) fn emit<R: Read + Seek>(
    name: &str,
    _desc: &str,
    class: u32,
    l: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    if name == "newConstructorForSerialization" {
        return constructors::emit(_desc.contains(";Ljava/lang/reflect/Constructor;"), l, code);
    }
    if name == "getReflectionFactory" {
        let factory = l.builtin_instance(Builtin::Unsupported(super::Class::Factory));
        let cache =
            l.builtin_global("sun/reflect/ReflectionFactory/soleInstance", Value::Ref(factory));
        return Ok(resource::singleton(factory, cache, []));
    }
    let c = &mut code;
    if name == "newOptionalDataExceptionForSerialization" {
        let ty = Builtin::IoException(io::Class::OptionalData);
        let error = l.exception(ty);
        let init = l
            .construct(
                error,
                &MethodRef {
                    class: ty.name().into(),
                    name: "<init>".into(),
                    descriptor: "(Z)V".into(),
                },
                error,
                error,
            )?
            .context("missing OptionalDataException(boolean)")?;
        c.extend([
            W::StructNewDefault(error),
            W::LocalTee(2),
            W::LocalGet(1),
            W::Call(init),
            W::LocalGet(2),
            W::End,
        ]);
        return Ok(Body::new([PAYLOAD], code));
    }

    nonnull(1, l, c);
    let mirror = l.classes.load_builtin(Builtin::Class);
    field(mirror, CLASS_ID, 1, c);
    c.push(W::LocalSet(2));
    let clinit = name == "hasStaticInitializerForSerialization";
    let external = name == "newConstructorForExternalization";
    let base = l.classes.load_builtin(if external {
        Builtin::Document(crate::wasm::bytecode::documents::Class::Externalizable)
    } else {
        Builtin::Serializable
    });
    for owner in 0..l.classes.count() {
        let Some(file) = l.classes.file(owner) else {
            continue;
        };
        let matches = [
            W::LocalGet(2),
            W::I32Const(l.classes.mirror_id(owner)),
            W::I32Eq,
            W::If(BlockType::Empty),
        ];
        if clinit {
            // Reading this bit must not run the initializer itself.
            if file
                .methods
                .iter()
                .any(|m| m.name == "<clinit>" && m.descriptor == "()V")
            {
                c.extend(matches);
                c.extend([W::I32Const(1), W::Return, W::End]);
            }
            continue;
        }
        if !l.classes.is_assignable(owner, base) {
            continue;
        }
        if name.starts_with("default") {
            let externalizable = l.classes.load_builtin(Builtin::Document(
                crate::wasm::bytecode::documents::Class::Externalizable,
            ));
            if file.access & (INTERFACE | ENUM) != 0
                || file.record_components().is_some()
                || l.classes.is_assignable(owner, externalizable)
            {
                continue;
            }
            c.extend(matches);
            defaults::handle(owner, name == "defaultReadObjectForSerialization", l, c)?;
            c.extend([W::Return, W::End]);
            continue;
        }
        if name == "serialPersistentFields" {
            if file.access & (INTERFACE | ENUM) != 0 {
                continue;
            }
            let Some(member) = file.fields.iter().find(|f| {
                f.name == "serialPersistentFields"
                    && f.descriptor == "[Ljava/io/ObjectStreamField;"
                    && f.access & (PRIVATE | STATIC | FINAL) == PRIVATE | STATIC | FINAL
            }) else {
                continue;
            };
            let slot = l.constant_field(
                owner,
                &FieldRef {
                    class: file.name.clone(),
                    name: member.name.clone(),
                    descriptor: member.descriptor.clone(),
                },
                true,
            )?;
            let array = l.classes.load(&member.descriptor)?;
            c.extend(matches);
            // The JDK returns the original empty array and clones nonempty declarations.
            c.extend([
                W::Call(l.initialize(owner)),
                W::GlobalGet(slot.index),
                W::LocalTee(3),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::RefNull(NULL_REF),
                W::Return,
                W::End,
                W::LocalGet(3),
                cast(array),
                W::ArrayLen,
                W::If(BlockType::Empty),
                W::LocalGet(3),
                W::Call(l.array_helper(ArrayHelper::Clone)),
                W::Return,
                W::End,
                W::LocalGet(3),
                W::Return,
                W::End,
            ]);
            continue;
        }
        let target = match name {
            "readResolveForSerialization" => hooks::Kind::ReadResolve.method(owner, l),
            "writeReplaceForSerialization" => hooks::Kind::WriteReplace.method(owner, l),
            _ => {
                let (method, desc) = match name {
                    "readObjectForSerialization" => {
                        ("readObject", "(Ljava/io/ObjectInputStream;)V")
                    }
                    "readObjectNoDataForSerialization" => ("readObjectNoData", "()V"),
                    "writeObjectForSerialization" => {
                        ("writeObject", "(Ljava/io/ObjectOutputStream;)V")
                    }
                    "newConstructorForExternalization" => ("<init>", "()V"),
                    _ => unreachable!(),
                };
                let flags = if external { PUBLIC } else { PRIVATE };
                file.methods
                    .iter()
                    .any(|m| {
                        m.name == method
                            && m.descriptor == desc
                            && m.access & (flags | STATIC) == flags
                    })
                    .then(|| MethodRef {
                        class: file.name.clone(),
                        name: method.into(),
                        descriptor: desc.into(),
                    })
            }
        };
        let Some(target) = target else { continue };
        let Some(declaring) = l.classes.loaded(&target.class) else {
            continue;
        };
        if l.classes.file(declaring).is_none() {
            continue;
        }
        c.extend(matches);
        let member = l.classes.load_builtin(if external {
            Builtin::ReflectConstructor
        } else {
            Builtin::Method
        });
        l.injection_member(declaring, &target, c)?;
        c.extend([
            W::LocalTee(3),
            cast(member),
            W::I32Const(1),
            W::StructSet {
                struct_type_index: member,
                field_index: ACCESSIBLE,
            },
        ]);
        if external {
            c.push(W::LocalGet(3));
        } else {
            lookup::original(class, l, c);
            c.extend([
                W::LocalGet(3),
                W::Call(virtual_call(
                    lookup::BUILTIN,
                    "unreflect",
                    "(Ljava/lang/reflect/Method;)Ljava/lang/invoke/MethodHandle;",
                    l,
                )?),
            ]);
        }
        c.extend([W::Return, W::End]);
    }
    c.extend([
        if clinit {
            W::I32Const(0)
        } else {
            W::RefNull(NULL_REF)
        },
        W::End,
    ]);
    let mut locals = vec![ValType::I32, PAYLOAD];
    if name.starts_with("default") {
        locals.extend([PAYLOAD, ValType::I32]);
    }
    Ok(Body::new(locals, code))
}
