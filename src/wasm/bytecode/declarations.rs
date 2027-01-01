//! Java declarations supplied by the Rust runtime.

mod generic_signatures;
pub(in crate::wasm::bytecode) use generic_signatures::classes as generic_platform_classes;
mod literal;
mod servlet_api;
mod validation;

pub(in crate::wasm::bytecode) fn read_compiler_table(name: &str) -> String {
    const ARCHIVE: &[u8] = include_bytes!("../../runtime_data/compiler-tables.zip");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(ARCHIVE))
        .expect("embedded compiler tables archive");
    let mut file = zip.by_name(name).expect("embedded compiler table entry");
    let mut text = String::with_capacity(file.size() as usize);
    std::io::Read::read_to_string(&mut file, &mut text).expect("reading embedded compiler table");
    text
}

use std::collections::BTreeMap;

use crate::java::classfile::{
    ABSTRACT, ANNOTATION, AnnotationValue, ENUM, FINAL, FieldRef, INTERFACE, Literal, MethodRef,
    PRIVATE, PROTECTED, PUBLIC, RuntimeAnnotation, STATIC, SYNTHETIC, VOLATILE,
};

use super::{
    annotation::{instances::platform_default, presence::platform_annotations},
    boxing::Primitive,
    collections, concurrent, enums,
    exceptions::{self, Builtin},
    link::CONSTRUCTOR,
    reflection::{self, Kind as MemberKind},
    resource,
    sam::Sam,
    servlet, stack_trace, standard, threads,
};

pub(super) fn jstl_fields(class: servlet::Class) -> &'static [(u16, &'static str, &'static str)] {
    use servlet::Class::*;
    match class {
        JstlLoopSupport => &[
            (PROTECTED, "begin", "I"), (PROTECTED, "end", "I"), (PROTECTED, "step", "I"),
            (PROTECTED, "beginSpecified", "Z"), (PROTECTED, "endSpecified", "Z"), (PROTECTED, "stepSpecified", "Z"),
            (PROTECTED, "itemId", "Ljava/lang/String;"),
            (PROTECTED, "statusId", "Ljava/lang/String;"),
            (PROTECTED, "deferredExpression", "Ljakarta/el/ValueExpression;"),
        ],
        IndexedValueExpression => &[
            (PROTECTED | FINAL, "orig", "Ljakarta/el/ValueExpression;"),
            (PROTECTED | FINAL, "i", "Ljava/lang/Integer;"),
        ],
        IteratedValueExpression => &[
            (PROTECTED | FINAL, "iteratedExpression", "Ljakarta/servlet/jsp/jstl/core/IteratedExpression;"),
            (PROTECTED | FINAL, "i", "I"),
        ],
        IteratedExpression => &[
            (PROTECTED | FINAL, "orig", "Ljakarta/el/ValueExpression;"),
            (PROTECTED | FINAL, "delims", "Ljava/lang/String;"),
        ],
        _ => &[],
    }
}

pub(super) const TAG_LIBRARY_FIELDS: &[(u16, &str, &str)] = &[
    (PROTECTED, "prefix", "Ljava/lang/String;"),
    (PROTECTED, "uri", "Ljava/lang/String;"),
    (PROTECTED, "tags", "[Ljakarta/servlet/jsp/tagext/TagInfo;"),
    (PROTECTED, "tagFiles", "[Ljakarta/servlet/jsp/tagext/TagFileInfo;"),
    (PROTECTED, "functions", "[Ljakarta/servlet/jsp/tagext/FunctionInfo;"),
    (PROTECTED, "tlibversion", "Ljava/lang/String;"),
    (PROTECTED, "jspversion", "Ljava/lang/String;"),
    (PROTECTED, "shortname", "Ljava/lang/String;"),
    (PROTECTED, "urn", "Ljava/lang/String;"),
    (PROTECTED, "info", "Ljava/lang/String;"),
];

pub(crate) struct PlatformClass {
    pub name: &'static str,
    pub module: &'static str,
    pub application: bool,
    pub access: u16,
    pub parent: Option<&'static str>,
    pub interfaces: Vec<&'static str>,
    pub fields: Vec<PlatformField>,
    pub methods: Vec<(u16, MethodRef)>,
    pub annotations: Vec<RuntimeAnnotation>,
    pub annotation_defaults: BTreeMap<String, AnnotationValue>,
}

pub(crate) struct PlatformField {
    pub access: u16,
    pub reference: FieldRef,
    pub constant: Option<Literal>,
}

pub(super) use literal::Field as LiteralField;

pub(crate) fn platform_class_signature(owner: &str, release: u16) -> Option<&'static str> {
    match owner {
        "jakarta/nosql/AttributeConverter" => return Some("<X:Ljava/lang/Object;Y:Ljava/lang/Object;>Ljava/lang/Object;"),
        "jakarta/nosql/Embeddable$EmbeddableType" => return Some("Ljava/lang/Enum<Ljakarta/nosql/Embeddable$EmbeddableType;>;"),
        _ => {}
    }
    if let Some(class) = super::rest::lookup(owner) { return class.signature(); }
    if let Some(sig) = super::jaxb::signatures::class(owner) { return Some(sig); }
    if owner.starts_with("jakarta/enterprise/") && let Some(sig)=super::cdiliteral::class_signature(owner){return Some(sig);}
    if let Some(signature) = generic_signatures::lookup(owner, "-", "-", release) {
        return Some(signature);
    }
    if owner == "java/rmi/MarshalledObject" {
        return Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/io/Serializable;");
    }
    match owner {
        "jakarta/validation/metadata/ConstraintDescriptor" => return Some("<T::Ljava/lang/annotation/Annotation;>Ljava/lang/Object;"),
        "jakarta/validation/ConstraintViolation" => return Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"),
        "jakarta/validation/metadata/MethodType" => return Some("Ljava/lang/Enum<Ljakarta/validation/metadata/MethodType;>;"),
        "jakarta/validation/metadata/Scope" => return Some("Ljava/lang/Enum<Ljakarta/validation/metadata/Scope;>;"),
        _ => {}
    }
    if matches!(owner, "jakarta/validation/Configuration" | "jakarta/validation/spi/ValidationProvider" | "jakarta/validation/bootstrap/ProviderSpecificBootstrap") {
        return Some("<T::Ljakarta/validation/Configuration<TT;>;>Ljava/lang/Object;");
    }
    if owner == "jakarta/validation/ConstraintValidator" {
        return Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;>Ljava/lang/Object;");
    }
    if matches!(owner,"jakarta/inject/Provider" | "jakarta/validation/valueextraction/ValueExtractor") {
        return Some("<T:Ljava/lang/Object;>Ljava/lang/Object;");
    }
    super::naming::class_signature(owner)
        .or_else(|| super::filesystem::path::class_signature(owner))
        .or_else(|| super::concurrent::executor::class_signature(owner))
        .or_else(|| super::concurrent::blocking_queue::class_signature(owner))
        .or_else(|| super::concurrent::thread_pool::class_signature(owner))
        .or_else(|| super::language::predicate::class_signature(owner))
        .or_else(|| match owner {
            "java/time/Instant" => Some("Ljava/lang/Object;Ljava/time/temporal/Temporal;Ljava/time/temporal/TemporalAdjuster;Ljava/lang/Comparable<Ljava/time/Instant;>;Ljava/io/Serializable;"),
            "java/time/Duration" => Some(
                "Ljava/lang/Object;Ljava/time/temporal/TemporalAmount;Ljava/lang/Comparable<Ljava/time/Duration;>;Ljava/io/Serializable;",
            ),
            "java/net/URI" => Some(
                "Ljava/lang/Object;Ljava/lang/Comparable<Ljava/net/URI;>;Ljava/io/Serializable;",
            ),
            "java/io/BufferedReader$1" => {
                Some("Ljava/lang/Object;Ljava/util/Iterator<Ljava/lang/String;>;")
            }
            "java/util/Scanner" => Some(
                "Ljava/lang/Object;Ljava/util/Iterator<Ljava/lang/String;>;Ljava/io/Closeable;",
            ),
            "java/util/Locale$FilteringMode" => {
                Some("Ljava/lang/Enum<Ljava/util/Locale$FilteringMode;>;")
            }
            "java/util/Locale$IsoCountryCode" => {
                Some("Ljava/lang/Enum<Ljava/util/Locale$IsoCountryCode;>;")
            }
            "java/lang/Enum" if release >= 12 => Some("<E:Ljava/lang/Enum<TE;>;>Ljava/lang/Object;Ljava/lang/constant/Constable;Ljava/lang/Comparable<TE;>;Ljava/io/Serializable;"),
            "java/lang/Enum" => Some("<E:Ljava/lang/Enum<TE;>;>Ljava/lang/Object;Ljava/lang/Comparable<TE;>;Ljava/io/Serializable;"),
            "java/lang/constant/DynamicConstantDesc" => Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/constant/ConstantDesc;"),
            "java/lang/invoke/VarHandle$VarHandleDesc" => Some("Ljava/lang/constant/DynamicConstantDesc<Ljava/lang/invoke/VarHandle;>;"),
            "java/lang/Enum$EnumDesc" => Some("<E:Ljava/lang/Enum<TE;>;>Ljava/lang/constant/DynamicConstantDesc<TE;>;"),
            "java/lang/Runtime$Version" => Some("Ljava/lang/Object;Ljava/lang/Comparable<Ljava/lang/Runtime$Version;>;"),
            "java/lang/ProcessHandle" => Some("Ljava/lang/Object;Ljava/lang/Comparable<Ljava/lang/ProcessHandle;>;"),
            "java/lang/ProcessBuilder$Redirect$Type" => Some("Ljava/lang/Enum<Ljava/lang/ProcessBuilder$Redirect$Type;>;"),
            "java/lang/Character$UnicodeScript" => Some("Ljava/lang/Enum<Ljava/lang/Character$UnicodeScript;>;"),
            "java/lang/Thread$State" => Some("Ljava/lang/Enum<Ljava/lang/Thread$State;>;"),
            "java/math/RoundingMode" => Some("Ljava/lang/Enum<Ljava/math/RoundingMode;>;"),
            "java/nio/file/AccessMode" => Some("Ljava/lang/Enum<Ljava/nio/file/AccessMode;>;"),
            "java/security/PrivilegedAction" | super::security_domain::privileged::CHECKED => {
                Some("<T:Ljava/lang/Object;>Ljava/lang/Object;")
            }
            "java/lang/ScopedValue$CallableOp" => {
                Some("<T:Ljava/lang/Object;X:Ljava/lang/Throwable;>Ljava/lang/Object;")
            }
            "java/lang/ScopedValue"
            | "java/lang/ClassValue"
            | "java/lang/ref/Reference"
            | "java/lang/ref/ReferenceQueue" => Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"),
            "java/lang/ref/PhantomReference" => {
                Some("<T:Ljava/lang/Object;>Ljava/lang/ref/Reference<TT;>;")
            }
            _ => None,
        })
}

pub(crate) fn platform_field_signature(
    owner: &str,
    name: &str,
    descriptor: &str,
    release: u16,
) -> Option<&'static str> {
    if let Some(sig) = super::jaxb::signatures::field(owner, name) { return Some(sig); }
    generic_signatures::lookup(owner, name, descriptor, release)
}

pub(crate) fn platform_method_signature(
    owner: &str,
    name: &str,
    descriptor: &str,
    release: u16,
) -> Option<&'static str> {
    if let Some(class) = super::rest::lookup(owner) { return class.find(name, descriptor)?.signature(); }
    if let Some(sig) = super::jaxb::signatures::method(owner, name, descriptor) { return Some(sig); }
    if let Some(owner) = owner.strip_prefix("jakarta/nosql/") {
        return super::annotation::jakarta::nosql::signature(owner, name, descriptor);
    }
    if let Some(owner) = owner.strip_prefix("jakarta/validation/")
        && let Some(signature) = validation::method(owner, name, descriptor)
    {
        return Some(signature);
    }
    match (owner, name) {
        ("jakarta/servlet/jsp/tagext/TagLibraryValidator", "getInitParameters") =>
            return Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;"),
        ("jakarta/servlet/jsp/tagext/TagLibraryValidator" | "jakarta/servlet/jsp/jstl/tlv/ScriptFreeTLV", "setInitParameters") =>
            return Some("(Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;)V"),
        ("jakarta/servlet/jsp/tagext/TagData", "<init>") if descriptor == "(Ljava/util/Hashtable;)V" =>
            return Some("(Ljava/util/Hashtable<Ljava/lang/String;Ljava/lang/Object;>;)V"),
        ("jakarta/servlet/jsp/tagext/TagData", "getAttributes") =>
            return Some("()Ljava/util/Enumeration<Ljava/lang/String;>;"),
        ("jakarta/validation/valueextraction/ValueExtractor", "extractValues") => return Some("(TT;Ljakarta/validation/valueextraction/ValueExtractor$ValueReceiver;)V"),
        ("jakarta/validation/valueextraction/ExtractedValue", "type") => return Some("()Ljava/lang/Class<*>;"),
        ("jakarta/validation/OverridesAttribute", "constraint") => return Some("()Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;"),
        ("jakarta/validation/ConstraintValidator", "initialize") => return Some("(TA;)V"),
        ("jakarta/validation/ConstraintValidator", "isValid") => return Some("(TT;Ljakarta/validation/ConstraintValidatorContext;)Z"),
        (ty, "addContainerElementNode") if ty.starts_with("jakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder") =>
            return Some("(Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/Integer;)Ljakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder$ContainerElementNodeBuilderCustomizableContext;"),
        ("jakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder$LeafNodeBuilderCustomizableContext", "inContainer") =>
            return Some("(Ljava/lang/Class<*>;Ljava/lang/Integer;)Ljakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder$LeafNodeBuilderCustomizableContext;"),
        ("jakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder$NodeBuilderCustomizableContext", "inContainer") =>
            return Some("(Ljava/lang/Class<*>;Ljava/lang/Integer;)Ljakarta/validation/ConstraintValidatorContext$ConstraintViolationBuilder$NodeBuilderCustomizableContext;"),
        ("jakarta/validation/ConstraintValidatorContext", "unwrap") => return Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)TT;"),
        ("jakarta/validation/ConstraintValidatorFactory", "getInstance") => return Some("<T::Ljakarta/validation/ConstraintValidator<**>;>(Ljava/lang/Class<TT;>;)TT;"),
        ("jakarta/validation/ConstraintValidatorFactory", "releaseInstance") => return Some("(Ljakarta/validation/ConstraintValidator<**>;)V"),
        ("jakarta/validation/groups/ConvertGroup", "from" | "to") => return Some("()Ljava/lang/Class<*>;"),
        ("jakarta/validation/Constraint", "validatedBy") => return Some("()[Ljava/lang/Class<+Ljakarta/validation/ConstraintValidator<**>;>;"),
        ("jakarta/validation/GroupSequence", "value") => return Some("()[Ljava/lang/Class<*>;"),
        (ty, "groups") if ty.starts_with("jakarta/validation/constraints/") => return Some("()[Ljava/lang/Class<*>;"),
        (ty, "payload") if ty.starts_with("jakarta/validation/constraints/") => return Some("()[Ljava/lang/Class<+Ljakarta/validation/Payload;>;"),
        ("jakarta/security/auth/message/config/AuthConfigFactory", "registerConfigProvider") if descriptor.starts_with("(Ljava/lang/String;") =>
            return Some("(Ljava/lang/String;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"),
        ("jakarta/security/auth/message/module/ClientAuthModule" | "jakarta/security/auth/message/module/ServerAuthModule", "initialize") =>
            return Some("(Ljakarta/security/auth/message/MessagePolicy;Ljakarta/security/auth/message/MessagePolicy;Ljavax/security/auth/callback/CallbackHandler;Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;)V"),
        ("jakarta/security/auth/message/module/ClientAuthModule" | "jakarta/security/auth/message/module/ServerAuthModule", "getSupportedMessageTypes") =>
            return Some("()[Ljava/lang/Class<*>;"),
        ("jakarta/security/auth/message/config/ClientAuthConfig", "getAuthContext") =>
            return Some("(Ljava/lang/String;Ljavax/security/auth/Subject;Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;)Ljakarta/security/auth/message/config/ClientAuthContext;"),
        ("jakarta/security/auth/message/config/ServerAuthConfig", "getAuthContext") =>
            return Some("(Ljava/lang/String;Ljavax/security/auth/Subject;Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;)Ljakarta/security/auth/message/config/ServerAuthContext;"),
        _ => {}
    }
    if (owner, name, descriptor) == ("jakarta/security/auth/message/MessageInfo", "getMap", "()Ljava/util/Map;") {
        return Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;");
    }
    if owner == "sun/reflect/ReflectionFactory" {
        return match descriptor {
            "(Ljava/lang/Class;)Ljava/lang/reflect/Constructor;" =>
                Some("(Ljava/lang/Class<*>;)Ljava/lang/reflect/Constructor<*>;"),
            "(Ljava/lang/Class;Ljava/lang/reflect/Constructor;)Ljava/lang/reflect/Constructor;" =>
                Some("(Ljava/lang/Class<*>;Ljava/lang/reflect/Constructor<*>;)Ljava/lang/reflect/Constructor<*>;"),
            "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;" =>
                Some("(Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandle;"),
            "(Ljava/lang/Class;)Z" => Some("(Ljava/lang/Class<*>;)Z"),
            "(Ljava/lang/Class;)[Ljava/io/ObjectStreamField;" =>
                Some("(Ljava/lang/Class<*>;)[Ljava/io/ObjectStreamField;"),
            _ => None,
        };
    }
    if owner == "sun/misc/Unsafe" {
        return match (name, descriptor) {
            ("arrayBaseOffset" | "arrayIndexScale", "(Ljava/lang/Class;)I") => Some("(Ljava/lang/Class<*>;)I"),
            ("allocateInstance", "(Ljava/lang/Class;)Ljava/lang/Object;") => Some("(Ljava/lang/Class<*>;)Ljava/lang/Object;"),
            _ => None,
        };
    }
    if matches!(owner, "java/rmi/server/LoaderHandler" | "java/rmi/server/RMIClassLoader" | "java/rmi/server/RMIClassLoaderSpi") {
        return match (name, descriptor) {
            ("loadClass", "(Ljava/lang/String;)Ljava/lang/Class;") => Some("(Ljava/lang/String;)Ljava/lang/Class<*>;"),
            ("loadClass", "(Ljava/net/URL;Ljava/lang/String;)Ljava/lang/Class;") => Some("(Ljava/net/URL;Ljava/lang/String;)Ljava/lang/Class<*>;"),
            ("loadClass", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class;") => Some("(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class<*>;"),
            ("loadClass", _) => Some("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/ClassLoader;)Ljava/lang/Class<*>;"),
            ("loadProxyClass", _) => Some("(Ljava/lang/String;[Ljava/lang/String;Ljava/lang/ClassLoader;)Ljava/lang/Class<*>;"),
            ("getClassAnnotation", _) => Some("(Ljava/lang/Class<*>;)Ljava/lang/String;"),
            _ => None,
        };
    }
    if owner == "java/rmi/MarshalledObject" {
        return match (name, descriptor) {
            ("<init>", "(Ljava/lang/Object;)V") => Some("(TT;)V"),
            ("get", "()Ljava/lang/Object;") => Some("()TT;"),
            _ => None,
        };
    }
    if let Some(signature) = super::language::scoped::signature(owner, name, descriptor) {
        return Some(signature);
    }
    if let Some(signature) = generic_signatures::lookup(owner, name, descriptor, release) {
        return Some(signature);
    }
    if matches!(
        (owner, name, descriptor),
        ("java/security/interfaces/EdECPrivateKey", "getBytes", "()Ljava/util/Optional;")
            | ("java/security/interfaces/XECPrivateKey", "getScalar", "()Ljava/util/Optional;")
    ) {
        return Some("()Ljava/util/Optional<[B>;");
    }
    if owner == "java/lang/Module" && release >= 9 {
        match (name, descriptor) {
            ("addUses", "(Ljava/lang/Class;)Ljava/lang/Module;") => {
                return Some("(Ljava/lang/Class<*>;)Ljava/lang/Module;");
            }
            ("canUse", "(Ljava/lang/Class;)Z") => return Some("(Ljava/lang/Class<*>;)Z"),
            _ => {}
        }
    }
    if owner == "java/lang/invoke/ConstantBootstraps" && release >= 11 {
        return match name {
            "nullConstant" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;)Ljava/lang/Object;",
            ),
            "primitiveClass" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;)Ljava/lang/Class<*>;",
            ),
            "enumConstant" => Some(
                "<E:Ljava/lang/Enum<TE;>;>(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<TE;>;)TE;",
            ),
            "getStaticFinal"
                if descriptor
                    .ends_with("Ljava/lang/Class;Ljava/lang/Class;)Ljava/lang/Object;") =>
            {
                Some(
                    "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/Class<*>;)Ljava/lang/Object;",
                )
            }
            "getStaticFinal" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;)Ljava/lang/Object;",
            ),
            "invoke" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/invoke/MethodHandle;[Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            "fieldVarHandle" | "staticFieldVarHandle" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<Ljava/lang/invoke/VarHandle;>;Ljava/lang/Class<*>;Ljava/lang/Class<*>;)Ljava/lang/invoke/VarHandle;",
            ),
            "arrayVarHandle" => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<Ljava/lang/invoke/VarHandle;>;Ljava/lang/Class<*>;)Ljava/lang/invoke/VarHandle;",
            ),
            "explicitCast" if release >= 15 => Some(
                "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<*>;Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            _ => None,
        };
    }
    match (owner, name, descriptor) {
        ("java/lang/Character", "describeConstable", "()Ljava/util/Optional;") if release >= 15 => {
            return Some("()Ljava/util/Optional<Ljava/lang/constant/DynamicConstantDesc<Ljava/lang/Character;>;>;");
        }
        (
            "java/time/LocalDate",
            "datesUntil",
            "(Ljava/time/LocalDate;)Ljava/util/stream/Stream;",
        ) if release >= 9 => {
            return Some("(Ljava/time/LocalDate;)Ljava/util/stream/Stream<Ljava/time/LocalDate;>;");
        }
        (
            "java/time/LocalDate",
            "datesUntil",
            "(Ljava/time/LocalDate;Ljava/time/Period;)Ljava/util/stream/Stream;",
        ) if release >= 9 => {
            return Some(
                "(Ljava/time/LocalDate;Ljava/time/Period;)Ljava/util/stream/Stream<Ljava/time/LocalDate;>;",
            );
        }
        (
            "java/time/format/DateTimeFormatterBuilder",
            "appendText",
            "(Ljava/time/temporal/TemporalField;Ljava/util/Map;)Ljava/time/format/DateTimeFormatterBuilder;",
        ) => {
            return Some(
                "(Ljava/time/temporal/TemporalField;Ljava/util/Map<Ljava/lang/Long;Ljava/lang/String;>;)Ljava/time/format/DateTimeFormatterBuilder;",
            );
        }
        (
            "java/time/chrono/Chronology" | "java/time/chrono/IsoChronology",
            "eras",
            "()Ljava/util/List;",
        ) => {
            return Some("()Ljava/util/List<Ljava/time/chrono/Era;>;");
        }
        (
            "java/util/Locale",
            "getISOCountries",
            "(Ljava/util/Locale$IsoCountryCode;)Ljava/util/Set;",
        ) => {
            return Some("(Ljava/util/Locale$IsoCountryCode;)Ljava/util/Set<Ljava/lang/String;>;");
        }
        (
            "java/util/Locale$LanguageRange",
            "parse",
            "(Ljava/lang/String;Ljava/util/Map;)Ljava/util/List;",
        ) => {
            return Some(concat!(
                "(Ljava/lang/String;Ljava/util/Map<Ljava/lang/String;Ljava/util/List<Ljava/lang/String;>;>;)",
                "Ljava/util/List<Ljava/util/Locale$LanguageRange;>;"
            ));
        }
        (
            "java/util/Locale$LanguageRange",
            "mapEquivalents",
            "(Ljava/util/List;Ljava/util/Map;)Ljava/util/List;",
        ) => {
            return Some(concat!(
                "(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;",
                "Ljava/util/Map<Ljava/lang/String;Ljava/util/List<Ljava/lang/String;>;>;)",
                "Ljava/util/List<Ljava/util/Locale$LanguageRange;>;"
            ));
        }
        ("java/util/Locale$LanguageRange", "parse", "(Ljava/lang/String;)Ljava/util/List;") => {
            return Some("(Ljava/lang/String;)Ljava/util/List<Ljava/util/Locale$LanguageRange;>;");
        }
        ("java/util/Locale", "filter", "(Ljava/util/List;Ljava/util/Collection;)Ljava/util/List;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/util/Locale;>;)Ljava/util/List<Ljava/util/Locale;>;");
        }
        ("java/util/Locale", "filter", "(Ljava/util/List;Ljava/util/Collection;Ljava/util/Locale$FilteringMode;)Ljava/util/List;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/util/Locale;>;Ljava/util/Locale$FilteringMode;)Ljava/util/List<Ljava/util/Locale;>;");
        }
        ("java/util/Locale", "filterTags", "(Ljava/util/List;Ljava/util/Collection;)Ljava/util/List;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/lang/String;>;)Ljava/util/List<Ljava/lang/String;>;");
        }
        ("java/util/Locale", "filterTags", "(Ljava/util/List;Ljava/util/Collection;Ljava/util/Locale$FilteringMode;)Ljava/util/List;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/lang/String;>;Ljava/util/Locale$FilteringMode;)Ljava/util/List<Ljava/lang/String;>;");
        }
        ("java/util/Locale", "lookup", "(Ljava/util/List;Ljava/util/Collection;)Ljava/util/Locale;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/util/Locale;>;)Ljava/util/Locale;");
        }
        ("java/util/Locale", "lookupTag", "(Ljava/util/List;Ljava/util/Collection;)Ljava/lang/String;") => {
            return Some("(Ljava/util/List<Ljava/util/Locale$LanguageRange;>;Ljava/util/Collection<Ljava/lang/String;>;)Ljava/lang/String;");
        }
        ("java/util/Locale", "getExtensionKeys", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/lang/Character;>;");
        }
        (
            "java/util/Locale",
            "getUnicodeLocaleKeys" | "getUnicodeLocaleAttributes",
            "()Ljava/util/Set;",
        ) => {
            return Some("()Ljava/util/Set<Ljava/lang/String;>;");
        }
        ("java/util/ResourceBundle$Control", "getControl" | "getNoFallbackControl", _) => {
            return Some(
                "(Ljava/util/List<Ljava/lang/String;>;)Ljava/util/ResourceBundle$Control;",
            );
        }
        ("java/util/ResourceBundle$Control", "getFormats", _) => {
            return Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/String;>;");
        }
        ("java/util/ResourceBundle$Control", "getCandidateLocales", _) => {
            return Some(
                "(Ljava/lang/String;Ljava/util/Locale;)Ljava/util/List<Ljava/util/Locale;>;",
            );
        }
        ("java/util/zip/ZipFile", "stream", "()Ljava/util/stream/Stream;") => {
            return Some("()Ljava/util/stream/Stream<+Ljava/util/zip/ZipEntry;>;");
        }
        ("java/util/jar/JarFile", "stream" | "versionedStream", "()Ljava/util/stream/Stream;") => {
            return Some("()Ljava/util/stream/Stream<Ljava/util/jar/JarEntry;>;");
        }
        (
            "java/lang/ClassValue",
            "computeValue" | "get",
            "(Ljava/lang/Class;)Ljava/lang/Object;",
        ) => {
            return Some("(Ljava/lang/Class<*>;)TT;");
        }
        ("java/lang/ClassValue", "remove", "(Ljava/lang/Class;)V") => {
            return Some("(Ljava/lang/Class<*>;)V");
        }
        (
            "jakarta/servlet/ServletContext",
            "addFilter",
            "(Ljava/lang/String;Ljava/lang/Class;)Ljakarta/servlet/FilterRegistration$Dynamic;",
        ) => {
            return Some(
                "(Ljava/lang/String;Ljava/lang/Class<+Ljakarta/servlet/Filter;>;)Ljakarta/servlet/FilterRegistration$Dynamic;",
            );
        }
        (
            "jakarta/servlet/ServletContext",
            "addServlet",
            "(Ljava/lang/String;Ljava/lang/Class;)Ljakarta/servlet/ServletRegistration$Dynamic;",
        ) => {
            return Some(
                "(Ljava/lang/String;Ljava/lang/Class<+Ljakarta/servlet/Servlet;>;)Ljakarta/servlet/ServletRegistration$Dynamic;",
            );
        }
        ("jakarta/servlet/ServletContext", "addListener", "(Ljava/util/EventListener;)V") => {
            return Some("<T::Ljava/util/EventListener;>(TT;)V");
        }
        ("jakarta/servlet/ServletContext", "addListener", "(Ljava/lang/Class;)V") => {
            return Some("(Ljava/lang/Class<+Ljava/util/EventListener;>;)V");
        }
        (
            "jakarta/servlet/ServletRegistration$Dynamic",
            "setServletSecurity",
            "(Ljakarta/servlet/ServletSecurityElement;)Ljava/util/Set;",
        ) => {
            return Some(
                "(Ljakarta/servlet/ServletSecurityElement;)Ljava/util/Set<Ljava/lang/String;>;",
            );
        }
        ("jakarta/servlet/ServletSecurityElement", "<init>", "(Ljava/util/Collection;)V") => {
            return Some(
                "(Ljava/util/Collection<Ljakarta/servlet/HttpMethodConstraintElement;>;)V",
            );
        }
        (
            "jakarta/servlet/ServletSecurityElement",
            "<init>",
            "(Ljakarta/servlet/HttpConstraintElement;Ljava/util/Collection;)V",
        ) => {
            return Some(
                "(Ljakarta/servlet/HttpConstraintElement;Ljava/util/Collection<Ljakarta/servlet/HttpMethodConstraintElement;>;)V",
            );
        }
        (
            "jakarta/servlet/ServletSecurityElement",
            "getHttpMethodConstraints",
            "()Ljava/util/Collection;",
        ) => {
            return Some("()Ljava/util/Collection<Ljakarta/servlet/HttpMethodConstraintElement;>;");
        }
        (
            "jakarta/servlet/ServletSecurityElement",
            "getMethodNames",
            "()Ljava/util/Collection;",
        ) => return Some("()Ljava/util/Collection<Ljava/lang/String;>;"),
        ("jakarta/json/stream/JsonCollectors", "toJsonArray", "()Ljava/util/stream/Collector;") => {
            return Some(
                "()Ljava/util/stream/Collector<Ljakarta/json/JsonValue;Ljakarta/json/JsonArrayBuilder;Ljakarta/json/JsonArray;>;",
            );
        }
        (
            "jakarta/json/stream/JsonCollectors",
            "toJsonObject",
            "()Ljava/util/stream/Collector;",
        ) => {
            return Some(
                "()Ljava/util/stream/Collector<Ljava/util/Map$Entry<Ljava/lang/String;Ljakarta/json/JsonValue;>;Ljakarta/json/JsonObjectBuilder;Ljakarta/json/JsonObject;>;",
            );
        }
        (
            "jakarta/json/stream/JsonCollectors",
            "toJsonObject",
            "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;",
        ) => {
            return Some(
                "(Ljava/util/function/Function<Ljakarta/json/JsonValue;Ljava/lang/String;>;Ljava/util/function/Function<Ljakarta/json/JsonValue;Ljakarta/json/JsonValue;>;)Ljava/util/stream/Collector<Ljakarta/json/JsonValue;Ljakarta/json/JsonObjectBuilder;Ljakarta/json/JsonObject;>;",
            );
        }
        (
            "jakarta/json/stream/JsonCollectors",
            "groupingBy",
            "(Ljava/util/function/Function;Ljava/util/stream/Collector;)Ljava/util/stream/Collector;",
        ) => {
            return Some(
                "<T::Ljakarta/json/JsonArrayBuilder;>(Ljava/util/function/Function<Ljakarta/json/JsonValue;Ljava/lang/String;>;Ljava/util/stream/Collector<Ljakarta/json/JsonValue;TT;Ljakarta/json/JsonArray;>;)Ljava/util/stream/Collector<Ljakarta/json/JsonValue;Ljava/util/Map<Ljava/lang/String;TT;>;Ljakarta/json/JsonObject;>;",
            );
        }
        (
            "jakarta/json/stream/JsonCollectors",
            "groupingBy",
            "(Ljava/util/function/Function;)Ljava/util/stream/Collector;",
        ) => {
            return Some(
                "(Ljava/util/function/Function<Ljakarta/json/JsonValue;Ljava/lang/String;>;)Ljava/util/stream/Collector<Ljakarta/json/JsonValue;Ljava/util/Map<Ljava/lang/String;Ljakarta/json/JsonArrayBuilder;>;Ljakarta/json/JsonObject;>;",
            );
        }
        ("jakarta/json/JsonArray", "getValuesAs", "(Ljava/lang/Class;)Ljava/util/List;") => {
            return Some(
                "<T::Ljakarta/json/JsonValue;>(Ljava/lang/Class<TT;>;)Ljava/util/List<TT;>;",
            );
        }
        (
            "jakarta/json/JsonArray",
            "getValuesAs",
            "(Ljava/util/function/Function;)Ljava/util/List;",
        ) => {
            return Some(
                "<T:Ljava/lang/Object;K::Ljakarta/json/JsonValue;>(Ljava/util/function/Function<TK;TT;>;)Ljava/util/List<TT;>;",
            );
        }
        (
            "jakarta/json/JsonPointer",
            "add" | "replace",
            "(Ljakarta/json/JsonStructure;Ljakarta/json/JsonValue;)Ljakarta/json/JsonStructure;",
        ) => {
            return Some("<T::Ljakarta/json/JsonStructure;>(TT;Ljakarta/json/JsonValue;)TT;");
        }
        (
            "jakarta/json/JsonPointer",
            "remove",
            "(Ljakarta/json/JsonStructure;)Ljakarta/json/JsonStructure;",
        ) => return Some("<T::Ljakarta/json/JsonStructure;>(TT;)TT;"),
        (
            "jakarta/json/JsonPatch",
            "apply",
            "(Ljakarta/json/JsonStructure;)Ljakarta/json/JsonStructure;",
        ) => return Some("<T::Ljakarta/json/JsonStructure;>(TT;)TT;"),
        (
            "jakarta/json/stream/JsonParser",
            "getArrayStream" | "getValueStream",
            "()Ljava/util/stream/Stream;",
        ) => return Some("()Ljava/util/stream/Stream<Ljakarta/json/JsonValue;>;"),
        ("jakarta/json/stream/JsonParser", "getObjectStream", "()Ljava/util/stream/Stream;") => {
            return Some(
                "()Ljava/util/stream/Stream<Ljava/util/Map$Entry<Ljava/lang/String;Ljakarta/json/JsonValue;>;>;",
            );
        }
        (
            "jakarta/json/JsonReaderFactory"
            | "jakarta/json/JsonWriterFactory"
            | "jakarta/json/stream/JsonParserFactory"
            | "jakarta/json/stream/JsonGeneratorFactory",
            "getConfigInUse",
            "()Ljava/util/Map;",
        ) => return Some("()Ljava/util/Map<Ljava/lang/String;*>;"),
        ("java/security/Provider", "getServices", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/security/Provider$Service;>;");
        }
        (
            "java/net/NetworkInterface",
            "getNetworkInterfaces" | "getSubInterfaces",
            "()Ljava/util/Enumeration;",
        ) => {
            return Some("()Ljava/util/Enumeration<Ljava/net/NetworkInterface;>;");
        }
        ("java/net/spi/InetAddressResolver", "lookupByName", _) => {
            return Some("(Ljava/lang/String;Ljava/net/spi/InetAddressResolver$LookupPolicy;)Ljava/util/stream/Stream<Ljava/net/InetAddress;>;");
        }
        ("java/net/NetworkInterface", "getInetAddresses", "()Ljava/util/Enumeration;") => {
            return Some("()Ljava/util/Enumeration<Ljava/net/InetAddress;>;");
        }
        (
            "java/net/NetworkInterface",
            "networkInterfaces" | "subInterfaces",
            "()Ljava/util/stream/Stream;",
        ) => {
            return Some("()Ljava/util/stream/Stream<Ljava/net/NetworkInterface;>;");
        }
        ("java/net/NetworkInterface", "inetAddresses", "()Ljava/util/stream/Stream;") => {
            return Some("()Ljava/util/stream/Stream<Ljava/net/InetAddress;>;");
        }
        ("java/net/NetworkInterface", "getInterfaceAddresses", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/net/InterfaceAddress;>;");
        }
        ("java/security/KeyStoreSpi", "engineAliases", "()Ljava/util/Enumeration;") => {
            return Some("()Ljava/util/Enumeration<Ljava/lang/String;>;");
        }
        ("java/security/KeyStoreSpi", "engineGetAttributes", "(Ljava/lang/String;)Ljava/util/Set;") => {
            return Some("(Ljava/lang/String;)Ljava/util/Set<Ljava/security/KeyStore$Entry$Attribute;>;");
        }
        ("java/security/KeyStoreSpi", "engineEntryInstanceOf", "(Ljava/lang/String;Ljava/lang/Class;)Z") => {
            return Some("(Ljava/lang/String;Ljava/lang/Class<+Ljava/security/KeyStore$Entry;>;)Z");
        }
        ("java/security/KeyStore", "aliases", "()Ljava/util/Enumeration;") => {
            return Some("()Ljava/util/Enumeration<Ljava/lang/String;>;");
        }
        (
            "java/security/DomainLoadStoreParameter",
            "<init>",
            "(Ljava/net/URI;Ljava/util/Map;)V",
        ) => {
            return Some(
                "(Ljava/net/URI;Ljava/util/Map<Ljava/lang/String;Ljava/security/KeyStore$ProtectionParameter;>;)V",
            );
        }
        ("java/security/DomainLoadStoreParameter", "getProtectionParams", "()Ljava/util/Map;") => {
            return Some(
                "()Ljava/util/Map<Ljava/lang/String;Ljava/security/KeyStore$ProtectionParameter;>;",
            );
        }
        ("java/security/cert/PKIXRevocationChecker", "getOcspExtensions", "()Ljava/util/List;") =>
            return Some("()Ljava/util/List<Ljava/security/cert/Extension;>;"),
        ("java/security/cert/PKIXRevocationChecker", "setOcspExtensions", "(Ljava/util/List;)V") =>
            return Some("(Ljava/util/List<Ljava/security/cert/Extension;>;)V"),
        ("java/security/cert/PKIXRevocationChecker", "getOcspResponses", "()Ljava/util/Map;") =>
            return Some("()Ljava/util/Map<Ljava/security/cert/X509Certificate;[B>;"),
        ("java/security/cert/PKIXRevocationChecker", "setOcspResponses", "(Ljava/util/Map;)V") =>
            return Some("(Ljava/util/Map<Ljava/security/cert/X509Certificate;[B>;)V"),
        ("java/security/cert/PKIXRevocationChecker", "getOptions", "()Ljava/util/Set;") =>
            return Some("()Ljava/util/Set<Ljava/security/cert/PKIXRevocationChecker$Option;>;"),
        ("java/security/cert/PKIXRevocationChecker", "setOptions", "(Ljava/util/Set;)V") =>
            return Some("(Ljava/util/Set<Ljava/security/cert/PKIXRevocationChecker$Option;>;)V"),
        ("java/security/cert/PKIXRevocationChecker", "getSoftFailExceptions", "()Ljava/util/List;") =>
            return Some("()Ljava/util/List<Ljava/security/cert/CertPathValidatorException;>;"),
        ("java/security/cert/CertPath", "getCertificates", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<+Ljava/security/cert/Certificate;>;");
        }
        (
            "java/security/cert/X509Certificate" | "unjw/internal/OpenSslCertificate",
            "getSubjectAlternativeNames" | "getIssuerAlternativeNames",
            "()Ljava/util/Collection;",
        ) => return Some("()Ljava/util/Collection<Ljava/util/List<*>;>;"),
        ("java/security/cert/PKIXParameters", "getTrustAnchors", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/security/cert/TrustAnchor;>;");
        }
        ("java/security/cert/PolicyNode", "getChildren", "()Ljava/util/Iterator;") => {
            return Some("()Ljava/util/Iterator<+Ljava/security/cert/PolicyNode;>;");
        }
        ("java/security/cert/PolicyNode", "getPolicyQualifiers", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<+Ljava/security/cert/PolicyQualifierInfo;>;");
        }
        ("java/security/cert/PolicyNode", "getExpectedPolicies", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/lang/String;>;");
        }
        (
            "java/security/cert/PKIXParameters",
            "<init>" | "setTrustAnchors",
            "(Ljava/util/Set;)V",
        ) => return Some("(Ljava/util/Set<Ljava/security/cert/TrustAnchor;>;)V"),
        ("java/security/cert/PKIXParameters", "getInitialPolicies", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/lang/String;>;");
        }
        ("java/security/cert/PKIXParameters", "setInitialPolicies", "(Ljava/util/Set;)V") => {
            return Some("(Ljava/util/Set<Ljava/lang/String;>;)V");
        }
        ("java/security/cert/PKIXParameters", "getCertStores", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/security/cert/CertStore;>;");
        }
        ("java/security/cert/PKIXParameters", "setCertStores", "(Ljava/util/List;)V") => {
            return Some("(Ljava/util/List<Ljava/security/cert/CertStore;>;)V");
        }
        (
            "java/security/cert/CollectionCertStoreParameters",
            "<init>",
            "(Ljava/util/Collection;)V",
        ) => {
            return Some("(Ljava/util/Collection<*>;)V");
        }
        (
            "java/security/cert/CollectionCertStoreParameters",
            "getCollection",
            "()Ljava/util/Collection;",
        ) => {
            return Some("()Ljava/util/Collection<*>;");
        }
        (
            "java/security/cert/CertStore" | "java/security/cert/CertStoreSpi",
            "getCertificates" | "engineGetCertificates",
            "(Ljava/security/cert/CertSelector;)Ljava/util/Collection;",
        ) => {
            return Some(
                "(Ljava/security/cert/CertSelector;)Ljava/util/Collection<+Ljava/security/cert/Certificate;>;",
            );
        }
        (
            "java/security/cert/CertStore" | "java/security/cert/CertStoreSpi",
            "getCRLs" | "engineGetCRLs",
            "(Ljava/security/cert/CRLSelector;)Ljava/util/Collection;",
        ) => {
            return Some(
                "(Ljava/security/cert/CRLSelector;)Ljava/util/Collection<+Ljava/security/cert/CRL;>;",
            );
        }
        (
            "sun/security/provider/certpath/X509CertPath",
            "getCertificates",
            "()Ljava/util/List;",
        ) => {
            return Some("()Ljava/util/List<Ljava/security/cert/X509Certificate;>;");
        }
        (
            "java/security/cert/CertificateFactory",
            "generateCertPath",
            "(Ljava/util/List;)Ljava/security/cert/CertPath;",
        ) => {
            return Some(
                "(Ljava/util/List<+Ljava/security/cert/Certificate;>;)Ljava/security/cert/CertPath;",
            );
        }
        (
            "java/security/cert/CertificateFactory",
            "getCertPathEncodings",
            "()Ljava/util/Iterator;",
        )
        | (
            "java/security/cert/CertPath" | "sun/security/provider/certpath/X509CertPath",
            "getEncodings",
            "()Ljava/util/Iterator;",
        ) => return Some("()Ljava/util/Iterator<Ljava/lang/String;>;"),
        ("java/lang/instrument/ClassDefinition", "<init>", "(Ljava/lang/Class;[B)V") => {
            return Some("(Ljava/lang/Class<*>;[B)V");
        }
        ("java/lang/instrument/ClassDefinition", "getDefinitionClass", "()Ljava/lang/Class;") => {
            return Some("()Ljava/lang/Class<*>;");
        }
        ("java/lang/instrument/Instrumentation", "isModifiableClass", "(Ljava/lang/Class;)Z") => {
            return Some("(Ljava/lang/Class<*>;)Z");
        }
        ("java/lang/instrument/Instrumentation", "retransformClasses", "([Ljava/lang/Class;)V") => {
            return Some("([Ljava/lang/Class<*>;)V");
        }
        (
            "java/lang/instrument/ClassFileTransformer",
            "transform",
            super::language::TRANSFORM_CLASS,
        ) => {
            return Some(
                "(Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/lang/Class<*>;Ljava/security/ProtectionDomain;[B)[B",
            );
        }
        (
            "java/lang/instrument/ClassFileTransformer",
            "transform",
            super::language::TRANSFORM_MODULE_CLASS,
        ) => {
            return Some(
                "(Ljava/lang/Module;Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/lang/Class<*>;Ljava/security/ProtectionDomain;[B)[B",
            );
        }
        (
            "java/security/Provider$Service",
            "<init>",
            "(Ljava/security/Provider;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/List;Ljava/util/Map;)V",
        ) => {
            return Some(
                "(Ljava/security/Provider;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/List<Ljava/lang/String;>;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;)V",
            );
        }
        (
            "java/lang/invoke/MethodHandles",
            "throwException",
            "(Ljava/lang/Class;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;",
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/Class<+Ljava/lang/Throwable;>;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles",
            "catchException",
            "(Ljava/lang/invoke/MethodHandle;Ljava/lang/Class;Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
        ) => {
            return Some(
                "(Ljava/lang/invoke/MethodHandle;Ljava/lang/Class<+Ljava/lang/Throwable;>;Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles",
            "privateLookupIn",
            "(Ljava/lang/Class;Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodHandles$Lookup;",
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodHandles$Lookup;",
            );
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "in",
            "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandles$Lookup;",
        ) => {
            return Some("(Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandles$Lookup;");
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
        ) => {
            return Some("(Ljava/lang/String;)Ljava/lang/Class<*>;");
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "accessClass" | "ensureInitialized",
            "(Ljava/lang/Class;)Ljava/lang/Class;",
        ) => {
            if release < 21 {
                return Some("(Ljava/lang/Class<*>;)Ljava/lang/Class<*>;");
            }
            return Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Ljava/lang/Class<TT;>;");
        }
        ("java/lang/invoke/MethodHandles$Lookup", "defineClass", "([B)Ljava/lang/Class;") => {
            return Some("([B)Ljava/lang/Class<*>;");
        }
        ("java/lang/invoke/MethodHandles", "classData", super::language::lookup::CLASS_DATA) => {
            return Some(
                "<T:Ljava/lang/Object;>(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<TT;>;)TT;",
            );
        }
        (
            "java/lang/invoke/MethodHandles",
            "classDataAt",
            super::language::lookup::CLASS_DATA_AT,
        ) => {
            return Some(
                "<T:Ljava/lang/Object;>(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/Class<TT;>;I)TT;",
            );
        }
        _ => {}
    }
    if (owner, name, descriptor)
        == (
            "java/util/Currency",
            "getAvailableCurrencies",
            "()Ljava/util/Set;",
        )
    {
        return Some("()Ljava/util/Set<Ljava/util/Currency;>;");
    }
    if matches!(
        owner,
        "java/time/Instant"
            | "java/time/temporal/TemporalAccessor"
            | "java/time/LocalDate"
            | "java/time/LocalTime"
            | "java/time/LocalDateTime"
            | "java/time/chrono/ChronoLocalDate"
            | "java/time/chrono/ChronoLocalDateTime"
            | "java/time/ZonedDateTime"
            | "java/time/chrono/ChronoZonedDateTime"
            | "java/time/OffsetDateTime"
            | "java/time/OffsetTime"
            | "java/time/ZoneOffset"
    ) && name == "query"
        && descriptor == "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;"
    {
        return Some("<R:Ljava/lang/Object;>(Ljava/time/temporal/TemporalQuery<TR;>;)TR;");
    }
    if matches!(
        (owner, name),
        ("java/time/temporal/TemporalField", "adjustInto")
            | ("java/time/temporal/TemporalUnit", "addTo")
    ) && descriptor == "(Ljava/time/temporal/Temporal;J)Ljava/time/temporal/Temporal;"
    {
        return Some("<R::Ljava/time/temporal/Temporal;>(TR;J)TR;");
    }
    if name == "timeLineOrder" && descriptor == "()Ljava/util/Comparator;" {
        match owner {
            "java/time/OffsetDateTime" => {
                return Some("()Ljava/util/Comparator<Ljava/time/OffsetDateTime;>;");
            }
            "java/time/chrono/ChronoLocalDate" => {
                return Some("()Ljava/util/Comparator<Ljava/time/chrono/ChronoLocalDate;>;");
            }
            "java/time/chrono/ChronoLocalDateTime" => {
                return Some("()Ljava/util/Comparator<Ljava/time/chrono/ChronoLocalDateTime<*>;>;");
            }
            "java/time/chrono/ChronoZonedDateTime" => {
                return Some("()Ljava/util/Comparator<Ljava/time/chrono/ChronoZonedDateTime<*>;>;");
            }
            _ => {}
        }
    }
    if owner == "java/time/temporal/TemporalQueries"
        && descriptor == "()Ljava/time/temporal/TemporalQuery;"
    {
        return Some(match name {
            "chronology" => "()Ljava/time/temporal/TemporalQuery<Ljava/time/chrono/Chronology;>;",
            "precision" => {
                "()Ljava/time/temporal/TemporalQuery<Ljava/time/temporal/TemporalUnit;>;"
            }
            "zoneId" | "zone" => "()Ljava/time/temporal/TemporalQuery<Ljava/time/ZoneId;>;",
            "offset" => "()Ljava/time/temporal/TemporalQuery<Ljava/time/ZoneOffset;>;",
            "localDate" => "()Ljava/time/temporal/TemporalQuery<Ljava/time/LocalDate;>;",
            "localTime" => "()Ljava/time/temporal/TemporalQuery<Ljava/time/LocalTime;>;",
            _ => return None,
        });
    }
    if matches!(
        owner,
        "java/time/Period"
            | "java/time/chrono/ChronoPeriod"
            | "java/time/Duration"
            | "java/time/temporal/TemporalAmount"
    ) && name == "getUnits"
        && descriptor == "()Ljava/util/List;"
    {
        return Some("()Ljava/util/List<Ljava/time/temporal/TemporalUnit;>;");
    }
    if owner == "java/lang/management/ManagementFactory" && descriptor == "()Ljava/util/List;" {
        match name {
            "getGarbageCollectorMXBeans" => {
                return Some("()Ljava/util/List<Ljava/lang/management/GarbageCollectorMXBean;>;");
            }
            "getMemoryManagerMXBeans" => {
                return Some("()Ljava/util/List<Ljava/lang/management/MemoryManagerMXBean;>;");
            }
            _ => {}
        }
    }
    if let Some(signature) = super::concurrent::executor::signature(owner, name, descriptor) {
        return Some(signature);
    }
    if let Some(signature) = super::concurrent::blocking_queue::signature(owner, name, descriptor) {
        return Some(signature);
    }
    if let Some(signature) = super::concurrent::thread_pool::signature(owner, name, descriptor) {
        return Some(signature);
    }
    if matches!(
        owner,
        "java/lang/Class"
            | "java/lang/Module"
            | "java/lang/Package"
            | "java/lang/reflect/AnnotatedElement"
            | "java/lang/reflect/AnnotatedType"
            | "java/lang/reflect/AccessibleObject"
            | "java/lang/reflect/Executable"
            | "java/lang/reflect/Method"
            | "java/lang/reflect/Constructor"
            | "java/lang/reflect/Field"
            | "java/lang/reflect/Parameter"
            | "java/lang/reflect/RecordComponent"
    ) {
        match (
            matches!(owner, "java/lang/Class" | "java/lang/Package"),
            name,
            descriptor,
        ) {
            (
                true,
                "getAnnotation" | "getDeclaredAnnotation",
                "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
            ) => {
                return Some("<A::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TA;>;)TA;");
            }
            (
                true,
                "getAnnotationsByType" | "getDeclaredAnnotationsByType",
                "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;",
            ) => {
                return Some("<A::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TA;>;)[TA;");
            }
            (
                false,
                "getAnnotation" | "getDeclaredAnnotation",
                "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
            ) => {
                return Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)TT;");
            }
            (
                false,
                "getAnnotationsByType" | "getDeclaredAnnotationsByType",
                "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;",
            ) => {
                return Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)[TT;");
            }
            _ => {}
        }
    }
    match (owner, name, descriptor) {
        ("java/util/OptionalInt", "orElseThrow", "(Ljava/util/function/Supplier;)I") => {
            return Some("<X:Ljava/lang/Throwable;>(Ljava/util/function/Supplier<+TX;>;)I^TX;");
        }
        ("java/lang/invoke/VarHandle", "describeConstable", "()Ljava/util/Optional;") => return Some("()Ljava/util/Optional<Ljava/lang/invoke/VarHandle$VarHandleDesc;>;"),
        ("java/lang/invoke/MethodHandles", "permuteCoordinates", _) => return Some("(Ljava/lang/invoke/VarHandle;Ljava/util/List<Ljava/lang/Class<*>;>;[I)Ljava/lang/invoke/VarHandle;"),
        ("java/lang/invoke/MethodHandles", "dropCoordinates", _) => return Some("(Ljava/lang/invoke/VarHandle;I[Ljava/lang/Class<*>;)Ljava/lang/invoke/VarHandle;"),
        ("java/lang/invoke/MethodHandleProxies", "asInterfaceInstance", _) => return Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Ljava/lang/invoke/MethodHandle;)TT;"),
        ("java/lang/invoke/MethodHandleProxies", "wrapperInstanceType", _) => return Some("(Ljava/lang/Object;)Ljava/lang/Class<*>;"),
        ("java/lang/invoke/MethodHandle", "describeConstable", "()Ljava/util/Optional;") => return Some("()Ljava/util/Optional<Ljava/lang/constant/MethodHandleDesc;>;"),
        ("java/lang/Enum", "describeConstable", "()Ljava/util/Optional;") => return Some("()Ljava/util/Optional<Ljava/lang/Enum$EnumDesc<TE;>;>;"),
        ("java/lang/Enum$EnumDesc", "of", _) => return Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/lang/constant/ClassDesc;Ljava/lang/String;)Ljava/lang/Enum$EnumDesc<TE;>;"),
        ("java/lang/Enum$EnumDesc", "resolveConstantDesc", "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Enum;") => return Some("(Ljava/lang/invoke/MethodHandles$Lookup;)TE;"),
        ("java/lang/Enum", "compareTo", "(Ljava/lang/Enum;)I") => return Some("(TE;)I"),
        ("java/io/BufferedReader", "lines", "()Ljava/util/stream/Stream;") => {
            return Some("()Ljava/util/stream/Stream<Ljava/lang/String;>;");
        }
        ("java/io/Reader" | "java/io/Reader$2", "readAllLines", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/lang/String;>;");
        }
        ("java/lang/Class", "getDeclaringClass" | "getEnclosingClass", "()Ljava/lang/Class;") => {
            return Some("()Ljava/lang/Class<*>;");
        }
        ("java/lang/ClassLoader", "defineClass", "([BII)Ljava/lang/Class;") => {
            return Some("([BII)Ljava/lang/Class<*>;");
        }
        ("java/lang/ClassLoader", "defineClass", "(Ljava/lang/String;[BII)Ljava/lang/Class;") => {
            return Some("(Ljava/lang/String;[BII)Ljava/lang/Class<*>;");
        }
        (
            "java/lang/ClassLoader",
            "defineClass",
            "(Ljava/lang/String;[BIILjava/security/ProtectionDomain;)Ljava/lang/Class;",
        ) => {
            return Some(
                "(Ljava/lang/String;[BIILjava/security/ProtectionDomain;)Ljava/lang/Class<*>;",
            );
        }
        (
            "java/lang/ClassLoader",
            "defineClass",
            "(Ljava/lang/String;Ljava/nio/ByteBuffer;Ljava/security/ProtectionDomain;)Ljava/lang/Class;",
        ) => {
            return Some(
                "(Ljava/lang/String;Ljava/nio/ByteBuffer;Ljava/security/ProtectionDomain;)Ljava/lang/Class<*>;",
            );
        }
        ("java/lang/ClassLoader", "resolveClass", "(Ljava/lang/Class;)V") => {
            return Some("(Ljava/lang/Class<*>;)V");
        }
        ("java/lang/ClassLoader", "setSigners", "(Ljava/lang/Class;[Ljava/lang/Object;)V") => {
            return Some("(Ljava/lang/Class<*>;[Ljava/lang/Object;)V");
        }
        ("java/lang/ClassLoader", "resources", "(Ljava/lang/String;)Ljava/util/stream/Stream;") => {
            return Some("(Ljava/lang/String;)Ljava/util/stream/Stream<Ljava/net/URL;>;");
        }
        (
            "java/lang/ClassLoader",
            "findClass",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class;",
        ) => {
            return Some("(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class<*>;");
        }
        ("java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;")
        | ("java/lang/Class", "forName", "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;")
        | ("java/lang/ClassLoader", "loadClass", "(Ljava/lang/String;Z)Ljava/lang/Class;") => {
            return Some("(Ljava/lang/String;Z)Ljava/lang/Class<*>;");
        }
        (
            "java/lang/ClassLoader",
            "findClass" | "findSystemClass" | "findLoadedClass" | "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
        )
        | ("java/net/URLClassLoader", "findClass", "(Ljava/lang/String;)Ljava/lang/Class;") => {
            return Some("(Ljava/lang/String;)Ljava/lang/Class<*>;");
        }
        (
            "java/lang/ClassLoader",
            "findResources" | "getResources" | "getSystemResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
        )
        | (
            "java/net/URLClassLoader",
            "findResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
        ) => {
            return Some("(Ljava/lang/String;)Ljava/util/Enumeration<Ljava/net/URL;>;");
        }
        ("java/lang/Thread", "getAllStackTraces", "()Ljava/util/Map;") => {
            return Some("()Ljava/util/Map<Ljava/lang/Thread;[Ljava/lang/StackTraceElement;>;");
        }
        ("java/lang/Process", "onExit", "()Ljava/util/concurrent/CompletableFuture;") => {
            return Some("()Ljava/util/concurrent/CompletableFuture<Ljava/lang/Process;>;");
        }
        ("java/lang/ProcessHandle", "onExit", "()Ljava/util/concurrent/CompletableFuture;") => {
            return Some("()Ljava/util/concurrent/CompletableFuture<Ljava/lang/ProcessHandle;>;");
        }
        ("java/lang/ProcessHandle", "of", "(J)Ljava/util/Optional;") => {
            return Some("(J)Ljava/util/Optional<Ljava/lang/ProcessHandle;>;");
        }
        ("java/lang/ProcessHandle", "parent", "()Ljava/util/Optional;") => {
            return Some("()Ljava/util/Optional<Ljava/lang/ProcessHandle;>;");
        }
        ("java/lang/ProcessHandle" | "java/lang/Process", "children" | "descendants" | "allProcesses", "()Ljava/util/stream/Stream;") => {
            return Some("()Ljava/util/stream/Stream<Ljava/lang/ProcessHandle;>;");
        }
        ("java/lang/ProcessHandle$Info", name, "()Ljava/util/Optional;") => {
            return match name {
                "command" | "commandLine" | "user" => Some("()Ljava/util/Optional<Ljava/lang/String;>;"),
                "arguments" => Some("()Ljava/util/Optional<[Ljava/lang/String;>;"),
                "startInstant" => Some("()Ljava/util/Optional<Ljava/time/Instant;>;"),
                "totalCpuDuration" => Some("()Ljava/util/Optional<Ljava/time/Duration;>;"),
                _ => None,
            };
        }
        ("java/lang/Runtime$Version", "version", _) => return Some("()Ljava/util/List<Ljava/lang/Integer;>;"),
        ("java/lang/Runtime$Version", "pre" | "optional", _) => return Some("()Ljava/util/Optional<Ljava/lang/String;>;"),
        ("java/lang/Runtime$Version", "build", _) => return Some("()Ljava/util/Optional<Ljava/lang/Integer;>;"),
        ("java/lang/ProcessBuilder", "startPipeline", "(Ljava/util/List;)Ljava/util/List;") => {
            return Some("(Ljava/util/List<Ljava/lang/ProcessBuilder;>;)Ljava/util/List<Ljava/lang/Process;>;");
        }
        ("java/lang/ProcessBuilder", "<init>", "(Ljava/util/List;)V") => {
            return Some("(Ljava/util/List<Ljava/lang/String;>;)V");
        }
        ("java/lang/ProcessBuilder", "command", "(Ljava/util/List;)Ljava/lang/ProcessBuilder;") => {
            return Some("(Ljava/util/List<Ljava/lang/String;>;)Ljava/lang/ProcessBuilder;");
        }
        ("java/lang/ProcessBuilder", "command", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/lang/String;>;");
        }
        ("java/lang/ProcessBuilder", "environment", "()Ljava/util/Map;") => {
            return Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;");
        }
        (
            "java/lang/ref/Reference" | "java/lang/ref/PhantomReference",
            "get",
            "()Ljava/lang/Object;",
        ) => {
            return Some("()TT;");
        }
        ("java/lang/ref/Reference", "refersTo", "(Ljava/lang/Object;)Z") => return Some("(TT;)Z"),
        (
            "java/lang/ref/ReferenceQueue",
            "poll" | "remove",
            "()Ljava/lang/ref/Reference;" | "(J)Ljava/lang/ref/Reference;",
        ) => {
            return if descriptor.starts_with("(J") {
                Some("(J)Ljava/lang/ref/Reference<+TT;>;")
            } else {
                Some("()Ljava/lang/ref/Reference<+TT;>;")
            };
        }
        ("javax/xml/crypto/dsig/keyinfo/KeyInfo", "getContent", _) |
        ("javax/xml/crypto/dsig/keyinfo/PGPData", "getExternalElements", _) =>
            return Some("()Ljava/util/List<Ljavax/xml/crypto/XMLStructure;>;"),
        ("javax/xml/crypto/dsig/keyinfo/X509Data", "getContent", _) => return Some("()Ljava/util/List<*>;"),
        ("javax/xml/crypto/dsig/keyinfo/RetrievalMethod", "getTransforms", _) =>
            return Some("()Ljava/util/List<Ljavax/xml/crypto/dsig/Transform;>;"),
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "newKeyInfo", d) =>
            return Some(if d.contains("Ljava/lang/String;") {
                "(Ljava/util/List<+Ljavax/xml/crypto/XMLStructure;>;Ljava/lang/String;)Ljavax/xml/crypto/dsig/keyinfo/KeyInfo;"
            } else {
                "(Ljava/util/List<+Ljavax/xml/crypto/XMLStructure;>;)Ljavax/xml/crypto/dsig/keyinfo/KeyInfo;"
            }),
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "newX509Data", _) =>
            return Some("(Ljava/util/List<*>;)Ljavax/xml/crypto/dsig/keyinfo/X509Data;"),
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "newPGPData", d) if d.contains("Ljava/util/List;") =>
            return Some(if d.starts_with("([B[B") {
                "([B[BLjava/util/List<+Ljavax/xml/crypto/XMLStructure;>;)Ljavax/xml/crypto/dsig/keyinfo/PGPData;"
            } else {
                "([BLjava/util/List<+Ljavax/xml/crypto/XMLStructure;>;)Ljavax/xml/crypto/dsig/keyinfo/PGPData;"
            }),
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "newRetrievalMethod", d) if d.contains("Ljava/util/List;") =>
            return Some("(Ljava/lang/String;Ljava/lang/String;Ljava/util/List<+Ljavax/xml/crypto/dsig/Transform;>;)Ljavax/xml/crypto/dsig/keyinfo/RetrievalMethod;"),
        ("javax/xml/crypto/dsig/spec/ExcC14NParameterSpec", "<init>", "(Ljava/util/List;)V") => return Some("(Ljava/util/List<Ljava/lang/String;>;)V"),
        ("javax/xml/crypto/dsig/spec/ExcC14NParameterSpec", "getPrefixList", _) => return Some("()Ljava/util/List<Ljava/lang/String;>;"),
        ("javax/xml/crypto/dsig/spec/XPathFilter2ParameterSpec", "<init>", _) => return Some("(Ljava/util/List<Ljavax/xml/crypto/dsig/spec/XPathType;>;)V"),
        ("javax/xml/crypto/dsig/spec/XPathFilter2ParameterSpec", "getXPathList", _) => return Some("()Ljava/util/List<Ljavax/xml/crypto/dsig/spec/XPathType;>;"),
        ("javax/xml/crypto/dsig/spec/XPathFilterParameterSpec" | "javax/xml/crypto/dsig/spec/XPathType", "getNamespaceMap", _) =>
            return Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;"),
        ("javax/xml/crypto/dsig/spec/XPathFilterParameterSpec", "<init>", d) if d.contains("Ljava/util/Map;") =>
            return Some("(Ljava/lang/String;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;)V"),
        ("javax/xml/crypto/dsig/spec/XPathType", "<init>", d) if d.contains("Ljava/util/Map;") =>
            return Some("(Ljava/lang/String;Ljavax/xml/crypto/dsig/spec/XPathType$Filter;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;)V"),
        ("java/time/zone/ZoneRulesProvider", "getAvailableZoneIds" | "provideZoneIds", "()Ljava/util/Set;")
        | ("java/time/ZoneId", "getAvailableZoneIds", "()Ljava/util/Set;") => {
            return Some("()Ljava/util/Set<Ljava/lang/String;>;");
        }
        ("java/time/zone/ZoneRulesProvider", "getVersions" | "provideVersions", "(Ljava/lang/String;)Ljava/util/NavigableMap;") => {
            return Some("(Ljava/lang/String;)Ljava/util/NavigableMap<Ljava/lang/String;Ljava/time/zone/ZoneRules;>;");
        }
        ("java/time/zone/ZoneRules", "of", "(Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;Ljava/util/List;Ljava/util/List;Ljava/util/List;)Ljava/time/zone/ZoneRules;") => {
            return Some("(Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;Ljava/util/List<Ljava/time/zone/ZoneOffsetTransition;>;Ljava/util/List<Ljava/time/zone/ZoneOffsetTransition;>;Ljava/util/List<Ljava/time/zone/ZoneOffsetTransitionRule;>;)Ljava/time/zone/ZoneRules;");
        }
        ("java/time/zone/ZoneRules", "getTransitions", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/time/zone/ZoneOffsetTransition;>;");
        }
        ("java/time/zone/ZoneRules", "getTransitionRules", "()Ljava/util/List;") => {
            return Some("()Ljava/util/List<Ljava/time/zone/ZoneOffsetTransitionRule;>;");
        }
        ("java/time/zone/ZoneRules", "getValidOffsets", "(Ljava/time/LocalDateTime;)Ljava/util/List;") => {
            return Some("(Ljava/time/LocalDateTime;)Ljava/util/List<Ljava/time/ZoneOffset;>;");
        }
        ("java/time/ZoneId", "of", "(Ljava/lang/String;Ljava/util/Map;)Ljava/time/ZoneId;") => {
            return Some(
                "(Ljava/lang/String;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;)Ljava/time/ZoneId;",
            );
        }
        (
            "java/lang/ref/PhantomReference",
            "<init>",
            "(Ljava/lang/Object;Ljava/lang/ref/ReferenceQueue;)V",
        ) => return Some("(TT;Ljava/lang/ref/ReferenceQueue<-TT;>;)V"),
        ("java/lang/Class", "getEnclosingConstructor", "()Ljava/lang/reflect/Constructor;") => {
            return Some("()Ljava/lang/reflect/Constructor<*>;");
        }
        (
            "java/lang/reflect/TypeVariable",
            "getGenericDeclaration",
            "()Ljava/lang/reflect/GenericDeclaration;",
        ) => return Some("()TD;"),
        (
            "java/lang/reflect/Method"
            | "java/lang/reflect/Executable"
            | "java/lang/reflect/Field"
            | "java/lang/reflect/Member",
            "getDeclaringClass" | "getReturnType" | "getType",
            "()Ljava/lang/Class;",
        ) => return Some("()Ljava/lang/Class<*>;"),
        (
            "java/lang/Class"
            | "java/lang/reflect/Member"
            | "java/lang/reflect/Executable"
            | "java/lang/reflect/Field",
            "accessFlags",
            "()Ljava/util/Set;",
        ) => return Some("()Ljava/util/Set<Ljava/lang/reflect/AccessFlag;>;"),
        ("java/lang/reflect/Constructor", "getDeclaringClass", "()Ljava/lang/Class;") => {
            return Some("()Ljava/lang/Class<TT;>;");
        }
        (
            "java/lang/reflect/Method"
            | "java/lang/reflect/Constructor"
            | "java/lang/reflect/Executable",
            "getParameterTypes",
            "()[Ljava/lang/Class;",
        ) => return Some("()[Ljava/lang/Class<*>;"),
        (
            "java/lang/invoke/MethodHandle",
            "invokeWithArguments",
            "(Ljava/util/List;)Ljava/lang/Object;",
        ) => return Some("(Ljava/util/List<*>;)Ljava/lang/Object;"),
        (
            "java/lang/invoke/MethodHandle",
            "asCollector" | "asSpreader",
            "(Ljava/lang/Class;I)Ljava/lang/invoke/MethodHandle;",
        ) => return Some("(Ljava/lang/Class<*>;I)Ljava/lang/invoke/MethodHandle;"),
        (
            "java/lang/invoke/MethodHandle",
            "asCollector" | "asSpreader",
            "(ILjava/lang/Class;I)Ljava/lang/invoke/MethodHandle;",
        ) => return Some("(ILjava/lang/Class<*>;I)Ljava/lang/invoke/MethodHandle;"),
        (
            "java/lang/invoke/MethodHandle",
            "asVarargsCollector",
            "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;",
        ) => {
            return Some("(Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandle;");
        }
        ("java/lang/invoke/MethodHandles$Lookup", "unreflectConstructor", _) => {
            return Some("(Ljava/lang/reflect/Constructor<*>;)Ljava/lang/invoke/MethodHandle;");
        }
        ("java/lang/invoke/MethodHandles$Lookup", "unreflectSpecial", _) => {
            return Some(
                "(Ljava/lang/reflect/Method;Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findSpecial",
            super::language::method_handle::special::FIND,
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findConstructor",
            super::language::method_handle::member::FIND_CONSTRUCTOR,
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findGetter" | "findSetter" | "findStaticGetter" | "findStaticSetter",
            super::language::method_handle::fields::FIND,
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/Class<*>;)Ljava/lang/invoke/MethodHandle;",
            );
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findVarHandle" | "findStaticVarHandle",
            super::language::var_handle::fields::FIND,
        ) => {
            return Some(
                "(Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/Class<*>;)Ljava/lang/invoke/VarHandle;",
            );
        }
        (
            "java/lang/Class",
            "getMethod" | "getDeclaredMethod",
            "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        ) => {
            return Some("(Ljava/lang/String;[Ljava/lang/Class<*>;)Ljava/lang/reflect/Method;");
        }
        ("jakarta/inject/Provider", "get", "()Ljava/lang/Object;") => return Some("()TT;"),
        ("jakarta/annotation/Resource", "type", "()Ljava/lang/Class;") => {
            return Some("()Ljava/lang/Class<*>;");
        }
        (
            "jakarta/servlet/annotation/HandlesTypes" | "jakarta/enterprise/inject/Typed",
            "value",
            "()[Ljava/lang/Class;",
        ) => {
            return Some("()[Ljava/lang/Class<*>;");
        }
        ("java/lang/annotation/IncompleteAnnotationException", "<init>", "(Ljava/lang/Class;Ljava/lang/String;)V") => {
            return Some("(Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;Ljava/lang/String;)V");
        }
        ("java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;")
        | ("java/lang/annotation/IncompleteAnnotationException", "annotationType", "()Ljava/lang/Class;")
        | ("java/lang/annotation/Repeatable", "value", "()Ljava/lang/Class;") => {
            return Some("()Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;");
        }
        _ => {}
    }
    super::security_domain::privileged::method_signature(owner, name, descriptor)
        .or_else(|| super::naming::signature(owner, name, descriptor))
        .or_else(|| super::jndidir::signature(owner, name, descriptor))
        .or_else(|| {
            (owner == "java/util/prefs/Preferences"
                && matches!(name, "userNodeForPackage" | "systemNodeForPackage"))
                .then_some("(Ljava/lang/Class<*>;)Ljava/util/prefs/Preferences;")
        })
        .or_else(|| super::beans::signature(owner, name, descriptor))
        .or_else(|| super::language::predicate::signature(owner, name, descriptor))
        .or_else(|| super::sql::jdbc::signature(owner, name, descriptor))
        .or_else(|| super::sql::manager::driver_signature(owner, name, descriptor))
        .or_else(|| super::filesystem::path::signature(owner, name, descriptor))
        .or_else(|| servlet_api::method(owner, name, descriptor)?.signature)
}

pub(crate) fn platform_method_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
    release: u16,
) -> &'static [&'static str] {
    if descriptor == "()Ljava/lang/Object;" && matches!((owner, name),
        ("java/security/cert/Certificate" | "java/security/cert/CertPath", "writeReplace")
        | ("java/security/KeyRep" | "java/security/cert/Certificate$CertificateRep" | "java/security/cert/CertPath$CertPathRep", "readResolve")) {
        return &["java/io/ObjectStreamException"];
    }
    if owner == "java/security/SignedObject" {
        return match name {
            "<init>" => &["java/io/IOException", "java/security/InvalidKeyException", "java/security/SignatureException"],
            "getObject" => &["java/io/IOException", "java/lang/ClassNotFoundException"],
            "verify" => &["java/security/InvalidKeyException", "java/security/SignatureException"],
            _ => &[],
        };
    }
    if owner == "java/nio/channels/Selector" && matches!(name, "select" | "selectNow" | "close" | "open") {
        return &["java/io/IOException"];
    }
    if let Some(class) = super::rest::lookup(owner) {
        return class.find(name, descriptor).map_or(&[], |method| method.exceptions());
    }
    if owner == "java/lang/invoke/StringConcatFactory" && matches!(name, "makeConcat" | "makeConcatWithConstants") {
        return &["java/lang/invoke/StringConcatException"];
    }
    if owner.starts_with("jakarta/xml/bind/annotation/adapters/")
        && matches!(name, "marshal" | "unmarshal")
        && descriptor == "(Ljava/lang/Object;)Ljava/lang/Object;" {
        return &["java/lang/Exception"];
    }
    if owner == "jakarta/activation/DataHandler" && matches!(
        (name, descriptor),
        ("getContent", "()Ljava/lang/Object;") | ("getInputStream", "()Ljava/io/InputStream;")
    ) {
        return &["java/io/IOException"];
    }
    if matches!((owner, name),
        ("jakarta/xml/bind/JAXBContext", "createMarshaller" | "createUnmarshaller" | "newInstance") |
        ("jakarta/xml/bind/JAXBContextFactory", "createContext") |
        ("jakarta/xml/bind/Binder", "updateXML" | "updateJAXB") |
        ("jakarta/xml/bind/util/JAXBSource" | "jakarta/xml/bind/util/JAXBResult", "<init>") |
        ("jakarta/xml/bind/util/JAXBResult" | "jakarta/xml/bind/UnmarshallerHandler", "getResult")) {
        return &["jakarta/xml/bind/JAXBException"];
    }
    if matches!(owner, "jakarta/xml/bind/Binder" | "jakarta/xml/bind/Marshaller" | "jakarta/xml/bind/Unmarshaller"
        | "jakarta/xml/bind/helpers/AbstractMarshallerImpl" | "jakarta/xml/bind/helpers/AbstractUnmarshallerImpl") {
        match name {
            "getJavaEncoding" => return &["java/io/UnsupportedEncodingException"],
            "getProperty" | "setProperty" => return &["jakarta/xml/bind/PropertyException"],
            "marshal" | "unmarshal" | "getNode" | "getXMLReader" | "getEventHandler" | "setEventHandler" =>
                return &["jakarta/xml/bind/JAXBException"],
            _ => {}
        }
    }
    if matches!((owner,name), ("jakarta/xml/bind/SchemaOutputResolver","createOutput") | ("jakarta/xml/bind/JAXBContext","generateSchema")) {
        return &["java/io/IOException"];
    }
    match (owner, name) {
        ("java/lang/constant/DynamicCallSiteDesc", "resolveCallSiteDesc") => return &["java/lang/Throwable"],
        ("jakarta/servlet/jsp/PageContext", "initialize") => return &[
            "java/io/IOException", "java/lang/IllegalStateException", "java/lang/IllegalArgumentException"
        ],
        ("jakarta/servlet/jsp/PageContext", "forward" | "include" | "handlePageException") =>
            return &["jakarta/servlet/ServletException", "java/io/IOException"],
        ("jakarta/servlet/jsp/tagext/JspFragment", "invoke")
        | ("jakarta/servlet/jsp/tagext/SimpleTag" | "jakarta/servlet/jsp/tagext/SimpleTagSupport", "doTag") =>
            return &["jakarta/servlet/jsp/JspException", "java/io/IOException"],
        ("jakarta/servlet/jsp/tagext/Tag" | "jakarta/servlet/jsp/tagext/TagAdapter", "doStartTag" | "doEndTag")
        | ("jakarta/servlet/jsp/tagext/TagSupport" | "jakarta/servlet/jsp/tagext/BodyTagSupport", "doStartTag" | "doEndTag" | "doAfterBody")
        | ("jakarta/servlet/jsp/tagext/BodyTagSupport", "doInitBody")
        | ("jakarta/servlet/jsp/tagext/IterationTag", "doAfterBody")
        | ("jakarta/servlet/jsp/tagext/BodyTag", "doInitBody")
        | ("jakarta/servlet/jsp/tagext/DynamicAttributes", "setDynamicAttribute") =>
            return &["jakarta/servlet/jsp/JspException"],
        ("jakarta/servlet/jsp/tagext/TryCatchFinally", "doCatch") => return &["java/lang/Throwable"],
        _ => {}
    }
    if matches!((owner, name),
        ("jakarta/servlet/jsp/JspWriter", "print" | "println" | "newLine" | "clear" | "clearBuffer" | "flush" | "close")
        | ("jakarta/servlet/jsp/tagext/BodyContent", "flush" | "writeOut")
    ) {
        return &["java/io/IOException"];
    }
    match (owner,name) {
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory" | "javax/xml/crypto/dsig/XMLSignatureFactory", "getInstance") if descriptor.starts_with("(Ljava/lang/String;Ljava/lang/String;") => return &["java/security/NoSuchProviderException"],
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "newKeyValue") | ("javax/xml/crypto/dsig/keyinfo/KeyValue","getPublicKey") => return &["java/security/KeyException"],
        ("javax/xml/crypto/dsig/keyinfo/KeyInfoFactory", "unmarshalKeyInfo") | ("javax/xml/crypto/dsig/keyinfo/KeyInfo","marshal") => return &["javax/xml/crypto/MarshalException"],
        ("javax/xml/crypto/dsig/keyinfo/RetrievalMethod","dereference") => return &["javax/xml/crypto/URIReferenceException"],
        _ => {}
    }
    if owner == "java/util/logging/StreamHandler" && name == "setEncoding" {
        return &["java/io/UnsupportedEncodingException"];
    }
    if owner == "javax/crypto/Cipher" && matches!(name, "getMaxAllowedKeyLength" | "getMaxAllowedParameterSpec") {
        return &["java/security/NoSuchAlgorithmException"];
    }
    if matches!(owner,"javax/crypto/CipherInputStream" | "javax/crypto/CipherOutputStream")
        && matches!(name,"read" | "skip" | "available" | "write" | "flush" | "close") {
        return &["java/io/IOException"];
    }
    if owner == "javax/xml/crypto/dsig/TransformService" {
        return match name {
            "getInstance" if descriptor.starts_with("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;") =>
                &["java/security/NoSuchAlgorithmException", "java/security/NoSuchProviderException"],
            "getInstance" => &["java/security/NoSuchAlgorithmException"],
            "init" => &["java/security/InvalidAlgorithmParameterException"],
            "marshalParams" => &["javax/xml/crypto/MarshalException"],
            _ => &[],
        };
    }
    if owner == "javax/xml/crypto/dsig/Transform" && name == "transform" {
        return &["javax/xml/crypto/dsig/TransformException"];
    }
    if owner == "javax/net/ssl/HttpsURLConnection" && matches!(name, "getServerCertificates" | "getPeerPrincipal") {
        return &["javax/net/ssl/SSLPeerUnverifiedException"];
    }
    if owner == "javax/annotation/processing/Filer" && name != "<init>" {
        return &["java/io/IOException"];
    }
    if matches!(owner, "javax/tools/FileObject" | "javax/tools/JavaFileObject" | "javax/tools/SimpleJavaFileObject")
        && matches!(name, "openInputStream" | "openOutputStream" | "openReader" | "openWriter" | "getCharContent")
    {
        return &["java/io/IOException"];
    }
    if owner == "org/xml/sax/ContentHandler" && name == "declaration" && release >= 14 {
        return &["org/xml/sax/SAXException"];
    }
    if owner == "sun/misc/Unsafe" && name == "allocateInstance" {
        return &["java/lang/InstantiationException"];
    }
    if owner == "sun/misc/Signal" && matches!(name, "handle" | "raise") {
        return &["java/lang/IllegalArgumentException"];
    }
    const IO: &[&str] = &["java/io/IOException"];
    if owner == "java/lang/classfile/ClassFile"
        && descriptor.starts_with("(Ljava/nio/file/Path;")
        && matches!(name, "parse" | "verify" | "buildTo" | "buildModuleTo")
    {
        return IO;
    }
    const INTERRUPTED: &[&str] = &["java/lang/InterruptedException"];
    if let Some(factory) = owner.strip_prefix("javax/rmi/ssl/") {
        return match (factory, name) {
            ("SslRMIClientSocketFactory", "createSocket")
            | ("SslRMIServerSocketFactory", "createServerSocket") => IO,
            ("SslRMIServerSocketFactory", "<init>") if descriptor != "()V" =>
                &["java/lang/IllegalArgumentException"],
            _ => &[],
        };
    }
    if let Some(owner) = owner.strip_prefix("java/rmi/") {
        const REMOTE: &str = "java/rmi/RemoteException";
        const ACCESS: &str = "java/rmi/AccessException";
        return match (owner, name) {
            ("MarshalledObject", "<init>") => IO,
            ("MarshalledObject", "get") => &["java/io/IOException", "java/lang/ClassNotFoundException"],
            ("registry/LocateRegistry", _) => &[REMOTE],
            ("Naming", "unbind") => &[REMOTE, "java/rmi/NotBoundException", "java/net/MalformedURLException"],
            ("Naming", "lookup") => &["java/rmi/NotBoundException", "java/net/MalformedURLException", REMOTE],
            ("Naming", "bind") => &["java/rmi/AlreadyBoundException", "java/net/MalformedURLException", REMOTE],
            ("Naming", "list" | "rebind") => &[REMOTE, "java/net/MalformedURLException"],
            ("registry/Registry", "lookup" | "unbind") =>
                &[REMOTE, "java/rmi/NotBoundException", ACCESS],
            ("registry/Registry", "bind") => &[REMOTE, "java/rmi/AlreadyBoundException", ACCESS],
            ("registry/Registry", "list" | "rebind") => &[REMOTE, ACCESS],
            ("registry/RegistryHandler", "registryStub") => &[REMOTE, "java/rmi/UnknownHostException"],
            ("registry/RegistryHandler", "registryImpl") | ("dgc/DGC", "clean" | "dirty") => &[REMOTE],
            ("server/RemoteObjectInvocationHandler", "invoke") => &["java/lang/Throwable"],
            ("server/UnicastRemoteObject", "<init>" | "exportObject") => &[REMOTE],
            ("server/UnicastRemoteObject", "clone") => &["java/lang/CloneNotSupportedException"],
            ("server/UnicastRemoteObject", "unexportObject") | ("server/RemoteObject", "toStub") => &["java/rmi/NoSuchObjectException"],
            ("server/RMIClassLoader" | "server/RMIClassLoaderSpi", "getClassLoader") =>
                &["java/net/MalformedURLException"],
            ("server/RMIClassLoader", "loadProxyClass") =>
                &["java/lang/ClassNotFoundException", "java/net/MalformedURLException"],
            ("server/RMIClassLoaderSpi", "loadProxyClass")
            | ("server/RMIClassLoader" | "server/RMIClassLoaderSpi" | "server/LoaderHandler", "loadClass") =>
                &["java/net/MalformedURLException", "java/lang/ClassNotFoundException"],
            ("server/ServerRef" | "server/RemoteServer", "getClientHost") => &["java/rmi/server/ServerNotActiveException"],
            ("server/ServerRef", "exportObject") | ("server/RemoteRef", "newCall" | "done") => &[REMOTE],
            ("server/RMISocketFactory", "createSocket" | "createServerSocket" | "setSocketFactory") => IO,
            ("server/RemoteRef", "invoke") | ("server/RemoteCall", "executeCall")
            | ("server/Skeleton", "dispatch") => &["java/lang/Exception"],
            ("server/RemoteCall", "getResultStream") =>
                &["java/io/IOException", "java/io/StreamCorruptedException"],
            ("server/RemoteCall", "getOutputStream" | "releaseOutputStream" | "getInputStream"
                | "releaseInputStream" | "done")
            | ("server/UID" | "server/ObjID", "read" | "write")
            | ("server/RMIClientSocketFactory", "createSocket")
            | ("server/RMIServerSocketFactory", "createServerSocket") => IO,
            _ => &[],
        };
    }
    match (owner,name){
        ("java/lang/Object" | "java/lang/Thread" | "java/lang/Enum", "clone") => return &["java/lang/CloneNotSupportedException"],
        ("javax/security/auth/Refreshable","refresh")=>return &["javax/security/auth/RefreshFailedException"],
        ("javax/security/auth/Subject","doAs"|"doAsPrivileged") if descriptor.contains("PrivilegedExceptionAction")=>return &["java/security/PrivilegedActionException"],
        ("javax/security/auth/Subject","callAs")=>return &["java/util/concurrent/CompletionException"],
        _=>{}
    }
    if let Some(list)=super::sasl::method_exceptions(owner,name){return list;}
    if owner.starts_with("javax/security/auth/login/")||owner.starts_with("javax/security/auth/spi/"){
        return super::login::method_exceptions(owner,name,descriptor);
    }
    if owner.starts_with("javax/security/cert/"){return super::legacycert::method_exceptions(name,descriptor);}
    if let Some(class) = owner.strip_prefix("javax/security/auth/kerberos/") {
        return match (class, name) {
            ("KerberosKey" | "EncryptionKey" | "KerberosTicket", "destroy") =>
                &["javax/security/auth/DestroyFailedException"],
            ("KerberosTicket", "refresh") => &["javax/security/auth/RefreshFailedException"],
            _ => &[],
        };
    }
    if owner.starts_with("java/awt/datatransfer/") {
        return match name {
            "getTransferData" | "getData" | "getReaderForText" => &["java/awt/datatransfer/UnsupportedFlavorException", "java/io/IOException"],
            "decodeDataFlavor" => &["java/lang/ClassNotFoundException"],
            "<init>" if owner.ends_with("/DataFlavor") && descriptor == "(Ljava/lang/String;)V" => &["java/lang/ClassNotFoundException"],
            _ => &[],
        };
    }
    if owner.starts_with("javax/imageio/stream/") { return super::imagestream::method_exceptions(owner,name,descriptor); }
    if owner.starts_with("javax/imageio/metadata/") { return super::imagemeta::method_exceptions(owner,name,descriptor); }
    if owner.starts_with("javax/imageio/") { return super::imagespi::method_exceptions(owner,name,descriptor); }
    if owner.starts_with("javax/accessibility/") { return super::accessibility::method_exceptions(owner,name,descriptor); }
    if owner.starts_with("javax/script/") {
        return super::script::method_exceptions(owner, name, descriptor);
    }
    if owner == "java/net/SocketImpl" && matches!(name, "create" | "connect" | "bind" | "listen"
        | "accept" | "getInputStream" | "getOutputStream" | "available" | "close" | "shutdownInput"
        | "shutdownOutput" | "sendUrgentData" | "setOption" | "getOption") {
        return &["java/io/IOException"];
    }
    if matches!(owner, "java/net/DatagramSocket" | "java/net/MulticastSocket") {
        return match name {
            "<init>" if descriptor == "(Ljava/net/DatagramSocketImpl;)V" => &[],
            "<init>" if owner == "java/net/MulticastSocket" => &["java/io/IOException"],
            "connect" if descriptor == "(Ljava/net/InetAddress;I)V" => &[],
            "<init>" | "bind" | "connect" | "setSoTimeout" | "getSoTimeout" | "setSendBufferSize"
            | "getSendBufferSize" | "setReceiveBufferSize" | "getReceiveBufferSize" | "setReuseAddress"
            | "getReuseAddress" | "setBroadcast" | "getBroadcast" | "setTrafficClass" | "getTrafficClass"
            | "setInterface" | "getInterface" | "setNetworkInterface" | "getNetworkInterface"
            | "setLoopbackMode" | "getLoopbackMode" => &["java/net/SocketException"],
            "send" | "receive" | "joinGroup" | "leaveGroup" | "setTTL" | "getTTL" | "setTimeToLive"
            | "getTimeToLive" | "setOption" | "getOption" | "setDatagramSocketImplFactory" => &["java/io/IOException"],
            _ => &[],
        };
    }
    if owner == "java/net/DatagramSocketImpl" {
        return match name {
            "create" | "bind" | "connect" => &["java/net/SocketException"],
            "send" | "peek" | "peekData" | "receive" | "setTTL" | "getTTL" | "setTimeToLive"
            | "getTimeToLive" | "join" | "leave" | "joinGroup" | "leaveGroup" | "setOption" | "getOption" =>
                &["java/io/IOException"],
            _ => &[],
        };
    }
    if matches!((owner, name), ("java/net/ResponseCache", "get" | "put")
        | ("java/net/CacheResponse", "getHeaders" | "getBody") | ("java/net/CacheRequest", "getBody")) {
        return &["java/io/IOException"];
    }
    if owner == "java/net/SecureCacheResponse" && matches!(name, "getServerCertificateChain" | "getPeerPrincipal") {
        return &["javax/net/ssl/SSLPeerUnverifiedException"];
    }
    if owner == "java/net/SocketOptions" { return &["java/net/SocketException"]; }
    if owner == "java/nio/file/SecureDirectoryStream" && name != "getFileAttributeView" {
        return &["java/io/IOException"];
    }
    if owner == "java/beans/VetoableChangeListenerProxy" && name == "vetoableChange" {
        return &["java/beans/PropertyVetoException"];
    }
    if owner.starts_with("java/beans/beancontext/") || owner.starts_with("java/beans/VetoableChange") {
        return super::beancontext::method_exceptions(owner, name, descriptor);
    }
    if owner.starts_with("javax/sql/rowset/serial/"){return super::rowserial::method_exceptions(owner,name,descriptor);}
    if owner=="javax/sql/rowset/BaseRowSet" || (owner.starts_with("javax/sql/rowset/spi/Sync") && !owner.ends_with("SyncResolver")){
        return super::rowbase::method_exceptions(owner,name,descriptor);
    }
    if (owner=="javax/sql/rowset/RowSetMetaDataImpl" && name!="<init>") || (owner=="javax/sql/rowset/RowSetProvider" && name=="newFactory"){
        return &["java/sql/SQLException"];
    }
    if let Some(class) = owner.strip_prefix("org/ietf/jgss/") {
        return super::jgss::method_exceptions(class, name, descriptor);
    }
    match (owner, name, descriptor) {
        ("javax/xml/xpath/XPath"|"javax/xml/xpath/XPathExpression","compile"|"evaluate"|"evaluateExpression",_)=>return &["javax/xml/xpath/XPathExpressionException"],
        ("javax/xml/xpath/XPathFactory","getFeature"|"setFeature",_)
        | ("javax/xml/xpath/XPathFactory","newInstance",_) if !descriptor.starts_with("()")=>return &["javax/xml/xpath/XPathFactoryConfigurationException"],
        ("javax/xml/xpath/XPathFunction","evaluate",_)=>return &["javax/xml/xpath/XPathFunctionException"],
        ("javax/xml/xpath/XPathNodes","get",_)=>return &["javax/xml/xpath/XPathException"],
        ("java/security/interfaces/DSAKeyPairGenerator", "initialize", _) if release < 20 => {
            return &["java/security/InvalidParameterException"];
        }
        (
            "java/util/concurrent/StructuredTaskScope"
            | "java/util/concurrent/StructuredTaskScope$ShutdownOnSuccess"
            | "java/util/concurrent/StructuredTaskScope$ShutdownOnFailure",
            "join",
            _,
        ) => return INTERRUPTED,
        (
            "java/util/concurrent/StructuredTaskScope"
            | "java/util/concurrent/StructuredTaskScope$ShutdownOnSuccess"
            | "java/util/concurrent/StructuredTaskScope$ShutdownOnFailure",
            "joinUntil",
            _,
        ) => {
            return &[
                "java/lang/InterruptedException",
                "java/util/concurrent/TimeoutException",
            ];
        }
        ("java/util/concurrent/StructuredTaskScope$ShutdownOnSuccess", "result", _)
        | ("java/util/concurrent/StructuredTaskScope$ShutdownOnFailure", "throwIfFailed", _) => {
            return if descriptor.starts_with("()") { &["java/util/concurrent/ExecutionException"] } else { &["java/lang/Throwable"] };
        }
        ("java/util/concurrent/StructuredTaskScope$Joiner", "result", _) => {
            return &["java/lang/Throwable"];
        }
        ("java/lang/ScopedValue", "orElseThrow", _)
        | ("java/lang/ScopedValue$CallableOp", "call", _)
        | (
            "java/lang/ScopedValue$Carrier",
            "call",
            "(Ljava/lang/ScopedValue$CallableOp;)Ljava/lang/Object;",
        ) => return &["java/lang/Throwable"],
        ("java/util/concurrent/Callable", "call", "()Ljava/lang/Object;")
        | ("java/lang/ScopedValue", "callWhere", _)
        | (
            "java/lang/ScopedValue$Carrier",
            "call",
            "(Ljava/util/concurrent/Callable;)Ljava/lang/Object;",
        ) => return &["java/lang/Exception"],
        ("java/util/logging/FileHandler" | "java/util/logging/SocketHandler", "<init>", _) => return &["java/io/IOException"],
        ("java/util/logging/Handler", "setEncoding", "(Ljava/lang/String;)V") => {
            return if release < 25 {
                &[
                    "java/lang/SecurityException",
                    "java/io/UnsupportedEncodingException",
                ]
            } else {
                &["java/io/UnsupportedEncodingException"]
            };
        }
        ("java/util/logging/LogManager", "readConfiguration", "(Ljava/io/InputStream;)V") => {
            return if release < 25 {
                &["java/io/IOException", "java/lang/SecurityException"]
            } else {
                IO
            };
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
        ) => {
            return &[
                "java/lang/ClassNotFoundException",
                "java/lang/IllegalAccessException",
            ];
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "accessClass" | "ensureInitialized",
            "(Ljava/lang/Class;)Ljava/lang/Class;",
        ) => {
            return &["java/lang/IllegalAccessException"];
        }
        ("java/util/logging/LogManager", "reset", "()V") if release < 25 => {
            return &["java/lang/SecurityException"];
        }
        _ => {}
    }
    if matches!(
        (owner, name, descriptor),
        (
            "java/lang/invoke/MethodHandles",
            "privateLookupIn",
            "(Ljava/lang/Class;Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/invoke/MethodHandles$Lookup;",
        ) | (
            "java/lang/invoke/MethodHandles$Lookup",
            "defineClass",
            "([B)Ljava/lang/Class;"
        ) | (
            "java/lang/invoke/MethodHandles$Lookup",
            "defineHiddenClass",
            super::language::lookup::DEFINE_HIDDEN
        ) | (
            "java/lang/invoke/MethodHandles$Lookup",
            "defineHiddenClassWithClassData",
            super::language::lookup::DEFINE_HIDDEN_WITH_DATA
        ) | (
            "java/lang/invoke/MethodHandles",
            "classData",
            super::language::lookup::CLASS_DATA
        ) | (
            "java/lang/invoke/MethodHandles",
            "classDataAt",
            super::language::lookup::CLASS_DATA_AT
        )
    ) {
        return &["java/lang/IllegalAccessException"];
    }
    if name == "decode"
        && matches!(
            (owner, descriptor),
            ("java/lang/Byte", "(Ljava/lang/String;)Ljava/lang/Byte;")
                | ("java/lang/Short", "(Ljava/lang/String;)Ljava/lang/Short;")
                | (
                    "java/lang/Integer",
                    "(Ljava/lang/String;)Ljava/lang/Integer;"
                )
                | ("java/lang/Long", "(Ljava/lang/String;)Ljava/lang/Long;")
        )
    {
        return &["java/lang/NumberFormatException"];
    }
    if owner == super::sam::INVOCATION_HANDLER.name
        && (super::sam::INVOCATION_HANDLER.declares(name, descriptor)
            || super::proxy::defaults::matches(name, descriptor))
    {
        return &["java/lang/Throwable"];
    }
    if owner == super::security_domain::privileged::CHECKED
        && name == "run"
        && descriptor == "()Ljava/lang/Object;"
    {
        return &["java/lang/Exception"];
    }
    if owner == "java/security/AccessController"
        && matches!(name, "doPrivileged" | "doPrivilegedWithCombiner")
        && descriptor.starts_with("(Ljava/security/PrivilegedExceptionAction;")
    {
        return &["java/security/PrivilegedActionException"];
    }
    if let Some(exceptions) =
        super::documents::file_reader::checked_exceptions(owner, name, descriptor)
    {
        return exceptions;
    }
    if let Some(exceptions) = super::documents::object_io_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if owner == Builtin::JarUrlConnection.name()
        && matches!(
            (name, descriptor),
            (CONSTRUCTOR, "(Ljava/net/URL;)V")
                | ("getJarFile", "()Ljava/util/jar/JarFile;")
                | ("getJarEntry", "()Ljava/util/jar/JarEntry;")
                | ("getCertificates", "()[Ljava/security/cert/Certificate;")
                | ("getManifest", "()Ljava/util/jar/Manifest;")
                | (
                    "getMainAttributes" | "getAttributes",
                    "()Ljava/util/jar/Attributes;"
                )
        )
    {
        return IO;
    }
    if owner == Builtin::DataInputStream.name()
        && name != CONSTRUCTOR
        && resource::data_input::Method::find(name, descriptor).is_some()
    {
        return IO;
    }
    if owner == Builtin::DataOutputStream.name()
        && resource::data_output::Method::find(name, descriptor)
            .is_some_and(resource::data_output::Method::throws_io)
    {
        return IO;
    }
    if owner == "java/io/ObjectInputValidation" && name == "validateObject" {
        return &["java/io/InvalidObjectException"];
    }
    if owner == Builtin::ObjectInputStream.name()
        && let Some(method) = resource::object_input::Method::find(name, descriptor)
    {
        return method.checked();
    }
    if owner == Builtin::ObjectOutputStream.name()
        && name != "enableReplaceObject"
        && resource::object_output::Method::find(name, descriptor).is_some()
    {
        return IO;
    }
    if owner == Builtin::InputStream.name()
        && name == "transferTo"
        && descriptor == "(Ljava/io/OutputStream;)J"
    {
        return IO;
    }
    if owner == Builtin::SequenceInputStream.name()
        && resource::sequence::Method::find(name, descriptor)
            .is_some_and(resource::sequence::Method::throws_io)
    {
        return IO;
    }
    if owner == Builtin::PushbackInputStream.name()
        && resource::data_input::pushback::Method::find(name, descriptor)
            .is_some_and(resource::data_input::pushback::Method::throws_io)
    {
        return IO;
    }
    if owner == "java/util/Properties" {
        match (name, descriptor) {
            ("loadFromXML", "(Ljava/io/InputStream;)V") => {
                return &[
                    "java/io/IOException",
                    "java/util/InvalidPropertiesFormatException",
                ];
            }
            (
                "storeToXML",
                "(Ljava/io/OutputStream;Ljava/lang/String;)V"
                | "(Ljava/io/OutputStream;Ljava/lang/String;Ljava/lang/String;)V"
                | "(Ljava/io/OutputStream;Ljava/lang/String;Ljava/nio/charset/Charset;)V",
            ) => return IO,
            _ => (),
        }
    }
    if (owner, name, descriptor) == ("java/net/URI", "parseServerAuthority", "()Ljava/net/URI;") {
        return &["java/net/URISyntaxException"];
    }
    if owner == "java/net/URI"
        && name == CONSTRUCTOR
        && matches!(
            descriptor,
            "(Ljava/lang/String;)V"
                | "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                | "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                | "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                | "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
        )
    {
        return &["java/net/URISyntaxException"];
    }
    match (owner, name, descriptor) {
        (
            "java/net/URL",
            CONSTRUCTOR,
            "(Ljava/lang/String;)V"
            | "(Ljava/net/URL;Ljava/lang/String;)V"
            | "(Ljava/net/URL;Ljava/lang/String;Ljava/net/URLStreamHandler;)V"
            | "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
            | "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;)V"
            | "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;Ljava/net/URLStreamHandler;)V",
        )
        | ("java/net/URL", "of", "(Ljava/net/URI;Ljava/net/URLStreamHandler;)Ljava/net/URL;")
        | ("java/net/URI", "toURL", "()Ljava/net/URL;") => {
            return &["java/net/MalformedURLException"];
        }
        ("java/net/URL", "toURI", "()Ljava/net/URI;") => return &["java/net/URISyntaxException"],
        ("java/net/URL", "openStream", "()Ljava/io/InputStream;")
        | ("java/net/URL", "openConnection", "()Ljava/net/URLConnection;" | "(Ljava/net/Proxy;)Ljava/net/URLConnection;")
        | ("java/net/URLStreamHandler", "openConnection", "(Ljava/net/URL;)Ljava/net/URLConnection;" | "(Ljava/net/URL;Ljava/net/Proxy;)Ljava/net/URLConnection;")
        | ("java/lang/System", "inheritedChannel", "()Ljava/nio/channels/Channel;") => return IO,
        _ => (),
    }
    if matches!(owner,"javax/naming/LinkRef"|"javax/naming/CompoundName"|"javax/naming/CompositeName") { return super::jndiname::method_exceptions(owner,name,descriptor); }
    if owner.starts_with("javax/naming/directory/") || owner.starts_with("javax/naming/ldap/spi/") { return super::jndidir::method_exceptions(owner,name,descriptor); }
    if let Some(exceptions)=super::jndi::checked(owner,name,descriptor){return exceptions;}
    if owner.starts_with("javax/naming/event/"){return super::jndievent::method_exceptions(owner,name,descriptor);}
    if matches!(owner,"javax/naming/ldap/LdapName"|"javax/naming/ldap/Rdn"){return super::jndildap::method_exceptions(owner,name,descriptor);}
    if owner == "java/awt/MediaTracker" && matches!(name,"waitForID"|"waitForAll"){return INTERRUPTED;}
    if owner.starts_with("java/awt/print/"){return super::awtprint::method_exceptions(owner,name,descriptor);}
    if owner.starts_with("javax/print/DocFlavor") || matches!(owner,"javax/print/SimpleDoc"|"javax/print/Doc"){return super::printdoc::method_exceptions(owner,name,descriptor);}
    if owner.starts_with("javax/print/"){return super::printservice::method_exceptions(owner,name,descriptor);}
    if owner=="javax/sound/SoundClip" && name=="createSoundClip" { return &["java/io/IOException"]; }
    if owner.starts_with("javax/sound/sampled/") {return super::sampled::method_exceptions(owner,name,descriptor);}
    if owner.starts_with("jakarta/enterprise/inject/") || owner == "jakarta/enterprise/invoke/Invoker" {
        return super::cdi::spi::method_exceptions(owner, name, descriptor);
    }
    if owner.starts_with("javax/sound/midi/") {return super::midi::method_exceptions(owner,name,descriptor);}
    if let Some(exceptions) = super::naming::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) =
        super::language::management::jmx::checked_exceptions(owner, name, descriptor)
    {
        return exceptions;
    }
    if let Some(exceptions) = super::zip_reader::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) = super::filesystem::path::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) =
        super::writers::file_writer::checked_exceptions(owner, name, descriptor)
    {
        return exceptions;
    }
    if owner == "java/util/prefs/Preferences" && name == "importPreferences" {
        return &["java/io/IOException", "java/util/prefs/InvalidPreferencesFormatException"];
    }
    if matches!(owner, "java/util/prefs/Preferences" | "java/util/prefs/AbstractPreferences" | "unjw/internal/MemoryPreferences")
        && matches!(name, "exportNode" | "exportSubtree") {
        return &["java/io/IOException", "java/util/prefs/BackingStoreException"];
    }
    if matches!(
        owner,
        "java/util/prefs/Preferences" | "java/util/prefs/AbstractPreferences" | "unjw/internal/MemoryPreferences"
    ) && matches!(
        name,
        "clear" | "keys" | "childrenNames" | "nodeExists" | "removeNode" | "flush" | "sync"
            | "keysSpi" | "childrenNamesSpi" | "removeNodeSpi" | "flushSpi" | "syncSpi" | "getChild"
    ) {
        return &["java/util/prefs/BackingStoreException"];
    }
    if let Some(exceptions) = super::transaction::checked_exceptions(owner, name) {
        return exceptions;
    }
    if let Some(exceptions) = super::websocket::checked_exceptions(owner, name, descriptor)
        .or_else(|| super::websocket_server::checked_exceptions(owner, name, descriptor))
    {
        return exceptions;
    }
    if let Some(exceptions) = super::beans::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) = super::sql::jdbc::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) = super::sql::manager::checked_exceptions(owner, name, descriptor) {
        return exceptions;
    }
    if let Some(exceptions) =
        super::concurrent::executor::checked_exceptions(owner, name, descriptor)
    {
        return exceptions;
    }
    if let Some(exceptions) =
        super::concurrent::blocking_queue::checked_exceptions(owner, name, descriptor)
    {
        return exceptions;
    }
    if let Some(method) = servlet_api::method(owner, name, descriptor) {
        return &method.exceptions;
    }
    match (owner, name, descriptor) {
        ("java/lang/Object", "finalize", "()V") => &["java/lang/Throwable"],
        ("java/text/NumberFormat", "parse", "(Ljava/lang/String;)Ljava/lang/Number;")
        | ("java/text/DateFormat", "parse", "(Ljava/lang/String;)Ljava/util/Date;")
        | ("java/text/Format", "parseObject", "(Ljava/lang/String;)Ljava/lang/Object;") => {
            &["java/text/ParseException"]
        }
        ("java/lang/ClassLoader", "definePackage", _) if release == 8 => {
            &["java/lang/IllegalArgumentException"]
        }
        ("java/util/ResourceBundle$Control", "newBundle", _) => &[
            "java/lang/IllegalAccessException",
            "java/lang/InstantiationException",
            "java/io/IOException",
        ],
        ("java/lang/ClassLoader", "defineClass", _) => &["java/lang/ClassFormatError"],
        (
            "java/lang/ClassLoader",
            "findResource",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/URL;",
        ) => IO,
        ("java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;")
        | ("java/lang/Class", "forName", "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;")
        | ("java/lang/ClassLoader", "loadClass", "(Ljava/lang/String;Z)Ljava/lang/Class;")
        | (
            "java/lang/ClassLoader",
            "findSystemClass" | "findClass" | "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
        )
        | ("java/net/URLClassLoader", "findClass", "(Ljava/lang/String;)Ljava/lang/Class;") => {
            &["java/lang/ClassNotFoundException"]
        }
        (
            "java/lang/ClassLoader",
            "findResources" | "getResources" | "getSystemResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
        )
        | (
            "java/net/URLClassLoader",
            "findResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
        )
        | ("java/net/URLClassLoader", "close", "()V") => &["java/io/IOException"],
        ("java/net/HttpURLConnection", "setRequestMethod", "(Ljava/lang/String;)V") => {
            &["java/net/ProtocolException"]
        }
        ("java/net/spi/InetAddressResolver", "lookupByName" | "lookupByAddress", _) => &["java/net/UnknownHostException"],
        ("java/net/HttpURLConnection", "getResponseCode", "()I") => IO,
        ("java/net/HttpURLConnection", "getResponseMessage", "()Ljava/lang/String;") => IO,
        ("java/net/URLConnection" | "java/net/HttpURLConnection", "getPermission", "()Ljava/security/Permission;") => IO,
        ("java/net/URLConnection", "connect", "()V") => IO,
        ("java/net/URLConnection", "getInputStream", "()Ljava/io/InputStream;") => IO,
        ("java/net/URLConnection", "getOutputStream", "()Ljava/io/OutputStream;") => IO,
        (
            "java/net/NetworkInterface",
            "getNetworkInterfaces"
            | "networkInterfaces"
            | "getByName"
            | "getByIndex"
            | "getByInetAddress"
            | "isUp"
            | "isLoopback"
            | "isPointToPoint"
            | "supportsMulticast"
            | "getMTU"
            | "getHardwareAddress",
            _,
        ) => &["java/net/SocketException"],
        ("java/lang/ProcessBuilder", "startPipeline", "(Ljava/util/List;)Ljava/util/List;")
        | ("java/lang/ProcessBuilder", "start", "()Ljava/lang/Process;") => &["java/io/IOException"],
        (
            "java/lang/Runtime",
            "exec",
            "([Ljava/lang/String;)Ljava/lang/Process;"
            | "(Ljava/lang/String;)Ljava/lang/Process;"
            | "([Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;"
            | "(Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;"
            | "([Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;"
            | "(Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;",
        ) => IO,
        (
            "java/lang/Process",
            "waitFor",
            "()I" | "(JLjava/util/concurrent/TimeUnit;)Z" | "(Ljava/time/Duration;)Z",
        ) => &["java/lang/InterruptedException"],
        ("javax/net/ssl/SSLContext", "getDefault", _) => &["java/security/NoSuchAlgorithmException"],
        ("javax/net/ssl/SSLContext", "init", _) => &["java/security/KeyManagementException"],
        (
            "javax/net/ssl/SSLContext" | "javax/net/ssl/KeyManagerFactory" | "javax/net/ssl/TrustManagerFactory",
            "getInstance", descriptor,
        ) => if descriptor.starts_with("(Ljava/lang/String;Ljava/lang/String;)") {
            &["java/security/NoSuchAlgorithmException", "java/security/NoSuchProviderException"]
        } else {
            &["java/security/NoSuchAlgorithmException"]
        },
        (
            "javax/net/ssl/KeyManagerFactory" | "javax/net/ssl/TrustManagerFactory",
            "init",
            "(Ljavax/net/ssl/ManagerFactoryParameters;)V",
        ) => &["java/security/InvalidAlgorithmParameterException"],
        ("javax/net/ssl/KeyManagerFactory", "init", "(Ljava/security/KeyStore;[C)V") => &[
            "java/security/KeyStoreException", "java/security/NoSuchAlgorithmException",
            "java/security/UnrecoverableKeyException",
        ],
        ("javax/net/ssl/TrustManagerFactory", "init", "(Ljava/security/KeyStore;)V") =>
            &["java/security/KeyStoreException"],
        ("java/security/Certificate", "encode" | "decode", _) =>
            &["java/security/KeyException", "java/io/IOException"],
        ("java/security/Identity" | "java/security/IdentityScope" | "java/security/Signer",
            "<init>", "(Ljava/lang/String;Ljava/security/IdentityScope;)V")
        | ("java/security/Identity", "setPublicKey" | "addCertificate" | "removeCertificate", _)
        | ("java/security/IdentityScope", "addIdentity" | "removeIdentity", _) =>
            &["java/security/KeyManagementException"],
        ("java/security/Signer", "setKeyPair", _) =>
            &["java/security/InvalidParameterException", "java/security/KeyException"],
        ("java/security/AuthProvider", "login" | "logout", _) => &["javax/security/auth/login/LoginException"],
        ("java/security/Policy", "getInstance", "(Ljava/lang/String;Ljava/security/Policy$Parameters;Ljava/lang/String;)Ljava/security/Policy;") =>
            &["java/security/NoSuchProviderException", "java/security/NoSuchAlgorithmException"],
        ("java/security/Policy", "getInstance", _) => &["java/security/NoSuchAlgorithmException"],
        ("java/security/SecureRandom", "getInstanceStrong", "()Ljava/security/SecureRandom;") =>
            &["java/security/NoSuchAlgorithmException"],
        (
            "java/security/SecureRandom",
            "getInstance",
            "(Ljava/lang/String;)Ljava/security/SecureRandom;"
            | "(Ljava/lang/String;Ljava/security/SecureRandomParameters;)Ljava/security/SecureRandom;"
            | "(Ljava/lang/String;Ljava/security/SecureRandomParameters;Ljava/security/Provider;)Ljava/security/SecureRandom;"
            | "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/SecureRandom;",
        ) => &["java/security/NoSuchAlgorithmException"],
        (
            "java/security/SecureRandom",
            "getInstance",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/SecureRandom;"
            | "(Ljava/lang/String;Ljava/security/SecureRandomParameters;Ljava/lang/String;)Ljava/security/SecureRandom;",
        ) => &[
            "java/security/NoSuchAlgorithmException",
            "java/security/NoSuchProviderException",
        ],
        (
            "java/security/Provider$Service",
            "newInstance",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
        ) => &["java/security/NoSuchAlgorithmException"],
        ("java/security/SignatureSpi", "engineInitSign" | "engineInitVerify", _) => &["java/security/InvalidKeyException"],
        ("java/security/SignatureSpi", "engineUpdate", "(Ljava/nio/ByteBuffer;)V") => &[],
        ("java/security/SignatureSpi", "engineUpdate" | "engineSign" | "engineVerify", _) => &["java/security/SignatureException"],
        ("java/security/SignatureSpi", "engineSetParameter", "(Ljava/security/spec/AlgorithmParameterSpec;)V") => &["java/security/InvalidAlgorithmParameterException"],
        ("java/security/SignatureSpi", "engineSetParameter" | "engineGetParameter", _) => &["java/security/InvalidParameterException"],
        ("java/security/MessageDigest", "digest", "([BII)I")
        | ("java/security/MessageDigestSpi", "engineDigest", "([BII)I") => {
            &["java/security/DigestException"]
        }
        (
            "java/lang/instrument/Instrumentation" | "unjw/internal/ArchiveInstrumentation",
            "retransformClasses",
            _,
        ) => {
            &["java/lang/instrument/UnmodifiableClassException"]
        }
        (
            "java/lang/instrument/Instrumentation" | "unjw/internal/ArchiveInstrumentation",
            "redefineClasses",
            _,
        ) => &[
            "java/lang/ClassNotFoundException",
            "java/lang/instrument/UnmodifiableClassException",
        ],
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "unreflect"
            | "unreflectSpecial"
            | "unreflectConstructor"
            | "unreflectGetter"
            | "unreflectSetter"
            | "unreflectVarHandle",
            _,
        ) => &["java/lang/IllegalAccessException"],
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findStatic" | "findVirtual" | "findSpecial" | "findConstructor" | "bind",
            _,
        ) => &[
            "java/lang/NoSuchMethodException",
            "java/lang/IllegalAccessException",
        ],
        ("java/lang/invoke/ConstantBootstraps", "explicitCast", _) => {
            &["java/lang/ClassCastException"]
        }
        ("java/lang/invoke/ConstantBootstraps", "invoke", _)
        | ("java/lang/invoke/MethodHandle", "invoke" | "invokeExact" | "invokeWithArguments", _) => {
            &["java/lang/Throwable"]
        }
        (
            "java/lang/instrument/ClassFileTransformer",
            "transform",
            super::language::TRANSFORM_CLASS | super::language::TRANSFORM_MODULE_CLASS,
        ) => &["java/lang/instrument/IllegalClassFormatException"],
        (
            "java/util/concurrent/CountDownLatch",
            "await",
            "()V" | "(JLjava/util/concurrent/TimeUnit;)Z",
        ) => INTERRUPTED,
        ("java/util/concurrent/ArrayBlockingQueue", "put", "(Ljava/lang/Object;)V")
        | ("java/util/concurrent/ArrayBlockingQueue", "take", "()Ljava/lang/Object;")
        | (
            "java/util/concurrent/ArrayBlockingQueue",
            "offer",
            "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z",
        )
        | (
            "java/util/concurrent/ArrayBlockingQueue",
            "poll",
            "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;",
        ) => INTERRUPTED,
        (
            "java/lang/ref/ReferenceQueue",
            "remove",
            "()Ljava/lang/ref/Reference;" | "(J)Ljava/lang/ref/Reference;",
        ) => INTERRUPTED,
        ("java/util/OptionalInt", "orElseThrow", "(Ljava/util/function/Supplier;)I") => {
            &["java/lang/Throwable"]
        }
        (
            "java/lang/invoke/MethodHandles$Lookup",
            "findGetter" | "findSetter" | "findStaticGetter" | "findStaticSetter",
            super::language::method_handle::fields::FIND,
        )
        | (
            "java/lang/invoke/MethodHandles$Lookup",
            "findVarHandle" | "findStaticVarHandle",
            super::language::var_handle::fields::FIND,
        ) => &[
            "java/lang/NoSuchFieldException",
            "java/lang/IllegalAccessException",
        ],
        (
            "java/lang/Class",
            "getMethod" | "getDeclaredMethod",
            "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        )
        | (
            "java/lang/Class",
            "getConstructor" | "getDeclaredConstructor",
            "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
        ) => &["java/lang/NoSuchMethodException"],
        (
            "java/lang/reflect/Method",
            "invoke",
            "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        ) => &[
            "java/lang/IllegalAccessException",
            "java/lang/reflect/InvocationTargetException",
        ],
        (
            "java/lang/reflect/Constructor",
            "newInstance",
            "([Ljava/lang/Object;)Ljava/lang/Object;",
        ) => &[
            "java/lang/InstantiationException",
            "java/lang/IllegalAccessException",
            "java/lang/reflect/InvocationTargetException",
        ],
        (
            "java/lang/Class",
            "getField" | "getDeclaredField",
            "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
        ) => &["java/lang/NoSuchFieldException"],
        ("java/lang/reflect/Field", name, descriptor)
            if descriptor.starts_with("(Ljava/lang/Object;")
                && (name.starts_with("get") || name.starts_with("set")) =>
        {
            &["java/lang/IllegalAccessException"]
        }
        ("java/lang/AutoCloseable", "close", "()V") => &["java/lang/Exception"],
        ("java/nio/channels/FileChannel", "transferFrom" | "transferTo" | "map", _) => IO,
        ("java/io/Closeable", "close", "()V")
        | ("java/io/Flushable", "flush", "()V")
        | ("java/io/ByteArrayInputStream", "transferTo", "(Ljava/io/OutputStream;)J")
        | ("java/io/ByteArrayInputStream" | "java/io/ByteArrayOutputStream", "close", "()V") => IO,
        (
            "java/io/InputStream" | "java/io/FileInputStream" | "java/io/BufferedInputStream",
            name,
            _,
        ) if matches!(
            name,
            "read"
                | "readAllBytes"
                | "readNBytes"
                | "skip"
                | "skipNBytes"
                | "available"
                | "reset"
                | "transferTo"
                | "close"
        ) =>
        {
            IO
        }
        ("java/io/OutputStream$1", "write", _) => IO,
        (
            "java/io/OutputStream"
            | "java/io/FileOutputStream"
            | "java/io/FilterOutputStream"
            | "java/io/BufferedOutputStream",
            "write" | "flush" | "close",
            _,
        ) => IO,
        (
            "java/io/Reader"
            | "java/io/BufferedReader"
            | "java/io/InputStreamReader"
            | "java/io/LineNumberReader",
            "read" | "readLine" | "skip" | "ready" | "reset" | "mark" | "transferTo" | "close"
            | "readAllLines" | "readAllAsString",
            _,
        ) => IO,
        (
            "java/io/FilterReader" | "java/io/PushbackReader",
            "read" | "unread" | "skip" | "ready" | "reset" | "mark" | "close",
            _,
        ) => IO,
        ("java/io/Reader$1", "read" | "skip" | "ready" | "transferTo", _) => IO,
        (
            "java/io/Reader$2",
            "read" | "skip" | "ready" | "mark" | "reset" | "readAllLines" | "readAllAsString",
            _,
        ) => IO,
        (
            "java/io/StringReader" | "java/io/CharArrayReader",
            "read" | "skip" | "ready" | "reset" | "mark",
            _,
        ) => IO,
        ("java/io/InputStreamReader", "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V") => {
            &["java/io/UnsupportedEncodingException"]
        }
        ("java/io/LineNumberInputStream", "read" | "available" | "skip" | "reset", _) => IO,
        ("java/io/StreamTokenizer", "nextToken", "()I") => IO,
        ("java/io/PipedInputStream", "connect" | "read" | "available" | "receive" | "close", _)
        | ("java/io/PipedOutputStream", "connect" | "write" | "flush" | "close", _)
        | (
            "java/io/PipedInputStream",
            "<init>",
            "(Ljava/io/PipedOutputStream;)V" | "(Ljava/io/PipedOutputStream;I)V",
        )
        | ("java/io/PipedOutputStream", "<init>", "(Ljava/io/PipedInputStream;)V")
        | ("java/io/PipedReader", "connect" | "read" | "ready" | "receive" | "close", _)
        | ("java/io/PipedWriter", "connect" | "write" | "flush" | "close", _)
        | (
            "java/io/PipedReader",
            "<init>",
            "(Ljava/io/PipedWriter;)V" | "(Ljava/io/PipedWriter;I)V",
        )
        | ("java/io/PipedWriter", "<init>", "(Ljava/io/PipedReader;)V") => IO,
        (
            "java/io/Writer"
            | "java/io/Writer$1"
            | "java/io/FilterWriter"
            | "java/io/BufferedWriter"
            | "java/io/OutputStreamWriter",
            "write" | "append" | "newLine" | "flush" | "close",
            _,
        ) => IO,
        ("java/io/StringWriter", "close", "()V") => IO,
        ("java/io/CharArrayWriter", "writeTo", "(Ljava/io/Writer;)V")
        | ("java/io/ByteArrayOutputStream", "writeTo", "(Ljava/io/OutputStream;)V") => IO,
        (
            "java/io/StringWriter"
            | "java/io/CharArrayWriter"
            | "java/io/PrintWriter"
            | "java/lang/Appendable",
            "append",
            signature,
        ) if signature.ends_with(")Ljava/io/Writer;")
            || signature.ends_with(")Ljava/lang/Appendable;") =>
        {
            IO
        }
        ("java/io/FileInputStream" | "java/io/FileOutputStream", "<init>", signature)
            if !signature.starts_with("(Ljava/io/FileDescriptor;") =>
        {
            &["java/io/FileNotFoundException"]
        }
        (
            "java/nio/charset/CharsetDecoder",
            "decode",
            "(Ljava/nio/ByteBuffer;)Ljava/nio/CharBuffer;",
        ) => &["java/nio/charset/CharacterCodingException"],
        (
            "java/nio/charset/CharsetEncoder",
            "encode",
            "(Ljava/nio/CharBuffer;)Ljava/nio/ByteBuffer;",
        ) => &["java/nio/charset/CharacterCodingException"],
        ("java/nio/charset/CoderResult", "throwException", "()V") => {
            &["java/nio/charset/CharacterCodingException"]
        }
        (
            "java/security/cert/CertificateFactory",
            "getInstance",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/cert/CertificateFactory;",
        ) => &[
            "java/security/cert/CertificateException",
            "java/security/NoSuchProviderException",
        ],
        (
            "java/security/cert/CertificateFactory",
            "getInstance" | "generateCertificate" | "generateCertificates" | "generateCertPath",
            _,
        ) => &["java/security/cert/CertificateException"],
        ("java/security/cert/CertificateFactory", "generateCRL" | "generateCRLs", _) => {
            &["java/security/cert/CRLException"]
        }
        ("java/security/cert/PolicyQualifierInfo", "<init>", "([B)V") => &["java/io/IOException"],
        (
            "java/security/cert/PKIXParameters",
            "<init>" | "setTrustAnchors",
            "(Ljava/util/Set;)V",
        ) => &["java/security/InvalidAlgorithmParameterException"],
        (
            "java/security/cert/CertPathValidator",
            "getInstance",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/cert/CertPathValidator;",
        ) => &[
            "java/security/NoSuchAlgorithmException",
            "java/security/NoSuchProviderException",
        ],
        ("java/security/cert/CertPathValidator", "getInstance", _) => {
            &["java/security/NoSuchAlgorithmException"]
        }
        ("java/security/cert/CertPathValidator", "validate", _) => &[
            "java/security/cert/CertPathValidatorException",
            "java/security/InvalidAlgorithmParameterException",
        ],
        (
            "java/security/cert/CertStore",
            "getInstance",
            "(Ljava/lang/String;Ljava/security/cert/CertStoreParameters;Ljava/lang/String;)Ljava/security/cert/CertStore;",
        ) => &[
            "java/security/InvalidAlgorithmParameterException",
            "java/security/NoSuchAlgorithmException",
            "java/security/NoSuchProviderException",
        ],
        (
            "java/security/cert/CertStore",
            "getInstance",
            "(Ljava/lang/String;Ljava/security/cert/CertStoreParameters;)Ljava/security/cert/CertStore;",
        ) => &[
            "java/security/InvalidAlgorithmParameterException",
            "java/security/NoSuchAlgorithmException",
        ],
        ("java/security/cert/CertStore", "getInstance", _) => &[
            "java/security/NoSuchAlgorithmException",
            "java/security/InvalidAlgorithmParameterException",
        ],
        ("java/security/cert/CertStore", "getCertificates" | "getCRLs", _)
        | (
            "java/security/cert/CertStoreSpi"
            | "sun/security/provider/certpath/CollectionCertStore",
            "engineGetCertificates" | "engineGetCRLs",
            _,
        ) => &["java/security/cert/CertStoreException"],
        (
            "java/security/cert/CertStoreSpi"
            | "sun/security/provider/certpath/CollectionCertStore",
            "<init>",
            _,
        ) => &["java/security/InvalidAlgorithmParameterException"],
        ("java/security/cert/PKIXParameters", "<init>", "(Ljava/security/KeyStore;)V") => &[
            "java/security/KeyStoreException",
            "java/security/InvalidAlgorithmParameterException",
        ],
        (
            "java/security/KeyStore",
            "getInstance",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyStore;",
        ) => &[
            "java/security/KeyStoreException",
            "java/security/NoSuchProviderException",
        ],
        (
            "java/security/KeyStore",
            "getInstance",
            "(Ljava/lang/String;)Ljava/security/KeyStore;"
            | "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyStore;",
        ) => &["java/security/KeyStoreException"],
        ("java/security/KeyStoreSpi", "engineGetKey", _) => &[
            "java/security/NoSuchAlgorithmException", "java/security/UnrecoverableKeyException",
        ],
        ("java/security/KeyStoreSpi", "engineStore" | "engineLoad", _) => &[
            "java/io/IOException", "java/security/NoSuchAlgorithmException", "java/security/cert/CertificateException",
        ],
        ("java/security/KeyStoreSpi", "engineGetEntry", _) => &[
            "java/security/KeyStoreException", "java/security/NoSuchAlgorithmException", "java/security/UnrecoverableEntryException",
        ],
        ("java/security/KeyStoreSpi", "engineSetEntry" | "engineSetKeyEntry" | "engineSetCertificateEntry" | "engineDeleteEntry", _) => &["java/security/KeyStoreException"],
        ("java/security/KeyStoreSpi", "engineProbe", _) => &["java/io/IOException"],
        ("java/security/KeyStore", "aliases", "()Ljava/util/Enumeration;") => {
            &["java/security/KeyStoreException"]
        }
        (
            "javax/security/auth/Destroyable" | "java/security/KeyStore$PasswordProtection",
            "destroy",
            "()V",
        ) => &["javax/security/auth/DestroyFailedException"],
        (
            "java/security/cert/X509Certificate" | "unjw/internal/OpenSslCertificate",
            "checkValidity",
            _,
        ) => &[
            "java/security/cert/CertificateExpiredException",
            "java/security/cert/CertificateNotYetValidException",
        ],
        (
            "java/security/cert/X509Certificate" | "unjw/internal/OpenSslCertificate",
            "getTBSCertificate",
            _,
        ) => &["java/security/cert/CertificateEncodingException"],
        (
            "java/security/cert/X509Certificate" | "unjw/internal/OpenSslCertificate",
            "getSubjectAlternativeNames" | "getIssuerAlternativeNames",
            "()Ljava/util/Collection;",
        ) => &["java/security/cert/CertificateParsingException"],
        (
            "java/security/cert/Certificate" | "unjw/internal/OpenSslCertificate",
            "verify",
            "(Ljava/security/PublicKey;)V",
        ) => &[
            "java/security/cert/CertificateException",
            "java/security/NoSuchAlgorithmException",
            "java/security/InvalidKeyException",
            "java/security/NoSuchProviderException",
            "java/security/SignatureException",
        ],
        (
            "java/security/cert/CertPath" | "sun/security/provider/certpath/X509CertPath",
            "getEncoded",
            _,
        ) => &["java/security/cert/CertificateEncodingException"],
        ("java/security/KeyStore", "store", "(Ljava/io/OutputStream;[C)V") => &[
            "java/security/KeyStoreException",
            "java/io/IOException",
            "java/security/NoSuchAlgorithmException",
            "java/security/cert/CertificateException",
        ],
        (
            "java/security/KeyStore",
            "setKeyEntry",
            "(Ljava/lang/String;Ljava/security/Key;[C[Ljava/security/cert/Certificate;)V",
        ) => &["java/security/KeyStoreException"],
        ("java/net/http/HttpClient", "awaitTermination", "(Ljava/time/Duration;)Z")
            if release >= 21 =>
        {
            INTERRUPTED
        }
        ("java/net/http/HttpClient", "send", _) => {
            &["java/io/IOException", "java/lang/InterruptedException"]
        }
        ("javax/net/ssl/SSLEngine", "wrap" | "unwrap", _) => &["javax/net/ssl/SSLException"],
        ("java/io/File", "toURL", "()Ljava/net/URL;") => &["java/net/MalformedURLException"],
        ("java/io/File", "createTempFile" | "getCanonicalPath" | "getCanonicalFile", _) => IO,
        ("java/net/InetAddress", "isReachable", _) => IO,
        ("java/net/Inet6Address", "getByAddress", _) => &["java/net/UnknownHostException"],
        ("java/net/Socket", "<init>", "(Ljava/lang/String;IZ)V" | "(Ljava/net/InetAddress;IZ)V") => IO,
        ("java/net/Socket", "<init>", "(Ljava/net/SocketImpl;)V") => &["java/net/SocketException"],
        ("javax/net/SocketFactory", "createSocket", desc) if desc.starts_with("(Ljava/lang/String;") =>
            &["java/io/IOException", "java/net/UnknownHostException"],
        ("javax/net/SocketFactory", "createSocket", _)
        | ("javax/net/ServerSocketFactory", "createServerSocket", _) => IO,
        ("java/net/Socket", "setSocketImplFactory", _)
        | ("java/net/ServerSocket", "setSocketFactory" | "implAccept", _)
        | ("java/net/Socket", "sendUrgentData", "(I)V") => IO,
        ("java/net/Socket", "bind", "(Ljava/net/SocketAddress;)V")
        | ("java/net/Socket" | "java/net/ServerSocket", "getOption" | "setOption", _) => IO,
        (
            "java/net/Socket" | "java/net/ServerSocket",
            "setTrafficClass"
            | "getTrafficClass"
            | "setReceiveBufferSize"
            | "getReceiveBufferSize"
            | "setSendBufferSize"
            | "getSendBufferSize"
            | "setKeepAlive"
            | "getKeepAlive"
            | "setReuseAddress"
            | "getReuseAddress"
            | "setTcpNoDelay"
            | "getTcpNoDelay"
            | "setOOBInline"
            | "getOOBInline"
            | "setSoLinger"
            | "getSoLinger",
            _,
        ) => &["java/net/SocketException"],
        (
            "java/net/URLDecoder",
            "decode",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        )
        | (
            "java/net/URLEncoder",
            "encode",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        ) => &["java/io/UnsupportedEncodingException"],
        (
            "java/net/http/HttpRequest$BodyPublishers",
            "ofFile",
            "(Ljava/nio/file/Path;)Ljava/net/http/HttpRequest$BodyPublisher;",
        ) => &["java/io/FileNotFoundException"],
        ("java/util/concurrent/locks/StampedLock", "readLockInterruptibly" | "writeLockInterruptibly", "()J")
        | ("java/util/concurrent/locks/StampedLock", "tryReadLock" | "tryWriteLock", "(JLjava/util/concurrent/TimeUnit;)J")
        | ("java/util/concurrent/TransferQueue", "transfer", _)
        | ("java/util/concurrent/TransferQueue", "tryTransfer", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z")
        | ("java/util/concurrent/CompletionService" | "java/util/concurrent/ExecutorCompletionService", "take", _)
        | ("java/util/concurrent/CompletionService" | "java/util/concurrent/ExecutorCompletionService", "poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/Future;")
        | ("java/lang/Object", "wait", _)
        | ("java/lang/Thread", "sleep" | "join", _)
        | (
            "java/util/concurrent/locks/Lock"
            | "java/util/concurrent/locks/ReentrantLock"
            | "java/util/concurrent/locks/ReentrantReadWriteLock$ReadLock"
            | "java/util/concurrent/locks/ReentrantReadWriteLock$WriteLock",
            "lockInterruptibly" | "tryLock",
            "()V" | "(JLjava/util/concurrent/TimeUnit;)Z",
        )
        | (
            "java/util/concurrent/locks/Condition"
            | "java/util/concurrent/locks/AbstractQueuedSynchronizer$ConditionObject"
            | "java/util/concurrent/locks/AbstractQueuedLongSynchronizer$ConditionObject",
            "await" | "awaitNanos" | "awaitUntil",
            _,
        )
        | (
            "java/util/concurrent/locks/AbstractQueuedSynchronizer" | "java/util/concurrent/locks/AbstractQueuedLongSynchronizer",
            "acquireInterruptibly"
            | "acquireSharedInterruptibly"
            | "tryAcquireNanos"
            | "tryAcquireSharedNanos",
            _,
        )
        | ("java/util/concurrent/Semaphore", "acquire", "()V" | "(I)V")
        | (
            "java/util/concurrent/Semaphore",
            "tryAcquire",
            "(JLjava/util/concurrent/TimeUnit;)Z" | "(IJLjava/util/concurrent/TimeUnit;)Z",
        )
        | ("java/util/concurrent/TimeUnit", "timedWait" | "timedJoin" | "sleep", _) => INTERRUPTED,
        ("java/security/Guard" | "java/security/Permission", "checkGuard", _) => {
            &["java/lang/SecurityException"]
        }
        (
            "java/security/AccessController" | "java/security/AccessControlContext",
            "checkPermission",
            _,
        ) => &["java/security/AccessControlException"],
        _ => &[],
    }
}

pub(super) fn application_class(builtin: Builtin) -> bool {
    let name = builtin.name();
    name.starts_with("jakarta/")
}

/// Derive both classfile and binary spellings from the runtime type table.
/// Exact matches matter for mixed namespaces such as javax.annotation.
pub(crate) fn runtime_jakarta_alias(name: &str) -> bool {
    use std::{collections::HashSet, sync::LazyLock};

    static LEGACY: LazyLock<HashSet<String>> = LazyLock::new(|| {
        let mut names = HashSet::new();
        for suffix in Builtin::all().filter_map(|ty| ty.name().strip_prefix("jakarta/")) {
            let legacy = format!("javax/{suffix}");
            let package = super::classes::package(&legacy);
            if [11, 17, 21, 25]
                .iter()
                .any(|&release| super::platform::module_of(release, package).is_some())
            {
                continue;
            }
            names.insert(legacy.replace('/', "."));
            names.insert(legacy);
        }
        names
    });
    LEGACY.contains(name)
}

/// A release-specific name lookup need not construct all of the members.
pub(crate) struct PlatformType {
    builtin: Builtin,
    pub module: &'static str,
    pub release: u16,
}

impl PlatformType {
    pub fn name(&self) -> &'static str {
        self.builtin.name()
    }

    pub fn application(&self) -> bool {
        application_class(self.builtin)
    }

    pub fn declaration(&self) -> PlatformClass {
        declaration(self.builtin, self.module, self.release)
    }
}

pub(crate) fn platform_types(release: u16) -> impl Iterator<Item = PlatformType> {
    Builtin::all().filter_map(move |builtin| {
        let module = platform_module(builtin, release)?;
        Some(PlatformType {
            builtin,
            module,
            release,
        })
    })
}

#[cfg(test)]
pub(crate) fn platform_classes(release: u16) -> impl Iterator<Item = PlatformClass> {
    platform_types(release).map(|ty| ty.declaration())
}

pub(crate) fn platform_resource_names(
    release: u16,
) -> impl Iterator<Item = (&'static str, &'static str)> {
    Builtin::all()
        .filter_map(move |builtin| Some((platform_module(builtin, release)?, builtin.name())))
}

pub(crate) fn platform_class_names(
    release: u16,
    module: &str,
) -> impl Iterator<Item = &'static str> {
    Builtin::all()
        .filter(move |&builtin| platform_module(builtin, release) == Some(module))
        .map(Builtin::name)
}

pub(in crate::wasm) fn runtime_class_exists(release: u16, otel: bool, name: &str) -> bool {
    Builtin::provided(name, release, otel).is_some()
}

pub(crate) fn platform_class_exists(release: u16, name: &str) -> bool {
    Builtin::by_name(name)
        .is_some_and(|ty| !application_class(ty) && platform_module(ty, release).is_some())
}

/// Resolve a platform parameter type without assuming its defining module.
pub(in crate::wasm) fn platform_class_by_name(release: u16, name: &str) -> Option<PlatformClass> {
    let builtin = Builtin::by_name(name)?;
    let module = platform_module(builtin, release)?;
    Some(declaration(builtin, module, release))
}

pub(crate) fn platform_class(release: u16, module: &str, name: &str) -> Option<PlatformClass> {
    let builtin = Builtin::all().find(|builtin| builtin.name() == name)?;
    let owner = platform_module(builtin, release).filter(|&owner| owner == module)?;
    Some(declaration(builtin, owner, release))
}

fn platform_module(builtin: Builtin, release: u16) -> Option<&'static str> {
    if !builtin.available(release) {
        return None;
    }
    if application_class(builtin) {
        return Some("");
    }
    let name = builtin.name();
    if release == 8 {
        if matches!(builtin, Builtin::Unsupported(_)) || name.starts_with("com/sun/nio/file/") { return Some(""); }
        let standard = [
            "java/",
            "javax/",
            "org/ietf/jgss/",
            "org/w3c/dom/",
            "org/xml/sax/",
        ];
        return standard
            .iter()
            .any(|prefix| name.starts_with(prefix))
            .then_some("");
    }
    super::platform::module_of(release, super::classes::package(name)).map(|module| module.name)
}

fn declaration(builtin: Builtin, module: &'static str, release: u16) -> PlatformClass {
    let name = builtin.name();
    let application = application_class(builtin);
    let access = access(builtin, release);
    let parent = (access & INTERFACE == 0)
        .then(|| builtin.parent().map(Builtin::name))
        .flatten();
    let mut methods = members(builtin, MemberKind::Constructor, release);
    methods.extend(members(builtin, MemberKind::Method, release));
    methods
        .sort_unstable_by(|a, b| (&a.1.name, &a.1.descriptor).cmp(&(&b.1.name, &b.1.descriptor)));
    methods.dedup_by(|a, b| a.1 == b.1);
    let annotations = match builtin {
        Builtin::Annotation(class) => platform_annotations(class, release).unwrap_or_default(),
        _ => Vec::new(),
    };
    let annotation_defaults = if access & ANNOTATION != 0 {
        methods
            .iter()
            .filter_map(|(_, method)| {
                platform_default(builtin, &method.name).map(|value| (method.name.clone(), value))
            })
            .collect()
    } else {
        BTreeMap::new()
    };
    let constants = literal::compile_time(name, release);
    PlatformClass {
        name,
        module,
        application,
        access,
        parent,
        interfaces: interfaces(builtin, release)
            .into_iter()
            .map(Builtin::name)
            .collect(),
        fields: members(builtin, MemberKind::Field, release)
            .into_iter()
            .map(|(access, reference)| {
                let constant = constants
                    .iter()
                    .find(|field| {
                        reference.name == field.name && reference.descriptor == field.descriptor
                    })
                    .map(|field| field.value.clone());
                PlatformField {
                    access,
                    reference,
                    constant,
                }
            })
            .collect(),
        methods,
        annotations,
        annotation_defaults,
    }
}

pub(super) fn access(builtin: Builtin, release: u16) -> u16 {
    if builtin == Builtin::FormatError(crate::wasm::archive_runtime::formatter::Error::ArgumentIndex) {
        return FINAL;
    }
    if builtin == Builtin::ZipReader(super::zip_reader::Class::Crc32c) {
        return PUBLIC | FINAL;
    }
    if builtin == Builtin::ZipReader(super::zip_reader::Class::Constants) {
        return ABSTRACT | INTERFACE;
    }
    if matches!(
        builtin,
        Builtin::ScopeFailed
            | Builtin::ScopeTimeout
            | Builtin::StructureViolation
            | Builtin::WrongThread
    ) {
        return PUBLIC | FINAL;
    }
    if builtin == Builtin::FactoryUrlClassLoader {
        return FINAL;
    }
    if let Builtin::Serialization(class) = builtin {
        return class.access();
    }
    if let Builtin::Process(class) = builtin {
        return class.access();
    }
    if builtin == Builtin::IoException(exceptions::io::Class::ObjectStream) {
        return PUBLIC | ABSTRACT;
    }
    if builtin == Builtin::IoException(exceptions::io::Class::OptionalData) {
        return PUBLIC | FINAL;
    }
    if matches!(builtin, Builtin::UrlDecoder | Builtin::UrlEncoder) {
        return PUBLIC | if release >= 25 { FINAL } else { 0 };
    }
    if builtin == Builtin::DefaultFileNameMap {
        return 0;
    }
    if matches!(builtin, Builtin::UrlStreamHandler | Builtin::ContentHandler) {
        return PUBLIC | ABSTRACT;
    }
    if matches!(
        builtin,
        Builtin::UrlStreamHandlerFactory | Builtin::ContentHandlerFactory | Builtin::FileNameMap
    ) {
        return PUBLIC | ABSTRACT | INTERFACE;
    }
    if let Builtin::Compiler(class) = builtin {
        return class.access()
            | if class == super::compiler::Class::Modifier && release < 17 {
                FINAL
            } else {
                0
            };
    }
    if let Builtin::Annotation(class) = builtin {
        return class.access();
    }
    if matches!(
        builtin,
        Builtin::ReflectArray | Builtin::Instant | Builtin::Period
    ) {
        return PUBLIC | FINAL;
    }
    if builtin == Builtin::Language(super::language::Class::ReflectModifier) {
        return if release >= 25 {
            PUBLIC | FINAL
        } else {
            PUBLIC
        };
    }
    if let Builtin::Reference(class) = builtin {
        return class.access();
    }
    if let Builtin::Calendar(class) = builtin {
        return class.access();
    }
    if let Builtin::ClassFileApi(class) = builtin {
        return class.access();
    }
    if let Builtin::LegacyTimeZone(class) = builtin {
        return class.access();
    }
    if let Builtin::LocalDate(class) = builtin {
        return class.access();
    }
    if matches!(builtin, Builtin::LocalTime | Builtin::LocalDateTime) {
        return PUBLIC | FINAL;
    }
    if matches!(builtin, Builtin::ChronoField | Builtin::ChronoUnit) {
        return PUBLIC | FINAL | ENUM;
    }
    if matches!(builtin, Builtin::IsoDateUnit | Builtin::JulianField | Builtin::IsoField) {
        return FINAL | ENUM;
    }
    if matches!(
        builtin,
        Builtin::ValueRange | Builtin::WeekFields | Builtin::IsoFields | Builtin::JulianFields
    ) {
        return PUBLIC | FINAL;
    }
    if builtin == Builtin::TemporalAdjusters {
        return PUBLIC | FINAL;
    }
    if builtin == Builtin::TemporalAdjusterValue {
        return FINAL | SYNTHETIC;
    }
    if builtin == Builtin::ChronoLocalDateTime {
        return PUBLIC | ABSTRACT | INTERFACE;
    }
    if let Builtin::ZonedDateTime(class) = builtin {
        return class.access();
    }
    if let Builtin::Text(class) = builtin {
        return class.access();
    }
    if let Builtin::Formatter(class) = builtin {
        return class.access();
    }
    if let Builtin::Writer(class) = builtin {
        if class == super::writers::Class::Console && release < 21 {
            return PUBLIC | FINAL;
        }
        return class.access();
    }
    if let Builtin::Concurrent(class) = builtin {
        if class == concurrent::Class::Scope && release == 21 {
            return PUBLIC;
        }
        return class.access()
            | if class == concurrent::Class::Executors && release >= 25 {
                FINAL
            } else {
                0
            };
    }
    if let Builtin::Collections(class) = builtin {
        return class.access();
    }
    if let Builtin::Streams(class) = builtin {
        return class.access();
    }
    if let Builtin::Base64(class) = builtin {
        return class.access();
    }
    if let Builtin::Naming(class) = builtin {
        return class.access();
    }
    if let Builtin::Unsupported(class) = builtin {
        return class.access();
    }
    if let Builtin::Prefs(class) = builtin {
        return class.access();
    }
    if let Builtin::Beans(class) = builtin {
        return class.access();
    }
    if let Builtin::Sql(class) = builtin {
        return class.access();
    }
    if let Some(access) = builtin.standard_access() { return access; }
    if let Builtin::Rest(class) = builtin { return class.access(); }
    if let Builtin::WebSocket(class) = builtin { return class.access(); }
    if let Builtin::WebSocketServer(class) = builtin { return class.access(); }
    if let Builtin::Jaxb(class) = builtin { return class.access(); }
    if let Builtin::BeanValidation(class) = builtin { return class.access(); }
    if let Builtin::Foreign(class) = builtin {
        return class.access();
    }
    if let Builtin::Desktop(class) = builtin {
        return class.access();
    }
    if let Builtin::Services(class) = builtin {
        return class.access();
    }
    if let Builtin::Http(class) = builtin {
        // The facade returned by HttpClient.newHttpClient was package-private in 11.
        if class == super::http::Class::ClientImpl && release == 11 {
            return FINAL;
        }
        return class.access();
    }
    if let Builtin::Servlet(class) = builtin {
        return class.access();
    }
    if let Builtin::Nio(class) = builtin {
        return class.access();
    }
    if let Builtin::NioPath(class) = builtin {
        return class.access();
    }
    if let Builtin::CommandLine(class) = builtin {
        return class.access();
    }
    if let Builtin::Crypto(class) = builtin {
        return class.access();
    }
    if let Builtin::Document(class) = builtin {
        return class.access();
    }
    if let Builtin::ThreadLocal(class) = builtin {
        return class.flags();
    }
    if let Builtin::ThreadBuilder(class) = builtin {
        return class.flags();
    }
    if builtin.is_interface() {
        return PUBLIC | ABSTRACT | INTERFACE;
    }
    match builtin {
        Builtin::Language(super::language::Class::LambdaProxyHandler | super::language::Class::MethodHandleProxyHandler | super::language::Class::HandleInfoImpl) => return FINAL,
        Builtin::AbstractStringBuilder => return ABSTRACT,
        Builtin::SecurityDomain(class) => return class.access(),
        Builtin::Logging(class) => return class.flags(),
        Builtin::Language(super::language::Class::LayerController | super::language::Class::UnicodeBlock) => return PUBLIC | STATIC | FINAL,
        Builtin::Language(super::language::Class::ComposedModuleFinder | super::language::Class::PathModuleFinder) => return FINAL,
        Builtin::Language(super::language::Class::CharacterSubset) => return PUBLIC | STATIC,
        Builtin::SystemLogging(class) => return class.access(),
        Builtin::NullInputStream | Builtin::NullOutputStream => return 0,
        Builtin::DecodedInput => return FINAL,
        Builtin::ThreadState => return PUBLIC | FINAL | ENUM,
        Builtin::Language(
            super::language::Class::Walker
            | super::language::Class::ScopedValue
            | super::language::Class::ScopedCarrier
            | super::language::Class::HexFormat,
        ) => return PUBLIC | FINAL,
        Builtin::Language(
            super::language::Class::KeyComparator
            | super::language::Class::ChainedComparator
            | super::language::Class::NullComparator
            | super::language::Class::FunctionAdapter(_)
            | super::language::Class::PredicateAdapter(_),
        ) => return FINAL,
        super::language::comparator::order::NATURAL => return FINAL | ENUM,
        super::language::comparator::order::ASCII_INSENSITIVE => return PUBLIC,
        Builtin::Language(super::language::Class::OrderComparator(_)) => return 0,
        Builtin::Language(super::language::Class::Management(class)) => return class.flags(),
        Builtin::Language(super::language::Class::EnvironmentMap) => return FINAL,
        super::language::instrumentation::IMPLEMENTATION => return FINAL,
        Builtin::Language(
            super::language::Class::FrameImpl
            | super::language::Class::ArchiveModuleReader
            | super::language::Class::SystemModuleFinder,
        ) => return FINAL,
        Builtin::Language(super::language::Class::MethodHandlesLookup | super::language::Class::VarHandleDesc) => {
            return PUBLIC | STATIC | FINAL;
        }
        Builtin::Language(
            super::language::Class::MethodHandles | super::language::Class::LambdaMetafactory | super::language::Class::MethodHandleProxies | super::language::Class::ConstantBootstraps,
        ) => return PUBLIC | FINAL,
        Builtin::Language(
            super::language::Class::MethodHandle
            | super::language::Class::VarHandle
            | super::language::Class::CallSite,
        ) => return PUBLIC | ABSTRACT,
        Builtin::Language(
            super::language::Class::AdaptedVarHandle
            | super::language::Class::ArrayVarHandle
            | super::language::Class::ByteBufferVarHandle
            | super::language::Class::ByteArrayVarHandle
            | super::language::Class::FieldVarHandle | super::language::Class::SegmentVarHandle,
        ) => return FINAL,
        Builtin::Language(
            super::language::Class::ModuleDirective(_) | super::language::Class::ModuleVersion,
        ) => {
            return PUBLIC | STATIC | FINAL;
        }
        Builtin::Language(
            super::language::Class::ModuleModifier(_)
            | super::language::Class::WalkerOption
            | super::language::Class::UnicodeScript
            | super::language::Class::VarHandleAccessMode
            | super::language::Class::LookupClassOption,
        ) => {
            return PUBLIC | STATIC | FINAL | ENUM;
        }
        Builtin::Language(super::language::Class::Access(_)) => return PUBLIC | FINAL | ENUM,
        Builtin::String
        | Builtin::StackTraceElement
        | Builtin::StringBuilder
        | Builtin::StringBuffer
        | Builtin::StringJoiner
        | Builtin::System
        | Builtin::StandardIo
        | Builtin::Class
        | Builtin::Url
        | Builtin::Method
        | Builtin::MatchException
        | Builtin::ReflectConstructor
        | Builtin::ReflectParameter
        | Builtin::Field
        | Builtin::RecordComponent
        | Builtin::Wrapper(_)
        | Builtin::Language(
            super::language::Class::AccessController
            | super::language::Class::ClassDefinition
            | super::language::Class::MethodType
            | super::language::Class::Math
            | super::language::Class::StrictMath
            | super::language::Class::StringConcatFactory
            | super::language::Class::ObjectMethods
            | super::language::Class::SwitchBootstraps
            | super::language::Class::ExactConversionsSupport
            | super::language::Class::Package
            | super::language::Class::Module
            | super::language::Class::ModuleLayer
            | super::language::Class::Configuration
            | super::language::Class::ResolvedModule
            | super::language::Class::ModuleReferenceImpl
            | super::language::Class::ModuleBuilder
            | super::language::Class::ModuleDescriptor
            | super::language::Class::RuntimeVersion,
        )
        | Builtin::ArchiveClassLoader
        | Builtin::LayerClassLoader
        | Builtin::BootClassLoader
        | Builtin::UrlLoaderResources
        | Builtin::ArchiveInputStream => return PUBLIC | FINAL,
        Builtin::OutputStream
        | Builtin::InputStream
        | Builtin::UrlConnection
        | Builtin::JarUrlConnection
        | Builtin::HttpUrlConnection
        | Builtin::ClassLoader
        | Builtin::Number
        | Builtin::Executable
        | Builtin::VirtualMachineError
        | Builtin::Record
        | Builtin::Language(super::language::Class::ClassValue)
        | Builtin::Language(super::language::Class::ModuleReference)
        | Builtin::Enum => {
            return PUBLIC | ABSTRACT;
        }
        _ => {}
    }
    PUBLIC
}

pub(super) fn reflected_class_modifiers(builtin: Builtin, release: u16) -> u16 {
    let flags = access(builtin, release);
    if builtin == Builtin::Concurrent(concurrent::Class::DefaultThreadFactory) {
        return flags | PRIVATE | STATIC;
    }
    let name = builtin.name();
    if name.contains('$') && flags & (INTERFACE | ENUM) != 0
        || matches!(
            name,
            "java/lang/Enum$EnumDesc"
                | "java/util/concurrent/StructuredTaskScope$TimeoutException"
                | "java/util/concurrent/StructuredTaskScope$FailedException"
                | "java/lang/ScopedValue$Carrier"
                | "java/lang/Runtime$Version"
                | "java/net/http/HttpRequest$BodyPublishers"
                | "jdk/internal/net/http/RequestPublishers$ByteArrayPublisher"
                | "jdk/internal/net/http/RequestPublishers$StringPublisher"
                | "jdk/internal/net/http/RequestPublishers$EmptyPublisher"
                | "java/net/http/HttpResponse$BodyHandlers"
                | "java/net/http/HttpResponse$BodySubscribers"
                | "java/text/AttributedCharacterIterator$Attribute"
                | "java/text/Format$Field"
                | "java/text/MessageFormat$Field"
                | "java/text/NumberFormat$Field"
                | "java/util/AbstractMap$SimpleEntry"
                | "java/util/AbstractMap$SimpleImmutableEntry"
        )
    {
        flags | STATIC
    } else {
        flags
    }
}

pub(super) fn interfaces(builtin: Builtin, release: u16) -> Vec<Builtin> {
    use super::language::Class::CharSequence;
    let mut result = match builtin {
        Builtin::Process(super::process::Class::ExitWaiter) => vec![Builtin::Sam(super::sam::RUNNABLE)],
        Builtin::Process(super::process::Class::Native) => vec![Builtin::Process(super::process::Class::Handle)],
        Builtin::Process(super::process::Class::Snapshot) => vec![Builtin::Process(super::process::Class::Info)],
        Builtin::Process(super::process::Class::Handle) => vec![Builtin::Sam(super::sam::COMPARABLE)],
        Builtin::DefaultFileNameMap => vec![Builtin::FileNameMap],
        Builtin::UrlClassLoader => vec![Builtin::Closeable],
        Builtin::UrlLoaderResources => vec![Builtin::Collections(collections::Class::Enumeration)],
        Builtin::Language(super::language::Class::ModuleReader) => {
            vec![Builtin::Closeable]
        }
        Builtin::Language(super::language::Class::ComposedModuleFinder | super::language::Class::PathModuleFinder | super::language::Class::SystemModuleFinder) => {
            vec![Builtin::Language(super::language::Class::ModuleFinder)]
        }
        Builtin::Language(super::language::Class::FrameImpl) => {
            vec![Builtin::Language(super::language::Class::StackFrame)]
        }
        Builtin::Language(super::language::Class::ArchiveModuleReader) => {
            vec![Builtin::Language(super::language::Class::ModuleReader)]
        }
        super::language::instrumentation::IMPLEMENTATION => {
            vec![super::language::instrumentation::INTERFACE]
        }
        Builtin::Language(
            super::language::Class::ModuleDescriptor
            | super::language::Class::ModuleDirective(_)
            | super::language::Class::ModuleVersion
            | super::language::Class::RuntimeVersion,
        ) => {
            vec![Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::Annotation(class) => class.interfaces().into_iter().collect(),
        Builtin::Generic(class) => class.interfaces(),
        Builtin::Class => vec![
            Builtin::Serializable,
            Builtin::Annotation(super::annotation::Class::GenericDeclaration),
            Builtin::Generic(super::reflection::generic::types::Class::Type),
        ],
        Builtin::Language(super::language::Class::LambdaProxyHandler | super::language::Class::MethodHandleProxyHandler) => vec![super::proxy::HANDLER],
        Builtin::Language(super::language::Class::HandleInfoImpl) => {
            vec![Builtin::Language(super::language::Class::MethodHandleInfo)]
        }
        Builtin::Language(super::language::Class::MethodType) => vec![Builtin::Serializable],
        Builtin::Language(super::language::Class::Management(class)) => class.interfaces().to_vec(),
        Builtin::Language(
            super::language::Class::TemplateImpl | super::language::Class::SimpleTemplate,
        ) => vec![Builtin::Language(super::language::Class::Template)],
        Builtin::Language(super::language::Class::FormatProcessor) => vec![
            Builtin::Language(super::language::Class::TemplateProcessor),
            Builtin::Language(super::language::Class::TemplateLinkage),
        ],
        Builtin::Language(super::language::Class::TemplateProcessorImpl) => {
            vec![Builtin::Language(super::language::Class::TemplateProcessor)]
        }
        Builtin::ReflectParameter
        | Builtin::AccessibleObject
        | Builtin::RecordComponent
        | Builtin::Language(super::language::Class::Package | super::language::Class::Module) => {
            vec![Builtin::Annotation(
                super::annotation::Class::AnnotatedElement,
            )]
        }
        Builtin::Executable => vec![
            Builtin::ReflectMember,
            Builtin::Annotation(super::annotation::Class::GenericDeclaration),
        ],
        Builtin::Field => vec![Builtin::ReflectMember],
        Builtin::Collections(class) => class.interfaces(release).to_vec(),
        Builtin::Streams(class) => class.interfaces(),
        Builtin::Document(super::documents::Class::Charset) => {
            vec![Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::Naming(class) => class.interfaces().to_vec(),
        Builtin::Unsupported(super::unsupported::Class::SignalTask) => vec![Builtin::Sam(super::sam::RUNNABLE)],
        Builtin::Unsupported(super::unsupported::Class::NativeHandler) => vec![Builtin::Unsupported(super::unsupported::Class::Handler)],
        Builtin::Prefs(class) => class.interfaces().to_vec(),
        Builtin::Beans(class) => class.interfaces().to_vec(),
        Builtin::Sql(class) => class.interfaces(),
        builtin if builtin.is_standard_package() => builtin.standard_interfaces().unwrap(),
        Builtin::Rest(class) => class.interfaces(),
        Builtin::WebSocket(class) => class.interfaces(),
        Builtin::WebSocketServer(class) => class.interfaces(),
        Builtin::Jaxb(class) => class.interfaces(),
        Builtin::BeanValidation(class) => class.interfaces(),
        Builtin::Foreign(class) => class.interfaces().to_vec(),
        Builtin::Desktop(class) => class.interfaces().to_vec(),
        Builtin::ZipReader(super::zip_reader::Class::Manifest) => vec![Builtin::Cloneable],
        Builtin::ZipReader(super::zip_reader::Class::Entry) => vec![
            Builtin::ZipReader(super::zip_reader::Class::Constants),
            Builtin::Cloneable,
        ],
        Builtin::ZipReader(super::zip_reader::Class::Attributes) => {
            vec![
                Builtin::Collections(collections::Class::Map),
                Builtin::Cloneable,
            ]
        }
        Builtin::ZipReader(super::zip_reader::Class::File) => vec![
            Builtin::ZipReader(super::zip_reader::Class::Constants),
            Builtin::Closeable,
        ],
        Builtin::ZipReader(
            super::zip_reader::Class::Input | super::zip_reader::Class::ArchiveOutput,
        ) => vec![Builtin::ZipReader(super::zip_reader::Class::Constants)],
        Builtin::ZipReader(
            super::zip_reader::Class::Crc
            | super::zip_reader::Class::Crc32c
            | super::zip_reader::Class::Adler,
        ) => {
            vec![Builtin::ZipReader(super::zip_reader::Class::Checksum)]
        }
        Builtin::ZipReader(
            super::zip_reader::Class::FileEntries | super::zip_reader::Class::JarEntries,
        ) => {
            vec![
                Builtin::Collections(collections::Class::Enumeration),
                Builtin::Collections(collections::Class::Iterator),
            ]
        }
        Builtin::ZipReader(super::zip_reader::Class::VersionedEntries) => {
            vec![Builtin::Collections(collections::Class::Iterator)]
        }
        Builtin::ZipReader(
            super::zip_reader::Class::Inflater | super::zip_reader::Class::Deflater,
        ) if release >= 25 => vec![Builtin::AutoCloseable],
        Builtin::Nio(super::nio::Class::CharBuffer) => vec![
            Builtin::Language(CharSequence),
            Builtin::Sam(super::sam::COMPARABLE),
            Builtin::Writer(super::writers::Class::Appendable),
            Builtin::Nio(super::nio::Class::Readable),
        ],
        Builtin::Nio(
            super::nio::Class::ByteBuffer
            | super::nio::Class::ShortBuffer
            | super::nio::Class::FloatBuffer
            | super::nio::Class::DoubleBuffer
            | super::nio::Class::IntBuffer
            | super::nio::Class::LongBuffer,
        ) => {
            vec![Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::PrintStream => {
            vec![Builtin::Writer(super::writers::Class::Appendable)]
        }
        Builtin::Services(class) => vec![class.interface()],
        Builtin::NioPath(class) => class.interfaces().to_vec(),
        Builtin::File => vec![Builtin::Serializable, Builtin::Sam(super::sam::COMPARABLE)],
        Builtin::String => vec![
            Builtin::Serializable,
            Builtin::Language(CharSequence),
            Builtin::Sam(super::sam::COMPARABLE),
        ],
        Builtin::SecurityDomain(class) => class.interfaces().to_vec(),
        Builtin::Date | Builtin::Calendar(super::calendar::Class::Calendar) => vec![
            Builtin::Cloneable,
            Builtin::Serializable,
            Builtin::Sam(super::sam::COMPARABLE),
        ],
        Builtin::LocalDate(class) => class.interfaces(),
        Builtin::ChronoField | Builtin::ComputedWeekField | Builtin::JulianField | Builtin::IsoField => {
            vec![Builtin::Temporal(super::temporal::Class::Field)]
        }
        Builtin::ChronoUnit | Builtin::IsoDateUnit => {
            vec![Builtin::Temporal(super::temporal::Class::Unit)]
        }
        Builtin::ValueRange | Builtin::WeekFields => vec![Builtin::Serializable],
        Builtin::TemporalAdjusterValue => vec![Builtin::Temporal(super::temporal::Class::Adjuster)],
        Builtin::SystemLogging(class) => class.interfaces(),
        Builtin::LocalDateTime => vec![Builtin::ChronoLocalDateTime, Builtin::Serializable],
        Builtin::ChronoLocalDateTime => vec![
            Builtin::Temporal(super::temporal::Class::Temporal),
            Builtin::Temporal(super::temporal::Class::Adjuster),
            Builtin::Sam(super::sam::COMPARABLE),
        ],
        Builtin::ClassFileApi(class) => class.interfaces(),
        Builtin::ZonedDateTime(class) => class.interfaces(release),
        Builtin::LegacyTimeZone(super::legacy_time_zone::Class::Zone) => {
            vec![Builtin::Serializable, Builtin::Cloneable]
        }
        Builtin::AbstractStringBuilder => vec![
            Builtin::Language(CharSequence),
            Builtin::Writer(super::writers::Class::Appendable),
        ],
        Builtin::Formatter(super::formatter::Class::Formatter) => {
            vec![Builtin::Closeable, Builtin::Flushable]
        }
        Builtin::Text(
            super::text::Class::Format
            | super::text::Class::DecimalSymbols
            | super::text::Class::DateSymbols,
        ) => {
            vec![Builtin::Serializable, Builtin::Cloneable]
        }
        Builtin::Text(super::text::Class::Collator) => {
            let comparator = super::sam::Sam::by_name("java/util/Comparator").unwrap();
            vec![Builtin::Cloneable, Builtin::Sam(comparator)]
        }
        Builtin::Text(super::text::Class::CollationKey) => {
            vec![Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::Text(super::text::Class::CharacterAttribute) => {
            vec![Builtin::Serializable]
        }
        Builtin::Text(
            super::text::Class::BreakIterator | super::text::Class::CharacterIterator,
        ) => {
            vec![Builtin::Cloneable]
        }
        Builtin::Text(super::text::Class::AttributeCursor | super::text::Class::StringCursor) => {
            vec![Builtin::Text(super::text::Class::AttributedIterator)]
        }
        Builtin::Text(
            super::text::Class::AttributedIterator
            | super::text::Class::StringCharacterIterator
            | super::text::Class::CharArrayIterator
            | super::text::Class::SafeCharacterIterator,
        ) => {
            vec![Builtin::Text(super::text::Class::CharacterIterator)]
        }
        Builtin::Text(
            super::text::Class::RegexMatcher | super::text::Class::ImmutableMatchResult,
        ) => {
            vec![Builtin::Text(super::text::Class::MatchResult)]
        }
        Builtin::Text(super::text::Class::RegexIterator) => {
            vec![Builtin::Collections(collections::Class::Iterator)]
        }
        Builtin::Text(super::text::Class::RegexPredicate) => {
            vec![Builtin::Sam(
                Sam::by_name("java/util/function/Predicate").unwrap(),
            )]
        }
        Builtin::Text(super::text::Class::RegexPattern) => {
            vec![Builtin::Serializable]
        }
        Builtin::Throwable
        | Builtin::LoggingLevel
        | Builtin::Logging(super::logging::jul::Class::LogRecord)
        | Builtin::StackTraceElement
        | Builtin::Url
        | Builtin::Number => {
            vec![Builtin::Serializable]
        }
        Builtin::StringBuilder | Builtin::StringBuffer => {
            let mut interfaces = vec![Builtin::Serializable];
            if release >= 11 {
                interfaces.push(Builtin::Sam(super::sam::COMPARABLE));
            }
            interfaces.push(Builtin::Language(CharSequence));
            interfaces
        }
        Builtin::Enum => vec![Builtin::Sam(super::sam::COMPARABLE), Builtin::Serializable],
        Builtin::Wrapper(super::boxing::Primitive::Boolean | super::boxing::Primitive::Char) => {
            vec![Builtin::Serializable, Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::Wrapper(primitive) if primitive.number() => {
            vec![Builtin::Sam(super::sam::COMPARABLE)]
        }
        Builtin::Thread => vec![Builtin::Sam(super::sam::RUNNABLE)],
        Builtin::ThreadGroup => vec![Builtin::Sam(super::sam::UNCAUGHT_EXCEPTION_HANDLER)],
        Builtin::ThreadBuilder(class) => class.interfaces().to_vec(),
        Builtin::Proxy => vec![Builtin::Serializable],
        Builtin::Compiler(class) => class.interfaces().to_vec(),
        Builtin::Language(
            super::language::Class::KeyComparator
            | super::language::Class::ChainedComparator
            | super::language::Class::NullComparator,
        ) => {
            vec![Builtin::Sam(super::sam::COMPARATOR), Builtin::Serializable]
        }
        super::language::comparator::order::NATURAL => {
            vec![Builtin::Sam(super::sam::COMPARATOR)]
        }
        super::language::comparator::order::ASCII_INSENSITIVE => {
            vec![Builtin::Sam(super::sam::COMPARATOR)]
        }
        Builtin::Language(super::language::Class::OrderComparator(_)) => {
            vec![Builtin::Sam(super::sam::COMPARATOR), Builtin::Serializable]
        }
        Builtin::Language(super::language::Class::FunctionAdapter(kind)) => {
            vec![Builtin::Sam(kind.sam())]
        }
        Builtin::Language(super::language::Class::PredicateAdapter(kind)) => {
            vec![Builtin::Sam(kind.sam())]
        }
        Builtin::InputStream => vec![Builtin::Closeable],
        Builtin::DataInputStream => vec![resource::data_input::DATA_INPUT],
        Builtin::DataOutputStream => vec![resource::data_output::DATA_OUTPUT],
        Builtin::ObjectInputStream => vec![resource::object_input::OBJECT_INPUT, Builtin::Serialization(resource::serialization::Class::Constants)],
        Builtin::ObjectOutputStream => vec![resource::object_output::OBJECT_OUTPUT, Builtin::Serialization(resource::serialization::Class::Constants)],
        Builtin::Serialization(class) => class.interfaces().to_vec(),
        Builtin::OutputStream => vec![Builtin::Closeable, Builtin::Flushable],
        Builtin::Closeable => vec![Builtin::AutoCloseable],
        Builtin::Sam(sam) => sam
            .parent
            .and_then(Sam::by_name)
            .map(Builtin::Sam)
            .into_iter()
            .collect(),
        Builtin::Instant | Builtin::LocalTime => vec![
            Builtin::Temporal(super::temporal::Class::Temporal),
            Builtin::Temporal(super::temporal::Class::Adjuster),
            Builtin::Sam(super::sam::COMPARABLE),
            Builtin::Serializable,
        ],
        Builtin::Temporal(super::temporal::Class::Temporal) => {
            vec![Builtin::Temporal(super::temporal::Class::Accessor)]
        }
        Builtin::Temporal(super::temporal::Class::ChronoPeriod) => {
            vec![Builtin::Temporal(super::temporal::Class::Amount)]
        }
        Builtin::Period => vec![
            Builtin::Temporal(super::temporal::Class::ChronoPeriod),
            Builtin::Serializable,
        ],
        Builtin::Http(class) => class.interfaces(release).to_vec(),
        Builtin::Servlet(class) => class.interfaces().to_vec(),
        Builtin::Crypto(class) => class.interfaces(release).to_vec(),
        Builtin::Document(class @ super::documents::Class::ElementImpl) if release == 8 => class
            .interfaces()
            .iter()
            .copied()
            .filter(|interface| interface.since() <= release)
            .collect(),
        Builtin::Document(class) => class.interfaces().to_vec(),
        Builtin::Writer(class) => class.interfaces().to_vec(),
        Builtin::Concurrent(concurrent::Class::ExecutorService) if release >= 19 => {
            vec![Builtin::Sam(super::sam::EXECUTOR), Builtin::AutoCloseable]
        }
        concurrent::thread_pool::FORK_POOL if release >= 25 => {
            vec![concurrent::thread_pool::builtin(
                concurrent::thread_pool::Kind::ScheduledService,
            )]
        }
        Builtin::Concurrent(class) => class.interfaces().to_vec(),
        Builtin::Reference(class) => class.interfaces().to_vec(),
        _ => Vec::new(),
    };
    if release >= 12 {
        use super::boxing::Primitive::*;
        use super::class_file::Class::{Constable, ConstantDesc, OfField, OfMethod};
        use super::language::Class::{MethodHandle, MethodType, VarHandle};
        match builtin {
            Builtin::String | Builtin::Wrapper(Int | Long | Float | Double) => {
                result.extend([
                    Builtin::ClassFileApi(Constable),
                    Builtin::ClassFileApi(ConstantDesc),
                ]);
            }
            Builtin::Class => result.extend([
                Builtin::ClassFileApi(OfField),
                Builtin::ClassFileApi(Constable),
            ]),
            Builtin::Language(MethodType) => {
                result.insert(0, Builtin::ClassFileApi(Constable));
                result.insert(1, Builtin::ClassFileApi(OfMethod));
            }
            Builtin::Enum => result.insert(0, Builtin::ClassFileApi(Constable)),
            Builtin::Wrapper(Boolean | Char | Short | Byte)
            | Builtin::Language(MethodHandle | VarHandle) => {
                result.push(Builtin::ClassFileApi(Constable));
            }
            _ => {}
        }
    }
    result
}

/// A static import needs a name and access check, not method descriptors
/// or invocation adapters. Static interface methods are not inherited.
pub fn declares_importable_static(owner: &str, name: &str, release: u16) -> bool {
    let Some(ty) = Builtin::by_name(owner) else {
        return false;
    };
    let matches = |(flags, member): (u16, MethodRef)| {
        flags & (PUBLIC | STATIC) == PUBLIC | STATIC && member.name == name
    };
    members(ty, MemberKind::Field, release).into_iter().any(matches)
        || (!ty.is_interface() && members(ty, MemberKind::Method, release).into_iter().any(matches))
}

pub(super) fn members(builtin: Builtin, kind: MemberKind, release: u16) -> Vec<(u16, MethodRef)> {
    if kind == MemberKind::Field {
        let instance_fields = match builtin {
            super::class_file::handles::KIND => &[
                (2, PUBLIC | FINAL, "refKind", "I"),
                (3, PUBLIC | FINAL, "isInterface", "Z"),
            ][..],
            Builtin::Rest(class) if class.name() == "jakarta/ws/rs/core/AbstractMultivaluedMap" =>
                &[(0, PROTECTED | FINAL, "store", "Ljava/util/Map;")][..],
            Builtin::Compiler(class) => class.instance_fields(),
            Builtin::Naming(class) => class.instance_fields(),
            Builtin::Prefs(class) => class.instance_fields(),
            Builtin::Crypto(class) => class.socket_impl_fields(),
            Builtin::Transaction(super::transaction::Class::SystemException | super::transaction::Class::XAException) =>
                &[(super::transaction::ERROR_CODE, PUBLIC, "errorCode", "I")][..],
            Builtin::Beans(class) => class.instance_fields(),
            Builtin::Renderable(class) => class.instance_fields(),
            Builtin::Sql(class) => class.instance_fields(),
            Builtin::Language(super::language::Class::Management(class)) => class.instance_fields(),
            _ => &[],
        };
        let instance_fields = instance_fields
            .iter()
            .map(|&(_, access, name, descriptor)| {
                (
                    access,
                    FieldRef {
                        class: builtin.name().into(),
                        name: name.into(),
                        descriptor: descriptor.into(),
                    },
                )
            });
        let enum_names = enums::constants(builtin, release).unwrap_or_default();
        let object_fields = object_constants(builtin, release)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, &name)| {
                // Enum aliases (for example AclEntryPermission.ADD_FILE) are
                // ordinary static fields following the actual constants.
                let flag = if enum_names.get(index) == Some(&name) { ENUM } else { 0 };
                (
                    object_constant_access(builtin) | flag,
                    FieldRef {
                        class: builtin.name().into(),
                        name: name.into(),
                        descriptor: object_descriptor(builtin, name),
                    },
                )
            });
        let properties_fields = [(
            collections::map::defaults_field_access(release),
            "defaults",
            "Ljava/util/Properties;",
        )];
        let declared: &[(u16, &str, &str)] = match builtin {
            Builtin::Calendar(super::calendar::Class::Calendar) => super::calendar::PROTECTED_FIELDS,
            Builtin::Collections(collections::Class::Properties) => &properties_fields,
            Builtin::CdiSpi(super::cdi::spi::Class::CDI) => super::cdi::spi::providers::FIELDS,
            Builtin::System => &[
                (PUBLIC | STATIC | FINAL, "in", "Ljava/io/InputStream;"),
                (PUBLIC | STATIC | FINAL, "out", "Ljava/io/PrintStream;"),
                (PUBLIC | STATIC | FINAL, "err", "Ljava/io/PrintStream;"),
            ],
            Builtin::Wrapper(_) => &[(PUBLIC | STATIC | FINAL, "TYPE", "Ljava/lang/Class;")],
            Builtin::Instant => &[
                (PRIVATE | FINAL, "seconds", "J"),
                (PRIVATE | FINAL, "nanos", "I"),
            ],
            Builtin::Period => &[
                (PRIVATE | FINAL, "years", "I"),
                (PRIVATE | FINAL, "months", "I"),
                (PRIVATE | FINAL, "days", "I"),
            ],
            Builtin::DateTimeParseException => &[
                (PRIVATE | FINAL, "parsedString", "Ljava/lang/String;"),
                (PRIVATE | FINAL, "errorIndex", "I"),
            ],
            Builtin::Collections(collections::Class::IllformedLocaleException) => {
                &[(PRIVATE, "_errIdx", "I")]
            }
            Builtin::Collections(collections::Class::AbstractList) => &[(
                PROTECTED | crate::java::classfile::TRANSIENT,
                "modCount",
                "I",
            )],
            Builtin::MissingResourceException => &[
                (PRIVATE, "className", "Ljava/lang/String;"),
                (PRIVATE, "key", "Ljava/lang/String;"),
            ],
            Builtin::Proxy => &[(PROTECTED, "h", "Ljava/lang/reflect/InvocationHandler;")],
            Builtin::FilterOutputStream => &[(PROTECTED, "out", "Ljava/io/OutputStream;")],
            Builtin::BufferedOutputStream
            | Builtin::Document(super::documents::Class::ByteArrayOutput) => {
                &[(PROTECTED, "buf", "[B"), (PROTECTED, "count", "I")]
            }
            Builtin::Jaxb(super::jaxb::Class::JAXBElement) => super::jaxb::ELEMENT_FIELDS,
            Builtin::Servlet(class) if !jstl_fields(class).is_empty() => jstl_fields(class),
            Builtin::Servlet(super::servlet::Class::TagLibraryInfo) => TAG_LIBRARY_FIELDS,
            Builtin::Servlet(super::servlet::Class::TagSupport) => &[
                (PROTECTED, "id", "Ljava/lang/String;"),
                (PROTECTED | crate::java::classfile::TRANSIENT, "pageContext", "Ljakarta/servlet/jsp/PageContext;"),
            ],
            Builtin::Servlet(super::servlet::Class::BodyTagSupport) => &[
                (PROTECTED | crate::java::classfile::TRANSIENT, "bodyContent", "Ljakarta/servlet/jsp/tagext/BodyContent;"),
            ],
            Builtin::Servlet(super::servlet::Class::JspWriter) => &[
                (PROTECTED, "bufferSize", "I"),
                (PROTECTED, "autoFlush", "Z"),
            ],
            Builtin::Writer(super::writers::Class::Writer) => {
                &[(PROTECTED, "lock", "Ljava/lang/Object;")]
            }
            Builtin::Writer(
                super::writers::Class::FilterWriter | super::writers::Class::PrintWriter,
            ) => &[(PROTECTED, "out", "Ljava/io/Writer;")],
            Builtin::Writer(super::writers::Class::CharArrayWriter) => {
                &[(PROTECTED, "buf", "[C"), (PROTECTED, "count", "I")]
            }
            Builtin::Document(super::documents::Class::StringBufferInputStream) => &[
                (PROTECTED, "buffer", "Ljava/lang/String;"),
                (PROTECTED, "pos", "I"),
                (PROTECTED, "count", "I"),
            ],
            Builtin::Document(super::documents::Class::PipedInputStream) => &[
                (PROTECTED, "buffer", "[B"),
                (PROTECTED, "in", "I"),
                (PROTECTED, "out", "I"),
            ],
            Builtin::Document(super::documents::Class::FilterReader) => {
                &[(PROTECTED, "in", "Ljava/io/Reader;")]
            }
            Builtin::Document(super::documents::Class::CharacterReader) => &[
                (PROTECTED, "lock", "Ljava/lang/Object;"),
                (PRIVATE, "skipBuffer", "[C"),
            ],
            Builtin::Document(super::documents::Class::XmlStreamError) => &[
                (PROTECTED, "location", "Ljavax/xml/stream/Location;"),
                (PROTECTED, "nested", "Ljava/lang/Throwable;"),
            ],
            Builtin::Document(super::documents::Class::StreamTokenizer) => &[
                (PUBLIC, "ttype", "I"),
                (PUBLIC, "nval", "D"),
                (PUBLIC, "sval", "Ljava/lang/String;"),
            ],
            Builtin::DataOutputStream => &[(PROTECTED, "written", "I")],
            Builtin::Text(super::text::Class::DateFormat) => {
                &[(PROTECTED, "calendar", "Ljava/util/Calendar;"),
                  (PROTECTED, "numberFormat", "Ljava/text/NumberFormat;")]
            }
            Builtin::ZipReader(super::zip_reader::Class::Attributes) => {
                &[(PROTECTED, "map", "Ljava/util/Map;")]
            }
            Builtin::ImageSpi(class) => class.instance_fields(),
            Builtin::ImageMeta(class) => class.instance_fields(),
            Builtin::ImageStream(class) => class.instance_fields(),
            Builtin::JndiEvent(class) => class.instance_fields(),
            Builtin::JndiName(super::jndiname::Class::ResolveResult)=>super::jndi::RESOLVE_FIELDS,
            Builtin::Jndi(super::jndi::Class::Basic)=>super::jndi::CONTROL_FIELDS,
            Builtin::Midi(class) => class.instance_fields(),
            Builtin::Sampled(class) => class.instance_fields(),
            Builtin::JndiDir(class) => class.instance_fields(),
            Builtin::JndiName(super::jndiname::Class::CompoundName) => &[(PROTECTED|0x80,"mySyntax","Ljava/util/Properties;")],
            Builtin::Jndi(super::jndi::Class::Initial) => super::jndi::FIELDS,
            Builtin::Accessibility(class) => class.instance_fields(),
            Builtin::Script(class) => class.instance_fields(),
            Builtin::BeanContext(class) => class.instance_fields(),
            Builtin::RowBase(super::rowbase::Class::Base)=>&[
                (PROTECTED,"binaryStream","Ljava/io/InputStream;"),
                (PROTECTED,"unicodeStream","Ljava/io/InputStream;"),
                (PROTECTED,"asciiStream","Ljava/io/InputStream;"),
                (PROTECTED,"charStream","Ljava/io/Reader;"),
            ],
            Builtin::ZipReader(super::zip_reader::Class::DeflaterInput) => &[
                (PROTECTED | FINAL, "def", "Ljava/util/zip/Deflater;"),
                (PROTECTED | FINAL, "buf", "[B"),
            ],
            Builtin::ZipReader(super::zip_reader::Class::InflaterOutput) => &[
                (PROTECTED | FINAL, "inf", "Ljava/util/zip/Inflater;"),
                (PROTECTED | FINAL, "buf", "[B"),
            ],
            Builtin::ZipReader(super::zip_reader::Class::Deflating) => &[
                (PROTECTED, "def", "Ljava/util/zip/Deflater;"),
                (PROTECTED, "buf", "[B"),
            ],
            Builtin::ZipReader(super::zip_reader::Class::Inflating) => &[
                (PROTECTED, "inf", "Ljava/util/zip/Inflater;"),
                (PROTECTED, "buf", "[B"),
                (PROTECTED, "len", "I"),
            ],
            Builtin::ZipReader(super::zip_reader::Class::GzipOutput) => {
                &[(PROTECTED, "crc", "Ljava/util/zip/CRC32;")]
            }
            Builtin::ZipReader(super::zip_reader::Class::GzipInput) => &[
                (PROTECTED, "crc", "Ljava/util/zip/CRC32;"),
                (PROTECTED, "eos", "Z"),
            ],
            Builtin::Crypto(super::crypto::Class::InterruptedIo) => &[(PUBLIC, "bytesTransferred", "I")],
            Builtin::Crypto(super::crypto::Class::SealedObject) => &[(PROTECTED, "encodedParams", "[B")],
            Builtin::IoException(exceptions::io::Class::InvalidClass) => &[(PUBLIC, "classname", "Ljava/lang/String;")],
            Builtin::IoException(exceptions::io::Class::WriteAborted) => &[(PUBLIC, "detail", "Ljava/lang/Exception;")],
            Builtin::IoException(exceptions::io::Class::OptionalData) => {
                &[(PUBLIC, "length", "I"), (PUBLIC, "eof", "Z")]
            }
            Builtin::FilterInputStream => &[(
                PROTECTED | crate::java::classfile::VOLATILE,
                "in",
                "Ljava/io/InputStream;",
            )],
            Builtin::SequenceInputStream if release >= 21 => &[
                (PRIVATE | FINAL, "e", "Ljava/util/Enumeration;"),
                (PRIVATE, "in", "Ljava/io/InputStream;"),
            ],
            Builtin::SequenceInputStream => &[
                (0, "e", "Ljava/util/Enumeration;"),
                (0, "in", "Ljava/io/InputStream;"),
            ],
            Builtin::BufferedInputStream => &[
                (PROTECTED | VOLATILE, "buf", "[B"),
                (PROTECTED, "count", "I"),
                (PROTECTED, "pos", "I"),
                (PROTECTED, "markpos", "I"),
                (PROTECTED, "marklimit", "I"),
            ],
            Builtin::Document(super::documents::Class::CharArrayReader) => &[
                (PROTECTED, "buf", "[C"),
                (PROTECTED, "pos", "I"),
                (PROTECTED, "markedPos", "I"),
                (PROTECTED, "count", "I"),
            ],
            Builtin::ByteArrayInputStream => &[
                (PROTECTED, "buf", "[B"),
                (PROTECTED, "pos", "I"),
                (PROTECTED, "mark", "I"),
                (PROTECTED, "count", "I"),
            ],
            Builtin::PushbackInputStream => &[(PROTECTED, "buf", "[B"), (PROTECTED, "pos", "I")],
            Builtin::Concurrent(concurrent::Class::AtomicInteger) => {
                &[(PRIVATE | VOLATILE, "value", "I")]
            }
            Builtin::Concurrent(concurrent::Class::AtomicLong) => {
                &[(PRIVATE | VOLATILE, "value", "J")]
            }
            Builtin::Concurrent(concurrent::Class::AtomicIntegerArray) => {
                &[(PRIVATE | FINAL, "array", "[I")]
            }
            Builtin::Concurrent(concurrent::Class::AtomicLongArray) => {
                &[(PRIVATE | FINAL, "array", "[J")]
            }
            Builtin::Concurrent(concurrent::Class::AtomicReferenceArray) => {
                &[(PRIVATE | FINAL, "array", "[Ljava/lang/Object;")]
            }
            Builtin::Collections(collections::Class::Uuid) => &[
                (PRIVATE | FINAL, "mostSigBits", "J"),
                (PRIVATE | FINAL, "leastSigBits", "J"),
            ],
            super::desktop::widgets::legacy::OWNER => super::desktop::widgets::legacy::FIELDS,
            super::desktop::widgets::bag::MANAGER => super::desktop::widgets::bag::TRACKS,
            super::desktop::widgets::bag::CELL => super::desktop::widgets::bag::FIELDS,
            Builtin::Desktop(super::desktop::Class::Image) => &[(PROTECTED, "accelerationPriority", "F")],
            Builtin::Desktop(super::desktop::Class::VolatileImage) => &[(PROTECTED, "transparency", "I")],
            super::desktop::point::DIMENSION => &[(PUBLIC, "width", "I"), (PUBLIC, "height", "I")],
            super::desktop::point::INSETS => &[
                (PUBLIC, "top", "I"), (PUBLIC, "left", "I"),
                (PUBLIC, "bottom", "I"), (PUBLIC, "right", "I"),
            ],
            Builtin::Desktop(super::desktop::Class::AWTEventMulticaster) => &[
                (PROTECTED | FINAL, "a", "Ljava/util/EventListener;"),
                (PROTECTED | FINAL, "b", "Ljava/util/EventListener;"),
            ],
            Builtin::Desktop(super::desktop::Class::Font) => &[
                (PROTECTED, "name", "Ljava/lang/String;"),
                (PROTECTED, "style", "I"),
                (PROTECTED, "pointSize", "F"),
                (PROTECTED, "size", "I"),
            ],
            super::desktop::point::OWNER => &[(PUBLIC, "x", "I"), (PUBLIC, "y", "I")],
            super::desktop::point::FLOAT => &[(PUBLIC, "x", "F"), (PUBLIC, "y", "F")],
            super::desktop::point::DOUBLE => &[(PUBLIC, "x", "D"), (PUBLIC, "y", "D")],
            Builtin::Desktop(k @ (super::desktop::Class::IIOParam | super::desktop::Class::ImageReadParam | super::desktop::Class::ImageWriteParam)) => super::desktop::image_params::declared(k).0,
            Builtin::Desktop(super::desktop::Class::SampleModel) => &[
                (PROTECTED, "width", "I"),
                (PROTECTED, "height", "I"),
                (PROTECTED, "numBands", "I"),
                (PROTECTED, "dataType", "I"),
            ],
            Builtin::Desktop(super::desktop::Class::ComponentSampleModel) => &[
                (PROTECTED, "bandOffsets", "[I"),
                (PROTECTED, "bankIndices", "[I"),
                (PROTECTED, "numBands", "I"),
                (PROTECTED, "numBanks", "I"),
                (PROTECTED, "scanlineStride", "I"),
                (PROTECTED, "pixelStride", "I"),
            ],
            Builtin::Desktop(super::desktop::Class::ImageTypeSpecifier) => &[
                (PROTECTED, "colorModel", "Ljava/awt/image/ColorModel;"),
                (PROTECTED, "sampleModel", "Ljava/awt/image/SampleModel;"),
            ],
            Builtin::Desktop(super::desktop::Class::Raster) => &[
                (PROTECTED, "sampleModel", "Ljava/awt/image/SampleModel;"),
                (PROTECTED, "dataBuffer", "Ljava/awt/image/DataBuffer;"),
                (PROTECTED, "minX", "I"),
                (PROTECTED, "minY", "I"),
                (PROTECTED, "width", "I"),
                (PROTECTED, "height", "I"),
                (PROTECTED, "sampleModelTranslateX", "I"),
                (PROTECTED, "sampleModelTranslateY", "I"),
                (PROTECTED, "numBands", "I"),
                (PROTECTED, "numDataElements", "I"),
                (PROTECTED, "parent", "Ljava/awt/image/Raster;"),
            ],
            Builtin::Desktop(super::desktop::Class::ColorModel) => &[
                (PROTECTED, "pixel_bits", "I"),
                (PROTECTED, "transferType", "I"),
            ],
            Builtin::Desktop(super::desktop::Class::DataBuffer) => &[
                (PROTECTED, "dataType", "I"),
                (PROTECTED, "size", "I"),
                (PROTECTED, "banks", "I"),
                (PROTECTED, "offsets", "[I"),
                (PROTECTED, "offset", "I"),
            ],
            Builtin::Desktop(super::desktop::Class::GlyphJustificationInfo) => &[
                (PUBLIC | FINAL, "weight", "F"),
                (PUBLIC | FINAL, "growAbsorb", "Z"),
                (PUBLIC | FINAL, "growPriority", "I"),
                (PUBLIC | FINAL, "growLeftLimit", "F"),
                (PUBLIC | FINAL, "growRightLimit", "F"),
                (PUBLIC | FINAL, "shrinkAbsorb", "Z"),
                (PUBLIC | FINAL, "shrinkPriority", "I"),
                (PUBLIC | FINAL, "shrinkLeftLimit", "F"),
                (PUBLIC | FINAL, "shrinkRightLimit", "F"),
            ],
            Builtin::Desktop(super::desktop::Class::QuadFloat) => &[(PUBLIC, "x1", "F"), (PUBLIC, "y1", "F"), (PUBLIC, "ctrlx", "F"), (PUBLIC, "ctrly", "F"), (PUBLIC, "x2", "F"), (PUBLIC, "y2", "F")],
            Builtin::Desktop(super::desktop::Class::QuadDouble) => &[(PUBLIC, "x1", "D"), (PUBLIC, "y1", "D"), (PUBLIC, "ctrlx", "D"), (PUBLIC, "ctrly", "D"), (PUBLIC, "x2", "D"), (PUBLIC, "y2", "D")],
            Builtin::Desktop(super::desktop::Class::CubicFloat) => &[(PUBLIC, "x1", "F"), (PUBLIC, "y1", "F"), (PUBLIC, "ctrlx1", "F"), (PUBLIC, "ctrly1", "F"), (PUBLIC, "ctrlx2", "F"), (PUBLIC, "ctrly2", "F"), (PUBLIC, "x2", "F"), (PUBLIC, "y2", "F")],
            Builtin::Desktop(super::desktop::Class::CubicDouble) => &[(PUBLIC, "x1", "D"), (PUBLIC, "y1", "D"), (PUBLIC, "ctrlx1", "D"), (PUBLIC, "ctrly1", "D"), (PUBLIC, "ctrlx2", "D"), (PUBLIC, "ctrly2", "D"), (PUBLIC, "x2", "D"), (PUBLIC, "y2", "D")],
            super::desktop::line::FLOAT => &[(PUBLIC, "x1", "F"), (PUBLIC, "y1", "F"), (PUBLIC, "x2", "F"), (PUBLIC, "y2", "F")],
            super::desktop::line::DOUBLE => &[(PUBLIC, "x1", "D"), (PUBLIC, "y1", "D"), (PUBLIC, "x2", "D"), (PUBLIC, "y2", "D")],
            super::desktop::arc::FLOAT => &[
                (PUBLIC, "x", "F"), (PUBLIC, "y", "F"), (PUBLIC, "width", "F"),
                (PUBLIC, "height", "F"), (PUBLIC, "start", "F"), (PUBLIC, "extent", "F"),
            ],
            super::desktop::arc::DOUBLE => &[
                (PUBLIC, "x", "D"), (PUBLIC, "y", "D"), (PUBLIC, "width", "D"),
                (PUBLIC, "height", "D"), (PUBLIC, "start", "D"), (PUBLIC, "extent", "D"),
            ],
            super::desktop::rectangle::ROUND_FLOAT => &[
                (PUBLIC, "x", "F"), (PUBLIC, "y", "F"), (PUBLIC, "width", "F"),
                (PUBLIC, "height", "F"), (PUBLIC, "arcwidth", "F"), (PUBLIC, "archeight", "F"),
            ],
            super::desktop::rectangle::ROUND_DOUBLE => &[
                (PUBLIC, "x", "D"), (PUBLIC, "y", "D"), (PUBLIC, "width", "D"),
                (PUBLIC, "height", "D"), (PUBLIC, "arcwidth", "D"), (PUBLIC, "archeight", "D"),
            ],
            super::desktop::rectangle::FLOAT | super::desktop::rectangle::ELLIPSE_FLOAT => &[
                (PUBLIC, "x", "F"),
                (PUBLIC, "y", "F"),
                (PUBLIC, "width", "F"),
                (PUBLIC, "height", "F"),
            ],
            super::desktop::rectangle::DOUBLE | super::desktop::rectangle::ELLIPSE_DOUBLE => &[
                (PUBLIC, "x", "D"),
                (PUBLIC, "y", "D"),
                (PUBLIC, "width", "D"),
                (PUBLIC, "height", "D"),
            ],
            Builtin::Desktop(super::desktop::Class::FontMetrics) => &[(PROTECTED, "font", "Ljava/awt/Font;")],
            Builtin::Desktop(super::desktop::Class::Polygon) => &[
                (PUBLIC, "npoints", "I"),
                (PUBLIC, "xpoints", "[I"),
                (PUBLIC, "ypoints", "[I"),
                (PROTECTED, "bounds", "Ljava/awt/Rectangle;"),
            ],
            super::desktop::rectangle::OWNER => &[
                (PUBLIC, "x", "I"),
                (PUBLIC, "y", "I"),
                (PUBLIC, "width", "I"),
                (PUBLIC, "height", "I"),
            ],
            Builtin::Crypto(super::crypto::Class::Signature) => &[(PROTECTED, "state", "I")],
            Builtin::Crypto(super::crypto::Class::SignatureSpi) => &[(PROTECTED, "appRandom", "Ljava/security/SecureRandom;")],
            Builtin::DigestInputStream | Builtin::DigestOutputStream => &[(PROTECTED, "digest", "Ljava/security/MessageDigest;")],
            Builtin::Collections(collections::Class::ResourceBundle) => {
                &[(PROTECTED, "parent", "Ljava/util/ResourceBundle;")]
            }
            Builtin::Collections(collections::Class::Vector) => &[
                (PROTECTED, "elementData", "[Ljava/lang/Object;"),
                (PROTECTED, "elementCount", "I"),
                (PROTECTED, "capacityIncrement", "I"),
            ],
            Builtin::UrlConnection => &[
                (PROTECTED, "url", "Ljava/net/URL;"),
                (PROTECTED, "useCaches", "Z"),
                (PROTECTED, "doInput", "Z"),
                (PROTECTED, "doOutput", "Z"),
                (PROTECTED, "connected", "Z"),
                (PROTECTED, "allowUserInteraction", "Z"),
                (PROTECTED, "ifModifiedSince", "J"),
            ],
            Builtin::JarUrlConnection => &[(PROTECTED, "jarFileURLConnection", "Ljava/net/URLConnection;")],
            Builtin::HttpUrlConnection => &[
                (PROTECTED, "fixedContentLength", "I"),
                (PROTECTED, "fixedContentLengthLong", "J"),
                (PROTECTED, "chunkLength", "I"),
                (PROTECTED, "instanceFollowRedirects", "Z"),
                (PROTECTED, "method", "Ljava/lang/String;"),
                (PROTECTED, "responseMessage", "Ljava/lang/String;"),
                (PROTECTED, "responseCode", "I"),
            ],
            Builtin::Document(
                super::documents::Class::DomException
                | super::documents::Class::EventException
                | super::documents::Class::RangeException
                | super::documents::Class::LSException,
            ) => &[(PUBLIC, "code", "S")],
            Builtin::CommandLine(super::command_line::Class::UnmatchedQuote) => {
                &[(PUBLIC | FINAL, "variableName", "Ljava/lang/String;")]
            }
            _ => &[],
        };
        let literals = literal_fields(builtin, release).map(|field| {
            (
                field.access,
                FieldRef {
                    class: builtin.name().into(),
                    name: field.name.into(),
                    descriptor: field.descriptor.into(),
                },
            )
        });
        return declared
            .iter()
            .map(|&(access, name, descriptor)| {
                (
                    access,
                    FieldRef {
                        class: builtin.name().into(),
                        name: name.into(),
                        descriptor: descriptor.into(),
                    },
                )
            })
            .chain(instance_fields)
            .chain(object_fields)
            .chain(literals)
            .collect();
    }
    if kind == MemberKind::Constructor {
        let throwable: Vec<_> = exceptions::ThrowableMethod::constructors(builtin)
            .map(str::to_owned)
            .collect();
        let descriptors: Vec<String> = match builtin {
            Builtin::ClassFileApi(class) => super::class_file::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::InputStream | Builtin::OutputStream => vec!["()V".into()],
            Builtin::ZonedDateTime(
                super::zoned_date_time::Class::Clock
                | super::zoned_date_time::Class::AbstractChronology
                | super::zoned_date_time::Class::FormatterBuilder
                | super::zoned_date_time::Class::ZoneRulesProvider,
            ) => vec!["()V".into()],
            Builtin::Naming(class) => super::naming::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Unsupported(class) => super::unsupported::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Prefs(class) => super::prefs::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Beans(class) => super::beans::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Sql(super::sql::Class::DriverManager) => vec!["()V".into()],
            Builtin::ZipReader(class)
                if !matches!(
                    class,
                    super::zip_reader::Class::Error | super::zip_reader::Class::DataFormat
                        | super::zip_reader::Class::JarException | super::zip_reader::Class::ZipError
                ) =>
            {
                super::zip_reader::Method::signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::Sql(class) => super::sql::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Datatype(super::datatype::Class::ConfigException) => throwable,
            Builtin::Xpath(super::xpath::Class::Factory)=>vec!["()V".to_owned()],
            Builtin::Xpath(_) => throwable,
            Builtin::Auth(super::auth::Class::RefreshFailed) => throwable,
            Builtin::Login(class) if class.is_exception()=>throwable,
            Builtin::LegacyCert(class) if class.is_exception()=>throwable,
            builtin if builtin.is_standard_package() => builtin
                .standard_signatures()
                .unwrap()
                .into_iter()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::Rest(class) => class.signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::WebSocket(class) => super::websocket::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::WebSocketServer(class) => super::websocket_server::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::Jaxb(class) => super::jaxb::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::BeanValidation(_) if !throwable.is_empty() => throwable,
            Builtin::BeanValidation(class) => super::bean_validation::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .collect(),
            Builtin::Foreign(_) => vec![],
            Builtin::Desktop(class) => super::desktop::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .chain(throwable.iter().cloned())
                .collect(),
            Builtin::Compiler(class) => super::compiler::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::CommandLine(class) => super::command_line::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Formatter(class) if class == super::formatter::Class::Formatter => {
                super::formatter::Method::operation_signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::PrintStream => super::print_stream::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::StandardIo => super::standard_io::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::IoException(exceptions::io::Class::CoderMalfunction) => throwable.clone(),
            Builtin::Nio(class @ (super::nio::Class::Decoder(_) | super::nio::Class::Encoder(_))) =>
                super::nio::Method::signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect(),
            Builtin::IoException(class) => exceptions::io::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Servlet(class) => servlet::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .chain(throwable.iter().cloned())
                .collect(),
            // XML exceptions also expose constructors taking a locator,
            // a stream location or an Exception instead of a Throwable.
            Builtin::Document(class) => {
                let mut descriptors = throwable;
                for (_, descriptor) in super::documents::Method::signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                {
                    if !descriptors.iter().any(|d| d == descriptor) {
                        descriptors.push(descriptor.to_owned());
                    }
                }
                descriptors
            }
            Builtin::Annotation(class) if throwable.is_empty() => super::annotation::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Crypto(class @ super::crypto::Class::XmlUriError) => super::crypto::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.to_owned())
                .chain(throwable)
                .collect(),
            Builtin::SecurityDomain(class) => super::security_domain::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Text(class) => super::text::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            _ if !throwable.is_empty() => throwable,
            Builtin::Language(super::language::Class::Management(
                super::language::management::Class::Jmx(class),
            )) => class.constructors().map(str::to_owned).collect(),
            Builtin::Object | Builtin::Record | Builtin::Number | Builtin::ContentHandler | Builtin::AccessibleObject => {
                vec!["()V".into()]
            }
            Builtin::Enum => vec!["(Ljava/lang/String;I)V".into()],
            Builtin::File => super::filesystem::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Url => resource::UrlMethod::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::UrlConnection | Builtin::HttpUrlConnection | Builtin::JarUrlConnection
            | Builtin::HttpRetryException => {
                resource::UrlMethod::connection_signatures(builtin)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::UrlStreamHandler => resource::UrlMethod::handler_signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::NioPath(class) => super::filesystem::path::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ClassLoader | Builtin::SecureClassLoader | Builtin::UrlClassLoader => {
                resource::LoaderMethod::signatures(builtin)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::Writer(class) => super::writers::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::StackTraceElement => stack_trace::Element::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::SystemLogging(super::logging::system::Class::Finder) => vec!["()V".into()],
            Builtin::LoggingLevel => super::logging::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Logging(class) => super::logging::jul::Operation::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Reference(class) => super::references::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Collections(class) => collections::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Concurrent(class) => concurrent::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::String => standard::StringMethod::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::StringBuilder => super::builder::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::StringBuffer => super::builder::Method::buffer_signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::StringJoiner => super::joiner::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Calendar(class) => super::calendar::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::LegacyTimeZone(class) => {
                super::legacy_time_zone::Method::operation_signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::Thread => threads::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ThreadGroup => threads::group::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Proxy => super::proxy::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ThreadLocal(class) => threads::local::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Language(
                super::language::Class::ClassValue | super::language::Class::ReflectModifier,
            ) => vec!["()V".into()],
            Builtin::Language(_) => super::language::Method::signatures(builtin)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Date => super::date::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Instant => vec!["(JI)V".into()],
            Builtin::DateTimeParseException => super::temporal::ParseMethod::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::FilterInputStream | Builtin::DigestInputStream => {
                resource::filter::Method::signatures(builtin)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::FilterOutputStream | Builtin::BufferedOutputStream | Builtin::DigestOutputStream => {
                resource::output::Method::signatures(builtin)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::DataInputStream => resource::data_input::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::DataOutputStream => resource::data_output::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ObjectInputStream => resource::object_input::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ObjectOutputStream => resource::object_output::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Process(class) => super::process::Method::operation_signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Serialization(class) => resource::serialization::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::SequenceInputStream => resource::sequence::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::PushbackInputStream => resource::data_input::pushback::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::ByteArrayInputStream => resource::StreamMethod::BYTE_ARRAY_CONSTRUCTORS
                .iter()
                .map(|&(descriptor, _)| descriptor.into())
                .collect(),
            Builtin::BufferedInputStream => resource::buffered::Method::signatures()
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Crypto(class) => super::crypto::Method::signatures(class)
                .filter(|&(name, _)| name == CONSTRUCTOR)
                .map(|(_, descriptor)| descriptor.into())
                .collect(),
            Builtin::Http(class)
                if class.name().rsplit_once('/').is_some_and(|(pkg, _)| pkg == "java/net")
                    || matches!(class,
                        super::http::Class::Client
                            | super::http::Class::ResolverProvider
                            | super::http::Class::UrlHandlerProvider
                            | super::http::Class::Request
                            | super::http::Class::WebSocketHandshake
                    ) =>
            {
                super::http::Method::signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::Streams(class @ (
                super::streams::Class::IntSummaryStatistics
                | super::streams::Class::LongSummaryStatistics
                | super::streams::Class::DoubleSummaryStatistics
            )) => {
                super::streams::Method::signatures(class)
                    .filter(|&(name, _)| name == CONSTRUCTOR)
                    .map(|(_, descriptor)| descriptor.into())
                    .collect()
            }
            Builtin::Wrapper(primitive) if primitive.value().is_some() => {
                let mut constructors = vec![format!("({})V", primitive.descriptor())];
                if primitive == Primitive::Float {
                    constructors.push("(D)V".into());
                }
                if primitive.number() || primitive == Primitive::Boolean {
                    constructors.push("(Ljava/lang/String;)V".into());
                }
                constructors
            }
            _ => return Vec::new(),
        };
        return descriptors
            .into_iter()
            .filter_map(|descriptor| {
                let method = builtin.method(CONSTRUCTOR, &descriptor)?;
                if !method.available(release) {
                    return None;
                }
                Some((
                    method.access(release),
                    MethodRef {
                        class: builtin.name().into(),
                        name: CONSTRUCTOR.into(),
                        descriptor,
                    },
                ))
            })
            .collect();
    }
    reflection::builtin_signatures(builtin)
        .into_iter()
        .filter_map(|(name, descriptor)| {
            let method = builtin.method(&name, &descriptor)?;
            method.available(release).then(|| {
                (
                    method.access(release),
                    MethodRef {
                        class: builtin.name().into(),
                        name,
                        descriptor,
                    },
                )
            })
        })
        .collect()
}

pub(super) fn literal_fields(
    builtin: Builtin,
    release: u16,
) -> impl Iterator<Item = &'static LiteralField> {
    literal::compile_time(builtin.name(), release)
        .iter()
        .chain(literal::runtime(builtin))
}

pub(super) fn object_constants(builtin: Builtin, release: u16) -> Option<&'static [&'static str]> {
    match builtin {
        Builtin::Desktop(super::desktop::Class::Dialog) => Some(&["DEFAULT_MODALITY_TYPE"]),
        Builtin::Desktop(super::desktop::Class::ComponentOrientation) => Some(&["UNKNOWN","LEFT_TO_RIGHT","RIGHT_TO_LEFT"]),
        Builtin::Rest(class) => class.static_fields().or_else(||enums::constants(builtin, release)),
        Builtin::Servlet(super::servlet::Class::TagData) => Some(&["REQUEST_TIME_VALUE"]),
        Builtin::Process(super::process::Class::Redirect) => Some(if release >= 9 { &["PIPE", "INHERIT", "DISCARD"] } else { &["PIPE", "INHERIT"] }),
        Builtin::Language(super::language::Class::UnicodeBlock) => Some(crate::java::identifier::block::names(release)),
        super::filesystem::path::descriptor::KIND => Some(&["in", "out", "err"]),
        resource::serialization::DESCRIPTOR => Some(&["NO_FIELDS"]),
        resource::serialization::CONSTANTS => Some(resource::serialization::permission_names(release)),
        super::language::management::jmx::OPEN_TYPE => {
            Some(&["ALLOWED_CLASSNAMES_LIST", "ALLOWED_CLASSNAMES"])
        }
        super::language::management::jmx::SIMPLE_TYPE => {
            Some(super::language::management::jmx::openmbean::constants())
        }
        super::language::management::NAME => Some(&["WILDCARD"]),
        super::language::management::jmx::delegate::DELEGATE => Some(&["DELEGATE_NAME"]),
        super::language::management::jmx::IMMUTABLE_DESCRIPTOR => Some(&["EMPTY_DESCRIPTOR"]),
        Builtin::Unsupported(super::unsupported::Class::Unsafe) => Some(&["theUnsafe"]),
        Builtin::Unsupported(super::unsupported::Class::Handler) => Some(&["SIG_DFL","SIG_IGN"]),
        Builtin::ClassFileApi(super::class_file::Class::TypePathComponent) => Some(&["ARRAY","INNER_TYPE","WILDCARD"]),
        Builtin::ClassFileApi(k) if k.transform_impl().is_some() => Some(&["ACCEPT_ALL"]),
        super::class_file::constants::OWNER => Some(super::class_file::constants::names(release)),
        concurrent::thread_pool::FORK_POOL => Some(&["defaultForkJoinWorkerThreadFactory"]),
        Builtin::Language(super::language::Class::FormatProcessor) if release == 21 => {
            Some(&["FMT"])
        }
        Builtin::Language(super::language::Class::Template) if release == 21 => {
            Some(&["STR", "RAW"])
        }
        Builtin::NioPath(super::filesystem::path::Class::AclPermission) => Some(super::filesystem::path::acl::PERMISSION_FIELDS),
        Builtin::CdiLiteral(k) => super::cdiliteral::object_constants(k),
        Builtin::PrintDoc(k) => super::printdoc::object_constants(k),
        Builtin::PrintAttr(k) => super::printattr::object_constants(k),
        Builtin::Midi(k) => super::midi::object_constants(k),
        Builtin::Sampled(k) => super::sampled::object_constants(k),
        Builtin::Accessibility(k) => super::accessibility::object_constants(k),
        Builtin::ImageSpi(k) => k.standard(),
        Builtin::BeanContext(super::beancontext::Class::Context) => Some(&["globalHierarchyLock"]),
        Builtin::String => Some(&["CASE_INSENSITIVE_ORDER"]),
        Builtin::Collections(collections::Class::BundleControl) => {
            Some(&["FORMAT_DEFAULT", "FORMAT_CLASS", "FORMAT_PROPERTIES"])
        }
        Builtin::Sasl(super::sasl::Class::AuthStatus) => Some(super::sasl::authentication::STATUSES),
        Builtin::Login(super::login::Class::Flag)=>Some(super::login::FLAGS),
        Builtin::Jgss(super::jgss::Class::Name) => Some(super::jgss::NAME_CONSTANTS),
        Builtin::Datatype(super::datatype::Class::Constants) => Some(super::xml_constants::DATATYPES),
        Builtin::Xpath(super::xpath::Class::Constants) => Some(super::xml_constants::XPATH),
        Builtin::Foreign(super::foreign::Class::Segment) => Some(&["NULL"]),
        Builtin::Foreign(super::foreign::Class::Value) => Some(super::foreign::layouts::CONSTANTS),
        Builtin::Desktop(kind) if super::desktop::attributes::constants(kind).is_some() => super::desktop::attributes::constants(kind),
        super::desktop::alpha::CLASS => Some(super::desktop::alpha::NAMES),
        super::desktop::color::CLASS => Some(super::desktop::color::NAMES),
        super::desktop::color::SYSTEM => Some(super::desktop::color::SYSTEM_NAMES),
        super::desktop::jpeg::QUANT => Some(super::desktop::jpeg::Q_NAMES),
        super::desktop::jpeg::HUFF => Some(super::desktop::jpeg::H_NAMES),
        super::desktop::font::HINTS => Some(super::desktop::font::hints::names(release)),
        Builtin::SecurityDomain(super::security_domain::Class::Policy) => {
            Some(super::security_domain::policy::OBJECT_CONSTANTS)
        }
        super::language::comparator::order::REVERSE_NATURAL => Some(&["REVERSE_ORDER"]),
        Builtin::ZipReader(super::zip_reader::Class::AttributeName) => {
            Some(super::zip_reader::manifest::attributes::names(release))
        }
        Builtin::LocalDate(class) => class.constants(release),
        Builtin::LocalTime => Some(super::local_time::CONSTANTS),
        Builtin::LocalDateTime => Some(super::local_date_time::CONSTANTS),
        Builtin::WeekFields => Some(super::chrono::week_fields::CONSTANTS),
        Builtin::JulianFields => Some(super::chrono::julian::CONSTANTS),
        Builtin::IsoFields => Some(super::chrono::iso_field::MEMBERS),
        Builtin::ZonedDateTime(class) => class.constants(),
        Builtin::Instant => Some(super::instant::CONSTANTS),
        Builtin::Period | Builtin::Http(super::http::Class::Duration) => Some(&["ZERO"]),
        Builtin::Http(super::http::Class::CookiePolicy) => {
            Some(super::http::cookie_manager::POLICIES)
        }
        Builtin::Http(super::http::Class::Proxy | super::http::Class::ClientBuilder) => {
            Some(&["NO_PROXY"])
        }
        Builtin::Wrapper(Primitive::Boolean) => Some(&["FALSE", "TRUE"]),
        Builtin::LoggingLevel => Some(super::logging::CONSTANTS),
        super::logging::jul::logger::LOGGER => Some(&["global"]),
        Builtin::Desktop(super::desktop::Class::Image) => Some(&["UndefinedProperty"]),
        Builtin::Desktop(super::desktop::Class::TransformAttribute) => Some(&["IDENTITY"]),
        Builtin::Desktop(super::desktop::Class::DragSource) => Some(&[
            "DefaultCopyDrop", "DefaultCopyNoDrop", "DefaultMoveDrop", "DefaultMoveNoDrop", "DefaultLinkDrop", "DefaultLinkNoDrop",
        ]),
        Builtin::Desktop(super::desktop::Class::InputSubset) => Some(&[
            "LATIN", "LATIN_DIGITS", "TRADITIONAL_HANZI", "SIMPLIFIED_HANZI", "KANJI", "HANJA",
            "HALFWIDTH_KATAKANA", "FULLWIDTH_LATIN", "FULLWIDTH_DIGITS",
        ]),
        Builtin::Desktop(super::desktop::Class::InputMethodHighlight) => Some(&[
            "UNSELECTED_RAW_TEXT_HIGHLIGHT", "SELECTED_RAW_TEXT_HIGHLIGHT",
            "UNSELECTED_CONVERTED_TEXT_HIGHLIGHT", "SELECTED_CONVERTED_TEXT_HIGHLIGHT",
        ]),
        Builtin::Desktop(super::desktop::Class::DataFlavor) => Some(&[
            "stringFlavor", "imageFlavor", "plainTextFlavor", "javaFileListFlavor",
            "selectionHtmlFlavor", "fragmentHtmlFlavor", "allHtmlFlavor",
        ]),
        Builtin::Desktop(super::desktop::Class::TextLayout) => Some(&["DEFAULT_CARET_POLICY"]),
        Builtin::Text(super::text::Class::TextAttribute) => Some(super::text::text_attribute::NAMES),
        Builtin::Text(super::text::Class::CharacterAttribute) => Some(&["LANGUAGE", "READING", "INPUT_METHOD_SEGMENT"]),
        Builtin::Text(super::text::Class::MessageField) => Some(&["ARGUMENT"]),
        Builtin::Text(super::text::Class::DateField) => {
            Some(crate::wasm::archive_runtime::message_format::DATE_FIELDS)
        }
        Builtin::Text(super::text::Class::NumberField) => {
            let fields = crate::wasm::archive_runtime::decimal_format::FIELDS;
            Some(if release < 12 { &fields[..11] } else { fields })
        }
        Builtin::Collections(collections::Class::Locale) => Some(collections::locale::CONSTANTS),
        Builtin::Collections(class) => collections::empty::constants(class, release)
            .or_else(|| enums::constants(builtin, release)),
        Builtin::Nio(super::nio::Class::ByteOrder) => Some(super::nio::BYTE_ORDERS),
        Builtin::Nio(super::nio::Class::CoderResult) => Some(super::nio::coder_result::CONSTANTS),
        super::filesystem::path::watch::STANDARD => Some(super::filesystem::path::watch::NAMES),
        Builtin::NioPath(super::filesystem::path::Class::Channel(
            super::filesystem::path::channel::Kind::MapMode,
        )) => Some(super::filesystem::path::channel::MAP_MODES),
        Builtin::Nio(super::nio::Class::Decoder(super::nio::charset_decoder::Class::Action)) => {
            Some(super::nio::charset_decoder::ACTIONS)
        }
        Builtin::Document(super::documents::Class::Value) => Some(super::documents::JSON_CONSTANTS),
        Builtin::Document(super::documents::Class::StandardCharsets) => {
            Some(super::documents::streams::charsets(release))
        }
        Builtin::Crypto(super::crypto::Class::MgfParameterSpec) => {
            let count = if release >= 17 {
                11
            } else if release >= 11 {
                7
            } else {
                5
            };
            Some(&super::crypto::MGF_CONSTANTS[..count])
        }
        Builtin::Crypto(super::crypto::Class::PssParameterSpec | super::crypto::Class::OaepSpec | super::crypto::Class::PSpecified) => Some(&["DEFAULT"]),
        Builtin::Crypto(super::crypto::Class::EcPoint) => Some(&["POINT_INFINITY"]),
        Builtin::Crypto(super::crypto::Class::Float16) => Some(super::crypto::float16::CONSTANTS),
        Builtin::Crypto(super::crypto::Class::BigDecimal) => Some(if release >= 19 {
            &["ZERO", "ONE", "TWO", "TEN"][..]
        } else {
            &["ZERO", "ONE", "TEN"][..]
        }),
        Builtin::Crypto(super::crypto::Class::MathContext) => {
            Some(super::crypto::math_context::CONSTANTS)
        }
        Builtin::Crypto(super::crypto::Class::BigInteger) => Some(if release >= 11 {
            &["ZERO", "ONE", "TWO", "TEN"][..]
        } else {
            &["ZERO", "ONE", "TEN"][..]
        }),
        Builtin::Crypto(super::crypto::Class::XmlXPathFilter) => Some(&["INTERSECT", "SUBTRACT", "UNION"]),
        Builtin::Crypto(super::crypto::Class::XmlSelectorPurpose) => {
            Some(&["SIGN", "VERIFY", "ENCRYPT", "DECRYPT"])
        }
        Builtin::Crypto(super::crypto::Class::RsaKeyGenParameterSpec) => Some(&["F0","F4"]),
        Builtin::Crypto(super::crypto::Class::NamedParameterSpec) if release >= 24 => Some(&["X25519","X448","ED25519","ED448","ML_DSA_44","ML_DSA_65","ML_DSA_87","ML_KEM_512","ML_KEM_768","ML_KEM_1024"]),
        Builtin::Crypto(super::crypto::Class::NamedParameterSpec) if release >= 17 => {
            Some(&["X25519", "X448", "ED25519", "ED448"])
        }
        Builtin::Crypto(super::crypto::Class::NamedParameterSpec) if release >= 11 => {
            Some(&["X25519", "X448"])
        }
        _ => super::filesystem::path::channel::socket::option::constants(builtin, release)
            .or_else(|| enums::constants(builtin, release)),
    }
}

fn object_constant_type(builtin: Builtin, name: &str) -> Builtin {
    if builtin == Builtin::Desktop(super::desktop::Class::Component) && name == "LOCK" {
        return Builtin::Object;
    }
    if builtin == Builtin::Desktop(super::desktop::Class::DragSource) && name.starts_with("Default") {
        return Builtin::Desktop(super::desktop::Class::AwtCursor);
    }
    if builtin == Builtin::Desktop(super::desktop::Class::Image) { return Builtin::Object; }
    if builtin == Builtin::Desktop(super::desktop::Class::TextLayout) {
        return Builtin::Desktop(super::desktop::Class::CaretPolicy);
    }
    if builtin==Builtin::Crypto(super::crypto::Class::RsaKeyGenParameterSpec) { return Builtin::Crypto(super::crypto::Class::BigInteger); }
    if builtin == super::language::management::jmx::delegate::DELEGATE {
        return super::language::management::jmx::delegate::OBJECT_NAME;
    }
    if builtin == Builtin::Text(super::text::Class::TextAttribute) {
        return super::text::text_attribute::ty(name);
    }
    if builtin == resource::serialization::CONSTANTS {
        return resource::serialization::PERMISSION;
    }
    if builtin == super::filesystem::path::watch::STANDARD {
        return super::filesystem::path::watch::EVENT_KIND;
    }
    if let Some(option) = super::filesystem::path::channel::socket::option::constant_type(builtin) {
        return option;
    }
    match builtin {
        Builtin::Login(super::login::Class::Flag)=>Builtin::Login(super::login::Class::Flag),
        Builtin::Jgss(super::jgss::Class::Name) => Builtin::Jgss(super::jgss::Class::Oid),
        Builtin::Datatype(super::datatype::Class::Constants) if super::xml_constants::field_index(name).is_some() => Builtin::Datatype(super::datatype::Class::Field),
        Builtin::Datatype(super::datatype::Class::Constants) | Builtin::Xpath(super::xpath::Class::Constants) => Builtin::Document(super::documents::Class::XmlQualifiedName),
        Builtin::BeanContext(super::beancontext::Class::Context)
        | Builtin::Servlet(super::servlet::Class::TagData) => Builtin::Object,
        Builtin::Foreign(super::foreign::Class::Value) => super::foreign::layouts::constant_type(name),
        super::desktop::font::HINTS if name.starts_with("KEY_") => {
            Builtin::Desktop(super::desktop::Class::HintKey)
        }
        super::desktop::font::HINTS => Builtin::Object,
        owner @ Builtin::ClassFileApi(k) if k.transform_impl().is_some() => owner,
        super::class_file::constants::OWNER => super::class_file::constants::field_type(name),
        Builtin::IsoFields if super::chrono::iso_field::CONSTANTS.contains(&name) =>
            Builtin::Temporal(super::temporal::Class::Field),
        Builtin::JulianFields => Builtin::Temporal(super::temporal::Class::Field),
        Builtin::WeekFields | Builtin::IsoFields
            if super::chrono::week_unit::CONSTANTS.contains(&name) =>
        {
            Builtin::Temporal(super::temporal::Class::Unit)
        }
        concurrent::thread_pool::FORK_POOL => concurrent::thread_pool::FORK_FACTORY,
        Builtin::Language(super::language::Class::Template) => {
            Builtin::Language(super::language::Class::TemplateProcessor)
        }
        Builtin::String => Builtin::Sam(super::sam::COMPARATOR),
        Builtin::Collections(collections::Class::BundleControl) => {
            Builtin::Collections(collections::Class::List)
        }
        Builtin::SecurityDomain(super::security_domain::Class::Policy) => {
            Builtin::SecurityDomain(super::security_domain::Class::PermissionCollection)
        }
        Builtin::ZonedDateTime(super::zoned_date_time::Class::ZoneId) if name == "SHORT_IDS" => {
            Builtin::Collections(collections::Class::Map)
        }
        Builtin::Http(super::http::Class::ClientBuilder) if name == "NO_PROXY" => {
            Builtin::Http(super::http::Class::ProxySelector)
        }
        Builtin::Document(super::documents::Class::StandardCharsets) => {
            Builtin::Document(super::documents::Class::Charset)
        }
        Builtin::Document(super::documents::Class::Value) => {
            Builtin::Document(super::documents::json_constant_type(name))
        }
        _ => builtin,
    }
}

pub(super) fn object_descriptor(builtin: Builtin, name: &str) -> String {
    if builtin == resource::serialization::DESCRIPTOR && name == "NO_FIELDS" {
        return resource::serialization::FIELD_ARRAY.into();
    }
    if builtin == super::language::management::jmx::OPEN_TYPE && name == "ALLOWED_CLASSNAMES" {
        return "[Ljava/lang/String;".into();
    }
    if matches!(builtin,Builtin::CdiLiteral(super::cdiliteral::Class::NamedLiteral)) && name=="INSTANCE" {return "Ljakarta/inject/Named;".into();}
    if matches!(builtin, Builtin::ImageSpi(k) if k.standard().is_some()) {
        return "[Ljava/lang/Class;".into();
    }
    enums::descriptor(object_constant_declared_type(builtin, name))
}

pub(super) fn object_constant_declared_type(builtin: Builtin, name: &str) -> Builtin {
    if builtin == Builtin::Desktop(super::desktop::Class::Dialog) && name == "DEFAULT_MODALITY_TYPE" {
        return Builtin::Desktop(super::desktop::Class::ModalityType);
    }
    if builtin == super::language::management::jmx::OPEN_TYPE && name == "ALLOWED_CLASSNAMES_LIST" {
        return Builtin::Collections(collections::Class::List);
    }
    if let Builtin::PrintAttr(kind) = builtin && kind.name().starts_with("javax/print/attribute/standard/MediaSize$") {
        return Builtin::PrintAttr(super::printattr::Class::MediaSize);
    }
    if let Builtin::Collections(class) = builtin
        && let Some((declaration, _)) = collections::empty::constant_types(class, name)
    {
        return Builtin::Collections(declaration);
    }
    object_constant_type(builtin, name)
}

pub(super) fn object_constant_access(builtin: Builtin) -> u16 {
    if builtin == Builtin::Unsupported(super::unsupported::Class::Unsafe) {
        return PRIVATE | STATIC | FINAL;
    }
    use collections::Class::{
        EmptyEnumeration, EmptyIterator, EmptyListIterator, ImmutableCollections,
    };
    STATIC
        | FINAL
        | if matches!(
            builtin,
            Builtin::Collections(
                EmptyIterator | EmptyListIterator | EmptyEnumeration | ImmutableCollections
            )
        ) {
            0
        } else {
            PUBLIC
        }
}
