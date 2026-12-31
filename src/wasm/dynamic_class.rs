//! Class file input for runtime definition through a Java class loader.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    io::{Cursor, Write},
    rc::Rc,
    sync::{Arc, OnceLock},
};

use anyhow::{Context, Result, ensure};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::archive_runtime::method_metadata::{
    ExecutableMetadata, FieldMetadata, Owner, Query as ReflectionQuery,
};
use crate::java::{
    JavaVersion,
    binary_archive::BinaryArchive,
    classfile::{
        AnnotationMetadata, ClassFile, ClassNesting, FINAL, MODULE, PRIVATE, PROTECTED, PUBLIC,
        STATIC,
    },
};

#[derive(Clone, Copy)]
pub enum CompileEntry<'a> {
    Class,
    ClassCallbacks(&'a BTreeMap<String, BuiltinVirtualCall>),
    Virtual(&'a BuiltinVirtualCall),
    BuiltinReflection(&'a BuiltinReflectiveMethod),
    Invocation(Invocation<'a>),
    Proxy(RuntimeProxy<'a>),
    /// Caller can throw ProxyConflict in the requesting image.
    CheckedProxy(RuntimeProxy<'a>),
    ProxyDefault(ProxyDefault<'a>),
    StaticField(usize),
    Metadata(ReflectionMetadata),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BuiltinReflectiveMethod {
    pub owner: String,
    pub name: String,
    pub descriptor: String,
}

impl BuiltinReflectiveMethod {
    pub fn uses_caller(&self, target: JavaVersion) -> bool {
        super::bytecode::link::builtin_reflection_uses_caller(self, target)
    }

    pub fn compile(
        &self,
        target: JavaVersion,
        caller: Option<&str>,
        abi: BuiltinAbi,
    ) -> Result<Vec<u8>> {
        let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
        let archive = BinaryArchive::open(jar, target, false)?;
        super::bytecode::link::compile_builtin_reflection(archive, target, self, caller, abi)
    }

    pub(crate) fn reference(&self) -> crate::java::classfile::MethodRef {
        crate::java::classfile::MethodRef {
            class: self.owner.clone(),
            name: self.name.clone(),
            descriptor: self.descriptor.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ReflectionMetadata {
    Class(ClassMetadata),
    ClassAnnotations,
    RecordComponentAnnotations,
    Field {
        position: usize,
        metadata: FieldMetadata,
    },
    Executable {
        position: usize,
        metadata: ExecutableMetadata,
    },
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(i32)]
pub enum ClassMetadata {
    GenericSuperclass,
    GenericInterfaces,
    TypeParameters,
    AnnotatedSuperclass,
    AnnotatedInterfaces,
    RecordComponents,
    RecordComponentType,
    AnnotatedRecordComponentType,
}

impl ClassMetadata {
    pub fn from_id(id: i32) -> Option<Self> {
        [
            Self::GenericSuperclass,
            Self::GenericInterfaces,
            Self::TypeParameters,
            Self::AnnotatedSuperclass,
            Self::AnnotatedInterfaces,
            Self::RecordComponents,
            Self::RecordComponentType,
            Self::AnnotatedRecordComponentType,
        ]
        .into_iter()
        .find(|&query| query as i32 == id)
    }

    pub fn indexed(self) -> bool {
        matches!(
            self,
            Self::RecordComponentType | Self::AnnotatedRecordComponentType
        )
    }

    pub const EXPORT: &str = "unjw.reflection/class";
}

pub fn reflection_export(owner: Owner, query: ReflectionQuery) -> String {
    format!("unjw.reflection/{}/{}", owner.class(), query as i32)
}

pub fn component_annotation_export(query: ReflectionQuery) -> String {
    format!("unjw.reflection/record-component/{}", query as i32)
}

pub fn class_annotation_export(query: ReflectionQuery) -> String {
    format!("unjw.reflection/class-annotation/{}", query as i32)
}

pub type LinkedFinalMethods = std::collections::BTreeMap<i32, FinalMethodClass>;

#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
pub enum BuiltinAbi {
    #[default]
    Legacy,
    Portable,
    SharedMirrors,
    SharedState,
    /// Auxiliary images must resolve the same optional API as their caller.
    SharedStateWithTelemetry,
}

pub struct BuiltinStaticField {
    pub declaring: &'static str,
    pub flags: u16,
}

impl BuiltinStaticField {
    pub fn lookup(target: JavaVersion, base: &str, name: &str, descriptor: &str) -> Option<Self> {
        super::bytecode::link::builtin_static_field(target, base, name, descriptor)
    }

    pub fn compile(
        &self,
        target: JavaVersion,
        name: &str,
        descriptor: &str,
        abi: BuiltinAbi,
    ) -> Result<Vec<u8>> {
        let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
        let archive = BinaryArchive::open(jar, target, false)?;
        let reference = crate::java::classfile::FieldRef {
            class: self.declaring.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        };
        super::bytecode::link::compile_builtin_static_field(archive, target, reference, abi)
    }
}

/// Logical WasmGC payload slot for an inherited instance field. The optional
/// identity-hash header is handled by the runtime's payload accessors.
pub struct BuiltinInstanceField {
    pub declaring: &'static str,
    pub position: usize,
    pub flags: u16,
    pub caller_is_subclass: bool,
}

pub fn builtin_instance_field(
    target: JavaVersion,
    superclass: &str,
    caller_superclass: Option<&str>,
    name: &str,
    descriptor: &str,
) -> Result<Option<BuiltinInstanceField>> {
    let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    super::bytecode::link::inherited_builtin_field(
        archive,
        target,
        superclass,
        caller_superclass,
        name,
        descriptor,
    )
}

pub fn compile_builtin_dispatch(
    target: JavaVersion,
    actual: &str,
    owner: &str,
    name: &str,
    descriptor: &str,
    interface: bool,
    builtin_abi: BuiltinAbi,
) -> Result<Vec<u8>> {
    let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    super::bytecode::link::compile_builtin_dispatch(
        archive,
        target,
        actual,
        owner,
        name,
        descriptor,
        interface,
        builtin_abi,
    )
}

pub fn compile_resolution_throwable(
    target: JavaVersion,
    name: &str,
    has_message: bool,
    abi: BuiltinAbi,
) -> Result<Vec<u8>> {
    let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    super::bytecode::link::compile_resolution_throwable(archive, target, name, has_message, abi)
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct FinalMethodClass {
    pub name: String,
    pub methods: Vec<(String, String, bool)>,
}

pub fn required_override_package(access: u16, name: &str) -> Option<bool> {
    (access & FINAL != 0 && can_override(access, name))
        .then_some(access & (PUBLIC | PROTECTED) == 0)
}

pub fn missing_field_message(release: u16, owner: &str, name: &str, descriptor: &str) -> String {
    if release < 21 {
        name.to_owned()
    } else {
        let field_type = descriptor_type_name(descriptor);
        format!("Class {owner} does not have member field '{field_type} {name}'")
    }
}

pub fn final_override_message(
    release: u16,
    child: &str,
    owner: &str,
    name: &str,
    descriptor: &str,
) -> String {
    let child = child.replace('/', ".");
    let method = if release == 8 {
        format!("{name}.{descriptor}")
    } else {
        let owner = owner.replace('/', ".");
        format!("{owner}.{name}{descriptor}")
    };
    format!("class {child} overrides final method {method}")
}

pub(crate) fn can_override(access: u16, name: &str) -> bool {
    access & (PRIVATE | STATIC) == 0 && !name.starts_with('<')
}

pub const CLASS_ID_BASE: i32 = 1 << 30;
pub const SHARED_MIRROR_BASE: i32 = 1 << 29;
pub const PROXY_MIRROR_BASE: i32 = 1 << 28;
pub const PROXY_NAMESPACE: &str = "unjw.proxy-namespace";
pub const PROXY_ORIGIN: u32 = 1;
pub const FIELD_ID_LIMIT: i32 = -(1 << 30);
// A transient Field with this ID accesses storage in its originating Wasm image.
pub const BUILTIN_FIELD_ID: i32 = FIELD_ID_LIMIT;
pub const BUILTIN_METHOD_ID: i32 = i32::MAX;
// QueryDefinedMethods uses bit zero for public lookup.
pub const JAVA8_PUBLIC_LOOKUP: i32 = 2;
/// Look up an exact JVM descriptor, including its result type.
pub const SPECIAL_LOOKUP: i32 = 4;
/// The declaration callback accepts the requested descriptor as a second argument.
pub const FILTER_DECLARATIONS: i32 = 8;
pub const METHOD_OWNER: u32 = 3;
pub const METHOD_NAME: u32 = 4;
pub const METHOD_PARAMETERS: u32 = 5;
pub const METHOD_RETURN: u32 = 6;
pub const MIRROR_ID: u32 = 3;
pub const MIRROR_PACKAGE_PREFIX: u32 = 1;
pub const MIRROR_MODULE: u32 = 4;
pub const MIRROR_NAME: u32 = 2;
pub const MIRROR_FLAGS: u32 = 5;
pub const MIRROR_KIND: u32 = 6;
pub const MIRROR_COMPONENT: u32 = 8;
pub const MIRROR_SUPERCLASS: u32 = 11;
pub const MIRROR_LOADER: u32 = 12;
pub const MIRROR_SIMPLE_NAME: u32 = 13;
pub const MIRROR_PACKAGE: u32 = 14;
pub const MIRROR_MODIFIERS: u32 = 17;
pub const THROWABLE_CAUSE: u32 = 0;
pub const THROWABLE_DETAIL: u32 = 2;
pub const CLASS_LOADER_SCOPE: u32 = 0;
pub const CLASS_LOADER_NAME: u32 = 3;

pub const LAMBDA_PROXY_HANDLER: &str = "unjw/internal/LambdaProxyHandler";
pub const HANDLE_PROXY_HANDLER: &str = "unjw/internal/MethodHandleProxyHandler";
pub const SYSTEM_LOADER_GLOBAL: &str = "java/lang/ClassLoader/system";
pub const PLATFORM_LOADER_GLOBAL: &str = "java/lang/ClassLoader/platform";
pub const ABSTRACT_ACCESS: u16 = crate::java::classfile::ABSTRACT;
pub const INTERFACE_ACCESS: u16 = crate::java::classfile::INTERFACE;
pub const PUBLIC_ACCESS: u16 = PUBLIC;
pub const PRIVATE_ACCESS: u16 = PRIVATE;
pub const PROTECTED_ACCESS: u16 = PROTECTED;
pub const FINAL_ACCESS: u16 = FINAL;
pub const STATIC_ACCESS: u16 = STATIC;
pub const PUBLIC_DECLARING_CLASS: i32 = 1 << 16;
pub const DECLARING_CLASS_MAJOR_SHIFT: i32 = 17;
pub const PARAMETER_NAME_PRESENT: i32 = 1 << 16;
pub const PRIMITIVE_DESCRIPTORS: &[u8] = b"ZBSCIJFD";
pub const INITIALIZER: &str = "unjw.initialize-defined-class";
pub const OBJECT_ALLOCATOR: &str = "unjw.allocate-defined-object";
pub const CONSTRUCTOR_MODULE: &str = "unjw.defined-constructor";
pub const CONSTRUCTOR_ACCESS: &str = "unjw.check-constructor-access";
pub const MISSING_CONSTRUCTOR: i32 = 1;
pub const INACCESSIBLE_CONSTRUCTOR: i32 = 2;
pub const CONSTRUCTOR_LOADER_CONSTRAINT: i32 = 3;
pub const FIELD_MODULE: &str = "unjw.symbolic-field";
pub const THROW_FIELD_LINKAGE: &str = "unjw.throw-field-linkage";
pub const INVOCATION_MODULE: &str = "unjw.symbolic-invocation";
pub const INVOCATION_ENTRY: &str = "unjw.invoke-symbolic-method";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InvocationKind {
    Static,
    Special,
    Virtual,
    Interface,
}

impl InvocationKind {
    pub fn is_static(self) -> bool {
        self == Self::Static
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Static => "invokestatic",
            Self::Special => "invokespecial",
            Self::Virtual => "invokevirtual",
            Self::Interface => "invokeinterface",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Static, Self::Special, Self::Virtual, Self::Interface]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

#[derive(Clone, Copy)]
pub struct Invocation<'a> {
    pub kind: InvocationKind,
    pub symbolic: i32,
    pub actual: Option<i32>,
    pub synthetic: bool,
    pub name: &'a str,
    pub descriptor: &'a str,
    pub interface: bool,
}

pub const RUNTIME_PROXY_FACTORY: &str = "unjw.runtime-proxy-factory";
pub const RUNTIME_PROXY_TYPES: &str = "unjw.runtime-proxy-types";
pub const PROXY_DEFAULT_ENTRY: &str = "unjw.proxy-default";

#[derive(Clone, Copy)]
pub struct ProxyDefault<'a> {
    pub name: &'a str,
    pub descriptor: &'a str,
}

pub fn compile_builtin_proxy_default(
    target: JavaVersion,
    owner: &str,
    method: ProxyDefault<'_>,
    abi: BuiltinAbi,
) -> Result<Vec<u8>> {
    let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    super::bytecode::link::compile_builtin_proxy_default(archive, target, owner, method, abi)
}

#[derive(Clone)]
pub enum ProxyInterface {
    Linked(i32),
    Builtin(String),
}

/// Extra declarations that distinguish a runtime lambda from a standard proxy.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct LambdaShape {
    pub bridges: Vec<(String, String)>,
    pub serializable: bool,
    pub owner: String,
}

#[derive(Debug)]
pub struct ProxyConflict(pub String);

impl std::fmt::Display for ProxyConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ProxyConflict {}

#[derive(Clone, Copy)]
pub struct RuntimeProxy<'a> {
    pub interfaces: &'a [ProxyInterface],
    pub lambda: Option<&'a LambdaShape>,
    pub ordinal: usize,
}

pub fn compile_builtin_proxy(target: JavaVersion, proxy: RuntimeProxy<'_>) -> Result<Vec<u8>> {
    compile_builtin_proxy_with_diagnostics(target, proxy, false, BuiltinAbi::SharedState)
}

/// New callers can report incompatible return types without instantiating a proxy image.
pub fn compile_builtin_proxy_with_diagnostics(
    target: JavaVersion,
    proxy: RuntimeProxy<'_>,
    checked: bool,
    abi: BuiltinAbi,
) -> Result<Vec<u8>> {
    let jar = ZipWriter::new(Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    super::bytecode::link::compile_builtin_proxy(archive, target, proxy, checked, abi)
}

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum FieldError {
    Missing,
    Inaccessible,
    LoaderConstraint,
    WrongKind,
    NullReceiver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldOperation {
    GetField,
    PutField,
    GetStatic,
    PutStatic,
}

impl FieldOperation {
    pub fn new(is_static: bool, write: bool) -> Self {
        match (is_static, write) {
            (false, false) => Self::GetField,
            (false, true) => Self::PutField,
            (true, false) => Self::GetStatic,
            (true, true) => Self::PutStatic,
        }
    }

    pub fn is_static(self) -> bool {
        matches!(self, Self::GetStatic | Self::PutStatic)
    }

    pub fn write(self) -> bool {
        matches!(self, Self::PutField | Self::PutStatic)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::GetField => "getfield",
            Self::PutField => "putfield",
            Self::GetStatic => "getstatic",
            Self::PutStatic => "putstatic",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::GetField,
            Self::PutField,
            Self::GetStatic,
            Self::PutStatic,
        ]
        .into_iter()
        .find(|operation| operation.name() == name)
    }
}

pub fn constructor_export(descriptor: &str) -> String {
    format!("unjw.construct/{descriptor}")
}

pub const RESOLVE_LINKAGE_CLASS: &str = "unjw.resolve-linkage-class";
// The order is shared by the archive exports and the late compiler's mask.
pub const SHARED_PROVIDER_EXPORTS: [&str; 7] = [
    "unjw.text.break",
    "unjw.text.collator",
    "unjw.text.date",
    "unjw.text.date-symbols",
    "unjw.text.decimal-symbols",
    "unjw.text.number",
    "unjw.bundle.control",
];
pub const RESOLVE_ARCHIVE_CLASS: &str = "unjw.resolve-archive-class";
pub const ARCHIVE_CLASS_ANNOTATIONS: &str = "unjw.archive-class-annotations";
pub const VERIFY_HANDLER_TYPE: &str = "unjw.verify-handler-type";
pub const LOAD_VERIFICATION_CLASS: &str = "unjw.load-verification-class";
pub const LOAD_SYMBOLIC_CLASS: &str = "unjw.load-symbolic-class";
pub const RESOLUTION_THROWABLE: &str = "unjw.resolution-throwable";
pub const THROW_VERIFY_ERROR: &str = "unjw.throw-verify-error";
pub const CLASS_DATA_ELEMENT: &str = "unjw.class-data-element";
pub const STATE_MODULE: &str = "unjw.defined-class-state";
pub const BUILTIN_STATE_MODULE: &str = "unjw.builtin-state";
pub const SYNTHETIC_TRANSFERS: &str = "synthetic-transfers";
pub const REGISTERED_RECEIVERS: &str = "registered-receivers";
pub const SYNTHETIC_PROBE_MODULE: &str = "unjw.synthetic-receiver";
// Nonzero like an ordinary synthetic target, but Runnable.run can dispatch
// directly when the method belongs to the calling Wasm instance.
pub const LOCAL_RUNNABLE: i32 = 2;
pub const SYNTHETIC_INVOKE_MODULE: &str = "unjw.synthetic-dispatch";
pub const EXCEPTION_TAG: &str = "exception";
pub const THREAD_CALLBACK: &str = "java/lang/Thread/callback";
pub const THREAD_PAUSE_TAG: &str = "thread-pause";
pub const DISPATCH_MODULE: &str = "unjw.defined-class-dispatch";
pub const THROWABLE_NAME: &str = "unjw.defined-throwable-name";
pub const OBJECT_CLASS: &str = "unjw.object-class";
pub const PORTABLE_BUILTINS: &str = "unjw.portable-builtins";
pub const SHARED_CLASS_MIRRORS: &str = "unjw.shared-class-mirrors-v1";
pub const SHARED_BUILTIN_STATE: &str = "unjw.shared-builtin-state-v1";

/// Objects whose operations depend on the originating archive's resource table.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResourceReceiver {
    Loader,
    Enumeration,
    Url,
    Connection,
}

pub struct LoaderCallback {
    pub receiver: ResourceReceiver,
    pub name: &'static str,
    pub descriptor: &'static str,
    pub export: &'static str,
    pub result: Option<ResourceReceiver>,
}

/// A returned cursor, URL or connection retains the same deployment as its
/// producer. Match the full descriptor so overloads use the correct Wasm ABI.
pub const LOADER_CALLBACKS: &[LoaderCallback] = {
    use ResourceReceiver::*;
    const fn callback(
        receiver: ResourceReceiver,
        name: &'static str,
        descriptor: &'static str,
        export: &'static str,
        result: Option<ResourceReceiver>,
    ) -> LoaderCallback {
        LoaderCallback {
            receiver,
            name,
            descriptor,
            export,
            result,
        }
    }
    &[
        callback(
            Loader,
            "getResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
            "unjw.loader.stream",
            None,
        ),
        callback(
            Loader,
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            "unjw.loader.resource",
            Some(Url),
        ),
        callback(
            Loader,
            "getResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            "unjw.loader.resources",
            Some(Enumeration),
        ),
        #[cfg(feature = "native-access")]
        callback(
            Loader,
            "findLibrary",
            "(Ljava/lang/String;)Ljava/lang/String;",
            "unjw.loader.find-library",
            None,
        ),
        callback(
            Loader,
            "findResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            "unjw.loader.find-resource",
            Some(Url),
        ),
        callback(
            Loader,
            "findResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            "unjw.loader.find-resources",
            Some(Enumeration),
        ),
        callback(
            Loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            "unjw.loader.load",
            None,
        ),
        callback(
            Loader,
            "loadClass",
            "(Ljava/lang/String;Z)Ljava/lang/Class;",
            "unjw.loader.resolve",
            None,
        ),
        callback(
            Enumeration,
            "hasMoreElements",
            "()Z",
            "unjw.loader.has-more",
            None,
        ),
        callback(
            Enumeration,
            "nextElement",
            "()Ljava/lang/Object;",
            "unjw.loader.next",
            Some(Url),
        ),
        callback(
            Url,
            "openStream",
            "()Ljava/io/InputStream;",
            "unjw.loader.url-stream",
            None,
        ),
        callback(
            Url,
            "openConnection",
            "()Ljava/net/URLConnection;",
            "unjw.loader.url-connection",
            Some(Connection),
        ),
        callback(
            Url,
            "getPath",
            "()Ljava/lang/String;",
            "unjw.loader.url-path",
            None,
        ),
        callback(
            Url,
            "getFile",
            "()Ljava/lang/String;",
            "unjw.loader.url-file",
            None,
        ),
        callback(
            Url,
            "getProtocol",
            "()Ljava/lang/String;",
            "unjw.loader.url-protocol",
            None,
        ),
        callback(
            Url,
            "toExternalForm",
            "()Ljava/lang/String;",
            "unjw.loader.url-external",
            None,
        ),
        callback(
            Url,
            "toString",
            "()Ljava/lang/String;",
            "unjw.loader.url-string",
            None,
        ),
        callback(
            Connection,
            "getInputStream",
            "()Ljava/io/InputStream;",
            "unjw.loader.connection-stream",
            None,
        ),
        callback(
            Connection,
            "getContentLength",
            "()I",
            "unjw.loader.connection-length",
            None,
        ),
        callback(
            Connection,
            "getContentLengthLong",
            "()J",
            "unjw.loader.connection-long-length",
            None,
        ),
        callback(Connection, "connect", "()V", "unjw.loader.connect", None),
        callback(
            Connection,
            "getURL",
            "()Ljava/net/URL;",
            "unjw.loader.connection-url",
            Some(Url),
        ),
    ]
};

pub const STANDARD_STREAM_DELEGATE: &str = "unjw.standard-stream-delegate";
pub const BUILTIN_RECEIVER_MODULE: &str = "unjw.builtin-receiver";
pub const VIRTUAL_RECEIVER_MODULE: &str = "unjw.virtual-builtin-receiver";
pub const BUILTIN_RECEIVER_ID: i32 = -1;
pub const BUILTIN_DISPATCH_MODULE: &str = "unjw.builtin-dispatch";
/// One host entry for an open virtual call. The registered mirror selects
/// the portable implementation or the defining application image.
pub const VIRTUAL_DISPATCH_MODULE: &str = "unjw.virtual-dispatch";
pub const APPLICATION_BUILTIN_DISPATCH_MODULE: &str = "unjw.application-builtin-dispatch";
pub const BUILTIN_DISPATCH_ENTRY: &str = "unjw.invoke-builtin";
pub const UNBOX_ARGUMENT: &str = "unjw.unbox-defined-argument";
pub const REMAP_SERVLET: i32 = 1;
pub const INSTANCE_MEMBERS: i32 = 2;
pub const HIDDEN: i32 = 4;
// The prepare-defined-class ABI expects a non-null array even on invalid input.
pub const NULL_CLASS_BYTES: i32 = 8;
// Hidden classes have no canonical name. This slot holds a nest host, or a
// two-element array when the hidden class also has class data.
pub const MIRROR_CANONICAL_NAME: u32 = 16;
pub const HIDDEN_NEST_HOST: u32 = 0;
pub const HIDDEN_CLASS_DATA: u32 = 1;
pub const FORMAT: i32 = 1;
pub const VERSION: i32 = 2;
pub const WRONG_NAME: i32 = 3;
pub const PROHIBITED: i32 = 4;
pub const NULL_INPUT: i32 = 5;
pub const BAD_REGION: i32 = 6;
pub const BAD_ARGUMENT: i32 = 1;
pub(crate) const RECORD_CLASS_KIND: i32 = 1;
pub const SEALED_CLASS_KIND: i32 = 2;
pub(crate) const MEMBER_CLASS_KIND: i32 = 4;
pub(crate) const LOCAL_CLASS_KIND: i32 = 8;
pub(crate) const ANONYMOUS_CLASS_KIND: i32 = 16;
pub const HIDDEN_CLASS_KIND: i32 = 32;
// The runtime proxy callback also receives the offending class and loader.
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum ProxyRejection {
    Argument = 0,
    Access = 1,
    NotInterface = 2,
    Duplicate = 3,
    Hidden = 4,
    Sealed = 5,
    Invisible = 6,
    PrivateLoader = 7,
    PrivatePackage = 8,
    ModuleAccess = 9,
    ReturnConflict = 10,
}

pub const PROXY_CLASS_KIND: i32 = 64;
pub(crate) const LAMBDA_CLASS_KIND: i32 = 128;
// Registration belongs to the defining Class, including across Wasm images.
pub(crate) const PARALLEL_LOADER_KIND: i32 = 256;
pub const UNLINKED: i32 = 2;
pub const INSTANTIATION: i32 = 3;
pub const BODY_EXCEPTION: i32 = 32;
pub const INITIALIZATION_EXCEPTION: i32 = 64;
pub(crate) const ANNOTATION_DECLARED: i32 = 1;
pub(crate) const ANNOTATION_RUNTIME: i32 = 2;
pub(crate) const ANNOTATION_INHERITED: i32 = 4;
pub(crate) const ANNOTATION_MALFORMED: i32 = -1;
pub const EXCEPTION_CLASSES: &[&str] = &[
    "java.lang.RuntimeException",
    "java.lang.ArithmeticException",
    "java.lang.IllegalArgumentException",
    "java.lang.IllegalStateException",
    "java.lang.NullPointerException",
    "java.lang.AssertionError",
    "java.lang.ExceptionInInitializerError",
    "java.lang.NoClassDefFoundError",
    "java.lang.IndexOutOfBoundsException",
    "java.lang.ArrayIndexOutOfBoundsException",
    "java.lang.UnsupportedOperationException",
    "java.lang.ClassCastException",
    "java.lang.ArrayStoreException",
    "java.lang.NegativeArraySizeException",
    "java.lang.Throwable",
    "java.lang.LinkageError",
    "java.lang.VerifyError",
];

pub(crate) fn nesting_flags(file: &ClassFile) -> i32 {
    if file.enclosing_method.is_some() {
        if file.simple_name.is_empty() {
            ANONYMOUS_CLASS_KIND
        } else {
            LOCAL_CLASS_KIND
        }
    } else if matches!(file.nesting, ClassNesting::Member { .. }) {
        MEMBER_CLASS_KIND
    } else {
        0
    }
}

pub fn binding_member(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut member = String::with_capacity(64);
    for &byte in digest {
        member.push(char::from(HEX[usize::from(byte >> 4)]));
        member.push(char::from(HEX[usize::from(byte & 15)]));
    }
    member
}

pub struct Class {
    bytes: Vec<u8>,
    file: ClassFile,
    annotation_metadata: OnceLock<Option<AnnotationMetadata>>,
    target: JavaVersion,
    preview: bool,
    remap: bool,
    instance_members: bool,
    shared_providers: u8,
    nominal_name: Option<String>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct TypeIdentity {
    pub id: i32,
    pub loader: usize,
    pub archive: Option<[u8; 32]>,
    pub hidden_nest_host: Option<i32>,
}

#[derive(Clone, Copy)]
pub struct LinkedClass<'a> {
    pub class: &'a Class,
    pub identity: TypeIdentity,
    pub dispatch: bool,
    pub supertypes: &'a [i32],
}

// The same virtual signature can have different targets for two providers.
pub fn provider_callback_export(class: &[u8; 32], key: &str) -> String {
    format!("unjw.provider/{}/{key}", binding_member(class))
}

pub fn callback_export(key: &str) -> String {
    format!("unjw.callback/{key}")
}

#[derive(Clone)]
pub struct BuiltinVirtualCall {
    pub owner: String,
    pub name: String,
    pub descriptor: String,
    pub interface: bool,
}

pub type ClassBindings = HashMap<i32, HashMap<String, Option<i32>>>;

#[derive(Default)]
pub(crate) struct ResolutionRequests {
    pub names: RefCell<BTreeSet<(i32, String)>>,
    pub failures: HashMap<i32, HashSet<String>>,
}

#[derive(Clone, Default)]
pub(crate) struct LinkedNames {
    qualified: HashMap<i32, String>,
    hidden: HashSet<i32>,
    pub originals: HashMap<String, String>,
    pub sources: HashMap<String, Arc<HashMap<String, String>>>,
}

impl LinkedNames {
    fn new(classes: &[LinkedClass<'_>], bindings: &ClassBindings) -> Self {
        let mut names = Self::default();
        let mut seen = HashSet::new();
        let mut collisions = HashSet::new();
        let classes_by_id: HashMap<_, _> = classes
            .iter()
            .map(|entry| (entry.identity.id, entry.class.name()))
            .collect();
        names.hidden = classes
            .iter()
            .filter(|entry| entry.class.is_hidden())
            .map(|entry| entry.identity.id)
            .collect();
        for (&id, &name) in &classes_by_id {
            if names.hidden.contains(&id) {
                continue;
            }
            if !seen.insert(name) {
                collisions.insert(name);
            }
        }
        for (name, target) in bindings.values().flatten() {
            if target.is_none() && seen.contains(name.as_str()) {
                collisions.insert(name);
            }
        }
        for entry in classes {
            let id = entry.identity.id;
            let name = entry.class.name();
            if entry.class.is_hidden() {
                let qualified = entry.class.verification_name().to_owned();
                names.originals.insert(qualified.clone(), name.into());
                names.qualified.insert(id, qualified);
            } else if collisions.contains(name) {
                // A dot is forbidden inside a JVM internal class name. The
                // compiler's aliases stay private and retain the JVM package.
                let qualified = format!("{name}.unjw.{id}");
                names.originals.insert(qualified.clone(), name.into());
                names.qualified.insert(id, qualified);
            }
        }
        for entry in classes {
            let id = entry.identity.id;
            let mut mapping = HashMap::new();
            let local = std::iter::once(id).chain(entry.supertypes.iter().copied());
            for target in local {
                if !names.hidden.contains(&target)
                    && let Some(qualified) = names.qualified.get(&target)
                {
                    mapping.insert(classes_by_id[&target].into(), qualified.clone());
                }
            }
            for (name, target) in bindings.get(&id).into_iter().flatten() {
                if let Some(qualified) = target
                    .filter(|target| !names.hidden.contains(target))
                    .and_then(|target| names.qualified.get(&target))
                {
                    mapping.insert(name.clone(), qualified.clone());
                }
            }
            if !mapping.is_empty() {
                names
                    .sources
                    .insert(names.class(entry).into(), Arc::new(mapping));
            }
        }
        names
    }

    pub fn class<'a>(&'a self, entry: &'a LinkedClass<'_>) -> &'a str {
        self.qualified
            .get(&entry.identity.id)
            .map_or_else(|| entry.class.name(), String::as_str)
    }

    pub fn is_hidden(&self, id: i32) -> bool {
        self.hidden.contains(&id)
    }
}

pub fn special_export(id: i32, name: &str, descriptor: &str) -> String {
    format!("unjw.special/{id}/{name}{descriptor}")
}

pub fn method_export(id: i32, name: &str, descriptor: &str) -> String {
    format!("{id}/{name}{descriptor}")
}

pub fn field_export(id: i32, index: usize, write: bool) -> String {
    format!(
        "unjw.field/{id}/{index}/{}",
        if write { "set" } else { "get" }
    )
}

pub fn archive_method_export(key: &[u8; 32], name: &str, descriptor: &str) -> String {
    format!("{}/{name}{descriptor}", binding_member(key))
}

pub fn archive_global_export(key: &[u8; 32], field: &str) -> String {
    format!("unjw.class-state/{}/{field}", binding_member(key))
}

/// The suffix identifies a definition, even when several share the same bytes.
pub(crate) fn hidden_binary_name(internal: &str, id: i32) -> String {
    format!("{}/0x{id:x}", internal.replace('/', "."))
}

/// HotSpot 11 reports the classfile name before the requested internal name.
pub fn wrong_name_message(target: JavaVersion, requested: &str, declared: &str) -> String {
    if target == JavaVersion::Java11 {
        format!("{declared} (wrong name: {requested})")
    } else {
        format!("{requested} (wrong name: {declared})")
    }
}

pub fn resolution_error_key(name: &str) -> String {
    format!("resolution-error/{name}")
}

/// Reference types in a valid JVM descriptor, with array dimensions removed.
pub use super::bytecode::descriptor_type_name;

pub fn descriptor_classes(descriptor: &str) -> impl Iterator<Item = &str> {
    descriptor.split_inclusive(';').filter_map(|part| {
        part.strip_suffix(';')?
            .split_once('L')
            .map(|(_, name)| name)
    })
}

impl Class {
    pub fn read(bytes: Vec<u8>, target: JavaVersion, preview: bool, remap: bool) -> Result<Self> {
        Self::read_with_binding(bytes, target, preview, remap, |_| Ok(None))
    }

    pub fn read_with_binding(
        mut bytes: Vec<u8>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
        bind: impl FnOnce(&[u8; 32]) -> Result<Option<Vec<u8>>>,
    ) -> Result<Self> {
        let mut file = ClassFile::read_with_servlet_namespace(&bytes, target, preview, remap)?;
        if file.runtime_binding {
            let digest = file
                .runtime_binding_digest
                .context("virtual class declaration has no implementation")?;
            let body = bind(&digest)?.context("virtual class declaration has no implementation")?;
            ensure!(
                openssl::sha::sha256(&body) == digest,
                "virtual class implementation digest mismatch"
            );
            let implementation =
                ClassFile::read_with_servlet_namespace(&body, target, preview, remap)?;
            ensure!(
                !implementation.runtime_binding && file.matches_declaration(&implementation),
                "virtual class declaration does not match its implementation"
            );
            file = implementation;
            bytes = body;
        }
        ensure!(
            file.access & MODULE == 0,
            "module descriptor is not a class definition"
        );
        ensure!(file.super_class.is_some(), "missing superclass");
        ensure!(
            file.access & crate::java::classfile::INTERFACE == 0
                || file.super_class.as_deref() == Some("java/lang/Object"),
            "interface must name Object as its superclass"
        );
        let mut interfaces = std::collections::HashSet::new();
        ensure!(
            file.interfaces.iter().all(|name| interfaces.insert(name)),
            "duplicate direct superinterface"
        );
        Ok(Self {
            bytes,
            file,
            annotation_metadata: OnceLock::new(),
            target,
            preview,
            remap,
            instance_members: false,
            shared_providers: 0,
            nominal_name: None,
        })
    }

    pub fn name(&self) -> &str {
        self.nominal_name.as_deref().unwrap_or(&self.file.name)
    }

    pub fn verification_name(&self) -> &str {
        &self.file.name
    }

    pub fn set_shared_providers(&mut self, mask: u8) {
        self.shared_providers = mask;
    }

    pub fn enable_instance_members(&mut self) {
        self.instance_members = true;
    }

    pub fn has_instance_members(&self) -> bool {
        self.instance_members
    }

    pub fn make_hidden(&mut self, id: i32) -> Result<()> {
        let nominal_name = self.file.name.clone();
        let hidden_name = format!("{nominal_name}.0x{id:x}");
        self.file = ClassFile::read_linked(
            &self.bytes,
            self.target,
            self.preview,
            self.remap,
            None,
            None,
            Some(&hidden_name),
        )?;
        self.nominal_name = Some(nominal_name);
        Ok(())
    }

    pub fn is_hidden(&self) -> bool {
        self.nominal_name.is_some()
    }

    pub fn hidden_name(&self, id: i32) -> String {
        hidden_binary_name(self.name(), id)
    }

    pub fn is_enum(&self) -> bool {
        self.file.access & crate::java::classfile::ENUM != 0
    }

    pub fn is_abstract(&self) -> bool {
        self.file.access & crate::java::classfile::ABSTRACT != 0
    }

    pub fn simple_name(&self) -> &str {
        &self.file.simple_name
    }

    pub fn enclosing_class_name(&self) -> Option<&str> {
        self.file.enclosing_class_name()
    }

    pub fn declared_member_classes(&self) -> &[(u16, String)] {
        &self.file.declared_member_classes
    }

    pub fn class_symbol(&self, index: u16) -> Result<String> {
        self.file.class_symbol(index)
    }

    pub fn field_symbol(&self, index: u16) -> Result<(String, String, String)> {
        let field = self.file.field_ref(index)?;
        Ok((field.class, field.name, field.descriptor))
    }

    pub fn method_symbol(&self, index: u16) -> Result<(String, String, String, bool)> {
        let (method, interface) = self.file.method_ref(index)?;
        Ok((method.class, method.name, method.descriptor, interface))
    }

    pub fn enclosing_executable(&self, constructor: bool) -> Option<(&str, &str)> {
        let (name, descriptor) = self.file.enclosing_method.as_ref()?.method.as_ref()?;
        (name != "<clinit>" && constructor == (name == "<init>"))
            .then_some((name.as_str(), descriptor.as_str()))
    }

    pub fn declares_executable(&self, name: &str, descriptor: &str) -> bool {
        self.file
            .methods
            .iter()
            .any(|method| method.name == name && method.descriptor == descriptor)
    }

    pub fn kind_flags(&self) -> i32 {
        let record = i32::from(self.file.record_components().is_some()) * RECORD_CLASS_KIND;
        let sealed = i32::from(self.file.permitted_subclasses.is_some()) * SEALED_CLASS_KIND;
        let hidden = i32::from(self.is_hidden()) * HIDDEN_CLASS_KIND;
        record | sealed | hidden | nesting_flags(&self.file)
    }

    pub fn superclass(&self) -> Option<&str> {
        self.file.super_class.as_deref()
    }

    pub fn interface(&self, index: usize) -> Option<&str> {
        self.interfaces().get(index).map(String::as_str)
    }

    pub fn interfaces(&self) -> &[String] {
        &self.file.interfaces
    }

    pub fn static_fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.file.fields.iter().filter_map(|field| {
            (field.access & STATIC != 0).then_some((field.name.as_str(), field.descriptor.as_str()))
        })
    }

    /// Estimate the instance size from a superclass-first chain of class files.
    pub fn shallow_size<'a>(chain: impl Iterator<Item = &'a Self>) -> i64 {
        use super::object_layout::Layout;
        let mut chain = chain.peekable();
        let Some(base) = chain.peek() else {
            return super::object_layout::aligned_header_size();
        };
        let release = base.target.release();
        let mut layout = base
            .superclass()
            .and_then(|name| Layout::platform(name, release))
            .unwrap_or_else(|| Layout::new(release));
        for class in chain {
            layout.declared(&class.file);
        }
        layout.size()
    }

    pub fn fields(&self) -> impl Iterator<Item = (&str, &str, u16)> + ExactSizeIterator {
        self.file
            .fields
            .iter()
            .map(|field| (field.name.as_str(), field.descriptor.as_str(), field.access))
    }

    pub fn permitted_subclasses(&self) -> Option<&[String]> {
        self.file.permitted_subclasses.as_deref()
    }

    pub fn nest_host(&self) -> Option<&str> {
        self.file.nest_host.as_deref()
    }

    pub fn nest_members(&self) -> &[String] {
        &self.file.nest_members
    }

    pub fn access(&self) -> u16 {
        self.file.access
    }

    pub fn release(&self) -> u16 {
        self.target.release()
    }

    pub fn target(&self) -> JavaVersion {
        self.target
    }

    pub fn class_file_major_version(&self) -> u16 {
        self.file.version.major
    }

    pub fn override_signatures(&self) -> impl Iterator<Item = (&str, &str)> {
        self.virtual_methods()
            .map(|method| (method.name, method.descriptor))
    }

    pub fn virtual_methods(&self) -> impl Iterator<Item = VirtualMethod<'_>> {
        self.file.methods.iter().filter_map(|method| {
            can_override(method.access, &method.name).then_some(VirtualMethod {
                name: &method.name,
                descriptor: &method.descriptor,
                access: method.access,
            })
        })
    }

    pub fn handler_types(&self) -> impl Iterator<Item = &str> {
        self.file
            .methods
            .iter()
            .filter_map(|method| method.code.as_ref())
            .flat_map(|code| &code.handlers)
            .filter_map(|handler| handler.class.as_deref())
    }

    pub fn verify_code(
        &self,
        check_reference: impl FnMut(&str, &str) -> Result<bool>,
    ) -> Result<()> {
        super::bytecode::verify_class(&self.file, check_reference)
    }

    pub fn final_method_requires_package(&self, name: &str, descriptor: &str) -> Option<bool> {
        let method = self
            .file
            .methods
            .iter()
            .find(|method| method.name == name && method.descriptor == descriptor)?;
        required_override_package(method.access, name)
    }

    pub fn modifiers(&self) -> u16 {
        self.file.reflected_class_modifiers()
    }

    pub fn is_public(&self) -> bool {
        self.file.access & PUBLIC != 0
    }

    pub fn reflected_method_flags(&self, access: u16) -> i32 {
        i32::from(access)
            | (i32::from(self.is_public()) * PUBLIC_DECLARING_CLASS)
            | (i32::from(self.file.version.major) << DECLARING_CLASS_MAJOR_SHIFT)
    }

    pub fn record_accessor(&self, component: usize) -> Option<(usize, i32)> {
        let component = self.file.record_components()?.get(component)?;
        let descriptor = format!("(){}", component.descriptor);
        let (position, method) = self
            .methods()
            .enumerate()
            .find(|(_, method)| method.name == component.name && method.descriptor == descriptor)?;
        Some((position, self.reflected_method_flags(method.access)))
    }

    pub fn record_component_count(&self) -> Option<usize> {
        self.file.record_components().map(<[_]>::len)
    }

    pub fn annotation_bits(&self, queried_name: Option<&str>) -> i32 {
        let Some(metadata) = self.annotation_metadata.get_or_init(|| {
            self.file
                .runtime_annotations(|_| true)
                .ok()
                .map(AnnotationMetadata::read)
        }) else {
            return ANNOTATION_MALFORMED;
        };
        let mut bits = 0;
        if metadata.runtime {
            bits |= ANNOTATION_RUNTIME;
        }
        if metadata.inherited {
            bits |= ANNOTATION_INHERITED;
        }
        if let Some(name) = queried_name
            && metadata.names.iter().any(|annotation| annotation == name)
        {
            bits |= ANNOTATION_DECLARED;
        }
        bits
    }

    pub fn methods(&self) -> impl Iterator<Item = Method<'_>> {
        self.file.methods.iter().filter_map(|method| {
            if method.name == "<clinit>" || !self.instance_members && method.access & STATIC == 0 {
                return None;
            }
            let (parameters, result) = method_signature(&method.descriptor)?;
            Some(Method {
                name: &method.name,
                descriptor: &method.descriptor,
                parameters,
                result,
                exception_indices: &method.exception_indices,
                access: method.access,
            })
        })
    }

    pub fn method_parameters(
        &self,
        method: &Method<'_>,
    ) -> std::result::Result<Vec<Parameter>, Vec<u16>> {
        let resolved =
            self.file
                .method_parameters(method.name, method.descriptor, method.parameters.len())?;
        let mut entries = resolved.into_iter().flatten();
        Ok((0..method.parameters.len())
            .map(|index| {
                let entry = entries.next();
                let flags = entry.as_ref().map_or(0, |entry| entry.access);
                let name = entry.and_then(|entry| entry.name);
                Parameter {
                    flags: i32::from(flags),
                    name_present: name.is_some(),
                    name: name.unwrap_or_else(|| format!("arg{index}").encode_utf16().collect()),
                }
            })
            .collect())
    }

    /// Compile the callable entry points together so all invocations share the
    /// class initializer and static fields.
    pub fn compile(&self) -> Result<Vec<u8>> {
        self.compile_registered(None)
    }

    /// Associate allocations in the compiled code with a loaded class mirror.
    pub fn compile_registered(&self, id: Option<i32>) -> Result<Vec<u8>> {
        self.compile_image(
            id,
            &[],
            &LinkedNames::default(),
            None,
            BuiltinAbi::Legacy,
            CompileEntry::Class,
        )
    }

    /// Compile a class using types resolved by their defining loaders. Return
    /// the unresolved owner/name pairs even when lowering needs another pass.
    pub fn compile_linked(
        &self,
        id: i32,
        classes: &[LinkedClass<'_>],
        bindings: &ClassBindings,
        failures: &HashMap<i32, HashSet<String>>,
    ) -> (Result<Vec<u8>>, BTreeSet<(i32, String)>) {
        self.compile_linked_with_abi(id, classes, bindings, failures, BuiltinAbi::Legacy)
    }

    pub fn compile_linked_with_abi(
        &self,
        id: i32,
        classes: &[LinkedClass<'_>],
        bindings: &ClassBindings,
        failures: &HashMap<i32, HashSet<String>>,
        builtin_abi: BuiltinAbi,
    ) -> (Result<Vec<u8>>, BTreeSet<(i32, String)>) {
        self.compile_linked_entry(
            id,
            classes,
            bindings,
            failures,
            builtin_abi,
            CompileEntry::Class,
        )
    }

    pub fn compile_builtin_virtual(
        &self,
        id: i32,
        classes: &[LinkedClass<'_>],
        bindings: &ClassBindings,
        failures: &HashMap<i32, HashSet<String>>,
        builtin_abi: BuiltinAbi,
        call: &BuiltinVirtualCall,
    ) -> (Result<Vec<u8>>, BTreeSet<(i32, String)>) {
        self.compile_linked_entry(
            id,
            classes,
            bindings,
            failures,
            builtin_abi,
            CompileEntry::Virtual(call),
        )
    }

    pub fn compile_linked_entry(
        &self,
        id: i32,
        classes: &[LinkedClass<'_>],
        bindings: &ClassBindings,
        failures: &HashMap<i32, HashSet<String>>,
        builtin_abi: BuiltinAbi,
        entry: CompileEntry<'_>,
    ) -> (Result<Vec<u8>>, BTreeSet<(i32, String)>) {
        let requests = Rc::new(ResolutionRequests {
            names: RefCell::default(),
            failures: failures.clone(),
        });
        let names = LinkedNames::new(classes, bindings);
        let wasm = self.compile_image(
            Some(id),
            classes,
            &names,
            Some(requests.clone()),
            builtin_abi,
            entry,
        );
        (wasm, requests.names.take())
    }

    fn compile_image(
        &self,
        id: Option<i32>,
        hierarchy: &[LinkedClass<'_>],
        names: &LinkedNames,
        requests: Option<Rc<ResolutionRequests>>,
        builtin_abi: BuiltinAbi,
        entry: CompileEntry<'_>,
    ) -> Result<Vec<u8>> {
        let mut jar = ZipWriter::new(Cursor::new(Vec::new()));
        if hierarchy.is_empty() {
            jar.start_file(
                format!("{}.class", self.name()),
                SimpleFileOptions::default(),
            )?;
            jar.write_all(&self.bytes)?;
        } else {
            for entry in hierarchy {
                jar.start_file(
                    format!("{}.class", names.class(entry)),
                    SimpleFileOptions::default(),
                )?;
                jar.write_all(&entry.class.bytes)?;
            }
        }
        let root = hierarchy
            .first()
            .map_or(self.name(), |entry| names.class(entry));
        let archive = BinaryArchive::open(jar.finish()?, self.target, false)?;
        super::bytecode::link::compile_defined_class(
            archive,
            self.target,
            self.preview,
            self.remap,
            root,
            id,
            self.instance_members || matches!(entry, CompileEntry::Virtual(_)),
            self.shared_providers,
            self.methods(),
            hierarchy,
            names,
            requests,
            builtin_abi,
            entry,
        )
    }
}

#[derive(Clone, Copy)]
pub struct VirtualMethod<'a> {
    pub name: &'a str,
    pub descriptor: &'a str,
    access: u16,
}

impl VirtualMethod<'_> {
    pub fn is_abstract(self) -> bool {
        self.access & crate::java::classfile::ABSTRACT != 0
    }

    pub fn visible_across_packages(self) -> bool {
        self.access & (PUBLIC | PROTECTED) != 0
    }
}

pub struct Method<'a> {
    pub name: &'a str,
    pub descriptor: &'a str,
    pub parameters: Vec<&'a str>,
    pub exception_indices: &'a [u16],
    pub result: &'a str,
    pub access: u16,
}

impl Method<'_> {
    pub fn is_private(&self) -> bool {
        self.access & PRIVATE != 0
    }

    pub fn is_public(&self) -> bool {
        self.access & PUBLIC != 0
    }

    pub fn is_scalar(&self) -> bool {
        self.result.len() == 1 && self.parameters.iter().all(|parameter| parameter.len() == 1)
    }

    pub fn is_static(&self) -> bool {
        self.access & STATIC != 0
    }

    pub fn is_constructor(&self) -> bool {
        self.name == "<init>"
    }
}

pub struct Parameter {
    pub flags: i32,
    pub name_present: bool,
    pub name: Vec<u16>,
}

pub(super) fn method_signature(descriptor: &str) -> Option<(Vec<&str>, &str)> {
    let (mut parameters, mut result) = descriptor.strip_prefix('(')?.split_once(')')?;
    let mut fields = Vec::new();
    while !parameters.is_empty() {
        fields.push(field_descriptor(&mut parameters)?);
    }
    if result == "V" {
        return Some((fields, result));
    }
    let field = field_descriptor(&mut result)?;
    result.is_empty().then_some((fields, field))
}

fn field_descriptor<'a>(remaining: &mut &'a str) -> Option<&'a str> {
    let component = remaining.trim_start_matches('[');
    let width = match *component.as_bytes().first()? {
        b'L' => component.find(';')? + 1,
        primitive if PRIMITIVE_DESCRIPTORS.contains(&primitive) => 1,
        _ => return None,
    };
    let (field, rest) = remaining.split_at(remaining.len() - component.len() + width);
    *remaining = rest;
    Some(field)
}
