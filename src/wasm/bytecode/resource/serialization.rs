//! Local Java serialization descriptors over the linked class archive.

pub(super) mod array_block;
mod composed_filter;
mod field_metadata;
mod filter;
pub(in crate::wasm::bytecode) use filter::initialize_filters;
pub(super) mod filter_factory;
pub(in crate::wasm::bytecode) mod hooks;
mod lambda;
pub(in crate::wasm::bytecode) mod named;
pub(in crate::wasm::bytecode) mod persistent;
pub(in crate::wasm::bytecode) mod platform;
mod uid;
mod time;
mod chrono_time;
mod zone_time;

use std::{
    borrow::Cow,
    io::{Read, Seek},
};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{
    ABSTRACT, FINAL, FieldRef, INTERFACE, PRIVATE, PUBLIC, STATIC, TRANSIENT,
};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    boxing::Primitive,
    collections::enum_set::wire as enum_set,
    concat,
    documents::{self, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    field_type,
    link::{Linker, NULL_REF},
    reflection::CLASS_ID,
    sam,
};

pub(in crate::wasm::bytecode) const CONSTANTS: Builtin = Builtin::Serialization(Class::Constants);
pub(in crate::wasm::bytecode) const PERMISSION: Builtin =
    Builtin::SecurityDomain(crate::wasm::bytecode::security_domain::Class::SerializablePermission);

pub(in crate::wasm::bytecode) fn permission_names(release: u16) -> &'static [&'static str] {
    const NAMES: &[&str] = &[
        "SUBSTITUTION_PERMISSION",
        "SUBCLASS_IMPLEMENTATION_PERMISSION",
        "SERIAL_FILTER_PERMISSION",
    ];
    &NAMES[..if release < 9 { 2 } else { 3 }]
}

pub(in crate::wasm::bytecode) fn permission_constant<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let name = match name {
        "SUBSTITUTION_PERMISSION" => "enableSubstitution",
        "SUBCLASS_IMPLEMENTATION_PERMISSION" => "enableSubclassImplementation",
        "SERIAL_FILTER_PERMISSION" => "serialFilter",
        _ => unreachable!(),
    };
    let owner = linker.builtin_instance(PERMISSION);
    let init = crate::java::classfile::MethodRef {
        class: PERMISSION.name().into(),
        name: "<init>".into(),
        descriptor: "(Ljava/lang/String;)V".into(),
    };
    let ctor = linker
        .construct(class, &init, owner, owner)?
        .expect("SerializablePermission constructor");
    code.extend([
        W::StructNewDefault(owner),
        W::LocalTee(0),
        W::Call(concat::word(name, linker)),
        W::Call(ctor),
        W::LocalGet(0),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) const DESCRIPTOR: Builtin = Builtin::Serialization(Class::Descriptor);
pub(in crate::wasm::bytecode) const MEMBER: Builtin = Builtin::Serialization(Class::Field);
pub(super) const SC_SERIALIZABLE: i32 = 0x02;
pub(super) const SC_EXTERNALIZABLE: i32 = 0x04;
pub(super) const SC_BLOCK_DATA: i32 = 0x08;
pub(super) const EXTERNALIZABLE: Builtin = Builtin::Document(documents::Class::Externalizable);
const MIRROR: u32 = 0;
const NAME: u32 = 1;
const UID: u32 = 2;
pub(in crate::wasm::bytecode) const MEMBERS: u32 = 3;
const FLAGS: u32 = 4;
// Separate from the runtime's unknown-field and unknown-UID markers.
pub(super) const WIRE_FLAGS: u32 = 6;
const UNKNOWN_UID: i32 = 1;
const UNKNOWN_FIELDS: i32 = 2;
pub(in crate::wasm::bytecode) const FIELD_ARRAY: &str = "[Ljava/io/ObjectStreamField;";
const STRING: &str = "()Ljava/lang/String;";

// Stable platform descriptors shared by the input and output wire formats.
pub(in crate::wasm::bytecode) type PlatformDescriptor = (&'static str, i64, platform::Fields);

pub(in crate::wasm::bytecode) fn platform_descriptor(
    name: &str,
) -> Option<&'static PlatformDescriptor> {
    PLATFORM_DESCRIPTORS.iter().find(|entry| entry.0 == name)
}

pub(in crate::wasm::bytecode) const PLATFORM_DESCRIPTORS: &[PlatformDescriptor] = &[
    ("java.lang.String", -6849794470754667710, &[]),
    ("java.lang.Class", 3206093459760846163, &[]),
    ("java.lang.Boolean", -3665804199014368530, &[("value", "Z")]),
    ("java.lang.Byte", -7183698231559129828, &[("value", "B")]),
    (
        "java.lang.Character",
        3786198910865385080,
        &[("value", "C")],
    ),
    ("java.lang.Short", 7515723908773894738, &[("value", "S")]),
    ("java.lang.Integer", 1360826667806852920, &[("value", "I")]),
    ("java.lang.Long", 4290774380558885855, &[("value", "J")]),
    ("java.lang.Float", -2671257302660747028, &[("value", "F")]),
    ("java.lang.Double", -9172774392245257468, &[("value", "D")]),
    ("java.lang.Number", -8742448824652078965, &[]),
];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Target {
    Linked(u32),
    Primitive(Primitive),
}

impl Target {
    // Built-in and archive mirrors are translated to local indices. A
    // defineClass mirror keeps its runtime ID in all participating images.
    pub fn dispatch_id<R: Read + Seek>(
        self,
        classes: &crate::wasm::bytecode::classes::Classes<R>,
    ) -> i32 {
        match self {
            Self::Linked(class) => classes
                .defined_identity(class)
                .filter(|identity| identity.archive.is_none())
                .map_or(class as i32, |identity| identity.id),
            Self::Primitive(primitive) => primitive.mirror_id(),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    Constants,
    Validation,
    ValidationNode,
    PatternFilter,
    PredicateFilter,
    MergeFilter,
    StrictFilter,
    ComponentInfo,
    FilterConfig,
    Filter,
    FilterInfo,
    FilterValues,
    FilterStatus,
    Descriptor,
    Field,
    Wire,
    WireValues,
    UnsharedHandle,
    GetField,
    PutField,
    PutValues,
    TimeProxy,
    ChronoProxy,
    ZoneProxy,
    EnumSetProxy,
    CdiClient,
    Lambda,
    FilterFactory,
}

impl Class {
    pub const ALL: [Self; 28] = [
        Self::Constants,
        Self::Validation,
        Self::ValidationNode,
        Self::PatternFilter,
        Self::PredicateFilter,
        Self::MergeFilter,
        Self::StrictFilter,
        Self::ComponentInfo,
        Self::FilterConfig,
        Self::Filter,
        Self::FilterInfo,
        Self::FilterValues,
        Self::FilterStatus,
        Self::Descriptor,
        Self::Field,
        Self::Wire,
        Self::WireValues,
        Self::UnsharedHandle,
        Self::GetField,
        Self::PutField,
        Self::PutValues,
        Self::TimeProxy,
        Self::ChronoProxy,
        Self::ZoneProxy,
        Self::EnumSetProxy,
        Self::CdiClient,
        Self::Lambda,
        Self::FilterFactory,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Constants => "java/io/ObjectStreamConstants",
            Self::Validation => "java/io/ObjectInputValidation",
            Self::ValidationNode => "unjw/internal/ObjectValidationNode",
            Self::FilterFactory => "java/io/ObjectInputFilter$Config$BuiltinFilterFactory",
            Self::PatternFilter => "unjw/internal/PatternFilter",
            Self::PredicateFilter => "unjw/internal/SerialPredicateFilter",
            Self::MergeFilter => "unjw/internal/SerialMergeFilter",
            Self::StrictFilter => "unjw/internal/SerialStrictFilter",
            Self::ComponentInfo => "unjw/internal/SerialComponentInfo",
            Self::FilterConfig => "java/io/ObjectInputFilter$Config",
            Self::Filter => "java/io/ObjectInputFilter",
            Self::FilterInfo => "java/io/ObjectInputFilter$FilterInfo",
            Self::FilterValues => "unjw/internal/FilterValues",
            Self::FilterStatus => "java/io/ObjectInputFilter$Status",
            Self::Descriptor => "java/io/ObjectStreamClass",
            Self::Field => "java/io/ObjectStreamField",
            Self::Wire => "unjw/internal/StreamClassDescriptor",
            Self::WireValues => "unjw/internal/StreamFieldValues",
            Self::UnsharedHandle => "unjw/internal/UnsharedStreamHandle",
            Self::GetField => "java/io/ObjectInputStream$GetField",
            Self::PutField => "java/io/ObjectOutputStream$PutField",
            Self::PutValues => "unjw/internal/StreamPutFieldValues",
            Self::CdiClient => "unjw/cdi/SerializedClient",
            Self::Lambda => "java/lang/invoke/SerializedLambda",
            Self::TimeProxy => "java/time/Ser",
            Self::ChronoProxy => "java/time/chrono/Ser",
            Self::ZoneProxy => "java/time/zone/Ser",
            Self::EnumSetProxy => "java/util/EnumSet$SerializationProxy",
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Validation | Self::Constants | Self::Filter | Self::FilterInfo => {
                PUBLIC | INTERFACE | ABSTRACT
            }
            Self::ValidationNode | Self::PatternFilter | Self::FilterValues | Self::CdiClient => {
                FINAL
            }
            Self::FilterStatus => PUBLIC | FINAL | crate::java::classfile::ENUM,
            Self::FilterConfig | Self::Descriptor | Self::Lambda => PUBLIC | FINAL,
            Self::Field => PUBLIC,
            Self::TimeProxy | Self::ChronoProxy | Self::ZoneProxy => FINAL,
            Self::EnumSetProxy => 0,
            Self::GetField | Self::PutField => PUBLIC | ABSTRACT,
            Self::Wire | Self::WireValues | Self::UnsharedHandle | Self::PutValues => FINAL,
            Self::PredicateFilter
            | Self::MergeFilter
            | Self::StrictFilter
            | Self::ComponentInfo
            | Self::FilterFactory => FINAL,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::FilterStatus => Builtin::Enum,
            Self::WireValues => Builtin::Serialization(Self::GetField),
            Self::PutValues => Builtin::Serialization(Self::PutField),
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            Self::PredicateFilter
            | Self::MergeFilter
            | Self::StrictFilter
            | Self::PatternFilter => &[Builtin::Serialization(Self::Filter)],
            Self::ComponentInfo | Self::FilterValues => &[Builtin::Serialization(Self::FilterInfo)],
            Self::TimeProxy | Self::ChronoProxy | Self::ZoneProxy => &[EXTERNALIZABLE],
            Self::Descriptor | Self::Lambda | Self::EnumSetProxy | Self::CdiClient => {
                &[Builtin::Serializable]
            }
            Self::FilterFactory => &[Builtin::Sam(sam::BINARY_OPERATOR)],
            Self::Field => &[Builtin::Sam(sam::COMPARABLE)],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Validation
            | Self::Constants
            | Self::FilterConfig
            | Self::Filter
            | Self::FilterInfo
            | Self::FilterStatus => &[],
            Self::ValidationNode => &[PAYLOAD, ValType::I32, PAYLOAD],
            Self::FilterFactory => &[],
            Self::PredicateFilter => &[PAYLOAD; 3],
            Self::MergeFilter | Self::ComponentInfo => &[PAYLOAD; 2],
            Self::StrictFilter => &[PAYLOAD],
            Self::PatternFilter => &[PAYLOAD, filter::EXTERN],
            Self::FilterValues => &[
                PAYLOAD,
                ValType::I64,
                ValType::I64,
                ValType::I64,
                ValType::I64,
            ],
            Self::Descriptor => &[
                PAYLOAD,
                PAYLOAD,
                ValType::I64,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
            ],
            Self::Field => field_metadata::FIELDS,
            Self::Wire => super::object_input::graph::WIRE_FIELDS,
            Self::WireValues => super::object_input::graph::fields::VALUE_FIELDS,
            Self::PutValues => named::PUT_FIELDS,
            Self::TimeProxy | Self::ChronoProxy | Self::ZoneProxy => &[PAYLOAD],
            Self::EnumSetProxy => &[PAYLOAD; 2],
            Self::CdiClient => &[ValType::I32, PAYLOAD],
            Self::Lambda => &[
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            Self::UnsharedHandle | Self::GetField | Self::PutField => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Compose(Class, bool),
    ComposedCheck(Class),
    ComposedText(Class),
    ComponentInfo(&'static str),
    GetFactory,
    SetFactory,
    ApplyFactory,
    FactoryText,
    ParseFilter,
    CheckFilter,
    FilterText,
    GetSerialFilter,
    SetSerialFilter,
    Check,
    Info(u32, bool),
    StatusValues,
    StatusValueOf,
    Lookup(bool),
    Name,
    SerialUid,
    ForClass,
    Fields,
    Field,
    Text,
    Member(field_metadata::Method),
    Named(named::Method, bool),
    TimeInit,
    TimeRead,
    ChronoRead,
    ChronoWrite,
    ZoneWrite,
    ZoneRead,
    TimeWrite,
    TimeResolve,
    EnumSetResolve,
    Lambda(lambda::Method),
}

pub(super) fn get_serial_filter<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
) -> Result<u32> {
    crate::wasm::bytecode::instant::static_call(
        caller,
        Builtin::Serialization(Class::FilterConfig),
        "getSerialFilter",
        "()Ljava/io/ObjectInputFilter;",
        linker,
    )
}

impl Method {
    runtime_methods! {
        class, name, _descriptor => Self;
        (Class::Filter, "allowFilter", "(Ljava/util/function/Predicate;Ljava/io/ObjectInputFilter$Status;)Ljava/io/ObjectInputFilter;") => Self::Compose(Class::PredicateFilter, true),
        (Class::Filter, "rejectFilter", "(Ljava/util/function/Predicate;Ljava/io/ObjectInputFilter$Status;)Ljava/io/ObjectInputFilter;") => Self::Compose(Class::PredicateFilter, false),
        (Class::Filter, "merge", "(Ljava/io/ObjectInputFilter;Ljava/io/ObjectInputFilter;)Ljava/io/ObjectInputFilter;") => Self::Compose(Class::MergeFilter, false),
        (Class::Filter, "rejectUndecidedClass", "(Ljava/io/ObjectInputFilter;)Ljava/io/ObjectInputFilter;") => Self::Compose(Class::StrictFilter, false),
        (Class::PredicateFilter | Class::MergeFilter | Class::StrictFilter, "checkInput", "(Ljava/io/ObjectInputFilter$FilterInfo;)Ljava/io/ObjectInputFilter$Status;") => Self::ComposedCheck(class),
        (Class::PredicateFilter | Class::MergeFilter | Class::StrictFilter, "toString", "()Ljava/lang/String;") => Self::ComposedText(class),
        (Class::ComponentInfo, "serialClass", "()Ljava/lang/Class;") => Self::ComponentInfo("serialClass"),
        (Class::ComponentInfo, "arrayLength", "()J") => Self::ComponentInfo("arrayLength"),
        (Class::ComponentInfo, "depth", "()J") => Self::ComponentInfo("depth"),
        (Class::ComponentInfo, "references", "()J") => Self::ComponentInfo("references"),
        (Class::ComponentInfo, "streamBytes", "()J") => Self::ComponentInfo("streamBytes"),
        (Class::FilterConfig, "getSerialFilterFactory", "()Ljava/util/function/BinaryOperator;") => Self::GetFactory,
        (Class::FilterConfig, "setSerialFilterFactory", "(Ljava/util/function/BinaryOperator;)V") => Self::SetFactory,
        (Class::FilterFactory, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Self::ApplyFactory,
        (Class::FilterFactory, "toString", "()Ljava/lang/String;") => Self::FactoryText,
        (Class::FilterConfig, "createFilter", "(Ljava/lang/String;)Ljava/io/ObjectInputFilter;") => Self::ParseFilter,
        (Class::PatternFilter, "checkInput", "(Ljava/io/ObjectInputFilter$FilterInfo;)Ljava/io/ObjectInputFilter$Status;") => Self::CheckFilter,
        (Class::PatternFilter, "toString", "()Ljava/lang/String;") => Self::FilterText,
        (Class::FilterConfig, "getSerialFilter", "()Ljava/io/ObjectInputFilter;") => Self::GetSerialFilter,
        (Class::FilterConfig, "setSerialFilter", "(Ljava/io/ObjectInputFilter;)V") => Self::SetSerialFilter,
        (Class::Validation, "validateObject", "()V") => Self::Check,
        (Class::Filter, "checkInput", "(Ljava/io/ObjectInputFilter$FilterInfo;)Ljava/io/ObjectInputFilter$Status;") => Self::Check,
        (Class::FilterStatus, "values", "()[Ljava/io/ObjectInputFilter$Status;") => Self::StatusValues,
        (Class::FilterStatus, "valueOf", "(Ljava/lang/String;)Ljava/io/ObjectInputFilter$Status;") => Self::StatusValueOf,
        (Class::FilterInfo | Class::FilterValues, "serialClass", "()Ljava/lang/Class;") => Self::Info(0, class == Class::FilterInfo),
        (Class::FilterInfo | Class::FilterValues, "arrayLength", "()J") => Self::Info(1, class == Class::FilterInfo),
        (Class::FilterInfo | Class::FilterValues, "depth", "()J") => Self::Info(2, class == Class::FilterInfo),
        (Class::FilterInfo | Class::FilterValues, "references", "()J") => Self::Info(3, class == Class::FilterInfo),
        (Class::FilterInfo | Class::FilterValues, "streamBytes", "()J") => Self::Info(4, class == Class::FilterInfo),
        (Class::Descriptor, "lookup" | "lookupAny", "(Ljava/lang/Class;)Ljava/io/ObjectStreamClass;") => Self::Lookup(name == "lookupAny"),
        (Class::Descriptor, "getName", STRING) => Self::Name,
        (Class::Descriptor, "getSerialVersionUID", "()J") => Self::SerialUid,
        (Class::Descriptor, "forClass", "()Ljava/lang/Class;") => Self::ForClass,
        (Class::Descriptor, "getFields", "()[Ljava/io/ObjectStreamField;") => Self::Fields,
        (Class::Descriptor, "getField", "(Ljava/lang/String;)Ljava/io/ObjectStreamField;") => Self::Field,
        (Class::Descriptor, "toString", STRING) => Self::Text,
        (Class::TimeProxy | Class::ChronoProxy | Class::ZoneProxy, "<init>", "()V") => Self::TimeInit,
        (Class::ZoneProxy, "writeExternal", "(Ljava/io/ObjectOutput;)V") => Self::ZoneWrite,
        (Class::ZoneProxy, "readExternal", "(Ljava/io/ObjectInput;)V") => Self::ZoneRead,
        (Class::ChronoProxy, "writeExternal", "(Ljava/io/ObjectOutput;)V") => Self::ChronoWrite,
        (Class::ChronoProxy, "readExternal", "(Ljava/io/ObjectInput;)V") => Self::ChronoRead,
        (Class::TimeProxy, "writeExternal", "(Ljava/io/ObjectOutput;)V") => Self::TimeWrite,
        (Class::TimeProxy, "readExternal", "(Ljava/io/ObjectInput;)V") => Self::TimeRead,
        (Class::TimeProxy | Class::ChronoProxy | Class::ZoneProxy, "readResolve", "()Ljava/lang/Object;") => Self::TimeResolve,
        (Class::EnumSetProxy, "readResolve", "()Ljava/lang/Object;") => Self::EnumSetResolve,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| lambda::Method::operation(class, name, descriptor).map(Self::Lambda))
            .or_else(|| {
                field_metadata::Method::operation(class, name, descriptor).map(Self::Member)
            })
            .or_else(|| {
                let method = named::Method::operation(class, name, descriptor)?;
                let abstract_method = matches!(class, Class::GetField | Class::PutField)
                    && !matches!(method, named::Method::Init);
                Some(Self::Named(method, abstract_method))
            })
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(lambda::Method::operation_signatures(class))
            .chain(field_metadata::Method::operation_signatures(class))
            .chain(named::Method::operation_signatures(class))
    }

    pub fn flags(self) -> u16 {
        match self {
            Self::Check | Self::Info(_, true) => PUBLIC | ABSTRACT,
            Self::GetFactory | Self::SetFactory => PUBLIC | STATIC,
            Self::Compose(..)
            | Self::ParseFilter
            | Self::GetSerialFilter
            | Self::SetSerialFilter => PUBLIC | STATIC,
            Self::StatusValues | Self::StatusValueOf | Self::Lookup(_) => PUBLIC | STATIC,
            Self::Member(method) => method.flags(),
            Self::Named(_, true) => PUBLIC | ABSTRACT,
            Self::TimeResolve | Self::EnumSetResolve => PRIVATE,
            Self::Lambda(method) => method.flags(),
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if matches!(
            self,
            Self::ParseFilter
                | Self::GetSerialFilter
                | Self::SetSerialFilter
                | Self::GetFactory
                | Self::SetFactory
        ) {
            code.push(W::Call(linker.initialize_serial_filters()));
        }
        let locals = match self {
            Self::Check | Self::Info(_, true) => {
                code.push(W::Unreachable);
                vec![]
            }
            Self::Compose(kind, allow) => composed_filter::create(kind, allow, linker, &mut code),
            Self::ComposedCheck(kind) => composed_filter::check(class, kind, linker, &mut code)?,
            Self::ComposedText(kind) => composed_filter::text(class, kind, linker, &mut code)?,
            Self::ComponentInfo(name) => composed_filter::info(class, name, linker, &mut code)?,
            Self::GetFactory => filter_factory::get(linker, &mut code)?,
            Self::SetFactory => filter_factory::set(class, linker, &mut code)?,
            Self::ApplyFactory => {
                let filter = linker
                    .classes
                    .load_builtin(Builtin::Serialization(Class::Filter));
                for local in [1, 2] {
                    code.push(W::LocalGet(local));
                    linker.checked_cast(filter, local, &mut code);
                    if local == 1 {
                        code.push(W::Drop);
                    }
                }
                vec![]
            }
            Self::FactoryText => {
                code.push(W::Call(concat::word(
                    Class::FilterFactory.name().replace('/', ".").as_str(),
                    linker,
                )));
                vec![]
            }
            Self::ParseFilter => filter::parse(linker, &mut code),
            Self::CheckFilter => filter::check(class, linker, &mut code)?,
            Self::FilterText => {
                field(class, 0, 0, &mut code);
                vec![]
            }
            Self::GetSerialFilter | Self::SetSerialFilter => {
                filter::access(matches!(self, Self::SetSerialFilter), linker, &mut code);
                vec![]
            }
            Self::Info(member, false) => {
                field(class, member, 0, &mut code);
                vec![]
            }
            Self::StatusValues => {
                crate::wasm::bytecode::enums::values(
                    Builtin::Serialization(Class::FilterStatus),
                    linker,
                    &mut code,
                )?;
                vec![]
            }
            Self::StatusValueOf => {
                crate::wasm::bytecode::enums::value_of(
                    Builtin::Serialization(Class::FilterStatus),
                    linker,
                    &mut code,
                );
                vec![]
            }
            Self::Lookup(any) => {
                nonnull(0, linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(i32::from(any)),
                    W::Call(linker.serialization_lookup()),
                ]);
                vec![]
            }
            Self::Name | Self::ForClass => {
                field(
                    class,
                    if matches!(self, Self::Name) {
                        NAME
                    } else {
                        MIRROR
                    },
                    0,
                    &mut code,
                );
                vec![]
            }
            Self::SerialUid => {
                require(class, UNKNOWN_UID, linker, &mut code);
                field(class, UID, 0, &mut code);
                vec![]
            }
            Self::Fields => {
                require(class, UNKNOWN_FIELDS, linker, &mut code);
                clone_fields(class, linker, &mut code)?
            }
            Self::Field => {
                require(class, UNKNOWN_FIELDS, linker, &mut code);
                find_field(class, linker, &mut code)?
            }
            Self::Text => {
                require(class, UNKNOWN_UID, linker, &mut code);
                field(class, NAME, 0, &mut code);
                code.push(W::Call(concat::word(
                    ": static final long serialVersionUID = ",
                    linker,
                )));
                field(class, UID, 0, &mut code);
                let number = linker.call(
                    class,
                    &crate::java::classfile::MethodRef {
                        class: Builtin::String.name().into(),
                        name: "valueOf".into(),
                        descriptor: "(J)Ljava/lang/String;".into(),
                    },
                    false,
                )?;
                code.extend([
                    W::Call(number),
                    W::Call(concat::word("L;", linker)),
                    W::Call(linker.concatenate_strings(4)),
                ]);
                vec![]
            }
            Self::Member(method) => method.emit(class, linker, &mut code)?,
            Self::Named(method, _) => method.emit(class, linker, &mut code)?,
            Self::Lambda(method) => method.emit(class, linker, &mut code)?,
            Self::TimeInit => vec![],
            Self::ZoneWrite => zone_time::write(class, linker, &mut code)?,
            Self::ZoneRead => zone_time::read(class, linker, &mut code)?,
            Self::ChronoWrite => chrono_time::write(class, linker, &mut code)?,
            Self::ChronoRead => chrono_time::read(class, linker, &mut code)?,
            Self::TimeWrite => time::write(class, linker, &mut code)?,
            Self::TimeRead => time::read(class, linker, &mut code)?,
            Self::TimeResolve => {
                field(class, 0, 0, &mut code);
                vec![]
            }
            Self::EnumSetResolve => enum_set::resolve(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn dispatch_id(
    mirror: u32,
    archive_index: Option<u32>,
    local: u32,
    code: &mut Vec<W<'static>>,
) {
    if let Some(index) = archive_index {
        code.extend([W::LocalGet(local), W::Call(index)]);
    } else {
        field(mirror, CLASS_ID, local, code);
    }
}

// Mirror identity includes the defining loader. One lazy map avoids importing
// a shared Wasm global for every type that might be queried in this image.
#[derive(Clone, Copy)]
struct DescriptorCache {
    weak: Option<(u32, u32, u32)>,
    map: u32,
    cache: u32,
    init: u32,
    get: u32,
    put: u32,
}

impl DescriptorCache {
    fn new<R: Read + Seek>(class: u32, key: &str, linker: &mut Linker<R>) -> Result<Self> {
        use crate::wasm::bytecode::{collections, references};
        // The descriptor itself holds its Class. A strong value would keep
        // even a weak key alive after the defining loader became unreachable.
        let weak = if linker.classes.shared_builtin_state() {
            let (ty, init) = collections::constructor(
                class,
                Builtin::Reference(references::Class::Weak),
                "(Ljava/lang/Object;)V",
                linker,
            )?;
            let read = virtual_call(
                Builtin::Reference(references::Class::Reference),
                "get",
                "()Ljava/lang/Object;",
                linker,
            )?;
            Some((ty, init, read))
        } else {
            None
        };
        let map_kind = Builtin::Collections(if weak.is_some() {
            collections::Class::WeakHashMap
        } else {
            collections::Class::IdentityHashMap
        });
        let (map, init) = collections::constructor(class, map_kind, "()V", linker)?;
        let cache = linker.builtin_global(key, Value::Ref(map));
        let get = virtual_call(
            map_kind,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?;
        let put = virtual_call(
            map_kind,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?;
        Ok(Self {
            weak,
            map,
            cache,
            init,
            get,
            put,
        })
    }

    fn begin(self, result: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::GlobalGet(self.cache),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(self.map),
            W::GlobalSet(self.cache),
            W::GlobalGet(self.cache),
            W::Call(self.init),
            W::End,
            W::GlobalGet(self.cache),
            W::LocalGet(0),
            W::Call(self.get),
        ]);
        if let Some((_, _, read)) = self.weak {
            code.extend([
                W::LocalTee(result),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(result),
                W::Call(read),
                W::LocalSet(result),
                W::End,
                W::LocalGet(result),
            ]);
        }
        code.extend([W::LocalTee(result), W::RefIsNull, W::If(BlockType::Empty)]);
    }

    fn finish(self, result: u32, code: &mut Vec<W<'static>>) {
        code.extend([W::GlobalGet(self.cache), W::LocalGet(0)]);
        if let Some((ty, init, _)) = self.weak {
            code.extend([
                W::StructNewDefault(ty),
                W::LocalTee(result + 1),
                W::LocalGet(result),
                W::Call(init),
                W::LocalGet(result + 1),
            ]);
        } else {
            code.push(W::LocalGet(result));
        }
        code.extend([W::Call(self.put), W::Drop, W::End, W::LocalGet(result)]);
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Lookup {
    cache: Option<DescriptorCache>,
    empty: Option<EmptyDescriptor>,
    archive_index: Option<u32>,
    proxy: u32,
    mirror: u32,
    descriptor: u32,
    serializable: u32,
    assignable: u32,
    unsupported: u32,
    message: u32,
}

impl Lookup {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let serializable = linker.classes.load_builtin(Builtin::Serializable);
        let descriptor = linker.builtin_instance(DESCRIPTOR);
        let cache = linker
            .classes
            .shared_builtin_state()
            .then(|| {
                DescriptorCache::new(descriptor, "java/io/ObjectStreamClass/descriptors", linker)
            })
            .transpose()?;
        Ok(Self {
            cache,
            empty: cache.map(|_| EmptyDescriptor::new(linker)).transpose()?,
            archive_index: linker.serialization_class_index(),
            proxy: linker.proxy_stream_descriptor(),
            mirror: linker.classes.load_builtin(Builtin::Class),
            descriptor,
            serializable: linker.class_mirror(serializable).1,
            assignable: virtual_call(
                Builtin::Class,
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                linker,
            )?,
            unsupported: linker.exception(Builtin::UnsupportedOperationException),
            message: concat::word(
                "Serialization metadata for this runtime class is unavailable",
                linker,
            ),
        })
    }

    pub fn emit(
        &self,
        factories: &[(i32, u32)],
        mut register: impl FnMut(i32, Signature, Body) -> u32,
    ) -> (Signature, Body) {
        const IDS_PER_PAGE: i32 = 128;
        let signature = Signature {
            params: vec![Value::Ref(self.mirror), Value::Int],
            result: Some(Value::Ref(self.descriptor)),
        };
        let mut code = Vec::new();
        field(self.mirror, super::class_type::CLASS_KIND, 0, &mut code);
        code.extend([
            W::I32Const(crate::wasm::dynamic_class::PROXY_CLASS_KIND),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(self.proxy),
            W::Return,
            W::End,
            W::LocalGet(1),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::Call(self.serializable),
            W::LocalGet(0),
            W::Call(self.assignable),
            W::I32Eqz,
            W::If(BlockType::Empty),
            null(),
            W::Return,
            W::End,
            W::End,
        ]);
        // Check serializability first: lookupAny may have already cached
        // a descriptor for a class for which lookup must still return null.
        let mut locals = vec![ValType::I32];
        if let Some(cache) = self.cache {
            locals.extend([PAYLOAD; 2]);
            cache.begin(3, &mut code);
            code.push(W::Block(BlockType::Empty));
            // lookupAny for a non-serializable parent does not need a local
            // class layout. Preserve the defining Class as well as its name.
            if let Some(empty) = self.empty {
                code.extend([
                    W::LocalGet(1),
                    W::If(BlockType::Empty),
                    W::Call(self.serializable),
                    W::LocalGet(0),
                    W::Call(self.assignable),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                empty.emit(self.descriptor, 0, &mut code);
                code.extend([W::LocalSet(3), W::Br(2), W::End, W::End]);
            }
        }
        dispatch_id(self.mirror, self.archive_index, 0, &mut code);
        code.push(W::LocalSet(2));
        for page in
            factories.chunk_by(|a, b| a.0.div_euclid(IDS_PER_PAGE) == b.0.div_euclid(IDS_PER_PAGE))
        {
            let first = page[0].0;
            let last = page.last().expect("nonempty serialization page").0;
            let factory = register(first, signature.clone(), self.page(page, first, last));
            code.extend([
                W::LocalGet(2),
                W::I32Const(last),
                W::I32LeS,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(2),
                W::Call(factory),
            ]);
            if self.cache.is_some() {
                code.extend([W::LocalSet(3), W::Br(1)]);
            } else {
                code.push(W::Return);
            }
            code.push(W::End);
        }
        exceptions::throw_new_with_message(self.unsupported, W::Call(self.message), &mut code);
        if let Some(cache) = self.cache {
            code.push(W::End);
            cache.finish(3, &mut code);
        }
        code.push(W::End);
        (signature, Body::new(locals, code))
    }

    fn page(&self, factories: &[(i32, u32)], first: i32, last: i32) -> Body {
        let fallback = factories.len() as u32;
        let mut cases = vec![fallback; (last - first + 1) as usize];
        for (case, &(class, _)) in factories.iter().enumerate() {
            cases[(class - first) as usize] = case as u32;
        }

        let mut code = vec![W::Block(BlockType::Empty); factories.len() + 1];
        code.extend([
            W::LocalGet(1),
            W::I32Const(first),
            W::I32Sub,
            W::BrTable(Cow::Owned(cases), fallback),
        ]);
        for &(_, factory) in factories {
            code.extend([W::End, W::LocalGet(0), W::Call(factory), W::Return]);
        }
        code.push(W::End);
        exceptions::throw_new_with_message(self.unsupported, W::Call(self.message), &mut code);
        code.push(W::End);
        Body::new([], code)
    }
}

#[derive(Clone, Copy)]
struct EmptyDescriptor {
    name: u32,
    members: u32,
}

impl EmptyDescriptor {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            name: virtual_call(Builtin::Class, "getName", STRING, linker)?,
            members: linker.classes.load(FIELD_ARRAY)?,
        })
    }

    fn emit(self, class: u32, flags: i32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(0),
            W::Call(self.name),
            W::I64Const(0),
            W::I32Const(0),
            W::ArrayNewDefault(self.members),
            W::I32Const(0),
            null(),
            W::I32Const(flags),
            W::StructNew(class),
        ]);
    }
}

// A runtime proxy may come from a separate image. Its numerical class id
// cannot key a local factory. Use the mirror itself to preserve identity.
pub(in crate::wasm::bytecode) fn proxy_descriptor<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(DESCRIPTOR);
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let empty = EmptyDescriptor::new(linker)?;
    let cache = DescriptorCache::new(class, "java/io/ObjectStreamClass/proxies", linker)?;
    let mut code = Vec::new();
    cache.begin(1, &mut code);
    empty.emit(class, SC_SERIALIZABLE, &mut code);
    code.push(W::LocalSet(1));
    cache.finish(1, &mut code);
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(mirror)],
            result: Some(Value::Ref(class)),
        },
        Body::new(vec![PAYLOAD; 1 + usize::from(cache.weak.is_some())], code),
    ))
}

pub(in crate::wasm::bytecode) fn factory<R: Read + Seek>(
    target: Target,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(DESCRIPTOR);
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let members = linker.classes.load(FIELD_ARRAY)?;
    let cache = linker.global(Value::Ref(class));
    let mut code = vec![
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
    ];
    let mut flags = 0;
    let mut metadata = (0, Vec::new());
    let mut persistent_fields = None;

    match target {
        Target::Primitive(primitive) => {
            code.push(W::Call(concat::word(primitive.name(), linker)));
            code.push(W::I64Const(0));
        }
        Target::Linked(target) => {
            let serializable = linker.classes.load_builtin(Builtin::Serializable);
            if let Some(parent) = linker.classes.parent(target)
                && linker.classes.is_assignable(parent, serializable)
            {
                let mirror = linker.class_mirror(parent).1;
                let factory = linker.serialization_factory(Target::Linked(parent));
                code.extend([W::Call(mirror), W::Call(factory), W::Drop]);
            }
            let name = linker.classes.binary_name(target);
            code.push(W::Call(concat::word(&name, linker)));
            let enum_class = linker.classes.load_builtin(Builtin::Enum);
            if !linker.classes.is_assignable(target, serializable)
                || linker.classes.is_subclass(target, enum_class)
            {
                code.push(W::I64Const(0));
            } else if linker.classes.component(target).is_some() {
                let uid = uid::compute(&name, linker.classes.reflected_modifiers(target), None)?;
                code.push(W::I64Const(uid));
            } else if let Some(&(_, uid, fields)) = platform_descriptor(&name) {
                // String and Class use dedicated stream tokens. Expose their
                // descriptors without enabling ordinary object allocation
                // or field writes for either type in the wire decoder.
                code.push(W::I64Const(uid));
                metadata = platform::metadata(fields, linker)?;
            } else if let Some(schema) = platform::linked(target, linker) {
                code.push(W::I64Const(schema.uid));
                metadata = platform::metadata(schema.fields, linker)?;
            } else if let Some(file) = linker.classes.file(target) {
                let record = file.record_components().is_some();
                let declared = file.fields.iter().find(|field| {
                    field.name == "serialVersionUID"
                        && field.access & (STATIC | FINAL) == STATIC | FINAL
                });
                if declared.is_some() {
                    // A reflective static read initializes the class even when
                    // getLong subsequently rejects the field's declared type.
                    code.push(W::Call(linker.initialize(target)));
                }
                if let Some(declared) = declared.filter(|field| {
                    matches!(field.descriptor.as_str(), "B" | "C" | "S" | "I" | "J")
                }) {
                    let reference = FieldRef {
                        class: file.name.clone(),
                        name: declared.name.clone(),
                        descriptor: declared.descriptor.clone(),
                    };
                    let slot = linker.constant_field(target, &reference, true)?;
                    code.push(W::GlobalGet(slot.index));
                    if slot.kind != Value::Long {
                        code.push(W::I64ExtendI32S);
                    }
                } else {
                    let uid = if record {
                        0
                    } else {
                        uid::compute(&file.name, file.reflected_class_modifiers(), Some(&file))?
                    };
                    code.push(W::I64Const(uid));
                }

                let externalizable = linker.classes.load_builtin(EXTERNALIZABLE);
                if record
                    || (file.access & INTERFACE == 0
                        && !linker.classes.is_assignable(target, externalizable))
                {
                    if let Some(field) = persistent::declaration(&file) {
                        let slot = linker.constant_field(
                            target,
                            &FieldRef {
                                class: file.name.clone(),
                                name: field.name.clone(),
                                descriptor: field.descriptor.clone(),
                            },
                            true,
                        )?;
                        persistent_fields = Some((linker.initialize(target), slot.index));
                    }
                    if let Some(fields) = declared_fields(&file.fields, linker)? {
                        metadata = fields;
                    } else {
                        flags |= UNKNOWN_FIELDS;
                    }
                }
            } else {
                flags |= UNKNOWN_UID | UNKNOWN_FIELDS;
                code.push(W::I64Const(0));
            }
        }
    }

    let (count, fields) = metadata;
    code.extend(fields);
    code.extend([
        W::ArrayNewFixed {
            array_type_index: members,
            array_size: count,
        },
        W::I32Const(flags),
        null(),
        W::I32Const(super::object_output::graph::wire_flags(target, linker)),
        W::StructNew(class),
    ]);
    let locals = if let Some((initialize, declaration)) = persistent_fields {
        code.extend([
            W::LocalTee(1),
            W::Call(initialize),
            W::GlobalGet(declaration),
            W::Call(linker.normalize_serial_persistent_fields()),
            W::LocalGet(1),
        ]);
        vec![PAYLOAD]
    } else {
        vec![]
    };
    code.extend([W::GlobalSet(cache), W::End, W::GlobalGet(cache), W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(mirror)],
            result: Some(Value::Ref(class)),
        },
        Body::new(locals, code),
    ))
}

fn declared_fields<R: Read + Seek>(
    fields: &[crate::java::classfile::Field],
    linker: &mut Linker<R>,
) -> Result<Option<(u32, Vec<W<'static>>)>> {
    let fields = ordinary_fields(fields);
    let member = linker.builtin_instance(MEMBER);
    let mut primitive_offset = 0;
    let mut reference_offset = 0;
    let mut code = Vec::new();
    let count = fields.len() as u32;
    for field in fields {
        let kind = field_type(&field.descriptor, |name| {
            linker.classes.verification_type(name)
        });
        let mirror = match kind {
            Ok(Value::Ref(ty)) if linker.classes.missing_verification_dependency(ty).is_none() => {
                linker.class_mirror(ty).1
            }
            Ok(Value::Ref(_)) => return Ok(None),
            Ok(_) => {
                let Some(primitive) = Primitive::of(field.descriptor.as_bytes()[0]) else {
                    return Ok(None);
                };
                linker.primitive_mirror(primitive).1
            }
            Err(error) if error.is::<exceptions::LinkageFailure>() => return Ok(None),
            Err(error) => return Err(error),
        };
        let offset = if reference(&field.descriptor) {
            let offset = reference_offset;
            reference_offset += 1;
            offset
        } else {
            let offset = primitive_offset;
            primitive_offset += match field.descriptor.as_bytes()[0] {
                b'Z' | b'B' => 1,
                b'C' | b'S' => 2,
                b'J' | b'D' => 8,
                _ => 4,
            };
            offset
        };
        code.extend([
            W::Call(concat::word(&field.name, linker)),
            W::Call(mirror),
            W::Call(concat::word(&field.descriptor, linker)),
            W::I32Const(offset),
            W::I32Const(0),
            W::StructNew(member),
        ]);
    }
    Ok(Some((count, code)))
}

pub(in crate::wasm::bytecode) fn ordinary_fields(
    fields: &[crate::java::classfile::Field],
) -> Vec<&crate::java::classfile::Field> {
    ordered_fields(fields, false)
}

pub(in crate::wasm::bytecode) fn ordered_fields(
    fields: &[crate::java::classfile::Field],
    include_transient: bool,
) -> Vec<&crate::java::classfile::Field> {
    let excluded = if include_transient {
        STATIC
    } else {
        STATIC | TRANSIENT
    };
    let mut fields: Vec<_> = fields
        .iter()
        .filter(|field| field.access & excluded == 0)
        .collect();
    fields.sort_by(|left, right| {
        reference(&left.descriptor)
            .cmp(&reference(&right.descriptor))
            .then_with(|| uid::java_order(&left.name, &right.name))
    });
    fields
}

fn reference(descriptor: &str) -> bool {
    descriptor.starts_with(['L', '['])
}

fn clone_fields<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(FIELD_ARRAY)?;
    let (fields, size, copy) = (1, 2, 3);
    field(class, MEMBERS, 0, code);
    code.extend([
        W::LocalTee(fields),
        cast(array),
        W::ArrayLen,
        W::LocalTee(size),
        W::ArrayNewDefault(array),
        W::LocalTee(copy),
        cast(array),
        W::I32Const(0),
        W::LocalGet(fields),
        cast(array),
        W::I32Const(0),
        W::LocalGet(size),
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        },
        W::LocalGet(copy),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn find_field<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load(FIELD_ARRAY)?;
    let storage = linker
        .classes
        .reference_array()
        .expect("field array storage");
    let member = linker.classes.load_builtin(MEMBER);
    let equals = linker.string_equals();
    let (fields, size, index, item) = (2, 3, 4, 5);
    field(class, MEMBERS, 0, code);
    code.extend([
        W::LocalTee(fields),
        cast(array),
        W::ArrayLen,
        W::LocalSet(size),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(size),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(fields),
        cast(storage),
        W::LocalGet(index),
        W::ArrayGet(storage),
        W::LocalSet(item),
    ]);
    field(member, field_metadata::NAME, item, code);
    code.extend([
        W::LocalGet(1),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::LocalGet(item),
        W::Return,
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        null(),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, PAYLOAD])
}

fn require<R: Read + Seek>(
    class: u32,
    flag: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    field(class, FLAGS, 0, code);
    code.extend([W::I32Const(flag), W::I32And, W::If(BlockType::Empty)]);
    let text = if flag == UNKNOWN_UID {
        "serialVersionUID metadata is unavailable for this class"
    } else {
        "Persistent field metadata is unavailable for this class"
    };
    let message = concat::word(text, linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        W::Call(message),
        code,
    );
    code.push(W::End);
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn null() -> W<'static> {
    W::RefNull(NULL_REF)
}
