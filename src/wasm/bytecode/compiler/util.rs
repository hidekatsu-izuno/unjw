//! Element and type utilities supplied by annotation processing environments.
use super::super::{
    collections::Class as Collection,
    documents::{nonnull, throw},
};
use super::*;
use Builtin::{Collections as C, Compiler as Api};
use crate::wasm::bytecode::NIL;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract(bool),
    Null(u16),
    No(u16),
    Unsupported(u16),
    Explicit,
    Empty,
    Lookup(bool),
    Outermost,
    Body,
    Component,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Elements, "getPackageElement", "(Ljava/lang/CharSequence;)Ljavax/lang/model/element/PackageElement;") => Self::Abstract(false),
        (Elements, "getPackageElement", "(Ljavax/lang/model/element/ModuleElement;Ljava/lang/CharSequence;)Ljavax/lang/model/element/PackageElement;") => Self::Null(9),
        (Elements, "getAllPackageElements", "(Ljava/lang/CharSequence;)Ljava/util/Set;") => Self::Lookup(false),
        (Elements, "getTypeElement", "(Ljava/lang/CharSequence;)Ljavax/lang/model/element/TypeElement;") => Self::Abstract(false),
        (Elements, "getTypeElement", "(Ljavax/lang/model/element/ModuleElement;Ljava/lang/CharSequence;)Ljavax/lang/model/element/TypeElement;") => Self::Null(9),
        (Elements, "getAllTypeElements", "(Ljava/lang/CharSequence;)Ljava/util/Set;") => Self::Lookup(true),
        (Elements, "getModuleElement", "(Ljava/lang/CharSequence;)Ljavax/lang/model/element/ModuleElement;") => Self::Null(9),
        (Elements, "getAllModuleElements", "()Ljava/util/Set;") => Self::Empty,
        (Elements, "getElementValuesWithDefaults", "(Ljavax/lang/model/element/AnnotationMirror;)Ljava/util/Map;") => Self::Abstract(false),
        (Elements, "getDocComment", "(Ljavax/lang/model/element/Element;)Ljava/lang/String;") => Self::Abstract(false),
        (Elements, "getDocCommentKind", "(Ljavax/lang/model/element/Element;)Ljavax/lang/model/util/Elements$DocCommentKind;") => Self::Null(23),
        (Elements, "isDeprecated", "(Ljavax/lang/model/element/Element;)Z") => Self::Abstract(false),
        (Elements, "getOrigin", "(Ljavax/lang/model/element/Element;)Ljavax/lang/model/util/Elements$Origin;") => Self::Explicit,
        (Elements, "getOrigin", "(Ljavax/lang/model/AnnotatedConstruct;Ljavax/lang/model/element/AnnotationMirror;)Ljavax/lang/model/util/Elements$Origin;") => Self::Explicit,
        (Elements, "getOrigin", "(Ljavax/lang/model/element/ModuleElement;Ljavax/lang/model/element/ModuleElement$Directive;)Ljavax/lang/model/util/Elements$Origin;") => Self::Explicit,
        (Elements, "isBridge", "(Ljavax/lang/model/element/ExecutableElement;)Z") => Self::No(9),
        (Elements, "getBinaryName", "(Ljavax/lang/model/element/TypeElement;)Ljavax/lang/model/element/Name;") => Self::Abstract(false),
        (Elements, "getPackageOf", "(Ljavax/lang/model/element/Element;)Ljavax/lang/model/element/PackageElement;") => Self::Abstract(false),
        (Elements, "getModuleOf", "(Ljavax/lang/model/element/Element;)Ljavax/lang/model/element/ModuleElement;") => Self::Null(9),
        (Elements, "getAllMembers", "(Ljavax/lang/model/element/TypeElement;)Ljava/util/List;") => Self::Abstract(false),
        (Elements, "getOutermostTypeElement", "(Ljavax/lang/model/element/Element;)Ljavax/lang/model/element/TypeElement;") => Self::Outermost,
        (Elements, "getAllAnnotationMirrors", "(Ljavax/lang/model/element/Element;)Ljava/util/List;") => Self::Abstract(false),
        (Elements, "hides", "(Ljavax/lang/model/element/Element;Ljavax/lang/model/element/Element;)Z") => Self::Abstract(false),
        (Elements, "overrides", "(Ljavax/lang/model/element/ExecutableElement;Ljavax/lang/model/element/ExecutableElement;Ljavax/lang/model/element/TypeElement;)Z") => Self::Abstract(false),
        (Elements, "getConstantExpression", "(Ljava/lang/Object;)Ljava/lang/String;") => Self::Abstract(false),
        (Elements, "printElements", "(Ljava/io/Writer;[Ljavax/lang/model/element/Element;)V") => Self::Abstract(true),
        (Elements, "getName", "(Ljava/lang/CharSequence;)Ljavax/lang/model/element/Name;") => Self::Abstract(false),
        (Elements, "isFunctionalInterface", "(Ljavax/lang/model/element/TypeElement;)Z") => Self::Abstract(false),
        (Elements, "isAutomaticModule", "(Ljavax/lang/model/element/ModuleElement;)Z") => Self::No(17),
        (Elements, "getEnumConstantBody", "(Ljavax/lang/model/element/VariableElement;)Ljavax/lang/model/element/TypeElement;") => Self::Body,
        (Elements, "recordComponentFor", "(Ljavax/lang/model/element/ExecutableElement;)Ljavax/lang/model/element/RecordComponentElement;") => Self::Component,
        (Elements, "isCanonicalConstructor", "(Ljavax/lang/model/element/ExecutableElement;)Z") => Self::No(20),
        (Elements, "isCompactConstructor", "(Ljavax/lang/model/element/ExecutableElement;)Z") => Self::No(20),
        (Elements, "getFileObjectOf", "(Ljavax/lang/model/element/Element;)Ljavax/tools/JavaFileObject;") => Self::Unsupported(18),
        (Types, "asElement", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/element/Element;") => Self::Abstract(false),
        (Types, "isSameType", "(Ljavax/lang/model/type/TypeMirror;Ljavax/lang/model/type/TypeMirror;)Z") => Self::Abstract(false),
        (Types, "isSubtype", "(Ljavax/lang/model/type/TypeMirror;Ljavax/lang/model/type/TypeMirror;)Z") => Self::Abstract(false),
        (Types, "isAssignable", "(Ljavax/lang/model/type/TypeMirror;Ljavax/lang/model/type/TypeMirror;)Z") => Self::Abstract(false),
        (Types, "contains", "(Ljavax/lang/model/type/TypeMirror;Ljavax/lang/model/type/TypeMirror;)Z") => Self::Abstract(false),
        (Types, "isSubsignature", "(Ljavax/lang/model/type/ExecutableType;Ljavax/lang/model/type/ExecutableType;)Z") => Self::Abstract(false),
        (Types, "directSupertypes", "(Ljavax/lang/model/type/TypeMirror;)Ljava/util/List;") => Self::Abstract(false),
        (Types, "erasure", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/TypeMirror;") => Self::Abstract(false),
        (Types, "boxedClass", "(Ljavax/lang/model/type/PrimitiveType;)Ljavax/lang/model/element/TypeElement;") => Self::Abstract(false),
        (Types, "unboxedType", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/PrimitiveType;") => Self::Abstract(false),
        (Types, "capture", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/TypeMirror;") => Self::Abstract(false),
        (Types, "getPrimitiveType", "(Ljavax/lang/model/type/TypeKind;)Ljavax/lang/model/type/PrimitiveType;") => Self::Abstract(false),
        (Types, "getNullType", "()Ljavax/lang/model/type/NullType;") => Self::Abstract(false),
        (Types, "getNoType", "(Ljavax/lang/model/type/TypeKind;)Ljavax/lang/model/type/NoType;") => Self::Abstract(false),
        (Types, "getArrayType", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/ArrayType;") => Self::Abstract(false),
        (Types, "getWildcardType", "(Ljavax/lang/model/type/TypeMirror;Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/WildcardType;") => Self::Abstract(false),
        (Types, "getDeclaredType", "(Ljavax/lang/model/element/TypeElement;[Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/DeclaredType;") => Self::Abstract(true),
        (Types, "getDeclaredType", "(Ljavax/lang/model/type/DeclaredType;Ljavax/lang/model/element/TypeElement;[Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/DeclaredType;") => Self::Abstract(true),
        (Types, "asMemberOf", "(Ljavax/lang/model/type/DeclaredType;Ljavax/lang/model/element/Element;)Ljavax/lang/model/type/TypeMirror;") => Self::Abstract(false),
        (Types, "stripAnnotations", "(Ljavax/lang/model/type/TypeMirror;)Ljavax/lang/model/type/TypeMirror;") => Self::Unsupported(23),
    }
    pub(super) fn since(self) -> u16 {
        match self {
            Self::Abstract(_) => 8,
            Self::Null(n) | Self::No(n) | Self::Unsupported(n) => n,
            Self::Body => 22,
            Self::Component => 16,
            Self::Outermost => 18,
            _ => 9,
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Abstract(varargs) => {
                PUBLIC
                    | ABSTRACT
                    | if varargs {
                        crate::java::classfile::VARARGS
                    } else {
                        0
                    }
            }
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract(_) => code.push(W::Unreachable),
            Self::Null(_) => code.push(NIL),
            Self::No(_) => code.push(W::I32Const(0)),
            Self::Unsupported(_) => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::Explicit => constant(Origin, "EXPLICIT", linker, code),
            Self::Empty => code.push(W::Call(static_call(
                C(Collection::Collections),
                "emptySet",
                "()Ljava/util/Set;",
                linker,
            )?)),
            Self::Lookup(types) => return lookup(types, linker, code),
            Self::Outermost => {
                nonnull(1, linker, code);
                let ty = linker.classes.load_builtin(Api(TypeElement));
                code.extend([W::Loop(BlockType::Empty), W::LocalGet(1)]);
                // TypeElement is an interface implemented by processor model classes.
                linker.type_test(ty, code);
                code.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Api(TypeElement),
                        "getNestingKind",
                        "()Ljavax/lang/model/element/NestingKind;",
                        linker,
                    )?),
                ]);
                constant(NestingKind, "TOP_LEVEL", linker, code);
                code.extend([
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Api(Element),
                        "getEnclosingElement",
                        "()Ljavax/lang/model/element/Element;",
                        linker,
                    )?),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::BrIf(0),
                    W::End,
                    NIL,
                ]);
            }
            Self::Body => {
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Api(Element),
                        "getKind",
                        "()Ljavax/lang/model/element/ElementKind;",
                        linker,
                    )?),
                ]);
                constant(ElementKind, "ENUM_CONSTANT", linker, code);
                code.extend([W::RefEq, W::If(BlockType::Empty)]);
                throw(Builtin::UnsupportedOperationException, linker, code);
                code.push(W::End);
                throw(Builtin::IllegalArgumentException, linker, code);
            }
            Self::Component => {
                nonnull(1, linker, code);
                let iter = task::Iteration::new(linker)?;
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Api(Element),
                        "getEnclosingElement",
                        "()Ljavax/lang/model/element/Element;",
                        linker,
                    )?),
                    W::LocalTee(2),
                    W::Call(virtual_call(
                        Api(Element),
                        "getKind",
                        "()Ljavax/lang/model/element/ElementKind;",
                        linker,
                    )?),
                ]);
                constant(ElementKind, "RECORD", linker, code);
                code.extend([
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Api(Element),
                        "getEnclosedElements",
                        "()Ljava/util/List;",
                        linker,
                    )?),
                    W::Call(static_call(
                        Api(ElementFilter),
                        "recordComponentsIn",
                        "(Ljava/lang/Iterable;)Ljava/util/List;",
                        linker,
                    )?),
                    W::LocalSet(2),
                ]);
                iter.begin(2, 3, code);
                code.extend([
                    W::LocalTee(4),
                    W::Call(virtual_call(
                        Api(RecordComponentElement),
                        "getAccessor",
                        "()Ljavax/lang/model/element/ExecutableElement;",
                        linker,
                    )?),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        linker,
                    )?),
                    W::If(BlockType::Empty),
                    W::LocalGet(4),
                    W::Return,
                    W::End,
                ]);
                iter.finish(code);
                code.extend([W::End, NIL]);
                return Ok(vec![PAYLOAD; 3]);
            }
        }
        Ok(vec![])
    }
}
fn constant<R: Read + Seek>(
    owner: Class,
    name: &'static str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let ty = linker.classes.load_builtin(Api(owner));
    code.extend([
        W::Call(linker.initialize(ty)),
        W::GlobalGet(linker.object_constant(Api(owner), name).index),
    ]);
}
fn lookup<R: Read + Seek>(
    types: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let name = if types {
        "getTypeElement"
    } else {
        "getPackageElement"
    };
    let result = if types {
        "TypeElement"
    } else {
        "PackageElement"
    };
    let one = format!("(Ljava/lang/CharSequence;)Ljavax/lang/model/element/{result};");
    let two = format!(
        "(Ljavax/lang/model/element/ModuleElement;Ljava/lang/CharSequence;)Ljavax/lang/model/element/{result};"
    );
    let util = C(Collection::Collections);
    let set = C(Collection::LinkedHashSet);
    let iter = task::Iteration::new(linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Api(Elements),
            "getAllModuleElements",
            "()Ljava/util/Set;",
            linker,
        )?),
        W::LocalTee(2),
        W::Call(virtual_call(C(Collection::Set), "isEmpty", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(Api(Elements), name, &one, linker)?),
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(static_call(util, "emptySet", "()Ljava/util/Set;", linker)?),
        W::Return,
        W::End,
        W::LocalGet(3),
        W::Call(static_call(
            util,
            "singleton",
            "(Ljava/lang/Object;)Ljava/util/Set;",
            linker,
        )?),
        W::Return,
        W::End,
        W::StructNewDefault(linker.builtin_instance(set)),
        W::LocalTee(3),
        W::Call(file_objects::constructor(set, "()V", OBJECT, linker)?),
    ]);
    iter.begin(2, 4, code);
    code.extend([
        W::LocalSet(5),
        W::LocalGet(0),
        W::LocalGet(5),
        W::LocalGet(1),
        W::Call(virtual_call(Api(Elements), name, &two, linker)?),
        W::LocalTee(5),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(5),
        W::Call(virtual_call(set, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::End,
    ]);
    iter.finish(code);
    code.extend([
        W::LocalGet(3),
        W::Call(static_call(
            util,
            "unmodifiableSet",
            "(Ljava/util/Set;)Ljava/util/Set;",
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD; 4])
}
