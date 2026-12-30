//! Operation signatures and parameter metadata for JMX beans.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        arrays::ARRAY_HEAP,
        boxing::Primitive,
        concat::word,
        documents::{cast, field},
        exceptions::{self, Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
    },
};

pub(super) const CONSTRUCTOR: &str = "(Ljava/lang/String;Ljava/lang/String;[Ljavax/management/MBeanParameterInfo;Ljava/lang/String;I)V";
pub(super) const PARAMETER_CONSTRUCTOR: &str =
    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
pub(super) const GET_SIGNATURE: &str = "()[Ljavax/management/MBeanParameterInfo;";
const PARAMETER_ARRAY: &str = "[Ljavax/management/MBeanParameterInfo;";

const SIGNATURE: u32 = 3;
pub(super) const RETURN_TYPE: u32 = 4;
pub(super) const IMPACT: u32 = 5;
pub(super) const PARAMETER_TYPE: u32 = 3;
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32];
pub(super) const PARAMETER_FIELDS: &[ValType] = &[PAYLOAD];

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    operation: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PARAMETERS: u32 = 3;
    const IMPACT_ARGUMENT: u32 = 5;
    const MESSAGE: u32 = 6;

    let mut locals = Vec::new();
    if operation && linker.classes.target_release() >= 11 {
        let reference = MethodRef {
            class: Builtin::Wrapper(Primitive::Int).name().into(),
            name: "toString".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        };
        let to_string = linker.call(class, &reference, false)?;
        let prefix = word(
            "Argument impact can only be one of ACTION, ACTION_INFO, INFO, or UNKNOWN given value is :",
            linker,
        );
        code.extend([
            W::LocalGet(IMPACT_ARGUMENT),
            W::I32Const(3),
            W::I32GtU,
            W::If(BlockType::Empty),
            W::Call(prefix),
            W::LocalGet(IMPACT_ARGUMENT),
            W::Call(to_string),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(MESSAGE),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::LocalGet(MESSAGE),
            code,
        );
        code.push(W::End);
        locals.push(PAYLOAD);
    }

    let fields = [(0, 1), (1, 2), (RETURN_TYPE, 4), (IMPACT, IMPACT_ARGUMENT)];
    for &(member, local) in &fields[..if operation { 4 } else { 2 }] {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(local),
            W::StructSet {
                struct_type_index: class,
                field_index: member,
            },
        ]);
    }
    code.extend([W::LocalGet(0), cast(class)]);
    nonempty(PARAMETERS, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(PARAMETERS),
        W::Call(linker.object_clone()),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::StructSet {
            struct_type_index: class,
            field_index: SIGNATURE,
        },
    ]);
    Ok(locals)
}

pub(super) fn signature<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const STORED: u32 = 1;
    let parameters = linker.classes.load(PARAMETER_ARRAY)?;
    field(class, SIGNATURE, 0, code);
    code.push(W::LocalSet(STORED));
    nonempty(STORED, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(STORED),
        W::Call(linker.object_clone()),
        W::Else,
    ]);
    super::EmptyArray::Parameters.emit(parameters, linker, code);
    code.push(W::End);
    Ok(vec![PAYLOAD])
}

fn nonempty(local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(local),
        W::RefCastNonNull(ARRAY_HEAP),
        W::ArrayLen,
        W::I32Eqz,
        W::I32Eqz,
        W::End,
    ]);
}

// Both reflection constructors use the erased signature and positional names,
// independent of whether javac emitted a MethodParameters attribute.
pub(super) fn reflect<R: Read + Seek>(
    class: u32,
    operation: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::documents::{nonnull, virtual_call};
    const MEMBER: u32 = 2;
    const TYPES: u32 = 3;
    const PARAMS: u32 = 4;
    const INDEX: u32 = 5;
    const ANNOTATIONS: u32 = 6;
    const PARAMETER: u32 = 7;
    const SCRATCH: u32 = 8;
    let rows = l.classes.load("[[Ljava/lang/annotation/Annotation;")?;
    const TEXT: &str = "()Ljava/lang/String;";
    let owner = if operation {
        Builtin::Method
    } else {
        Builtin::ReflectConstructor
    };
    let types = l.classes.load("[Ljava/lang/Class;")?;
    let params = l.classes.load(PARAMETER_ARRAY)?;
    let param = l.builtin_instance(super::builtin(super::Class::ParameterInfo));
    let name = virtual_call(Builtin::Class, "getName", TEXT, l)?;
    let decimal = l.call(
        class,
        &MethodRef {
            class: Builtin::Wrapper(Primitive::Int).name().into(),
            name: "toString".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )?;
    let set = |field_index| W::StructSet {
        struct_type_index: class,
        field_index,
    };
    if l.classes.target_release() >= 17 {
        let message = if operation {
            r#"Cannot invoke "java.lang.reflect.Method.getName()" because "method" is null"#
        } else {
            r#"Cannot invoke "java.lang.reflect.Constructor.getName()" because "constructor" is null"#
        };
        c.extend([W::LocalGet(MEMBER), W::RefIsNull, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::NullPointerException),
            W::Call(word(message, l)),
            c,
        );
        c.push(W::End);
    } else {
        nonnull(MEMBER, l, c);
    }
    c.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(MEMBER),
        W::Call(virtual_call(owner, "getName", TEXT, l)?),
        set(0),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        set(1),
        W::LocalGet(MEMBER),
        W::Call(virtual_call(
            owner,
            "getParameterTypes",
            "()[Ljava/lang/Class;",
            l,
        )?),
        W::LocalTee(TYPES),
        cast(types),
        W::ArrayLen,
        W::ArrayNewDefault(params),
        W::LocalSet(PARAMS),
        W::LocalGet(MEMBER),
        W::Call(virtual_call(
            owner,
            "getParameterAnnotations",
            "()[[Ljava/lang/annotation/Annotation;",
            l,
        )?),
        W::LocalSet(ANNOTATIONS),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(TYPES),
        cast(types),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(PARAMS),
        cast(params),
        W::LocalGet(INDEX),
        W::Call(word("p", l)),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::Call(decimal),
        W::Call(l.concatenate_strings(2)),
        W::Call(word("", l)),
        W::RefNull(NULL_REF),
        W::LocalGet(TYPES),
        cast(types),
        W::LocalGet(INDEX),
        W::ArrayGet(types),
        W::Call(name),
        W::StructNew(param),
        W::LocalTee(PARAMETER),
        W::ArraySet(params),
        // A local class can omit captured constructor parameters from
        // RuntimeVisibleParameterAnnotations. Throw a Java exception on
        // a missing row before the unchecked Wasm array access.
        W::LocalGet(INDEX),
        W::LocalGet(ANNOTATIONS),
        cast(rows),
        W::ArrayLen,
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::ArrayIndexOutOfBoundsException),
    ));
    c.extend([
        W::End,
        W::LocalGet(ANNOTATIONS),
        cast(rows),
        W::LocalGet(INDEX),
        W::ArrayGet(rows),
    ]);
    super::descriptor::annotations::collect_row(param, PARAMETER, SCRATCH, l, c)?;
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(PARAMS),
        set(SIGNATURE),
    ]);
    if operation {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(MEMBER),
            W::Call(virtual_call(
                owner,
                "getReturnType",
                "()Ljava/lang/Class;",
                l,
            )?),
            W::Call(name),
            set(RETURN_TYPE),
            W::LocalGet(0),
            cast(class),
            W::I32Const(3),
            set(IMPACT),
        ]);
    }
    let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD];
    locals.extend(super::descriptor::annotations::collect(
        class,
        owner,
        &[MEMBER],
        SCRATCH,
        l,
        c,
    )?);
    Ok(locals)
}
