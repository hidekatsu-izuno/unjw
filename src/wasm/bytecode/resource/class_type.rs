//! Type queries on Java class mirrors.

pub(in crate::wasm::bytecode) mod cast_detail;
mod interfaces;
pub(in crate::wasm::bytecode) mod member_classes;
pub(in crate::wasm::bytecode) mod nest;
mod nesting;

pub(in crate::wasm::bytecode) use interfaces::emit as interfaces;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{
        ABSTRACT, ANNOTATION, ENUM, FINAL, INTERFACE, PRIVATE, PROTECTED, PUBLIC, SYNTHETIC,
    },
    wasm::archive_runtime::Import,
};

use super::super::{
    Body, Signature, Value,
    arrays::{ARRAY_HEAP, Helper as ArrayHelper},
    classes::{Classes, OBJECT},
    concat,
    documents::{nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{Linker, NULL_REF},
    reflection::{CLASS_ID, Kind, class_lookup},
};

use super::lookup::{COMPONENT, DEFINING_LOADER, SIMPLE_NAME, SUPERCLASS, load_named};
use Builtin as Class;

pub(in crate::wasm::bytecode) use nesting::{linked_canonical_name, linked_enclosure};

const NAME: u32 = 2;
pub(in crate::wasm::bytecode) const FLAGS: u32 = crate::wasm::dynamic_class::MIRROR_FLAGS;
pub(in crate::wasm::bytecode) const CLASS_KIND: u32 = crate::wasm::dynamic_class::MIRROR_KIND;
pub(in crate::wasm::bytecode) const MODIFIERS: u32 = crate::wasm::dynamic_class::MIRROR_MODIFIERS;
const SIGNERS_OVERRIDE: u32 = 18;
pub(in crate::wasm::bytecode) const ARRAY_ACCESS_MODIFIERS: u16 = PUBLIC | PRIVATE | PROTECTED;
pub(in crate::wasm::bytecode) const ARRAY_MODIFIERS: u16 = ABSTRACT | FINAL;
pub(in crate::wasm::bytecode) const PRIMITIVE_MODIFIERS: u16 = PUBLIC | ARRAY_MODIFIERS;
pub(crate) const RECORD: i32 = crate::wasm::dynamic_class::RECORD_CLASS_KIND;
pub(crate) const SEALED: i32 = crate::wasm::dynamic_class::SEALED_CLASS_KIND;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    AssignableFrom,
    AsSubclass,
    IsInstance,
    Cast,
    IsSynthetic,
    IsInterface,
    IsAnnotation,
    IsAnnotationPresent,
    IsEnum,
    IsRecord,
    IsSealed,
    IsPrimitive,
    IsArray,
    ComponentType(bool),
    ArrayType,
    Superclass,
    GetPackage,
    PackageName,
    DesiredAssertionStatus,
    GetModifiers,
    AccessFlags,
    ToString,
    GenericString,
    TypeName,
    DescriptorString,
    DescribeConstable,
    SimpleName,
    CanonicalName,
    EnclosingClass(bool),
    EnclosingExecutable(Kind),
    IsMemberClass,
    MemberClasses(bool),
    IsLocalClass,
    IsAnonymousClass,
    IsHidden,
    GetNestHost,
    GetNestMembers,
    IsNestmateOf,
    NewInstance,
    ProtectionDomain,
    GetSigners,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Class::Class, "isAssignableFrom", "(Ljava/lang/Class;)Z") => Self::AssignableFrom,
        (Class::Class, "asSubclass", "(Ljava/lang/Class;)Ljava/lang/Class;") => Self::AsSubclass,
        (Class::Class, "isInstance", "(Ljava/lang/Object;)Z") => Self::IsInstance,
        (Class::Class, "cast", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Cast,
        (Class::Class, "isSynthetic", "()Z") => Self::IsSynthetic,
        (Class::Class, "isInterface", "()Z") => Self::IsInterface,
        (Class::Class, "isAnnotation", "()Z") => Self::IsAnnotation,
        (Class::Class, "isAnnotationPresent", "(Ljava/lang/Class;)Z") => Self::IsAnnotationPresent,
        (Class::Class, "isEnum", "()Z") => Self::IsEnum,
        (Class::Class, "isRecord", "()Z") => Self::IsRecord,
        (Class::Class, "isSealed", "()Z") => Self::IsSealed,
        (Class::Class, "isPrimitive", "()Z") => Self::IsPrimitive,
        (Class::Class, "isArray", "()Z") => Self::IsArray,
        (Class::Class, "getComponentType", "()Ljava/lang/Class;") => Self::ComponentType(false),
        (Class::Class, "componentType", "()Ljava/lang/Class;") => Self::ComponentType(true),
        (Class::Class, "arrayType", "()Ljava/lang/Class;") => Self::ArrayType,
        (Class::Class, "getSuperclass", "()Ljava/lang/Class;") => Self::Superclass,
        (Class::Class, "getPackage", "()Ljava/lang/Package;") => Self::GetPackage,
        (Class::Class, "getPackageName", "()Ljava/lang/String;") => Self::PackageName,
        (Class::Class, "desiredAssertionStatus", "()Z") => Self::DesiredAssertionStatus,
        (Class::Class, "accessFlags", "()Ljava/util/Set;") => Self::AccessFlags,
        (Class::Class, "getModifiers", "()I") => Self::GetModifiers,
        (Class::Class, "toString", "()Ljava/lang/String;") => Self::ToString,
        (Class::Class, "toGenericString", "()Ljava/lang/String;") => Self::GenericString,
        (Class::Class, "getTypeName", "()Ljava/lang/String;") => Self::TypeName,
        (Class::Class, "describeConstable", "()Ljava/util/Optional;") => Self::DescribeConstable,
        (Class::Class, "descriptorString", "()Ljava/lang/String;") => Self::DescriptorString,
        (Class::Class, "getSimpleName", "()Ljava/lang/String;") => Self::SimpleName,
        (Class::Class, "getCanonicalName", "()Ljava/lang/String;") => Self::CanonicalName,
        (Class::Class, "getEnclosingClass", "()Ljava/lang/Class;") => Self::EnclosingClass(false),
        (Class::Class, "getDeclaringClass", "()Ljava/lang/Class;") => Self::EnclosingClass(true),
        (Class::Class, "getEnclosingMethod", "()Ljava/lang/reflect/Method;") => Self::EnclosingExecutable(Kind::Method),
        (Class::Class, "getEnclosingConstructor", "()Ljava/lang/reflect/Constructor;") => Self::EnclosingExecutable(Kind::Constructor),
        (Class::Class, "isMemberClass", "()Z") => Self::IsMemberClass,
        (Class::Class, "getDeclaredClasses", "()[Ljava/lang/Class;") => Self::MemberClasses(false),
        (Class::Class, "getClasses", "()[Ljava/lang/Class;") => Self::MemberClasses(true),
        (Class::Class, "isLocalClass", "()Z") => Self::IsLocalClass,
        (Class::Class, "isAnonymousClass", "()Z") => Self::IsAnonymousClass,
        (Class::Class, "isHidden", "()Z") => Self::IsHidden,
        (Class::Class, "getNestHost", "()Ljava/lang/Class;") => Self::GetNestHost,
        (Class::Class, "getNestMembers", "()[Ljava/lang/Class;") => Self::GetNestMembers,
        (Class::Class, "isNestmateOf", "(Ljava/lang/Class;)Z") => Self::IsNestmateOf,
        (Class::Class, "newInstance", "()Ljava/lang/Object;") => Self::NewInstance,
        (Class::Class, "getProtectionDomain", "()Ljava/security/ProtectionDomain;") => Self::ProtectionDomain,
        (Class::Class, "getSigners", "()[Ljava/lang/Object;") => Self::GetSigners,
    }

    pub(super) fn find(class: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn signatures(class: Builtin) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::PackageName => 9,
            Self::IsRecord => 16,
            Self::IsHidden => 15,
            Self::GetNestHost | Self::GetNestMembers | Self::IsNestmateOf => 11,
            Self::IsSealed => 17,
            Self::AccessFlags => 20,
            Self::ComponentType(true)
            | Self::ArrayType
            | Self::DescriptorString
            | Self::DescribeConstable => 12,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::AccessFlags => {
                use super::super::reflection::member::{Flags, Location};
                use crate::wasm::dynamic_class::{
                    ANONYMOUS_CLASS_KIND, LOCAL_CLASS_KIND, MEMBER_CLASS_KIND,
                };
                let flags = Flags::new(linker)?;
                let major = [W::I32Const(i32::from(flags.major))];
                // InnerClasses supplies visibility and static modifiers for nested
                // types. Arrays inherit visibility from their component type.
                code.extend(field(class, 0, CLASS_KIND));
                code.extend([
                    W::I32Const(MEMBER_CLASS_KIND | LOCAL_CLASS_KIND | ANONYMOUS_CLASS_KIND),
                    W::I32And,
                ]);
                code.extend(field(class, 0, COMPONENT));
                code.extend([
                    W::RefIsNull,
                    W::I32Eqz,
                    W::I32Or,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                code.extend(field(class, 0, MODIFIERS));
                flags.select(Location::InnerClass, major.clone(), &mut code);
                code.push(W::Else);
                // Primitives have no classfile. Ordinary classes retain ACC_SUPER.
                code.extend(field(class, 0, MODIFIERS));
                code.extend(field(class, 0, FLAGS));
                code.extend(field(class, 0, CLASS_ID));
                code.extend([W::I32Const(0), W::I32LtS, W::Select]);
                flags.select(Location::Class, major, &mut code);
                code.push(W::End);
                vec![ValType::I32]
            }
            Self::GetModifiers => {
                code.extend(field(class, 0, MODIFIERS));
                Vec::new()
            }
            Self::PackageName => {
                code.extend(field(class, 0, super::lookup::PACKAGE_NAME));
                Vec::new()
            }
            Self::GetPackage => {
                code.extend([W::LocalGet(0), W::Call(linker.class_package())]);
                Vec::new()
            }
            Self::GetNestHost => {
                code.extend([W::LocalGet(0), W::Call(linker.nest_host())]);
                Vec::new()
            }
            Self::GetNestMembers => nest::members(class, linker, &mut code)?,
            Self::IsNestmateOf => {
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(linker.nestmates())]);
                Vec::new()
            }
            Self::AssignableFrom | Self::AsSubclass => {
                let subclass = matches!(self, Self::AsSubclass);
                let (actual, target) = if subclass { (0, 1) } else { (1, 0) };
                nonnull(1, linker, &mut code);
                code.extend([
                    W::LocalGet(actual),
                    W::LocalGet(target),
                    W::Call(linker.class_assignable()),
                ]);
                if subclass {
                    code.extend([W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End]);
                    class_string(class, linker, &mut code);
                    cast_exception(2, linker, &mut code);
                    vec![PAYLOAD]
                } else {
                    Vec::new()
                }
            }
            Self::IsInstance | Self::Cast => {
                let cast = matches!(self, Self::Cast);
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    if cast { W::LocalGet(1) } else { W::I32Const(0) },
                    W::Return,
                    W::End,
                ]);
                code.extend(field(class, 0, CLASS_ID));
                code.extend([
                    W::I32Const(OBJECT as i32),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    if cast { W::LocalGet(1) } else { W::I32Const(1) },
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        linker,
                    )?),
                    W::LocalSet(2),
                ]);
                code.extend([
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::Call(linker.class_assignable()),
                ]);
                if cast {
                    code.extend([W::If(BlockType::Empty), W::LocalGet(1), W::Return, W::End]);
                    code.push(W::Call(concat::word("Cannot cast ", linker)));
                    code.extend(field(class, 2, NAME));
                    code.push(W::Call(concat::word(" to ", linker)));
                    code.extend(field(class, 0, NAME));
                    code.push(W::Call(linker.concatenate_strings(4)));
                    cast_exception(2, linker, &mut code);
                }
                vec![PAYLOAD]
            }
            Self::IsSynthetic => {
                test_class_flag(class, SYNTHETIC, &mut code);
                Vec::new()
            }
            Self::IsInterface | Self::IsAnnotation => {
                let flag = if matches!(self, Self::IsInterface) {
                    INTERFACE
                } else {
                    ANNOTATION
                };
                test_class_flag(class, flag, &mut code);
                Vec::new()
            }
            Self::IsAnnotationPresent => {
                super::super::annotation::presence::emit(class, linker, &mut code)?
            }
            Self::IsEnum => {
                let enum_class = linker.classes.load_builtin(Builtin::Enum);
                let mirror = linker.class_mirror(enum_class).1;
                test_class_flag(class, ENUM, &mut code);
                code.extend(field(class, 0, SUPERCLASS));
                code.extend([W::Call(mirror), W::RefEq, W::I32And]);
                Vec::new()
            }
            Self::IsRecord | Self::IsSealed => {
                let kind = if matches!(self, Self::IsRecord) {
                    RECORD
                } else {
                    SEALED
                };
                code.extend(field(class, 0, CLASS_KIND));
                code.extend([W::I32Const(kind), W::I32And, W::I32Const(kind), W::I32Eq]);
                Vec::new()
            }
            Self::IsArray => {
                code.extend(field(class, 0, COMPONENT));
                code.extend([W::RefIsNull, W::I32Eqz]);
                Vec::new()
            }
            Self::ComponentType(_) => {
                code.extend(field(class, 0, COMPONENT));
                Vec::new()
            }
            Self::Superclass => {
                code.extend(field(class, 0, SUPERCLASS));
                Vec::new()
            }
            Self::ArrayType => {
                code.extend([W::LocalGet(0), W::Call(linker.array_class())]);
                Vec::new()
            }
            Self::IsPrimitive => {
                code.extend(field(class, 0, CLASS_ID));
                code.extend([W::I32Const(0), W::I32LtS]);
                Vec::new()
            }
            Self::DesiredAssertionStatus => super::assertions::desired(class, linker, &mut code)?,
            Self::ToString => {
                class_string(class, linker, &mut code);
                Vec::new()
            }
            Self::GenericString => {
                return super::super::reflection::method_text::class_generic(linker, code);
            }
            Self::TypeName => {
                type_name(class, linker, &mut code);
                vec![PAYLOAD, ValType::I32]
            }
            Self::SimpleName => {
                simple_name(class, linker, &mut code)?;
                vec![PAYLOAD]
            }
            Self::CanonicalName => nesting::canonical_name(class, linker, &mut code)?,
            Self::EnclosingClass(declaring) => {
                nesting::enclosing_class(class, declaring, linker, &mut code)?
            }
            Self::EnclosingExecutable(kind) => {
                code.extend([W::LocalGet(0), W::Call(linker.enclosing_executable(kind))]);
                Vec::new()
            }
            Self::DescriptorString | Self::DescribeConstable => {
                super::super::language::method_type::render::class_descriptor(
                    class, 0, 1, 2, linker, &mut code,
                )?;
                if matches!(self, Self::DescribeConstable) {
                    super::super::class_file::symbols::describe(
                        class, false, 2, linker, &mut code,
                    )?;
                }
                vec![ValType::I32, PAYLOAD]
            }
            Self::IsMemberClass | Self::IsLocalClass | Self::IsAnonymousClass | Self::IsHidden => {
                nesting::test(self, class, linker, &mut code)?;
                Vec::new()
            }
            Self::MemberClasses(public) => {
                member_classes::emit(class, public, linker, &mut code)?;
                Vec::new()
            }
            Self::ProtectionDomain => {
                code.extend(field(
                    class,
                    0,
                    super::super::security_domain::MIRROR_DOMAIN,
                ));
                Vec::new()
            }
            Self::GetSigners => {
                use super::super::security_domain::{Class as Security, MIRROR_DOMAIN};

                code.extend(field(class, 0, SIGNERS_OVERRIDE));
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::RefTestNonNull(ARRAY_HEAP),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Call(linker.array_helper(ArrayHelper::Clone)),
                    W::Else,
                    W::RefNull(NULL_REF),
                    W::End,
                    W::Return,
                    W::End,
                ]);
                let source = virtual_call(
                    Security::ProtectionDomain.builtin(),
                    "getCodeSource",
                    "()Ljava/security/CodeSource;",
                    linker,
                )?;
                let certificates = virtual_call(
                    Security::CodeSource.builtin(),
                    "getCertificates",
                    "()[Ljava/security/cert/Certificate;",
                    linker,
                )?;
                code.extend(field(class, 0, MIRROR_DOMAIN));
                code.extend([
                    W::Call(source),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(1),
                    W::Call(certificates),
                    W::End,
                ]);
                vec![PAYLOAD]
            }
            Self::NewInstance => unreachable!("Class.newInstance requires the Java caller"),
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

/// Distinguish an explicitly cleared signer list from a class's default signers.
pub(super) fn clear_signers(code: &mut Vec<W<'static>>) {
    code.extend([W::I32Const(0), W::RefI31]);
}

pub(super) fn set_signers<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let class = linker.builtin_instance(Builtin::Class);
    nonnull(1, linker, code);
    code.extend(field(class, 1, CLASS_ID));
    code.extend([W::I32Const(0), W::I32GeS]);
    code.extend(field(class, 1, COMPONENT));
    code.extend([
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::LocalGet(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    clear_signers(code);
    code.extend([
        W::Else,
        W::LocalGet(2),
        W::End,
        W::StructSet {
            struct_type_index: class,
            field_index: SIGNERS_OVERRIDE,
        },
        W::End,
    ]);
}

fn simple_name<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::archive_runtime::Import;

    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let read_defined = linker.import(Import::DefinedClassSimpleName);
    let component_name = virtual_call(
        Builtin::Class,
        "getSimpleName",
        "()Ljava/lang/String;",
        linker,
    )?;
    let suffix = concat::word("[]", linker);
    let concat = linker.concatenate_strings(2);
    // Preserve the declaring-class linkage error for hidden members, but
    // avoid pulling class-loader dispatch into closed applications.
    if linker.classes.target_release() >= 17
        && (linker.uses_runtime_modules() || linker.classes.may_define_hidden_member())
    {
        use crate::wasm::dynamic_class::{HIDDEN_CLASS_KIND, MEMBER_CLASS_KIND};
        let declaring = virtual_call(
            Builtin::Class,
            "getDeclaringClass",
            "()Ljava/lang/Class;",
            linker,
        )?;
        code.extend(field(class, 0, CLASS_KIND));
        code.extend([
            W::I32Const(HIDDEN_CLASS_KIND | MEMBER_CLASS_KIND),
            W::I32And,
            W::I32Const(HIDDEN_CLASS_KIND | MEMBER_CLASS_KIND),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(declaring),
            W::Drop,
            W::End,
        ]);
    }
    code.extend(field(class, 0, SIMPLE_NAME));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(class)),
    ]);
    code.extend(field(class, 0, COMPONENT));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    code.extend(field(class, 0, CLASS_ID));
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(read_defined),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::Else,
        W::LocalGet(1),
        W::Call(component_name),
        W::Call(suffix),
        W::Call(concat),
        W::End,
        W::LocalTee(1),
        W::StructSet {
            struct_type_index: class,
            field_index: SIMPLE_NAME,
        },
        W::End,
    ]);
    if linker.classes.target_release() <= 8 {
        code.push(W::LocalGet(1));
        code.extend(field(class, 0, NAME));
        code.extend([W::Call(linker.string_equals()), W::If(BlockType::Empty)]);
        code.extend(field(class, 0, NAME));
        code.extend([W::Return, W::End]);
        code.extend(field(string, 1, 0));
        code.push(W::StructNew(string));
    } else {
        code.push(W::LocalGet(1));
    }
    Ok(())
}

pub(in crate::wasm::bytecode) fn new_instance<R: Read + Seek>(
    class: u32,
    lookup: u32,
    construct: u32,
    linker: &mut Linker<R>,
) -> Result<Body> {
    const CONSTRUCTOR: u32 = 1;
    const CAUSE: u32 = 2;
    const MESSAGE: u32 = 3;
    let mut code = Vec::new();
    nonnull(0, linker, &mut code);
    code.extend(field(class, 0, CLASS_ID));
    code.extend([W::I32Const(class as i32), W::I32Eq, W::If(BlockType::Empty)]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IllegalAccessException),
        W::RefNull(NULL_REF),
        W::Call(concat::word(
            "Can not call newInstance() on the Class for java.lang.Class",
            linker,
        )),
        true,
    ));
    code.extend([W::Throw(TAG), W::End, W::Block(BlockType::Empty)]);
    exceptions::open_catch(&mut code);
    code.extend([
        W::LocalGet(0),
        W::RefNull(NULL_REF),
        W::Call(lookup),
        W::LocalSet(CONSTRUCTOR),
        W::Br(2),
    ]);
    exceptions::close_catch(&mut code);
    rethrow_unless(CAUSE, Builtin::NoSuchMethodException, linker, &mut code);
    code.extend(field(class, 0, NAME));
    code.push(W::LocalSet(MESSAGE));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::InstantiationException),
        W::LocalGet(CAUSE),
        W::LocalGet(MESSAGE),
        true,
    ));
    code.extend([W::Throw(TAG), W::End]);

    exceptions::open_catch(&mut code);
    code.extend([
        W::LocalGet(CONSTRUCTOR),
        W::RefNull(NULL_REF),
        W::Call(construct),
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    rethrow_unless(CAUSE, Builtin::InvocationTargetException, linker, &mut code);
    let cause = virtual_call(
        Builtin::Throwable,
        "getCause",
        "()Ljava/lang/Throwable;",
        linker,
    )?;
    code.extend([W::LocalGet(CAUSE), W::Call(cause), W::Throw(TAG), W::End]);
    Ok(Body::new([PAYLOAD; 3], code))
}

fn rethrow_unless<R: Read + Seek>(
    cause: u32,
    expected: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let heap = HeapType::Concrete(linker.exception(expected));
    code.extend([
        W::LocalTee(cause),
        W::RefTestNonNull(heap),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(cause),
        W::Throw(TAG),
        W::End,
    ]);
}

fn field(class: u32, mirror: u32, field_index: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(mirror),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]
}

fn class_string<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(field(class, 0, CLASS_ID));
    code.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Result(PAYLOAD))]);
    code.extend(field(class, 0, NAME));
    code.push(W::Else);
    test_class_flag(class, INTERFACE, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("interface ", linker)),
        W::Else,
        W::Call(concat::word("class ", linker)),
        W::End,
    ]);
    code.extend(field(class, 0, NAME));
    code.extend([W::Call(linker.concatenate_strings(2)), W::End]);
}

fn test_class_flag(class: u32, flag: u16, code: &mut Vec<W<'static>>) {
    code.extend(field(class, 0, FLAGS));
    code.extend([
        W::I32Const(i32::from(flag)),
        W::I32And,
        W::I32Eqz,
        W::I32Eqz,
    ]);
}

fn cast_exception<R: Read + Seek>(
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalSet(message));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ClassCastException),
        W::RefNull(NULL_REF),
        W::LocalGet(message),
        true,
    ));
    code.push(W::Throw(TAG));
}

/// Collects the linked hierarchy after the final reachability pass.
pub(in crate::wasm::bytecode) fn prepare_assignability<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<class_lookup::Table> {
    let classes = &linker.classes;
    let words = class_lookup::owner_rows(classes.count(), |actual| {
        classes
            .ancestors(actual)
            .skip(1)
            .filter(|&id| id != OBJECT)
            .chain(classes.superinterfaces(actual).iter().copied())
            .collect()
    });
    class_lookup::Table::prepare(words, linker)
}

pub(in crate::wasm::bytecode) fn assignability<R: Read + Seek>(
    classes: &Classes<R>,
    defined: Option<u32>,
    registered: Option<u32>,
    targets: class_lookup::Table,
) -> (Signature, Body) {
    let mirror = classes.loaded(Builtin::Class.name()).expect("class mirror");

    // Compare one component at a time. This also covers arrays whose mirrors
    // were created at runtime, including arrays of primitive arrays.
    let (actual_id, target_id) = (2, 3);
    let mut code = Vec::new();
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    code.extend(field(mirror, 1, COMPONENT));
    code.extend([W::LocalTee(4), W::RefIsNull, W::BrIf(1)]);
    code.extend(field(mirror, 0, COMPONENT));
    code.extend([
        W::LocalTee(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(4),
        W::LocalSet(1),
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(field(mirror, 0, CLASS_ID));
    code.push(W::LocalTee(actual_id));
    code.extend(field(mirror, 1, CLASS_ID));
    code.extend([
        W::LocalTee(target_id),
        W::I32Or,
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(target_id),
        W::I32Const(OBJECT as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    // The host performs the same identity, component, primitive and Object
    // checks. Only unresolved relationships need the cross-image registry.
    // Local 5 is free until the linked hierarchy row is opened.
    if let Some(registered) = registered {
        let heap = HeapType::Concrete(mirror);
        code.extend([
            W::LocalGet(0),
            W::RefCastNonNull(heap),
            W::LocalGet(1),
            W::RefCastNonNull(heap),
            W::Call(registered),
            W::LocalTee(5),
            W::I32Const(0),
            W::I32GeS,
            W::If(BlockType::Empty),
            W::LocalGet(5),
            W::Return,
            W::End,
        ]);
    }
    code.extend(field(mirror, 0, COMPONENT));
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    for builtin in [Builtin::Cloneable, Builtin::Serializable] {
        if let Some(class) = classes.loaded(builtin.name()) {
            code.extend([
                W::LocalGet(target_id),
                W::I32Const(class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::I32Const(1),
                W::Return,
                W::End,
            ]);
        }
    }
    code.extend([W::I32Const(0), W::Return, W::End]);
    let first_defined = crate::wasm::dynamic_class::CLASS_ID_BASE;
    code.extend([
        W::LocalGet(actual_id),
        W::I32Const(first_defined),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    if let Some(defined) = defined {
        code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(defined), W::Return]);
    } else {
        code.push(W::Loop(BlockType::Empty));
        code.extend(field(mirror, 0, SUPERCLASS));
        code.extend([
            W::LocalTee(0),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
        ]);
        code.extend(field(mirror, 0, CLASS_ID));
        code.extend([
            W::LocalTee(actual_id),
            W::I32Const(first_defined),
            W::I32GeS,
            W::BrIf(0),
            W::End,
        ]);
    }
    code.push(W::End);
    let row = class_lookup::Row {
        table: 4,
        start: 5,
        end: 6,
    };
    targets.open_row(actual_id, &row, &mut code);
    row.open_loop(&mut code);
    targets.word(row.table, [W::LocalGet(row.start)], &mut code);
    code.extend([
        W::LocalGet(target_id),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    row.close_loop(&mut code);
    code.extend([W::End, W::I32Const(0), W::End]);
    let signature = Signature {
        params: vec![Value::Ref(mirror), Value::Ref(mirror)],
        result: Some(Value::Int),
    };
    (
        signature,
        Body::new(
            [
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ],
            code,
        ),
    )
}

pub(in crate::wasm::bytecode) fn defined_assignability<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const ID: u32 = 2;
    const INDEX: u32 = 3;
    const LOADER: u32 = 4;
    const NAME: u32 = 5;
    const RESOLVED: u32 = 6;
    const TEMPLATE: u32 = 7;
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let interface = linker.import(Import::DefinedClassInterface);
    let assignable = linker.class_assignable();
    let mut code = field(mirror, 0, CLASS_ID).to_vec();
    code.push(W::LocalSet(ID));
    code.extend(field(mirror, 0, DEFINING_LOADER));
    code.extend([
        W::LocalSet(LOADER),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::LocalSet(TEMPLATE),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ID),
        W::LocalGet(INDEX),
        W::LocalGet(TEMPLATE),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::Call(interface),
        W::LocalTee(NAME),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(NAME),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(NAME),
    ]);
    load_named(NAME, LOADER, RESOLVED, linker, &mut code)?;
    code.extend([
        W::LocalGet(RESOLVED),
        W::LocalGet(1),
        W::Call(assignable),
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(field(mirror, 0, SUPERCLASS));
    code.extend([
        W::LocalTee(RESOLVED),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(RESOLVED),
        W::LocalGet(1),
        W::Call(assignable),
        W::End,
        W::End,
    ]);
    let signature = Signature {
        params: vec![Value::Ref(mirror); 2],
        result: Some(Value::Int),
    };
    Ok((
        signature,
        Body::new(
            [
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            code,
        ),
    ))
}

fn type_name<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    const VALUE: u32 = 1;
    const DIMENSIONS: u32 = 2;
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    code.extend(field(class, 0, COMPONENT));
    code.extend([
        W::LocalTee(VALUE),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(VALUE),
        W::LocalSet(0),
        W::LocalGet(DIMENSIONS),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(DIMENSIONS),
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(field(class, 0, NAME));
    code.extend([
        W::LocalSet(VALUE),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(DIMENSIONS),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(VALUE),
        W::Call(concat::word("[]", linker)),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(VALUE),
        W::LocalGet(DIMENSIONS),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(DIMENSIONS),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(VALUE),
    ]);
}
