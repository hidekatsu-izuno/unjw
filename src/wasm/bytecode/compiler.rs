//! Rust implementations of the Java compiler API.

mod diagnostic;
mod processing;
mod file_objects;
mod forwarding;
use forwarding::{RESOURCE,JAVA,SERVICE,CONTAINS};
mod manager;
mod task;
mod tool;
mod util;
mod visitors;

use manager::{CLASS_LOADER, FILE_OBJECTS, GET_STANDARD_MANAGER, LOCATION, SET_FILE_LOCATION, SET_PATH_LOCATION};
use task::{DOCUMENTATION_TASK, FILE_FOR_OUTPUT, GET_TASK};

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::{
        classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, MethodRef, PROTECTED, PUBLIC, STATIC},
        source_version::NameQuery,
    },
    wasm::archive_runtime::Import,
};

use super::{
    Body,
    classes::OBJECT,
    concat,
    documents::{field, virtual_call},
    enums,
    exceptions::{self, Builtin, PAYLOAD},
    language::Class::RuntimeVersion,
    link::{Linker, NULL_REF},
    standard,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    SourceVersion,
    ElementFilter,
    ElementKindVisitor14,
    ElementKindVisitor6,
    ElementKindVisitor7,
    ElementKindVisitor8,
    ElementKindVisitor9,
    ElementKindVisitorPreview,
    ElementScanner14,
    ElementScanner6,
    ElementScanner7,
    ElementScanner8,
    ElementScanner9,
    ElementScannerPreview,
    TypeKindVisitor14,
    TypeKindVisitor6,
    TypeKindVisitor7,
    TypeKindVisitor8,
    TypeKindVisitor9,
    TypeKindVisitorPreview,
    AbstractAnnotationValueVisitor14,
    AbstractAnnotationValueVisitor6,
    AbstractAnnotationValueVisitor7,
    AbstractAnnotationValueVisitor8,
    AbstractAnnotationValueVisitor9,
    AbstractAnnotationValueVisitorPreview,
    AbstractElementVisitor14,
    AbstractElementVisitor6,
    AbstractElementVisitor7,
    AbstractElementVisitor8,
    AbstractElementVisitor9,
    AbstractElementVisitorPreview,
    AbstractTypeVisitor14,
    AbstractTypeVisitor6,
    AbstractTypeVisitor7,
    AbstractTypeVisitor8,
    AbstractTypeVisitor9,
    AbstractTypeVisitorPreview,
    SimpleAnnotationValueVisitor14,
    SimpleAnnotationValueVisitor6,
    SimpleAnnotationValueVisitor7,
    SimpleAnnotationValueVisitor8,
    SimpleAnnotationValueVisitor9,
    SimpleAnnotationValueVisitorPreview,
    SimpleElementVisitor14,
    SimpleElementVisitor6,
    SimpleElementVisitor7,
    SimpleElementVisitor8,
    SimpleElementVisitor9,
    SimpleElementVisitorPreview,
    SimpleTypeVisitor14,
    SimpleTypeVisitor6,
    SimpleTypeVisitor7,
    SimpleTypeVisitor8,
    SimpleTypeVisitor9,
    SimpleTypeVisitorPreview,
    UnknownEntityException,
    AnnotatedConstruct,
    Element,
    ElementVisitor,
    AnnotationValue,
    AnnotationValueVisitor,
    UnknownElementException,
    UnknownAnnotationValueException,
    AnnotationMirror,
    PackageElement,
    TypeElement,
    VariableElement,
    ExecutableElement,
    TypeParameterElement,
    ModuleElement,
    RecordComponentElement,
    Parameterizable,
    Name,
    QualifiedNameable,
    TypeMirror,
    TypeVisitor,
    MirroredTypeException,
    MirroredTypesException,
    UnknownTypeException,
    PrimitiveType,
    NullType,
    ArrayType,
    DeclaredType,
    ErrorType,
    TypeVariable,
    WildcardType,
    ExecutableType,
    NoType,
    UnionType,
    IntersectionType,
    ReferenceType,
    Elements,
    Types,
    Origin,
    DocCommentKind,
    Directive,
    DirectiveKind,
    DirectiveVisitor,
    ExportsDirective,
    OpensDirective,
    ProvidesDirective,
    RequiresDirective,
    UsesDirective,
    UnknownDirectiveException,
    ElementKind,
    TypeKind,
    DiagnosticKind,
    AbstractProcessor,
    Processor,
    RoundEnvironment,
    ProcessingEnvironment,
    Filer,
    FilerException,
    Messager,
    Completion,
    Completions,
    SimpleCompletion,
    FileObject,
    JavaFileObject,
    JavaFileKind,
    ForwardingFileObject,
    ForwardingJavaFileObject,
    ForwardingJavaFileManager,
    SimpleJavaFileObject,
    SourceFileObject,
    NestingKind,
    Modifier,
    ToolProvider,
    DocumentationTool,
    DocumentationTask,
    DocumentationLocation,
    JavadocTool,
    JavadocTask,
    Tool,
    OptionChecker,
    JavaCompiler,
    JavacTool,
    CompilationTask,
    JavacTask,
    TaskImpl,
    JavaFileManager,
    FileManagerLocation,
    StandardLocation,
    NamedLocation,
    PathFactory,
    Diagnostic,
    DiagnosticListener,
    DiagnosticCollector,
    CompilerDiagnostic,
    StandardJavaFileManager,
    JavacFileManager,
    PathFileObject,
    ArchiveFileObject,
    ModuleFileLocation,
}

use Class::*;

const RELEASES: &[&str] = &[
    "RELEASE_0",
    "RELEASE_1",
    "RELEASE_2",
    "RELEASE_3",
    "RELEASE_4",
    "RELEASE_5",
    "RELEASE_6",
    "RELEASE_7",
    "RELEASE_8",
    "RELEASE_9",
    "RELEASE_10",
    "RELEASE_11",
    "RELEASE_12",
    "RELEASE_13",
    "RELEASE_14",
    "RELEASE_15",
    "RELEASE_16",
    "RELEASE_17",
    "RELEASE_18",
    "RELEASE_19",
    "RELEASE_20",
    "RELEASE_21",
    "RELEASE_22",
    "RELEASE_23",
    "RELEASE_24",
    "RELEASE_25",
];

const ELEMENT_KINDS: &[&str] = &[
    "PACKAGE",
    "ENUM",
    "CLASS",
    "ANNOTATION_TYPE",
    "INTERFACE",
    "ENUM_CONSTANT",
    "FIELD",
    "PARAMETER",
    "LOCAL_VARIABLE",
    "EXCEPTION_PARAMETER",
    "METHOD",
    "CONSTRUCTOR",
    "STATIC_INIT",
    "INSTANCE_INIT",
    "TYPE_PARAMETER",
    "OTHER",
    "RESOURCE_VARIABLE",
    "MODULE",
    "RECORD",
    "RECORD_COMPONENT",
    "BINDING_VARIABLE",
];

const TYPE_KINDS: &[&str] = &[
    "BOOLEAN",
    "BYTE",
    "SHORT",
    "INT",
    "LONG",
    "CHAR",
    "FLOAT",
    "DOUBLE",
    "VOID",
    "NONE",
    "NULL",
    "ARRAY",
    "DECLARED",
    "ERROR",
    "TYPEVAR",
    "WILDCARD",
    "PACKAGE",
    "EXECUTABLE",
    "OTHER",
    "UNION",
    "INTERSECTION",
    "MODULE",
];

const DIAGNOSTIC_KINDS: &[&str] = &["ERROR", "WARNING", "MANDATORY_WARNING", "NOTE", "OTHER"];

impl Class {
    pub const ALL: [Self; 155] = [
        SourceVersion,
        ElementFilter,
        ElementKindVisitor14,
        ElementKindVisitor6,
        ElementKindVisitor7,
        ElementKindVisitor8,
        ElementKindVisitor9,
        ElementKindVisitorPreview,
        ElementScanner14,
        ElementScanner6,
        ElementScanner7,
        ElementScanner8,
        ElementScanner9,
        ElementScannerPreview,
        TypeKindVisitor14,
        TypeKindVisitor6,
        TypeKindVisitor7,
        TypeKindVisitor8,
        TypeKindVisitor9,
        TypeKindVisitorPreview,
        AbstractAnnotationValueVisitor14,
        AbstractAnnotationValueVisitor6,
        AbstractAnnotationValueVisitor7,
        AbstractAnnotationValueVisitor8,
        AbstractAnnotationValueVisitor9,
        AbstractAnnotationValueVisitorPreview,
        AbstractElementVisitor14,
        AbstractElementVisitor6,
        AbstractElementVisitor7,
        AbstractElementVisitor8,
        AbstractElementVisitor9,
        AbstractElementVisitorPreview,
        AbstractTypeVisitor14,
        AbstractTypeVisitor6,
        AbstractTypeVisitor7,
        AbstractTypeVisitor8,
        AbstractTypeVisitor9,
        AbstractTypeVisitorPreview,
        SimpleAnnotationValueVisitor14,
        SimpleAnnotationValueVisitor6,
        SimpleAnnotationValueVisitor7,
        SimpleAnnotationValueVisitor8,
        SimpleAnnotationValueVisitor9,
        SimpleAnnotationValueVisitorPreview,
        SimpleElementVisitor14,
        SimpleElementVisitor6,
        SimpleElementVisitor7,
        SimpleElementVisitor8,
        SimpleElementVisitor9,
        SimpleElementVisitorPreview,
        SimpleTypeVisitor14,
        SimpleTypeVisitor6,
        SimpleTypeVisitor7,
        SimpleTypeVisitor8,
        SimpleTypeVisitor9,
        SimpleTypeVisitorPreview,
        UnknownEntityException,
        AnnotatedConstruct,
        Element,
        ElementVisitor,
        AnnotationValue,
        AnnotationValueVisitor,
        UnknownElementException,
        UnknownAnnotationValueException,
        AnnotationMirror,
        PackageElement,
        TypeElement,
        VariableElement,
        ExecutableElement,
        TypeParameterElement,
        ModuleElement,
        RecordComponentElement,
        Parameterizable,
        Name,
        QualifiedNameable,
        TypeMirror,
        TypeVisitor,
        MirroredTypeException,
        MirroredTypesException,
        UnknownTypeException,
        PrimitiveType,
        NullType,
        ArrayType,
        DeclaredType,
        ErrorType,
        TypeVariable,
        WildcardType,
        ExecutableType,
        NoType,
        UnionType,
        IntersectionType,
        ReferenceType,
        Elements,
        Types,
        Origin,
        DocCommentKind,
        Directive,
        DirectiveKind,
        DirectiveVisitor,
        ExportsDirective,
        OpensDirective,
        ProvidesDirective,
        RequiresDirective,
        UsesDirective,
        UnknownDirectiveException,
        ElementKind,
        TypeKind,
        DiagnosticKind,
        AbstractProcessor,
        Processor,
        RoundEnvironment,
        ProcessingEnvironment,
        Filer,
        FilerException,
        Messager,
        Completion,
        Completions,
        SimpleCompletion,
        FileObject,
        JavaFileObject,
        JavaFileKind,
        ForwardingFileObject,
        ForwardingJavaFileObject,
        ForwardingJavaFileManager,
        SimpleJavaFileObject,
        SourceFileObject,
        NestingKind,
        Modifier,
        ToolProvider,
        DocumentationTool,
        DocumentationTask,
        DocumentationLocation,
        JavadocTool,
        JavadocTask,
        Tool,
        OptionChecker,
        JavaCompiler,
        JavacTool,
        CompilationTask,
        JavacTask,
        TaskImpl,
        JavaFileManager,
        FileManagerLocation,
        StandardLocation,
        NamedLocation,
        PathFactory,
        Diagnostic,
        DiagnosticListener,
        DiagnosticCollector,
        CompilerDiagnostic,
        StandardJavaFileManager,
        JavacFileManager,
        PathFileObject,
        ArchiveFileObject,
        ModuleFileLocation,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AbstractAnnotationValueVisitor14 => {
                "javax/lang/model/util/AbstractAnnotationValueVisitor14"
            }
            AbstractAnnotationValueVisitor6 => {
                "javax/lang/model/util/AbstractAnnotationValueVisitor6"
            }
            AbstractAnnotationValueVisitor7 => {
                "javax/lang/model/util/AbstractAnnotationValueVisitor7"
            }
            AbstractAnnotationValueVisitor8 => {
                "javax/lang/model/util/AbstractAnnotationValueVisitor8"
            }
            AbstractAnnotationValueVisitor9 => {
                "javax/lang/model/util/AbstractAnnotationValueVisitor9"
            }
            AbstractAnnotationValueVisitorPreview => {
                "javax/lang/model/util/AbstractAnnotationValueVisitorPreview"
            }
            AbstractElementVisitor14 => "javax/lang/model/util/AbstractElementVisitor14",
            AbstractElementVisitor6 => "javax/lang/model/util/AbstractElementVisitor6",
            AbstractElementVisitor7 => "javax/lang/model/util/AbstractElementVisitor7",
            AbstractElementVisitor8 => "javax/lang/model/util/AbstractElementVisitor8",
            AbstractElementVisitor9 => "javax/lang/model/util/AbstractElementVisitor9",
            AbstractElementVisitorPreview => "javax/lang/model/util/AbstractElementVisitorPreview",
            AbstractTypeVisitor14 => "javax/lang/model/util/AbstractTypeVisitor14",
            AbstractTypeVisitor6 => "javax/lang/model/util/AbstractTypeVisitor6",
            AbstractTypeVisitor7 => "javax/lang/model/util/AbstractTypeVisitor7",
            AbstractTypeVisitor8 => "javax/lang/model/util/AbstractTypeVisitor8",
            AbstractTypeVisitor9 => "javax/lang/model/util/AbstractTypeVisitor9",
            AbstractTypeVisitorPreview => "javax/lang/model/util/AbstractTypeVisitorPreview",
            SimpleAnnotationValueVisitor14 => {
                "javax/lang/model/util/SimpleAnnotationValueVisitor14"
            }
            SimpleAnnotationValueVisitor6 => "javax/lang/model/util/SimpleAnnotationValueVisitor6",
            SimpleAnnotationValueVisitor7 => "javax/lang/model/util/SimpleAnnotationValueVisitor7",
            SimpleAnnotationValueVisitor8 => "javax/lang/model/util/SimpleAnnotationValueVisitor8",
            SimpleAnnotationValueVisitor9 => "javax/lang/model/util/SimpleAnnotationValueVisitor9",
            SimpleAnnotationValueVisitorPreview => {
                "javax/lang/model/util/SimpleAnnotationValueVisitorPreview"
            }
            SimpleElementVisitor14 => "javax/lang/model/util/SimpleElementVisitor14",
            SimpleElementVisitor6 => "javax/lang/model/util/SimpleElementVisitor6",
            SimpleElementVisitor7 => "javax/lang/model/util/SimpleElementVisitor7",
            SimpleElementVisitor8 => "javax/lang/model/util/SimpleElementVisitor8",
            SimpleElementVisitor9 => "javax/lang/model/util/SimpleElementVisitor9",
            SimpleElementVisitorPreview => "javax/lang/model/util/SimpleElementVisitorPreview",
            SimpleTypeVisitor14 => "javax/lang/model/util/SimpleTypeVisitor14",
            SimpleTypeVisitor6 => "javax/lang/model/util/SimpleTypeVisitor6",
            SimpleTypeVisitor7 => "javax/lang/model/util/SimpleTypeVisitor7",
            SimpleTypeVisitor8 => "javax/lang/model/util/SimpleTypeVisitor8",
            SimpleTypeVisitor9 => "javax/lang/model/util/SimpleTypeVisitor9",
            SimpleTypeVisitorPreview => "javax/lang/model/util/SimpleTypeVisitorPreview",
            UnknownEntityException => "javax/lang/model/UnknownEntityException",
            AnnotatedConstruct => "javax/lang/model/AnnotatedConstruct",
            Element => "javax/lang/model/element/Element",
            ElementVisitor => "javax/lang/model/element/ElementVisitor",
            AnnotationValue => "javax/lang/model/element/AnnotationValue",
            AnnotationValueVisitor => "javax/lang/model/element/AnnotationValueVisitor",
            UnknownElementException => "javax/lang/model/element/UnknownElementException",
            UnknownAnnotationValueException => {
                "javax/lang/model/element/UnknownAnnotationValueException"
            }
            AnnotationMirror => "javax/lang/model/element/AnnotationMirror",
            PackageElement => "javax/lang/model/element/PackageElement",
            TypeElement => "javax/lang/model/element/TypeElement",
            VariableElement => "javax/lang/model/element/VariableElement",
            ExecutableElement => "javax/lang/model/element/ExecutableElement",
            TypeParameterElement => "javax/lang/model/element/TypeParameterElement",
            ModuleElement => "javax/lang/model/element/ModuleElement",
            RecordComponentElement => "javax/lang/model/element/RecordComponentElement",
            Parameterizable => "javax/lang/model/element/Parameterizable",
            Name => "javax/lang/model/element/Name",
            QualifiedNameable => "javax/lang/model/element/QualifiedNameable",
            TypeMirror => "javax/lang/model/type/TypeMirror",
            TypeVisitor => "javax/lang/model/type/TypeVisitor",
            MirroredTypeException => "javax/lang/model/type/MirroredTypeException",
            MirroredTypesException => "javax/lang/model/type/MirroredTypesException",
            UnknownTypeException => "javax/lang/model/type/UnknownTypeException",
            PrimitiveType => "javax/lang/model/type/PrimitiveType",
            NullType => "javax/lang/model/type/NullType",
            ArrayType => "javax/lang/model/type/ArrayType",
            DeclaredType => "javax/lang/model/type/DeclaredType",
            ErrorType => "javax/lang/model/type/ErrorType",
            TypeVariable => "javax/lang/model/type/TypeVariable",
            WildcardType => "javax/lang/model/type/WildcardType",
            ExecutableType => "javax/lang/model/type/ExecutableType",
            NoType => "javax/lang/model/type/NoType",
            UnionType => "javax/lang/model/type/UnionType",
            IntersectionType => "javax/lang/model/type/IntersectionType",
            ReferenceType => "javax/lang/model/type/ReferenceType",
            ElementKindVisitor14 => "javax/lang/model/util/ElementKindVisitor14",
            ElementKindVisitor6 => "javax/lang/model/util/ElementKindVisitor6",
            ElementKindVisitor7 => "javax/lang/model/util/ElementKindVisitor7",
            ElementKindVisitor8 => "javax/lang/model/util/ElementKindVisitor8",
            ElementKindVisitor9 => "javax/lang/model/util/ElementKindVisitor9",
            ElementKindVisitorPreview => "javax/lang/model/util/ElementKindVisitorPreview",
            ElementScanner14 => "javax/lang/model/util/ElementScanner14",
            ElementScanner6 => "javax/lang/model/util/ElementScanner6",
            ElementScanner7 => "javax/lang/model/util/ElementScanner7",
            ElementScanner8 => "javax/lang/model/util/ElementScanner8",
            ElementScanner9 => "javax/lang/model/util/ElementScanner9",
            ElementScannerPreview => "javax/lang/model/util/ElementScannerPreview",
            TypeKindVisitor14 => "javax/lang/model/util/TypeKindVisitor14",
            TypeKindVisitor6 => "javax/lang/model/util/TypeKindVisitor6",
            TypeKindVisitor7 => "javax/lang/model/util/TypeKindVisitor7",
            TypeKindVisitor8 => "javax/lang/model/util/TypeKindVisitor8",
            TypeKindVisitor9 => "javax/lang/model/util/TypeKindVisitor9",
            TypeKindVisitorPreview => "javax/lang/model/util/TypeKindVisitorPreview",
            ElementFilter => "javax/lang/model/util/ElementFilter",
            SourceVersion => "javax/lang/model/SourceVersion",
            Elements => "javax/lang/model/util/Elements",
            Types => "javax/lang/model/util/Types",
            Origin => "javax/lang/model/util/Elements$Origin",
            DocCommentKind => "javax/lang/model/util/Elements$DocCommentKind",
            DirectiveKind => "javax/lang/model/element/ModuleElement$DirectiveKind",
            DirectiveVisitor => "javax/lang/model/element/ModuleElement$DirectiveVisitor",
            ExportsDirective => "javax/lang/model/element/ModuleElement$ExportsDirective",
            OpensDirective => "javax/lang/model/element/ModuleElement$OpensDirective",
            ProvidesDirective => "javax/lang/model/element/ModuleElement$ProvidesDirective",
            RequiresDirective => "javax/lang/model/element/ModuleElement$RequiresDirective",
            UsesDirective => "javax/lang/model/element/ModuleElement$UsesDirective",
            UnknownDirectiveException => "javax/lang/model/element/UnknownDirectiveException",
            Directive => "javax/lang/model/element/ModuleElement$Directive",
            ElementKind => "javax/lang/model/element/ElementKind",
            TypeKind => "javax/lang/model/type/TypeKind",
            DiagnosticKind => "javax/tools/Diagnostic$Kind",
            AbstractProcessor => "javax/annotation/processing/AbstractProcessor",
            Processor => "javax/annotation/processing/Processor",
            RoundEnvironment => "javax/annotation/processing/RoundEnvironment",
            ProcessingEnvironment => "javax/annotation/processing/ProcessingEnvironment",
            Filer => "javax/annotation/processing/Filer",
            FilerException => "javax/annotation/processing/FilerException",
            Messager => "javax/annotation/processing/Messager",
            Completion => "javax/annotation/processing/Completion",
            Completions => "javax/annotation/processing/Completions",
            SimpleCompletion => "javax/annotation/processing/Completions$SimpleCompletion",
            FileObject => "javax/tools/FileObject",
            JavaFileObject => "javax/tools/JavaFileObject",
            JavaFileKind => "javax/tools/JavaFileObject$Kind",
            ForwardingFileObject => "javax/tools/ForwardingFileObject",
            ForwardingJavaFileObject => "javax/tools/ForwardingJavaFileObject",
            ForwardingJavaFileManager => "javax/tools/ForwardingJavaFileManager",
            SimpleJavaFileObject => "javax/tools/SimpleJavaFileObject",
            SourceFileObject => "javax/tools/SimpleJavaFileObject$1",
            NestingKind => "javax/lang/model/element/NestingKind",
            Modifier => "javax/lang/model/element/Modifier",
            ToolProvider => "javax/tools/ToolProvider",
            DocumentationTool => "javax/tools/DocumentationTool",
            DocumentationTask => "javax/tools/DocumentationTool$DocumentationTask",
            DocumentationLocation => "javax/tools/DocumentationTool$Location",
            JavadocTool => "jdk/javadoc/internal/api/JavadocTool",
            JavadocTask => "jdk/javadoc/internal/api/JavadocTaskImpl",
            Tool => "javax/tools/Tool",
            OptionChecker => "javax/tools/OptionChecker",
            JavaCompiler => "javax/tools/JavaCompiler",
            // Preserve the provider identity exposed by ToolProvider and ServiceLoader.
            JavacTool => "com/sun/tools/javac/api/JavacTool",
            CompilationTask => "javax/tools/JavaCompiler$CompilationTask",
            JavacTask => "com/sun/source/util/JavacTask",
            TaskImpl => "com/sun/tools/javac/api/JavacTaskImpl",
            JavaFileManager => "javax/tools/JavaFileManager",
            FileManagerLocation => "javax/tools/JavaFileManager$Location",
            NamedLocation => "javax/tools/StandardLocation$1",
            PathFactory => "javax/tools/StandardJavaFileManager$PathFactory",
            StandardLocation => "javax/tools/StandardLocation",
            Diagnostic => "javax/tools/Diagnostic",
            DiagnosticListener => "javax/tools/DiagnosticListener",
            DiagnosticCollector => "javax/tools/DiagnosticCollector",
            CompilerDiagnostic => "unjw/internal/CompilerDiagnostic",
            StandardJavaFileManager => "javax/tools/StandardJavaFileManager",
            JavacFileManager => "com/sun/tools/javac/file/JavacFileManager",
            PathFileObject => "unjw/internal/CompilerPathFileObject",
            ArchiveFileObject => "unjw/internal/CompilerArchiveFileObject",
            ModuleFileLocation => "com/sun/tools/javac/file/Locations$ModuleLocationHandler",
        }
    }

    pub fn parent(self) -> Builtin {
        if self.constants(25).is_some() {
            Builtin::Enum
        } else {
            match self {
                TaskImpl => Builtin::Compiler(JavacTask),
                FilerException => Builtin::IOException,
                ForwardingJavaFileObject => Builtin::Compiler(ForwardingFileObject),
                SourceFileObject | PathFileObject | ArchiveFileObject => {
                    Builtin::Compiler(SimpleJavaFileObject)
                }
                AbstractAnnotationValueVisitor14 => {
                    Builtin::Compiler(AbstractAnnotationValueVisitor9)
                }
                AbstractAnnotationValueVisitor7 | SimpleAnnotationValueVisitor6 => {
                    Builtin::Compiler(AbstractAnnotationValueVisitor6)
                }
                AbstractAnnotationValueVisitor8 => {
                    Builtin::Compiler(AbstractAnnotationValueVisitor7)
                }
                AbstractAnnotationValueVisitor9 => {
                    Builtin::Compiler(AbstractAnnotationValueVisitor8)
                }
                AbstractAnnotationValueVisitorPreview => {
                    Builtin::Compiler(AbstractAnnotationValueVisitor14)
                }
                AbstractElementVisitor14 => Builtin::Compiler(AbstractElementVisitor9),
                AbstractElementVisitor7 | SimpleElementVisitor6 => {
                    Builtin::Compiler(AbstractElementVisitor6)
                }
                AbstractElementVisitor8 => Builtin::Compiler(AbstractElementVisitor7),
                AbstractElementVisitor9 => Builtin::Compiler(AbstractElementVisitor8),
                AbstractElementVisitorPreview => Builtin::Compiler(AbstractElementVisitor14),
                AbstractTypeVisitor14 => Builtin::Compiler(AbstractTypeVisitor9),
                AbstractTypeVisitor7 | SimpleTypeVisitor6 => {
                    Builtin::Compiler(AbstractTypeVisitor6)
                }
                AbstractTypeVisitor8 => Builtin::Compiler(AbstractTypeVisitor7),
                AbstractTypeVisitor9 => Builtin::Compiler(AbstractTypeVisitor8),
                AbstractTypeVisitorPreview => Builtin::Compiler(AbstractTypeVisitor14),
                SimpleAnnotationValueVisitor14 => Builtin::Compiler(SimpleAnnotationValueVisitor9),
                SimpleAnnotationValueVisitor7 => Builtin::Compiler(SimpleAnnotationValueVisitor6),
                SimpleAnnotationValueVisitor8 => Builtin::Compiler(SimpleAnnotationValueVisitor7),
                SimpleAnnotationValueVisitor9 => Builtin::Compiler(SimpleAnnotationValueVisitor8),
                SimpleAnnotationValueVisitorPreview => {
                    Builtin::Compiler(SimpleAnnotationValueVisitor14)
                }
                SimpleElementVisitor14 => Builtin::Compiler(SimpleElementVisitor9),
                SimpleElementVisitor7 => Builtin::Compiler(SimpleElementVisitor6),
                SimpleElementVisitor8 => Builtin::Compiler(SimpleElementVisitor7),
                SimpleElementVisitor9 => Builtin::Compiler(SimpleElementVisitor8),
                SimpleElementVisitorPreview => Builtin::Compiler(SimpleElementVisitor14),
                SimpleTypeVisitor14 => Builtin::Compiler(SimpleTypeVisitor9),
                SimpleTypeVisitor7 => Builtin::Compiler(SimpleTypeVisitor6),
                SimpleTypeVisitor8 => Builtin::Compiler(SimpleTypeVisitor7),
                SimpleTypeVisitor9 => Builtin::Compiler(SimpleTypeVisitor8),
                SimpleTypeVisitorPreview => Builtin::Compiler(SimpleTypeVisitor14),
                ElementKindVisitor14 => Builtin::Compiler(ElementKindVisitor9),
                ElementKindVisitor6 => Builtin::Compiler(SimpleElementVisitor6),
                ElementKindVisitor7 => Builtin::Compiler(ElementKindVisitor6),
                ElementKindVisitor8 => Builtin::Compiler(ElementKindVisitor7),
                ElementKindVisitor9 => Builtin::Compiler(ElementKindVisitor8),
                ElementKindVisitorPreview => Builtin::Compiler(ElementKindVisitor14),
                ElementScanner14 => Builtin::Compiler(ElementScanner9),
                ElementScanner6 => Builtin::Compiler(AbstractElementVisitor6),
                ElementScanner7 => Builtin::Compiler(ElementScanner6),
                ElementScanner8 => Builtin::Compiler(ElementScanner7),
                ElementScanner9 => Builtin::Compiler(ElementScanner8),
                ElementScannerPreview => Builtin::Compiler(ElementScanner14),
                TypeKindVisitor14 => Builtin::Compiler(TypeKindVisitor9),
                TypeKindVisitor6 => Builtin::Compiler(SimpleTypeVisitor6),
                TypeKindVisitor7 => Builtin::Compiler(TypeKindVisitor6),
                TypeKindVisitor8 => Builtin::Compiler(TypeKindVisitor7),
                TypeKindVisitor9 => Builtin::Compiler(TypeKindVisitor8),
                TypeKindVisitorPreview => Builtin::Compiler(TypeKindVisitor14),
                MirroredTypeException => Builtin::Compiler(MirroredTypesException),
                MirroredTypesException | UnknownEntityException => Builtin::RuntimeException,
                UnknownElementException
                | UnknownAnnotationValueException
                | UnknownDirectiveException
                | UnknownTypeException => Builtin::Compiler(UnknownEntityException),
                _ => Builtin::Object,
            }
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Origin
            | Directive
            | DirectiveKind
            | DirectiveVisitor
            | ExportsDirective
            | OpensDirective
            | ProvidesDirective
            | RequiresDirective
            | UsesDirective
            | UnknownDirectiveException => 9,
            PathFactory => 9,
            DocCommentKind => 23,
            ElementKindVisitor14
            | ElementScanner14
            | TypeKindVisitor14
            | AbstractAnnotationValueVisitor14
            | AbstractElementVisitor14
            | AbstractTypeVisitor14
            | SimpleAnnotationValueVisitor14
            | SimpleElementVisitor14
            | SimpleTypeVisitor14
            | RecordComponentElement => 16,
            ElementKindVisitor9
            | ElementScanner9
            | TypeKindVisitor9
            | AbstractAnnotationValueVisitor9
            | AbstractElementVisitor9
            | AbstractTypeVisitor9
            | SimpleAnnotationValueVisitor9
            | SimpleElementVisitor9
            | SimpleTypeVisitor9
            | ModuleElement => 9,
            ElementKindVisitorPreview
            | ElementScannerPreview
            | TypeKindVisitorPreview
            | AbstractAnnotationValueVisitorPreview
            | AbstractElementVisitorPreview
            | AbstractTypeVisitorPreview
            | SimpleAnnotationValueVisitorPreview
            | SimpleElementVisitorPreview
            | SimpleTypeVisitorPreview => 25,
            _ => 8,
        }
    }

    pub fn access(self) -> u16 {
        match self {
            AbstractAnnotationValueVisitor14
            | AbstractAnnotationValueVisitor6
            | AbstractAnnotationValueVisitor7
            | AbstractAnnotationValueVisitor8
            | AbstractAnnotationValueVisitor9
            | AbstractAnnotationValueVisitorPreview
            | AbstractElementVisitor14
            | AbstractElementVisitor6
            | AbstractElementVisitor7
            | AbstractElementVisitor8
            | AbstractElementVisitor9
            | AbstractElementVisitorPreview
            | AbstractTypeVisitor14
            | AbstractTypeVisitor6
            | AbstractTypeVisitor7
            | AbstractTypeVisitor8
            | AbstractTypeVisitor9
            | AbstractTypeVisitorPreview => PUBLIC | ABSTRACT,
            SimpleAnnotationValueVisitor14
            | SimpleAnnotationValueVisitor6
            | SimpleAnnotationValueVisitor7
            | SimpleAnnotationValueVisitor8
            | SimpleAnnotationValueVisitor9
            | SimpleAnnotationValueVisitorPreview
            | SimpleElementVisitor14
            | SimpleElementVisitor6
            | SimpleElementVisitor7
            | SimpleElementVisitor8
            | SimpleElementVisitor9
            | SimpleElementVisitorPreview
            | SimpleTypeVisitor14
            | SimpleTypeVisitor6
            | SimpleTypeVisitor7
            | SimpleTypeVisitor8
            | SimpleTypeVisitor9
            | SimpleTypeVisitorPreview
            | MirroredTypeException
            | MirroredTypesException
            | UnknownEntityException
            | UnknownElementException
            | UnknownAnnotationValueException
            | UnknownTypeException
            | ElementKindVisitor14
            | ElementKindVisitor6
            | ElementKindVisitor7
            | ElementKindVisitor8
            | ElementKindVisitor9
            | ElementKindVisitorPreview
            | ElementScanner14
            | ElementScanner6
            | ElementScanner7
            | ElementScanner8
            | ElementScanner9
            | ElementScannerPreview
            | TypeKindVisitor14
            | TypeKindVisitor6
            | TypeKindVisitor7
            | TypeKindVisitor8
            | TypeKindVisitor9
            | TypeKindVisitorPreview
            | ElementFilter
            | UnknownDirectiveException => PUBLIC,
            Elements
            | Types
            | Directive
            | DirectiveVisitor
            | ExportsDirective
            | OpensDirective
            | ProvidesDirective
            | RequiresDirective
            | UsesDirective
            | AnnotatedConstruct
            | Element
            | ElementVisitor
            | AnnotationValue
            | AnnotationValueVisitor
            | AnnotationMirror
            | PackageElement
            | TypeElement
            | VariableElement
            | ExecutableElement
            | TypeParameterElement
            | ModuleElement
            | RecordComponentElement
            | Parameterizable
            | Name
            | QualifiedNameable
            | TypeMirror
            | TypeVisitor
            | PrimitiveType
            | NullType
            | ArrayType
            | DeclaredType
            | ErrorType
            | TypeVariable
            | WildcardType
            | ExecutableType
            | NoType
            | UnionType
            | IntersectionType
            | ReferenceType => PUBLIC | ABSTRACT | INTERFACE,

            SourceVersion | Origin | DirectiveKind | DocCommentKind | ElementKind | TypeKind
            | DiagnosticKind | JavaFileKind | NestingKind | DocumentationLocation | StandardLocation => {
                PUBLIC | FINAL | ENUM
            }
            Modifier => PUBLIC | ENUM,
            AbstractProcessor => PUBLIC | ABSTRACT,
            FilerException => PUBLIC,
            Processor | Filer | RoundEnvironment | Messager | ProcessingEnvironment |
            Completion
            | FileObject
            | JavaFileObject
            | Tool
            | OptionChecker
            | DocumentationTool | DocumentationTask
            | JavaCompiler
            | CompilationTask
            | JavaFileManager
            | PathFactory
            | FileManagerLocation
            | Diagnostic
            | DiagnosticListener
            | StandardJavaFileManager => PUBLIC | ABSTRACT | INTERFACE,
            ForwardingFileObject | ForwardingJavaFileObject | ForwardingJavaFileManager => PUBLIC,
            Completions | SimpleJavaFileObject | ToolProvider | JavacFileManager => PUBLIC,
            JavacTool | DiagnosticCollector => PUBLIC | FINAL,
            JavacTask => PUBLIC | ABSTRACT,
            JavadocTask | JavadocTool | TaskImpl => PUBLIC,
            SimpleCompletion | SourceFileObject | CompilerDiagnostic | PathFileObject
            | NamedLocation
            | ArchiveFileObject | ModuleFileLocation => 0,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            ExportsDirective | OpensDirective | ProvidesDirective | RequiresDirective
            | UsesDirective => &[Builtin::Compiler(Directive)],
            AbstractAnnotationValueVisitor6 => &[Builtin::Compiler(AnnotationValueVisitor)],
            AbstractElementVisitor6 => &[Builtin::Compiler(ElementVisitor)],
            AbstractTypeVisitor6 => &[Builtin::Compiler(TypeVisitor)],
            Element | TypeMirror => &[Builtin::Compiler(AnnotatedConstruct)],
            PackageElement | ModuleElement => &[
                Builtin::Compiler(Element),
                Builtin::Compiler(QualifiedNameable),
            ],
            TypeElement => &[
                Builtin::Compiler(Element),
                Builtin::Compiler(Parameterizable),
                Builtin::Compiler(QualifiedNameable),
            ],
            VariableElement
            | TypeParameterElement
            | RecordComponentElement
            | Parameterizable
            | QualifiedNameable => &[Builtin::Compiler(Element)],
            ExecutableElement => &[
                Builtin::Compiler(Element),
                Builtin::Compiler(Parameterizable),
            ],
            Name => &[Builtin::Language(super::language::Class::CharSequence)],
            PrimitiveType | WildcardType | ExecutableType | NoType | UnionType
            | IntersectionType | ReferenceType => &[Builtin::Compiler(TypeMirror)],
            NullType | ArrayType | DeclaredType | TypeVariable => {
                &[Builtin::Compiler(ReferenceType)]
            }
            ErrorType => &[Builtin::Compiler(DeclaredType)],
            AbstractProcessor => &[Builtin::Compiler(Processor)],
            SimpleCompletion => &[Builtin::Compiler(Completion)],
            JavaFileObject => &[Builtin::Compiler(FileObject)],
            ForwardingFileObject => &[Builtin::Compiler(FileObject)],
            ForwardingJavaFileObject => &[Builtin::Compiler(JavaFileObject)],
            ForwardingJavaFileManager => &[Builtin::Compiler(JavaFileManager)],
            SimpleJavaFileObject => &[Builtin::Compiler(JavaFileObject)],
            JavadocTool => &[Builtin::Compiler(DocumentationTool)],
            JavadocTask => &[Builtin::Compiler(DocumentationTask)],
            DocumentationLocation => &[Builtin::Compiler(FileManagerLocation)],
            DocumentationTool | JavaCompiler => &[Builtin::Compiler(Tool), Builtin::Compiler(OptionChecker)],
            JavacTool => &[Builtin::Compiler(JavaCompiler)],
            DocumentationTask | CompilationTask => &[Builtin::Sam(super::sam::CALLABLE)],
            JavacTask => &[Builtin::Compiler(CompilationTask)],
            JavaFileManager => &[
                Builtin::Closeable,
                Builtin::Flushable,
                Builtin::Compiler(OptionChecker),
            ],
            StandardLocation | NamedLocation => &[Builtin::Compiler(FileManagerLocation)],
            DiagnosticCollector => &[Builtin::Compiler(DiagnosticListener)],
            CompilerDiagnostic => &[Builtin::Compiler(Diagnostic)],
            StandardJavaFileManager => &[Builtin::Compiler(JavaFileManager)],
            JavacFileManager => &[Builtin::Compiler(StandardJavaFileManager)],
            ModuleFileLocation => &[Builtin::Compiler(FileManagerLocation)],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            SimpleAnnotationValueVisitor6
            | SimpleTypeVisitor6
            | SimpleElementVisitor6
            | ElementScanner6 => &[PAYLOAD],
            MirroredTypesException | MirroredTypeException => &[PAYLOAD],
            UnknownElementException
            | UnknownAnnotationValueException
            | UnknownDirectiveException
            | UnknownTypeException => &[PAYLOAD; 2],
            AbstractProcessor => &[PAYLOAD, ValType::I32],
            ForwardingFileObject | ForwardingJavaFileManager => &[PAYLOAD],
            SimpleCompletion | SimpleJavaFileObject => &[PAYLOAD; 2],
            JavaFileKind | SourceFileObject => &[PAYLOAD],
            JavadocTask | TaskImpl => task::FIELDS,
            DiagnosticCollector => &[PAYLOAD],
            CompilerDiagnostic => diagnostic::FIELDS,
            NamedLocation => &[PAYLOAD],
            JavacFileManager => manager::MANAGER_FIELDS,
            PathFileObject => &[PAYLOAD; 3],
            ArchiveFileObject => manager::ARCHIVE_FIELDS,
            ModuleFileLocation => manager::MODULE_FIELDS,
            _ => &[],
        }
    }

    pub fn instance_fields(self) -> &'static [(u32, u16, &'static str, &'static str)] {
        use file_objects::{FILE_KIND, JAVA_FILE_EXTENSION, JAVA_FILE_KIND, JAVA_FILE_URI};
        match self {
            SimpleAnnotationValueVisitor6
            | SimpleTypeVisitor6
            | SimpleElementVisitor6
            | ElementScanner6 => &[(0, PROTECTED | FINAL, "DEFAULT_VALUE", "Ljava/lang/Object;")],
            AbstractProcessor => &[(0, PROTECTED, "processingEnv", "Ljavax/annotation/processing/ProcessingEnvironment;")],
            ForwardingFileObject => &[(0, PROTECTED | FINAL, "fileObject", "Ljavax/tools/FileObject;")],
            ForwardingJavaFileManager => &[(0, PROTECTED | FINAL, "fileManager", "Ljavax/tools/JavaFileManager;")],
            SimpleJavaFileObject => &[
                (JAVA_FILE_URI, PROTECTED | FINAL, "uri", "Ljava/net/URI;"),
                (JAVA_FILE_KIND, PROTECTED | FINAL, "kind", FILE_KIND),
            ],
            JavaFileKind => &[(
                JAVA_FILE_EXTENSION,
                PUBLIC | FINAL,
                "extension",
                "Ljava/lang/String;",
            )],
            _ => &[],
        }
    }

    pub fn constants(self, release: u16) -> Option<&'static [&'static str]> {
        Some(match self {
            SourceVersion => &RELEASES[..=usize::from(release)],
            DirectiveKind => &["REQUIRES", "EXPORTS", "OPENS", "USES", "PROVIDES"],
            Origin => &["EXPLICIT", "MANDATED", "SYNTHETIC"],
            DocCommentKind => &["END_OF_LINE", "TRADITIONAL"],
            ElementKind if release >= 16 => ELEMENT_KINDS,
            ElementKind if release >= 9 => &ELEMENT_KINDS[..18],
            ElementKind => &ELEMENT_KINDS[..17],
            TypeKind if release >= 9 => TYPE_KINDS,
            TypeKind => &TYPE_KINDS[..21],
            DiagnosticKind => DIAGNOSTIC_KINDS,
            JavaFileKind => file_objects::KINDS,
            NestingKind => &["TOP_LEVEL", "MEMBER", "LOCAL", "ANONYMOUS"],
            Modifier => file_objects::modifiers(release),
            DocumentationLocation => if release >= 18 {
                &["DOCUMENTATION_OUTPUT", "DOCLET_PATH", "TAGLET_PATH", "SNIPPET_PATH"]
            } else { &["DOCUMENTATION_OUTPUT", "DOCLET_PATH", "TAGLET_PATH"] },
            StandardLocation => task::locations(release),
            _ => return None,
        })
    }
}

const NO_ARGS_SOURCE: &str = "()Ljavax/lang/model/SourceVersion;";
const STRING_SOURCE: &str = "(Ljava/lang/String;)Ljavax/lang/model/SourceVersion;";
const QUERY: &str = "(Ljava/lang/CharSequence;)Z";
const QUERY_VERSION: &str = "(Ljava/lang/CharSequence;Ljavax/lang/model/SourceVersion;)Z";
const RUNTIME: &str = "Ljava/lang/Runtime$Version;";
const STR: &str = "()Ljava/lang/String;";
pub(super) use file_objects::file_extension;

#[derive(Clone, Copy)]
pub(super) enum Method {
    Processing(processing::Method),
    Values,
    ValueOf,
    Latest,
    Query(NameQuery, bool),
    ToRuntime,
    FromRuntime,
    PrimitiveKind,
    Kind(&'static [&'static str], u16),
    Abstract,
    Complete(bool),
    CompletionField(u32),
    CompletionText,
    FileObject(file_objects::Method),
    ModifierText,
    Tool(tool::Method),
    Task(task::Method),
    Diagnostic(diagnostic::Method),
    Forward(forwarding::Method),
    Manager(manager::Method),
    Visitor(visitors::Method),
    Util(util::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (SourceVersion, "values", "()[Ljavax/lang/model/SourceVersion;") => Self::Values,
        (SourceVersion, "valueOf", STRING_SOURCE) => Self::ValueOf,
        (SourceVersion, "latest" | "latestSupported", NO_ARGS_SOURCE) => Self::Latest,
        (SourceVersion, "isIdentifier", QUERY) => Self::Query(NameQuery::Identifier, false),
        (SourceVersion, "isKeyword", QUERY | QUERY_VERSION) =>
            Self::Query(NameQuery::Keyword, descriptor == QUERY_VERSION),
        (SourceVersion, "isName", QUERY | QUERY_VERSION) =>
            Self::Query(NameQuery::Qualified, descriptor == QUERY_VERSION),
        (SourceVersion, "runtimeVersion", "()Ljava/lang/Runtime$Version;") => Self::ToRuntime,
        (SourceVersion, "valueOf", "(Ljava/lang/Runtime$Version;)Ljavax/lang/model/SourceVersion;") => Self::FromRuntime,
        (DirectiveKind, "values", "()[Ljavax/lang/model/element/ModuleElement$DirectiveKind;") => Self::Values,
        (DirectiveKind, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/element/ModuleElement$DirectiveKind;") => Self::ValueOf,
        (Origin, "values", "()[Ljavax/lang/model/util/Elements$Origin;") => Self::Values,
        (Origin, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/util/Elements$Origin;") => Self::ValueOf,
        (Origin, "isDeclared", "()Z") => Self::Kind(&["EXPLICIT","MANDATED"], 9),
        (DocCommentKind, "values", "()[Ljavax/lang/model/util/Elements$DocCommentKind;") => Self::Values,
        (DocCommentKind, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/util/Elements$DocCommentKind;") => Self::ValueOf,
        (ElementKind, "values", "()[Ljavax/lang/model/element/ElementKind;") => Self::Values,
        (ElementKind, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/element/ElementKind;") => Self::ValueOf,
        (ElementKind, "isClass", "()Z") => Self::Kind(&["CLASS", "ENUM", "RECORD"], 8),
        (ElementKind, "isInterface", "()Z") => Self::Kind(&["INTERFACE", "ANNOTATION_TYPE"], 8),
        (ElementKind, "isField", "()Z") => Self::Kind(&["FIELD", "ENUM_CONSTANT"], 8),
        (ElementKind, "isDeclaredType", "()Z") =>
            Self::Kind(&["CLASS", "ENUM", "RECORD", "INTERFACE", "ANNOTATION_TYPE"], 19),
        (ElementKind, "isExecutable", "()Z") =>
            Self::Kind(&["METHOD", "CONSTRUCTOR", "STATIC_INIT", "INSTANCE_INIT"], 19),
        (ElementKind, "isInitializer", "()Z") => Self::Kind(&["STATIC_INIT", "INSTANCE_INIT"], 19),
        (ElementKind, "isVariable", "()Z") =>
            Self::Kind(&["FIELD", "ENUM_CONSTANT", "PARAMETER", "LOCAL_VARIABLE", "EXCEPTION_PARAMETER",
                "RESOURCE_VARIABLE", "BINDING_VARIABLE"], 19),
        (TypeKind, "values", "()[Ljavax/lang/model/type/TypeKind;") => Self::Values,
        (TypeKind, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/type/TypeKind;") => Self::ValueOf,
        (TypeKind, "isPrimitive", "()Z") => Self::PrimitiveKind,
        (DiagnosticKind, "values", "()[Ljavax/tools/Diagnostic$Kind;") => Self::Values,
        (DiagnosticKind, "valueOf", "(Ljava/lang/String;)Ljavax/tools/Diagnostic$Kind;") => Self::ValueOf,
        (Completion, "getValue" | "getMessage", STR) => Self::Abstract,
        (Completions, "of", "(Ljava/lang/String;)Ljavax/annotation/processing/Completion;") => Self::Complete(false),
        (Completions, "of", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/annotation/processing/Completion;") => Self::Complete(true),
        (SimpleCompletion, "getValue" | "getMessage", STR) => Self::CompletionField(u32::from(name == "getMessage")),
        (SimpleCompletion, "toString", STR) => Self::CompletionText,
        (JavaFileKind, "values", "()[Ljavax/tools/JavaFileObject$Kind;") => Self::Values,
        (JavaFileKind, "valueOf", "(Ljava/lang/String;)Ljavax/tools/JavaFileObject$Kind;") => Self::ValueOf,
        (NestingKind, "values", "()[Ljavax/lang/model/element/NestingKind;") => Self::Values,
        (NestingKind, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/element/NestingKind;") => Self::ValueOf,
        (NestingKind, "isNested", "()Z") => Self::Kind(&["MEMBER", "LOCAL", "ANONYMOUS"], 8),
        (Modifier, "values", "()[Ljavax/lang/model/element/Modifier;") => Self::Values,
        (Modifier, "valueOf", "(Ljava/lang/String;)Ljavax/lang/model/element/Modifier;") => Self::ValueOf,
        (Modifier, "toString", STR) => Self::ModifierText,
        (ToolProvider, "getSystemDocumentationTool", "()Ljavax/tools/DocumentationTool;") => Self::Tool(tool::Method::Documentation),
        (ToolProvider, "getSystemToolClassLoader", "()Ljava/lang/ClassLoader;") => Self::Tool(tool::Method::Loader),
        (DocumentationTool | JavadocTool, "getTask", DOCUMENTATION_TASK) => Self::Task(task::Method::Get),
        (DocumentationTask | JavadocTask, "addModules", "(Ljava/lang/Iterable;)V") => Self::Task(task::Method::Configure(true)),
        (DocumentationLocation, "values", "()[Ljavax/tools/DocumentationTool$Location;") => Self::Values,
        (DocumentationLocation, "valueOf", "(Ljava/lang/String;)Ljavax/tools/DocumentationTool$Location;") => Self::ValueOf,
        (DocumentationLocation, "getName", STR) => Self::Task(task::Method::LocationName),
        (DocumentationLocation, "isOutputLocation", "()Z") => Self::Task(task::Method::LocationKind(true)),
        (ToolProvider, "getSystemJavaCompiler", "()Ljavax/tools/JavaCompiler;") =>
            Self::Tool(tool::Method::Create),
        (JavacTool, "<init>", "()V") => Self::Tool(tool::Method::Init),
        (JavacTool, "create", "()Lcom/sun/tools/javac/api/JavacTool;") =>
            Self::Tool(tool::Method::Create),
        (Tool | JavadocTool | JavacTool, "name", STR) => Self::Tool(tool::Method::Name),
        (Tool, "getSourceVersions", "()Ljava/util/Set;") => Self::Abstract,
        (JavadocTool | JavacTool, "getSourceVersions", "()Ljava/util/Set;") =>
            Self::Tool(tool::Method::SourceVersions),
        (OptionChecker, "isSupportedOption", "(Ljava/lang/String;)I") => Self::Abstract,
        (JavadocTool | JavacTool, "isSupportedOption", "(Ljava/lang/String;)I") =>
            Self::Tool(tool::Method::SupportedOption),
        (Tool | JavadocTool | JavacTool, "run", "(Ljava/io/InputStream;Ljava/io/OutputStream;Ljava/io/OutputStream;[Ljava/lang/String;)I") =>
            Self::Tool(tool::Method::Run),
        (JavaCompiler | JavacTool, "getTask", GET_TASK) => Self::Task(task::Method::Get),
        (DocumentationTool | JavadocTool | JavaCompiler | JavacTool, "getStandardFileManager", GET_STANDARD_MANAGER) =>
            Self::Manager(manager::Method::Create),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjects", "([Ljava/lang/String;)Ljava/lang/Iterable;") =>
            Self::Manager(manager::Method::Files(manager::Input::String, true, 8)),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjects", "([Ljava/io/File;)Ljava/lang/Iterable;") =>
            Self::Manager(manager::Method::Files(manager::Input::File, true, 8)),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjects", "([Ljava/nio/file/Path;)Ljava/lang/Iterable;") =>
            Self::Manager(manager::Method::Files(manager::Input::Path, true, 9)),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjectsFromStrings", FILE_OBJECTS) =>
            Self::Manager(manager::Method::Files(manager::Input::String, false, 8)),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjectsFromFiles", FILE_OBJECTS) =>
            Self::Manager(manager::Method::Files(manager::Input::File, false, 8)),
        (StandardJavaFileManager | JavacFileManager, "getJavaFileObjectsFromPaths", FILE_OBJECTS | "(Ljava/util/Collection;)Ljava/lang/Iterable;") =>
            Self::Manager(manager::Method::Files(manager::Input::Path, false, if descriptor == FILE_OBJECTS { 9 } else { 13 })),
        (StandardJavaFileManager | JavacFileManager, "asPath", "(Ljavax/tools/FileObject;)Ljava/nio/file/Path;") =>
            Self::Manager(manager::Method::AsPath),
        (StandardJavaFileManager | JavacFileManager, "setLocation", SET_FILE_LOCATION) =>
            Self::Manager(manager::Method::SetLocation(false)),
        (StandardJavaFileManager | JavacFileManager, "setLocationFromPaths", SET_PATH_LOCATION) =>
            Self::Manager(manager::Method::SetLocation(true)),
        (StandardJavaFileManager | JavacFileManager, "getLocation" | "getLocationAsPaths", LOCATION) =>
            Self::Manager(manager::Method::Location(name == "getLocationAsPaths")),
        (JavacFileManager, "hasLocation", "(Ljavax/tools/JavaFileManager$Location;)Z") =>
            Self::Manager(manager::Method::HasLocation),
        (StandardJavaFileManager | JavacFileManager, "isSameFile", "(Ljavax/tools/FileObject;Ljavax/tools/FileObject;)Z") =>
            Self::Manager(manager::Method::SameFile),
        (JavacFileManager, "flush" | "close", "()V") => Self::Manager(manager::Method::Cleanup(name == "close")),
        (JavacFileManager, "getJavaFileForOutput", FILE_FOR_OUTPUT) => Self::Manager(manager::Method::ForOutput(false)),
        (JavacFileManager, "getFileForOutput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/lang/String;Ljavax/tools/FileObject;)Ljavax/tools/FileObject;") => Self::Manager(manager::Method::ForOutput(true)),
        (JavacFileManager, "list", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/util/Set;Z)Ljava/lang/Iterable;") => Self::Manager(manager::Method::List),
        (JavacFileManager, "inferBinaryName", "(Ljavax/tools/JavaFileManager$Location;Ljavax/tools/JavaFileObject;)Ljava/lang/String;") => Self::Manager(manager::Method::InferName),
        (JavacFileManager, "getJavaFileForInput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;)Ljavax/tools/JavaFileObject;") => Self::Manager(manager::Method::Find(false)),
        (JavacFileManager, "getFileForInput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/lang/String;)Ljavax/tools/FileObject;") => Self::Manager(manager::Method::Find(true)),
        (JavaFileManager | JavacFileManager, "getLocationForModule", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;)Ljavax/tools/JavaFileManager$Location;") =>
            Self::Manager(manager::Method::Module(manager::ModuleMethod::ByName)),
        (JavaFileManager | JavacFileManager, "getLocationForModule", "(Ljavax/tools/JavaFileManager$Location;Ljavax/tools/JavaFileObject;)Ljavax/tools/JavaFileManager$Location;") =>
            Self::Manager(manager::Method::Module(manager::ModuleMethod::ByFile)),
        (JavaFileManager | JavacFileManager, "listLocationsForModules", LOCATION) =>
            Self::Manager(manager::Method::Module(manager::ModuleMethod::List)),
        (JavaFileManager | JavacFileManager, "inferModuleName", "(Ljavax/tools/JavaFileManager$Location;)Ljava/lang/String;") =>
            Self::Manager(manager::Method::Module(manager::ModuleMethod::Infer)),
        (StandardJavaFileManager | JavacFileManager, "setLocationForModule", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/util/Collection;)V") =>
            Self::Manager(manager::Method::Module(manager::ModuleMethod::Set)),
        (ModuleFileLocation, "getName", STR) => Self::Manager(manager::Method::Module(manager::ModuleMethod::Name)),
        (ModuleFileLocation, "isOutputLocation", "()Z") => Self::Manager(manager::Method::Module(manager::ModuleMethod::Output)),
        (PathFileObject, "isNameCompatible", "(Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;)Z") =>
            Self::FileObject(file_objects::Method::PathCompatible),
        (PathFileObject, "equals", "(Ljava/lang/Object;)Z") => Self::Manager(manager::Method::FileEquals),
        (PathFileObject, "hashCode", "()I") => Self::Manager(manager::Method::FileHash),
        (PathFileObject, "getName", STR) => Self::Manager(manager::Method::FileName),
        (ArchiveFileObject, "getName", STR) => Self::Manager(manager::Method::ArchiveName),
        (ArchiveFileObject, "isNameCompatible", "(Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;)Z") =>
            Self::Manager(manager::Method::ArchiveCompatible),
        (ArchiveFileObject, "equals", "(Ljava/lang/Object;)Z") => Self::Manager(manager::Method::ArchiveEquals),
        (ArchiveFileObject, "hashCode", "()I") => Self::Manager(manager::Method::ArchiveHash),
        (PathFileObject, "getLastModified", "()J") => Self::Manager(manager::Method::FileModified),
        (PathFileObject, "delete", "()Z") => Self::Manager(manager::Method::FileDelete),
        (PathFileObject | ArchiveFileObject, "getCharContent", "(Z)Ljava/lang/CharSequence;") => Self::Manager(manager::Method::Contents),
        (PathFileObject | ArchiveFileObject, "openInputStream", "()Ljava/io/InputStream;") => Self::Manager(manager::Method::OpenInput),
        (PathFileObject, "openOutputStream", "()Ljava/io/OutputStream;") => Self::Manager(manager::Method::OpenOutput),
        (JavacTask | TaskImpl, "analyze", "()Ljava/lang/Iterable;") => Self::Task(task::Method::Analyze),
        (JavacTask | TaskImpl, "generate", "()Ljava/lang/Iterable;") => Self::Task(task::Method::Generate),
        (JavacTask | TaskImpl, "getElements", "()Ljavax/lang/model/util/Elements;") => Self::Task(task::Method::Model),
        (JavacTask | TaskImpl, "getTypes", "()Ljavax/lang/model/util/Types;") => Self::Task(task::Method::Model),
        (DocumentationTask | JavadocTask | CompilationTask | TaskImpl, "call", "()Ljava/lang/Boolean;") =>
            Self::Task(task::Method::Call),
        (DocumentationTask | JavadocTask | CompilationTask | TaskImpl, "call", "()Ljava/lang/Object;") =>
            Self::Task(task::Method::Bridge),
        (DocumentationTask | JavadocTask | CompilationTask | TaskImpl, "setLocale", "(Ljava/util/Locale;)V") => Self::Task(task::Method::Locale),
        (CompilationTask | TaskImpl, "setProcessors" | "addModules", "(Ljava/lang/Iterable;)V") =>
            Self::Task(task::Method::Configure(name == "addModules")),
        (JavaFileManager, "getFileForOutputForOriginatingFiles", RESOURCE) => Self::Forward(forwarding::Method::Origin(false)),
        (JavaFileManager, "getJavaFileForOutputForOriginatingFiles", JAVA) => Self::Forward(forwarding::Method::Origin(true)),
        (JavacFileManager, "getClassLoader", CLASS_LOADER) => Self::Manager(manager::Method::ClassLoader),
        (JavacFileManager, "getServiceLoader", SERVICE) => Self::Manager(manager::Method::ServiceLoader),
        (JavaFileManager, "getServiceLoader", SERVICE) => Self::Forward(forwarding::Method::Unsupported),
        (JavaFileManager, "contains", CONTAINS) => Self::Forward(forwarding::Method::Unsupported),
        (JavacFileManager, "contains", CONTAINS) => Self::Forward(forwarding::Method::Contains),
        (JavaFileManager, "getJavaFileForOutput", FILE_FOR_OUTPUT) => Self::Abstract,
        (JavaFileManager, "getClassLoader", CLASS_LOADER) => Self::Abstract,
        (JavaFileManager, "list", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/util/Set;Z)Ljava/lang/Iterable;") => Self::Abstract,
        (JavaFileManager, "inferBinaryName", "(Ljavax/tools/JavaFileManager$Location;Ljavax/tools/JavaFileObject;)Ljava/lang/String;") => Self::Abstract,
        (JavaFileManager, "isSameFile", "(Ljavax/tools/FileObject;Ljavax/tools/FileObject;)Z") => Self::Abstract,
        (JavacFileManager, "isSupportedOption", "(Ljava/lang/String;)I") => Self::Manager(manager::Method::Option(false)),
        (JavacFileManager, "handleOption", "(Ljava/lang/String;Ljava/util/Iterator;)Z") => Self::Manager(manager::Method::Option(true)),
        (JavaFileManager, "handleOption", "(Ljava/lang/String;Ljava/util/Iterator;)Z") => Self::Abstract,
        (JavaFileManager, "hasLocation", "(Ljavax/tools/JavaFileManager$Location;)Z") => Self::Abstract,
        (JavaFileManager, "getJavaFileForInput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;)Ljavax/tools/JavaFileObject;") => Self::Abstract,
        (JavaFileManager, "getFileForInput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/lang/String;)Ljavax/tools/FileObject;") => Self::Abstract,
        (JavaFileManager, "getFileForOutput", "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljava/lang/String;Ljavax/tools/FileObject;)Ljavax/tools/FileObject;") => Self::Abstract,
        (JavaFileManager, "flush" | "close", "()V") => Self::Abstract,
        (PathFactory, "getPath", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;") => Self::Manager(manager::Method::GetPath),
        (StandardJavaFileManager | JavacFileManager, "setPathFactory", "(Ljavax/tools/StandardJavaFileManager$PathFactory;)V") => Self::Manager(manager::Method::SetFactory),
        (StandardLocation, "locationFor", "(Ljava/lang/String;)Ljavax/tools/JavaFileManager$Location;") => Self::Task(task::Method::LocationFor),
        (StandardLocation, "values", "()[Ljavax/tools/StandardLocation;") => Self::Values,
        (StandardLocation, "valueOf", "(Ljava/lang/String;)Ljavax/tools/StandardLocation;") => Self::ValueOf,
        (FileManagerLocation, "getName", STR) => Self::Abstract,
        (StandardLocation | NamedLocation, "getName", STR) => Self::Task(task::Method::LocationName),
        (FileManagerLocation | StandardLocation | NamedLocation, "isOutputLocation" | "isModuleOrientedLocation", "()Z") =>
            Self::Task(task::Method::LocationKind(name == "isOutputLocation")),
        (Diagnostic | CompilerDiagnostic, "getKind", "()Ljavax/tools/Diagnostic$Kind;") =>
            Self::Diagnostic(diagnostic::Method::Kind),
        (Diagnostic | CompilerDiagnostic, "getSource", "()Ljava/lang/Object;") =>
            Self::Diagnostic(diagnostic::Method::Source),
        (Diagnostic | CompilerDiagnostic, "getCode", STR) => Self::Diagnostic(diagnostic::Method::Text(true)),
        (CompilerDiagnostic, "toString", STR) => Self::Diagnostic(diagnostic::Method::Text(false)),
        (Diagnostic | CompilerDiagnostic, "getMessage", "(Ljava/util/Locale;)Ljava/lang/String;") =>
            Self::Diagnostic(diagnostic::Method::Text(false)),
        (Diagnostic | CompilerDiagnostic, "getPosition" | "getStartPosition" | "getEndPosition" | "getLineNumber" | "getColumnNumber", "()J") =>
            Self::Diagnostic(diagnostic::Method::Position(diagnostic::position_field(name))),
        (DiagnosticListener | DiagnosticCollector, "report", "(Ljavax/tools/Diagnostic;)V") =>
            Self::Diagnostic(diagnostic::Method::Report),
        (DiagnosticCollector, "<init>", "()V") => Self::Diagnostic(diagnostic::Method::Init),
        (DiagnosticCollector, "getDiagnostics", "()Ljava/util/List;") =>
            Self::Diagnostic(diagnostic::Method::List),
        (FileObject | SimpleJavaFileObject, "toUri", "()Ljava/net/URI;") => Self::FileObject(file_objects::Method::Uri),
        (FileObject | SimpleJavaFileObject, "getName", STR) => Self::FileObject(file_objects::Method::Name),
        (FileObject | SimpleJavaFileObject, "openInputStream", "()Ljava/io/InputStream;") =>
            Self::FileObject(file_objects::Method::Unsupported),
        (FileObject | SimpleJavaFileObject, "openOutputStream", "()Ljava/io/OutputStream;") =>
            Self::FileObject(file_objects::Method::Unsupported),
        (FileObject | SimpleJavaFileObject, "getCharContent", "(Z)Ljava/lang/CharSequence;") =>
            Self::FileObject(file_objects::Method::Unsupported),
        (FileObject | SimpleJavaFileObject, "openReader", "(Z)Ljava/io/Reader;") => Self::FileObject(file_objects::Method::Reader),
        (FileObject | SimpleJavaFileObject, "openWriter", "()Ljava/io/Writer;") => Self::FileObject(file_objects::Method::Writer),
        (FileObject | SimpleJavaFileObject, "getLastModified", "()J") => Self::FileObject(file_objects::Method::LastModified),
        (FileObject | SimpleJavaFileObject, "delete", "()Z") => Self::FileObject(file_objects::Method::Delete),
        (JavaFileObject | SimpleJavaFileObject, "getKind", "()Ljavax/tools/JavaFileObject$Kind;") =>
            Self::FileObject(file_objects::Method::Kind),
        (JavaFileObject | SimpleJavaFileObject, "isNameCompatible", "(Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;)Z") =>
            Self::FileObject(file_objects::Method::Compatible),
        (JavaFileObject | SimpleJavaFileObject, "getNestingKind", "()Ljavax/lang/model/element/NestingKind;") =>
            Self::FileObject(file_objects::Method::Unknown),
        (JavaFileObject | SimpleJavaFileObject, "getAccessLevel", "()Ljavax/lang/model/element/Modifier;") =>
            Self::FileObject(file_objects::Method::Unknown),
        (SimpleJavaFileObject, "<init>", "(Ljava/net/URI;Ljavax/tools/JavaFileObject$Kind;)V") => Self::FileObject(file_objects::Method::Init),
        (SimpleJavaFileObject, "toString", STR) => Self::FileObject(file_objects::Method::Text),
        (SimpleJavaFileObject, "forSource", "(Ljava/net/URI;Ljava/lang/String;)Ljavax/tools/JavaFileObject;") =>
            Self::FileObject(file_objects::Method::ForSource),
        (SourceFileObject, "getCharContent", "(Z)Ljava/lang/CharSequence;") => Self::FileObject(file_objects::Method::Content),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| forwarding::find(class,name,descriptor).map(Self::Forward))
            .or_else(|| processing::Method::operation(class, name, descriptor).map(Self::Processing))
            .or_else(|| util::Method::operation(class, name, descriptor).map(Self::Util))
            .or_else(|| visitors::Method::operation(class, name, descriptor).map(Self::Visitor))
    }
    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(forwarding::signatures(class))
            .chain(processing::Method::operation_signatures(class))
            .chain(util::Method::operation_signatures(class))
            .chain(visitors::Method::operation_signatures(class))
    }
    pub fn access(self, class: Class, release: u16) -> u16 {
        if let Self::Forward(method) = self { return method.access(); }
        if let Self::Processing(method) = self { return method.access(); }
        if let Self::Util(method) = self {
            return method.access();
        }
        if let Self::Visitor(method) = self {
            return method.access(class, release);
        }
        if let Self::Tool(method) = self {
            return method.access(class);
        }
        if let Self::Task(method) = self {
            return method.access(class);
        }
        if let Self::Diagnostic(method) = self {
            return method.access(class);
        }
        if let Self::Manager(method) = self {
            return method.access(class);
        }
        if let Self::FileObject(method) = self {
            return match (class, method) {
                (FileObject | JavaFileObject, _) => PUBLIC | ABSTRACT,
                (_, file_objects::Method::Init) => PROTECTED,
                (_, file_objects::Method::ForSource) => PUBLIC | STATIC,
                _ => PUBLIC,
            };
        }
        PUBLIC
            | match self {
                Self::Values
                | Self::ValueOf
                | Self::Latest
                | Self::Query(..)
                | Self::FromRuntime
                | Self::Complete(_) => STATIC,
                Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Forward(method) => method.since(),
            Self::Processing(method) => method.since(),
            Self::Util(method) => method.since(),
            Self::Visitor(method) => method.since(),
            Self::Query(_, true) => 9,
            Self::ToRuntime | Self::FromRuntime => 18,
            Self::Kind(_, since) => since,
            Self::FileObject(file_objects::Method::ForSource | file_objects::Method::Content) => 23,
            Self::Tool(tool::Method::Name) => 9,
            Self::Task(method) => method.since(),
            Self::Manager(method) => method.since(),
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: Class,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let builtin = Builtin::Compiler(class);
        let locals = match self {
            Self::Values => {
                enums::values(builtin, linker, &mut code)?;
                vec![]
            }
            Self::ValueOf => {
                enum_value_of(class, linker, &mut code);
                vec![]
            }
            Self::Latest => {
                let latest = RELEASES[usize::from(linker.classes.target_release())];
                let class = linker.classes.load_builtin(builtin);
                code.extend([
                    W::Call(linker.initialize(class)),
                    W::GlobalGet(linker.object_constant(builtin, latest).index),
                ]);
                vec![]
            }
            Self::Query(query, explicit) => name_query(query, explicit, linker, &mut code)?,
            Self::FromRuntime => {
                let feature =
                    virtual_call(Builtin::Language(RuntimeVersion), "feature", "()I", linker)?;
                let value_of = static_call(builtin, "valueOf", STRING_SOURCE, linker)?;
                let integer =
                    static_call(Builtin::String, "valueOf", "(I)Ljava/lang/String;", linker)?;
                code.extend([
                    W::Call(concat::word("RELEASE_", linker)),
                    W::LocalGet(0),
                    W::Call(feature),
                    W::Call(integer),
                    W::Call(linker.concatenate_strings(2)),
                    W::Call(value_of),
                ]);
                vec![]
            }
            Self::ToRuntime => {
                let parse = static_call(
                    Builtin::Language(RuntimeVersion),
                    "parse",
                    &format!("(Ljava/lang/String;){RUNTIME}"),
                    linker,
                )?;
                let integer =
                    static_call(Builtin::String, "valueOf", "(I)Ljava/lang/String;", linker)?;
                ordinal(0, linker, &mut code);
                code.extend([
                    W::LocalTee(1),
                    W::I32Const(6),
                    W::I32LtU,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(1),
                    W::Call(integer),
                    W::Call(parse),
                    W::End,
                ]);
                vec![ValType::I32]
            }
            Self::PrimitiveKind => {
                ordinal(0, linker, &mut code);
                code.extend([W::I32Const(8), W::I32LtU]);
                vec![]
            }
            Self::Kind(kinds, _) => {
                let available = class
                    .constants(linker.classes.target_release())
                    .expect("element kinds");
                ordinal(0, linker, &mut code);
                code.extend([W::LocalSet(1), W::I32Const(0)]);
                for (index, _) in available
                    .iter()
                    .enumerate()
                    .filter(|(_, name)| kinds.contains(name))
                {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(index as i32),
                        W::I32Eq,
                        W::I32Or,
                    ]);
                }
                vec![ValType::I32]
            }
            Self::Abstract => {
                code.push(W::Unreachable);
                vec![]
            }
            Self::Complete(message) => {
                let implementation = linker.builtin_instance(Builtin::Compiler(SimpleCompletion));
                code.extend([W::LocalGet(0), W::RefIsNull]);
                if message {
                    code.extend([W::LocalGet(1), W::RefIsNull, W::I32Or]);
                }
                code.push(W::If(BlockType::Empty));
                throw_null("Null completion strings not accepted.", linker, &mut code);
                code.extend([
                    W::End,
                    W::LocalGet(0),
                    if message {
                        W::LocalGet(1)
                    } else {
                        W::Call(concat::word("", linker))
                    },
                    W::StructNew(implementation),
                ]);
                vec![]
            }
            Self::CompletionField(index) => {
                field(linker.classes.load_builtin(builtin), index, 0, &mut code);
                vec![]
            }
            Self::CompletionText => {
                let class = linker.classes.load_builtin(builtin);
                code.push(W::Call(concat::word("[\"", linker)));
                field(class, 0, 0, &mut code);
                code.push(W::Call(concat::word("\", \"", linker)));
                field(class, 1, 0, &mut code);
                code.extend([
                    W::Call(concat::word("\"]", linker)),
                    W::Call(linker.concatenate_strings(5)),
                ]);
                vec![]
            }
            Self::FileObject(method) => {
                if class.access() & INTERFACE != 0 {
                    code.push(W::Unreachable);
                    vec![]
                } else {
                    method.emit(class, linker, &mut code)?
                }
            }
            Self::ModifierText => file_objects::modifier_text(linker, &mut code),
            Self::Tool(method) => method.emit(class, linker, &mut code)?,
            Self::Task(method) => method.emit(class, linker, &mut code)?,
            Self::Diagnostic(method) => method.emit(class, linker, &mut code)?,
            Self::Forward(method) => method.emit(class, linker, &mut code)?,
            Self::Manager(method) => method.emit(class, linker, &mut code)?,
            Self::Processing(method) => method.emit(linker, &mut code)?,
            Self::Util(method) => method.emit(linker, &mut code)?,
            Self::Visitor(method) => method.emit(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn ordinal<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    field(linker.classes.load_builtin(Builtin::Enum), 1, local, code);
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

fn throw_null<R: Read + Seek>(message: &str, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(message),
        code,
    );
}

fn enum_value_of<R: Read + Seek>(class: Class, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let builtin = Builtin::Compiler(class);
    let index = linker.classes.load_builtin(builtin);
    let names = class
        .constants(linker.classes.target_release())
        .expect("compiler enum");
    let equals = linker.string_equals();
    code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
    throw_null("Name is null", linker, code);
    code.extend([W::End, W::Call(linker.initialize(index))]);
    for &name in names {
        code.extend([
            W::LocalGet(0),
            W::Call(concat::word(name, linker)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::GlobalGet(linker.object_constant(builtin, name).index),
            W::Return,
            W::End,
        ]);
    }
    let prefix = format!(
        "No enum constant {}.",
        class.name().replace('/', ".").replace('$', ".")
    );
    code.extend([
        W::Call(concat::word(&prefix, linker)),
        W::LocalGet(0),
        W::Call(linker.concatenate_strings(2)),
    ]);
    code.extend([W::LocalSet(0)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(0),
        code,
    );
}

fn name_query<R: Read + Seek>(
    query: NameQuery,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let result = if explicit { 2 } else { 1 };
    let release = linker.classes.target_release();
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let text = linker.object_to_string()?;
    code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
    if release >= 17 {
        let parameter = if matches!(query, NameQuery::Keyword) {
            "s"
        } else {
            "name"
        };
        throw_null(
            &format!(
                "Cannot invoke \"java.lang.CharSequence.toString()\" because \"{parameter}\" is null"
            ),
            linker,
            code,
        );
    } else {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NullPointerException),
        ));
    }
    code.extend([W::End, W::LocalGet(0), W::Call(text), W::LocalSet(0)]);
    super::documents::nonnull(0, linker, code);
    code.extend(standard::text(0, string, chars));
    code.push(W::I32Const(i32::from(release)));
    if explicit {
        code.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(-1),
            W::Else,
        ]);
        ordinal(1, linker, code);
        code.push(W::End);
    } else {
        code.push(W::I32Const(i32::from(release)));
    }
    code.extend([
        W::I32Const(query as i32),
        W::Call(linker.import(Import::SourceNameCheck)),
        W::LocalTee(result),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    if release >= 17 {
        throw_null(
            "Cannot invoke \"javax.lang.model.SourceVersion.compareTo(java.lang.Enum)\" because \"version\" is null",
            linker,
            code,
        );
    } else {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NullPointerException),
        ));
    }
    code.extend([W::End, W::LocalGet(result)]);
    Ok(vec![ValType::I32])
}
