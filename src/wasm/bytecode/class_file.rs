//! Managed Java Class-File API metadata backed by the structural classfile decoder.

mod verify;
use verify::{BYTES as VERIFY_BYTES, MODEL as VERIFY_MODEL};
mod annotations;
mod annotation_factory;
mod type_use;
pub(super) mod bridges;
pub(super) mod constants;
use annotations::{A, Op};
mod code;
pub(in crate::wasm) mod decoded;
mod elements;
mod options;
mod pool;
mod parsed_pool;
mod reader;
mod custom;
mod generate;
mod attributes;
mod debug_tables;
mod stack_maps;
mod nesting;
mod parameters;
mod modules;
use modules::builder::BuilderOp;
pub(super) mod handles;
pub(super) mod symbols;
use crate::wasm::archive_runtime::symbol as sym;
use abi::AttributeKind as Kind;
use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, FINAL, INTERFACE, MODULE, PUBLIC, STATIC},
    wasm::archive_runtime::{Import, class_file as abi},
};

use super::{
    Body, Value,
    arrays::ARRAY_HEAP,
    collections::{self, Class as Collection},
    concat::word,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    http,
    instant::static_call,
    language::{self, access_flags},
    link::{Linker, NULL_REF},
    resource,
};

use constants::BOOTSTRAP_FACTORY;
pub(super) const STATE: u32 = 0;
pub(super) const POOL_CACHE: u32 = 7;
const THIS_CLASS: u32 = 1;
const SUPERCLASS: u32 = 2;
const INTERFACES: u32 = 3;
const FIELDS: u32 = 4;
const METHODS: u32 = 5;
const MEMBER_INDEX: u32 = 1;
const MEMBER_PARENT: u32 = 2;
const MEMBER_NAME: u32 = 3;
const MEMBER_DESCRIPTOR: u32 = 4;
const MASK: u32 = 0;
const LOCATION: u32 = 1;
const ACCESS_FLAGS: u32 = 2;
const STATE_TYPE: ValType = ValType::Ref(RefType::EXTERNREF);
const ARRAY: ValType = ValType::Ref(RefType {
    nullable: true,
    heap_type: ARRAY_HEAP,
});

const CONTEXT: &str = "()Ljava/lang/classfile/ClassFile;";
const PARSE: &str = "([B)Ljava/lang/classfile/ClassModel;";
const FLAG: &str = "()Ljava/lang/classfile/AccessFlags;";
const FLAG_LOCATION: &str = "()Ljava/lang/reflect/AccessFlag$Location;";
const ENTRY: &str = "()Ljava/lang/classfile/constantpool/ClassEntry;";
const UTF8: &str = "()Ljava/lang/classfile/constantpool/Utf8Entry;";
const MAPPER: &str = "()Ljava/lang/classfile/AttributeMapper;";
const LIST: &str = "()Ljava/util/List;";
const OPTIONAL: &str = "()Ljava/util/Optional;";
const SET: &str = "()Ljava/util/Set;";
const TEXT: &str = "()Ljava/lang/String;";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    File,
    Context,
    ClassFileOption,
    AttributeMapperOption,
    ParsedAttributeMapperOption,
    ClassHierarchyResolverOption,
    ParsedClassHierarchyResolverOption,
    ClassHierarchyResolver,
    ClassHierarchyInfo,
    HierarchyInfo,
    HierarchyResolverImpl,
    ClassModel,
    ParsedClass,
    FieldModel,
    ModuleBuilder,
    ModuleBuilderImpl,
    FrameInfo,
    VerificationInfo,
    ObjectInfo,
    UninitializedInfo,
    TypeAnnotation,
    TargetInfo,
    LocalVarTargetInfo,
    TypePathComponent,
    TypeParameterTarget,
    SupertypeTarget,
    TypeParameterBoundTarget,
    EmptyTarget,
    FormalParameterTarget,
    ThrowsTarget,
    LocalVarTarget,
    CatchTarget,
    OffsetTarget,
    TypeArgumentTarget,
    ParsedTypeAnnotation,
    ParsedLocalVarTargetInfo,
    ParsedTypePathComponent,
    ParsedTypeParameterTarget,
    ParsedSupertypeTarget,
    ParsedTypeParameterBoundTarget,
    ParsedEmptyTarget,
    ParsedFormalParameterTarget,
    ParsedThrowsTarget,
    ParsedLocalVarTarget,
    ParsedCatchTarget,
    ParsedOffsetTarget,
    ParsedTypeArgumentTarget,
    ParsedFrame,
    ParsedObjectInfo,
    ParsedUninitializedInfo,
    ModuleHashInfo,
    ParsedModuleHash,
    ModuleRequireInfo,
    ParsedRequire,
    ModuleExportInfo,
    ParsedExport,
    ModuleOpenInfo,
    ParsedOpen,
    ModuleProvideInfo,
    ParsedProvide,
    RecordComponentInfo,
    ParsedComponent,
    UnboundComponent,
    BufferedField,
    BufferedMethod,
    ParsedField,
    MethodModel,
    CodeModel,
    ParsedMethod,
    AccessFlags,
    ParsedFlags,
    ClassEntry,
    Utf8Entry,
    ClassFileVersion,
    ParsedVersion,
    Superclass,
    ParsedSuperclass,
    Interfaces,
    ParsedInterfaces,
    Attribute,
    Attributes,
    AttributeMapper,
    StandardMapper,
    CharacterRangeInfo,
    ParsedCharacterRangeInfo,
    LineNumberInfo,
    ParsedLineNumberInfo,
    LocalVariableInfo,
    ParsedLocalVariableInfo,
    LocalVariableTypeInfo,
    ParsedLocalVariableTypeInfo,
    MethodParameterInfo,
    ParsedParameter,
    InnerClassInfo,
    ParsedInner,
    CustomAttribute,
    ClassReader,
    BufWriter,
    ClassFileTransform,
    ModuleConsumer,
    ChainedClassBuilder,
    ChainedFieldBuilder,
    ChainedMethodBuilder,
    ChainedCodeBuilder,
    TransformConsumer,
    ClassTransform,
    MethodTransform,
    FieldTransform,
    CodeTransform,
    ClassTransformImpl,
    MethodTransformImpl,
    FieldTransformImpl,
    CodeTransformImpl,
    ClassFileBuilder,
    ClassBuilder,
    DirectBuilder,
    FieldBuilder,
    DirectFieldBuilder,
    MethodBuilder,
    DirectMethodBuilder,
    CodeBuilder,
    BlockBuilder,
    BlockImpl,
    CatchBuilder,
    Catches,
    DirectCodeBuilder,
    GeneratedCode,
    BranchPatch,
    CatchRecord,
    Buffer,
    DefaultMapper,
    ParsedPool,
    AttributeType(Kind),
    Bound(Kind),
    ValueType(A),
    ParsedValue(A),
    Constable,
    Annotation,
    ParsedAnnotation,
    AnnotationElement,
    ParsedElement,
    AnnotationValue,
    OfConstant,
    ConstantDesc,
    ConstantDescs,
    DynamicConstantDesc,
    EnumDesc,
    AnonymousDescriptor,
    DirectDescriptor,
    HandleKind,
    TypeDescriptor,
    OfField,
    OfMethod,
    ClassDesc,
    MethodTypeDesc,
    ClassSymbol,
    MethodSymbol,
    CompoundElement,
    AttributedElement,
    ClassFileElement,
    ClassElement,
    FieldElement,
    MethodElement,
    PoolEntry,
    LoadableConstantEntry,
    ConstantValueEntry,
    LiteralEntry(u8),
    AnnotationConstantValueEntry,
}

use Class::*;

impl Class {
    pub(super) const ALL: &[Self] = &[
        File,
        Context,
        ClassFileOption,
        AttributeMapperOption,
        ParsedAttributeMapperOption,
        ClassHierarchyResolverOption,
        ParsedClassHierarchyResolverOption,
        ClassHierarchyResolver,
        ClassHierarchyInfo,
        HierarchyInfo,
        HierarchyResolverImpl,
        ClassModel,
        ParsedClass,
        FieldModel,
        ModuleBuilder,
        ModuleBuilderImpl,
        FrameInfo,
        VerificationInfo,
        ObjectInfo,
        UninitializedInfo,
        TypeAnnotation,
        TargetInfo,
        LocalVarTargetInfo,
        TypePathComponent,
        TypeParameterTarget,
        SupertypeTarget,
        TypeParameterBoundTarget,
        EmptyTarget,
        FormalParameterTarget,
        ThrowsTarget,
        LocalVarTarget,
        CatchTarget,
        OffsetTarget,
        TypeArgumentTarget,
        ParsedTypeAnnotation,
        ParsedLocalVarTargetInfo,
        ParsedTypePathComponent,
        ParsedTypeParameterTarget,
        ParsedSupertypeTarget,
        ParsedTypeParameterBoundTarget,
        ParsedEmptyTarget,
        ParsedFormalParameterTarget,
        ParsedThrowsTarget,
        ParsedLocalVarTarget,
        ParsedCatchTarget,
        ParsedOffsetTarget,
        ParsedTypeArgumentTarget,
        ParsedFrame,
        ParsedObjectInfo,
        ParsedUninitializedInfo,
        ModuleHashInfo,
        ParsedModuleHash,
        ModuleRequireInfo,
        ParsedRequire,
        ModuleExportInfo,
        ParsedExport,
        ModuleOpenInfo,
        ParsedOpen,
        ModuleProvideInfo,
        ParsedProvide,
        RecordComponentInfo,
        ParsedComponent,
        UnboundComponent,
        BufferedField,
        BufferedMethod,
        ParsedField,
        MethodModel,
        CodeModel,
        ParsedMethod,
        AccessFlags,
        ParsedFlags,
        ClassEntry,
        Utf8Entry,
        ClassFileVersion,
        ParsedVersion,
        Superclass,
        ParsedSuperclass,
        Interfaces,
        ParsedInterfaces,
        Attribute,
        Attributes,
        AttributeMapper,
        StandardMapper,
        CharacterRangeInfo,
        ParsedCharacterRangeInfo,
        LineNumberInfo,
        ParsedLineNumberInfo,
        LocalVariableInfo,
        ParsedLocalVariableInfo,
        LocalVariableTypeInfo,
        ParsedLocalVariableTypeInfo,
        MethodParameterInfo,
        ParsedParameter,
        InnerClassInfo,
        ParsedInner,
        CustomAttribute,
        ClassReader,
        BufWriter,
        ClassFileTransform,
        ModuleConsumer,
        ChainedClassBuilder,
        ChainedFieldBuilder,
        ChainedMethodBuilder,
        ChainedCodeBuilder,
        TransformConsumer,
        ClassTransform,
        MethodTransform,
        FieldTransform,
        CodeTransform,
        ClassTransformImpl,
        MethodTransformImpl,
        FieldTransformImpl,
        CodeTransformImpl,
        ClassFileBuilder,
        ClassBuilder,
        DirectBuilder,
        FieldBuilder,
        DirectFieldBuilder,
        MethodBuilder,
        DirectMethodBuilder,
        CodeBuilder,
        BlockBuilder,
        BlockImpl,
        CatchBuilder,
        Catches,
        DirectCodeBuilder,
        GeneratedCode,
        BranchPatch,
        CatchRecord,
        Buffer,
        DefaultMapper,
        ParsedPool,
        Constable,
        Annotation,
        ParsedAnnotation,
        AnnotationElement,
        ParsedElement,
        AnnotationValue,
        OfConstant,
        ConstantDesc,
        ClassDesc,
        MethodTypeDesc,
        ClassSymbol,
        MethodSymbol,
        CompoundElement,
        AttributedElement,
        ClassFileElement,
        ClassElement,
        FieldElement,
        MethodElement,
        PoolEntry,
        LoadableConstantEntry,
        ConstantValueEntry,
        AnnotationConstantValueEntry,
        ConstantDescs,
        DynamicConstantDesc,
        EnumDesc,
        AnonymousDescriptor,
        DirectDescriptor,
        HandleKind,
        TypeDescriptor,
        OfField,
        OfMethod,
    ];

    pub(super) fn all() -> impl Iterator<Item = Self> {
        Self::ALL
            .iter()
            .copied()
            .chain((1..=5).map(LiteralEntry))
            .chain(A::ALL.iter().flat_map(|&a| [ValueType(a), ParsedValue(a)]))
            .chain(
                Kind::ALL
                    .iter()
                    .flat_map(|&kind| [AttributeType(kind), Bound(kind)]),
            )
    }

    pub(super) fn transform_impl(self) -> Option<Builtin> {
        Some(match self {
            ClassTransform => ClassTransformImpl.builtin(),
            MethodTransform => MethodTransformImpl.builtin(),
            FieldTransform => FieldTransformImpl.builtin(),
            CodeTransform => CodeTransformImpl.builtin(),
            _ => return None,
        })
    }

    fn builtin(self) -> Builtin {
        Builtin::ClassFileApi(self)
    }

    pub fn name(self) -> &'static str {
        match self {
            File => "java/lang/classfile/ClassFile",
            Context => "jdk/internal/classfile/impl/ClassFileImpl",
            ClassFileOption => "java/lang/classfile/ClassFile$Option",
            AttributeMapperOption => "java/lang/classfile/ClassFile$AttributeMapperOption",
            ParsedAttributeMapperOption => "unjw/internal/AttributeMapperOptionImpl",
            ClassHierarchyResolverOption => "java/lang/classfile/ClassFile$ClassHierarchyResolverOption",
            ParsedClassHierarchyResolverOption => "unjw/internal/ClassHierarchyResolverOptionImpl",
            ClassHierarchyResolver => "java/lang/classfile/ClassHierarchyResolver",
            ClassHierarchyInfo => "java/lang/classfile/ClassHierarchyResolver$ClassHierarchyInfo",
            HierarchyInfo => "unjw/internal/ClassHierarchyInfoImpl",
            HierarchyResolverImpl => "unjw/internal/ClassHierarchyResolverImpl",
            ClassModel => "java/lang/classfile/ClassModel",
            ParsedClass => "jdk/internal/classfile/impl/ClassImpl",
            FieldModel => "java/lang/classfile/FieldModel",
            ModuleBuilder => "java/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder",
            ModuleBuilderImpl => "jdk/internal/classfile/impl/ModuleAttributeBuilderImpl",
            FrameInfo => "java/lang/classfile/attribute/StackMapFrameInfo",
            VerificationInfo => "java/lang/classfile/attribute/StackMapFrameInfo$VerificationTypeInfo",
            ObjectInfo => "java/lang/classfile/attribute/StackMapFrameInfo$ObjectVerificationTypeInfo",
            UninitializedInfo => "java/lang/classfile/attribute/StackMapFrameInfo$UninitializedVerificationTypeInfo",
            TypeAnnotation => "java/lang/classfile/TypeAnnotation",
            TargetInfo => "java/lang/classfile/TypeAnnotation$TargetInfo",
            LocalVarTargetInfo => "java/lang/classfile/TypeAnnotation$LocalVarTargetInfo",
            TypePathComponent => "java/lang/classfile/TypeAnnotation$TypePathComponent",
            TypeParameterTarget => "java/lang/classfile/TypeAnnotation$TypeParameterTarget",
            SupertypeTarget => "java/lang/classfile/TypeAnnotation$SupertypeTarget",
            TypeParameterBoundTarget => "java/lang/classfile/TypeAnnotation$TypeParameterBoundTarget",
            EmptyTarget => "java/lang/classfile/TypeAnnotation$EmptyTarget",
            FormalParameterTarget => "java/lang/classfile/TypeAnnotation$FormalParameterTarget",
            ThrowsTarget => "java/lang/classfile/TypeAnnotation$ThrowsTarget",
            LocalVarTarget => "java/lang/classfile/TypeAnnotation$LocalVarTarget",
            CatchTarget => "java/lang/classfile/TypeAnnotation$CatchTarget",
            OffsetTarget => "java/lang/classfile/TypeAnnotation$OffsetTarget",
            TypeArgumentTarget => "java/lang/classfile/TypeAnnotation$TypeArgumentTarget",
            ParsedTypeAnnotation => "unjw/internal/classfile/TypeAnnotationImpl",
            ParsedLocalVarTargetInfo => "unjw/internal/classfile/LocalVarTargetInfoImpl",
            ParsedTypePathComponent => "unjw/internal/classfile/TypePathComponentImpl",
            ParsedTypeParameterTarget => "unjw/internal/classfile/TypeParameterTargetImpl",
            ParsedSupertypeTarget => "unjw/internal/classfile/SupertypeTargetImpl",
            ParsedTypeParameterBoundTarget => "unjw/internal/classfile/TypeParameterBoundTargetImpl",
            ParsedEmptyTarget => "unjw/internal/classfile/EmptyTargetImpl",
            ParsedFormalParameterTarget => "unjw/internal/classfile/FormalParameterTargetImpl",
            ParsedThrowsTarget => "unjw/internal/classfile/ThrowsTargetImpl",
            ParsedLocalVarTarget => "unjw/internal/classfile/LocalVarTargetImpl",
            ParsedCatchTarget => "unjw/internal/classfile/CatchTargetImpl",
            ParsedOffsetTarget => "unjw/internal/classfile/OffsetTargetImpl",
            ParsedTypeArgumentTarget => "unjw/internal/classfile/TypeArgumentTargetImpl",
            ParsedFrame => "jdk/internal/classfile/impl/StackMapDecoder$StackMapFrameImpl",
            ParsedObjectInfo => "jdk/internal/classfile/impl/StackMapDecoder$ObjectVerificationTypeInfoImpl",
            ParsedUninitializedInfo => "jdk/internal/classfile/impl/StackMapDecoder$UninitializedVerificationTypeInfoImpl",
            ModuleHashInfo => "java/lang/classfile/attribute/ModuleHashInfo",
            ParsedModuleHash => "jdk/internal/classfile/impl/UnboundAttribute$UnboundModuleHashInfo",
            ModuleRequireInfo => "java/lang/classfile/attribute/ModuleRequireInfo",
            ParsedRequire => "jdk/internal/classfile/impl/UnboundAttribute$UnboundModuleRequiresInfo",
            ModuleExportInfo => "java/lang/classfile/attribute/ModuleExportInfo",
            ParsedExport => "jdk/internal/classfile/impl/UnboundAttribute$UnboundModuleExportInfo",
            ModuleOpenInfo => "java/lang/classfile/attribute/ModuleOpenInfo",
            ParsedOpen => "jdk/internal/classfile/impl/UnboundAttribute$UnboundModuleOpenInfo",
            ModuleProvideInfo => "java/lang/classfile/attribute/ModuleProvideInfo",
            ParsedProvide => "jdk/internal/classfile/impl/UnboundAttribute$UnboundModuleProvideInfo",
            RecordComponentInfo => "java/lang/classfile/attribute/RecordComponentInfo",
            ParsedComponent => "jdk/internal/classfile/impl/BoundRecordComponentInfo",
            UnboundComponent => "jdk/internal/classfile/impl/UnboundAttribute$UnboundRecordComponentInfo",
            BufferedField => "unjw/internal/BufferedField",
            BufferedMethod => "unjw/internal/BufferedMethod",
            ParsedField => "jdk/internal/classfile/impl/FieldImpl",
            MethodModel => "java/lang/classfile/MethodModel",
            CodeModel => "java/lang/classfile/CodeModel",
            ParsedMethod => "jdk/internal/classfile/impl/MethodImpl",
            AccessFlags => "java/lang/classfile/AccessFlags",
            ParsedFlags => "jdk/internal/classfile/impl/AccessFlagsImpl",
            ClassEntry => "java/lang/classfile/constantpool/ClassEntry",
            Utf8Entry => "java/lang/classfile/constantpool/Utf8Entry",
            ClassFileVersion => "java/lang/classfile/ClassFileVersion",
            ParsedVersion => "jdk/internal/classfile/impl/ClassFileVersionImpl",
            Superclass => "java/lang/classfile/Superclass",
            ParsedSuperclass => "jdk/internal/classfile/impl/SuperclassImpl",
            Interfaces => "java/lang/classfile/Interfaces",
            ParsedInterfaces => "jdk/internal/classfile/impl/InterfacesImpl",
            Attribute => "java/lang/classfile/Attribute",
            Attributes => "java/lang/classfile/Attributes",
            AttributeMapper => "java/lang/classfile/AttributeMapper",
            StandardMapper => "unjw/internal/StandardAttributeMapper",
            CharacterRangeInfo => "java/lang/classfile/attribute/CharacterRangeInfo",
            ParsedCharacterRangeInfo => "jdk/internal/classfile/impl/UnboundAttribute$UnboundCharacterRangeInfo",
            LineNumberInfo => "java/lang/classfile/attribute/LineNumberInfo",
            ParsedLineNumberInfo => "jdk/internal/classfile/impl/UnboundAttribute$UnboundLineNumberInfo",
            LocalVariableInfo => "java/lang/classfile/attribute/LocalVariableInfo",
            ParsedLocalVariableInfo => "jdk/internal/classfile/impl/UnboundAttribute$UnboundLocalVariableInfo",
            LocalVariableTypeInfo => "java/lang/classfile/attribute/LocalVariableTypeInfo",
            ParsedLocalVariableTypeInfo => "jdk/internal/classfile/impl/UnboundAttribute$UnboundLocalVariableTypeInfo",
            MethodParameterInfo => "java/lang/classfile/attribute/MethodParameterInfo",
            ParsedParameter => "jdk/internal/classfile/impl/UnboundAttribute$UnboundMethodParameterInfo",
            InnerClassInfo => "java/lang/classfile/attribute/InnerClassInfo",
            CustomAttribute => "java/lang/classfile/CustomAttribute",
            ClassReader => "java/lang/classfile/ClassReader",
            BufWriter => "java/lang/classfile/BufWriter",
            ClassFileTransform => "java/lang/classfile/ClassFileTransform",
            ModuleConsumer => "unjw/internal/ModuleConsumer",
            ChainedClassBuilder => "jdk/internal/classfile/impl/ChainedClassBuilder",
            ChainedFieldBuilder => "jdk/internal/classfile/impl/ChainedFieldBuilder",
            ChainedMethodBuilder => "jdk/internal/classfile/impl/ChainedMethodBuilder",
            ChainedCodeBuilder => "jdk/internal/classfile/impl/ChainedCodeBuilder",
            TransformConsumer => "unjw/internal/TransformConsumer",
            ClassTransform => "java/lang/classfile/ClassTransform",
            MethodTransform => "java/lang/classfile/MethodTransform",
            FieldTransform => "java/lang/classfile/FieldTransform",
            CodeTransform => "java/lang/classfile/CodeTransform",
            ClassTransformImpl => "unjw/internal/ClassTransformImpl",
            MethodTransformImpl => "unjw/internal/MethodTransformImpl",
            FieldTransformImpl => "unjw/internal/FieldTransformImpl",
            CodeTransformImpl => "unjw/internal/CodeTransformImpl",
            ClassFileBuilder => "java/lang/classfile/ClassFileBuilder",
            ClassBuilder => "java/lang/classfile/ClassBuilder",
            MethodBuilder => "java/lang/classfile/MethodBuilder",
            DirectMethodBuilder => "jdk/internal/classfile/impl/DirectMethodBuilder",
            CodeBuilder => "java/lang/classfile/CodeBuilder",
            BlockBuilder => "java/lang/classfile/CodeBuilder$BlockCodeBuilder",
            BlockImpl => "jdk/internal/classfile/impl/BlockCodeBuilderImpl",
            CatchBuilder => "java/lang/classfile/CodeBuilder$CatchBuilder",
            Catches => "jdk/internal/classfile/impl/CatchBuilderImpl",
            DirectCodeBuilder => "jdk/internal/classfile/impl/DirectCodeBuilder",
            GeneratedCode => "unjw/internal/GeneratedCode",
            BranchPatch => "unjw/internal/BranchPatch",
            CatchRecord => "unjw/internal/CatchRecord",
            FieldBuilder => "java/lang/classfile/FieldBuilder",
            DirectFieldBuilder => "jdk/internal/classfile/impl/DirectFieldBuilder",
            DirectBuilder => "jdk/internal/classfile/impl/DirectClassBuilder",
            Buffer => "jdk/internal/classfile/impl/BufWriterImpl",
            DefaultMapper => "unjw/internal/EmptyAttributeMapping",
            ParsedPool => "jdk/internal/classfile/impl/ClassReaderImpl",
            ParsedInner => "jdk/internal/classfile/impl/UnboundAttribute$UnboundInnerClassInfo",
            AttributeType(kind) => kind.interface(),
            Bound(kind) => kind.implementation(),
            Constable => "java/lang/constant/Constable",
            Annotation => "java/lang/classfile/Annotation",
            ParsedAnnotation => "unjw/internal/ParsedAnnotation",
            AnnotationElement => "java/lang/classfile/AnnotationElement",
            ParsedElement => "unjw/internal/ParsedElement",
            AnnotationValue => "java/lang/classfile/AnnotationValue",
            OfConstant => "java/lang/classfile/AnnotationValue$OfConstant",
            ValueType(a) => a.name(),
            ParsedValue(a) => a.implementation(),
            ConstantDesc => "java/lang/constant/ConstantDesc",
            ConstantDescs => "java/lang/constant/ConstantDescs",
            DynamicConstantDesc => "java/lang/constant/DynamicConstantDesc",
            EnumDesc => "java/lang/Enum$EnumDesc",
            AnonymousDescriptor => "java/lang/constant/DynamicConstantDesc$AnonymousDynamicConstantDesc",
            HandleKind => "java/lang/constant/DirectMethodHandleDesc$Kind",
            DirectDescriptor => "java/lang/constant/DirectMethodHandleDescImpl",
            TypeDescriptor => "java/lang/invoke/TypeDescriptor",
            OfField => "java/lang/invoke/TypeDescriptor$OfField",
            OfMethod => "java/lang/invoke/TypeDescriptor$OfMethod",
            ClassDesc => "java/lang/constant/ClassDesc",
            MethodTypeDesc => "java/lang/constant/MethodTypeDesc",
            ClassSymbol => "unjw/internal/ClassSymbol",
            MethodSymbol => "unjw/internal/MethodSymbol",
            CompoundElement => "java/lang/classfile/CompoundElement",
            AttributedElement => "java/lang/classfile/AttributedElement",
            ClassFileElement => "java/lang/classfile/ClassFileElement",
            ClassElement => "java/lang/classfile/ClassElement",
            FieldElement => "java/lang/classfile/FieldElement",
            MethodElement => "java/lang/classfile/MethodElement",
            PoolEntry => "java/lang/classfile/constantpool/PoolEntry",
            ConstantValueEntry => "java/lang/classfile/constantpool/ConstantValueEntry",
            LiteralEntry(k) => pool::NAMES[(k - 1) as usize],
            LoadableConstantEntry => "java/lang/classfile/constantpool/LoadableConstantEntry",
            AnnotationConstantValueEntry => {
                "java/lang/classfile/constantpool/AnnotationConstantValueEntry"
            }
        }
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                HandleKind => FINAL | crate::java::classfile::ENUM,
                DynamicConstantDesc | CustomAttribute => ABSTRACT,
                EnumDesc | AnonymousDescriptor | DirectDescriptor => FINAL,
                ConstantDescs | Attributes | StandardMapper | ClassSymbol | MethodSymbol
                | Context | ParsedClass | BufferedField | BufferedMethod | ParsedField | ParsedMethod | ParsedComponent | UnboundComponent
                | ParsedTypeAnnotation
                | ParsedLocalVarTargetInfo
                | ParsedTypePathComponent
                | ParsedTypeParameterTarget
                | ParsedSupertypeTarget
                | ParsedTypeParameterBoundTarget
                | ParsedEmptyTarget
                | ParsedFormalParameterTarget
                | ParsedThrowsTarget
                | ParsedLocalVarTarget
                | ParsedCatchTarget
                | ParsedOffsetTarget
                | ParsedTypeArgumentTarget
                | ParsedFrame | ParsedObjectInfo | ParsedUninitializedInfo
                | ModuleBuilderImpl | ParsedModuleHash | ParsedRequire | ParsedExport | ParsedOpen | ParsedProvide
                | ParsedFlags | ParsedVersion
                | ParsedSuperclass | ParsedInterfaces | ParsedCharacterRangeInfo | ParsedLineNumberInfo | ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo | ParsedParameter | ParsedInner | ParsedPool | DefaultMapper | Buffer | ChainedClassBuilder | ChainedFieldBuilder | ChainedMethodBuilder | ChainedCodeBuilder | ModuleConsumer | TransformConsumer | ClassTransformImpl | MethodTransformImpl | FieldTransformImpl | CodeTransformImpl | DirectBuilder | DirectFieldBuilder | DirectMethodBuilder | DirectCodeBuilder | BlockImpl | Catches | GeneratedCode | BranchPatch | CatchRecord | Bound(_)
                | ParsedAnnotation | ParsedElement | ParsedValue(_)
                | ParsedAttributeMapperOption | ParsedClassHierarchyResolverOption
                | HierarchyInfo | HierarchyResolverImpl => FINAL,
                _ => INTERFACE | ABSTRACT,
            }
    }

    pub fn interfaces(self) -> Vec<Builtin> {
        match self {
            ClassFileVersion | Superclass | Interfaces => vec![ClassElement.builtin()],
            ParsedAnnotation => vec![Annotation.builtin()],
            ParsedElement => vec![AnnotationElement.builtin()],
            ParsedValue(a) => vec![ValueType(a).builtin()],
            OfConstant | ValueType(A::Class | A::Enum | A::Annotation | A::Array) => {
                vec![AnnotationValue.builtin()]
            }
            ValueType(_) => vec![OfConstant.builtin()],
            ParsedCharacterRangeInfo => vec![CharacterRangeInfo.builtin()],
            ParsedLineNumberInfo => vec![LineNumberInfo.builtin()],
            ParsedLocalVariableInfo => vec![LocalVariableInfo.builtin()],
            ParsedLocalVariableTypeInfo => vec![LocalVariableTypeInfo.builtin()],
            ParsedParameter => vec![MethodParameterInfo.builtin()],
            CustomAttribute => vec![
                Attribute.builtin(),
                Builtin::by_name("java/lang/classfile/CodeElement").expect("CodeElement"),
                ClassElement.builtin(), MethodElement.builtin(), FieldElement.builtin(),
            ],
            ChainedClassBuilder => vec![ClassBuilder.builtin()],
            ChainedFieldBuilder => vec![FieldBuilder.builtin()],
            ChainedMethodBuilder => vec![MethodBuilder.builtin()],
            ChainedCodeBuilder => vec![CodeBuilder.builtin()],
            ModuleConsumer | TransformConsumer => vec![Builtin::Sam(super::sam::CONSUMER)],
            ClassTransform | FieldTransform | MethodTransform | CodeTransform => vec![ClassFileTransform.builtin()],
            ClassTransformImpl => vec![ClassTransform.builtin()],
            MethodTransformImpl => vec![MethodTransform.builtin()],
            FieldTransformImpl => vec![FieldTransform.builtin()],
            CodeTransformImpl => vec![CodeTransform.builtin()],
            ClassFileBuilder => vec![Builtin::Sam(super::sam::CONSUMER)],
            ClassBuilder => vec![ClassFileBuilder.builtin()],
            MethodBuilder => vec![ClassFileBuilder.builtin()],
            DirectMethodBuilder => vec![MethodBuilder.builtin()],
            CodeBuilder => vec![ClassFileBuilder.builtin()],
            BlockBuilder => vec![CodeBuilder.builtin()],
            BlockImpl => vec![BlockBuilder.builtin()],
            Catches => vec![CatchBuilder.builtin()],
            DirectCodeBuilder => vec![CodeBuilder.builtin()],
            GeneratedCode => vec![Attribute.builtin(),MethodElement.builtin()],
            FieldBuilder => vec![ClassFileBuilder.builtin()],
            DirectFieldBuilder => vec![FieldBuilder.builtin()],
            DirectBuilder => vec![ClassBuilder.builtin()],
            Buffer => vec![BufWriter.builtin()],
            ParsedPool => vec![ClassReader.builtin()],
            DefaultMapper => vec![Builtin::by_name("java/util/function/Function").expect("Function")],
            ClassReader => vec![Builtin::MemberEntry(super::memberentry::Class::ConstantPool)],
            ParsedInner => vec![InnerClassInfo.builtin()],
            ParsedVersion => vec![ClassFileVersion.builtin()],
            ParsedSuperclass => vec![Superclass.builtin()],
            ParsedInterfaces => vec![Interfaces.builtin()],
            StandardMapper => vec![AttributeMapper.builtin()],
            Attribute => vec![ClassFileElement.builtin()],
            AttributeType(kind) => elements::interfaces(kind),
            Bound(kind) => vec![AttributeType(kind).builtin()],
            ClassSymbol => vec![ClassDesc.builtin()],
            MethodSymbol => vec![MethodTypeDesc.builtin()],
            OfField | OfMethod => vec![TypeDescriptor.builtin()],
            DynamicConstantDesc => vec![ConstantDesc.builtin()],
            DirectDescriptor => vec![constants::DIRECT],
            ClassDesc => vec![ConstantDesc.builtin(), OfField.builtin()],
            MethodTypeDesc => vec![ConstantDesc.builtin(), OfMethod.builtin()],
            Context => vec![File.builtin()],
            AttributeMapperOption | ClassHierarchyResolverOption => vec![ClassFileOption.builtin()],
            ParsedAttributeMapperOption => vec![AttributeMapperOption.builtin()],
            ParsedClassHierarchyResolverOption => vec![ClassHierarchyResolverOption.builtin()],
            HierarchyInfo => vec![ClassHierarchyInfo.builtin()],
            HierarchyResolverImpl => vec![ClassHierarchyResolver.builtin()],
            ParsedClass => vec![ClassModel.builtin()],
            ModuleBuilderImpl => vec![ModuleBuilder.builtin()],
            ParsedTypeAnnotation => vec![TypeAnnotation.builtin()],
            ParsedLocalVarTargetInfo => vec![LocalVarTargetInfo.builtin()],
            ParsedTypePathComponent => vec![TypePathComponent.builtin()],
            ParsedTypeParameterTarget => vec![TypeParameterTarget.builtin()],
            ParsedSupertypeTarget => vec![SupertypeTarget.builtin()],
            ParsedTypeParameterBoundTarget => vec![TypeParameterBoundTarget.builtin()],
            ParsedEmptyTarget => vec![EmptyTarget.builtin()],
            ParsedFormalParameterTarget => vec![FormalParameterTarget.builtin()],
            ParsedThrowsTarget => vec![ThrowsTarget.builtin()],
            ParsedLocalVarTarget => vec![LocalVarTarget.builtin()],
            ParsedCatchTarget => vec![CatchTarget.builtin()],
            ParsedOffsetTarget => vec![OffsetTarget.builtin()],
            ParsedTypeArgumentTarget => vec![TypeArgumentTarget.builtin()],
            TypeParameterTarget | SupertypeTarget | TypeParameterBoundTarget | EmptyTarget | FormalParameterTarget | ThrowsTarget | LocalVarTarget | CatchTarget | OffsetTarget | TypeArgumentTarget => vec![TargetInfo.builtin()],
            ParsedFrame => vec![FrameInfo.builtin()],
            ObjectInfo | UninitializedInfo => vec![VerificationInfo.builtin()],
            ParsedObjectInfo => vec![ObjectInfo.builtin()],
            ParsedUninitializedInfo => vec![UninitializedInfo.builtin()],
            ParsedModuleHash => vec![ModuleHashInfo.builtin()],
            ParsedRequire => vec![ModuleRequireInfo.builtin()],
            ParsedExport => vec![ModuleExportInfo.builtin()],
            ParsedOpen => vec![ModuleOpenInfo.builtin()],
            ParsedProvide => vec![ModuleProvideInfo.builtin()],
            RecordComponentInfo => vec![AttributedElement.builtin()],
            ParsedComponent | UnboundComponent => vec![RecordComponentInfo.builtin()],
            BufferedField | ParsedField => vec![FieldModel.builtin()],
            BufferedMethod | ParsedMethod => vec![MethodModel.builtin()],
            ParsedFlags => vec![AccessFlags.builtin()],
            ClassModel => vec![CompoundElement.builtin(), AttributedElement.builtin()],
            CodeModel => vec![
                CompoundElement.builtin(),
                AttributedElement.builtin(),
                MethodElement.builtin(),
            ],
            FieldModel | MethodModel => vec![
                CompoundElement.builtin(),
                AttributedElement.builtin(),
                ClassElement.builtin(),
            ],
            AccessFlags => vec![
                ClassElement.builtin(),
                MethodElement.builtin(),
                FieldElement.builtin(),
            ],
            CompoundElement => vec![
                ClassFileElement.builtin(),
                Builtin::Collections(Collection::Iterable),
            ],
            AttributedElement | ClassElement | FieldElement | MethodElement => {
                vec![ClassFileElement.builtin()]
            }
            LiteralEntry(5) => vec![ConstantValueEntry.builtin()],
            LiteralEntry(_) => vec![AnnotationConstantValueEntry.builtin(), ConstantValueEntry.builtin()],
            ConstantValueEntry | ClassEntry => vec![LoadableConstantEntry.builtin()],
            Utf8Entry => vec![
                Builtin::Language(language::Class::CharSequence),
                AnnotationConstantValueEntry.builtin(),
            ],
            LoadableConstantEntry | AnnotationConstantValueEntry => vec![PoolEntry.builtin()],
            _ => Vec::new(),
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            ParsedAnnotation | ParsedElement | ParsedValue(_) => &[STATE_TYPE, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            StandardMapper => &[PAYLOAD, ValType::I32, ValType::I32],
            Context => &[PAYLOAD; options::COUNT],
            ParsedAttributeMapperOption | ParsedClassHierarchyResolverOption => &[PAYLOAD],
            HierarchyInfo => &[ValType::I32, PAYLOAD],
            HierarchyResolverImpl => &[ValType::I32, PAYLOAD, PAYLOAD],
            ParsedCharacterRangeInfo => &[ValType::I32; 5],
            ParsedLineNumberInfo => &[ValType::I32; 2],
            ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            ModuleBuilderImpl => &[PAYLOAD,ValType::I32,PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD],
            ParsedRequire | ParsedExport | ParsedOpen => &[ValType::I32, PAYLOAD, PAYLOAD],
            ParsedTypeAnnotation => &[PAYLOAD; 3],
            ParsedTypePathComponent => &[PAYLOAD, ValType::I32],
            ParsedLocalVarTargetInfo => &[PAYLOAD,PAYLOAD,ValType::I32],
            ParsedTypeParameterTarget | ParsedSupertypeTarget | ParsedTypeParameterBoundTarget | ParsedEmptyTarget | ParsedFormalParameterTarget | ParsedThrowsTarget | ParsedLocalVarTarget | ParsedCatchTarget | ParsedOffsetTarget | ParsedTypeArgumentTarget => &[PAYLOAD,ValType::I32,ValType::I32,PAYLOAD],
            ParsedFrame => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            ParsedObjectInfo | ParsedUninitializedInfo => &[PAYLOAD],
            Bound(Kind::RuntimeVisibleTypeAnnotations | Kind::RuntimeInvisibleTypeAnnotations) =>
                &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Bound(k) if attributes::has_class_model(k) => &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            Bound(Kind::StackMapTable | Kind::EnclosingMethod | Kind::BootstrapMethods) => &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            ParsedModuleHash | ParsedProvide => &[PAYLOAD; 2],
            Bound(Kind::ModuleHashes) => &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            Bound(Kind::ModuleResolution) => &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, ValType::I32],
            Bound(Kind::Module) => &[
                PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD,
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32,
            ],
            ParsedParameter => &[ValType::I32, PAYLOAD],
            CustomAttribute => &[PAYLOAD],
            ChainedClassBuilder | ChainedFieldBuilder | ChainedMethodBuilder | ChainedCodeBuilder | ModuleConsumer | TransformConsumer => &[PAYLOAD; 2],
            ClassTransformImpl | FieldTransformImpl | MethodTransformImpl | CodeTransformImpl => &[PAYLOAD; 9],
            DirectBuilder => &generate::FIELDS,
            BlockImpl => &[PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,ValType::I32],
            Catches => &[PAYLOAD,PAYLOAD,PAYLOAD,PAYLOAD,ValType::I32,PAYLOAD],
            DirectCodeBuilder => &generate::body::FIELDS,
            BufferedField | BufferedMethod => &[PAYLOAD;4],
            GeneratedCode => &[PAYLOAD],
            CatchRecord => &[PAYLOAD;5],
            BranchPatch => &[PAYLOAD,PAYLOAD,ValType::I32,ValType::I32,ValType::I32],
            DirectFieldBuilder | DirectMethodBuilder => &generate::MEMBER_FIELDS,
            Buffer => &generate::writer::FIELDS,
            ParsedPool => &[PAYLOAD; 3],
            ParsedInner => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            Bound(Kind::Unknown | Kind::SourceDebugExtension) => &[
                PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD, ValType::I32
            ],
            Bound(k) if attributes::cached_kind(k) => {
                &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32, PAYLOAD]
            }
            ParsedVersion => &[ValType::I32; 2],
            ParsedSuperclass | ParsedInterfaces => &[PAYLOAD],
            Bound(Kind::Code) => &[
                PAYLOAD,
                STATE_TYPE,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32, // Code attribute payload offset
            ],
            Bound(_) => &[PAYLOAD, STATE_TYPE, ValType::I32, ValType::I32],
            ParsedClass => &[
                STATE_TYPE, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                PAYLOAD, PAYLOAD,
            ],
            UnboundComponent => &[PAYLOAD; 3],
            ParsedComponent | ParsedField | ParsedMethod => {
                &[STATE_TYPE, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]
            }
            ParsedFlags => &[ValType::I32, PAYLOAD, PAYLOAD],
            DynamicConstantDesc => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            HandleKind => &[ValType::I32; 2],
            DirectDescriptor => &[PAYLOAD; 5],
            MethodSymbol => &[PAYLOAD; 4],
            ClassSymbol => &[PAYLOAD],
            _ => &[],
        }
    }

    fn flag_methods(self) -> (&'static str, &'static str) {
        match self {
            AttributeType(Kind::Module) => ("moduleFlagsMask", "MODULE"),
            ModuleRequireInfo => ("requiresFlagsMask", "MODULE_REQUIRES"),
            ModuleExportInfo => ("exportsFlagsMask", "MODULE_EXPORTS"),
            ModuleOpenInfo => ("opensFlagsMask", "MODULE_OPENS"),
            MethodParameterInfo => ("flagsMask", "METHOD_PARAMETER"),
            InnerClassInfo => ("flagsMask", "INNER_CLASS"),
            _ => unreachable!("not a flag-bearing attribute"),
        }
    }

    fn category(self) -> i32 {
        match self {
            ParsedClass => abi::CLASS,
            ParsedComponent => abi::COMPONENT,
            ParsedField => abi::FIELD,
            ParsedMethod => abi::METHOD,
            Bound(Kind::Code) => abi::CODE,
            _ => unreachable!("model category"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Of,
    OptionOp(options::Op),
    AttributeOp(attributes::Op),
    DebugTable(debug_tables::Op),
    Pool(pool::Op),
    Handles(handles::Op),
    BootstrapFactory(bool),
    DescriptorValue(&'static str),
    Latest(bool),
    Abstract,
    Parse,
    Verify(verify::Input),
    Version(i32),
    ModuleInfo,
    ModelFlags,
    NewVersion,
    Read(Op),
    AnnotationFactory(annotation_factory::Factory),
    Symbol(i32),
    MemberSymbol(Class),
    Parameters(bool),
    SymbolEquality(bool),
    Resolve(bool),
    TypedResolution,
    Bridge(bridges::Bridge),
    Compose(i32),
    VarargsAbstract,
    InfoRows(bool),
    Transform(generate::transform::Op),
    Generate(generate::Op),
    Write(generate::writer::Op),
    Emit(generate::body::Op),
    Custom(custom::Op),
    Reader(reader::Op),
    ParsedPoolOp(parsed_pool::Op),
    TypeUse(type_use::Op),
    Nesting(nesting::Op),
    StackMap(stack_maps::Op),
    ModuleBuilderOp(BuilderOp),
    ModuleOp(modules::Op),
    Parameter(parameters::Op),
    InfoFlags,
    InfoHas,
    DebugString,
    Elements,
    Attributes,
    MapperFactory(Kind),
    SingleAttribute,
    Mapper,
    Find(bool),
    Traverse(&'static str, &'static str),
    CodeNumber(i32),
    Code(&'static str),
    ClassName(bool),
    List(i32, u32),
    Parent,
    MemberText(bool),
    Field(u32),
    Mask,
    Flags,
    HasFlag,
}

impl Method {
    // A block owns labels and a local allocator, but all instructions are
    // emitted by its enclosing method's single terminal builder.
    pub(super) fn find(class: Class, name: &str, desc: &str) -> Option<Self> {
        Self::operation(class,name,desc).or_else(|| {
            if matches!(class, ChainedClassBuilder | ChainedFieldBuilder | ChainedMethodBuilder | ChainedCodeBuilder) {
                return generate::transform::chained_method(class,name,desc);
            }
            if class != BlockImpl {return None;}
            Self::operation_signatures(CodeBuilder).find(|&pair|pair==(name,desc))
                .map(|(n,d)|Self::Emit(generate::body::Op::Forward(n,d)))
        })
    }
    runtime_methods! {
        [pub(super) fn] class, name, desc => Self;
        (AttributeType(Kind::ConstantValue),"constant","()Ljava/lang/classfile/constantpool/ConstantValueEntry;")=>Self::Abstract,
        (AttributeType(Kind::ConstantValue),"of","(Ljava/lang/classfile/constantpool/ConstantValueEntry;)Ljava/lang/classfile/attribute/ConstantValueAttribute;")=>Self::Pool(pool::Op::Factory(false)),
        (AttributeType(Kind::ConstantValue),"of","(Ljava/lang/constant/ConstantDesc;)Ljava/lang/classfile/attribute/ConstantValueAttribute;")=>Self::Pool(pool::Op::Factory(true)),
        (Bound(Kind::ConstantValue),"constant","()Ljava/lang/classfile/constantpool/ConstantValueEntry;")=>Self::Pool(pool::Op::Attribute),
        (AnnotationConstantValueEntry | ConstantValueEntry,"constantValue","()Ljava/lang/constant/ConstantDesc;")=>Self::Abstract,
        (LiteralEntry(1),"intValue","()I")=>Self::Abstract,
        (LiteralEntry(2),"longValue","()J")=>Self::Abstract,
        (LiteralEntry(3),"floatValue","()F")=>Self::Abstract,
        (LiteralEntry(4),"doubleValue","()D")=>Self::Abstract,
        (LiteralEntry(5),"stringValue",TEXT)=>Self::Abstract,
        (LiteralEntry(5),"utf8",UTF8)=>Self::Abstract,
        (LiteralEntry(5),"equalsString","(Ljava/lang/String;)Z")=>Self::Abstract,
        (LiteralEntry(1..=4),"typeKind","()Ljava/lang/classfile/TypeKind;")=>Self::Pool(pool::Op::Type),
        (PoolEntry, "index" | "tag" | "width", "()I") => Self::Abstract,
        (PoolEntry, "constantPool", "()Ljava/lang/classfile/constantpool/ConstantPool;") => Self::Abstract,
        (LoadableConstantEntry, "constantValue", "()Ljava/lang/constant/ConstantDesc;") => Self::Abstract,
        (LoadableConstantEntry, "typeKind", "()Ljava/lang/classfile/TypeKind;") => Self::Abstract,
        (TypeDescriptor, "descriptorString", TEXT) => Self::Abstract,
        (OfField, "isArray" | "isPrimitive", "()Z") => Self::Abstract,
        (OfField, "componentType" | "arrayType", "()Ljava/lang/invoke/TypeDescriptor$OfField;") => Self::Abstract,
        (OfMethod, "parameterCount", "()I") => Self::Abstract,
        (OfMethod, "parameterList", LIST) => Self::Abstract,
        (OfMethod, "returnType", "()Ljava/lang/invoke/TypeDescriptor$OfField;") => Self::Abstract,
        (OfMethod, "parameterType", "(I)Ljava/lang/invoke/TypeDescriptor$OfField;") => Self::Abstract,
        (OfMethod, "parameterArray", "()[Ljava/lang/invoke/TypeDescriptor$OfField;") => Self::Abstract,
        (OfMethod, "changeReturnType", "(Ljava/lang/invoke/TypeDescriptor$OfField;)Ljava/lang/invoke/TypeDescriptor$OfMethod;") => Self::Abstract,
        (OfMethod, "changeParameterType", "(ILjava/lang/invoke/TypeDescriptor$OfField;)Ljava/lang/invoke/TypeDescriptor$OfMethod;") => Self::Abstract,
        (OfMethod, "dropParameterTypes", "(II)Ljava/lang/invoke/TypeDescriptor$OfMethod;") => Self::Abstract,
        (OfMethod, "insertParameterTypes", "(I[Ljava/lang/invoke/TypeDescriptor$OfField;)Ljava/lang/invoke/TypeDescriptor$OfMethod;") => Self::VarargsAbstract,
        (AttributeType(Kind::Unknown | Kind::SourceDebugExtension),"contents","()[B")=>Self::Abstract,
        (Bound(Kind::Unknown | Kind::SourceDebugExtension),"contents","()[B")=>Self::AttributeOp(attributes::Op::Contents),
        (AttributeType(Kind::AnnotationDefault),"of","(Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/attribute/AnnotationDefaultAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (TypeAnnotation,"targetInfo","()Ljava/lang/classfile/TypeAnnotation$TargetInfo;")=>Self::Abstract,
        (ParsedTypeAnnotation,"targetInfo","()Ljava/lang/classfile/TypeAnnotation$TargetInfo;")=>Self::Field(0),
        (TypeAnnotation,"targetPath","()Ljava/util/List;")=>Self::Abstract,
        (ParsedTypeAnnotation,"targetPath","()Ljava/util/List;")=>Self::Field(1),
        (TypeAnnotation,"annotation","()Ljava/lang/classfile/Annotation;")=>Self::Abstract,
        (ParsedTypeAnnotation,"annotation","()Ljava/lang/classfile/Annotation;")=>Self::Field(2),
        (TypeAnnotation,"of","(Ljava/lang/classfile/TypeAnnotation$TargetInfo;Ljava/util/List;Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/TypeAnnotation;")=>Self::TypeUse(type_use::Op::Create),
        (TypePathComponent,"typePathKind","()Ljava/lang/classfile/TypeAnnotation$TypePathComponent$Kind;")=>Self::Abstract,
        (ParsedTypePathComponent,"typePathKind","()Ljava/lang/classfile/TypeAnnotation$TypePathComponent$Kind;")=>Self::Field(0),
        (TypePathComponent,"typeArgumentIndex","()I")=>Self::Abstract,
        (ParsedTypePathComponent,"typeArgumentIndex","()I")=>Self::Field(1),
        (TypePathComponent,"of","(Ljava/lang/classfile/TypeAnnotation$TypePathComponent$Kind;I)Ljava/lang/classfile/TypeAnnotation$TypePathComponent;")=>Self::TypeUse(type_use::Op::Path),
        (LocalVarTargetInfo,"startLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (ParsedLocalVarTargetInfo,"startLabel","()Ljava/lang/classfile/Label;")=>Self::Field(0),
        (LocalVarTargetInfo,"endLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (ParsedLocalVarTargetInfo,"endLabel","()Ljava/lang/classfile/Label;")=>Self::Field(1),
        (LocalVarTargetInfo,"index","()I")=>Self::Abstract,
        (ParsedLocalVarTargetInfo,"index","()I")=>Self::Field(2),
        (LocalVarTargetInfo,"of","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$LocalVarTargetInfo;")=>Self::TypeUse(type_use::Op::Range),
        (TargetInfo,"targetType","()Ljava/lang/classfile/TypeAnnotation$TargetType;")=>Self::Abstract,
        (TargetInfo,"size","()I")=>Self::TypeUse(type_use::Op::Size),
        (ParsedLocalVarTarget,"size","()I")=>Self::TypeUse(type_use::Op::RangeSize),
        (ParsedTypeParameterTarget | ParsedSupertypeTarget | ParsedTypeParameterBoundTarget | ParsedEmptyTarget | ParsedFormalParameterTarget | ParsedThrowsTarget | ParsedLocalVarTarget | ParsedCatchTarget | ParsedOffsetTarget | ParsedTypeArgumentTarget,"targetType","()Ljava/lang/classfile/TypeAnnotation$TargetType;")=>Self::Field(0),
        (TypeParameterTarget,"typeParameterIndex","()I")=>Self::Abstract,
        (ParsedTypeParameterTarget,"typeParameterIndex","()I")=>Self::Field(1),
        (SupertypeTarget,"supertypeIndex","()I")=>Self::Abstract,
        (ParsedSupertypeTarget,"supertypeIndex","()I")=>Self::Field(1),
        (TypeParameterBoundTarget,"typeParameterIndex","()I")=>Self::Abstract,
        (ParsedTypeParameterBoundTarget,"typeParameterIndex","()I")=>Self::Field(1),
        (FormalParameterTarget,"formalParameterIndex","()I")=>Self::Abstract,
        (ParsedFormalParameterTarget,"formalParameterIndex","()I")=>Self::Field(1),
        (ThrowsTarget,"throwsTargetIndex","()I")=>Self::Abstract,
        (ParsedThrowsTarget,"throwsTargetIndex","()I")=>Self::Field(1),
        (LocalVarTarget,"table","()Ljava/util/List;")=>Self::Abstract,
        (ParsedLocalVarTarget,"table","()Ljava/util/List;")=>Self::Field(3),
        (CatchTarget,"exceptionTableIndex","()I")=>Self::Abstract,
        (ParsedCatchTarget,"exceptionTableIndex","()I")=>Self::Field(1),
        (OffsetTarget,"target","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (ParsedOffsetTarget,"target","()Ljava/lang/classfile/Label;")=>Self::Field(3),
        (TypeArgumentTarget,"target","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (ParsedTypeArgumentTarget,"target","()Ljava/lang/classfile/Label;")=>Self::Field(3),
        (TypeParameterBoundTarget,"boundIndex","()I")=>Self::Abstract,
        (ParsedTypeParameterBoundTarget,"boundIndex","()I")=>Self::Field(2),
        (TypeArgumentTarget,"typeArgumentIndex","()I")=>Self::Abstract,
        (ParsedTypeArgumentTarget,"typeArgumentIndex","()I")=>Self::Field(2),
        (TargetInfo,"ofTypeParameter","(Ljava/lang/classfile/TypeAnnotation$TargetType;I)Ljava/lang/classfile/TypeAnnotation$TypeParameterTarget;")=>Self::TypeUse(type_use::Op::Target(0,1)),
        (TargetInfo,"ofClassTypeParameter","(I)Ljava/lang/classfile/TypeAnnotation$TypeParameterTarget;")=>Self::TypeUse(type_use::Op::Target(0,0)),
        (TargetInfo,"ofMethodTypeParameter","(I)Ljava/lang/classfile/TypeAnnotation$TypeParameterTarget;")=>Self::TypeUse(type_use::Op::Target(1,1)),
        (TargetInfo,"ofClassExtends","(I)Ljava/lang/classfile/TypeAnnotation$SupertypeTarget;")=>Self::TypeUse(type_use::Op::Target(2,2)),
        (TargetInfo,"ofTypeParameterBound","(Ljava/lang/classfile/TypeAnnotation$TargetType;II)Ljava/lang/classfile/TypeAnnotation$TypeParameterBoundTarget;")=>Self::TypeUse(type_use::Op::Target(3,4)),
        (TargetInfo,"ofClassTypeParameterBound","(II)Ljava/lang/classfile/TypeAnnotation$TypeParameterBoundTarget;")=>Self::TypeUse(type_use::Op::Target(3,3)),
        (TargetInfo,"ofMethodTypeParameterBound","(II)Ljava/lang/classfile/TypeAnnotation$TypeParameterBoundTarget;")=>Self::TypeUse(type_use::Op::Target(4,4)),
        (TargetInfo,"of","(Ljava/lang/classfile/TypeAnnotation$TargetType;)Ljava/lang/classfile/TypeAnnotation$EmptyTarget;")=>Self::TypeUse(type_use::Op::Target(5,7)),
        (TargetInfo,"ofField","()Ljava/lang/classfile/TypeAnnotation$EmptyTarget;")=>Self::TypeUse(type_use::Op::Target(5,5)),
        (TargetInfo,"ofMethodReturn","()Ljava/lang/classfile/TypeAnnotation$EmptyTarget;")=>Self::TypeUse(type_use::Op::Target(6,6)),
        (TargetInfo,"ofMethodReceiver","()Ljava/lang/classfile/TypeAnnotation$EmptyTarget;")=>Self::TypeUse(type_use::Op::Target(7,7)),
        (TargetInfo,"ofMethodFormalParameter","(I)Ljava/lang/classfile/TypeAnnotation$FormalParameterTarget;")=>Self::TypeUse(type_use::Op::Target(8,8)),
        (TargetInfo,"ofThrows","(I)Ljava/lang/classfile/TypeAnnotation$ThrowsTarget;")=>Self::TypeUse(type_use::Op::Target(9,9)),
        (TargetInfo,"ofVariable","(Ljava/lang/classfile/TypeAnnotation$TargetType;Ljava/util/List;)Ljava/lang/classfile/TypeAnnotation$LocalVarTarget;")=>Self::TypeUse(type_use::Op::Target(10,11)),
        (TargetInfo,"ofLocalVariable","(Ljava/util/List;)Ljava/lang/classfile/TypeAnnotation$LocalVarTarget;")=>Self::TypeUse(type_use::Op::Target(10,10)),
        (TargetInfo,"ofResourceVariable","(Ljava/util/List;)Ljava/lang/classfile/TypeAnnotation$LocalVarTarget;")=>Self::TypeUse(type_use::Op::Target(11,11)),
        (TargetInfo,"ofExceptionParameter","(I)Ljava/lang/classfile/TypeAnnotation$CatchTarget;")=>Self::TypeUse(type_use::Op::Target(12,12)),
        (TargetInfo,"ofOffset","(Ljava/lang/classfile/TypeAnnotation$TargetType;Ljava/lang/classfile/Label;)Ljava/lang/classfile/TypeAnnotation$OffsetTarget;")=>Self::TypeUse(type_use::Op::Target(13,16)),
        (TargetInfo,"ofInstanceofExpr","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/TypeAnnotation$OffsetTarget;")=>Self::TypeUse(type_use::Op::Target(13,13)),
        (TargetInfo,"ofNewExpr","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/TypeAnnotation$OffsetTarget;")=>Self::TypeUse(type_use::Op::Target(14,14)),
        (TargetInfo,"ofConstructorReference","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/TypeAnnotation$OffsetTarget;")=>Self::TypeUse(type_use::Op::Target(15,15)),
        (TargetInfo,"ofMethodReference","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/TypeAnnotation$OffsetTarget;")=>Self::TypeUse(type_use::Op::Target(16,16)),
        (TargetInfo,"ofTypeArgument","(Ljava/lang/classfile/TypeAnnotation$TargetType;Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(17,21)),
        (TargetInfo,"ofCastExpr","(Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(17,17)),
        (TargetInfo,"ofConstructorInvocationTypeArgument","(Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(18,18)),
        (TargetInfo,"ofMethodInvocationTypeArgument","(Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(19,19)),
        (TargetInfo,"ofConstructorReferenceTypeArgument","(Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(20,20)),
        (TargetInfo,"ofMethodReferenceTypeArgument","(Ljava/lang/classfile/Label;I)Ljava/lang/classfile/TypeAnnotation$TypeArgumentTarget;")=>Self::TypeUse(type_use::Op::Target(21,21)),
        (AttributeType(Kind::RuntimeVisibleTypeAnnotations),"annotations","()Ljava/util/List;")=>Self::Abstract,
        (Bound(Kind::RuntimeVisibleTypeAnnotations),"annotations","()Ljava/util/List;")=>Self::TypeUse(type_use::Op::Read(abi::VISIBLE_TYPES)),
        (AttributeType(Kind::RuntimeVisibleTypeAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeVisibleTypeAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::RuntimeVisibleTypeAnnotations),"of","([Ljava/lang/classfile/TypeAnnotation;)Ljava/lang/classfile/attribute/RuntimeVisibleTypeAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::RuntimeInvisibleTypeAnnotations),"annotations","()Ljava/util/List;")=>Self::Abstract,
        (Bound(Kind::RuntimeInvisibleTypeAnnotations),"annotations","()Ljava/util/List;")=>Self::TypeUse(type_use::Op::Read(abi::INVISIBLE_TYPES)),
        (AttributeType(Kind::RuntimeInvisibleTypeAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeInvisibleTypeAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::RuntimeInvisibleTypeAnnotations),"of","([Ljava/lang/classfile/TypeAnnotation;)Ljava/lang/classfile/attribute/RuntimeInvisibleTypeAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::RuntimeInvisibleAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeInvisibleAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::RuntimeInvisibleAnnotations),"of","([Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/attribute/RuntimeInvisibleAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::RuntimeInvisibleParameterAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeInvisibleParameterAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::ParameterLists),
        (AttributeType(Kind::RuntimeVisibleAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeVisibleAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::RuntimeVisibleAnnotations),"of","([Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/attribute/RuntimeVisibleAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::RuntimeVisibleParameterAnnotations),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RuntimeVisibleParameterAnnotationsAttribute;")=>Self::AttributeOp(attributes::Op::ParameterLists),
        (AttributeType(Kind::SourceDebugExtension),"of","([B)Ljava/lang/classfile/attribute/SourceDebugExtensionAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::RuntimeVisibleAnnotations | Kind::RuntimeInvisibleAnnotations),"annotations",LIST)=>Self::Abstract,
        (Bound(Kind::RuntimeVisibleAnnotations | Kind::RuntimeInvisibleAnnotations),"annotations",LIST)=>Self::Read(Op::Children),
        (AttributeType(Kind::RuntimeVisibleParameterAnnotations | Kind::RuntimeInvisibleParameterAnnotations),"parameterAnnotations",LIST)=>Self::Abstract,
        (Bound(Kind::RuntimeVisibleParameterAnnotations | Kind::RuntimeInvisibleParameterAnnotations),"parameterAnnotations",LIST)=>Self::Read(Op::Children),
        (AttributeType(Kind::AnnotationDefault),"defaultValue","()Ljava/lang/classfile/AnnotationValue;")=>Self::Abstract,
        (Bound(Kind::AnnotationDefault),"defaultValue","()Ljava/lang/classfile/AnnotationValue;")=>Self::Read(Op::Value),
        (Annotation,"of","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/util/List;)Ljava/lang/classfile/Annotation;")=>Self::AnnotationFactory(annotation_factory::Factory::Annotation(true,false)),
        (Annotation,"of","(Ljava/lang/classfile/constantpool/Utf8Entry;[Ljava/lang/classfile/AnnotationElement;)Ljava/lang/classfile/Annotation;")=>Self::AnnotationFactory(annotation_factory::Factory::Annotation(true,true)),
        (Annotation,"of","(Ljava/lang/constant/ClassDesc;Ljava/util/List;)Ljava/lang/classfile/Annotation;")=>Self::AnnotationFactory(annotation_factory::Factory::Annotation(false,false)),
        (Annotation,"of","(Ljava/lang/constant/ClassDesc;[Ljava/lang/classfile/AnnotationElement;)Ljava/lang/classfile/Annotation;")=>Self::AnnotationFactory(annotation_factory::Factory::Annotation(false,true)),
        (AnnotationElement,"of","(Ljava/lang/String;Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Element(false)),
        (AnnotationElement,"of","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Element(true)),
        (AnnotationElement,"ofAnnotation","(Ljava/lang/String;Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofAnnotation","(Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/AnnotationValue$OfAnnotation;")),
        (AnnotationElement,"ofArray","(Ljava/lang/String;[Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofArray","([Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/AnnotationValue$OfArray;")),
        (AnnotationElement,"ofBoolean","(Ljava/lang/String;Z)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofBoolean","(Z)Ljava/lang/classfile/AnnotationValue$OfBoolean;")),
        (AnnotationElement,"ofByte","(Ljava/lang/String;B)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofByte","(B)Ljava/lang/classfile/AnnotationValue$OfByte;")),
        (AnnotationElement,"ofChar","(Ljava/lang/String;C)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofChar","(C)Ljava/lang/classfile/AnnotationValue$OfChar;")),
        (AnnotationElement,"ofClass","(Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofClass","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/AnnotationValue$OfClass;")),
        (AnnotationElement,"ofDouble","(Ljava/lang/String;D)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofDouble","(D)Ljava/lang/classfile/AnnotationValue$OfDouble;")),
        (AnnotationElement,"ofFloat","(Ljava/lang/String;F)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofFloat","(F)Ljava/lang/classfile/AnnotationValue$OfFloat;")),
        (AnnotationElement,"ofInt","(Ljava/lang/String;I)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofInt","(I)Ljava/lang/classfile/AnnotationValue$OfInt;")),
        (AnnotationElement,"ofLong","(Ljava/lang/String;J)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofLong","(J)Ljava/lang/classfile/AnnotationValue$OfLong;")),
        (AnnotationElement,"ofShort","(Ljava/lang/String;S)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofShort","(S)Ljava/lang/classfile/AnnotationValue$OfShort;")),
        (AnnotationElement,"ofString","(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/classfile/AnnotationElement;")=>Self::AnnotationFactory(annotation_factory::Factory::Convenience("ofString","(Ljava/lang/String;)Ljava/lang/classfile/AnnotationValue$OfString;")),
        (AnnotationValue,"of","(Ljava/lang/Object;)Ljava/lang/classfile/AnnotationValue;")=>Self::AnnotationFactory(annotation_factory::Factory::Object),
        (AnnotationValue,"ofAnnotation","(Ljava/lang/classfile/Annotation;)Ljava/lang/classfile/AnnotationValue$OfAnnotation;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Annotation,false)),
        (AnnotationValue,"ofArray","(Ljava/util/List;)Ljava/lang/classfile/AnnotationValue$OfArray;")=>Self::AnnotationFactory(annotation_factory::Factory::Array(false)),
        (AnnotationValue,"ofArray","([Ljava/lang/classfile/AnnotationValue;)Ljava/lang/classfile/AnnotationValue$OfArray;")=>Self::AnnotationFactory(annotation_factory::Factory::Array(true)),
        (AnnotationValue,"ofBoolean","(Ljava/lang/classfile/constantpool/IntegerEntry;)Ljava/lang/classfile/AnnotationValue$OfBoolean;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Boolean,true)),
        (AnnotationValue,"ofBoolean","(Z)Ljava/lang/classfile/AnnotationValue$OfBoolean;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Boolean,false)),
        (AnnotationValue,"ofByte","(B)Ljava/lang/classfile/AnnotationValue$OfByte;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Byte,false)),
        (AnnotationValue,"ofByte","(Ljava/lang/classfile/constantpool/IntegerEntry;)Ljava/lang/classfile/AnnotationValue$OfByte;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Byte,true)),
        (AnnotationValue,"ofChar","(C)Ljava/lang/classfile/AnnotationValue$OfChar;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Char,false)),
        (AnnotationValue,"ofChar","(Ljava/lang/classfile/constantpool/IntegerEntry;)Ljava/lang/classfile/AnnotationValue$OfChar;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Char,true)),
        (AnnotationValue,"ofClass","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/AnnotationValue$OfClass;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Class,true)),
        (AnnotationValue,"ofClass","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/AnnotationValue$OfClass;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Class,false)),
        (AnnotationValue,"ofDouble","(D)Ljava/lang/classfile/AnnotationValue$OfDouble;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Double,false)),
        (AnnotationValue,"ofDouble","(Ljava/lang/classfile/constantpool/DoubleEntry;)Ljava/lang/classfile/AnnotationValue$OfDouble;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Double,true)),
        (AnnotationValue,"ofEnum","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/AnnotationValue$OfEnum;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Enum,true)),
        (AnnotationValue,"ofEnum","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;)Ljava/lang/classfile/AnnotationValue$OfEnum;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Enum,false)),
        (AnnotationValue,"ofFloat","(F)Ljava/lang/classfile/AnnotationValue$OfFloat;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Float,false)),
        (AnnotationValue,"ofFloat","(Ljava/lang/classfile/constantpool/FloatEntry;)Ljava/lang/classfile/AnnotationValue$OfFloat;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Float,true)),
        (AnnotationValue,"ofInt","(I)Ljava/lang/classfile/AnnotationValue$OfInt;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Int,false)),
        (AnnotationValue,"ofInt","(Ljava/lang/classfile/constantpool/IntegerEntry;)Ljava/lang/classfile/AnnotationValue$OfInt;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Int,true)),
        (AnnotationValue,"ofLong","(J)Ljava/lang/classfile/AnnotationValue$OfLong;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Long,false)),
        (AnnotationValue,"ofLong","(Ljava/lang/classfile/constantpool/LongEntry;)Ljava/lang/classfile/AnnotationValue$OfLong;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Long,true)),
        (AnnotationValue,"ofShort","(Ljava/lang/classfile/constantpool/IntegerEntry;)Ljava/lang/classfile/AnnotationValue$OfShort;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Short,true)),
        (AnnotationValue,"ofShort","(S)Ljava/lang/classfile/AnnotationValue$OfShort;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::Short,false)),
        (AnnotationValue,"ofString","(Ljava/lang/String;)Ljava/lang/classfile/AnnotationValue$OfString;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::String,false)),
        (AnnotationValue,"ofString","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/AnnotationValue$OfString;")=>Self::AnnotationFactory(annotation_factory::Factory::Value(A::String,true)),
        (ValueType(A::Boolean),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Abstract,
        (ParsedValue(A::Boolean),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Byte),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Abstract,
        (ParsedValue(A::Byte),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Char),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Abstract,
        (ParsedValue(A::Char),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Read(Op::PoolEntry),
        (OfConstant,"constant","()Ljava/lang/classfile/constantpool/AnnotationConstantValueEntry;")=>Self::Abstract,
        (ParsedValue(A::Int|A::Byte|A::Short|A::Char|A::Boolean|A::Long|A::Float|A::Double|A::String),"constant","()Ljava/lang/classfile/constantpool/AnnotationConstantValueEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Double),"constant","()Ljava/lang/classfile/constantpool/DoubleEntry;")=>Self::Abstract,
        (ParsedValue(A::Double),"constant","()Ljava/lang/classfile/constantpool/DoubleEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Float),"constant","()Ljava/lang/classfile/constantpool/FloatEntry;")=>Self::Abstract,
        (ParsedValue(A::Float),"constant","()Ljava/lang/classfile/constantpool/FloatEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Int),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Abstract,
        (ParsedValue(A::Int),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Long),"constant","()Ljava/lang/classfile/constantpool/LongEntry;")=>Self::Abstract,
        (ParsedValue(A::Long),"constant","()Ljava/lang/classfile/constantpool/LongEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::Short),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Abstract,
        (ParsedValue(A::Short),"constant","()Ljava/lang/classfile/constantpool/IntegerEntry;")=>Self::Read(Op::PoolEntry),
        (ValueType(A::String),"constant","()Ljava/lang/classfile/constantpool/Utf8Entry;")=>Self::Abstract,
        (ParsedValue(A::String),"constant","()Ljava/lang/classfile/constantpool/Utf8Entry;")=>Self::Read(Op::PoolEntry),
        (Annotation,"elements",LIST)=>Self::Abstract,
        (ParsedAnnotation,"elements",LIST)=>Self::Read(Op::Children),
        (AnnotationElement,"name",UTF8)=>Self::Abstract,
        (ParsedElement,"name",UTF8)=>Self::Read(Op::Entry(abi::NAME)),
        (AnnotationElement,"value","()Ljava/lang/classfile/AnnotationValue;")=>Self::Abstract,
        (ParsedElement,"value","()Ljava/lang/classfile/AnnotationValue;")=>Self::Read(Op::Value),
        (AnnotationValue,"tag","()I")=>Self::Abstract,
        (ParsedValue(_),"tag","()I")=>Self::Read(Op::Tag),
        (Annotation | ValueType(A::Class | A::Enum),"className",UTF8)=>Self::Abstract,
        (ParsedAnnotation | ParsedValue(A::Class | A::Enum),"className",UTF8)=>Self::Read(Op::Entry(abi::DESCRIPTOR)),
        (Annotation | ValueType(A::Class | A::Enum),"classSymbol","()Ljava/lang/constant/ClassDesc;")=>Self::Read(Op::Symbol),
        (ValueType(A::Enum),"constantName",UTF8)=>Self::Abstract,
        (ParsedValue(A::Enum),"constantName",UTF8)=>Self::Read(Op::Entry(abi::VALUE)),
        (ValueType(A::Array),"values",LIST)=>Self::Abstract,
        (ParsedValue(A::Array),"values",LIST)=>Self::Read(Op::Children),
        (ValueType(A::Annotation),"annotation","()Ljava/lang/classfile/Annotation;")=>Self::Abstract,
        (ParsedValue(A::Annotation),"annotation","()Ljava/lang/classfile/Annotation;")=>Self::Read(Op::Nested),
        (OfConstant,"resolvedValue","()Ljava/lang/constant/Constable;")=>Self::Abstract,
        (ParsedValue(A::Int|A::Byte|A::Char|A::Short|A::Boolean|A::Long|A::Float|A::Double|A::String),"resolvedValue","()Ljava/lang/constant/Constable;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Int),"intValue","()I")=>Self::Abstract,
        (ParsedValue(A::Int),"intValue","()I")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Int),"resolvedValue","()Ljava/lang/Integer;")=>Self::Abstract,
        (ParsedValue(A::Int),"resolvedValue","()Ljava/lang/Integer;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Byte),"byteValue","()B")=>Self::Abstract,
        (ParsedValue(A::Byte),"byteValue","()B")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Byte),"resolvedValue","()Ljava/lang/Byte;")=>Self::Abstract,
        (ParsedValue(A::Byte),"resolvedValue","()Ljava/lang/Byte;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Char),"charValue","()C")=>Self::Abstract,
        (ParsedValue(A::Char),"charValue","()C")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Char),"resolvedValue","()Ljava/lang/Character;")=>Self::Abstract,
        (ParsedValue(A::Char),"resolvedValue","()Ljava/lang/Character;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Short),"shortValue","()S")=>Self::Abstract,
        (ParsedValue(A::Short),"shortValue","()S")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Short),"resolvedValue","()Ljava/lang/Short;")=>Self::Abstract,
        (ParsedValue(A::Short),"resolvedValue","()Ljava/lang/Short;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Boolean),"booleanValue","()Z")=>Self::Abstract,
        (ParsedValue(A::Boolean),"booleanValue","()Z")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Boolean),"resolvedValue","()Ljava/lang/Boolean;")=>Self::Abstract,
        (ParsedValue(A::Boolean),"resolvedValue","()Ljava/lang/Boolean;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Long),"longValue","()J")=>Self::Abstract,
        (ParsedValue(A::Long),"longValue","()J")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Long),"resolvedValue","()Ljava/lang/Long;")=>Self::Abstract,
        (ParsedValue(A::Long),"resolvedValue","()Ljava/lang/Long;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Float),"floatValue","()F")=>Self::Abstract,
        (ParsedValue(A::Float),"floatValue","()F")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Float),"resolvedValue","()Ljava/lang/Float;")=>Self::Abstract,
        (ParsedValue(A::Float),"resolvedValue","()Ljava/lang/Float;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::Double),"doubleValue","()D")=>Self::Abstract,
        (ParsedValue(A::Double),"doubleValue","()D")=>Self::Read(Op::Constant(false)),
        (ValueType(A::Double),"resolvedValue","()Ljava/lang/Double;")=>Self::Abstract,
        (ParsedValue(A::Double),"resolvedValue","()Ljava/lang/Double;")=>Self::Read(Op::Constant(true)),
        (ValueType(A::String),"stringValue",TEXT)=>Self::Abstract,
        (ParsedValue(A::String),"stringValue",TEXT)=>Self::Read(Op::Constant(false)),
        (ValueType(A::String),"resolvedValue","()Ljava/lang/String;")=>Self::Abstract,
        (ParsedValue(A::String),"resolvedValue","()Ljava/lang/String;")=>Self::Read(Op::Constant(true)),
        (MethodModel, "methodTypeSymbol", "()Ljava/lang/constant/MethodTypeDesc;") => Self::MemberSymbol(MethodModel),
        (FieldModel, "fieldTypeSymbol", "()Ljava/lang/constant/ClassDesc;") => Self::MemberSymbol(FieldModel),
        (ClassEntry, "asSymbol", "()Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (Constable, "describeConstable", "()Ljava/util/Optional;") => Self::Abstract,
        (ConstantDescs, "ofCallsiteBootstrap", BOOTSTRAP_FACTORY) => Self::BootstrapFactory(true),
        (ConstantDescs, "ofConstantBootstrap", BOOTSTRAP_FACTORY) => Self::BootstrapFactory(false),
        (EnumDesc, "of", "(Ljava/lang/constant/ClassDesc;Ljava/lang/String;)Ljava/lang/Enum$EnumDesc;") => Self::DescriptorValue("enumOf"),
        (EnumDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Enum;") => Self::DescriptorValue("enumResolve"),
        (EnumDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::DescriptorValue("enumBridge"),
        (EnumDesc, "toString", TEXT) => Self::DescriptorValue("description"),
        (DynamicConstantDesc, "<init>", "(Ljava/lang/constant/DirectMethodHandleDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ConstantDesc;)V") => Self::DescriptorValue("dynamicInit"),
        (DynamicConstantDesc, "of", "(Ljava/lang/constant/DirectMethodHandleDesc;)Ljava/lang/constant/DynamicConstantDesc;") => Self::DescriptorValue("dynamicEmpty"),
        (DynamicConstantDesc, "of", "(Ljava/lang/constant/DirectMethodHandleDesc;[Ljava/lang/constant/ConstantDesc;)Ljava/lang/constant/DynamicConstantDesc;") => Self::DescriptorValue("dynamicOf"),
        (DynamicConstantDesc, "ofNamed", "(Ljava/lang/constant/DirectMethodHandleDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ConstantDesc;)Ljava/lang/constant/DynamicConstantDesc;") => Self::DescriptorValue("dynamicNamed"),
        (DynamicConstantDesc, "ofCanonical", "(Ljava/lang/constant/DirectMethodHandleDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ConstantDesc;)Ljava/lang/constant/ConstantDesc;") => Self::DescriptorValue("dynamicCanonical"),
        (DynamicConstantDesc, "equals", "(Ljava/lang/Object;)Z") => Self::DescriptorValue("descriptorEquals"),
        (DynamicConstantDesc, "hashCode", "()I") => Self::DescriptorValue("descriptorHash"),
        (DynamicConstantDesc, "constantName", TEXT) => Self::DescriptorValue("constantName"),
        (DynamicConstantDesc, "constantType", "()Ljava/lang/constant/ClassDesc;") => Self::DescriptorValue("constantType"),
        (DynamicConstantDesc, "bootstrapMethod", "()Ljava/lang/constant/DirectMethodHandleDesc;") => Self::DescriptorValue("bootstrapMethod"),
        (DynamicConstantDesc, "bootstrapArgs", "()[Ljava/lang/constant/ConstantDesc;") => Self::DescriptorValue("bootstrapArgs"),
        (DynamicConstantDesc, "bootstrapArgsList", LIST) => Self::DescriptorValue("bootstrapArgsList"),
        (DynamicConstantDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::DescriptorValue("resolve"),
        (DynamicConstantDesc, "toString", TEXT) => Self::DescriptorValue("description"),
        (DirectDescriptor, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodHandle;" | "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::DescriptorValue("resolveHandle"),
        (DirectDescriptor, "equals", "(Ljava/lang/Object;)Z") => Self::Handles(handles::Op::Value(false)),
        (DirectDescriptor, "hashCode", "()I") => Self::Handles(handles::Op::Value(true)),
        (DirectDescriptor, "kind", "()Ljava/lang/constant/DirectMethodHandleDesc$Kind;")=>Self::Handles(handles::Op::Kind),
        (HandleKind,"values","()[Ljava/lang/constant/DirectMethodHandleDesc$Kind;")=>Self::Handles(handles::Op::Values),
        (HandleKind,"valueOf","(Ljava/lang/String;)Ljava/lang/constant/DirectMethodHandleDesc$Kind;")=>Self::Handles(handles::Op::Named),
        (HandleKind,"valueOf","(I)Ljava/lang/constant/DirectMethodHandleDesc$Kind;")=>Self::Handles(handles::Op::Lookup(false)),
        (HandleKind,"valueOf","(IZ)Ljava/lang/constant/DirectMethodHandleDesc$Kind;")=>Self::Handles(handles::Op::Lookup(true)),
        (DirectDescriptor, "methodName", TEXT) => Self::DescriptorValue("methodName"),
        (DirectDescriptor, "owner", "()Ljava/lang/constant/ClassDesc;") => Self::DescriptorValue("owner"),
        (DirectDescriptor, "refKind", "()I") => Self::DescriptorValue("refKind"),
        (DirectDescriptor, "isOwnerInterface", "()Z") => Self::DescriptorValue("isOwnerInterface"),
        (DirectDescriptor, "lookupDescriptor", TEXT) => Self::DescriptorValue("lookupDescriptor"),
        (DirectDescriptor, "invocationType", "()Ljava/lang/constant/MethodTypeDesc;") => Self::DescriptorValue("invocationType"),
        (DirectDescriptor, "toString", TEXT) => Self::DescriptorValue("bootstrapText"),
        (ConstantDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::Abstract,
        (ClassDesc | MethodTypeDesc, "equals", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (ClassDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Class;") => Self::TypedResolution,
        (MethodTypeDesc, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodType;") => Self::TypedResolution,
        (ClassSymbol, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Class;" | "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::Resolve(false),
        (MethodSymbol, "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodType;" | "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;") => Self::Resolve(true),
        (ClassDesc, "of", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Compose(sym::QUALIFIED),
        (ClassDesc, "nested", "(Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (ClassSymbol, "nested", "(Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Compose(sym::NESTED),
        (ClassDesc, "nested", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::VarargsAbstract,
        (ClassSymbol, "nested", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Compose(sym::NESTED_PATH),
        (MethodTypeDesc, "of", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::FACTORY_EMPTY),
        (MethodTypeDesc, "of", "(Ljava/lang/constant/ClassDesc;Ljava/util/List;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::FACTORY_LIST),
        (MethodTypeDesc, "of", "(Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::FACTORY),
        (MethodTypeDesc, "changeReturnType", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Abstract,
        (MethodSymbol, "changeReturnType", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::CHANGE_RETURN),
        (MethodTypeDesc, "changeParameterType", "(ILjava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Abstract,
        (MethodSymbol, "changeParameterType", "(ILjava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::CHANGE_PARAMETER),
        (MethodTypeDesc, "insertParameterTypes", "(I[Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::VarargsAbstract,
        (MethodSymbol, "insertParameterTypes", "(I[Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::INSERT),
        (MethodTypeDesc, "dropParameterTypes", "(II)Ljava/lang/constant/MethodTypeDesc;") => Self::Abstract,
        (MethodSymbol, "dropParameterTypes", "(II)Ljava/lang/constant/MethodTypeDesc;") => Self::Compose(sym::DROP),
        (ClassDesc, "ofDescriptor", "(Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::CLASS),
        (ClassDesc, "of", "(Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::BINARY),
        (ClassDesc, "ofInternalName", "(Ljava/lang/String;)Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::INTERNAL),
        (MethodTypeDesc, "ofDescriptor", "(Ljava/lang/String;)Ljava/lang/constant/MethodTypeDesc;") => Self::Symbol(sym::METHOD),
        (ClassDesc | MethodTypeDesc, "descriptorString", TEXT) => Self::Abstract,
        (ClassSymbol, "descriptorString", TEXT) => Self::Field(0),
        (MethodSymbol, "descriptorString", TEXT) => Self::Compose(sym::REBUILD),
        (ClassSymbol | MethodSymbol, "equals", "(Ljava/lang/Object;)Z") => Self::SymbolEquality(false),
        (ClassSymbol | MethodSymbol, "hashCode", "()I") => Self::SymbolEquality(true),
        (ClassSymbol, "toString", TEXT) => Self::Symbol(sym::CLASS_STRING),
        (MethodSymbol, "toString", TEXT) => Self::Symbol(sym::METHOD_STRING),
        (ClassDesc, "isArray" | "isPrimitive" | "isClassOrInterface", "()Z") => Self::Abstract,
        (ClassSymbol, "isArray", "()Z") => Self::Symbol(sym::IS_ARRAY),
        (ClassSymbol, "isPrimitive", "()Z") => Self::Symbol(sym::PRIMITIVE),
        (ClassSymbol, "isClassOrInterface", "()Z") => Self::Symbol(sym::REFERENCE),
        (ClassDesc, "displayName" | "packageName", TEXT) => Self::Abstract,
        (ClassSymbol, "displayName", TEXT) => Self::Symbol(sym::DISPLAY),
        (ClassSymbol, "packageName", TEXT) => Self::Symbol(sym::PACKAGE),
        (ClassDesc, "arrayType", "()Ljava/lang/constant/ClassDesc;" | "(I)Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (ClassSymbol, "arrayType", "()Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::ONE_DIMENSION),
        (ClassSymbol, "arrayType", "(I)Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::ARRAY),
        (ClassDesc, "componentType", "()Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (ClassSymbol, "componentType", "()Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::COMPONENT),
        (MethodTypeDesc, "returnType", "()Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (MethodSymbol, "returnType", "()Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::RETURN),
        (MethodTypeDesc, "displayDescriptor", TEXT) => Self::Abstract,
        (MethodSymbol, "displayDescriptor", TEXT) => Self::Symbol(sym::METHOD_DISPLAY),
        (MethodTypeDesc, "parameterCount", "()I") => Self::Abstract,
        (MethodSymbol, "parameterCount", "()I") => Self::Symbol(sym::COUNT),
        (MethodTypeDesc, "parameterType", "(I)Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (MethodSymbol, "parameterType", "(I)Ljava/lang/constant/ClassDesc;") => Self::Symbol(sym::PARAMETER),
        (MethodTypeDesc, "parameterArray", "()[Ljava/lang/constant/ClassDesc;") => Self::Abstract,
        (MethodSymbol, "parameterArray", "()[Ljava/lang/constant/ClassDesc;") => Self::Parameters(false),
        (MethodTypeDesc, "parameterList", LIST) => Self::Abstract,
        (MethodSymbol, "parameterList", LIST) => Self::Parameters(true),
        (AttributeType(Kind::CharacterRangeTable),"characterRangeTable",LIST)=>Self::Abstract,
        (AttributeType(Kind::CharacterRangeTable),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/CharacterRangeTableAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (Bound(Kind::CharacterRangeTable),"characterRangeTable",LIST)=>Self::DebugTable(debug_tables::Op::Read),
        (CharacterRangeInfo,"of","(IIIII)Ljava/lang/classfile/attribute/CharacterRangeInfo;")=>Self::DebugTable(debug_tables::Op::Range),
        (CharacterRangeInfo,"endPc"|"characterRangeStart"|"characterRangeEnd"|"flags","()I")=>Self::Abstract,
        (ParsedCharacterRangeInfo,"endPc","()I")=>Self::Field(1),
        (ParsedCharacterRangeInfo,"characterRangeStart","()I")=>Self::Field(2),
        (ParsedCharacterRangeInfo,"characterRangeEnd","()I")=>Self::Field(3),
        (ParsedCharacterRangeInfo,"flags","()I")=>Self::Field(4),
        (CharacterRangeInfo | LineNumberInfo | LocalVariableInfo | LocalVariableTypeInfo,"startPc","()I")=>Self::Abstract,
        (LineNumberInfo,"lineNumber","()I")=>Self::Abstract,
        (LineNumberInfo,"of","(II)Ljava/lang/classfile/attribute/LineNumberInfo;")=>Self::DebugTable(debug_tables::Op::Line),
        (LocalVariableInfo | LocalVariableTypeInfo,"length"|"slot","()I")=>Self::Abstract,
        (LocalVariableInfo | LocalVariableTypeInfo,"name",UTF8)=>Self::Abstract,
        (LocalVariableInfo,"type",UTF8)=>Self::Abstract,
        (LocalVariableInfo,"typeSymbol","()Ljava/lang/constant/ClassDesc;")=>Self::DebugTable(debug_tables::Op::TypeSymbol),
        (LocalVariableTypeInfo,"signature",UTF8)=>Self::Abstract,
        (ParsedCharacterRangeInfo | ParsedLineNumberInfo | ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo,"startPc","()I")=>Self::Field(0),
        (ParsedLineNumberInfo,"lineNumber","()I")=>Self::Field(1),
        (ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo,"length","()I")=>Self::Field(1),
        (ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo,"slot","()I")=>Self::Field(2),
        (ParsedLocalVariableInfo | ParsedLocalVariableTypeInfo,"name",UTF8)=>Self::Field(3),
        (ParsedLocalVariableInfo,"type",UTF8)=>Self::Field(4),
        (ParsedLocalVariableTypeInfo,"signature",UTF8)=>Self::Field(4),
        (AttributeType(Kind::LineNumberTable),"lineNumbers",LIST)=>Self::Abstract,
        (AttributeType(Kind::LineNumberTable),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/LineNumberTableAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (Bound(Kind::LineNumberTable),"lineNumbers",LIST)=>Self::DebugTable(debug_tables::Op::Read),
        (AttributeType(Kind::LocalVariableTable),"localVariables",LIST)=>Self::Abstract,
        (AttributeType(Kind::LocalVariableTable),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/LocalVariableTableAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (Bound(Kind::LocalVariableTable),"localVariables",LIST)=>Self::DebugTable(debug_tables::Op::Read),
        (AttributeType(Kind::LocalVariableTypeTable),"localVariableTypes",LIST)=>Self::Abstract,
        (AttributeType(Kind::LocalVariableTypeTable),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/LocalVariableTypeTableAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (Bound(Kind::LocalVariableTypeTable),"localVariableTypes",LIST)=>Self::DebugTable(debug_tables::Op::Read),
        (AttributeType(Kind::Module),"of","(Ljava/lang/constant/ModuleDesc;Ljava/util/function/Consumer;)Ljava/lang/classfile/attribute/ModuleAttribute;")=>Self::ModuleBuilderOp(BuilderOp::Build(true)),
        (AttributeType(Kind::Module),"of","(Ljava/lang/classfile/constantpool/ModuleEntry;Ljava/util/function/Consumer;)Ljava/lang/classfile/attribute/ModuleAttribute;")=>Self::ModuleBuilderOp(BuilderOp::Build(false)),
        (ModuleBuilder,"moduleName","(Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"moduleName","(Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Name),
        (ModuleBuilder,"moduleFlags","(I)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"moduleFlags","(I)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Flags(false)),
        (ModuleBuilder,"moduleFlags","([Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Flags(true)),
        (ModuleBuilder,"moduleVersion","(Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"moduleVersion","(Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Version),
        (ModuleBuilder,"requires","(Ljava/lang/classfile/attribute/ModuleRequireInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"requires","(Ljava/lang/classfile/attribute/ModuleRequireInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Add(3)),
        (ModuleBuilder,"requires","(Ljava/lang/constant/ModuleDesc;ILjava/lang/String;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"requires","(Ljava/lang/constant/ModuleDesc;ILjava/lang/String;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleRequireInfo,"(Ljava/lang/constant/ModuleDesc;ILjava/lang/String;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")),
        (ModuleBuilder,"requires","(Ljava/lang/constant/ModuleDesc;Ljava/util/Collection;Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleRequireInfo,"(Ljava/lang/constant/ModuleDesc;Ljava/util/Collection;Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")),
        (ModuleBuilder,"exports","(Ljava/lang/classfile/attribute/ModuleExportInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"exports","(Ljava/lang/classfile/attribute/ModuleExportInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Add(4)),
        (ModuleBuilder,"exports","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::VarargsAbstract,
        (ModuleBuilderImpl,"exports","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleExportInfo,"(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleExportInfo;")),
        (ModuleBuilder,"exports","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleExportInfo,"(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleExportInfo;")),
        (ModuleBuilder,"opens","(Ljava/lang/classfile/attribute/ModuleOpenInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"opens","(Ljava/lang/classfile/attribute/ModuleOpenInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Add(5)),
        (ModuleBuilder,"opens","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::VarargsAbstract,
        (ModuleBuilderImpl,"opens","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleOpenInfo,"(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")),
        (ModuleBuilder,"opens","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleOpenInfo,"(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")),
        (ModuleBuilder,"provides","(Ljava/lang/classfile/attribute/ModuleProvideInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"provides","(Ljava/lang/classfile/attribute/ModuleProvideInfo;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Add(7)),
        (ModuleBuilder,"provides","(Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::VarargsAbstract,
        (ModuleBuilderImpl,"provides","(Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Directive(ModuleProvideInfo,"(Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleProvideInfo;")),
        (ModuleBuilder,"uses","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"uses","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::UseSymbol),
        (ModuleBuilder,"uses","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::Abstract,
        (ModuleBuilderImpl,"uses","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/ModuleAttribute$ModuleAttributeBuilder;")=>Self::ModuleBuilderOp(BuilderOp::Add(6)),
        (ModuleExportInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;Ljava/util/Collection;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:false,flags:true,array:false}),
        (ModuleExportInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;Ljava/util/Collection;[Ljava/lang/classfile/constantpool/ModuleEntry;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:false,flags:true,array:true}),
        (ModuleExportInfo,"of","(Ljava/lang/constant/PackageDesc;ILjava/util/List;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:false}),
        (ModuleExportInfo,"of","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:true}),
        (ModuleExportInfo,"of","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:true,array:false}),
        (ModuleExportInfo,"of","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:true,array:true}),
        (ModuleOpenInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;Ljava/util/Collection;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:false,flags:true,array:false}),
        (ModuleOpenInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;Ljava/util/Collection;[Ljava/lang/classfile/constantpool/ModuleEntry;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:false,flags:true,array:true}),
        (ModuleOpenInfo,"of","(Ljava/lang/constant/PackageDesc;ILjava/util/List;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:false}),
        (ModuleOpenInfo,"of","(Ljava/lang/constant/PackageDesc;I[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:true}),
        (ModuleOpenInfo,"of","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:true,array:false}),
        (ModuleOpenInfo,"of","(Ljava/lang/constant/PackageDesc;Ljava/util/Collection;[Ljava/lang/constant/ModuleDesc;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:true,array:true}),
        (AttributeType(Kind::ModulePackages),"ofNames","(Ljava/util/List;)Ljava/lang/classfile/attribute/ModulePackagesAttribute;")=>Self::ModuleBuilderOp(BuilderOp::Packages(false)),
        (AttributeType(Kind::ModulePackages),"ofNames","([Ljava/lang/constant/PackageDesc;)Ljava/lang/classfile/attribute/ModulePackagesAttribute;")=>Self::ModuleBuilderOp(BuilderOp::Packages(true)),
        (ModuleProvideInfo,"of","(Ljava/lang/constant/ClassDesc;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleProvideInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:false}),
        (ModuleProvideInfo,"of","(Ljava/lang/constant/ClassDesc;[Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleProvideInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:true}),
        (ModuleRequireInfo,"of","(Ljava/lang/classfile/constantpool/ModuleEntry;Ljava/util/Collection;Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:false,flags:true,array:false}),
        (ModuleRequireInfo,"of","(Ljava/lang/constant/ModuleDesc;ILjava/lang/String;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:false,array:false}),
        (ModuleRequireInfo,"of","(Ljava/lang/constant/ModuleDesc;Ljava/util/Collection;Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")=>Self::ModuleBuilderOp(BuilderOp::Factory{symbols:true,flags:true,array:false}),
        (ParsedModuleHash|ParsedRequire|ParsedExport|ParsedOpen|ParsedProvide,"equals","(Ljava/lang/Object;)Z")=>Self::ModuleBuilderOp(BuilderOp::Equals),
        (ParsedModuleHash|ParsedRequire|ParsedExport|ParsedOpen|ParsedProvide,"hashCode","()I")=>Self::ModuleBuilderOp(BuilderOp::Hash),
        (AttributeType(Kind::Module),"moduleName","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::Abstract,
        (Bound(Kind::Module),"moduleName","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::ModuleOp(modules::Op::Read(abi::MODULE_INFO,4)),
        (AttributeType(Kind::Module),"moduleVersion",OPTIONAL)=>Self::Abstract,
        (Bound(Kind::Module),"moduleVersion",OPTIONAL)=>Self::ModuleOp(modules::Op::Version),
        (AttributeType(Kind::Module),"requires",LIST)=>Self::Abstract,
        (Bound(Kind::Module),"requires",LIST)=>Self::ModuleOp(modules::Op::Read(abi::REQUIRES,6)),
        (AttributeType(Kind::Module),"exports",LIST)=>Self::Abstract,
        (Bound(Kind::Module),"exports",LIST)=>Self::ModuleOp(modules::Op::Read(abi::EXPORTS,7)),
        (AttributeType(Kind::Module),"opens",LIST)=>Self::Abstract,
        (Bound(Kind::Module),"opens",LIST)=>Self::ModuleOp(modules::Op::Read(abi::OPENS,8)),
        (AttributeType(Kind::Module),"uses",LIST)=>Self::Abstract,
        (Bound(Kind::Module),"uses",LIST)=>Self::ModuleOp(modules::Op::Read(abi::USES,9)),
        (AttributeType(Kind::Module),"provides",LIST)=>Self::Abstract,
        (Bound(Kind::Module),"provides",LIST)=>Self::ModuleOp(modules::Op::Read(abi::PROVIDES,10)),
        (AttributeType(Kind::Module),"of","(Ljava/lang/classfile/constantpool/ModuleEntry;ILjava/lang/classfile/constantpool/Utf8Entry;Ljava/util/Collection;Ljava/util/Collection;Ljava/util/Collection;Ljava/util/Collection;Ljava/util/Collection;)Ljava/lang/classfile/attribute/ModuleAttribute;")=>Self::ModuleOp(modules::Op::Attribute),
        (AttributeType(Kind::StackMapTable),"entries",LIST)=>Self::Abstract,
        (Bound(Kind::StackMapTable),"entries",LIST)=>Self::StackMap(stack_maps::Op::Entries),
        (AttributeType(Kind::StackMapTable),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/StackMapTableAttribute;")=>Self::StackMap(stack_maps::Op::Table),
        (FrameInfo,"frameType","()I")=>Self::Abstract,
        (FrameInfo,"target","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (FrameInfo,"locals"|"stack",LIST)=>Self::Abstract,
        (FrameInfo,"of","(Ljava/lang/classfile/Label;Ljava/util/List;Ljava/util/List;)Ljava/lang/classfile/attribute/StackMapFrameInfo;")=>Self::StackMap(stack_maps::Op::Frame),
        (ParsedFrame,"frameType","()I")=>Self::Field(0),
        (ParsedFrame,"target","()Ljava/lang/classfile/Label;")=>Self::Field(1),
        (ParsedFrame,"locals",LIST)=>Self::Field(2),
        (ParsedFrame,"stack",LIST)=>Self::Field(3),
        (VerificationInfo,"tag","()I")=>Self::Abstract,
        (ObjectInfo,"className",ENTRY)=>Self::Abstract,
        (ObjectInfo,"classSymbol","()Ljava/lang/constant/ClassDesc;")=>Self::StackMap(stack_maps::Op::Symbol),
        (ObjectInfo,"of","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/StackMapFrameInfo$ObjectVerificationTypeInfo;")=>Self::StackMap(stack_maps::Op::Object(false)),
        (ObjectInfo,"of","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/StackMapFrameInfo$ObjectVerificationTypeInfo;")=>Self::StackMap(stack_maps::Op::Object(true)),
        (ParsedObjectInfo,"className",ENTRY)=>Self::Field(0),
        (ParsedObjectInfo,"tag","()I")=>Self::StackMap(stack_maps::Op::Tag(7)),
        (UninitializedInfo,"newTarget","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (UninitializedInfo,"of","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/attribute/StackMapFrameInfo$UninitializedVerificationTypeInfo;")=>Self::StackMap(stack_maps::Op::Uninitialized),
        (ParsedUninitializedInfo,"newTarget","()Ljava/lang/classfile/Label;")=>Self::Field(0),
        (ParsedUninitializedInfo,"tag","()I")=>Self::StackMap(stack_maps::Op::Tag(8)),
        (AttributeType(Kind::ModuleTarget),"targetPlatform",UTF8)=>Self::Abstract,
        (Bound(Kind::ModuleTarget),"targetPlatform",UTF8)=>Self::Field(4),
        (AttributeType(Kind::ModuleTarget),"of","(Ljava/lang/String;)Ljava/lang/classfile/attribute/ModuleTargetAttribute;")=>Self::AttributeOp(attributes::Op::Text),
        (AttributeType(Kind::ModuleTarget),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/ModuleTargetAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::ModuleResolution),"resolutionFlags","()I")=>Self::Abstract,
        (Bound(Kind::ModuleResolution),"resolutionFlags","()I")=>Self::Field(4),
        (AttributeType(Kind::ModuleResolution),"of","(I)Ljava/lang/classfile/attribute/ModuleResolutionAttribute;")=>Self::AttributeOp(attributes::Op::Resolution),
        (ModuleHashInfo,"moduleName","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::Abstract,
        (ParsedModuleHash,"moduleName","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::Field(0),
        (ModuleHashInfo,"hash","()[B")=>Self::Abstract,
        (ParsedModuleHash,"hash","()[B")=>Self::Field(1),
        (ModuleHashInfo,"of","(Ljava/lang/constant/ModuleDesc;[B)Ljava/lang/classfile/attribute/ModuleHashInfo;")=>Self::ModuleBuilderOp(BuilderOp::HashInfo(true)),
        (ModuleHashInfo,"of","(Ljava/lang/classfile/constantpool/ModuleEntry;[B)Ljava/lang/classfile/attribute/ModuleHashInfo;")=>Self::ModuleBuilderOp(BuilderOp::HashInfo(false)),
        (AttributeType(Kind::ModuleHashes),"algorithm",UTF8)=>Self::Abstract,
        (Bound(Kind::ModuleHashes),"algorithm",UTF8)=>Self::Field(4),
        (AttributeType(Kind::ModuleHashes),"hashes",LIST)=>Self::Abstract,
        (Bound(Kind::ModuleHashes),"hashes",LIST)=>Self::ModuleOp(modules::Op::Read(abi::MODULE_HASHES,5)),
        (AttributeType(Kind::ModuleHashes),"of","(Ljava/lang/String;[Ljava/lang/classfile/attribute/ModuleHashInfo;)Ljava/lang/classfile/attribute/ModuleHashesAttribute;")=>Self::AttributeOp(attributes::Op::Hashes(true,true)),
        (AttributeType(Kind::ModuleHashes),"of","(Ljava/lang/String;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleHashesAttribute;")=>Self::AttributeOp(attributes::Op::Hashes(true,false)),
        (AttributeType(Kind::ModuleHashes),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;[Ljava/lang/classfile/attribute/ModuleHashInfo;)Ljava/lang/classfile/attribute/ModuleHashesAttribute;")=>Self::AttributeOp(attributes::Op::Hashes(false,true)),
        (AttributeType(Kind::ModuleHashes),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleHashesAttribute;")=>Self::AttributeOp(attributes::Op::Hashes(false,false)),
        (AttributeType(Kind::ModulePackages),"packages",LIST)=>Self::Abstract,
        (Bound(Kind::ModulePackages),"packages",LIST)=>Self::ModuleOp(modules::Op::Read(abi::PACKAGES,4)),
        (AttributeType(Kind::ModulePackages),"of","([Ljava/lang/classfile/constantpool/PackageEntry;)Ljava/lang/classfile/attribute/ModulePackagesAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::ModulePackages),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/ModulePackagesAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::Module),"moduleFlagsMask","()I")=>Self::Abstract,
        (Bound(Kind::Module),"moduleFlagsMask","()I")=>Self::Field(11),
        (AttributeType(Kind::Module),"moduleFlags",SET)=>Self::InfoFlags,
        (AttributeType(Kind::Module),"has","(Ljava/lang/reflect/AccessFlag;)Z")=>Self::InfoHas,
        (ModuleRequireInfo,"requiresFlagsMask","()I")=>Self::Abstract,
        (ParsedRequire,"requiresFlagsMask","()I")=>Self::Field(0),
        (ModuleRequireInfo,"requiresFlags",SET)=>Self::InfoFlags,
        (ModuleRequireInfo,"has","(Ljava/lang/reflect/AccessFlag;)Z")=>Self::InfoHas,
        (ModuleExportInfo,"exportsFlagsMask","()I")=>Self::Abstract,
        (ParsedExport,"exportsFlagsMask","()I")=>Self::Field(0),
        (ModuleExportInfo,"exportsFlags",SET)=>Self::InfoFlags,
        (ModuleExportInfo,"has","(Ljava/lang/reflect/AccessFlag;)Z")=>Self::InfoHas,
        (ModuleOpenInfo,"opensFlagsMask","()I")=>Self::Abstract,
        (ParsedOpen,"opensFlagsMask","()I")=>Self::Field(0),
        (ModuleOpenInfo,"opensFlags",SET)=>Self::InfoFlags,
        (ModuleOpenInfo,"has","(Ljava/lang/reflect/AccessFlag;)Z")=>Self::InfoHas,
        (ModuleRequireInfo,"requires","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::Abstract,
        (ParsedRequire,"requires","()Ljava/lang/classfile/constantpool/ModuleEntry;")=>Self::Field(1),
        (ModuleRequireInfo,"requiresVersion",OPTIONAL)=>Self::Abstract,
        (ParsedRequire,"requiresVersion",OPTIONAL)=>Self::Field(2),
        (ModuleRequireInfo,"of","(Ljava/lang/classfile/constantpool/ModuleEntry;ILjava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/ModuleRequireInfo;")=>Self::ModuleOp(modules::Op::Row(false)),
        (ModuleExportInfo,"exportedPackage","()Ljava/lang/classfile/constantpool/PackageEntry;")=>Self::Abstract,
        (ParsedExport,"exportedPackage","()Ljava/lang/classfile/constantpool/PackageEntry;")=>Self::Field(1),
        (ModuleExportInfo,"exportsTo",LIST)=>Self::Abstract,
        (ParsedExport,"exportsTo",LIST)=>Self::Field(2),
        (ModuleExportInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;ILjava/util/List;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleOp(modules::Op::Row(false)),
        (ModuleExportInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;I[Ljava/lang/classfile/constantpool/ModuleEntry;)Ljava/lang/classfile/attribute/ModuleExportInfo;")=>Self::ModuleOp(modules::Op::Row(true)),
        (ModuleOpenInfo,"openedPackage","()Ljava/lang/classfile/constantpool/PackageEntry;")=>Self::Abstract,
        (ParsedOpen,"openedPackage","()Ljava/lang/classfile/constantpool/PackageEntry;")=>Self::Field(1),
        (ModuleOpenInfo,"opensTo",LIST)=>Self::Abstract,
        (ParsedOpen,"opensTo",LIST)=>Self::Field(2),
        (ModuleOpenInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;ILjava/util/List;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleOp(modules::Op::Row(false)),
        (ModuleOpenInfo,"of","(Ljava/lang/classfile/constantpool/PackageEntry;I[Ljava/lang/classfile/constantpool/ModuleEntry;)Ljava/lang/classfile/attribute/ModuleOpenInfo;")=>Self::ModuleOp(modules::Op::Row(true)),
        (ModuleProvideInfo,"provides","()Ljava/lang/classfile/constantpool/ClassEntry;")=>Self::Abstract,
        (ParsedProvide,"provides","()Ljava/lang/classfile/constantpool/ClassEntry;")=>Self::Field(0),
        (ModuleProvideInfo,"providesWith",LIST)=>Self::Abstract,
        (ParsedProvide,"providesWith",LIST)=>Self::Field(1),
        (ModuleProvideInfo,"of","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/util/List;)Ljava/lang/classfile/attribute/ModuleProvideInfo;")=>Self::ModuleOp(modules::Op::Row(false)),
        (ModuleProvideInfo,"of","(Ljava/lang/classfile/constantpool/ClassEntry;[Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/ModuleProvideInfo;")=>Self::ModuleOp(modules::Op::Row(true)),
        (AttributeType(Kind::Record),"components",LIST)=>Self::Abstract,
        (Bound(Kind::Record),"components",LIST)=>Self::List(abi::COMPONENT,4),
        (RecordComponentInfo,"name"|"descriptor",UTF8)=>Self::Abstract,
        (RecordComponentInfo,"descriptorSymbol","()Ljava/lang/constant/ClassDesc;")=>Self::MemberSymbol(RecordComponentInfo),
        (ParsedComponent,"name",UTF8)=>Self::MemberText(false),
        (ParsedComponent,"descriptor",UTF8)=>Self::MemberText(true),
        (UnboundComponent,"name",UTF8)=>Self::Field(0),
        (UnboundComponent,"descriptor",UTF8)=>Self::Field(1),
        (UnboundComponent,"attributes",LIST)=>Self::Field(2),
        (AttributeType(Kind::Record),"of","([Ljava/lang/classfile/attribute/RecordComponentInfo;)Ljava/lang/classfile/attribute/RecordAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (RecordComponentInfo,"of","(Ljava/lang/String;Ljava/lang/constant/ClassDesc;[Ljava/lang/classfile/Attribute;)Ljava/lang/classfile/attribute/RecordComponentInfo;")=>Self::AttributeOp(attributes::Op::Component(true,true)),
        (RecordComponentInfo,"of","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;[Ljava/lang/classfile/Attribute;)Ljava/lang/classfile/attribute/RecordComponentInfo;")=>Self::AttributeOp(attributes::Op::Component(false,true)),
        (AttributeType(Kind::Record),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/RecordAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (RecordComponentInfo,"of","(Ljava/lang/String;Ljava/lang/constant/ClassDesc;Ljava/util/List;)Ljava/lang/classfile/attribute/RecordComponentInfo;")=>Self::AttributeOp(attributes::Op::Component(true,false)),
        (RecordComponentInfo,"of","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/util/List;)Ljava/lang/classfile/attribute/RecordComponentInfo;")=>Self::AttributeOp(attributes::Op::Component(false,false)),
        (AttributeType(Kind::MethodParameters),"parameters",LIST)=>Self::Abstract,
        (Bound(Kind::MethodParameters),"parameters",LIST)=>Self::InfoRows(true),
        (AttributeType(Kind::MethodParameters),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/MethodParametersAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::MethodParameters),"of","([Ljava/lang/classfile/attribute/MethodParameterInfo;)Ljava/lang/classfile/attribute/MethodParametersAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (MethodParameterInfo,"name",OPTIONAL)=>Self::Abstract,
        (ParsedParameter,"name",OPTIONAL)=>Self::Field(1),
        (MethodParameterInfo,"of","(Ljava/util/Optional;I)Ljava/lang/classfile/attribute/MethodParameterInfo;")=>Self::Parameter(parameters::Op::Entry),
        (MethodParameterInfo,"ofParameter","(Ljava/util/Optional;I)Ljava/lang/classfile/attribute/MethodParameterInfo;")=>Self::Parameter(parameters::Op::Text),
        (MethodParameterInfo,"of","(Ljava/util/Optional;[Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/attribute/MethodParameterInfo;")=>Self::Parameter(parameters::Op::Flags),
        (AttributeType(Kind::EnclosingMethod),"enclosingClass",ENTRY)=>Self::Abstract,
        (Bound(Kind::EnclosingMethod),"enclosingClass",ENTRY)=>Self::Field(4),
        (AttributeType(Kind::EnclosingMethod),"enclosingMethod",OPTIONAL)=>Self::Abstract,
        (Bound(Kind::EnclosingMethod),"enclosingMethod",OPTIONAL)=>Self::Nesting(nesting::Op::Method),
        (AttributeType(Kind::EnclosingMethod),"enclosingMethodName",OPTIONAL)=>Self::Abstract,
        (Bound(Kind::EnclosingMethod),"enclosingMethodName",OPTIONAL)=>Self::Nesting(nesting::Op::Name),
        (AttributeType(Kind::EnclosingMethod),"enclosingMethodType",OPTIONAL)=>Self::Abstract,
        (Bound(Kind::EnclosingMethod),"enclosingMethodType",OPTIONAL)=>Self::Nesting(nesting::Op::Type),
        (AttributeType(Kind::EnclosingMethod),"enclosingMethodTypeSymbol",OPTIONAL)=>Self::Abstract,
        (Bound(Kind::EnclosingMethod),"enclosingMethodTypeSymbol",OPTIONAL)=>Self::Nesting(nesting::Op::Symbol),
        (AttributeType(Kind::EnclosingMethod),"of","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/util/Optional;)Ljava/lang/classfile/attribute/EnclosingMethodAttribute;")=>Self::Nesting(nesting::Op::Enclosing(false)),
        (AttributeType(Kind::EnclosingMethod),"of","(Ljava/lang/constant/ClassDesc;Ljava/util/Optional;Ljava/util/Optional;)Ljava/lang/classfile/attribute/EnclosingMethodAttribute;")=>Self::Nesting(nesting::Op::Enclosing(true)),
        (InnerClassInfo,"of","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/util/Optional;Ljava/util/Optional;I)Ljava/lang/classfile/attribute/InnerClassInfo;")=>Self::Nesting(nesting::Op::Inner),
        (InnerClassInfo,"of","(Ljava/lang/constant/ClassDesc;Ljava/util/Optional;Ljava/util/Optional;I)Ljava/lang/classfile/attribute/InnerClassInfo;")=>Self::Nesting(nesting::Op::InnerSymbol),
        (InnerClassInfo,"of","(Ljava/lang/constant/ClassDesc;Ljava/util/Optional;Ljava/util/Optional;[Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/attribute/InnerClassInfo;")=>Self::Nesting(nesting::Op::Flags),
        (AttributeType(Kind::InnerClasses),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/InnerClassesAttribute;")=>Self::AttributeOp(attributes::Op::Table(false)),
        (AttributeType(Kind::InnerClasses),"of","([Ljava/lang/classfile/attribute/InnerClassInfo;)Ljava/lang/classfile/attribute/InnerClassesAttribute;")=>Self::AttributeOp(attributes::Op::Table(true)),
        (AttributeType(Kind::InnerClasses), "classes", LIST) => Self::Abstract,
        (Bound(Kind::InnerClasses), "classes", LIST) => Self::InfoRows(false),
        (InnerClassInfo, "innerClass", ENTRY) => Self::Abstract,
        (InnerClassInfo, "outerClass" | "innerName", OPTIONAL) => Self::Abstract,
        (ParsedInner, "innerClass", ENTRY) => Self::Field(1),
        (ParsedInner, "outerClass", OPTIONAL) => Self::Field(2),
        (ParsedInner, "innerName", OPTIONAL) => Self::Field(3),
        (MethodParameterInfo | InnerClassInfo, "flagsMask", "()I") => Self::Abstract,
        (ParsedParameter | ParsedInner, "flagsMask", "()I") => Self::Mask,
        (MethodParameterInfo | InnerClassInfo, "flags", SET) => Self::InfoFlags,
        (MethodParameterInfo | InnerClassInfo, "has", "(Ljava/lang/reflect/AccessFlag;)Z") => Self::InfoHas,
        (ClassFileVersion,"of","(II)Ljava/lang/classfile/ClassFileVersion;")=>Self::NewVersion,
        (ClassFileVersion,"majorVersion"|"minorVersion","()I")=>Self::Abstract,
        (ParsedVersion,"majorVersion","()I")=>Self::Field(0),
        (ParsedVersion,"minorVersion","()I")=>Self::Field(1),
        (Superclass,"of","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/Superclass;")=>Self::OptionOp(options::Op::SuperclassOf),
        (Superclass,"superclassEntry",ENTRY)=>Self::Abstract,
        (ParsedSuperclass,"superclassEntry",ENTRY)=>Self::Field(0),
        (Interfaces,"of","(Ljava/util/List;)Ljava/lang/classfile/Interfaces;")=>Self::OptionOp(options::Op::InterfacesOf(false,false)),
        (Interfaces,"of","([Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/Interfaces;")=>Self::OptionOp(options::Op::InterfacesOf(false,true)),
        (Interfaces,"ofSymbols","(Ljava/util/List;)Ljava/lang/classfile/Interfaces;")=>Self::OptionOp(options::Op::InterfacesOf(true,false)),
        (Interfaces,"ofSymbols","([Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/Interfaces;")=>Self::OptionOp(options::Op::InterfacesOf(true,true)),
        (Interfaces,"interfaces",LIST)=>Self::Abstract,
        (ParsedInterfaces,"interfaces",LIST)=>Self::Field(0),
        (MethodModel,"code",OPTIONAL)=>Self::Abstract,
        (BufferedField,"fieldName",UTF8)=>Self::Field(0),
        (BufferedField,"fieldType",UTF8)=>Self::Field(1),
        (BufferedMethod,"methodName",UTF8)=>Self::Field(0),
        (BufferedMethod,"methodType",UTF8)=>Self::Field(1),
        (BufferedField|BufferedMethod,"flags",FLAG)=>Self::Field(2),
        (BufferedField|BufferedMethod,"attributes",LIST)=>Self::Field(3),
        (BufferedField|BufferedMethod,"parent",OPTIONAL)=>Self::Transform(generate::transform::Op::NoParent),
        (BufferedMethod|ParsedMethod,"code",OPTIONAL)=>Self::Code("code"),
        (CodeModel,"parent",OPTIONAL)=>Self::Abstract,
        (CodeModel,"exceptionHandlers",LIST)=>Self::Abstract,
        (AttributeType(Kind::Code),"codeArray","()[B")=>Self::Abstract,
        (AttributeType(Kind::Code),"labelToBci","(Ljava/lang/classfile/Label;)I")=>Self::Abstract,
        (Bound(Kind::Code),"codeArray","()[B")=>Self::Code("codeArray"),
        (Bound(Kind::Code),"labelToBci","(Ljava/lang/classfile/Label;)I")=>Self::Code("labelToBci"),
        (Bound(Kind::Code),"parent",OPTIONAL)=>Self::Code("parent"),
        (Bound(Kind::Code),"attributes",LIST)=>Self::Attributes,
        (Bound(Kind::Code),"elementList",LIST)=>Self::Code("elementList"),
        (Bound(Kind::Code),"exceptionHandlers",LIST)=>Self::Code("exceptionHandlers"),
        (Bound(Kind::Code),"forEach","(Ljava/util/function/Consumer;)V")=>Self::Traverse("forEach","(Ljava/util/function/Consumer;)V"),
        (CompoundElement,"toDebugString",TEXT)=>Self::DebugString,
        (CompoundElement,"elementList",LIST)=>Self::Elements,
        (CompoundElement,"iterator","()Ljava/util/Iterator;")=>Self::Traverse("iterator","()Ljava/util/Iterator;"),
        (CompoundElement,"elementStream","()Ljava/util/stream/Stream;")=>Self::Traverse("stream","()Ljava/util/stream/Stream;"),
        (CompoundElement,"forEach","(Ljava/util/function/Consumer;)V")=>Self::Abstract,
        (ParsedClass|ParsedField|ParsedMethod|BufferedField|BufferedMethod,"forEach","(Ljava/util/function/Consumer;)V")=>Self::Traverse("forEach","(Ljava/util/function/Consumer;)V"),
        (ParsedClass|ParsedField|ParsedMethod|BufferedField|BufferedMethod,"elementList",LIST)=>Self::Elements,
        (Attributes,"constantValue",MAPPER)=>Self::MapperFactory(Kind::ConstantValue),
        (Attributes,"code",MAPPER)=>Self::MapperFactory(Kind::Code),
        (Attributes,"exceptions",MAPPER)=>Self::MapperFactory(Kind::Exceptions),
        (Attributes,"innerClasses",MAPPER)=>Self::MapperFactory(Kind::InnerClasses),
        (Attributes,"enclosingMethod",MAPPER)=>Self::MapperFactory(Kind::EnclosingMethod),
        (Attributes,"synthetic",MAPPER)=>Self::MapperFactory(Kind::Synthetic),
        (Attributes,"signature",MAPPER)=>Self::MapperFactory(Kind::Signature),
        (Attributes,"sourceFile",MAPPER)=>Self::MapperFactory(Kind::SourceFile),
        (Attributes,"sourceDebugExtension",MAPPER)=>Self::MapperFactory(Kind::SourceDebugExtension),
        (Attributes,"deprecated",MAPPER)=>Self::MapperFactory(Kind::Deprecated),
        (Attributes,"runtimeVisibleAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeVisibleAnnotations),
        (Attributes,"runtimeInvisibleAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeInvisibleAnnotations),
        (Attributes,"runtimeVisibleParameterAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeVisibleParameterAnnotations),
        (Attributes,"runtimeInvisibleParameterAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeInvisibleParameterAnnotations),
        (Attributes,"runtimeVisibleTypeAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeVisibleTypeAnnotations),
        (Attributes,"runtimeInvisibleTypeAnnotations",MAPPER)=>Self::MapperFactory(Kind::RuntimeInvisibleTypeAnnotations),
        (Attributes,"annotationDefault",MAPPER)=>Self::MapperFactory(Kind::AnnotationDefault),
        (Attributes,"bootstrapMethods",MAPPER)=>Self::MapperFactory(Kind::BootstrapMethods),
        (Attributes,"methodParameters",MAPPER)=>Self::MapperFactory(Kind::MethodParameters),
        (Attributes,"module",MAPPER)=>Self::MapperFactory(Kind::Module),
        (Attributes,"modulePackages",MAPPER)=>Self::MapperFactory(Kind::ModulePackages),
        (Attributes,"moduleMainClass",MAPPER)=>Self::MapperFactory(Kind::ModuleMainClass),
        (Attributes,"nestHost",MAPPER)=>Self::MapperFactory(Kind::NestHost),
        (Attributes,"nestMembers",MAPPER)=>Self::MapperFactory(Kind::NestMembers),
        (Attributes,"record",MAPPER)=>Self::MapperFactory(Kind::Record),
        (Attributes,"permittedSubclasses",MAPPER)=>Self::MapperFactory(Kind::PermittedSubclasses),
        (Attributes,"characterRangeTable",MAPPER)=>Self::MapperFactory(Kind::CharacterRangeTable),
        (Attributes,"compilationId",MAPPER)=>Self::MapperFactory(Kind::CompilationID),
        (Attributes,"lineNumberTable",MAPPER)=>Self::MapperFactory(Kind::LineNumberTable),
        (Attributes,"localVariableTable",MAPPER)=>Self::MapperFactory(Kind::LocalVariableTable),
        (Attributes,"localVariableTypeTable",MAPPER)=>Self::MapperFactory(Kind::LocalVariableTypeTable),
        (Attributes,"moduleHashes",MAPPER)=>Self::MapperFactory(Kind::ModuleHashes),
        (Attributes,"moduleResolution",MAPPER)=>Self::MapperFactory(Kind::ModuleResolution),
        (Attributes,"moduleTarget",MAPPER)=>Self::MapperFactory(Kind::ModuleTarget),
        (Attributes,"sourceId",MAPPER)=>Self::MapperFactory(Kind::SourceID),
        (Attributes,"stackMapTable",MAPPER)=>Self::MapperFactory(Kind::StackMapTable),
        (AttributeMapper,"name",TEXT)=>Self::Abstract,
        (StandardMapper,"name",TEXT)=>Self::Field(0),
        (AttributeMapper,"allowMultiple","()Z")=>Self::SingleAttribute,
        (StandardMapper,"allowMultiple","()Z")=>Self::Field(1),
        (AttributeMapper,"stability","()Ljava/lang/classfile/AttributeMapper$AttributeStability;")=>Self::Abstract,
        (StandardMapper,"stability","()Ljava/lang/classfile/AttributeMapper$AttributeStability;")=>Self::OptionOp(options::Op::Stability),
        (CustomAttribute,"<init>","(Ljava/lang/classfile/AttributeMapper;)V")=>Self::Custom(custom::Op::Init),
        (CustomAttribute,"attributeMapper",MAPPER)=>Self::Custom(custom::Op::Mapper),
        (CustomAttribute,"attributeName",UTF8)=>Self::Custom(custom::Op::Name),
        (CustomAttribute,"toString",TEXT)=>Self::Custom(custom::Op::Text),
        (Attribute,"attributeMapper",MAPPER)=>Self::Abstract,
        (Bound(_),"attributeMapper",MAPPER)=>Self::Mapper,
        (AttributedElement,"findAttribute","(Ljava/lang/classfile/AttributeMapper;)Ljava/util/Optional;")=>Self::Find(false),
        (AttributedElement,"findAttributes","(Ljava/lang/classfile/AttributeMapper;)Ljava/util/List;")=>Self::Find(true),
        (AttributedElement,"attributes",LIST)=>Self::Abstract,
        (ParsedClass|ParsedField|ParsedMethod|ParsedComponent,"attributes",LIST)=>Self::Attributes,
        (Attribute,"attributeName",UTF8)=>Self::Abstract,
        (Bound(_),"attributeName",UTF8)=>Self::Field(0),
        (AttributeType(Kind::Deprecated),"of","()Ljava/lang/classfile/attribute/DeprecatedAttribute;")=>Self::AttributeOp(attributes::Op::Marker),
        (AttributeType(Kind::Synthetic),"of","()Ljava/lang/classfile/attribute/SyntheticAttribute;")=>Self::AttributeOp(attributes::Op::Marker),
        (AttributeType(Kind::SourceID),"sourceId",UTF8)=>Self::Abstract,
        (Bound(Kind::SourceID),"sourceId",UTF8)=>Self::Field(4),
        (AttributeType(Kind::SourceID),"of","(Ljava/lang/String;)Ljava/lang/classfile/attribute/SourceIDAttribute;")=>Self::AttributeOp(attributes::Op::Text),
        (AttributeType(Kind::SourceID),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/SourceIDAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::CompilationID),"compilationId",UTF8)=>Self::Abstract,
        (Bound(Kind::CompilationID),"compilationId",UTF8)=>Self::Field(4),
        (AttributeType(Kind::CompilationID),"of","(Ljava/lang/String;)Ljava/lang/classfile/attribute/CompilationIDAttribute;")=>Self::AttributeOp(attributes::Op::Text),
        (AttributeType(Kind::CompilationID),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/CompilationIDAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::SourceFile),"of","(Ljava/lang/String;)Ljava/lang/classfile/attribute/SourceFileAttribute;")=>Self::AttributeOp(attributes::Op::Text),
        (AttributeType(Kind::SourceFile),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/SourceFileAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::Signature),"of","(Ljava/lang/classfile/constantpool/Utf8Entry;)Ljava/lang/classfile/attribute/SignatureAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::NestHost),"nestHost",ENTRY)=>Self::Abstract,
        (Bound(Kind::NestHost),"nestHost",ENTRY)=>Self::Field(4),
        (AttributeType(Kind::NestHost),"of","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/NestHostAttribute;")=>Self::AttributeOp(attributes::Op::Class),
        (AttributeType(Kind::NestHost),"of","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/NestHostAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::ModuleMainClass),"mainClass",ENTRY)=>Self::Abstract,
        (Bound(Kind::ModuleMainClass),"mainClass",ENTRY)=>Self::Field(4),
        (AttributeType(Kind::ModuleMainClass),"of","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ModuleMainClassAttribute;")=>Self::AttributeOp(attributes::Op::Class),
        (AttributeType(Kind::ModuleMainClass),"of","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/ModuleMainClassAttribute;")=>Self::AttributeOp(attributes::Op::Entry),
        (AttributeType(Kind::NestMembers),"nestMembers",LIST)=>Self::Abstract,
        (Bound(Kind::NestMembers),"nestMembers",LIST)=>Self::AttributeOp(attributes::Op::Read(abi::NEST_MEMBERS)),
        (AttributeType(Kind::NestMembers),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/NestMembersAttribute;")=>Self::AttributeOp(attributes::Op::List(false,false)),
        (AttributeType(Kind::NestMembers),"of","([Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/NestMembersAttribute;")=>Self::AttributeOp(attributes::Op::List(false,true)),
        (AttributeType(Kind::NestMembers),"ofSymbols","(Ljava/util/List;)Ljava/lang/classfile/attribute/NestMembersAttribute;")=>Self::AttributeOp(attributes::Op::List(true,false)),
        (AttributeType(Kind::NestMembers),"ofSymbols","([Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/NestMembersAttribute;")=>Self::AttributeOp(attributes::Op::List(true,true)),
        (AttributeType(Kind::PermittedSubclasses),"permittedSubclasses",LIST)=>Self::Abstract,
        (Bound(Kind::PermittedSubclasses),"permittedSubclasses",LIST)=>Self::AttributeOp(attributes::Op::Read(abi::PERMITTED)),
        (AttributeType(Kind::PermittedSubclasses),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/PermittedSubclassesAttribute;")=>Self::AttributeOp(attributes::Op::List(false,false)),
        (AttributeType(Kind::PermittedSubclasses),"of","([Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/PermittedSubclassesAttribute;")=>Self::AttributeOp(attributes::Op::List(false,true)),
        (AttributeType(Kind::PermittedSubclasses),"ofSymbols","(Ljava/util/List;)Ljava/lang/classfile/attribute/PermittedSubclassesAttribute;")=>Self::AttributeOp(attributes::Op::List(true,false)),
        (AttributeType(Kind::PermittedSubclasses),"ofSymbols","([Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/PermittedSubclassesAttribute;")=>Self::AttributeOp(attributes::Op::List(true,true)),
        (AttributeType(Kind::Exceptions),"exceptions",LIST)=>Self::Abstract,
        (Bound(Kind::Exceptions),"exceptions",LIST)=>Self::AttributeOp(attributes::Op::Read(abi::THROWS)),
        (AttributeType(Kind::Exceptions),"of","(Ljava/util/List;)Ljava/lang/classfile/attribute/ExceptionsAttribute;")=>Self::AttributeOp(attributes::Op::List(false,false)),
        (AttributeType(Kind::Exceptions),"of","([Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/attribute/ExceptionsAttribute;")=>Self::AttributeOp(attributes::Op::List(false,true)),
        (AttributeType(Kind::Exceptions),"ofSymbols","(Ljava/util/List;)Ljava/lang/classfile/attribute/ExceptionsAttribute;")=>Self::AttributeOp(attributes::Op::List(true,false)),
        (AttributeType(Kind::Exceptions),"ofSymbols","([Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/attribute/ExceptionsAttribute;")=>Self::AttributeOp(attributes::Op::List(true,true)),
        (AttributeType(Kind::SourceFile),"sourceFile",UTF8)=>Self::Abstract,
        (AttributeType(Kind::Signature),"of","(Ljava/lang/classfile/Signature;)Ljava/lang/classfile/attribute/SignatureAttribute;")=>Self::AttributeOp(attributes::Op::Signature),
        (AttributeType(Kind::Signature),"asClassSignature","()Ljava/lang/classfile/ClassSignature;")=>Self::AttributeOp(attributes::Op::Declaration(false,false)),
        (AttributeType(Kind::Signature),"asMethodSignature","()Ljava/lang/classfile/MethodSignature;")=>Self::AttributeOp(attributes::Op::Declaration(true,false)),
        (AttributeType(Kind::Signature),"of","(Ljava/lang/classfile/ClassSignature;)Ljava/lang/classfile/attribute/SignatureAttribute;")=>Self::AttributeOp(attributes::Op::Declaration(false,true)),
        (AttributeType(Kind::Signature),"of","(Ljava/lang/classfile/MethodSignature;)Ljava/lang/classfile/attribute/SignatureAttribute;")=>Self::AttributeOp(attributes::Op::Declaration(true,true)),
        (AttributeType(Kind::Signature),"asTypeSignature","()Ljava/lang/classfile/Signature;")=>Self::AttributeOp(attributes::Op::TypeSignature),
        (AttributeType(Kind::Signature),"signature",UTF8)=>Self::Abstract,
        (Bound(Kind::SourceFile),"sourceFile",UTF8)=>Self::Field(4),
        (Bound(Kind::Signature),"signature",UTF8)=>Self::Field(4),
        (AttributeType(Kind::Code),"maxStack"|"maxLocals"|"codeLength","()I")=>Self::Abstract,
        (Bound(Kind::Code),"maxStack","()I")=>Self::CodeNumber(abi::MAX_STACK),
        (Bound(Kind::Code),"maxLocals","()I")=>Self::CodeNumber(abi::MAX_LOCALS),
        (Bound(Kind::Code),"codeLength","()I")=>Self::CodeNumber(abi::CODE_LENGTH),
        (File, "of", CONTEXT) => Self::Of,
        (File, "of", "([Ljava/lang/classfile/ClassFile$Option;)Ljava/lang/classfile/ClassFile;") => Self::OptionOp(options::Op::OfOptions),
        (File, "withOptions", "([Ljava/lang/classfile/ClassFile$Option;)Ljava/lang/classfile/ClassFile;") => Self::VarargsAbstract,
        (Context, "withOptions", "([Ljava/lang/classfile/ClassFile$Option;)Ljava/lang/classfile/ClassFile;") => Self::OptionOp(options::Op::WithOptions),
        (File, "latestMajorVersion", "()I") => Self::Latest(true),
        (File, "latestMinorVersion", "()I") => Self::Latest(false),
        (File, "verify", VERIFY_BYTES) => Self::Abstract,
        (File, "verify", VERIFY_MODEL) => Self::Abstract,
        (Context, "verify", VERIFY_BYTES) => Self::Verify(verify::Input::Bytes),
        (Context, "verify", VERIFY_MODEL) => Self::Verify(verify::Input::Model),
        (File, "verify", "(Ljava/nio/file/Path;)Ljava/util/List;") => Self::Verify(verify::Input::Path),
        (File, "parse", PARSE) => Self::Abstract,
        (File, "parse", "(Ljava/nio/file/Path;)Ljava/lang/classfile/ClassModel;") => Self::OptionOp(options::Op::ParsePath),
        (Context, "parse", PARSE) => Self::Parse,
        (AttributeMapperOption, "of", "(Ljava/util/function/Function;)Ljava/lang/classfile/ClassFile$AttributeMapperOption;") => Self::OptionOp(options::Op::AttrMapperOptionOf),
        (AttributeMapperOption, "attributeMapper", "()Ljava/util/function/Function;") => Self::Abstract,
        (ParsedAttributeMapperOption, "attributeMapper", "()Ljava/util/function/Function;") => Self::Field(0),
        (ClassHierarchyResolverOption, "of", "(Ljava/lang/classfile/ClassHierarchyResolver;)Ljava/lang/classfile/ClassFile$ClassHierarchyResolverOption;") => Self::OptionOp(options::Op::HierarchyOptionOf),
        (ClassHierarchyResolverOption, "classHierarchyResolver", "()Ljava/lang/classfile/ClassHierarchyResolver;") => Self::Abstract,
        (ParsedClassHierarchyResolverOption, "classHierarchyResolver", "()Ljava/lang/classfile/ClassHierarchyResolver;") => Self::Field(0),
        (ClassHierarchyInfo, "ofClass", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/ClassHierarchyResolver$ClassHierarchyInfo;") => Self::OptionOp(options::Op::InfoOfClass),
        (ClassHierarchyInfo, "ofInterface", "()Ljava/lang/classfile/ClassHierarchyResolver$ClassHierarchyInfo;") => Self::OptionOp(options::Op::InfoOfInterface),
        (ClassHierarchyResolver, "defaultResolver", "()Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverDefault),
        (ClassHierarchyResolver, "getClassInfo", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/ClassHierarchyResolver$ClassHierarchyInfo;") => Self::Abstract,
        (HierarchyResolverImpl, "getClassInfo", "(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/ClassHierarchyResolver$ClassHierarchyInfo;") => Self::OptionOp(options::Op::ResolverGetInfo),
        (ClassHierarchyResolver, "orElse", "(Ljava/lang/classfile/ClassHierarchyResolver;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOrElse),
        (ClassHierarchyResolver, "cached", "(Ljava/util/function/Supplier;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverCached(true)),
        (ClassHierarchyResolver, "cached", "()Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverCached(false)),
        (ClassHierarchyResolver, "of", "(Ljava/util/Collection;Ljava/util/Map;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOfMap),
        (ClassHierarchyResolver, "ofClassLoading", "(Ljava/lang/ClassLoader;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOfClassLoading(false)),
        (ClassHierarchyResolver, "ofClassLoading", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOfClassLoading(true)),
        (ClassHierarchyResolver, "ofResourceParsing", "(Ljava/util/function/Function;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOfResourceParsing(false)),
        (ClassHierarchyResolver, "ofResourceParsing", "(Ljava/lang/ClassLoader;)Ljava/lang/classfile/ClassHierarchyResolver;") => Self::OptionOp(options::Op::ResolverOfResourceParsing(true)),
        (ClassModel, "constantPool", "()Ljava/lang/classfile/constantpool/ConstantPool;") => Self::Abstract,
        (DefaultMapper,"apply","(Ljava/lang/Object;)Ljava/lang/Object;")=>Self::Reader(reader::Op::NoMapping),
        (ClassReader,"customAttributes","()Ljava/util/function/Function;")=>Self::Abstract,
        (ParsedPool,"customAttributes","()Ljava/util/function/Function;")=>Self::Reader(reader::Op::Mapper),
        (ClassReader,"flags","()I")=>Self::Abstract,
        (ParsedPool,"flags","()I")=>Self::Reader(reader::Op::Flags),
        (ClassReader,"thisClassEntry",ENTRY)=>Self::Abstract,
        (ParsedPool,"thisClassEntry",ENTRY)=>Self::Reader(reader::Op::This),
        (ClassReader,"superclassEntry",OPTIONAL)=>Self::Abstract,
        (ParsedPool,"superclassEntry",OPTIONAL)=>Self::Reader(reader::Op::Super),
        (ClassReader,"classfileLength","()I")=>Self::Abstract,
        (ParsedPool,"classfileLength","()I")=>Self::Reader(reader::Op::Length),
        (ClassReader,"readBytes","(II)[B")=>Self::Abstract,
        (ParsedPool,"readBytes","(II)[B")=>Self::Reader(reader::Op::Bytes),
        (ClassReader,"copyBytesTo","(Ljava/lang/classfile/BufWriter;II)V")=>Self::Abstract,
        (ParsedPool,"copyBytesTo","(Ljava/lang/classfile/BufWriter;II)V")=>Self::Reader(reader::Op::Copy),
        (ClassReader,"readU1","(I)I")=>Self::Abstract,
        (ParsedPool,"readU1","(I)I")=>Self::Reader(reader::Op::Number(1, false, false)),
        (ClassReader,"readS1","(I)I")=>Self::Abstract,
        (ParsedPool,"readS1","(I)I")=>Self::Reader(reader::Op::Number(1, true, false)),
        (ClassReader,"readU2","(I)I")=>Self::Abstract,
        (ParsedPool,"readU2","(I)I")=>Self::Reader(reader::Op::Number(2, false, false)),
        (ClassReader,"readS2","(I)I")=>Self::Abstract,
        (ParsedPool,"readS2","(I)I")=>Self::Reader(reader::Op::Number(2, true, false)),
        (ClassReader,"readInt","(I)I")=>Self::Abstract,
        (ParsedPool,"readInt","(I)I")=>Self::Reader(reader::Op::Number(4, false, false)),
        (ClassReader,"readLong","(I)J")=>Self::Abstract,
        (ParsedPool,"readLong","(I)J")=>Self::Reader(reader::Op::Number(8, false, false)),
        (ClassReader,"readFloat","(I)F")=>Self::Abstract,
        (ParsedPool,"readFloat","(I)F")=>Self::Reader(reader::Op::Number(4, false, true)),
        (ClassReader,"readDouble","(I)D")=>Self::Abstract,
        (ParsedPool,"readDouble","(I)D")=>Self::Reader(reader::Op::Number(8, false, true)),
        (ClassReader,"readEntry","(I)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Abstract,
        (ParsedPool,"readEntry","(I)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Reader(reader::Op::Entry(false, false)),
        (ClassReader,"readEntry","(ILjava/lang/Class;)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Abstract,
        (ParsedPool,"readEntry","(ILjava/lang/Class;)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Reader(reader::Op::Entry(false, true)),
        (ClassReader,"readEntryOrNull","(I)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Abstract,
        (ParsedPool,"readEntryOrNull","(I)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Reader(reader::Op::Entry(true, false)),
        (ClassReader,"readEntryOrNull","(ILjava/lang/Class;)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Abstract,
        (ParsedPool,"readEntryOrNull","(ILjava/lang/Class;)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::Reader(reader::Op::Entry(true, true)),
        (File,"buildModule","(Ljava/lang/classfile/attribute/ModuleAttribute;)[B")=>Self::Generate(generate::Op::Module(false)),
        (File,"buildModuleTo","(Ljava/nio/file/Path;Ljava/lang/classfile/attribute/ModuleAttribute;)V")=>Self::Generate(generate::Op::WriteTo("buildModule","(Ljava/lang/classfile/attribute/ModuleAttribute;)[B")),
        (File,"buildModule","(Ljava/lang/classfile/attribute/ModuleAttribute;Ljava/util/function/Consumer;)[B")=>Self::Generate(generate::Op::Module(true)),
        (File,"buildModuleTo","(Ljava/nio/file/Path;Ljava/lang/classfile/attribute/ModuleAttribute;Ljava/util/function/Consumer;)V")=>Self::Generate(generate::Op::WriteTo("buildModule","(Ljava/lang/classfile/attribute/ModuleAttribute;Ljava/util/function/Consumer;)[B")),
        (File,"buildTo","(Ljava/nio/file/Path;Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)V")=>Self::Generate(generate::Op::WriteTo("build","(Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)[B")),
        (File,"buildTo","(Ljava/nio/file/Path;Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/constantpool/ConstantPoolBuilder;Ljava/util/function/Consumer;)V")=>Self::Generate(generate::Op::WriteTo("build","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/constantpool/ConstantPoolBuilder;Ljava/util/function/Consumer;)[B")),
        (ModuleConsumer,"accept","(Ljava/lang/Object;)V")=>Self::Generate(generate::Op::ModuleAccept),
        (File,"build","(Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)[B")=>Self::Generate(generate::Op::BuildDesc),
        (File,"build","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/constantpool/ConstantPoolBuilder;Ljava/util/function/Consumer;)[B")=>Self::Abstract,
        (Context,"build","(Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/constantpool/ConstantPoolBuilder;Ljava/util/function/Consumer;)[B")=>Self::Generate(generate::Op::Build),
        (ClassTransform,"transformingMethods","(Ljava/lang/classfile/MethodTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Nested(4,false,false)),
        (ClassTransform,"transformingMethods","(Ljava/util/function/Predicate;Ljava/lang/classfile/MethodTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Nested(4,true,false)),
        (ClassTransform,"transformingMethodBodies","(Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Nested(4,false,true)),
        (ClassTransform,"transformingMethodBodies","(Ljava/util/function/Predicate;Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Nested(4,true,true)),
        (ClassTransform,"transformingFields","(Ljava/lang/classfile/FieldTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Nested(5,false,false)),
        (MethodTransform,"transformingCode","(Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/MethodTransform;")=>Self::Transform(generate::transform::Op::Nested(6,false,false)),
        (MethodBuilder,"transformCode","(Ljava/lang/classfile/CodeModel;Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/MethodBuilder;")=>Self::Abstract,
        (DirectMethodBuilder,"transformCode","(Ljava/lang/classfile/CodeModel;Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/MethodBuilder;")=>Self::Transform(generate::transform::Op::Code),
        (DirectCodeBuilder,"$tagDesc","(I)Ljava/lang/constant/ClassDesc;")=>Self::Emit(generate::body::Op::TagDesc),
        (DirectCodeBuilder,"$joinTag","(II)I")=>Self::Emit(generate::body::Op::JoinTag),
        (DirectCodeBuilder,"$joinLocals","([I[I)[I")=>Self::Emit(generate::body::Op::JoinLocals),
        (DirectCodeBuilder,"$commonType","(Ljava/lang/constant/ClassDesc;Ljava/lang/constant/ClassDesc;)Ljava/lang/constant/ClassDesc;")=>Self::Emit(generate::body::Op::CommonType),
        (DirectCodeBuilder,"$mapLabel","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/Label;")=>Self::Emit(generate::body::Op::MapLabel),
        (ClassFileTransform,"andThen","(Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileTransform;")=>Self::Abstract,
        (ClassTransform,"andThen","(Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileTransform;")=>Self::Transform(generate::transform::Op::Then(ClassTransformImpl,true)),
        (ClassTransform,"andThen","(Ljava/lang/classfile/ClassTransform;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Then(ClassTransformImpl,false)),
        (FieldTransform,"andThen","(Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileTransform;")=>Self::Transform(generate::transform::Op::Then(FieldTransformImpl,true)),
        (FieldTransform,"andThen","(Ljava/lang/classfile/FieldTransform;)Ljava/lang/classfile/FieldTransform;")=>Self::Transform(generate::transform::Op::Then(FieldTransformImpl,false)),
        (MethodTransform,"andThen","(Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileTransform;")=>Self::Transform(generate::transform::Op::Then(MethodTransformImpl,true)),
        (MethodTransform,"andThen","(Ljava/lang/classfile/MethodTransform;)Ljava/lang/classfile/MethodTransform;")=>Self::Transform(generate::transform::Op::Then(MethodTransformImpl,false)),
        (CodeTransform,"andThen","(Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileTransform;")=>Self::Transform(generate::transform::Op::Then(CodeTransformImpl,true)),
        (CodeTransform,"andThen","(Ljava/lang/classfile/CodeTransform;)Ljava/lang/classfile/CodeTransform;")=>Self::Transform(generate::transform::Op::Then(CodeTransformImpl,false)),
        (TransformConsumer,"$resolve","(Ljava/lang/classfile/ClassFileBuilder;Ljava/lang/classfile/ClassFileTransform;Ljava/util/List;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Transform(generate::transform::Op::Resolve),
        (CodeBuilder,"transforming","(Ljava/lang/classfile/CodeTransform;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Transform(generate::transform::Op::Stream),
        (ChainedClassBuilder|ChainedMethodBuilder|ChainedFieldBuilder|ChainedCodeBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Transform(generate::transform::Op::Pass),
        (ChainedClassBuilder|ChainedMethodBuilder|ChainedFieldBuilder|ChainedCodeBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Transform(generate::transform::Op::Pool),
        (ClassFileTransform,"accept","(Ljava/lang/classfile/ClassFileBuilder;Ljava/lang/classfile/ClassFileElement;)V")=>Self::Abstract,
        (ClassFileTransform,"atStart","(Ljava/lang/classfile/ClassFileBuilder;)V")=>Self::Transform(generate::transform::Op::Empty),
        (ClassFileTransform,"atEnd","(Ljava/lang/classfile/ClassFileBuilder;)V")=>Self::Transform(generate::transform::Op::Empty),
        (ClassFileBuilder,"transform","(Ljava/lang/classfile/CompoundElement;Ljava/lang/classfile/ClassFileTransform;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Transform(generate::transform::Op::Apply),
        (TransformConsumer,"accept","(Ljava/lang/Object;)V")=>Self::Transform(generate::transform::Op::Run),
        (File,"transformClass","(Ljava/lang/classfile/ClassModel;Ljava/lang/classfile/ClassTransform;)[B")=>Self::Transform(generate::transform::Op::Rewrite(0)),
        (File,"transformClass","(Ljava/lang/classfile/ClassModel;Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/ClassTransform;)[B")=>Self::Abstract,
        (Context,"transformClass","(Ljava/lang/classfile/ClassModel;Ljava/lang/classfile/constantpool/ClassEntry;Ljava/lang/classfile/ClassTransform;)[B")=>Self::Transform(generate::transform::Op::Rewrite(1)),
        (File,"transformClass","(Ljava/lang/classfile/ClassModel;Ljava/lang/constant/ClassDesc;Ljava/lang/classfile/ClassTransform;)[B")=>Self::Transform(generate::transform::Op::Rewrite(2)),
        (ClassBuilder,"transformMethod","(Ljava/lang/classfile/MethodModel;Ljava/lang/classfile/MethodTransform;)Ljava/lang/classfile/ClassBuilder;")=>Self::Abstract,
        (DirectBuilder,"transformMethod","(Ljava/lang/classfile/MethodModel;Ljava/lang/classfile/MethodTransform;)Ljava/lang/classfile/ClassBuilder;")=>Self::Transform(generate::transform::Op::Member(true)),
        (ClassBuilder,"transformField","(Ljava/lang/classfile/FieldModel;Ljava/lang/classfile/FieldTransform;)Ljava/lang/classfile/ClassBuilder;")=>Self::Abstract,
        (DirectBuilder,"transformField","(Ljava/lang/classfile/FieldModel;Ljava/lang/classfile/FieldTransform;)Ljava/lang/classfile/ClassBuilder;")=>Self::Transform(generate::transform::Op::Member(false)),
        (ClassTransform,"dropping","(Ljava/util/function/Predicate;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Factory(ClassTransformImpl,0)),
        (ClassTransform,"endHandler","(Ljava/util/function/Consumer;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Factory(ClassTransformImpl,1)),
        (ClassTransform,"ofStateful","(Ljava/util/function/Supplier;)Ljava/lang/classfile/ClassTransform;")=>Self::Transform(generate::transform::Op::Factory(ClassTransformImpl,2)),
        (MethodTransform,"dropping","(Ljava/util/function/Predicate;)Ljava/lang/classfile/MethodTransform;")=>Self::Transform(generate::transform::Op::Factory(MethodTransformImpl,0)),
        (MethodTransform,"endHandler","(Ljava/util/function/Consumer;)Ljava/lang/classfile/MethodTransform;")=>Self::Transform(generate::transform::Op::Factory(MethodTransformImpl,1)),
        (MethodTransform,"ofStateful","(Ljava/util/function/Supplier;)Ljava/lang/classfile/MethodTransform;")=>Self::Transform(generate::transform::Op::Factory(MethodTransformImpl,2)),
        (FieldTransform,"dropping","(Ljava/util/function/Predicate;)Ljava/lang/classfile/FieldTransform;")=>Self::Transform(generate::transform::Op::Factory(FieldTransformImpl,0)),
        (FieldTransform,"endHandler","(Ljava/util/function/Consumer;)Ljava/lang/classfile/FieldTransform;")=>Self::Transform(generate::transform::Op::Factory(FieldTransformImpl,1)),
        (FieldTransform,"ofStateful","(Ljava/util/function/Supplier;)Ljava/lang/classfile/FieldTransform;")=>Self::Transform(generate::transform::Op::Factory(FieldTransformImpl,2)),
        (CodeTransform,"endHandler","(Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeTransform;")=>Self::Transform(generate::transform::Op::Factory(CodeTransformImpl,1)),
        (CodeTransform,"ofStateful","(Ljava/util/function/Supplier;)Ljava/lang/classfile/CodeTransform;")=>Self::Transform(generate::transform::Op::Factory(CodeTransformImpl,2)),
        (ClassTransformImpl|MethodTransformImpl|FieldTransformImpl|CodeTransformImpl,"accept","(Ljava/lang/classfile/ClassFileBuilder;Ljava/lang/classfile/ClassFileElement;)V")=>Self::Transform(generate::transform::Op::Filter),
        (ClassTransformImpl|MethodTransformImpl|FieldTransformImpl|CodeTransformImpl,"atEnd","(Ljava/lang/classfile/ClassFileBuilder;)V")=>Self::Transform(generate::transform::Op::Finish),
        (ClassFileBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Abstract,
        (ClassFileBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Abstract,
        (DirectBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Field(0),
        (DirectBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Generate(generate::Op::With(DirectBuilder)),
        (ClassFileBuilder,"accept","(Ljava/lang/classfile/ClassFileElement;)V")=>Self::Generate(generate::Op::Accept(false)),
        (ClassFileBuilder,"accept","(Ljava/lang/Object;)V")=>Self::Generate(generate::Op::Accept(true)),
        (DirectFieldBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Field(0),
        (DirectFieldBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Generate(generate::Op::With(DirectFieldBuilder)),
        (FieldBuilder,"withFlags","(I)Ljava/lang/classfile/FieldBuilder;")=>Self::Generate(generate::Op::Flags(DirectFieldBuilder,false)),
        (FieldBuilder,"withFlags","([Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/FieldBuilder;")=>Self::Generate(generate::Op::Flags(DirectFieldBuilder,true)),
        (ClassBuilder,"withField","(Ljava/lang/String;Ljava/lang/constant/ClassDesc;I)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectFieldBuilder,true,false)),
        (ClassBuilder,"withField","(Ljava/lang/String;Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectFieldBuilder,true,true)),
        (ClassBuilder,"withField","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;I)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectFieldBuilder,false,false)),
        (ClassBuilder,"withField","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Abstract,
        (DirectBuilder,"withField","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectFieldBuilder,false,true)),
        (DirectMethodBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Field(0),
        (DirectMethodBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Generate(generate::Op::With(DirectMethodBuilder)),
        (MethodBuilder,"withFlags","(I)Ljava/lang/classfile/MethodBuilder;")=>Self::Generate(generate::Op::Flags(DirectMethodBuilder,false)),
        (MethodBuilder,"withFlags","([Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/MethodBuilder;")=>Self::Generate(generate::Op::Flags(DirectMethodBuilder,true)),
        (ClassBuilder,"withMethod","(Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;ILjava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectMethodBuilder,true,true)),
        (ClassBuilder,"withMethod","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;ILjava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Abstract,
        (DirectBuilder,"withMethod","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;ILjava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Member(DirectMethodBuilder,false,true)),
        (ClassBuilder,"withMethodBody","(Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;ILjava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::MethodBody(true)),
        (ClassBuilder,"withMethodBody","(Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;ILjava/util/function/Consumer;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::MethodBody(false)),
        (MethodBuilder,"withCode","(Ljava/util/function/Consumer;)Ljava/lang/classfile/MethodBuilder;")=>Self::Abstract,
        (DirectMethodBuilder,"withCode","(Ljava/util/function/Consumer;)Ljava/lang/classfile/MethodBuilder;")=>Self::Emit(generate::body::Op::Build),
        (GeneratedCode,"attributeMapper",MAPPER)=>Self::Emit(generate::body::Op::Mapper),
        (GeneratedCode,"attributeName",UTF8)=>Self::Emit(generate::body::Op::Name),
        (BlockBuilder,"breakLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (BlockImpl,"startLabel","()Ljava/lang/classfile/Label;")=>Self::Field(1),
        (BlockImpl,"endLabel","()Ljava/lang/classfile/Label;")=>Self::Field(2),
        (BlockImpl,"breakLabel","()Ljava/lang/classfile/Label;")=>Self::Field(3),
        (BlockImpl,"allocateLocal","(Ljava/lang/classfile/TypeKind;)I")=>Self::Emit(generate::body::Op::BlockLocal),
        (BlockImpl,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Emit(generate::body::Op::Forward("constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")),
        (BlockImpl,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Emit(generate::body::Op::Forward("with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")),
        (CodeBuilder|BlockImpl,"block","(Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(0,false)),
        (CodeBuilder|BlockImpl,"ifThen","(Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(1,false)),
        (CodeBuilder|BlockImpl,"ifThen","(Ljava/lang/classfile/Opcode;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(1,true)),
        (CodeBuilder|BlockImpl,"ifThenElse","(Ljava/util/function/Consumer;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(2,false)),
        (CodeBuilder|BlockImpl,"ifThenElse","(Ljava/lang/classfile/Opcode;Ljava/util/function/Consumer;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(2,true)),
        (CodeBuilder|BlockImpl,"trying","(Ljava/util/function/Consumer;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Structured(3,false)),
        (CatchBuilder,"catching","(Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder$CatchBuilder;")=>Self::Abstract,
        (CatchBuilder,"catchingMulti","(Ljava/util/List;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder$CatchBuilder;")=>Self::Abstract,
        (CatchBuilder,"catchingAll","(Ljava/util/function/Consumer;)V")=>Self::Abstract,
        (Catches,"catching","(Ljava/lang/constant/ClassDesc;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder$CatchBuilder;")=>Self::Emit(generate::body::Op::Catching(1)),
        (Catches,"catchingMulti","(Ljava/util/List;Ljava/util/function/Consumer;)Ljava/lang/classfile/CodeBuilder$CatchBuilder;")=>Self::Emit(generate::body::Op::Catching(2)),
        (Catches,"catchingAll","(Ljava/util/function/Consumer;)V")=>Self::Emit(generate::body::Op::Catching(0)),
        (DirectCodeBuilder,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Field(0),
        (DirectCodeBuilder,"with","(Ljava/lang/classfile/ClassFileElement;)Ljava/lang/classfile/ClassFileBuilder;")=>Self::Emit(generate::body::Op::With),
        (CodeBuilder,"parameterSlot","(I)I")=>Self::Abstract,
        (DirectCodeBuilder,"parameterSlot","(I)I")=>Self::Emit(generate::body::Op::Parameter),
        (CodeBuilder,"receiverSlot","()I")=>Self::Abstract,
        (DirectCodeBuilder,"receiverSlot","()I")=>Self::Emit(generate::body::Op::Receiver),
        (CodeBuilder,"allocateLocal","(Ljava/lang/classfile/TypeKind;)I")=>Self::Abstract,
        (DirectCodeBuilder,"allocateLocal","(Ljava/lang/classfile/TypeKind;)I")=>Self::Emit(generate::body::Op::Allocate),
        (CodeBuilder,"loadConstant","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Int)),
        (CodeBuilder,"loadConstant","(J)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Long)),
        (CodeBuilder,"loadConstant","(F)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Float)),
        (CodeBuilder,"loadConstant","(D)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Double)),
        (CodeBuilder,"loadConstant","(Ljava/lang/constant/ConstantDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Object)),
        (CodeBuilder,"ldc","(Ljava/lang/constant/ConstantDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Desc)),
        (CodeBuilder,"ldc","(Ljava/lang/classfile/constantpool/LoadableConstantEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Load(generate::body::Load::Entry)),
        (CodeBuilder,"getstatic","(Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(178,generate::body::Form::Entry)),
        (CodeBuilder,"getstatic","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(178,generate::body::Form::Symbol)),
        (CodeBuilder,"putstatic","(Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(179,generate::body::Form::Entry)),
        (CodeBuilder,"putstatic","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(179,generate::body::Form::Symbol)),
        (CodeBuilder,"getfield","(Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(180,generate::body::Form::Entry)),
        (CodeBuilder,"getfield","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(180,generate::body::Form::Symbol)),
        (CodeBuilder,"putfield","(Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(181,generate::body::Form::Entry)),
        (CodeBuilder,"putfield","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(181,generate::body::Form::Symbol)),
        (CodeBuilder,"invokevirtual","(Ljava/lang/classfile/constantpool/MethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(182,generate::body::Form::Entry)),
        (CodeBuilder,"invokevirtual","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(182,generate::body::Form::Symbol)),
        (CodeBuilder,"invokespecial","(Ljava/lang/classfile/constantpool/MethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(183,generate::body::Form::Entry)),
        (CodeBuilder,"invokespecial","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(183,generate::body::Form::Symbol)),
        (CodeBuilder,"invokespecial","(Ljava/lang/classfile/constantpool/InterfaceMethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(183,generate::body::Form::Interface)),
        (CodeBuilder,"invokespecial","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;Z)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(183,generate::body::Form::Select)),
        (CodeBuilder,"invokestatic","(Ljava/lang/classfile/constantpool/MethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(184,generate::body::Form::Entry)),
        (CodeBuilder,"invokestatic","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(184,generate::body::Form::Symbol)),
        (CodeBuilder,"invokestatic","(Ljava/lang/classfile/constantpool/InterfaceMethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(184,generate::body::Form::Interface)),
        (CodeBuilder,"invokestatic","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;Z)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(184,generate::body::Form::Select)),
        (CodeBuilder,"invokeinterface","(Ljava/lang/classfile/constantpool/InterfaceMethodRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(185,generate::body::Form::Entry)),
        (CodeBuilder,"invokeinterface","(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(185,generate::body::Form::Symbol)),
        (CodeBuilder,"invokedynamic","(Ljava/lang/classfile/constantpool/InvokeDynamicEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(186,generate::body::Form::Entry)),
        (CodeBuilder,"invokedynamic","(Ljava/lang/constant/DynamicCallSiteDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(186,generate::body::Form::Symbol)),
        (CodeBuilder,"new_","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(187,generate::body::Form::Entry)),
        (CodeBuilder,"new_","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(187,generate::body::Form::Symbol)),
        (CodeBuilder,"anewarray","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(189,generate::body::Form::Entry)),
        (CodeBuilder,"anewarray","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(189,generate::body::Form::Symbol)),
        (CodeBuilder,"checkcast","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(192,generate::body::Form::Entry)),
        (CodeBuilder,"checkcast","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(192,generate::body::Form::Symbol)),
        (CodeBuilder,"instanceOf","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(193,generate::body::Form::Entry)),
        (CodeBuilder,"instanceOf","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Reference(193,generate::body::Form::Symbol)),
        (CodeBuilder,"startLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (DirectCodeBuilder,"startLabel","()Ljava/lang/classfile/Label;")=>Self::Emit(generate::body::Op::Start),
        (CodeBuilder,"endLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (DirectCodeBuilder,"endLabel","()Ljava/lang/classfile/Label;")=>Self::Emit(generate::body::Op::End),
        (CodeBuilder,"newLabel","()Ljava/lang/classfile/Label;")=>Self::Abstract,
        (DirectCodeBuilder,"newLabel","()Ljava/lang/classfile/Label;")=>Self::Emit(generate::body::Op::New),
        (CodeBuilder,"newBoundLabel","()Ljava/lang/classfile/Label;")=>Self::Emit(generate::body::Op::Bound),
        (CodeBuilder,"labelBinding","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Bind),
        (CodeBuilder,"branch","(Ljava/lang/classfile/Opcode;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Branch),
        (CodeBuilder,"ifeq","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(153)),
        (CodeBuilder,"ifne","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(154)),
        (CodeBuilder,"iflt","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(155)),
        (CodeBuilder,"ifge","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(156)),
        (CodeBuilder,"ifgt","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(157)),
        (CodeBuilder,"ifle","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(158)),
        (CodeBuilder,"if_icmpeq","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(159)),
        (CodeBuilder,"if_icmpne","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(160)),
        (CodeBuilder,"if_icmplt","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(161)),
        (CodeBuilder,"if_icmpge","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(162)),
        (CodeBuilder,"if_icmpgt","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(163)),
        (CodeBuilder,"if_icmple","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(164)),
        (CodeBuilder,"if_acmpeq","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(165)),
        (CodeBuilder,"if_acmpne","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(166)),
        (CodeBuilder,"characterRange","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;III)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Scope(generate::body::Scope::Range,false)),
        (CodeBuilder,"localVariable","(ILjava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Scope(generate::body::Scope::Variable,false)),
        (CodeBuilder,"localVariable","(ILjava/lang/String;Ljava/lang/constant/ClassDesc;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Scope(generate::body::Scope::Variable,true)),
        (CodeBuilder,"localVariableType","(ILjava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/constantpool/Utf8Entry;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Scope(generate::body::Scope::Generic,false)),
        (CodeBuilder,"localVariableType","(ILjava/lang/String;Ljava/lang/classfile/Signature;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Scope(generate::body::Scope::Generic,true)),
        (CodeBuilder,"lineNumber","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Line),
        (CodeBuilder,"fieldAccess","(Ljava/lang/classfile/Opcode;Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Member(generate::body::Member::Field)),
        (CodeBuilder,"fieldAccess","(Ljava/lang/classfile/Opcode;Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Member(generate::body::Member::FieldSymbol)),
        (CodeBuilder,"invoke","(Ljava/lang/classfile/Opcode;Ljava/lang/classfile/constantpool/MemberRefEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Member(generate::body::Member::Invoke)),
        (CodeBuilder,"invoke","(Ljava/lang/classfile/Opcode;Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;Z)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Member(generate::body::Member::InvokeSymbol)),
        (CodeBuilder,"loadLocal","(Ljava/lang/classfile/TypeKind;I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Local(false))),
        (CodeBuilder,"storeLocal","(Ljava/lang/classfile/TypeKind;I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Local(true))),
        (CodeBuilder,"arrayLoad","(Ljava/lang/classfile/TypeKind;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Array(false))),
        (CodeBuilder,"arrayStore","(Ljava/lang/classfile/TypeKind;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Array(true))),
        (CodeBuilder,"return_","(Ljava/lang/classfile/TypeKind;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Return)),
        (CodeBuilder,"conversion","(Ljava/lang/classfile/TypeKind;Ljava/lang/classfile/TypeKind;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Convert)),
        (CodeBuilder,"newarray","(Ljava/lang/classfile/TypeKind;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::NewArray)),
        (CodeBuilder,"multianewarray","(Ljava/lang/classfile/constantpool/ClassEntry;I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Multi(false))),
        (CodeBuilder,"multianewarray","(Ljava/lang/constant/ClassDesc;I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Typed(generate::body::Typed::Multi(true))),
        (CodeBuilder,"lookupswitch","(Ljava/lang/classfile/Label;Ljava/util/List;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::LookupSwitch),
        (CodeBuilder,"tableswitch","(Ljava/lang/classfile/Label;Ljava/util/List;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::TableSwitch(false)),
        (CodeBuilder,"tableswitch","(IILjava/lang/classfile/Label;Ljava/util/List;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::TableSwitch(true)),
        (CodeBuilder,"goto_","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(167)),
        (CodeBuilder,"ifnull","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(198)),
        (CodeBuilder,"ifnonnull","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(199)),
        (CodeBuilder,"goto_w","(Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Jump(200)),
        (DirectCodeBuilder,"$resume","()V")=>Self::Emit(generate::body::Op::Resume),
        (GeneratedCode,"$finish","(Ljava/lang/classfile/ClassBuilder;)V")=>Self::Emit(generate::body::Op::Finish),
        (CodeBuilder,"exceptionCatch","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Catch(generate::body::Catch::Entry)),
        (CodeBuilder,"exceptionCatch","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Catch(generate::body::Catch::Symbol)),
        (CodeBuilder,"exceptionCatch","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/util/Optional;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Catch(generate::body::Catch::Optional)),
        (CodeBuilder,"exceptionCatchAll","(Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;Ljava/lang/classfile/Label;)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Catch(generate::body::Catch::All)),
        (CodeBuilder,"nop","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x00)),
        (CodeBuilder,"aconst_null","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x01)),
        (CodeBuilder,"iconst_m1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x02)),
        (CodeBuilder,"iconst_0","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x03)),
        (CodeBuilder,"iconst_1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x04)),
        (CodeBuilder,"iconst_2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x05)),
        (CodeBuilder,"iconst_3","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x06)),
        (CodeBuilder,"iconst_4","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x07)),
        (CodeBuilder,"iconst_5","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x08)),
        (CodeBuilder,"lconst_0","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x09)),
        (CodeBuilder,"lconst_1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0a)),
        (CodeBuilder,"fconst_0","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0b)),
        (CodeBuilder,"fconst_1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0c)),
        (CodeBuilder,"fconst_2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0d)),
        (CodeBuilder,"dconst_0","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0e)),
        (CodeBuilder,"dconst_1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x0f)),
        (CodeBuilder,"bipush","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x10)),
        (CodeBuilder,"sipush","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x11)),
        (CodeBuilder,"iload","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x15)),
        (CodeBuilder,"lload","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x16)),
        (CodeBuilder,"fload","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x17)),
        (CodeBuilder,"dload","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x18)),
        (CodeBuilder,"aload","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x19)),
        (CodeBuilder,"iaload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x2e)),
        (CodeBuilder,"laload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x2f)),
        (CodeBuilder,"faload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x30)),
        (CodeBuilder,"daload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x31)),
        (CodeBuilder,"aaload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x32)),
        (CodeBuilder,"baload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x33)),
        (CodeBuilder,"caload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x34)),
        (CodeBuilder,"saload","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x35)),
        (CodeBuilder,"istore","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x36)),
        (CodeBuilder,"lstore","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x37)),
        (CodeBuilder,"fstore","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x38)),
        (CodeBuilder,"dstore","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x39)),
        (CodeBuilder,"astore","(I)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x3a)),
        (CodeBuilder,"iastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x4f)),
        (CodeBuilder,"lastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x50)),
        (CodeBuilder,"fastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x51)),
        (CodeBuilder,"dastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x52)),
        (CodeBuilder,"aastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x53)),
        (CodeBuilder,"bastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x54)),
        (CodeBuilder,"castore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x55)),
        (CodeBuilder,"sastore","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x56)),
        (CodeBuilder,"pop","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x57)),
        (CodeBuilder,"pop2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x58)),
        (CodeBuilder,"dup","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x59)),
        (CodeBuilder,"dup_x1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5a)),
        (CodeBuilder,"dup_x2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5b)),
        (CodeBuilder,"dup2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5c)),
        (CodeBuilder,"dup2_x1","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5d)),
        (CodeBuilder,"dup2_x2","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5e)),
        (CodeBuilder,"swap","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x5f)),
        (CodeBuilder,"iadd","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x60)),
        (CodeBuilder,"ladd","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x61)),
        (CodeBuilder,"fadd","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x62)),
        (CodeBuilder,"dadd","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x63)),
        (CodeBuilder,"isub","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x64)),
        (CodeBuilder,"lsub","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x65)),
        (CodeBuilder,"fsub","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x66)),
        (CodeBuilder,"dsub","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x67)),
        (CodeBuilder,"imul","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x68)),
        (CodeBuilder,"lmul","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x69)),
        (CodeBuilder,"fmul","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6a)),
        (CodeBuilder,"dmul","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6b)),
        (CodeBuilder,"idiv","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6c)),
        (CodeBuilder,"ldiv","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6d)),
        (CodeBuilder,"fdiv","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6e)),
        (CodeBuilder,"ddiv","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x6f)),
        (CodeBuilder,"irem","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x70)),
        (CodeBuilder,"lrem","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x71)),
        (CodeBuilder,"frem","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x72)),
        (CodeBuilder,"drem","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x73)),
        (CodeBuilder,"ineg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x74)),
        (CodeBuilder,"lneg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x75)),
        (CodeBuilder,"fneg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x76)),
        (CodeBuilder,"dneg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x77)),
        (CodeBuilder,"ishl","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x78)),
        (CodeBuilder,"lshl","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x79)),
        (CodeBuilder,"ishr","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7a)),
        (CodeBuilder,"lshr","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7b)),
        (CodeBuilder,"iushr","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7c)),
        (CodeBuilder,"lushr","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7d)),
        (CodeBuilder,"iand","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7e)),
        (CodeBuilder,"land","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x7f)),
        (CodeBuilder,"ior","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x80)),
        (CodeBuilder,"lor","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x81)),
        (CodeBuilder,"ixor","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x82)),
        (CodeBuilder,"lxor","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x83)),
        (CodeBuilder,"iinc","(II)Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Operand(0x84)),
        (CodeBuilder,"i2l","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x85)),
        (CodeBuilder,"i2f","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x86)),
        (CodeBuilder,"i2d","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x87)),
        (CodeBuilder,"l2i","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x88)),
        (CodeBuilder,"l2f","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x89)),
        (CodeBuilder,"l2d","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8a)),
        (CodeBuilder,"f2i","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8b)),
        (CodeBuilder,"f2l","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8c)),
        (CodeBuilder,"f2d","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8d)),
        (CodeBuilder,"d2i","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8e)),
        (CodeBuilder,"d2l","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x8f)),
        (CodeBuilder,"d2f","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x90)),
        (CodeBuilder,"i2b","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x91)),
        (CodeBuilder,"i2c","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x92)),
        (CodeBuilder,"i2s","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x93)),
        (CodeBuilder,"lcmp","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x94)),
        (CodeBuilder,"fcmpl","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x95)),
        (CodeBuilder,"fcmpg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x96)),
        (CodeBuilder,"dcmpl","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x97)),
        (CodeBuilder,"dcmpg","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0x98)),
        (CodeBuilder,"ireturn","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xac)),
        (CodeBuilder,"lreturn","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xad)),
        (CodeBuilder,"freturn","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xae)),
        (CodeBuilder,"dreturn","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xaf)),
        (CodeBuilder,"areturn","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xb0)),
        (CodeBuilder,"return_","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xb1)),
        (CodeBuilder,"arraylength","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xbe)),
        (CodeBuilder,"athrow","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xbf)),
        (CodeBuilder,"monitorenter","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xc2)),
        (CodeBuilder,"monitorexit","()Ljava/lang/classfile/CodeBuilder;")=>Self::Emit(generate::body::Op::Fixed(0xc3)),
        (ClassBuilder,"withVersion","(II)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Version),
        (ClassBuilder,"withFlags","(I)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Flags(DirectBuilder,false)),
        (ClassBuilder,"withFlags","([Ljava/lang/reflect/AccessFlag;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Flags(DirectBuilder,true)),
        (ClassBuilder,"withSuperclass","(Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Super(true)),
        (ClassBuilder,"withSuperclass","(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Super(false)),
        (ClassBuilder,"withInterfaceSymbols","([Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Interfaces(true,true)),
        (ClassBuilder,"withInterfaceSymbols","(Ljava/util/List;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Interfaces(true,false)),
        (ClassBuilder,"withInterfaces","([Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Interfaces(false,true)),
        (ClassBuilder,"withInterfaces","(Ljava/util/List;)Ljava/lang/classfile/ClassBuilder;")=>Self::Generate(generate::Op::Interfaces(false,false)),
        (Buffer,"writeTypeAnnotation","(Ljava/lang/classfile/TypeAnnotation;Ljava/lang/classfile/CodeBuilder;)V")=>Self::Write(generate::writer::Op::TypeAnnotation),
        (Buffer,"writeAnnotationNode","(Ljava/lang/Object;)V")=>Self::Write(generate::writer::Op::AnnotationNode),
        (Buffer,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Write(generate::writer::Op::Pool),
        (Buffer,"canWriteDirect","(Ljava/lang/classfile/constantpool/ConstantPool;)Z")=>Self::Write(generate::writer::Op::Direct),
        (Buffer,"reserveSpace","(I)V")=>Self::Write(generate::writer::Op::Reserve),
        (Buffer,"writeU1","(I)V")=>Self::Write(generate::writer::Op::Number(1,false)),
        (Buffer,"writeU2","(I)V")=>Self::Write(generate::writer::Op::Number(2,false)),
        (Buffer,"writeInt","(I)V")=>Self::Write(generate::writer::Op::Number(4,false)),
        (Buffer,"writeFloat","(F)V")=>Self::Write(generate::writer::Op::Number(4,true)),
        (Buffer,"writeLong","(J)V")=>Self::Write(generate::writer::Op::Number(8,false)),
        (Buffer,"writeDouble","(D)V")=>Self::Write(generate::writer::Op::Number(8,true)),
        (Buffer,"writeBytes","([B)V")=>Self::Write(generate::writer::Op::Bytes(false)),
        (Buffer,"writeBytes","([BII)V")=>Self::Write(generate::writer::Op::Bytes(true)),
        (Buffer,"patchInt","(III)V")=>Self::Write(generate::writer::Op::Patch),
        (Buffer,"writeIntBytes","(IJ)V")=>Self::Write(generate::writer::Op::Bits),
        (Buffer,"writeIndex","(Ljava/lang/classfile/constantpool/PoolEntry;)V")=>Self::Write(generate::writer::Op::Index(false)),
        (Buffer,"writeIndexOrZero","(Ljava/lang/classfile/constantpool/PoolEntry;)V")=>Self::Write(generate::writer::Op::Index(true)),
        (Buffer,"size","()I")=>Self::Write(generate::writer::Op::Size),
        (BufWriter,"constantPool","()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;")=>Self::Abstract,
        (BufWriter,"canWriteDirect","(Ljava/lang/classfile/constantpool/ConstantPool;)Z")=>Self::Abstract,
        (BufWriter,"reserveSpace","(I)V")=>Self::Abstract,
        (BufWriter,"writeU1","(I)V")=>Self::Abstract,
        (BufWriter,"writeU2","(I)V")=>Self::Abstract,
        (BufWriter,"writeInt","(I)V")=>Self::Abstract,
        (BufWriter,"writeFloat","(F)V")=>Self::Abstract,
        (BufWriter,"writeLong","(J)V")=>Self::Abstract,
        (BufWriter,"writeDouble","(D)V")=>Self::Abstract,
        (BufWriter,"writeBytes","([B)V")=>Self::Abstract,
        (BufWriter,"writeBytes","([BII)V")=>Self::Abstract,
        (BufWriter,"patchInt","(III)V")=>Self::Abstract,
        (BufWriter,"writeIntBytes","(IJ)V")=>Self::Abstract,
        (BufWriter,"writeIndex","(Ljava/lang/classfile/constantpool/PoolEntry;)V")=>Self::Abstract,
        (BufWriter,"writeIndexOrZero","(Ljava/lang/classfile/constantpool/PoolEntry;)V")=>Self::Abstract,
        (BufWriter,"size","()I")=>Self::Abstract,
        (AttributeMapper,"readAttribute","(Ljava/lang/classfile/AttributedElement;Ljava/lang/classfile/ClassReader;I)Ljava/lang/classfile/Attribute;")=>Self::Abstract,
        (AttributeMapper,"writeAttribute","(Ljava/lang/classfile/BufWriter;Ljava/lang/classfile/Attribute;)V")=>Self::Abstract,
        (ParsedPool,"size","()I")=>Self::ParsedPoolOp(parsed_pool::Op::Size(0)),
        (ParsedPool,"bootstrapMethodCount","()I")=>Self::ParsedPoolOp(parsed_pool::Op::Size(1)),
        (ParsedPool,"entryByIndex","(I)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::ParsedPoolOp(parsed_pool::Op::Entry(0,false)),
        (ParsedPool,"entryByIndex","(ILjava/lang/Class;)Ljava/lang/classfile/constantpool/PoolEntry;")=>Self::ParsedPoolOp(parsed_pool::Op::Entry(0,true)),
        (ParsedPool,"bootstrapMethodEntry","(I)Ljava/lang/classfile/BootstrapMethodEntry;")=>Self::ParsedPoolOp(parsed_pool::Op::Entry(1,false)),
        (AttributeType(Kind::BootstrapMethods),"bootstrapMethods",LIST)=>Self::Abstract,
        (AttributeType(Kind::BootstrapMethods),"bootstrapMethodsSize","()I")=>Self::Abstract,
        (Bound(Kind::BootstrapMethods),"bootstrapMethods",LIST)=>Self::ParsedPoolOp(parsed_pool::Op::Methods),
        (Bound(Kind::BootstrapMethods),"bootstrapMethodsSize","()I")=>Self::ParsedPoolOp(parsed_pool::Op::Count),
        (ParsedClass, "constantPool", "()Ljava/lang/classfile/constantpool/ConstantPool;") => Self::OptionOp(options::Op::ModelConstantPool),
        (ClassModel, "flags", FLAG) => Self::Abstract,
        (FieldModel | MethodModel, "flags", FLAG) => Self::Abstract,
        (ParsedClass | ParsedField | ParsedMethod, "flags", FLAG) => Self::ModelFlags,
        (ClassModel, "majorVersion" | "minorVersion", "()I") => Self::Abstract,
        (ParsedClass, "majorVersion", "()I") => Self::Version(abi::MAJOR),
        (ParsedClass, "minorVersion", "()I") => Self::Version(abi::MINOR),
        (ClassModel, "isModuleInfo", "()Z") => Self::Abstract,
        (ParsedClass, "isModuleInfo", "()Z") => Self::ModuleInfo,
        (ClassModel, "thisClass", ENTRY) => Self::Abstract,
        (ParsedClass, "thisClass", ENTRY) => Self::ClassName(false),
        (ClassModel, "superclass", OPTIONAL) => Self::Abstract,
        (ParsedClass, "superclass", OPTIONAL) => Self::ClassName(true),
        (ClassModel, "interfaces" | "fields" | "methods", LIST) => Self::Abstract,
        (ParsedClass, "interfaces", LIST) => Self::List(abi::INTERFACE, INTERFACES),
        (ParsedClass, "fields", LIST) => Self::List(abi::FIELD, FIELDS),
        (ParsedClass, "methods", LIST) => Self::List(abi::METHOD, METHODS),
        (FieldModel | MethodModel, "parent", OPTIONAL) => Self::Abstract,
        (ParsedField | ParsedMethod, "parent", OPTIONAL) => Self::Parent,
        (FieldModel, "fieldName" | "fieldType", UTF8) => Self::Abstract,
        (MethodModel, "methodName" | "methodType", UTF8) => Self::Abstract,
        (ParsedField, "fieldName", UTF8) => Self::MemberText(false),
        (ParsedField, "fieldType", UTF8) => Self::MemberText(true),
        (ParsedMethod, "methodName", UTF8) => Self::MemberText(false),
        (ParsedMethod, "methodType", UTF8) => Self::MemberText(true),
        (ClassEntry, "name", UTF8) => Self::Abstract,
        (ClassEntry, "asInternalName", TEXT) => Self::Abstract,
        (ClassEntry, "constantValue", "()Ljava/lang/constant/ConstantDesc;") => Self::OptionOp(options::Op::ClassConstantValue),
        (ClassEntry, "matches", "(Ljava/lang/constant/ClassDesc;)Z") => Self::Abstract,
        (Utf8Entry, "stringValue", TEXT) => Self::Abstract,
        (Utf8Entry, "equalsString", "(Ljava/lang/String;)Z") => Self::Abstract,
        (Utf8Entry, "isFieldType", "(Ljava/lang/constant/ClassDesc;)Z") => Self::Abstract,
        (Utf8Entry, "isMethodType", "(Ljava/lang/constant/MethodTypeDesc;)Z") => Self::Abstract,
        (AccessFlags, "flagsMask", "()I") => Self::Abstract,
        (ParsedFlags, "flagsMask", "()I") => Self::Mask,
        (AccessFlags, "flags", SET) => Self::Abstract,
        (ParsedFlags, "flags", SET) => Self::Flags,
        (AccessFlags, "has", "(Ljava/lang/reflect/AccessFlag;)Z") => Self::Abstract,
        (ParsedFlags, "has", "(Ljava/lang/reflect/AccessFlag;)Z") => Self::HasFlag,
        (AccessFlags, "location", FLAG_LOCATION) => Self::Abstract,
        (ParsedFlags, "location", FLAG_LOCATION) => Self::Field(LOCATION),
    }

    pub fn access(self) -> u16 {
        use crate::java::classfile::VARARGS;
        if matches!(self, Self::DescriptorValue("dynamicInit")) {
            return crate::java::classfile::PROTECTED | VARARGS;
        }
        if matches!(self, Self::Custom(custom::Op::Init)) {
            return crate::java::classfile::PROTECTED;
        }
        PUBLIC
            | match self {
                Self::Transform(generate::transform::Op::Factory(..) | generate::transform::Op::Nested(..) | generate::transform::Op::Resolve) => STATIC,
                Self::Transform(generate::transform::Op::Then(_,true)) => crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC,
                Self::Generate(op) => op.access(),
                Self::Custom(custom::Op::Mapper) => FINAL,
                Self::AnnotationFactory(op) => op.access(),
                Self::TypeUse(op) => op.access(),
                Self::Nesting(op) => op.access(),
                Self::StackMap(op) => op.access(),
                Self::ModuleBuilderOp(op) => op.access(),
                Self::ModuleOp(op) => op.access(),
                Self::Parameter(op) => op.access(),
                Self::DebugTable(op) => op.access(),
                Self::AttributeOp(op) => op.access(),
                Self::OptionOp(op) => op.access(),
                Self::Handles(op) => op.access(),
                Self::Pool(pool::Op::Factory(_)) => STATIC,
                Self::DescriptorValue("enumOf" | "dynamicCanonical" | "dynamicEmpty") => STATIC,
                Self::DescriptorValue("dynamicOf" | "dynamicNamed") => STATIC | VARARGS,
                Self::DescriptorValue("enumBridge") => crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC,
                Self::DescriptorValue("descriptorEquals" | "descriptorHash") => FINAL,
                Self::Compose(sym::FACTORY) | Self::BootstrapFactory(_) => STATIC | VARARGS,
                Self::Compose(sym::FACTORY_LIST | sym::FACTORY_EMPTY | sym::QUALIFIED) => STATIC,
                Self::Compose(sym::INSERT | sym::NESTED_PATH) => VARARGS,
                Self::VarargsAbstract => ABSTRACT | VARARGS,
                Self::Bridge(_) => {
                    crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
                }
                Self::Symbol(sym::CLASS | sym::METHOD | sym::BINARY | sym::INTERNAL) => STATIC,
                Self::MapperFactory(_) | Self::Of | Self::Latest(_) | Self::NewVersion => STATIC,
                Self::Abstract | Self::TypedResolution => ABSTRACT,
                _ => 0,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        receiver: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if let Self::Bridge(bridge) = self {
            return bridge.emit(linker, code);
        }
        let class = match linker.classes.builtin(receiver) {
            Some(Builtin::ClassFileApi(class)) => class,
            _ => unreachable!("classfile method receiver"),
        };
        let locals = match self {
            Self::Bridge(_) => unreachable!(),
            Self::Nesting(op) => op.emit(receiver, linker, &mut code)?,
            Self::StackMap(op) => op.emit(receiver, linker, &mut code)?,
            Self::ModuleBuilderOp(op) => op.emit(class, receiver, linker, &mut code)?,
            Self::ModuleOp(op) => op.emit(class, receiver, linker, &mut code)?,
            Self::Parameter(op) => op.emit(receiver, linker, &mut code)?,
            Self::DebugTable(op) => op.emit(class, receiver, linker, &mut code)?,
            Self::AttributeOp(op) => op.emit(class, receiver, linker, &mut code)?,
            Self::OptionOp(op) => op.emit(receiver, linker, &mut code)?,
            Self::BootstrapFactory(site) => constants::factory(receiver, site, linker, &mut code)?,
            Self::Handles(op) => op.emit(receiver, linker, &mut code)?,
            Self::Pool(op) => pool::emit(op, class, receiver, linker, &mut code)?,
            Self::DescriptorValue(name) => constants::value(name, receiver, linker, &mut code)?,
            Self::AnnotationFactory(op) => op.emit(receiver, linker, &mut code)?,
            Self::Read(op) => annotations::emit(op, class, receiver, linker, &mut code)?,
            Self::Compose(_)
            | Self::Resolve(_)
            | Self::Symbol(_)
            | Self::MemberSymbol(_)
            | Self::Parameters(_)
            | Self::SymbolEquality(_) => symbols::emit(self, receiver, linker, &mut code)?,
            Self::Of => {
                let context = linker.builtin_instance(Context.builtin());
                let cache = linker.builtin_global(
                    "jdk/internal/classfile/impl/ClassFileImpl/DEFAULT_CONTEXT",
                    Value::Ref(context),
                );
                return Ok(resource::singleton(context, cache, std::iter::repeat_n(W::RefNull(NULL_REF), options::COUNT)));
            }
            Self::Latest(major) => {
                code.push(W::I32Const(if major { abi::LATEST_MAJOR } else { 0 }));
                Vec::new()
            }
            Self::Abstract | Self::TypedResolution | Self::VarargsAbstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::TypeUse(op) => op.emit(receiver,linker,&mut code)?,
            Self::Transform(op) => op.emit(receiver, linker, &mut code)?,
            Self::Generate(op) => op.emit(receiver, linker, &mut code)?,
            Self::Write(op) => op.emit(receiver, linker, &mut code)?,
            Self::Emit(op) => op.emit(receiver, linker, &mut code)?,
            Self::Custom(op) => op.emit(receiver, linker, &mut code)?,
            Self::Reader(op) => op.emit(receiver, linker, &mut code)?,
            Self::ParsedPoolOp(op) => op.emit(receiver, linker, &mut code)?,
            Self::InfoRows(parameters) => elements::info_rows(parameters, receiver, linker, &mut code)?,
            Self::InfoFlags => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        class.builtin(),
                        class.flag_methods().0,
                        "()I",
                        linker,
                    )?),
                ]);
                let location = class.flag_methods().1;
                elements::flag_location(location, receiver, linker, &mut code)?;
                code.push(W::Call(static_call(
                    receiver,
                    access_flag(access_flags::Class::Flag),
                    "maskToAccessFlags",
                    "(ILjava/lang/reflect/AccessFlag$Location;)Ljava/util/Set;",
                    linker,
                )?));
                Vec::new()
            }
            Self::NewVersion => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::StructNew(linker.builtin_instance(ParsedVersion.builtin())),
                ]);
                Vec::new()
            }
            Self::Traverse(name, descriptor) => {
                elements::traverse(receiver, name, descriptor, linker, &mut code)?
            }
            Self::DebugString => {
                for model in [ParsedClass, ParsedField, ParsedMethod, Bound(Kind::Code)] {
                    let ty = linker.builtin_instance(model.builtin());
                    code.extend([W::LocalGet(0), W::RefTestNonNull(HeapType::Concrete(ty)), W::If(BlockType::Empty)]);
                    let nested = model == Bound(Kind::Code);
                    field(ty, if nested { 1 } else { STATE }, 0, &mut code);
                    code.extend([W::RefAsNonNull, W::I32Const(abi::DEBUG_STRING), W::I32Const(model.category())]);
                    if model == ParsedClass {
                        code.push(W::I32Const(0));
                    } else {
                        field(ty, if nested { 3 } else { MEMBER_INDEX }, 0, &mut code);
                    }
                    chars(linker, &mut code)?;
                    code.extend([W::Call(linker.import(Import::ClassFileText)), W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
                    super::documents::throw(Builtin::IllegalArgumentException, linker, &mut code);
                    code.extend([W::End,W::LocalGet(1),W::RefAsNonNull,W::StructNew(linker.runtime_string()),W::Return,W::End]);
                }
                super::documents::throw(Builtin::UnsupportedOperationException, linker, &mut code);
                code.push(W::Unreachable);
                vec![ARRAY]
            }
            Self::Elements => elements::list(class, receiver, linker, &mut code)?,
            Self::SingleAttribute => {
                code.push(W::I32Const(0));
                Vec::new()
            }
            Self::MapperFactory(kind) => {
                let mapper = linker.builtin_instance(StandardMapper.builtin());
                let cache = linker.builtin_global(
                    &format!("java/lang/classfile/Attributes/{}", kind.name()),
                    Value::Ref(mapper),
                );
                let multiple = kind.allow_multiple();
                return Ok(resource::singleton(
                    mapper,
                    cache,
                    [
                        W::Call(word(kind.name(), linker)),
                        W::I32Const(i32::from(multiple)),
                        W::I32Const(options::stability_ordinal(kind)),
                    ],
                ));
            }
            Self::Mapper => elements::mapper(class, receiver, linker, &mut code)?,
            Self::Find(all) => elements::find(all, receiver, linker, &mut code)?,
            Self::Attributes => elements::attributes(class, receiver, linker, &mut code)?,
            Self::Code(op) => code::emit(op, receiver, linker, &mut code)?,
            Self::CodeNumber(property) => {
                field(receiver, 1, 0, &mut code);
                code.push(W::RefAsNonNull);
                field(receiver, 2, 0, &mut code);
                code.push(W::I32Const(property));
                field(receiver, 3, 0, &mut code);
                code.push(W::Call(linker.import(Import::ClassFileNumber)));
                Vec::new()
            }
            Self::Verify(input) => input.emit(receiver, linker, &mut code)?,
            Self::Parse => parse(linker, &mut code)?,
            Self::Version(property) => {
                number(
                    receiver,
                    abi::CLASS,
                    property,
                    Index::Zero,
                    linker,
                    &mut code,
                );
                Vec::new()
            }
            Self::ModuleInfo => {
                number(
                    receiver,
                    abi::CLASS,
                    abi::FLAGS,
                    Index::Zero,
                    linker,
                    &mut code,
                );
                code.extend([
                    W::I32Const(i32::from(MODULE)),
                    W::I32And,
                    W::I32Eqz,
                    W::I32Eqz,
                ]);
                Vec::new()
            }
            Self::ModelFlags => {
                let location = match class {
                    ParsedClass => "CLASS",
                    ParsedField => "FIELD",
                    ParsedMethod => "METHOD",
                    _ => unreachable!("model access flags"),
                };
                let index = if class == ParsedClass {
                    Index::Zero
                } else {
                    Index::Member
                };
                number(
                    receiver,
                    class.category(),
                    abi::FLAGS,
                    index,
                    linker,
                    &mut code,
                );
                code.push(W::Call(word(location, linker)));
                code.push(W::Call(static_call(
                    receiver,
                    access_flag(access_flags::Class::Location),
                    "valueOf",
                    "(Ljava/lang/String;)Ljava/lang/reflect/AccessFlag$Location;",
                    linker,
                )?));
                code.extend([
                    W::RefNull(NULL_REF),
                    W::StructNew(linker.builtin_instance(ParsedFlags.builtin())),
                ]);
                Vec::new()
            }
            Self::ClassName(superclass) => {
                let slot = if superclass { SUPERCLASS } else { THIS_CLASS };
                cached(receiver, slot, &mut code, |code| {
                    if superclass {
                        number(receiver, abi::CLASS, abi::SUPER_INDEX, Index::Zero, linker, code);
                        code.extend([
                            W::LocalTee(2),
                            W::If(BlockType::Result(PAYLOAD)),
                            W::LocalGet(0),
                        ]);
                        model_entry(linker, code, |_, c| c.push(W::LocalGet(2)))?;
                        code.extend([W::Else, W::RefNull(NULL_REF), W::End]);
                        optional(receiver, linker, code)?;
                    } else {
                        code.push(W::LocalGet(0));
                        model_entry(linker, code, |l, c| {
                            number(receiver, abi::CLASS, abi::NAME_INDEX, Index::Zero, l, c)
                        })?;
                    }
                    Ok(())
                })?;
                if superclass {
                    vec![PAYLOAD, ValType::I32]
                } else {
                    vec![PAYLOAD]
                }
            }
            Self::List(category, slot) => list(receiver, category, slot, linker, &mut code)?,
            Self::Parent => {
                field(receiver, MEMBER_PARENT, 0, &mut code);
                optional(receiver, linker, &mut code)?;
                Vec::new()
            }
            Self::MemberText(descriptor) => {
                let slot = if descriptor {
                    MEMBER_DESCRIPTOR
                } else {
                    MEMBER_NAME
                };
                let property = if descriptor { abi::DESCRIPTOR_INDEX } else { abi::NAME_INDEX };
                cached(receiver, slot, &mut code, |code| {
                    field(receiver, MEMBER_PARENT, 0, code);
                    if class == ParsedComponent {
                        // Components belong to the Record attribute, which owns the class link.
                        let record = linker.builtin_instance(Bound(Kind::Record).builtin());
                        code.extend([
                            cast(record),
                            W::StructGet { struct_type_index: record, field_index: 5 },
                        ]);
                    }
                    model_entry(linker, code, |l, c| {
                        number(receiver, class.category(), property, Index::Member, l, c)
                    })
                })?;
                vec![PAYLOAD]
            }
            Self::Field(slot) => {
                field(receiver, slot, 0, &mut code);
                Vec::new()
            }
            Self::Mask => {
                field(receiver, MASK, 0, &mut code);
                Vec::new()
            }
            Self::Flags => {
                cached(receiver, ACCESS_FLAGS, &mut code, |code| {
                    let convert = static_call(
                        receiver,
                        access_flag(access_flags::Class::Flag),
                        "maskToAccessFlags",
                        "(ILjava/lang/reflect/AccessFlag$Location;)Ljava/util/Set;",
                        linker,
                    )?;
                    field(receiver, MASK, 0, code);
                    field(receiver, LOCATION, 0, code);
                    code.push(W::Call(convert));
                    Ok(())
                })?;
                vec![PAYLOAD]
            }
            Self::HasFlag | Self::InfoHas => {
                check_null(
                    1,
                    "Cannot invoke \"java.lang.reflect.AccessFlag.mask()\" because \"flag\" is null",
                    linker,
                    &mut code,
                );
                let flag = access_flag(access_flags::Class::Flag);
                let mask = virtual_call(flag, "mask", "()I", linker)?;
                let locations = virtual_call(flag, "locations", SET, linker)?;
                let contains = virtual_call(
                    Builtin::Collections(Collection::Set),
                    "contains",
                    "(Ljava/lang/Object;)Z",
                    linker,
                )?;
                if matches!(self, Self::InfoHas) {
                    code.extend([W::LocalGet(0), W::Call(virtual_call(class.builtin(), class.flag_methods().0, "()I", linker)?)]);
                } else {
                    field(receiver, MASK, 0, &mut code);
                }
                code.extend([
                    W::LocalGet(1),
                    W::Call(mask),
                    W::I32And,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(1),
                    W::Call(locations),
                ]);
                if matches!(self, Self::InfoHas) {
                    let location = class.flag_methods().1;
                    elements::flag_location(location, receiver, linker, &mut code)?;
                } else {
                    field(receiver, LOCATION, 0, &mut code);
                }
                code.extend([W::Call(contains), W::Else, W::I32Const(0), W::End]);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn access_flag(class: access_flags::Class) -> Builtin {
    Builtin::Language(language::Class::Access(class))
}

fn parse_input<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    check_null(
        1,
        "Cannot read the array length because \"classfileBytes\" is null",
        linker,
        code,
    );
    code.extend([W::LocalGet(1), W::RefCastNonNull(ARRAY_HEAP)]);
    chars(linker, code)?;
    options::parse_flags(linker, code);
    code.extend([
        W::Call(linker.import(Import::ClassFileParseOptions)),
        W::LocalSet(3),
        W::LocalTee(2),
        W::RefIsNull,
    ]);
    Ok(())
}

fn parse<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    parse_input(linker, code)?;
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::RefAsNonNull,
        W::StructNew(linker.runtime_string()),
        W::LocalSet(4),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(4),
        code,
    );
    code.extend([W::End, W::LocalGet(2)]);
    code.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 7));
    reader::attach(linker, code);
    code.push(W::StructNew(linker.builtin_instance(ParsedClass.builtin())));
    Ok(vec![STATE_TYPE, ARRAY, PAYLOAD])
}

fn check_null<R: Read + Seek>(
    local: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = word(message, linker);
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(message),
        code,
    );
    code.push(W::End);
}

fn cached(
    class: u32,
    slot: u32,
    code: &mut Vec<W<'static>>,
    value: impl FnOnce(&mut Vec<W<'static>>) -> Result<()>,
) -> Result<()> {
    field(class, slot, 0, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    value(code)?;
    code.extend([
        W::LocalTee(1),
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
        W::End,
        W::LocalGet(1),
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
enum Index {
    Zero,
    Member,
    Local(u32),
}

fn query(class: u32, category: i32, property: i32, index: Index, code: &mut Vec<W<'static>>) {
    field(class, STATE, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::I32Const(category),
        W::I32Const(property),
    ]);
    match index {
        Index::Zero => code.push(W::I32Const(0)),
        Index::Member => field(class, MEMBER_INDEX, 0, code),
        Index::Local(local) => code.push(W::LocalGet(local)),
    }
}

// Consume the declaring ClassModel and resolve an original, nonzero pool index.
fn model_entry<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
    index: impl FnOnce(&mut Linker<R>, &mut Vec<W<'static>>),
) -> Result<()> {
    code.push(W::Call(virtual_call(
        ParsedClass.builtin(),
        "constantPool",
        "()Ljava/lang/classfile/constantpool/ConstantPool;",
        linker,
    )?));
    index(linker, code);
    code.push(W::Call(virtual_call(
        ParsedPool.builtin(),
        "entryByIndex",
        "(I)Ljava/lang/classfile/constantpool/PoolEntry;",
        linker,
    )?));
    Ok(())
}

fn number<R: Read + Seek>(
    class: u32,
    category: i32,
    property: i32,
    index: Index,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    query(class, category, property, index, code);
    code.push(W::Call(linker.import(Import::ClassFileNumber)));
}

fn chars<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    code.extend([W::I32Const(0), W::ArrayNewDefault(chars)]);
    Ok(())
}

pub(super) fn unbound_utf8<R: Read + Seek>(l: &mut Linker<R>) -> impl Iterator<Item = W<'static>> + use<R> {
    super::memberentry::detached(super::memberentry::Class::PoolUtf8Entry, l)
}

pub(super) fn unbound_class<R: Read + Seek>(l: &mut Linker<R>) -> impl Iterator<Item = W<'static>> + use<R> {
    super::memberentry::detached(super::memberentry::Class::PoolClassEntry, l)
}

fn optional<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(static_call(
        class,
        Builtin::Http(http::Class::Optional),
        "ofNullable",
        "(Ljava/lang/Object;)Ljava/util/Optional;",
        linker,
    )?));
    Ok(())
}

fn list<R: Read + Seek>(
    class: u32,
    category: i32,
    slot: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let array_ref = ValType::Ref(RefType {
        nullable: true,
        heap_type: HeapType::Concrete(array),
    });
    let array_local = 2;
    let index = 3;
    let count = 4;
    cached(class, slot, code, |code| {
        collections::snapshot_list(linker, code, |linker, code| {
            // A Record attribute stores the class-file handle after its name.
            let state = if category == abi::COMPONENT { 1 } else { STATE };
            field(class, state, 0, code);
            code.extend([
                W::RefAsNonNull, W::I32Const(category), W::I32Const(abi::COUNT),
                W::I32Const(0), W::Call(linker.import(Import::ClassFileNumber)),
            ]);
            code.extend([
                W::LocalTee(count),
                W::ArrayNewDefault(array),
                W::LocalSet(array_local),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(index),
                W::LocalGet(count),
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(array_local),
                W::LocalGet(index),
            ]);
            if category == abi::INTERFACE {
                code.push(W::LocalGet(0));
                model_entry(linker, code, |l, c| {
                    number(class, category, abi::NAME_INDEX, Index::Local(index), l, c)
                })?;
            } else {
                let member = match category {
                    abi::FIELD => ParsedField,
                    abi::METHOD => ParsedMethod,
                    abi::COMPONENT => ParsedComponent,
                    _ => unreachable!(),
                };
                field(class, state, 0, code);
                code.extend([
                    W::LocalGet(index),
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::StructNew(linker.builtin_instance(member.builtin())),
                ]);
            }
            code.extend([
                W::ArraySet(array),
                W::LocalGet(index),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(index),
                W::Br(0),
                W::End,
                W::End,
                W::LocalGet(array_local),
            ]);
            Ok(())
        })
    })?;
    Ok(vec![PAYLOAD, array_ref, ValType::I32, ValType::I32])
}
