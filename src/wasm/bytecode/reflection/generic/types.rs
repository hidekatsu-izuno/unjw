//! Reflective implementations of the Java Type interfaces.

mod annotated;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, MethodRef, PUBLIC};
use crate::wasm::bytecode::{
    Body,
    annotation::declarations::{self, Method as AnnotationMethod},
    arrays::Helper as ArrayHelper,
    classes::OBJECT,
    documents::{field, nonnull, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
    streams,
};

use super::{Annotated as AnnotatedQuery, Query};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    Type,
    Parameterized,
    Wildcard,
    Array,
    Variable,
    ParameterizedImpl,
    WildcardImpl,
    ArrayImpl,
    VariableImpl,
    Annotated,
    AnnotatedArray,
    AnnotatedParameterized,
    AnnotatedWildcard,
    AnnotatedVariable,
    AnnotatedImpl,
    AnnotatedArrayImpl,
    AnnotatedParameterizedImpl,
    AnnotatedWildcardImpl,
    AnnotatedVariableImpl,
    FormatError,
    MissingType,
    MalformedParameterized,
}

use Class::*;

const DISPLAY: u32 = 0;
const RAW: u32 = 1;
const OWNER: u32 = 2;
const ARGUMENTS: u32 = 3;
const UPPER: u32 = 1;
const LOWER: u32 = 2;
const COMPONENT: u32 = 1;
const DECLARATION: u32 = 1;
const VARIABLE: u32 = 2;
const ANNOTATED_TYPE: u32 = 0;
const TYPE_ANNOTATIONS: u32 = 1;
const ANNOTATED_OWNER: u32 = 2;
const ANNOTATED_CHILDREN: u32 = 3;
const ANNOTATED_LOWER: u32 = 4;

impl Class {
    pub const ALL: &[Self] = &[
        Type,
        Parameterized,
        Wildcard,
        Array,
        Variable,
        ParameterizedImpl,
        WildcardImpl,
        ArrayImpl,
        VariableImpl,
        Annotated,
        AnnotatedArray,
        AnnotatedParameterized,
        AnnotatedWildcard,
        AnnotatedVariable,
        AnnotatedImpl,
        AnnotatedArrayImpl,
        AnnotatedParameterizedImpl,
        AnnotatedWildcardImpl,
        AnnotatedVariableImpl,
        FormatError,
        MissingType,
        MalformedParameterized,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Type => "java/lang/reflect/Type",
            Parameterized => "java/lang/reflect/ParameterizedType",
            Wildcard => "java/lang/reflect/WildcardType",
            Array => "java/lang/reflect/GenericArrayType",
            Variable => "java/lang/reflect/TypeVariable",
            ParameterizedImpl => "sun/reflect/generics/reflectiveObjects/ParameterizedTypeImpl",
            WildcardImpl => "sun/reflect/generics/reflectiveObjects/WildcardTypeImpl",
            ArrayImpl => "sun/reflect/generics/reflectiveObjects/GenericArrayTypeImpl",
            VariableImpl => "sun/reflect/generics/reflectiveObjects/TypeVariableImpl",
            Annotated => "java/lang/reflect/AnnotatedType",
            AnnotatedArray => "java/lang/reflect/AnnotatedArrayType",
            AnnotatedParameterized => "java/lang/reflect/AnnotatedParameterizedType",
            AnnotatedWildcard => "java/lang/reflect/AnnotatedWildcardType",
            AnnotatedVariable => "java/lang/reflect/AnnotatedTypeVariable",
            AnnotatedImpl => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeBaseImpl",
            AnnotatedArrayImpl => {
                "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedArrayTypeImpl"
            }
            AnnotatedParameterizedImpl => {
                "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedParameterizedTypeImpl"
            }
            AnnotatedWildcardImpl => {
                "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedWildcardTypeImpl"
            }
            AnnotatedVariableImpl => {
                "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeVariableImpl"
            }
            FormatError => "java/lang/reflect/GenericSignatureFormatError",
            MissingType => "java/lang/TypeNotPresentException",
            MalformedParameterized => "java/lang/reflect/MalformedParameterizedTypeException",
        }
    }

    pub fn is_interface(self) -> bool {
        matches!(
            self,
            Type | Parameterized
                | Wildcard
                | Array
                | Variable
                | Annotated
                | AnnotatedArray
                | AnnotatedParameterized
                | AnnotatedWildcard
                | AnnotatedVariable
        )
    }

    pub fn parent(self) -> Builtin {
        match self {
            FormatError => Builtin::ClassFormatError,
            MissingType | MalformedParameterized => Builtin::RuntimeException,
            AnnotatedArrayImpl
            | AnnotatedParameterizedImpl
            | AnnotatedWildcardImpl
            | AnnotatedVariableImpl => Builtin::Generic(AnnotatedImpl),
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> Vec<Builtin> {
        match self {
            Parameterized | Wildcard | Array => vec![Builtin::Generic(Type)],
            Variable => vec![
                Builtin::Generic(Type),
                Builtin::Annotation(crate::wasm::bytecode::annotation::Class::AnnotatedElement),
            ],
            ParameterizedImpl => vec![Builtin::Generic(Parameterized)],
            WildcardImpl => vec![Builtin::Generic(Wildcard)],
            ArrayImpl => vec![Builtin::Generic(Array)],
            VariableImpl => vec![Builtin::Generic(Variable)],
            Annotated => vec![Builtin::Annotation(
                crate::wasm::bytecode::annotation::Class::AnnotatedElement,
            )],
            AnnotatedArray
            | AnnotatedParameterized
            | AnnotatedWildcard
            | AnnotatedVariable
            | AnnotatedImpl => vec![Builtin::Generic(Annotated)],
            AnnotatedArrayImpl => vec![Builtin::Generic(AnnotatedArray)],
            AnnotatedParameterizedImpl => vec![Builtin::Generic(AnnotatedParameterized)],
            AnnotatedWildcardImpl => vec![Builtin::Generic(AnnotatedWildcard)],
            AnnotatedVariableImpl => vec![Builtin::Generic(AnnotatedVariable)],
            _ => Vec::new(),
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            ParameterizedImpl => &[PAYLOAD; 4],
            WildcardImpl => &[PAYLOAD; 3],
            ArrayImpl => &[PAYLOAD; 2],
            VariableImpl => &[PAYLOAD, PAYLOAD, ValType::I32],
            AnnotatedImpl => &[PAYLOAD; 3],
            AnnotatedArrayImpl | AnnotatedParameterizedImpl => &[PAYLOAD],
            AnnotatedWildcardImpl => &[PAYLOAD; 2],
            MissingType => &[PAYLOAD],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    DefaultName,
    Field(u32, bool),
    Bounds,
    AnnotatedBounds,
    Equals,
    Hash,
    AnnotatedEquals,
    AnnotatedHash,
    AnnotatedString,
    MissingName,
    AnnotatedOwner(bool),
    AbstractOwner,
    Annotation(AnnotationMethod),
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (Type, "getTypeName", "()Ljava/lang/String;") => Self::DefaultName,
        (Parameterized, "getActualTypeArguments", "()[Ljava/lang/reflect/Type;") => Self::Abstract,
        (Parameterized, "getRawType" | "getOwnerType", "()Ljava/lang/reflect/Type;") => Self::Abstract,
        (Wildcard, "getUpperBounds" | "getLowerBounds", "()[Ljava/lang/reflect/Type;") => Self::Abstract,
        (Array, "getGenericComponentType", "()Ljava/lang/reflect/Type;") => Self::Abstract,
        (Variable, "getName", "()Ljava/lang/String;") => Self::Abstract,
        (Variable, "getBounds", "()[Ljava/lang/reflect/Type;") => Self::Abstract,
        (Variable | AnnotatedVariable, "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Abstract,
        (Variable, "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;") => Self::Abstract,
        (Annotated, "getType", "()Ljava/lang/reflect/Type;") => Self::Abstract,
        (Annotated, "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;") => Self::Abstract,
        (Annotated, "getAnnotations" | "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;") => Self::Abstract,
        (Annotated, "getAnnotatedOwnerType", "()Ljava/lang/reflect/AnnotatedType;") => Self::AnnotatedOwner(false),
        (AnnotatedArray | AnnotatedParameterized | AnnotatedVariable | AnnotatedWildcard, "getAnnotatedOwnerType", "()Ljava/lang/reflect/AnnotatedType;") => Self::AbstractOwner,
        (AnnotatedImpl, "getType", "()Ljava/lang/reflect/Type;") => Self::Field(ANNOTATED_TYPE, false),
        (AnnotatedImpl, "getAnnotatedOwnerType", "()Ljava/lang/reflect/AnnotatedType;") => Self::AnnotatedOwner(true),
        (AnnotatedArray, "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;") => Self::Abstract,
        (AnnotatedArrayImpl, "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;") => Self::Field(ANNOTATED_CHILDREN, false),
        (AnnotatedParameterized, "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Abstract,
        (AnnotatedParameterizedImpl, "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Field(ANNOTATED_CHILDREN, true),
        (AnnotatedWildcard, "getAnnotatedUpperBounds" | "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Abstract,
        (AnnotatedWildcardImpl, "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Field(ANNOTATED_CHILDREN, true),
        (AnnotatedWildcardImpl, "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;") => Self::Field(ANNOTATED_LOWER, true),
        (ParameterizedImpl, "getActualTypeArguments", "()[Ljava/lang/reflect/Type;") => Self::Field(ARGUMENTS, true),
        (ParameterizedImpl, "getRawType", "()Ljava/lang/reflect/Type;") => Self::Field(RAW, false),
        (ParameterizedImpl, "getOwnerType", "()Ljava/lang/reflect/Type;") => Self::Field(OWNER, false),
        (WildcardImpl, "getUpperBounds", "()[Ljava/lang/reflect/Type;") => Self::Field(UPPER, true),
        (WildcardImpl, "getLowerBounds", "()[Ljava/lang/reflect/Type;") => Self::Field(LOWER, true),
        (ArrayImpl, "getGenericComponentType", "()Ljava/lang/reflect/Type;") => Self::Field(COMPONENT, false),
        (VariableImpl, "getName", "()Ljava/lang/String;") => Self::Field(DISPLAY, false),
        (VariableImpl, "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;") => Self::Field(DECLARATION, false),
        (VariableImpl, "getBounds", "()[Ljava/lang/reflect/Type;") => Self::Bounds,
        (VariableImpl | AnnotatedVariableImpl, "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;") => Self::AnnotatedBounds,
        (ParameterizedImpl | WildcardImpl | ArrayImpl | VariableImpl, "toString", "()Ljava/lang/String;") => Self::Field(DISPLAY, false),
        (ParameterizedImpl | WildcardImpl | ArrayImpl | VariableImpl, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (ParameterizedImpl | WildcardImpl | ArrayImpl | VariableImpl, "hashCode", "()I") => Self::Hash,
        (AnnotatedImpl | AnnotatedArrayImpl | AnnotatedParameterizedImpl | AnnotatedWildcardImpl | AnnotatedVariableImpl, "equals", "(Ljava/lang/Object;)Z") => Self::AnnotatedEquals,
        (AnnotatedImpl | AnnotatedArrayImpl | AnnotatedParameterizedImpl | AnnotatedWildcardImpl, "hashCode", "()I") => Self::AnnotatedHash,
        (AnnotatedImpl | AnnotatedArrayImpl | AnnotatedParameterizedImpl | AnnotatedWildcardImpl, "toString", "()Ljava/lang/String;") => Self::AnnotatedString,
        (MissingType, "typeName", "()Ljava/lang/String;") => Self::MissingName,
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Abstract | Self::AbstractOwner) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(in crate::wasm::bytecode) fn signatures(
        class: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(declarations::ACCESSORS.iter().filter_map(
            move |&(name, descriptor, _)| {
                matches!(class, AnnotatedImpl | VariableImpl).then_some((name, descriptor))
            },
        ))
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor).or_else(|| {
            if !matches!(class, AnnotatedImpl | VariableImpl) {
                return None;
            }
            if name == "isAnnotationPresent" && descriptor == "(Ljava/lang/Class;)Z" {
                Some(Self::Annotation(AnnotationMethod::Present))
            } else {
                AnnotationMethod::accessor(name, descriptor).map(Self::Annotation)
            }
        })
    }

    pub fn since(self) -> u16 {
        match self {
            Self::AnnotatedOwner(_) | Self::AbstractOwner => 9,
            Self::AnnotatedEquals | Self::AnnotatedHash | Self::AnnotatedString => 17,
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        owner: Class,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Abstract | Self::AbstractOwner => code.push(W::Unreachable),
            Self::DefaultName => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(
                    Builtin::Object,
                    "toString",
                    "()Ljava/lang/String;",
                    linker,
                )?),
            ]),
            Self::Field(index, array) => {
                field(class, index, 0, &mut code);
                if array {
                    code.push(W::Call(linker.array_helper(ArrayHelper::Clone)));
                }
            }
            Self::Bounds => {
                field(class, VARIABLE, 0, &mut code);
                code.push(W::Call(linker.generic_query(Query::Bounds)));
            }
            Self::AnnotatedBounds => {
                if owner == VariableImpl {
                    field(class, VARIABLE, 0, &mut code);
                    code.push(W::Call(
                        linker.generic_query(Query::Annotated(AnnotatedQuery::Bounds)),
                    ));
                } else {
                    field(class, ANNOTATED_TYPE, 0, &mut code);
                    code.push(W::Call(virtual_call(
                        Builtin::Generic(Variable),
                        "getAnnotatedBounds",
                        "()[Ljava/lang/reflect/AnnotatedType;",
                        linker,
                    )?));
                }
            }
            Self::Equals => compare(owner, class, linker, &mut code)?,
            Self::Hash => hash(owner, class, linker, &mut code)?,
            Self::AnnotatedEquals => annotated::compare(owner, class, linker, &mut code)?,
            Self::AnnotatedHash => annotated::hash(owner, class, linker, &mut code)?,
            Self::AnnotatedString => {
                locals = annotated::string(owner, class, linker, &mut code)?;
            }
            Self::MissingName => field(
                class,
                crate::wasm::bytecode::exceptions::THROWABLE_FIELDS.len() as u32,
                0,
                &mut code,
            ),
            Self::AnnotatedOwner(true) => field(class, ANNOTATED_OWNER, 0, &mut code),
            Self::AnnotatedOwner(false) => code.push(W::RefNull(NULL_REF)),
            Self::Annotation(method) => {
                if !matches!(method, AnnotationMethod::All { .. }) {
                    nonnull(1, linker, &mut code);
                }
                if owner == VariableImpl {
                    field(class, VARIABLE, 0, &mut code);
                    code.push(W::Call(linker.generic_query(Query::VariableAnnotations)));
                } else {
                    field(class, TYPE_ANNOTATIONS, 0, &mut code);
                }
                locals = method.query_row(linker, &mut code)?;
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

struct Compared {
    index: u32,
    getter: &'static str,
    returns: &'static str,
}

impl Compared {
    fn array(&self) -> bool {
        self.returns.starts_with("()[")
    }

    fn compare_values<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let (class, descriptor) = if self.array() {
            (
                Builtin::Streams(streams::Class::Arrays),
                "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
            )
        } else {
            (Builtin::Objects, "(Ljava/lang/Object;Ljava/lang/Object;)Z")
        };
        code.push(W::Call(static_call(class, "equals", descriptor, linker)?));
        return_false_if_zero(code);
        Ok(())
    }
}

fn parts(owner: Class) -> (Class, &'static [Compared]) {
    const TYPE: &str = "()Ljava/lang/reflect/Type;";
    const TYPES: &str = "()[Ljava/lang/reflect/Type;";
    match owner {
        ParameterizedImpl => (
            Parameterized,
            &[
                Compared {
                    index: RAW,
                    getter: "getRawType",
                    returns: TYPE,
                },
                Compared {
                    index: OWNER,
                    getter: "getOwnerType",
                    returns: TYPE,
                },
                Compared {
                    index: ARGUMENTS,
                    getter: "getActualTypeArguments",
                    returns: TYPES,
                },
            ],
        ),
        ArrayImpl => (
            Array,
            &[Compared {
                index: COMPONENT,
                getter: "getGenericComponentType",
                returns: TYPE,
            }],
        ),
        WildcardImpl => (
            Wildcard,
            &[
                Compared {
                    index: UPPER,
                    getter: "getUpperBounds",
                    returns: TYPES,
                },
                Compared {
                    index: LOWER,
                    getter: "getLowerBounds",
                    returns: TYPES,
                },
            ],
        ),
        VariableImpl => (
            Variable,
            &[
                Compared {
                    index: DISPLAY,
                    getter: "getName",
                    returns: "()Ljava/lang/String;",
                },
                Compared {
                    index: DECLARATION,
                    getter: "getGenericDeclaration",
                    returns: "()Ljava/lang/reflect/GenericDeclaration;",
                },
            ],
        ),
        _ => unreachable!("type implementation"),
    }
}

fn compare<R: Read + Seek>(
    owner: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (interface, parts) = parts(owner);
    code.push(W::LocalGet(1));
    // Type variables are identified by their declaration and name, even
    // when another TypeVariable implementation supplies those values.
    let target = linker.classes.load_builtin(Builtin::Generic(interface));
    linker.type_test(target, code);
    return_false_if_zero(code);
    for part in parts {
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

fn hash<R: Read + Seek>(
    owner: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::I32Const(0));
    for part in parts(owner).1 {
        field(class, part.index, 0, code);
        let (class, descriptor) = if part.array() {
            (
                Builtin::Streams(streams::Class::Arrays),
                "([Ljava/lang/Object;)I",
            )
        } else {
            (Builtin::Objects, "(Ljava/lang/Object;)I")
        };
        code.extend([
            W::Call(static_call(class, "hashCode", descriptor, linker)?),
            W::I32Xor,
        ]);
    }
    Ok(())
}

fn static_call<R: Read + Seek>(
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        OBJECT,
        &MethodRef {
            class: class.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn return_false_if_zero(code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
}
