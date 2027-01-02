//! Metadata and invocation adapters for methods in the linked class universe.

pub(super) mod bulk;
pub(super) mod class_lookup;
pub(super) mod defined;
mod dispatch;
pub(super) mod enclosing;
pub(super) mod executable_pages;
mod field;
pub(super) mod generic;
mod initialization;
mod invoke;
pub(super) mod linked_methods;
pub(super) mod member;
pub(super) mod metadata;
pub(super) mod method_text;
pub(super) mod parameter_annotations;
pub(super) mod parameters;
pub(super) mod proxy_methods;
mod records;
mod resolution;
mod sealed;

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    io::{Read, Seek},
};

use anyhow::{Context, Result, ensure};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{MethodRef, PUBLIC};

use super::{
    Body, Signature, Value,
    arrays::ARRAY_HEAP,
    boxing::Primitive,
    classes::Classes,
    collections, concurrent,
    exceptions::{self, Builtin, PAYLOAD},
    http,
    link::{Linker, NULL_REF},
    read_value, servlet,
};

pub(super) use dispatch::{
    CrossImageField, CrossImageInvocation, DefinedMemberCall, Permissions, ProxyInvocation,
    can_access, dispatcher, member_flags as dispatch_flags, route, updater_policy,
};
pub(super) use invoke::Adapter;
pub(super) use invoke::Helper as InvokeHelper;
pub(super) use records::{
    RECORD_COMPONENT_FIELDS, RECORD_COMPONENT_INDEX, RECORD_COMPONENT_OWNER, Records,
};

pub(super) const CLASS_ID: u32 = crate::wasm::dynamic_class::MIRROR_ID;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Hint {
    ExactArray(u32),
    ExactClass(u32),
    IntZero,
    StringLiteral(u32),
    StringSet(u32),
    // The name belongs to a Method returned by Class.get[Declared]Method.
    // Do not propagate it as a String hint for the Method object itself.
    MethodName(u32),
    MethodNameSet(u32),
    RecordAccessor,
    ClassLiteral(u32),
    ClassByName(u32),
    ClassSet(u32),
    // Constructors of runtime definitions use the dynamic lookup table.
    // These archive IDs alone cannot predict Class.getName().
    ArchiveConstructorOwners(u32),
    LookupParameters(u32),
    ClassBound(u32),
    // Trusted runtime path: the Class itself is an interface assignable
    // to the bound. Never inferred from a user implementation's annotationType().
    InterfaceBound(u32),
}

const FIELD_PRIMITIVES: [(&str, Primitive); 8] = [
    ("Boolean", Primitive::Boolean),
    ("Byte", Primitive::Byte),
    ("Short", Primitive::Short),
    ("Char", Primitive::Char),
    ("Int", Primitive::Int),
    ("Long", Primitive::Long),
    ("Float", Primitive::Float),
    ("Double", Primitive::Double),
];
pub(super) const ACCESSIBLE: u32 = 0;
pub(super) const MEMBER_ID: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) enum Kind {
    Method,
    Constructor,
    Field,
}

impl Kind {
    pub(super) const ALL: [Self; 3] = [Self::Method, Self::Constructor, Self::Field];

    pub fn builtin(self) -> Builtin {
        match self {
            Self::Method => Builtin::Method,
            Self::Constructor => Builtin::ReflectConstructor,
            Self::Field => Builtin::Field,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) enum Call {
    Invoke,
    Construct,
    Get(Option<Primitive>),
    Set(Option<Primitive>),
    CanAccess,
}

impl Call {
    pub fn kind(self) -> Option<Kind> {
        match self {
            Self::Invoke => Some(Kind::Method),
            Self::Construct => Some(Kind::Constructor),
            Self::Get(_) | Self::Set(_) => Some(Kind::Field),
            Self::CanAccess => None,
        }
    }

    fn field(name: &str, descriptor: &str) -> Option<Self> {
        match (name, descriptor) {
            ("get", "(Ljava/lang/Object;)Ljava/lang/Object;") => return Some(Self::Get(None)),
            ("set", "(Ljava/lang/Object;Ljava/lang/Object;)V") => return Some(Self::Set(None)),
            _ => {}
        }
        for (suffix, primitive) in FIELD_PRIMITIVES {
            if name.strip_prefix("get") == Some(suffix)
                && descriptor.strip_prefix("(Ljava/lang/Object;)") == Some(primitive.descriptor())
            {
                return Some(Self::Get(Some(primitive)));
            }
            if name.strip_prefix("set") == Some(suffix)
                && descriptor
                    .strip_prefix("(Ljava/lang/Object;")
                    .and_then(|rest| rest.strip_suffix(")V"))
                    == Some(primitive.descriptor())
            {
                return Some(Self::Set(Some(primitive)));
            }
        }
        None
    }

    pub fn has_receiver(self) -> bool {
        self != Self::Construct
    }

    pub fn writes(self) -> bool {
        matches!(self, Self::Set(_))
    }

    pub fn signature<R: Read + Seek>(
        self,
        dispatch: bool,
        linker: &mut Linker<R>,
    ) -> Result<Signature> {
        use super::classes::OBJECT;
        let mut params = Vec::new();
        if dispatch {
            let builtin = self.kind().map_or(Builtin::AccessibleObject, Kind::builtin);
            params.push(Value::Ref(linker.builtin_instance(builtin)));
        }
        if self.has_receiver() || !dispatch {
            params.push(Value::Ref(OBJECT));
        }
        let result = match self {
            Self::Invoke | Self::Construct => {
                params.push(Value::Ref(linker.classes.load("[Ljava/lang/Object;")?));
                Some(Value::Ref(OBJECT))
            }
            Self::Get(primitive) => Some(
                primitive
                    .and_then(Primitive::value)
                    .unwrap_or(Value::Ref(OBJECT)),
            ),
            Self::Set(primitive) => {
                params.push(
                    primitive
                        .and_then(Primitive::value)
                        .unwrap_or(Value::Ref(OBJECT)),
                );
                None
            }
            Self::CanAccess => Some(Value::Int),
        };
        Ok(Signature { params, result })
    }

    fn dispatch_arity(self) -> u32 {
        if matches!(self, Self::Invoke | Self::Set(_)) {
            3
        } else {
            2
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(super) enum Override {
    Set,
    Try,
    CheckOnly,
    Bulk,
}

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Lookup {
        kind: Kind,
        public: bool,
    },
    Enumerate {
        kind: Kind,
        public: bool,
    },
    DeclaredPublicMethods,
    DeclaredPublicFields,
    Call(Call),
    Name,
    Owner,
    ReturnType,
    ParameterTypes,
    Parameters,
    ParameterAnnotations,
    Generic(generic::Query),
    Declaration(
        super::annotation::declarations::Method,
        super::annotation::declarations::Source,
    ),
    Parameter(parameters::Method),
    Count,
    Hash,
    Modifiers,
    TestModifier(u16),
    MemberAccessFlags(Option<member::Location>),
    Equals,
    SetAccessible,
    SetAccessibleArray,
    TrySetAccessible,
    IsAccessible,
    RecordComponents,
    PermittedSubclasses,
    RecordComponent(u32),
}

impl Operation {
    pub fn access_override(self) -> Option<Override> {
        match self {
            Self::SetAccessible => Some(Override::Set),
            Self::SetAccessibleArray => Some(Override::Bulk),
            Self::TrySetAccessible => Some(Override::Try),
            _ => None,
        }
    }

    pub fn find(class: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        use Kind::{Constructor, Field, Method};
        if let Some(query) = generic::Query::find(class, name, descriptor) {
            return Some(Self::Generic(query));
        }
        if let Some((method, is_class)) =
            super::annotation::declarations::Method::find(class, name, descriptor)
        {
            return Some(Self::Declaration(method, is_class));
        }
        Some(match (class, name, descriptor) {
            (Builtin::Class, "getRecordComponents", "()[Ljava/lang/reflect/RecordComponent;") => {
                Self::RecordComponents
            }
            (Builtin::Class, "getPermittedSubclasses", "()[Ljava/lang/Class;") => {
                Self::PermittedSubclasses
            }
            (Builtin::RecordComponent, _, _) => Self::RecordComponent(
                records::ACCESSORS
                    .iter()
                    .position(|&method| method == (name, descriptor))? as u32,
            ),
            (
                Builtin::Class,
                "getMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
            ) => Self::Lookup {
                kind: Method,
                public: true,
            },
            (
                Builtin::Class,
                "getDeclaredMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
            ) => Self::Lookup {
                kind: Method,
                public: false,
            },
            (Builtin::Class, "getMethods", "()[Ljava/lang/reflect/Method;") => Self::Enumerate {
                kind: Method,
                public: true,
            },
            (Builtin::Class, "getDeclaredMethods", "()[Ljava/lang/reflect/Method;") => {
                Self::Enumerate {
                    kind: Method,
                    public: false,
                }
            }
            (
                Builtin::Class,
                "getConstructor" | "getDeclaredConstructor",
                "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
            ) => Self::Lookup {
                kind: Constructor,
                public: name == "getConstructor",
            },
            (
                Builtin::Class,
                "getConstructors" | "getDeclaredConstructors",
                "()[Ljava/lang/reflect/Constructor;",
            ) => Self::Enumerate {
                kind: Constructor,
                public: name == "getConstructors",
            },
            (
                Builtin::Class,
                "getField" | "getDeclaredField",
                "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
            ) => Self::Lookup {
                kind: Field,
                public: name == "getField",
            },
            (Builtin::Class, "getFields" | "getDeclaredFields", "()[Ljava/lang/reflect/Field;") => {
                Self::Enumerate {
                    kind: Field,
                    public: name == "getFields",
                }
            }
            (
                Builtin::Method,
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
            ) => Self::Call(Call::Invoke),
            (
                Builtin::ReflectConstructor,
                "newInstance",
                "([Ljava/lang/Object;)Ljava/lang/Object;",
            ) => Self::Call(Call::Construct),
            (
                Builtin::Method
                | Builtin::ReflectConstructor
                | Builtin::Field
                | Builtin::Executable,
                "getName",
                "()Ljava/lang/String;",
            ) => Self::Name,
            (
                Builtin::Method
                | Builtin::ReflectConstructor
                | Builtin::Field
                | Builtin::Executable,
                "getDeclaringClass",
                "()Ljava/lang/Class;",
            ) => Self::Owner,
            (Builtin::Method, "getReturnType", "()Ljava/lang/Class;")
            | (Builtin::Field, "getType", "()Ljava/lang/Class;") => Self::ReturnType,
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Executable,
                "getParameterTypes",
                "()[Ljava/lang/Class;",
            ) => Self::ParameterTypes,
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Executable,
                "getParameters",
                "()[Ljava/lang/reflect/Parameter;",
            ) => Self::Parameters,
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Executable,
                "getParameterAnnotations",
                "()[[Ljava/lang/annotation/Annotation;",
            ) => Self::ParameterAnnotations,
            (Builtin::ReflectParameter, name, descriptor) => {
                Self::Parameter(parameters::Method::find(name, descriptor)?)
            }
            (Builtin::Method | Builtin::ReflectConstructor | Builtin::Field, "hashCode", "()I") => {
                Self::Hash
            }
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Executable,
                "getParameterCount",
                "()I",
            ) => Self::Count,
            (
                Builtin::Method
                | Builtin::ReflectConstructor
                | Builtin::Field
                | Builtin::Executable,
                "getModifiers",
                "()I",
            ) => Self::Modifiers,
            (Builtin::Method, "isBridge", "()Z") => Self::TestModifier(0x0040),
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Executable,
                "isVarArgs",
                "()Z",
            ) => Self::TestModifier(0x0080),
            (
                Builtin::Method
                | Builtin::ReflectConstructor
                | Builtin::Field
                | Builtin::Executable,
                "isSynthetic",
                "()Z",
            ) => Self::TestModifier(0x1000),
            (Builtin::Field, "isEnumConstant", "()Z") => {
                Self::TestModifier(crate::java::classfile::ENUM)
            }
            (Builtin::ReflectMember, "accessFlags", "()Ljava/util/Set;") => {
                Self::MemberAccessFlags(None)
            }
            (Builtin::Field, "accessFlags", "()Ljava/util/Set;") => {
                Self::MemberAccessFlags(Some(member::Location::Field))
            }
            (Builtin::Executable | Builtin::Method, "accessFlags", "()Ljava/util/Set;") => {
                Self::MemberAccessFlags(Some(member::Location::Method))
            }
            (
                Builtin::Method | Builtin::ReflectConstructor | Builtin::Field,
                "equals",
                "(Ljava/lang/Object;)Z",
            ) => Self::Equals,
            (
                Builtin::AccessibleObject
                | Builtin::Method
                | Builtin::ReflectConstructor
                | Builtin::Field,
                "setAccessible",
                "(Z)V",
            ) => Self::SetAccessible,
            (Builtin::AccessibleObject, "setAccessible", bulk::DESCRIPTOR) => Self::SetAccessibleArray,
            (Builtin::AccessibleObject, "trySetAccessible", "()Z") => Self::TrySetAccessible,
            (Builtin::AccessibleObject, "isAccessible", "()Z") => Self::IsAccessible,
            (Builtin::AccessibleObject, "canAccess", "(Ljava/lang/Object;)Z") => {
                Self::Call(Call::CanAccess)
            }
            (Builtin::Field, name, descriptor) => Self::Call(Call::field(name, descriptor)?),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Type {
    Reference(u32),
    Primitive(Primitive),
}

impl Type {
    pub fn parse<R: Read + Seek>(remaining: &mut &str, linker: &mut Linker<R>) -> Result<Self> {
        let first = *remaining
            .as_bytes()
            .first()
            .context("missing JVM type descriptor")?;
        if let Some(primitive) = Primitive::of(first) {
            *remaining = &remaining[1..];
            return Ok(Self::Primitive(primitive));
        }
        let value = read_value(remaining, &mut |name| linker.classes.load(name))?;
        let Value::Ref(class) = value else {
            unreachable!("reference descriptor")
        };
        Ok(Self::Reference(class))
    }

    fn id(self) -> i32 {
        match self {
            Self::Reference(class) => class as i32,
            Self::Primitive(primitive) => primitive.mirror_id(),
        }
    }

    pub fn value(self) -> Option<Value> {
        match self {
            Self::Reference(class) => Some(Value::Ref(class)),
            Self::Primitive(primitive) => primitive.value(),
        }
    }

    pub(super) fn mirror<R: Read + Seek>(self, linker: &mut Linker<R>) -> u32 {
        match self {
            Self::Reference(class) => linker.class_mirror(class).1,
            Self::Primitive(primitive) => linker.primitive_mirror(primitive).1,
        }
    }
}

#[derive(Clone)]
pub(super) struct Member {
    // Serialization constructors retain the superclass declaration but
    // allocate a concrete subclass before calling that declaration.
    pub serialization_target: Option<u32>,
    pub kind: Kind,
    pub owner: u32,
    pub access: u16,
    pub reference: MethodRef,
    pub params: Vec<Type>,
    pub result: Type,
    name: u32,
    owner_mirror: u32,
    owner_major: u16,
    param_mirrors: Vec<u32>,
    result_mirror: u32,
    pub scoped_resource: Option<super::resource::module::Access>,
    runtime_method: bool,
    pub special_adapter: u32,
    pub adapters: BTreeMap<Call, u32>,
}

impl Member {
    fn hash_code(&self) -> i32 {
        fn hash(text: &str) -> i32 {
            text.encode_utf16().fold(0_i32, |hash, unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            })
        }
        let owner = hash(&self.reference.class.replace('/', "."));
        if self.kind == Kind::Constructor {
            owner
        } else {
            owner ^ hash(&self.reference.name)
        }
    }

    // Match the public, non-bridge readers selected by beans::info::collect.
    // Leave the metadata for all other methods available to getMethods().
    fn bean_reader(&self) -> bool {
        use crate::java::classfile::{BRIDGE, STATIC};
        let name = &self.reference.name;
        let desc = &self.reference.descriptor;
        self.kind == Kind::Method
            && self.access & (PUBLIC | STATIC | BRIDGE) == PUBLIC
            && self.params.is_empty()
            && ((name.starts_with("get") && name.len() > 3 && desc != "()V")
                || (name.starts_with("is") && name.len() > 2 && desc == "()Z"))
    }

    fn bean_writer(&self) -> bool {
        use crate::java::classfile::{BRIDGE, STATIC};
        self.kind == Kind::Method
            && self.access & (PUBLIC | STATIC | BRIDGE) == PUBLIC
            && self.params.len() == 1
            && self.reference.name.starts_with("set")
            && self.reference.name.len() > 3
            && self.reference.descriptor.ends_with(")V")
    }

    fn uses_caller(&self) -> bool {
        method_uses_caller(&self.reference) || self.scoped_resource.is_some()
    }

    pub fn access_override(&self) -> Option<Override> {
        builtin_operation(&self.reference)?.access_override()
    }

    pub fn reflective_call(&self) -> Option<Call> {
        match builtin_operation(&self.reference)? {
            Operation::Call(call) => Some(call),
            _ => None,
        }
    }

    pub(super) fn new<R: Read + Seek>(
        kind: Kind,
        owner: u32,
        access: u16,
        reference: MethodRef,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let (mut descriptors, mut result) = if kind == Kind::Field {
            ("", reference.descriptor.as_str())
        } else {
            reference
                .descriptor
                .strip_prefix('(')
                .and_then(|descriptor| descriptor.split_once(')'))
                .context("invalid reflected method descriptor")?
        };
        let mut params = Vec::new();
        while !descriptors.is_empty() {
            let parameter = Type::parse(&mut descriptors, linker)?;
            ensure!(parameter.value().is_some(), "void method parameter");
            params.push(parameter);
        }
        let result_type = Type::parse(&mut result, linker)?;
        ensure!(result.is_empty(), "trailing reflected return descriptor");
        ensure!(
            kind != Kind::Field || result_type.value().is_some(),
            "void field descriptor"
        );
        let result = result_type;
        let param_mirrors = params.iter().map(|param| param.mirror(linker)).collect();
        let result_mirror = result.mirror(linker);
        let owner_mirror = linker.class_mirror(owner).1;
        let owner_major = linker
            .classes
            .file(owner)
            .map_or(linker.classes.target_release() + 44, |file| {
                file.version.major
            });
        let name = if kind == Kind::Constructor {
            reference.class.replace('/', ".")
        } else {
            reference.name.clone()
        };
        let name = linker
            .string_literal(&name.encode_utf16().collect::<Vec<_>>())
            .1;
        let scoped_resource = if linker.classes.target_release() >= 9 {
            super::resource::module::Access::method(&reference)
        } else {
            None
        };
        Ok(Self {
            kind,
            owner,
            access,
            reference,
            params,
            result,
            name,
            owner_mirror,
            owner_major,
            serialization_target: None,
            param_mirrors,
            result_mirror,
            scoped_resource,
            runtime_method: false,
            special_adapter: 0,
            adapters: BTreeMap::new(),
        })
    }
}

pub(super) fn builtin_method_uses_caller(reference: &MethodRef, release: u16) -> bool {
    method_uses_caller(reference)
        || release >= 9 && super::resource::module::Access::method(reference).is_some()
}

// Boot layer and configuration singletons belong to the linked graph.
// Resolving these queries in an empty adapter archive loses both the module
// selection and the identity of Configuration and ResolvedModule objects.
fn needs_module_graph(method: &MethodRef) -> bool {
    matches!(
        (method.class.as_str(), method.name.as_str()),
        ("java/lang/Class", "getModule")
            | ("java/lang/Module", "getLayer" | "getDescriptor")
            | ("java/lang/ModuleLayer", "boot" | "empty" | "parents" | "modules"
                | "configuration" | "findModule" | "findLoader")
            | ("java/lang/module/Configuration", "empty" | "parents" | "modules" | "findModule")
            | ("java/lang/module/ResolvedModule", "name" | "configuration" | "reads" | "reference")
    )
}

fn method_uses_caller(reference: &MethodRef) -> bool {
    #[cfg(feature = "native-access")]
    if super::native_access::needs_caller(reference) {
        return true;
    }
    reference.class == Builtin::Class.name()
        && (reference.name == "newInstance" && reference.descriptor == "()Ljava/lang/Object;"
            || super::resource::lookup::is_caller_for_name(reference))
        || reference.class == Builtin::ClassLoader.name()
            && super::resource::parallel::is_registration(reference)
        || super::language::module::operation(reference).is_some()
        || super::language::package::caller_query(reference).is_some()
        || super::language::lookup::is_original(reference)
        || super::proxy::defaults::is_call(reference)
        || concurrent::field_updater::Kind::factory(reference).is_some()
        || builtin_operation(reference).is_some_and(|operation| {
            matches!(operation, Operation::Call(_)) || operation.access_override().is_some()
        })
}

fn builtin_operation(reference: &MethodRef) -> Option<Operation> {
    let builtin = Builtin::by_name(&reference.class)?;
    Operation::find(builtin, &reference.name, &reference.descriptor)
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub accessible_object: u32,
    pub class: u32,
    pub classes: u32,
    member_types: [(u32, u32); 3],
    member_factories: [Option<u32>; 3],
    linked_class_index: Option<u32>,
    archive_member_owner: Option<u32>,
    reference_array: u32,
    null: u32,
    no_field: u32,
}

impl Layout {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let accessible_object = linker.classes.load_builtin(Builtin::AccessibleObject);
        let class = linker.builtin_instance(Builtin::Class);
        let classes = linker.classes.load("[Ljava/lang/Class;")?;
        let mut member_types = [(0, 0); 3];
        for kind in Kind::ALL {
            member_types[kind as usize] = (
                linker.builtin_instance(kind.builtin()),
                linker
                    .classes
                    .load(&format!("[L{};", kind.builtin().name()))?,
            );
        }
        let reference_array = linker.classes.reference_array().unwrap();
        let null = linker.exception(Builtin::NullPointerException);
        let no_field = linker.exception(Builtin::NoSuchFieldException);
        Ok(Self {
            accessible_object,
            class,
            classes,
            member_types,
            member_factories: Kind::ALL.map(|kind| linker.linked_member_factory(kind)),
            linked_class_index: linker.reflection_class_index(),
            archive_member_owner: linker.classes.has_runtime_definitions()
                .then(|| linker.import(crate::wasm::archive_runtime::Import::ReadArchiveClassId)),
            reference_array,
            null,
            no_field,
        })
    }

    fn field(class: u32, local: u32, field_index: u32) -> [W<'static>; 3] {
        [
            W::LocalGet(local),
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::StructGet {
                struct_type_index: class,
                field_index,
            },
        ]
    }

    fn class_index(self, local: u32, code: &mut Vec<W<'static>>) {
        if let Some(index) = self.linked_class_index {
            code.extend([W::LocalGet(local), W::Call(index)]);
        } else {
            code.extend(Self::field(self.class, local, CLASS_ID));
        }
    }

    fn dynamic_lookup(self, index: u32, code: &mut Vec<W<'static>>) {
        use crate::wasm::dynamic_class::{CLASS_ID_BASE, MIRROR_KIND, PROXY_CLASS_KIND};
        code.extend([
            W::LocalGet(index),
            W::I32Const(CLASS_ID_BASE),
            W::I32GeS,
            W::LocalGet(index),
            W::I32Const(i32::MAX),
            W::I32Ne,
            W::I32And,
        ]);
        // A class literal resolved by the defining loader may refer to an
        // archive declaration absent from this image's reflection tables.
        // Query by mirror identity, never by binary name across loaders.
        if let Some(read) = self.archive_member_owner {
            if self.linked_class_index.is_some() {
                code.extend([
                    W::LocalGet(index),
                    W::I32Const(i32::MAX),
                    W::I32Eq,
                    W::If(BlockType::Result(ValType::I32)),
                ]);
            }
            code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(self.class)),
                W::Call(read),
                W::I32Const(0),
                W::I32LtS,
            ]);
            if self.linked_class_index.is_some() {
                code.extend([W::Else, W::I32Const(0), W::End]);
            }
            code.push(W::I32Or);
        }
        // The class index is local to this image. The kind survives a transfer.
        code.extend(Self::field(self.class, 0, MIRROR_KIND));
        code.extend([W::I32Const(PROXY_CLASS_KIND), W::I32And, W::I32Or]);
    }

    pub fn member_id(self, code: &mut Vec<W<'static>>) {
        code.extend(Self::field(self.accessible_object, 0, MEMBER_ID));
    }

    pub fn accessible(self, code: &mut Vec<W<'static>>) {
        code.extend(Self::field(self.accessible_object, 0, ACCESSIBLE));
    }
}

#[derive(Clone, Copy)]
pub(super) enum Access {
    Allowed,
    Receiver(u32),
    Denied,
    NestFailure(u32),
}

#[derive(Default)]
pub(super) struct Registry {
    handle_declarations: Option<HandleDeclarations>,
    pub layout: Option<Layout>,
    pub invokes: BTreeSet<(u32, Call)>,
    pub unrestricted_invoke: bool,
    pub(super) invoked_names: BTreeSet<String>,
    pub(super) invoked_owners: BTreeSet<u32>,
    pub unrestricted_construct: bool,
    pub no_arg_construct: bool,
    pub provider_construct: bool,
    pub bean_readers: bool,
    pub bean_arities: u8,
    pub bean_receiver: Option<u32>,
    pub custom_bean_accessors: bool,
    pub record_methods: bool,
    pub record_accessors: bool,
    pub public_static_methods: bool,
    pub model_operations: bool,
    pub remote_interface: Option<u32>,
    pub annotation_members: Option<u32>,
    pub literal_members: Option<(u32, u32)>,
    pub members: Vec<Member>,
    pub access: BTreeMap<u32, Vec<Access>>,
    runtime_method_metadata: Option<[u32; 4]>,
    // Preserve explicit lookup hints even after an unbounded query subsumes
    // them in the metadata registry. These methods should be ready at startup.
    pub(super) named_methods: BTreeSet<String>,
    pub(super) method_owners: BTreeSet<u32>,
    caller_adapters: BTreeMap<(u32, u32), u32>,
    shared_adapters: BTreeMap<SharedAdapter, u32>,
    adapter_scan: AdapterScan,
    queries: BTreeMap<Kind, Vec<Query>>,
    bounded_queries: BTreeMap<BoundedQuery, BTreeSet<u32>>,
    scanned: BTreeMap<(u32, Kind), usize>,
    by_owner: BTreeMap<(u32, Kind), BTreeMap<usize, u32>>,
    records: Option<Records>,
    resolution: resolution::Failures,
    permits: Option<sealed::Permits>,
    pub parameters: Option<parameters::Parameters>,
    pub parameter_annotations: Option<parameter_annotations::ParameterAnnotations>,
    pub member_flags: Option<member::Flags>,
}

// findSpecial can emit hundreds of adapters for one owner. Index just the
// current group and retain the original declaration slots for by_owner.
struct HandleDeclarations {
    owner: u32,
    kind: Kind,
    entries: Vec<(usize, (u16, MethodRef))>,
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum SharedAdapter {
    InvalidFieldAccess(u32, Call, field::Failure),
}

impl SharedAdapter {
    fn for_member<R>(member: &Member, call: Call, classes: &Classes<R>) -> Option<Self> {
        match call {
            Call::Get(_) | Call::Set(_) => field::failure(member, call, classes)
                .map(|failure| Self::InvalidFieldAccess(member.owner, call, failure)),
            _ => None,
        }
    }
}

#[derive(Default)]
struct AdapterScan {
    eager_hints: usize,
    invoked_names: usize,
    invoked_owners: usize,
    members: usize,
    calls: usize,
    invoke_callers: usize,
    reader_owners: Option<usize>,
    bean_arities: u8,
    bean_receiver: Option<(u32, usize)>,
    custom_bean_accessors: bool,
    bean_readers: bool,
    model_operations: bool,
    record_interfaces: Option<usize>,
    record_methods: bool,
    record_accessors: bool,
    public_static_methods: bool,
    remote_interface: Option<u32>,
    annotation_members: Option<u32>,
    unrestricted_construct: bool,
    no_arg_construct: bool,
    provider_construct: bool,
    unrestricted: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum BeanMethods {
    Properties,
    EventSets,
    Callbacks,
}

impl BeanMethods {
    fn includes(self, method: &MethodRef) -> bool {
        let name = method.name.as_str();
        match self {
            Self::Properties => {
                name.starts_with("get")
                    || name.starts_with("set")
                    || name.starts_with("is")
                    || matches!(name, "addPropertyChangeListener" | "removePropertyChangeListener")
            }
            Self::EventSets => {
                ((name.starts_with("add") || name.starts_with("remove"))
                    && name.ends_with("Listener"))
                    || (name.starts_with("get") && name.ends_with("Listeners"))
            }
            // Callback names are arbitrary. EventObject subclasses always
            // have an object descriptor, never a primitive or an array.
            Self::Callbacks => method.descriptor.strip_prefix("(L")
                .and_then(|params| params.split_once(';'))
                .is_some_and(|(_, rest)| rest.starts_with(')')),
        }
    }
}

#[derive(PartialEq)]
struct Query {
    bean_methods: Option<BeanMethods>,
    parameters: Option<String>,
    owners: Option<BTreeSet<u32>>,
    names: Option<BTreeSet<String>>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct BoundedQuery {
    parameters: Option<String>,
    literal: Option<u32>,
    kind: Kind,
    base: u32,
    inherited: bool,
    interfaces_only: bool,
    names: Option<BTreeSet<String>>,
}

// AnnotationLiteral derives annotationType() from its direct subclass's
// type argument. Only narrow application literals when the argument is a
// known annotation interface implemented by that subclass. Unknown generic
// shapes and overrides retain ordinary reflection.
fn literal_bound_is_open<R: Read + Seek>(
    classes: &Classes<R>,
    literal: u32,
    annotation: u32,
) -> bool {
    classes.java_types().any(|id| {
        if classes.builtin(id).is_some() || !classes.is_subclass(id, literal) {
            return false;
        }
        let Some(file) = classes.file(id) else {
            return true;
        };
        if file
            .methods
            .iter()
            .any(|m| m.name == "annotationType" && m.descriptor == "()Ljava/lang/Class;")
        {
            return true;
        }
        // The direct superclass is also visited by java_types().
        if classes.parent(id) != Some(literal) {
            return false;
        }
        let Some(argument) = file.signature.as_deref().and_then(|signature| {
            signature
                .strip_prefix("Ljakarta/enterprise/util/AnnotationLiteral<L")
                .or_else(|| signature.strip_prefix("Ljavax/enterprise/util/AnnotationLiteral<L"))?
                .split_once(";>;")
                .map(|(name, _)| name)
        }) else {
            return true;
        };
        let name = classes.canonical_archive_name(argument.into());
        !classes
            .superinterfaces(id)
            .iter()
            .any(|&ty| classes.name(ty) == name && classes.is_assignable(ty, annotation))
    })
}

impl Query {
    fn includes_owner(&self, owner: u32) -> bool {
        self.owners
            .as_ref()
            .is_none_or(|owners| owners.contains(&owner))
    }

    fn includes(&self, owner: u32, member: &MethodRef) -> bool {
        self.includes_owner(owner)
            && self.bean_methods.is_none_or(|scope| scope.includes(member))
            && self.parameters.as_deref().is_none_or(|params| member.descriptor.starts_with(params))
            && self.names.as_ref().is_none_or(|names| names.contains(&member.name))
    }
}

impl Registry {
    #[cfg(test)]
    pub(super) fn open_method_query(&self) -> bool {
        self.queries.get(&Kind::Method).is_some_and(|queries| {
            queries.iter().any(|q| {
                q.bean_methods.is_none() && q.owners.is_none() && q.names.is_none() && q.parameters.is_none()
            })
        })
    }

    pub(super) fn proxy_executables<R: Read + Seek>(
        &mut self,
        owner: u32,
        kind: Kind,
        linker: &mut Linker<R>,
    ) -> Result<Vec<(u32, Member)>> {
        linker
            .reflected_declarations(owner, kind)
            .into_iter()
            .enumerate()
            .filter_map(|(index, (access, declaration))| {
                match self.insert_member(owner, kind, index, access, declaration, linker) {
                    Ok(id) => Some(Ok((id, self.members[id as usize].clone()))),
                    Err(error) if error.is::<super::classes::MissingRuntimeClass>() => None,
                    Err(error) => Some(Err(error)),
                }
            })
            .collect()
    }

    pub(super) fn handle_member<R: Read + Seek>(
        &mut self,
        owner: u32,
        kind: Kind,
        target: &MethodRef,
        linker: &mut Linker<R>,
    ) -> Result<Option<u32>> {
        if self
            .handle_declarations
            .as_ref()
            .is_none_or(|group| group.owner != owner || group.kind != kind)
        {
            let mut entries: Vec<_> = linker
                .reflected_declarations(owner, kind)
                .into_iter()
                .enumerate()
                .collect();
            entries.sort_by(|(_, (_, a)), (_, (_, b))| {
                (&a.name, &a.descriptor).cmp(&(&b.name, &b.descriptor))
            });
            self.handle_declarations = Some(HandleDeclarations {
                owner,
                kind,
                entries,
            });
        }
        let entries = &self.handle_declarations.as_ref().unwrap().entries;
        let key = (&target.name, &target.descriptor);
        let index =
            entries.partition_point(|(_, (_, entry))| (&entry.name, &entry.descriptor) < key);
        let Some((position, (access, declaration))) = entries
            .get(index)
            .filter(|(_, (_, entry))| (&entry.name, &entry.descriptor) == key)
        else {
            return Ok(None);
        };
        let id =
            self.insert_member(owner, kind, *position, *access, declaration.clone(), linker)?;
        Ok(Some(id))
    }

    pub(super) fn injection_member<R: Read + Seek>(
        &mut self,
        owner: u32,
        target: &MethodRef,
        linker: &mut Linker<R>,
        code: Option<&mut Vec<W<'static>>>,
    ) -> Result<u32> {
        let kind = if target.name == "<init>" {
            Kind::Constructor
        } else if target.descriptor.starts_with('(') {
            Kind::Method
        } else {
            Kind::Field
        };
        let (position, (access, declaration)) = linker
            .reflected_declarations(owner, kind)
            .into_iter()
            .enumerate()
            .find(|(_, (_, item))| item == target)
            .context("missing injection point declaration")?;
        let id = self.insert_member(owner, kind, position, access, declaration, linker)?;
        if let Some(code) = code {
            let class = linker.builtin_instance(kind.builtin());
            method_object(kind, class, id, linker.linked_member_factory(kind), code);
        }
        Ok(id)
    }

    pub(super) fn force_method<R: Read + Seek>(
        &mut self,
        owner: u32,
        reference: &MethodRef,
        linker: &mut Linker<R>,
    ) -> Result<u32> {
        let declarations = linker.proxy_declarations(owner);
        let position = declarations
            .positions(Some((&reference.name, &reference.descriptor)))
            .find(|&i| declarations.methods[i].1 == *reference)
            .with_context(|| {
                format!(
                    "missing reflected method {}.{}",
                    reference.class, reference.name
                )
            })?;
        let (access, declaration) = &declarations.methods[position];
        self.insert_member(
            owner, Kind::Method, position, *access, declaration.clone(), linker,
        )
    }

    pub(super) fn force_field<R: Read + Seek>(
        &mut self,
        owner: u32,
        position: usize,
        linker: &mut Linker<R>,
    ) -> Result<u32> {
        let (access, declaration) = linker
            .reflected_declarations(owner, Kind::Field)
            .into_iter()
            .nth(position)
            .context("missing runtime-defined field declaration")?;
        self.insert_member(owner, Kind::Field, position, access, declaration, linker)
    }

    pub(super) fn force_executable<R: Read + Seek>(
        &mut self,
        owner: u32,
        method: crate::wasm::dynamic_class::Method<'_>,
        linker: &mut Linker<R>,
    ) -> Result<(Kind, u32)> {
        let kind = if method.is_constructor() {
            Kind::Constructor
        } else {
            Kind::Method
        };
        let (position, (access, declaration)) = linker
            .reflected_declarations(owner, kind)
            .into_iter()
            .enumerate()
            .find(|(_, (_, declaration))| {
                declaration.name == method.name
                    && linker.classes.original_descriptor(&declaration.descriptor)
                        == method.descriptor
            })
            .context("missing runtime-defined executable declaration")?;
        let id = self.insert_member(owner, kind, position, access, declaration, linker)?;
        Ok((kind, id))
    }

    fn insert_member<R: Read + Seek>(
        &mut self,
        owner: u32,
        kind: Kind,
        position: usize,
        access: u16,
        declaration: MethodRef,
        linker: &mut Linker<R>,
    ) -> Result<u32> {
        let ids = self.by_owner.entry((owner, kind)).or_default();
        if let Some(&id) = ids.get(&position) {
            return Ok(id);
        }
        let member = Member::new(kind, owner, access, declaration, linker)?;
        let id = self.members.len() as u32;
        self.members.push(member);
        ids.insert(position, id);
        Ok(id)
    }

    pub fn query(
        &mut self,
        kind: Kind,
        owners: Option<BTreeSet<u32>>,
        names: Option<BTreeSet<String>>,
    ) {
        self.query_parameters(kind, owners, names, None);
    }

    pub fn query_parameters(
        &mut self,
        kind: Kind,
        owners: Option<BTreeSet<u32>>,
        names: Option<BTreeSet<String>>,
        parameters: Option<String>,
    ) {
        self.add_query(kind, Query { owners, names, parameters, bean_methods: None });
    }

    pub(super) fn bean_methods(&mut self, scope: BeanMethods) {
        self.add_query(Kind::Method, Query {
            parameters: None,
            owners: None,
            names: None,
            bean_methods: Some(scope),
        });
    }

    fn add_query(&mut self, kind: Kind, query: Query) {
        let broad = Query {
            bean_methods: None,
            parameters: None,
            owners: None,
            names: None,
        };
        let queries = self.queries.entry(kind).or_default();
        if queries.last() != Some(&broad) && !queries.contains(&query) {
            queries.push(query);
        }
    }

    pub fn query_subclasses(
        &mut self,
        kind: Kind,
        base: u32,
        inherited: bool,
        interfaces_only: bool,
        names: Option<BTreeSet<String>>,
        parameters: Option<String>,
        literal: Option<u32>,
    ) {
        self.bounded_queries
            .entry(BoundedQuery {
                parameters,
                literal,
                kind,
                base,
                inherited,
                interfaces_only,
                names,
            })
            .or_default();
    }

    fn expand_bounded_queries<R: Read + Seek>(&mut self, linker: &Linker<R>, owners: &BTreeSet<u32>) {
        let classes = &linker.classes;
        let mut queries = std::mem::take(&mut self.bounded_queries);
        for (query, registered) in &mut queries {
            if self.queries.get(&query.kind).is_some_and(|queries| {
                queries.iter().any(|other| {
                    other.bean_methods.is_none() && other.owners.is_none()
                        && (other.parameters.is_none() || other.parameters == query.parameters)
                        && (other.names.is_none() || other.names == query.names)
                })
            }) {
                continue;
            }
            // Built-in CDI literals store a fixed annotation mirror. Revisit
            // this bound if a linked subclass can override annotationType().
            let open = match query.literal {
                Some(literal) => literal_bound_is_open(classes, literal, query.base),
                None if query.interfaces_only => false,
                None => linker.annotation_bound_is_open(query.base),
            };
            // An unknown implementation of an interface may extend any
            // linked class. A subinterface can inherit only from interfaces.
            // For a class bound the superclass chain must include the bound.
            let dynamic = query.inherited && linker.runtime_class_definition;
            if open || (dynamic && !query.interfaces_only && classes.is_interface(query.base)) {
                #[cfg(test)]
                if query.kind == Kind::Method && query.names.is_none() && query.parameters.is_none() {
                    super::link::size_profile::widened_lookup(
                        classes.name(query.base),
                        open,
                        dynamic,
                    );
                }
                self.query_parameters(
                    query.kind, None, query.names.clone(), query.parameters.clone(),
                );
                continue;
            }
            let mut pending = BTreeSet::new();
            for &owner in owners {
                if registered.contains(&owner) {
                    continue;
                }
                // A runtime definition may add an unrelated linked interface
                // even if no statically known subtype implements it.
                if dynamic && classes.is_interface(owner) {
                    pending.insert(owner);
                    continue;
                }
                if query.interfaces_only && !classes.is_interface(owner) {
                    continue;
                }
                if !classes.is_assignable(owner, query.base) {
                    if dynamic && classes.is_subclass(query.base, owner) {
                        pending.insert(owner);
                    }
                    continue;
                }
                if query.inherited {
                    pending.extend(classes.ancestors(owner));
                    pending.extend(classes.superinterfaces(owner));
                } else {
                    pending.insert(owner);
                }
            }
            pending.retain(|&owner| registered.insert(owner));
            if !pending.is_empty() {
                self.query_parameters(
                    query.kind, Some(pending), query.names.clone(), query.parameters.clone(),
                );
            }
        }
        self.bounded_queries = queries;
    }

    pub fn set_accessible<R: Read + Seek>(
        &self,
        classes: &Classes<R>,
        caller: u32,
        mode: Override,
        null: u32,
        inaccessible: u32,
        message: u32,
        defined_field: Option<(u32, u32)>,
        linked_members: Option<(u32, [u32; 3])>,
    ) -> Body {
        let trying = mode == Override::Try;
        let layout = self.layout.expect("reflection layout");
        let mut code = vec![W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)];
        code.extend(exceptions::throw_new(null));
        code.push(W::End);
        let field = W::StructSet {
            struct_type_index: layout.accessible_object,
            field_index: ACCESSIBLE,
        };
        if trying {
            layout.accessible(&mut code);
            code.extend([W::If(BlockType::Empty), W::I32Const(1), W::Return, W::End]);
        } else {
            code.extend([
                W::LocalGet(1),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(layout.accessible_object)),
                W::I32Const(0),
                field.clone(),
                W::Return,
                W::End,
            ]);
        }
        let deny = |code: &mut Vec<W<'static>>| {
            if trying {
                code.extend([W::I32Const(0), W::Return]);
            } else {
                exceptions::throw_new_with_message(inaccessible, W::Call(message), code);
            }
        };
        if let Some((caller_mirror, checks)) = linked_members {
            code.push(W::Block(BlockType::Empty));
            for (kind, check) in [Kind::Field, Kind::Method, Kind::Constructor]
                .into_iter()
                .zip(checks)
            {
                let member = layout.member_types[kind as usize].0;
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(member)),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(caller_mirror),
                    W::I32Const(i32::from(trying)),
                    W::Call(check),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                deny(&mut code);
                code.extend([W::End, W::Br(1), W::End]);
            }
        } else if let Some((caller_mirror, check)) = defined_field {
            layout.member_id(&mut code);
            code.extend([
                W::I32Const(crate::wasm::dynamic_class::FIELD_ID_LIMIT),
                W::I32LtS,
                W::If(BlockType::Empty),
            ]);
            let field = layout.member_types[Kind::Field as usize].0;
            defined::fields::can_override(field, caller_mirror, check, &mut code);
            code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            deny(&mut code);
            code.extend([W::End, W::End]);
        }
        let check_proxy =
            defined_field.filter(|_| linked_members.is_none() && classes.shared_builtin_state());
        if let Some((caller_mirror, check)) = check_proxy {
            code.push(W::Block(BlockType::Empty));
            let executable = layout.member_types[Kind::Constructor as usize].0;
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(HeapType::Concrete(executable)),
                W::If(BlockType::Empty),
            ]);
            code.extend(Layout::field(executable, 0, defined::OWNER));
            code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            code.extend(Layout::field(executable, 0, defined::OWNER));
            code.extend([
                W::RefCastNonNull(HeapType::Concrete(layout.class)),
                W::StructGet {
                    struct_type_index: layout.class,
                    field_index: crate::wasm::dynamic_class::MIRROR_KIND,
                },
                W::I32Const(crate::wasm::dynamic_class::PROXY_CLASS_KIND),
                W::I32And,
                W::If(BlockType::Empty),
                W::Call(caller_mirror),
            ]);
            code.extend(Layout::field(executable, 0, defined::OWNER));
            code.extend(Layout::field(executable, 0, defined::MODIFIERS));
            code.extend([W::Call(check), W::I32Eqz, W::If(BlockType::Empty)]);
            deny(&mut code);
            code.extend([W::End, W::Br(3), W::End, W::End, W::End]);
        }
        let mut denied = vec![0u32; self.members.len().div_ceil(32)];
        for (id, member) in self.members.iter().enumerate() {
            if classes.can_override_member_access(caller, member.owner, member.access)
                && !(member.kind == Kind::Constructor
                    && classes.builtin(member.owner) == Some(Builtin::Class))
            {
                continue;
            }
            denied[id / 32] |= 1 << (id % 32);
        }
        let mut denied = denied
            .into_iter()
            .enumerate()
            .filter(|&(_, mask)| mask != 0)
            .peekable();
        let has_denied_members = denied.peek().is_some();
        if has_denied_members {
            let member_id = if trying { 1 } else { 2 };
            let word = member_id + 1;
            layout.member_id(&mut code);
            code.extend([
                W::LocalTee(member_id),
                W::I32Const(5),
                W::I32ShrU,
                W::LocalSet(word),
                W::Block(BlockType::Result(ValType::I32)),
            ]);
            for (index, mask) in denied {
                // Wasm masks the shift count to the low five bits of the member ID.
                code.extend([
                    W::LocalGet(word),
                    W::I32Const(index as i32),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::I32Const(mask as i32),
                    W::LocalGet(member_id),
                    W::I32ShrU,
                    W::I32Const(1),
                    W::I32And,
                    W::Br(1),
                    W::End,
                ]);
            }
            code.extend([W::I32Const(0), W::End, W::If(BlockType::Empty)]);
            deny(&mut code);
            code.push(W::End);
        }
        if check_proxy.is_some() {
            code.push(W::End);
        }
        if linked_members.is_some() {
            code.push(W::End);
        }
        if mode != Override::CheckOnly {
            code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(layout.accessible_object)),
                W::I32Const(1),
                field,
            ]);
        }
        if trying {
            code.push(W::I32Const(1));
        }
        code.push(W::End);
        Body::new(
            vec![ValType::I32; 2 * usize::from(has_denied_members)],
            code,
        )
    }

    pub fn enable_records(&mut self, records: Records) {
        self.records = Some(records);
    }

    pub fn enable_permitted_subclasses(&mut self) {
        self.permits.get_or_insert_with(sealed::Permits::default);
    }

    pub fn expand<R: Read + Seek>(&mut self, linker: &mut Linker<R>) -> Result<()> {
        if self.layout.is_none() {
            return Ok(());
        }
        let owners = linker.reflected_classes();
        self.expand_bounded_queries(linker, &owners);
        for &owner in &owners {
            for (&kind, queries) in &self.queries {
                let scanned = self.scanned.entry((owner, kind)).or_default();
                let (previous, pending) = queries.split_at(*scanned);
                *scanned = queries.len();
                if !pending.iter().any(|query| query.includes_owner(owner)) {
                    continue;
                }
                if !previous.iter().any(|query| query.includes_owner(owner)) {
                    self.resolution.scan(owner, kind, linker)?;
                }
                for (position, (access, reference)) in linker
                    .reflected_declarations(owner, kind)
                    .into_iter()
                    .enumerate()
                {
                    if !pending
                        .iter()
                        .any(|query| query.includes(owner, &reference))
                        || previous
                            .iter()
                            .any(|query| query.includes(owner, &reference))
                    {
                        continue;
                    }
                    if self
                        .by_owner
                        .get(&(owner, kind))
                        .is_some_and(|ids| ids.contains_key(&position))
                    {
                        continue;
                    }
                    // An optional dependency may leave a declaration's JVM type unresolved.
                    if let Ok(member) = Member::new(kind, owner, access, reference, linker) {
                        let id = self.members.len() as u32;
                        self.members.push(member);
                        self.by_owner
                            .entry((owner, kind))
                            .or_default()
                            .insert(position, id);
                    }
                }
            }
        }
        // Accessors added here need parameter and annotation metadata in
        // this same pass, even if no other method lookup was requested.
        if let Some(mut records) = self.records.take() {
            for &owner in &owners {
                records.scan(owner, self, linker)?;
            }
            self.records = Some(records);
        }
        if let Some(parameters) = &mut self.parameters {
            parameters.scan(&self.members, linker);
        }
        if let Some(annotations) = &mut self.parameter_annotations {
            annotations.scan(&self.members, linker);
        }
        if let Some(permits) = &mut self.permits {
            for &owner in &owners {
                permits.scan(owner, linker);
            }
        }
        let portable_fields = linker.classes.shared_builtin_state();
        if !self.invokes.is_empty() || portable_fields {
            let calls: BTreeSet<_> = self.invokes.iter().map(|&(_, call)| call).collect();
            let invoke_callers: Vec<_> = self
                .invokes
                .iter()
                .filter_map(|&(caller, call)| (call == Call::Invoke).then_some(caller))
                .collect();
            // The ordinary virtual dispatch index includes inherited methods
            // and interface defaults. Newly allocated receivers can make a
            // previously skipped reader reachable on the next linker pass.
            let unrestricted = self.unrestricted_invoke
                || self.literal_members.is_some_and(|(literal, annotation)| {
                    literal_bound_is_open(&linker.classes, literal, annotation)
                });
            // Load the SDK parent before indexing receivers by class ID.
            let record = self.record_methods.then(|| linker.classes.load_builtin(Builtin::Record));
            let readers = (!unrestricted && (self.bean_readers || self.bean_arities != 0 || self.model_operations))
                .then(|| linker.allocated_receivers());
            let reader_owners = readers
                .as_ref()
                .map(|rows| rows.iter().filter(|r| !r.is_empty()).count());
            let bean_receiver = self.bean_receiver.and_then(|base| {
                readers.as_ref().map(|rows| (base, rows[base as usize].len()))
            });
            // RecordELResolver asks for a public no-arg method on a Record.
            // Other reflection users share the same registry. Their interfaces
            // can supply defaults only if a record implements them. Runtime
            // definitions can introduce new implementors in a different image.
            let record_interfaces = record.filter(|_| !unrestricted && !linker.uses_runtime_modules())
                .map(|base| {
                    let classes = &linker.classes;
                    classes.java_types()
                        .filter(|&ty| ty != base && classes.is_subclass(ty, base))
                        .flat_map(|ty| classes.superinterfaces(ty).iter().copied())
                        .collect::<BTreeSet<_>>()
                });
            // Loaded classes and their superinterfaces only grow. Revisit
            // earlier members when a later record adds a new interface.
            let interface_count = record_interfaces.as_ref().map(BTreeSet::len);
            // Calls and their callers only grow during linking. A new one may
            // need adapters for earlier members, so revisit that prefix then.
            let eager_hints = self.named_methods.len() + self.method_owners.len();
            let start = if self.adapter_scan.calls == calls.len()
                && self.adapter_scan.eager_hints == eager_hints
                && self.adapter_scan.invoked_names == self.invoked_names.len()
                && self.adapter_scan.invoked_owners == self.invoked_owners.len()
                && self.adapter_scan.invoke_callers == invoke_callers.len()
                && self.adapter_scan.reader_owners == reader_owners
                && self.adapter_scan.bean_arities == self.bean_arities
                && self.adapter_scan.bean_receiver == bean_receiver
                && self.adapter_scan.custom_bean_accessors == self.custom_bean_accessors
                && self.adapter_scan.bean_readers == self.bean_readers
                && self.adapter_scan.public_static_methods == self.public_static_methods
                && self.adapter_scan.record_interfaces == interface_count
                && self.adapter_scan.record_methods == self.record_methods
                && self.adapter_scan.record_accessors == self.record_accessors
                && self.adapter_scan.model_operations == self.model_operations
                && self.adapter_scan.remote_interface == self.remote_interface
                && self.adapter_scan.annotation_members == self.annotation_members
                && self.adapter_scan.unrestricted == unrestricted
                && self.adapter_scan.unrestricted_construct == self.unrestricted_construct
                && self.adapter_scan.no_arg_construct == self.no_arg_construct
                && self.adapter_scan.provider_construct == self.provider_construct
            {
                self.adapter_scan.members
            } else {
                0
            };
            // Model descriptors can select public SDK methods by name even
            // in a standalone JAR. EL shares model_operations, but should not
            // change dispatch for a deployment without RequiredModelMBean.
            let runtime_methods = portable_fields
                && ((unrestricted && linker.servlet_deployment().is_some())
                    || (self.model_operations
                        && invoke_callers.iter().any(|&caller| {
                            linker.classes.name(caller)
                                == "javax/management/modelmbean/RequiredModelMBean"
                        })));
            #[cfg(test)]
            let runtime_methods = runtime_methods && !super::link::size_profile::baseline();
            for (id, member) in self.members.iter_mut().enumerate().skip(start) {
                let shared_fields = portable_fields
                    && member.kind == Kind::Field
                    && (linker.classes.builtin(member.owner).is_some()
                        || linker.is_proxy_class(member.owner));
                let portable_calls = shared_fields.then_some([Call::Get(None), Call::Set(None)]);
                for call in calls
                    .iter()
                    .copied()
                    .chain(portable_calls.into_iter().flatten())
                {
                    if call == Call::Construct
                        && !self.unrestricted_construct
                        && !(self.no_arg_construct && member.reference.descriptor == "()V")
                        && !(member.access & PUBLIC != 0
                            && (member.reference.descriptor == "(Ljava/lang/String;)V"
                                || (self.provider_construct
                                    && matches!(member.params.as_slice(), [] | [Type::Reference(_)]))))
                    {
                        continue;
                    }
                    if call == Call::Invoke
                        && !unrestricted
                        && !self.invoked_names.contains(&member.reference.name)
                        && !self.invoked_owners.contains(&member.owner)
                        && !(self.record_accessors && member.is_record_accessor(&linker.classes))
                        && !(self.public_static_methods
                            && member.kind == Kind::Method
                            && member.access & PUBLIC != 0
                            && member.access & crate::java::classfile::STATIC != 0)
                        // RecordELResolver can also invoke inherited defaults
                        // and static methods returned by Class.getMethod.
                        && !(self.record_methods
                            && member.kind == Kind::Method
                            && member.access & PUBLIC != 0
                            && member.reference.descriptor.starts_with("()")
                            && (linker.classes.builtin(member.owner) == Some(Builtin::Object)
                                || (linker.classes.is_interface(member.owner)
                                    && record_interfaces.as_ref().is_none_or(|owners| owners.contains(&member.owner)))
                                || record.is_some_and(|base| linker.classes.is_subclass(member.owner, base))))
                        && !readers.as_ref().is_some_and(|rows| {
                            let allocated = !rows[member.owner as usize].is_empty();
                            // RequiredModelMBean uses Class.getMethod. A descriptor
                            // can name a static method without allocating its owner.
                            (self.bean_readers && allocated && member.bean_reader())
                                // Explicit BeanInfo may use names other than getX/setX.
                                // A property descriptor still takes zero or one argument.
                                || (self.bean_arities != 0
                                    && member.kind == Kind::Method
                                    && member.params.len() <= 1
                                    && self.bean_arities & (1 << member.params.len()) != 0
                                    && member.access & PUBLIC != 0
                                    && (member.access & crate::java::classfile::STATIC != 0
                                        || self.bean_receiver.is_none_or(|base| {
                                            rows[member.owner as usize].iter().any(|&ty| {
                                                linker.classes.is_subclass(ty, base)
                                            })
                                        }))
                                    && if self.custom_bean_accessors {
                                        allocated || member.access & crate::java::classfile::STATIC != 0
                                    } else {
                                        allocated && (member.bean_reader() || member.bean_writer())
                                    })
                                || (self.model_operations
                                    && member.kind == Kind::Method
                                    && member.access & PUBLIC != 0
                                    && (allocated
                                        || member.access & crate::java::classfile::STATIC != 0))
                        })
                        && !self.remote_interface.is_some_and(|remote| {
                            member.kind == Kind::Method
                                && linker.classes.is_interface(member.owner)
                                && linker.classes.is_assignable(member.owner, remote)
                        })
                        && !self.annotation_members.is_some_and(|annotation| {
                            linker.classes.is_assignable(member.owner, annotation)
                        })
                        && !self.literal_members.is_some_and(|(_, annotation)| {
                            linker.classes.is_assignable(member.owner, annotation)
                        })
                    {
                        continue;
                    }
                    if call == Call::Invoke && member.uses_caller() {
                        for &caller in &invoke_callers {
                            self.caller_adapters
                                .entry((caller, id as u32))
                                .or_insert_with(|| {
                                    linker.reflect_caller_adapter(id as u32, caller)
                                });
                        }
                        continue;
                    }
                    if call.kind().is_none_or(|kind| member.kind == kind)
                        && !member.adapters.contains_key(&call)
                    {
                        use crate::java::classfile::{FINAL, STATIC};
                        if runtime_methods
                            && call == Call::Invoke
                            && member.access & PUBLIC != 0
                            && linker.classes.builtin(member.owner).is_some()
                            // Object.getClass needs the current image's class mirrors.
                            // A separate adapter can break subsequent lookups of
                            // application methods on the same Model MBean.
                            && !(linker.classes.builtin(member.owner) == Some(Builtin::Object)
                                && member.reference.name == "getClass")
                            && (member.access & (STATIC | FINAL) != 0
                                || linker.classes.access(member.owner) & FINAL != 0)
                            && !needs_module_graph(&member.reference)
                            && !self.named_methods.contains(&member.reference.name)
                            && !self.method_owners.contains(&member.owner)
                            && !builtin_method_uses_caller(
                                &member.reference,
                                linker.classes.target_release(),
                            )
                        {
                            use crate::wasm::archive_runtime::method_metadata::{Owner, Query};
                            self.runtime_method_metadata.get_or_insert_with(|| {
                                [Query::Owner, Query::Name, Query::ParameterTypes, Query::ReturnType]
                                    .map(|query| linker.local_reflection_metadata(Owner::Method, query))
                            });
                            member.runtime_method = true;
                            continue;
                        }
                        if call == Call::Invoke {
                            // A later linker pass can discover an explicit lookup.
                            member.runtime_method = false;
                        }
                        // Member-specific access checks stay in the dispatcher.
                        // Failing field operations still initialize their declaring class.
                        let shared = SharedAdapter::for_member(member, call, &linker.classes);
                        let adapter = if let Some(shared) = shared {
                            *self
                                .shared_adapters
                                .entry(shared)
                                .or_insert_with(|| linker.reflect_adapter(id as u32, call))
                        } else {
                            linker.reflect_adapter(id as u32, call)
                        };
                        member.adapters.insert(call, adapter);
                    }
                }
            }
            self.adapter_scan = AdapterScan {
                eager_hints,
                invoked_names: self.invoked_names.len(),
                invoked_owners: self.invoked_owners.len(),
                members: self.members.len(),
                calls: calls.len(),
                invoke_callers: invoke_callers.len(),
                reader_owners,
                bean_arities: self.bean_arities,
                bean_receiver,
                custom_bean_accessors: self.custom_bean_accessors,
                bean_readers: self.bean_readers,
                model_operations: self.model_operations,
                record_interfaces: interface_count,
                record_methods: self.record_methods,
                record_accessors: self.record_accessors,
                public_static_methods: self.public_static_methods,
                remote_interface: self.remote_interface,
                annotation_members: self.annotation_members,
                unrestricted_construct: self.unrestricted_construct,
                no_arg_construct: self.no_arg_construct,
                provider_construct: self.provider_construct,
                unrestricted,
            };
            for &(caller, _) in &self.invokes {
                let list = self.access.entry(caller).or_default();
                let pending = &self.members[list.len()..];
                if !pending.is_empty() {
                    let source = linker.classes.reflected_caller(caller);
                    list.extend(
                        pending
                            .iter()
                            .map(|member| linker.reflect_access(caller, source, member)),
                    );
                }
            }
        }
        Ok(())
    }

    pub fn emit<R: Read + Seek>(
        &self,
        operation: Operation,
        classes: &Classes<R>,
        mut code: Vec<W<'static>>,
        defined_helper: Option<u32>,
        clone_defined_parameters: Option<u32>,
        class_lookup_table: Option<(class_lookup::Table, Option<class_lookup::Table>)>,
        member_metadata: Option<&metadata::Table>,
        verify_class: Option<u32>,
        missing_executable: Option<u32>,
    ) -> Body {
        let layout = self.layout.unwrap();
        let locals = match operation {
            Operation::Lookup { kind, .. } => {
                self.search(
                    layout,
                    kind,
                    classes,
                    &mut code,
                    defined_helper,
                    class_lookup_table.expect("linked reflection lookup table"),
                    verify_class,
                    missing_executable,
                );
                let mut locals = class_lookup::SEARCH_LOCALS.to_vec();
                if class_lookup_table.is_some_and(|(_, common)| common.is_some()) {
                    locals.extend([PAYLOAD, PAYLOAD]);
                }
                locals
            }
            Operation::Enumerate { .. }
            | Operation::DeclaredPublicMethods
            | Operation::DeclaredPublicFields => {
                let kind = match operation {
                    Operation::Enumerate { kind, .. } => kind,
                    Operation::DeclaredPublicFields => Kind::Field,
                    _ => Kind::Method,
                };
                if let Some(verify) = verify_class {
                    layout.class_index(0, &mut code);
                    code.push(W::Call(verify));
                }
                if let Some(enumerate) = defined_helper {
                    layout.class_index(0, &mut code);
                    code.push(W::LocalSet(1));
                    layout.dynamic_lookup(1, &mut code);
                    code.extend([
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(enumerate),
                        W::Return,
                        W::End,
                    ]);
                }
                class_lookup_table
                    .expect("linked reflection enumeration table").0
                    .enumerate(layout, kind, &self.resolution, &mut code);
                class_lookup::ENUMERATION_LOCALS.to_vec()
            }
            Operation::RecordComponents => {
                self.records
                    .as_ref()
                    .unwrap()
                    .emit(layout, defined_helper, &mut code);
                vec![ValType::I32, PAYLOAD]
            }
            Operation::Parameters => self.parameters.as_ref().unwrap().emit(
                &self.members,
                member_metadata,
                layout,
                defined_helper,
                &mut code,
            ),
            Operation::ParameterAnnotations => self
                .parameter_annotations
                .as_ref()
                .unwrap()
                .emit(layout, &mut code),
            Operation::PermittedSubclasses => {
                self.permits
                    .as_ref()
                    .unwrap()
                    .emit(layout, &mut code, defined_helper);
                vec![ValType::I32]
            }
            Operation::RecordComponent(field) => {
                let component = classes.loaded(Builtin::RecordComponent.name()).unwrap();
                if field == 3 {
                    // RecordComponent.getAccessor: a missing mandatory
                    // accessor is a linkage error, not a nullable result.
                    code.push(W::Block(BlockType::Result(PAYLOAD)));
                    code.extend(Layout::field(component, 0, field));
                    code.push(W::BrOnNonNull(0));
                    code.extend(exceptions::throw_new(
                        classes.loaded(Builtin::NoSuchMethodError.name()).unwrap(),
                    ));
                    code.push(W::End);
                } else {
                    code.extend(Layout::field(component, 0, field));
                }
                Vec::new()
            }
            Operation::SetAccessible | Operation::TrySetAccessible => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(HeapType::Concrete(layout.accessible_object)),
                ]);
                code.push(if matches!(operation, Operation::SetAccessible) {
                    W::LocalGet(1)
                } else {
                    W::I32Const(1)
                });
                code.push(W::StructSet {
                    struct_type_index: layout.accessible_object,
                    field_index: ACCESSIBLE,
                });
                if matches!(operation, Operation::TrySetAccessible) {
                    code.push(W::I32Const(1));
                }
                Vec::new()
            }
            Operation::IsAccessible => {
                layout.accessible(&mut code);
                Vec::new()
            }
            Operation::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(layout.accessible_object)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                layout.member_id(&mut code);
                code.extend(Layout::field(layout.accessible_object, 1, MEMBER_ID));
                code.extend([W::I32Eq, W::Else, W::I32Const(0), W::End]);
                Vec::new()
            }
            Operation::Call(_) => unreachable!("caller-sensitive invocation must be specialized"),
            _ => self.metadata(
                layout,
                operation,
                clone_defined_parameters,
                member_metadata,
                &mut code,
            ),
        };
        code.push(W::End);
        Body::new(locals, code)
    }

    fn ids<R>(
        &self,
        owner: u32,
        kind: Kind,
        public: bool,
        declared: bool,
        classes: &Classes<R>,
    ) -> Vec<u32> {
        if !public || declared || kind == Kind::Constructor {
            return declared_ids(&self.by_owner, owner, kind)
                .filter(|&id| !public || self.members[id as usize].access & PUBLIC != 0)
                .collect();
        }
        if kind == Kind::Field {
            let mut ids = Vec::new();
            let mut seen = BTreeSet::new();
            let mut pending = vec![owner];
            while let Some(class) = pending.pop() {
                if !seen.insert(class) {
                    continue;
                }
                ids.extend(
                    declared_ids(&self.by_owner, class, kind)
                        .filter(|&id| self.members[id as usize].access & PUBLIC != 0),
                );
                if !classes.is_interface(class) {
                    pending.extend(classes.parent(class));
                }
                pending.extend(classes.interfaces(class).iter().rev().copied());
            }
            return ids;
        }
        let mut ids = Vec::new();
        let mut seen = BTreeSet::new();
        for candidate in classes
            .ancestors(owner)
            .chain(classes.superinterfaces(owner).iter().rev().copied())
        {
            if classes.is_interface(owner) && candidate == super::classes::OBJECT {
                continue;
            }
            for id in declared_ids(&self.by_owner, candidate, kind) {
                let member = &self.members[id as usize];
                if member.access & PUBLIC != 0
                    && (candidate == owner
                        || !classes.is_interface(candidate)
                        || member.access & crate::java::classfile::STATIC == 0)
                    && seen.insert((&member.reference.name, &member.reference.descriptor))
                {
                    ids.push(id);
                }
            }
        }
        ids
    }

    fn search<R: Read + Seek>(
        &self,
        layout: Layout,
        kind: Kind,
        classes: &Classes<R>,
        code: &mut Vec<W<'static>>,
        defined_lookup: Option<u32>,
        (table, common): (class_lookup::Table, Option<class_lookup::Table>),
        verify_class: Option<u32>,
        missing_executable: Option<u32>,
    ) {
        let requested = if kind == Kind::Method { 3 } else { 2 };
        let length = requested + 1;
        let parameters = if kind == Kind::Constructor { 1 } else { 2 };
        let verify_first = classes.target_release() == 8;
        if verify_first && let Some(verify) = verify_class {
            layout.class_index(0, code);
            code.push(W::Call(verify));
        }
        if kind != Kind::Constructor {
            code.push(W::LocalGet(1));
            exceptions::check_nonnull(code, 1, layout.null);
            code.push(W::Drop);
        }
        layout.class_index(0, code);
        code.push(W::LocalSet(requested));
        if !verify_first && let Some(verify) = verify_class {
            code.extend([W::LocalGet(requested), W::Call(verify)]);
        }
        if let Some(defined_lookup) = defined_lookup {
            layout.dynamic_lookup(requested, code);
            code.extend([W::If(BlockType::Empty), W::LocalGet(0), W::LocalGet(1)]);
            if kind == Kind::Method {
                code.push(W::LocalGet(2));
            }
            code.extend([W::Call(defined_lookup), W::Return, W::End]);
        }
        if kind != Kind::Field {
            code.extend([
                W::LocalGet(parameters),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Else,
                W::LocalGet(parameters),
                W::RefCastNonNull(ARRAY_HEAP),
                W::ArrayLen,
                W::LocalSet(length),
                W::End,
            ]);
        }
        table.search(layout, kind, classes, &self.resolution, common, code);
        if kind == Kind::Field {
            exceptions::throw_new_with_message(layout.no_field, W::LocalGet(1), code);
        } else {
            code.extend([
                W::LocalGet(0),
                if kind == Kind::Constructor {
                    W::RefNull(NULL_REF)
                } else {
                    W::LocalGet(1)
                },
                W::LocalGet(parameters),
                W::Call(missing_executable.expect("linked missing executable diagnostic")),
                W::Unreachable,
            ]);
        }
    }

    fn metadata(
        &self,
        layout: Layout,
        operation: Operation,
        clone_defined_parameters: Option<u32>,
        table: Option<&metadata::Table>,
        code: &mut Vec<W<'static>>,
    ) -> Vec<ValType> {
        layout.member_id(code);
        code.push(W::LocalSet(1));
        let field = layout.member_types[Kind::Field as usize].0;
        defined::fields::metadata(field, operation, self.member_flags, code);
        if clone_defined_parameters.is_some() {
            for kind in [Kind::Method, Kind::Constructor] {
                let executable = layout.member_types[kind as usize].0;
                if let Operation::MemberAccessFlags(Some(location)) = operation {
                    defined::access_flags(executable, location, self.member_flags.unwrap(), code);
                } else {
                    defined::metadata(executable, operation, clone_defined_parameters, code);
                }
            }
        }
        if let Some(table) = table {
            code.extend([
                W::LocalGet(1),
                W::I32Const(self.members.len() as i32),
                W::I32GeU,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
            table.emit(operation, layout, self.member_flags, code)
        } else {
            code.push(W::Unreachable);
            vec![ValType::I32]
        }
    }

    pub fn metadata_dependencies(&self, operation: Operation, output: &mut Vec<u32>) {
        for member in &self.members {
            match operation {
                Operation::Name => output.push(member.name),
                Operation::Owner => output.push(member.owner_mirror),
                Operation::ReturnType => output.push(member.result_mirror),
                Operation::ParameterTypes => output.extend(&member.param_mirrors),
                _ => return,
            }
        }
    }
}

fn declared_ids(
    by_owner: &BTreeMap<(u32, Kind), BTreeMap<usize, u32>>,
    owner: u32,
    kind: Kind,
) -> impl Iterator<Item = u32> + Clone + '_ {
    by_owner
        .get(&(owner, kind))
        .into_iter()
        .flat_map(BTreeMap::values)
        .copied()
}

pub(super) fn method_object(
    kind: Kind,
    class: u32,
    id: u32,
    executable_factory: Option<u32>,
    code: &mut Vec<W<'static>>,
) {
    method_object_with_id(
        kind,
        class,
        W::I32Const(id as i32),
        executable_factory,
        code,
    );
}

pub(super) fn method_object_with_id(
    kind: Kind,
    class: u32,
    id: W<'static>,
    executable_factory: Option<u32>,
    code: &mut Vec<W<'static>>,
) {
    if let Some(factory) = executable_factory {
        code.extend([id, W::Call(factory)]);
        return;
    }
    code.extend([W::I32Const(0), id]);
    let refs = if kind == Kind::Field { 3 } else { 5 };
    code.extend(std::iter::repeat_n(W::RefNull(super::link::NULL_REF), refs));
    code.extend([W::I32Const(0), W::I32Const(0)]);
    code.push(W::StructNew(class));
}

fn preferred<R>(ids: &[u32], members: &[Member], classes: &Classes<R>) -> Vec<u32> {
    let mut chosen = Vec::<u32>::new();
    let mut slots = HashMap::new();
    for &id in ids {
        let member = &members[id as usize];
        let key = (member.reference.name.as_str(), member.params.as_slice());
        if let Some(&position) = slots.get(&key) {
            let old = &members[chosen[position] as usize];
            if let (Type::Reference(actual), Type::Reference(previous)) =
                (member.result, old.result)
                && actual != previous
                && classes.is_assignable(actual, previous)
            {
                chosen[position] = id;
            }
        } else {
            slots.insert(key, chosen.len());
            chosen.push(id);
        }
    }
    chosen
}

pub(super) fn builtin_signatures(builtin: Builtin) -> Vec<(String, String)> {
    let mut signatures = declared_signatures(builtin);
    // These overrides use shared reflection operations, but callers of
    // getDeclaredMethod and virtual classfile readers need the actual owner.
    if matches!(
        builtin,
        Builtin::Method | Builtin::ReflectConstructor | Builtin::Field | Builtin::Executable
    ) {
        for &(name, descriptor, _) in super::annotation::declarations::ACCESSORS {
            if matches!(name, "getAnnotation" | "getDeclaredAnnotations")
                || (name == "getAnnotationsByType"
                    && matches!(builtin, Builtin::Field | Builtin::Executable))
            {
                signatures.push((name.into(), descriptor.into()));
            }
        }
        if builtin != Builtin::Executable {
            signatures.push(("equals".into(), "(Ljava/lang/Object;)Z".into()));
            signatures.push(("setAccessible".into(), "(Z)V".into()));
        }
        if matches!(builtin, Builtin::Method | Builtin::ReflectConstructor) {
            signatures.extend(
                generic::signatures(Builtin::Executable)
                    .filter(|(name, _)| {
                        matches!(
                            *name,
                            "getGenericParameterTypes"
                                | "getGenericExceptionTypes"
                                | "getExceptionTypes"
                                | "getTypeParameters"
                        )
                    })
                    .map(|(name, descriptor)| (name.into(), descriptor.into())),
            );
            signatures.push((
                "getParameterAnnotations".into(),
                "()[[Ljava/lang/annotation/Annotation;".into(),
            ));
        }
    }
    signatures.extend(
        super::class_file::bridges::signatures(builtin)
            .map(|(name, desc)| (name.to_owned(), desc.to_owned())),
    );
    signatures
}

fn declared_signatures(builtin: Builtin) -> Vec<(String, String)> {
    fn methods<'a>(signatures: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
        signatures
            .filter(|(name, _)| !name.starts_with('<'))
            .map(|(name, descriptor)| (name.into(), descriptor.into()))
            .collect()
    }
    match builtin {
        Builtin::Sam(sam) if sam == super::sam::FUNCTION => {
            return methods(
                [
                    (sam.method, sam.descriptor),
                    ("identity", super::sam::FUNCTION_FACTORY),
                    ("compose", super::sam::FUNCTION_CHAIN),
                    ("andThen", super::sam::FUNCTION_CHAIN),
                ]
                .into_iter(),
            );
        }
        Builtin::Sam(sam) if sam == super::sam::COMPARATOR => {
            return methods(
                [(sam.method, sam.descriptor), ("equals", "(Ljava/lang/Object;)Z")]
                    .into_iter()
                    .chain(super::language::Method::signatures(builtin)),
            );
        }
        Builtin::ReflectArray => return methods(super::arrays::reflect::Method::signatures()),
        Builtin::Collections(class) => {
            return methods(collections::Method::signatures(class));
        }
        Builtin::Streams(class) => return methods(super::streams::Method::signatures(class)),
        Builtin::Base64(class) => {
            return methods(super::base64::Method::operation_signatures(class));
        }
        Builtin::Naming(class) => {
            return methods(super::naming::Method::operation_signatures(class));
        }
        Builtin::Unsupported(class) => return methods(super::unsupported::Method::operation_signatures(class)),
        Builtin::Prefs(class) => return methods(super::prefs::Method::operation_signatures(class)),
        Builtin::Beans(class) => return methods(super::beans::Method::signatures(class)),
        Builtin::Sql(super::sql::Class::Contract(contract)) => {
            return methods(contract.signatures());
        }
        Builtin::Sql(super::sql::Class::DriverManager) => {
            return methods(super::sql::manager::Method::signatures());
        }
        Builtin::Sql(class) => return methods(super::sql::Method::signatures(class)),
        Builtin::Xpath(class) => return methods(
            super::xpath::Method::signatures(class)
                .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
        ),
        builtin if builtin.is_standard_package() => {
            return methods(builtin.standard_signatures().unwrap().into_iter());
        }
        Builtin::Rest(class) => return methods(class.signatures()),
        Builtin::WebSocket(class) => return methods(super::websocket::Method::signatures(class)),
        Builtin::WebSocketServer(class) => return methods(super::websocket_server::Method::signatures(class)),
        Builtin::Jaxb(class) => return methods(super::jaxb::Method::signatures(class)),
        Builtin::BeanValidation(class) => return methods(super::bean_validation::Method::operation_signatures(class)),
        Builtin::Foreign(class) => {
            return methods(super::foreign::Method::signatures(class));
        }
        Builtin::Desktop(class) => {
            return methods(super::desktop::Method::signatures(class));
        }
        Builtin::ZipReader(class) if class != super::zip_reader::Class::Error => {
            return methods(super::zip_reader::Method::signatures(class));
        }
        Builtin::Compiler(class) => {
            return methods(super::compiler::Method::signatures(class));
        }
        Builtin::Annotation(super::annotation::Class::Jakarta(class)) => {
            return methods(class.signatures());
        }
        Builtin::Annotation(class) => {
            return methods(super::annotation::Method::operation_signatures(class));
        }
        Builtin::Generic(class) => {
            return methods(generic::types::Method::signatures(class));
        }
        Builtin::Services(class) => {
            return methods(super::services::Method::operation_signatures(class));
        }
        Builtin::Http(class) => {
            return methods(
                http::Method::signatures(class)
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::Concurrent(class) => {
            return methods(concurrent::Method::signatures(class));
        }
        Builtin::Servlet(class) => {
            return methods(
                servlet::Method::signatures(class)
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::Nio(class) => return methods(super::nio::Method::signatures(class)),
        Builtin::BufferedInputStream => {
            return methods(super::resource::buffered::Method::signatures());
        }
        Builtin::File => return methods(super::filesystem::Method::signatures()),
        Builtin::NioPath(class) => {
            return methods(super::filesystem::path::Method::signatures(class));
        }
        Builtin::CommandLine(class) => {
            return methods(super::command_line::Method::operation_signatures(class));
        }
        Builtin::IoException(class) => {
            return methods(super::exceptions::io::Method::signatures(class));
        }
        Builtin::Crypto(class) => {
            return methods(
                super::crypto::Method::signatures(class)
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::Document(class) => {
            return methods(
                super::documents::Method::signatures(class)
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::FormatError(error) => {
            return methods(
                super::standard::formatter::error_fields(error)
                    .iter()
                    .map(|&(name, descriptor, _)| (name, descriptor))
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::Formatter(class) => {
            return methods(
                super::formatter::Method::operation_signatures(class)
                    .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
            );
        }
        Builtin::PrintStream => return methods(super::print_stream::Method::signatures()),
        Builtin::StandardIo => return methods(super::standard_io::Method::signatures()),
        Builtin::Writer(class) => {
            return methods(super::writers::Method::signatures(class));
        }
        Builtin::StackTraceElement => return methods(super::stack_trace::Element::signatures()),
        Builtin::LoggingLevel => return methods(super::logging::Method::signatures()),
        Builtin::Logging(class) => {
            return methods(super::logging::jul::Operation::signatures(class));
        }
        Builtin::SystemLogging(class) => {
            return methods(super::logging::system::Method::signatures(class));
        }
        Builtin::Reference(class) => return methods(super::references::Method::signatures(class)),
        Builtin::ThreadLocal(class) => {
            return methods(super::threads::local::Method::signatures(class));
        }
        Builtin::ThreadBuilder(class) => {
            return methods(super::threads::builder::Method::signatures(class));
        }
        Builtin::Text(class) => return methods(super::text::Method::signatures(class)),
        Builtin::SecurityDomain(class) => {
            return methods(super::security_domain::Method::signatures(class));
        }
        Builtin::String => return methods(super::standard::StringMethod::signatures()),
        Builtin::StringBuilder => return methods(super::builder::Method::signatures()),
        Builtin::StringBuffer => return methods(super::builder::Method::buffer_signatures()),
        Builtin::StringJoiner => return methods(super::joiner::Method::signatures()),
        Builtin::Date => return methods(super::date::Method::signatures()),
        Builtin::Instant => return methods(super::instant::Method::signatures()),
        Builtin::Period | Builtin::ZonedDateTime(super::zoned_date_time::Class::PeriodImpl) => {
            return methods(super::period::Method::operation_signatures(builtin));
        }
        Builtin::ChronoField | Builtin::ChronoUnit | Builtin::ValueRange => {
            return methods(super::chrono::Method::signatures(builtin));
        }
        Builtin::TemporalAdjusters | Builtin::TemporalAdjusterValue => {
            return methods(super::chrono::adjusters::Method::signatures(builtin));
        }
        Builtin::WeekFields => {
            return methods(super::chrono::week_fields::Method::signatures(builtin));
        }
        Builtin::IsoField => {
            return methods(super::chrono::iso_field::Method::signatures(builtin));
        }
        Builtin::JulianField => {
            return methods(super::chrono::julian::Method::signatures(builtin));
        }
        Builtin::ComputedWeekField => {
            return methods(super::chrono::week_field::Method::signatures(builtin));
        }
        Builtin::IsoDateUnit => {
            return methods(super::chrono::week_unit::Method::signatures(builtin));
        }
        Builtin::LocalTime => {
            return methods(
                super::local_time::Method::operation_signatures(builtin)
                    .chain(super::period::Method::operation_signatures(builtin))
                    .chain(super::chrono::local::Method::signatures(builtin))
                    .chain(super::chrono::adjusters::Method::signatures(builtin)),
            );
        }
        Builtin::LocalDateTime | Builtin::ChronoLocalDateTime => {
            return methods(
                super::local_date_time::Method::operation_signatures(builtin)
                    .chain(super::period::Method::operation_signatures(builtin))
                    .chain(super::chrono::local::Method::signatures(builtin))
                    .chain(super::chrono::adjusters::Method::signatures(builtin)),
            );
        }
        Builtin::DateTimeParseException => {
            return methods(super::temporal::ParseMethod::signatures());
        }
        Builtin::Temporal(class) => {
            return methods(
                class
                    .methods()
                    .iter()
                    .copied()
                    .chain(super::period::Method::operation_signatures(builtin)),
            );
        }
        Builtin::Calendar(class) => return methods(super::calendar::Method::signatures(class)),
        Builtin::ClassFileApi(class) => {
            return methods(super::class_file::Method::operation_signatures(class));
        }
        Builtin::LegacyTimeZone(class) => {
            return methods(super::legacy_time_zone::Method::operation_signatures(class));
        }
        Builtin::LocalDate(class) => {
            return methods(
                super::local_date::Method::signatures(class)
                    .chain(super::period::Method::operation_signatures(builtin))
                    .chain(super::chrono::local::Method::signatures(builtin))
                    .chain(super::chrono::adjusters::Method::signatures(builtin)),
            );
        }
        Builtin::ZonedDateTime(class) => {
            return methods(super::zoned_date_time::Method::signatures(class));
        }
        Builtin::FilterInputStream | Builtin::DigestInputStream => {
            return methods(super::resource::filter::Method::signatures(builtin));
        }
        Builtin::FilterOutputStream | Builtin::BufferedOutputStream | Builtin::DigestOutputStream => {
            return methods(super::resource::output::Method::signatures(builtin));
        }
        Builtin::DataInputStream => {
            return methods(super::resource::data_input::Method::signatures());
        }
        Builtin::DataOutputStream => {
            return methods(super::resource::data_output::Method::signatures());
        }
        Builtin::ObjectInputStream => {
            return methods(super::resource::object_input::Method::signatures());
        }
        Builtin::ObjectOutputStream => {
            return methods(super::resource::object_output::Method::signatures());
        }
        Builtin::Process(class) => {
            return methods(super::process::Method::operation_signatures(class));
        }
        Builtin::Serialization(class) => {
            return methods(super::resource::serialization::Method::signatures(class));
        }
        Builtin::SequenceInputStream => {
            return methods(super::resource::sequence::Method::signatures());
        }
        Builtin::PushbackInputStream => {
            return methods(super::resource::data_input::pushback::Method::signatures());
        }
        Builtin::ThreadGroup => return methods(super::threads::group::Method::signatures()),
        Builtin::ThreadState => return methods(super::threads::Method::state_signatures()),
        Builtin::Proxy => return methods(super::proxy::Method::signatures()),
        Builtin::Class
        | Builtin::ClassLoader
        | Builtin::SecureClassLoader
        | Builtin::UrlClassLoader
        | Builtin::Thread => {
            let mut declarations = methods(super::resource::LoaderMethod::signatures(builtin));
            if builtin == Builtin::Thread {
                declarations.extend(methods(super::threads::Method::signatures()));
            }
            if builtin == Builtin::Class {
                declarations.extend(methods(generic::signatures(builtin)));
                declarations.extend(methods(
                    [
                        ("getField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;"),
                        (
                            "getDeclaredField",
                            "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
                        ),
                        ("getFields", "()[Ljava/lang/reflect/Field;"),
                        ("getDeclaredFields", "()[Ljava/lang/reflect/Field;"),
                        (
                            "getMethod",
                            "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                        ),
                        (
                            "getDeclaredMethod",
                            "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                        ),
                        ("getMethods", "()[Ljava/lang/reflect/Method;"),
                        ("getDeclaredMethods", "()[Ljava/lang/reflect/Method;"),
                        (
                            "getConstructor",
                            "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
                        ),
                        (
                            "getDeclaredConstructor",
                            "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
                        ),
                        ("getConstructors", "()[Ljava/lang/reflect/Constructor;"),
                        (
                            "getDeclaredConstructors",
                            "()[Ljava/lang/reflect/Constructor;",
                        ),
                    ]
                    .into_iter(),
                ));
                declarations.extend(methods(
                    super::annotation::declarations::ACCESSORS
                        .iter()
                        .map(|&(name, descriptor, _)| (name, descriptor)),
                ));
                declarations.push(("getEnumConstants".into(), "()[Ljava/lang/Object;".into()));
                declarations.push((
                    "getPermittedSubclasses".into(),
                    "()[Ljava/lang/Class;".into(),
                ));
                declarations.push((
                    "getRecordComponents".into(),
                    "()[Ljava/lang/reflect/RecordComponent;".into(),
                ));
            }
            return declarations;
        }
        Builtin::ReflectMember => {
            return methods(member::ACCESSORS.into_iter().chain([member::ACCESS_FLAGS]));
        }
        Builtin::Executable => {
            return methods(
                member::ACCESSORS
                    .into_iter()
                    .chain([
                        member::ACCESS_FLAGS,
                        ("toGenericString", "()Ljava/lang/String;"),
                        ("isVarArgs", "()Z"),
                        ("getParameterCount", "()I"),
                        ("getParameterTypes", "()[Ljava/lang/Class;"),
                        ("getParameters", "()[Ljava/lang/reflect/Parameter;"),
                        (
                            "getParameterAnnotations",
                            "()[[Ljava/lang/annotation/Annotation;",
                        ),
                    ])
                    .chain(generic::signatures(builtin)),
            );
        }
        Builtin::Field => {
            let mut declarations = methods(
                [
                    ("get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    ("set", "(Ljava/lang/Object;Ljava/lang/Object;)V"),
                    ("getType", "()Ljava/lang/Class;"),
                    ("toString", "()Ljava/lang/String;"),
                    ("toGenericString", "()Ljava/lang/String;"),
                    ("hashCode", "()I"),
                    ("isEnumConstant", "()Z"),
                    member::ACCESS_FLAGS,
                ]
                .into_iter()
                .chain(member::ACCESSORS)
                .chain(generic::signatures(builtin)),
            );
            for (suffix, primitive) in FIELD_PRIMITIVES {
                let descriptor = primitive.descriptor();
                declarations.push((
                    format!("get{suffix}"),
                    format!("(Ljava/lang/Object;){descriptor}"),
                ));
                declarations.push((
                    format!("set{suffix}"),
                    format!("(Ljava/lang/Object;{descriptor})V"),
                ));
            }
            return declarations;
        }
        Builtin::RecordComponent => {
            return methods(
                records::ACCESSORS
                    .into_iter()
                    .chain(
                        super::annotation::declarations::ACCESSORS
                            .iter()
                            .map(|&(name, descriptor, _)| (name, descriptor)),
                    )
                    .chain(generic::signatures(builtin)),
            );
        }
        Builtin::AccessibleObject => {
            return methods(
                super::annotation::declarations::ACCESSORS
                    .iter()
                    .map(|&(name, descriptor, _)| (name, descriptor))
                    .chain([
                        ("isAnnotationPresent", "(Ljava/lang/Class;)Z"),
                        ("canAccess", "(Ljava/lang/Object;)Z"),
                        ("setAccessible", "(Z)V"),
                        ("isAccessible", "()Z"),
                        ("trySetAccessible", "()Z"),
                        ("setAccessible", bulk::DESCRIPTOR),
                    ]),
            );
        }
        Builtin::ReflectParameter => {
            return methods(
                parameters::ACCESSORS
                    .into_iter()
                    .map(|(name, descriptor, _)| (name, descriptor))
                    .chain([("accessFlags", "()Ljava/util/Set;")])
                    .chain(generic::signatures(builtin)),
            );
        }
        Builtin::Url => return methods(super::resource::UrlMethod::signatures()),
        Builtin::UrlStreamHandler => {
            return methods(super::resource::UrlMethod::handler_signatures());
        }
        Builtin::UrlStreamHandlerFactory => {
            return methods(super::resource::UrlMethod::factory_signatures().into_iter());
        }
        Builtin::UrlDecoder | Builtin::UrlEncoder => {
            return methods(super::form_url::Method::signatures(
                builtin == Builtin::UrlEncoder,
            ));
        }
        Builtin::OutputStream | Builtin::NullOutputStream => {
            return methods(super::servlet::output::Method::standard_signatures(builtin));
        }
        Builtin::FileNameMap
        | Builtin::DefaultFileNameMap
        | Builtin::ContentHandler
        | Builtin::ContentHandlerFactory
        | Builtin::UrlConnection
        | Builtin::ArchiveUrlConnection
        | Builtin::JarUrlConnection
        | Builtin::ArchiveJarUrlConnection
        | Builtin::HttpUrlConnection
        | Builtin::LiveHttpUrlConnection
        | Builtin::LiveHttpsUrlConnection
        | Builtin::FileUrlConnection
        | Builtin::HttpUrlRequestOutputStream
        | Builtin::HttpRetryException => {
            return methods(super::resource::UrlMethod::connection_signatures(builtin));
        }
        _ => {}
    }
    if let Builtin::Sam(sam) = builtin {
        return methods(
            sam.parent
                .is_none()
                .then_some((sam.method, sam.descriptor))
                .into_iter()
                .chain(super::language::functional::Method::signatures(builtin))
                .chain(super::language::predicate::Method::signatures(builtin))
                .chain(
                    (sam == super::sam::INVOCATION_HANDLER)
                        .then_some(("invokeDefault", super::proxy::defaults::DESCRIPTOR)),
                ),
        );
    }
    let signatures: &[(&str, &str)] = match builtin {
        Builtin::Method => &[
            ("getDeclaringClass", "()Ljava/lang/Class;"),
            ("getModifiers", "()I"),
            ("getName", "()Ljava/lang/String;"),
            ("getParameterCount", "()I"),
            ("getParameterTypes", "()[Ljava/lang/Class;"),
            ("getReturnType", "()Ljava/lang/Class;"),
            ("hashCode", "()I"),
            ("toString", "()Ljava/lang/String;"),
            ("toGenericString", "()Ljava/lang/String;"),
            ("getDefaultValue", "()Ljava/lang/Object;"),
            ("isBridge", "()Z"),
            ("isDefault", "()Z"),
            ("isSynthetic", "()Z"),
            ("isVarArgs", "()Z"),
            (
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
            ),
        ],
        Builtin::ReflectConstructor => &[
            ("getDeclaringClass", "()Ljava/lang/Class;"),
            ("getModifiers", "()I"),
            ("getName", "()Ljava/lang/String;"),
            ("getParameterCount", "()I"),
            ("getParameterTypes", "()[Ljava/lang/Class;"),
            ("hashCode", "()I"),
            ("toString", "()Ljava/lang/String;"),
            ("toGenericString", "()Ljava/lang/String;"),
            ("isSynthetic", "()Z"),
            ("isVarArgs", "()Z"),
            ("newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;"),
        ],
        Builtin::Object => &[
            ("notify", "()V"),
            ("notifyAll", "()V"),
            ("wait", "()V"),
            ("wait", "(J)V"),
            ("wait", "(JI)V"),
            ("clone", "()Ljava/lang/Object;"),
            ("equals", "(Ljava/lang/Object;)Z"),
            ("finalize", "()V"),
            ("getClass", "()Ljava/lang/Class;"),
            ("hashCode", "()I"),
            ("toString", "()Ljava/lang/String;"),
        ],
        Builtin::Enum => &[
            ("clone", "()Ljava/lang/Object;"),
            ("equals", "(Ljava/lang/Object;)Z"),
            ("hashCode", "()I"),
            ("finalize", "()V"),
            ("describeConstable", "()Ljava/util/Optional;"),
            ("name", "()Ljava/lang/String;"),
            ("toString", "()Ljava/lang/String;"),
            ("ordinal", "()I"),
            ("getDeclaringClass", "()Ljava/lang/Class;"),
            ("compareTo", "(Ljava/lang/Enum;)I"),
            ("compareTo", "(Ljava/lang/Object;)I"),
            (
                "valueOf",
                "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
            ),
        ],
        Builtin::Record => &[
            ("equals", "(Ljava/lang/Object;)Z"),
            ("hashCode", "()I"),
            ("toString", "()Ljava/lang/String;"),
        ],
        Builtin::Language(super::language::Class::CharSequence) => {
            super::language::CHAR_SEQUENCE_METHODS
        }
        Builtin::System => &[
            ("arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V"),
            ("identityHashCode", "(Ljava/lang/Object;)I"),
            ("gc", "()V"),
            ("exit", "(I)V"),
            ("setIn", "(Ljava/io/InputStream;)V"),
            ("setOut", "(Ljava/io/PrintStream;)V"),
            ("setErr", "(Ljava/io/PrintStream;)V"),
            ("currentTimeMillis", "()J"),
            ("nanoTime", "()J"),
        ],
        Builtin::Closeable | Builtin::AutoCloseable => &[("close", "()V")],
        Builtin::Flushable => &[("flush", "()V")],
        Builtin::ByteArrayInputStream | Builtin::InputStream | Builtin::NullInputStream | Builtin::ArchiveInputStream => &[
            ("nullInputStream", "()Ljava/io/InputStream;"),
            ("read", "()I"),
            ("read", "([B)I"),
            ("read", "([BII)I"),
            ("readAllBytes", "()[B"),
            ("readNBytes", "(I)[B"),
            ("readNBytes", "([BII)I"),
            ("available", "()I"),
            ("skip", "(J)J"),
            ("skipNBytes", "(J)V"),
            ("transferTo", "(Ljava/io/OutputStream;)J"),
            ("close", "()V"),
            ("mark", "(I)V"),
            ("markSupported", "()Z"),
            ("reset", "()V"),
        ],
        Builtin::Wrapper(_) | Builtin::Number => &[
            ("intValue", "()I"),
            ("longValue", "()J"),
            ("floatValue", "()F"),
            ("doubleValue", "()D"),
            ("byteValue", "()B"),
            ("shortValue", "()S"),
            ("booleanValue", "()Z"),
            ("charValue", "()C"),
        ],
        _ => &[],
    };
    let mut methods = methods(
        signatures
            .iter()
            .copied()
            .filter(|&(name, descriptor)| {
                builtin != Builtin::ByteArrayInputStream
                    || super::resource::StreamMethod::byte_array(name, descriptor).is_some()
            })
            .chain(generic::signatures(builtin))
            .chain(super::language::Method::signatures(builtin))
            .chain(
                super::annotation::declarations::ACCESSORS
                    .iter()
                    .filter_map(|&(name, descriptor, _)| match builtin {
                        Builtin::Language(super::language::Class::Package) => {
                            Some((name, descriptor))
                        }
                        Builtin::Language(super::language::Class::Module)
                            if matches!(
                                name,
                                "getAnnotation" | "getAnnotations" | "getDeclaredAnnotations"
                            ) =>
                        {
                            Some((name, descriptor))
                        }
                        _ => None,
                    }),
            )
            .chain(super::exceptions::ThrowableMethod::signatures(builtin)),
    );
    if builtin == Builtin::Language(super::language::Class::Package) {
        methods.push(("isAnnotationPresent".into(), "(Ljava/lang/Class;)Z".into()));
    }
    if builtin == Builtin::System {
        methods.extend(
            super::logging::system::FACTORIES
                .iter()
                .map(|&(name, descriptor)| (name.into(), descriptor.into())),
        );
    }
    if let Builtin::Wrapper(primitive) = builtin
        && primitive.value().is_some()
    {
        methods.extend([
            ("hashCode".into(), "()I".into()),
            ("toString".into(), "()Ljava/lang/String;".into()),
            ("compareTo".into(), format!("(L{};)I", primitive.wrapper())),
            ("compare".into(), format!("({0}{0})I", primitive.descriptor())),
        ]);
        methods.extend(super::boxing::extra::Method::signatures(primitive)
            .filter(|(name, _)| *name != "<init>")
            .map(|(name, desc)| (name.into(), desc.into())));
        if let Some(typed) = primitive.constant_resolution() {
            methods.push(("describeConstable".into(), "()Ljava/util/Optional;".into()));
            methods.push(("resolveConstantDesc".into(), typed.into()));
            methods.push((
                "resolveConstantDesc".into(),
                "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;".into(),
            ));
        }
        methods.push(("valueOf".into(), primitive.factory_descriptor()));
        methods.push(("hashCode".into(), format!("({})I", primitive.descriptor())));
        methods.push((
            "toString".into(),
            format!("({})Ljava/lang/String;", primitive.descriptor()),
        ));
        if matches!(primitive, Primitive::Byte | Primitive::Short) {
            methods.push((
                "decode".into(),
                format!("(Ljava/lang/String;)L{};", primitive.wrapper()),
            ));
        }
        if matches!(primitive, Primitive::Int | Primitive::Long) {
            for name in [
                "toHexString",
                "toOctalString",
                "toBinaryString",
                "toUnsignedString",
            ] {
                methods.push((
                    name.into(),
                    format!("({})Ljava/lang/String;", primitive.descriptor()),
                ));
            }
            for name in ["toString", "toUnsignedString"] {
                methods.push((
                    name.into(),
                    format!("({}I)Ljava/lang/String;", primitive.descriptor()),
                ));
            }
        }
        let named_conversions: &[(&str, &str)] = match primitive {
            Primitive::Byte => &[
                ("parseByte", "(Ljava/lang/String;)B"),
                ("parseByte", "(Ljava/lang/String;I)B"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Byte;"),
                ("valueOf", "(Ljava/lang/String;I)Ljava/lang/Byte;"),
            ],
            Primitive::Short => &[
                ("parseShort", "(Ljava/lang/String;)S"),
                ("parseShort", "(Ljava/lang/String;I)S"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Short;"),
                ("valueOf", "(Ljava/lang/String;I)Ljava/lang/Short;"),
            ],
            Primitive::Int => &[
                ("signum", "(I)I"),
                ("parseInt", "(Ljava/lang/String;)I"),
                ("parseInt", "(Ljava/lang/String;I)I"),
                ("parseUnsignedInt", "(Ljava/lang/String;)I"),
                ("parseUnsignedInt", "(Ljava/lang/String;I)I"),
                ("parseInt", "(Ljava/lang/CharSequence;III)I"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Integer;"),
                ("valueOf", "(Ljava/lang/String;I)Ljava/lang/Integer;"),
                ("decode", "(Ljava/lang/String;)Ljava/lang/Integer;"),
                ("getInteger", "(Ljava/lang/String;)Ljava/lang/Integer;"),
                ("getInteger", "(Ljava/lang/String;I)Ljava/lang/Integer;"),
                (
                    "getInteger",
                    "(Ljava/lang/String;Ljava/lang/Integer;)Ljava/lang/Integer;",
                ),
            ],
            Primitive::Long => &[
                ("signum", "(J)I"),
                ("parseLong", "(Ljava/lang/String;)J"),
                ("parseLong", "(Ljava/lang/String;I)J"),
                ("parseUnsignedLong", "(Ljava/lang/String;)J"),
                ("parseUnsignedLong", "(Ljava/lang/String;I)J"),
                ("parseLong", "(Ljava/lang/CharSequence;III)J"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Long;"),
                ("valueOf", "(Ljava/lang/String;I)Ljava/lang/Long;"),
                ("decode", "(Ljava/lang/String;)Ljava/lang/Long;"),
                ("getLong", "(Ljava/lang/String;)Ljava/lang/Long;"),
                ("getLong", "(Ljava/lang/String;J)Ljava/lang/Long;"),
                (
                    "getLong",
                    "(Ljava/lang/String;Ljava/lang/Long;)Ljava/lang/Long;",
                ),
            ],
            Primitive::Boolean => &[
                ("parseBoolean", "(Ljava/lang/String;)Z"),
                ("getBoolean", "(Ljava/lang/String;)Z"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;"),
            ],
            Primitive::Float => &[
                ("parseFloat", "(Ljava/lang/String;)F"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Float;"),
                ("floatToIntBits", "(F)I"),
                ("floatToRawIntBits", "(F)I"),
                ("intBitsToFloat", "(I)F"),
                ("isFinite", "(F)Z"),
                ("isInfinite", "(F)Z"),
                ("isInfinite", "()Z"),
                ("isNaN", "(F)Z"),
                ("isNaN", "()Z"),
            ],
            Primitive::Double => &[
                ("parseDouble", "(Ljava/lang/String;)D"),
                ("valueOf", "(Ljava/lang/String;)Ljava/lang/Double;"),
                ("doubleToLongBits", "(D)J"),
                ("doubleToRawLongBits", "(D)J"),
                ("longBitsToDouble", "(J)D"),
                ("isFinite", "(D)Z"),
                ("isInfinite", "(D)Z"),
                ("isInfinite", "()Z"),
                ("isNaN", "(D)Z"),
                ("isNaN", "()Z"),
            ],
            _ => &[],
        };
        methods.extend(
            named_conversions
                .iter()
                .map(|&(name, descriptor)| (name.into(), descriptor.into())),
        );
        methods.extend(
            super::boxing::bits::Operation::signatures(primitive)
                .map(|(name, descriptor)| (name.into(), descriptor.into())),
        );
        methods.extend(
            super::boxing::Arithmetic::signatures(primitive)
                .map(|(name, descriptor)| (name.into(), descriptor.into())),
        );
        methods.extend(
            super::boxing::unsigned::Method::signatures(primitive)
                .map(|(name, descriptor)| (name.into(), descriptor.into())),
        );
        methods.push(("equals".into(), "(Ljava/lang/Object;)Z".into()));
    }
    methods
}
