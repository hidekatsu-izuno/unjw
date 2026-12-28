use wasm_encoder::HeapType;

use crate::wasm::bytecode::{builder::TextBuilder, concat::word};

use super::super::{ANNOTATED, ANNOTATED_ARRAY, ANNOTATED_TYPES, ANNOTATION_ARRAY};
use super::*;

const TYPE_NAME: &str = "()Ljava/lang/String;";
const TYPE: &str = "()Ljava/lang/reflect/Type;";
const ANNOTATIONS: &str = "()[Ljava/lang/annotation/Annotation;";
const BUILDER: u32 = 1;
const LIST: u32 = 2;
const INDEX: u32 = 3;
const COMPONENT_REF: u32 = 4;

fn shape(owner: Class) -> (Class, &'static [Compared]) {
    match owner {
        AnnotatedArrayImpl => (
            AnnotatedArray,
            &[Compared {
                index: ANNOTATED_CHILDREN,
                getter: "getAnnotatedGenericComponentType",
                returns: ANNOTATED,
            }],
        ),
        AnnotatedParameterizedImpl => (
            AnnotatedParameterized,
            &[Compared {
                index: ANNOTATED_CHILDREN,
                getter: "getAnnotatedActualTypeArguments",
                returns: ANNOTATED_TYPES,
            }],
        ),
        AnnotatedWildcardImpl => (
            AnnotatedWildcard,
            &[
                Compared {
                    index: ANNOTATED_LOWER,
                    getter: "getAnnotatedLowerBounds",
                    returns: ANNOTATED_TYPES,
                },
                Compared {
                    index: ANNOTATED_CHILDREN,
                    getter: "getAnnotatedUpperBounds",
                    returns: ANNOTATED_TYPES,
                },
            ],
        ),
        AnnotatedVariableImpl => (AnnotatedVariable, &[]),
        AnnotatedImpl => (Annotated, &[]),
        _ => unreachable!("annotated type implementation"),
    }
}

const BASE: &[Compared] = &[
    Compared {
        index: ANNOTATED_TYPE,
        getter: "getType",
        returns: TYPE,
    },
    Compared {
        index: TYPE_ANNOTATIONS,
        getter: "getAnnotations",
        returns: ANNOTATIONS,
    },
    Compared {
        index: ANNOTATED_OWNER,
        getter: "getAnnotatedOwnerType",
        returns: ANNOTATED,
    },
];

pub(super) fn compare<R: Read + Seek>(
    owner: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (interface, parts) = shape(owner);
    code.push(W::LocalGet(1));
    let test = linker.classes.load_builtin(Builtin::Generic(interface));
    linker.type_test(test, code);
    return_false_if_zero(code);
    if owner == AnnotatedImpl {
        for specialized in [
            AnnotatedArray,
            AnnotatedParameterized,
            AnnotatedVariable,
            AnnotatedWildcard,
        ] {
            code.push(W::LocalGet(1));
            let test = linker.classes.load_builtin(Builtin::Generic(specialized));
            linker.type_test(test, code);
            code.push(W::I32Eqz);
            return_false_if_zero(code);
        }
    }
    for (interface, part) in BASE
        .iter()
        .map(|part| (Annotated, part))
        .chain(parts.iter().map(|part| (interface, part)))
    {
        field(class, part.index, 0, code);
        code.push(W::LocalGet(1));
        code.push(W::Call(virtual_call(
            Builtin::Generic(interface),
            part.getter,
            part.returns,
            linker,
        )?));
        part.compare_values(linker, code)?;
    }
    code.push(W::I32Const(1));
    Ok(())
}

pub(super) fn hash<R: Read + Seek>(
    owner: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let arrays = Builtin::Streams(streams::Class::Arrays);
    let object_hash = static_call(
        Builtin::Objects,
        "hashCode",
        "(Ljava/lang/Object;)I",
        linker,
    )?;
    let array_hash = static_call(arrays, "hashCode", "([Ljava/lang/Object;)I", linker)?;
    field(class, ANNOTATED_TYPE, 0, code);
    code.push(W::Call(object_hash));
    field(class, TYPE_ANNOTATIONS, 0, code);
    code.extend([W::Call(array_hash), W::I32Xor]);
    field(class, ANNOTATED_OWNER, 0, code);
    // Objects.hash(owner) hashes a one-element array even for a null owner.
    code.extend([W::Call(object_hash), W::I32Const(31), W::I32Add, W::I32Xor]);
    for part in shape(owner).1 {
        field(class, part.index, 0, code);
        code.extend([
            W::Call(if part.array() {
                array_hash
            } else {
                object_hash
            }),
            W::I32Xor,
        ]);
    }
    Ok(())
}

pub(super) fn string<R: Read + Seek>(
    owner: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let builder = TextBuilder::start(BUILDER, linker, code)?;
    if owner == AnnotatedArrayImpl {
        array_string(class, &builder, linker, code)?;
        return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
    }

    let annotations = linker.classes.load(ANNOTATION_ARRAY)?;
    field(class, TYPE_ANNOTATIONS, 0, code);
    code.push(W::LocalSet(LIST));
    join(annotations, ("", " ", " "), &builder, linker, code)?;

    let name = virtual_call(Builtin::Generic(Type), "getTypeName", TYPE_NAME, linker)?;
    match owner {
        AnnotatedParameterizedImpl => {
            let parameterized = linker
                .classes
                .load_builtin(Builtin::Generic(ParameterizedImpl));
            let mut raw_name = Vec::new();
            field(class, ANNOTATED_TYPE, 0, &mut raw_name);
            raw_name.extend([
                W::RefCastNonNull(HeapType::Concrete(parameterized)),
                W::StructGet {
                    struct_type_index: parameterized,
                    field_index: RAW,
                },
                W::Call(name),
            ]);
            builder.append(raw_name, code);
            let array = linker.classes.load(ANNOTATED_ARRAY)?;
            field(class, ANNOTATED_CHILDREN, 0, code);
            code.push(W::LocalSet(LIST));
            join(array, ("<", ", ", ">"), &builder, linker, code)?;
        }
        AnnotatedWildcardImpl => wildcard_string(class, &builder, linker, code)?,
        _ => {
            let mut type_name = Vec::new();
            field(class, ANNOTATED_TYPE, 0, &mut type_name);
            type_name.push(W::Call(name));
            builder.append(type_name, code);
        }
    }
    builder.finish(code);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

fn array_string<R: Read + Seek>(
    class: u32,
    builder: &TextBuilder,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let annotations = linker.classes.load(ANNOTATION_ARRAY)?;
    code.extend([
        W::LocalGet(0),
        W::LocalSet(COMPONENT_REF),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(COMPONENT_REF),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    field(class, TYPE_ANNOTATIONS, COMPONENT_REF, code);
    code.push(W::LocalSet(LIST));
    join(annotations, (" ", " ", ""), builder, linker, code)?;
    builder.append([W::Call(word("[]", linker))], code);
    field(class, ANNOTATED_CHILDREN, COMPONENT_REF, code);
    code.extend([
        W::LocalSet(COMPONENT_REF),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(COMPONENT_REF),
        W::Call(linker.object_to_string()?),
    ]);
    builder.finish(code);
    code.push(W::Call(linker.concatenate_strings(2)));
    Ok(())
}

fn wildcard_string<R: Read + Seek>(
    class: u32,
    builder: &TextBuilder,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load(ANNOTATED_ARRAY)?;
    let annotated = linker.classes.load_builtin(Builtin::Generic(AnnotatedImpl));
    let annotations = linker.classes.load(ANNOTATION_ARRAY)?;
    builder.append([W::Call(word("?", linker))], code);
    field(class, ANNOTATED_LOWER, 0, code);
    code.extend([
        W::LocalTee(LIST),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::If(BlockType::Empty),
    ]);
    join(array, (" super ", " & ", ""), builder, linker, code)?;
    code.push(W::Else);
    field(class, ANNOTATED_CHILDREN, 0, code);
    code.extend([
        W::LocalTee(LIST),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    // An unannotated Object is the implicit upper bound of a wildcard.
    for index in [ANNOTATED_TYPE, TYPE_ANNOTATIONS] {
        code.extend([
            W::LocalGet(LIST),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::I32Const(0),
            W::ArrayGet(array),
            W::RefCastNonNull(HeapType::Concrete(annotated)),
            W::StructGet {
                struct_type_index: annotated,
                field_index: index,
            },
        ]);
        if index == ANNOTATED_TYPE {
            code.extend([W::Call(linker.class_mirror(OBJECT).1), W::RefEq]);
        } else {
            code.extend([
                W::RefCastNonNull(HeapType::Concrete(annotations)),
                W::ArrayLen,
                W::I32Eqz,
            ]);
        }
    }
    code.extend([W::I32And, W::If(BlockType::Empty)]);
    builder.finish(code);
    code.extend([W::Return, W::End, W::End]);
    join(array, (" extends ", " & ", ""), builder, linker, code)?;
    code.push(W::End);
    Ok(())
}

fn join<R: Read + Seek>(
    array: u32,
    (before, separator, after): (&str, &str, &str),
    builder: &TextBuilder,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(LIST),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::If(BlockType::Empty),
    ]);
    if !before.is_empty() {
        builder.append([W::Call(word(before, linker))], code);
    }
    code.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Loop(BlockType::Empty),
    ]);
    builder.append(
        [
            W::LocalGet(LIST),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
            W::Call(linker.object_to_string()?),
        ],
        code,
    );
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(LIST),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::I32LtU,
        W::If(BlockType::Empty),
    ]);
    builder.append([W::Call(word(separator, linker))], code);
    code.extend([W::Br(1), W::End, W::End]);
    if !after.is_empty() {
        builder.append([W::Call(word(after, linker))], code);
    }
    code.push(W::End);
    Ok(())
}
