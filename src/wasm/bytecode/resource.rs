//! Classpath streams over immutable ranges in the runtime resource store.

pub(super) mod agent_path;
pub(super) mod assertions;
pub(super) mod buffered;
pub(super) mod class_type;
pub(super) mod data_input;
pub(super) mod data_output;
pub(super) mod decoded_input;
pub(super) mod defined;
pub(super) mod delegation;
pub(super) mod filter;
pub(super) mod linkage_errors;
mod layer_loader;
pub(super) mod loader;
pub(super) mod lookup;
pub(super) mod module;
pub(super) mod object_input;
pub(super) mod object_output;
pub(super) mod output;
pub(super) mod packages;
pub(super) mod parallel;
pub(super) mod sealed;
pub(super) mod sequence;
pub(super) mod serialization;
mod stream;
pub(super) mod system;
pub(super) use stream::{byte_array, generic_skip, line_number_skip};
mod url;
pub(super) mod url_loader;

use std::{
    collections::{BTreeMap, HashMap},
    io::{Read, Seek},
};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::java::{
    classfile::{MethodRef, ModuleDescriptor},
    compiler::emit::{write_platform_class, write_platform_module},
    platform::system_modules,
};
use crate::wasm::archive_runtime::Import;

use super::{
    Body, Signature, Value,
    declarations::PlatformType,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, NULL_REF},
    platform::{self, NamedModule},
    standard,
};

pub(super) use stream::{StreamMethod, buffer_capacity, check_buffer};
pub(super) use url::{
    HTTP_RETRY_FIELDS, HTTP_URL_CONNECTION_FIELDS, HTTP_URL_STATE, URL_CONNECTION_FIELDS, UrlMethod,
    close_jar_stream, connection_field, indexed_url, location_url,
};
pub(super) const SYSTEM: u8 = 1;
pub(super) const APPLICATION: u8 = 2;
pub(super) const PLATFORM: u8 = 3;
const APPLICATION_LOCAL: u8 = 4;
const SYSTEM_LOCAL: u8 = 5;
const PLATFORM_LOCAL: u8 = 6;
const SYSTEM_UNNAMED: u8 = 7;

pub(super) const LOADER_SCOPE: u32 = crate::wasm::dynamic_class::CLASS_LOADER_SCOPE;
const UNNAMED_MODULE: u32 = 1;
pub(super) const LOADER_PARENT: u32 = 2;
const LOADER_NAME: u32 = crate::wasm::dynamic_class::CLASS_LOADER_NAME;
const ASSERTION_STATE: u32 = 4;
const LOADER_PARALLEL: u32 = 5;
// Private, lazy per-loader cache. String keys are class loading locks;
// Class keys are JNDI initial context factories. Neither key can equal the other.
pub(super) const LOADER_CACHE: u32 = 6;
const LOADER_INITIATED: u32 = 7;
const LOADER_PACKAGES: u32 = 8;
const LOADER_DOMAIN: u32 = 9;
// Child layers share their module and package namespace with the loader.
pub(super) const LOADER_MODULES: u32 = 10;

// Snapshot of the virtual getName result for diagnostics. LOADER_NAME
// remains the constructor argument returned by super.getName().
const LOADER_DIAGNOSTIC_NAME: u32 = 11;

#[cfg(feature = "native-access")]
pub(super) const LOADER_NATIVE_ID: u32 = 12;

pub(super) const LOADER_FIELDS: &[ValType] = &[
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::Ref(RefType::EXTERNREF),
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    #[cfg(feature = "native-access")]
    ValType::I32,
];

fn loader_visibility_targets(scope: u8) -> &'static [u8] {
    match scope {
        PLATFORM => &[PLATFORM, SYSTEM, APPLICATION],
        SYSTEM => &[SYSTEM, APPLICATION],
        APPLICATION => &[APPLICATION],
        _ => unreachable!("archive class-loader scope"),
    }
}

pub(super) fn loader_can_see(defining: u8, caller: u8) -> bool {
    defining == 0 || loader_visibility_targets(defining).contains(&caller)
}

pub(super) fn loader_visibility(scope: u8, local: u32, code: &mut Vec<W<'static>>) {
    for (index, &candidate) in loader_visibility_targets(scope).iter().enumerate() {
        code.extend([
            W::LocalGet(local),
            W::I32Const(i32::from(candidate)),
            W::I32Eq,
        ]);
        if index > 0 {
            code.push(W::I32Or);
        }
    }
}

pub(super) fn web_stream<R: Read + Seek>(
    entry: u32,
    start: u32,
    length: u32,
    url: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let stream = linker.builtin_instance(Builtin::ArchiveInputStream);
    code.extend([
        W::LocalGet(entry),
        W::Call(linker.import(Import::ServletResourceRange)),
        W::LocalSet(length),
        W::LocalTee(start),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    if url {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::FileNotFoundException),
        ));
    } else {
        code.extend([W::RefNull(NULL_REF), W::Return]);
    }
    code.extend([
        W::End,
        W::LocalGet(start),
        W::LocalGet(start),
        W::LocalGet(start),
        W::LocalGet(length),
        W::I32Add,
        W::I32Const(stream::WEB),
        W::I64Const(
            linker
                .web_payload
                .expect("web stream requires a deployment"),
        ),
        W::StructNew(stream),
    ]);
}

pub(super) fn optional_chars(local: u32, string: u32, chars: u32, code: &mut Vec<W<'static>>) {
    let heap_type = HeapType::Concrete(chars);
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType {
            nullable: true,
            heap_type,
        }))),
        W::RefNull(heap_type),
        W::Else,
    ]);
    code.extend(standard::text(local, string, chars));
    code.push(W::End);
}

pub(super) fn web_text<R: Read + Seek>(
    entry: W<'static>,
    field: i32,
    input: Option<u32>,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend([entry, W::I32Const(field)]);
    if let Some(input) = input {
        optional_chars(input, string, chars, code);
    } else {
        code.push(W::RefNull(HeapType::Concrete(chars)));
    }
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::ServletResourceText)),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(scratch),
        W::StructNew(string),
    ]);
    Ok(())
}

// Each row stores the name range and the offset of its matching entries.
// Loader counts delimit the bootstrap, platform, system, and application
// prefixes. Encapsulated matches follow the visible entries.
const RECORD_WIDTH: i32 = 9;
const RECORD_MATCHES: i32 = 2;
const RECORD_BOOT_COUNT: i32 = 3;
const RECORD_PLATFORM_COUNT: i32 = 4;
const RECORD_SYSTEM_COUNT: i32 = 5;
const RECORD_APPLICATION_COUNT: i32 = 6;
const RECORD_TOTAL_COUNT: i32 = 7;
const RECORD_BUILTIN_COUNT: i32 = 8;
const ENTRY_FLAGS: i32 = 2;
const DIRECTORY_LISTING: i32 = 8;
const BAD_JAR_URL: i32 = 16;
const DIRECTORY_FILE: i32 = 32;
const ENTRY_MODULE: i32 = 5;
const ENTRY_ACCESS: i32 = 6;
const ENTRY_JRT: i32 = 7;
// 0 denotes direct bytes, 1 a ZIP entry. Values >= 2 point into the
// directory metadata appended after the fixed-width resource rows.
const ENTRY_SOURCE: i32 = 8;
const SOURCE_ZIP: i32 = 1;
const SOURCE_FILE: i32 = 2;
const UNRESTRICTED: i32 = -1;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Lookup {
    Stream,
    Url,
    All,
}

impl Lookup {
    pub fn result(self) -> Builtin {
        match self {
            Self::Stream => Builtin::InputStream,
            Self::Url => Builtin::Url,
            Self::All => Builtin::Collections(super::collections::Class::Enumeration),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum LoaderMethod {
    LoaderConstructor { parent: bool, name: bool },
    UrlLoader(url_loader::Method),
    SystemResources(Lookup),
    SystemLoader,
    PlatformLoader,
    LoaderResources(Lookup),
    FindResources(Lookup),
    FindModuleResource,
    StreamResources,
    LoaderParent,
    LoaderName,
    UnnamedModule,
    Assertion(assertions::Update),
    ClassLoader,
    ClassModule,
    LoadClass,
    LoadClassWithResolve,
    LayerLoad,
    LayerFind,
    LayerResource,
    LayerSearch(Lookup),
    LoadModuleClass,
    FindClass,
    FindModuleClass,
    FindLibrary,
    FindSystemClass,
    FindLoadedClass,
    LoadingLock,
    RegisterParallel,
    IsParallel,
    ResolveClass,
    SetSigners,
    DefineClass(defined::Overload),
    Packages(packages::Method),
    ForName(lookup::Method),
    ClassName,
    ClassType(class_type::Method),
    ClassResources(Lookup),
    CurrentThread,
    HoldsLock,
    ContextLoader,
    SetContextLoader,
}

impl LoaderMethod {
    const OPERATIONS: &[(Builtin, &str, &str, Self)] = &[
        (
            Builtin::ClassLoader,
            "setSigners",
            "(Ljava/lang/Class;[Ljava/lang/Object;)V",
            Self::SetSigners,
        ),
        (
            Builtin::ClassLoader,
            "defineClass",
            "([BII)Ljava/lang/Class;",
            Self::DefineClass(defined::Overload::Unnamed),
        ),
        (
            Builtin::ClassLoader,
            "defineClass",
            "(Ljava/lang/String;[BII)Ljava/lang/Class;",
            Self::DefineClass(defined::Overload::Named),
        ),
        (
            Builtin::ClassLoader,
            "defineClass",
            "(Ljava/lang/String;[BIILjava/security/ProtectionDomain;)Ljava/lang/Class;",
            Self::DefineClass(defined::Overload::Domain),
        ),
        (
            Builtin::ClassLoader,
            "defineClass",
            "(Ljava/lang/String;Ljava/nio/ByteBuffer;Ljava/security/ProtectionDomain;)Ljava/lang/Class;",
            Self::DefineClass(defined::Overload::Buffer),
        ),
        (
            Builtin::ClassLoader,
            "getClassLoadingLock",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            Self::LoadingLock,
        ),
        (
            Builtin::ClassLoader,
            "registerAsParallelCapable",
            "()Z",
            Self::RegisterParallel,
        ),
        (
            Builtin::ClassLoader,
            "isRegisteredAsParallelCapable",
            "()Z",
            Self::IsParallel,
        ),
        (
            Builtin::ClassLoader,
            "resolveClass",
            "(Ljava/lang/Class;)V",
            Self::ResolveClass,
        ),
        (
            Builtin::ClassLoader,
            "findLoadedClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            Self::FindLoadedClass,
        ),
        (
            Builtin::ClassLoader,
            "<init>",
            "()V",
            Self::LoaderConstructor {
                parent: false,
                name: false,
            },
        ),
        (
            Builtin::ClassLoader,
            "<init>",
            "(Ljava/lang/ClassLoader;)V",
            Self::LoaderConstructor {
                parent: true,
                name: false,
            },
        ),
        (
            Builtin::ClassLoader,
            "<init>",
            "(Ljava/lang/String;Ljava/lang/ClassLoader;)V",
            Self::LoaderConstructor {
                parent: true,
                name: true,
            },
        ),
        (
            Builtin::ClassLoader,
            "getSystemResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
            Self::SystemResources(Lookup::Stream),
        ),
        (
            Builtin::ClassLoader,
            "getSystemResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            Self::SystemResources(Lookup::Url),
        ),
        (
            Builtin::ClassLoader,
            "getSystemResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            Self::SystemResources(Lookup::All),
        ),
        (
            Builtin::ClassLoader,
            "getSystemClassLoader",
            "()Ljava/lang/ClassLoader;",
            Self::SystemLoader,
        ),
        (
            Builtin::ClassLoader,
            "getPlatformClassLoader",
            "()Ljava/lang/ClassLoader;",
            Self::PlatformLoader,
        ),
        (
            Builtin::ClassLoader,
            "getResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
            Self::LoaderResources(Lookup::Stream),
        ),
        (
            Builtin::ClassLoader,
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            Self::LoaderResources(Lookup::Url),
        ),
        (
            Builtin::ClassLoader,
            "getResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            Self::LoaderResources(Lookup::All),
        ),
        (
            Builtin::ClassLoader,
            "findResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            Self::FindResources(Lookup::Url),
        ),
        (
            Builtin::ClassLoader,
            "findResources",
            "(Ljava/lang/String;)Ljava/util/Enumeration;",
            Self::FindResources(Lookup::All),
        ),
        (
            Builtin::ClassLoader,
            "findResource",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/URL;",
            Self::FindModuleResource,
        ),
        (
            Builtin::ClassLoader,
            "resources",
            "(Ljava/lang/String;)Ljava/util/stream/Stream;",
            Self::StreamResources,
        ),
        (
            Builtin::ClassLoader,
            "getParent",
            "()Ljava/lang/ClassLoader;",
            Self::LoaderParent,
        ),
        (
            Builtin::ClassLoader,
            "getName",
            "()Ljava/lang/String;",
            Self::LoaderName,
        ),
        (
            Builtin::ClassLoader,
            "getUnnamedModule",
            "()Ljava/lang/Module;",
            Self::UnnamedModule,
        ),
        (
            Builtin::ClassLoader,
            "setDefaultAssertionStatus",
            "(Z)V",
            Self::Assertion(assertions::Update::Default),
        ),
        (
            Builtin::ClassLoader,
            "setClassAssertionStatus",
            "(Ljava/lang/String;Z)V",
            Self::Assertion(assertions::Update::Class),
        ),
        (
            Builtin::ClassLoader,
            "setPackageAssertionStatus",
            "(Ljava/lang/String;Z)V",
            Self::Assertion(assertions::Update::Package),
        ),
        (
            Builtin::ClassLoader,
            "clearAssertionStatus",
            "()V",
            Self::Assertion(assertions::Update::Clear),
        ),
        (
            Builtin::Class,
            "getClassLoader",
            "()Ljava/lang/ClassLoader;",
            Self::ClassLoader,
        ),
        (
            Builtin::Class,
            "getModule",
            "()Ljava/lang/Module;",
            Self::ClassModule,
        ),
        (Builtin::LayerClassLoader, "loadClass", "(Ljava/lang/String;Z)Ljava/lang/Class;", Self::LayerLoad),
        (Builtin::LayerClassLoader, "getResource", "(Ljava/lang/String;)Ljava/net/URL;", Self::LoaderResources(Lookup::Url)),
        (Builtin::LayerClassLoader, "getResources", "(Ljava/lang/String;)Ljava/util/Enumeration;", Self::LoaderResources(Lookup::All)),
        (Builtin::LayerClassLoader, "findResource", "(Ljava/lang/String;)Ljava/net/URL;", Self::LayerSearch(Lookup::Url)),
        (Builtin::LayerClassLoader, "findResources", "(Ljava/lang/String;)Ljava/util/Enumeration;", Self::LayerSearch(Lookup::All)),
        (Builtin::LayerClassLoader, "findResource", "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/URL;", Self::LayerResource),
        (Builtin::LayerClassLoader, "findClass", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class;", Self::LayerFind),
        (
            Builtin::ClassLoader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            Self::LoadClass,
        ),
        (
            Builtin::ClassLoader,
            "loadClass",
            "(Ljava/lang/String;Z)Ljava/lang/Class;",
            Self::LoadClassWithResolve,
        ),
        (
            Builtin::ClassLoader,
            "loadClass",
            lookup::MODULE_DESCRIPTOR,
            Self::LoadModuleClass,
        ),
        (
            Builtin::ClassLoader,
            "findClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            Self::FindClass,
        ),
        (
            Builtin::ClassLoader,
            "findClass",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Class;",
            Self::FindModuleClass,
        ),
        (
            Builtin::ClassLoader,
            "findLibrary",
            "(Ljava/lang/String;)Ljava/lang/String;",
            Self::FindLibrary,
        ),
        (
            Builtin::ClassLoader,
            "findSystemClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            Self::FindSystemClass,
        ),
        (
            Builtin::Class,
            "forName",
            lookup::CALLER_DESCRIPTOR,
            Self::ForName(lookup::Method::Caller),
        ),
        (
            Builtin::Class,
            "forName",
            lookup::LOADER_DESCRIPTOR,
            Self::ForName(lookup::Method::Loader),
        ),
        (
            Builtin::Class,
            "forName",
            lookup::MODULE_DESCRIPTOR,
            Self::ForName(lookup::Method::Module),
        ),
        (
            Builtin::Class,
            "forPrimitiveName",
            lookup::CALLER_DESCRIPTOR,
            Self::ForName(lookup::Method::Primitive),
        ),
        (
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            Self::ClassName,
        ),
        (
            Builtin::Class,
            "getResourceAsStream",
            "(Ljava/lang/String;)Ljava/io/InputStream;",
            Self::ClassResources(Lookup::Stream),
        ),
        (
            Builtin::Class,
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            Self::ClassResources(Lookup::Url),
        ),
        (
            Builtin::Thread,
            "currentThread",
            "()Ljava/lang/Thread;",
            Self::CurrentThread,
        ),
        (
            Builtin::Thread,
            "holdsLock",
            "(Ljava/lang/Object;)Z",
            Self::HoldsLock,
        ),
        (
            Builtin::Thread,
            "getContextClassLoader",
            "()Ljava/lang/ClassLoader;",
            Self::ContextLoader,
        ),
        (
            Builtin::Thread,
            "setContextClassLoader",
            "(Ljava/lang/ClassLoader;)V",
            Self::SetContextLoader,
        ),
    ];

    pub fn signatures(class: Builtin) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::OPERATIONS
            .iter()
            .filter_map(move |&(owner, name, descriptor, _)| {
                (owner == class).then_some((name, descriptor))
            })
            .chain(class_type::Method::signatures(class))
            .chain(packages::Method::operation_signatures(class))
            .chain(url_loader::Method::signatures(class))
    }

    pub fn find(class: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        Self::OPERATIONS
            .iter()
            .find(|&&(owner, method, signature, _)| {
                (owner, method, signature) == (class, name, descriptor)
            })
            .map(|&(_, _, _, operation)| operation)
            .or_else(|| class_type::Method::find(class, name, descriptor).map(Self::ClassType))
            .or_else(|| packages::Method::operation(class, name, descriptor).map(Self::Packages))
            .or_else(|| url_loader::Method::find(class, name, descriptor).map(Self::UrlLoader))
    }

    pub fn since(self) -> u16 {
        if let Self::ForName(method) = self {
            method.since()
        } else if let Self::ClassType(method) = self {
            method.since()
        } else if let Self::Packages(method) = self {
            method.since()
        } else if let Self::UrlLoader(method) = self {
            method.since()
        } else if matches!(
            self,
            Self::PlatformLoader
                | Self::UnnamedModule
                | Self::ClassModule
                | Self::LoaderName
                | Self::IsParallel
                | Self::FindModuleResource
                | Self::FindModuleClass
                | Self::LayerLoad | Self::LayerFind | Self::LayerResource | Self::LayerSearch(_)
                | Self::LoadModuleClass
                | Self::StreamResources
                | Self::LoaderConstructor { name: true, .. }
        ) {
            9
        } else {
            8
        }
    }

    pub fn access(&self) -> u16 {
        use crate::java::classfile::{FINAL, PROTECTED, PUBLIC, STATIC};
        if let Self::Packages(method) = self {
            return method.access();
        }
        if let Self::UrlLoader(method) = self {
            return method.access();
        }
        if matches!(self, Self::LoadModuleClass) {
            return FINAL;
        }
        if matches!(self, Self::RegisterParallel) {
            return PROTECTED | STATIC;
        }
        if matches!(
            self,
            Self::ResolveClass
                | Self::SetSigners
                | Self::FindLoadedClass
                | Self::FindSystemClass
                | Self::DefineClass(_)
        ) {
            return PROTECTED | FINAL;
        }
        if matches!(
            self,
            Self::LoaderConstructor { .. }
                | Self::LoadClassWithResolve
                | Self::LayerLoad | Self::LayerFind | Self::LayerResource
                | Self::FindClass
                | Self::FindLibrary
                | Self::LoadingLock
                | Self::FindResources(_)
                | Self::FindModuleResource
                | Self::FindModuleClass
        ) {
            return PROTECTED;
        }
        PUBLIC
            | match self {
                Self::SystemResources(_)
                | Self::SystemLoader
                | Self::PlatformLoader
                | Self::CurrentThread
                | Self::HoldsLock
                | Self::ForName(_) => STATIC,
                Self::LoaderParent | Self::UnnamedModule | Self::IsParallel => FINAL,
                _ => 0,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let heap = HeapType::Concrete(class);
        let field = |field_index| W::StructGet {
            struct_type_index: class,
            field_index,
        };
        let mut locals = Vec::new();
        match self {
            Self::UrlLoader(method) => locals = method.emit(class, linker, &mut code)?,
            Self::LoaderConstructor { parent, name } => {
                if name {
                    let string = linker.runtime_string();
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend([
                        W::LocalGet(1),
                        W::RefCastNonNull(HeapType::Concrete(string)),
                        W::StructGet {
                            struct_type_index: string,
                            field_index: 0,
                        },
                        W::RefCastNonNull(RefType::ARRAYREF.heap_type),
                        W::ArrayLen,
                    ]);
                    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                    let message = super::concat::word("name must be non-empty or null", linker);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalArgumentException),
                        W::Call(message),
                        &mut code,
                    );
                    code.extend([
                        W::End,
                        W::End,
                        W::LocalGet(0),
                        W::RefCastNonNull(heap),
                        W::LocalGet(1),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: LOADER_NAME,
                        },
                    ]);
                }
                let parent_value = if parent {
                    W::LocalGet(if name { 2 } else { 1 })
                } else {
                    W::Call(system::getter(class, linker)?)
                };
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    parent_value,
                    W::StructSet {
                        struct_type_index: class,
                        field_index: LOADER_PARENT,
                    },
                ]);
                parallel::initialize(class, linker, &mut code);
                if linker.classes.target_release() >= 9 {
                    // ClassLoader.nameAndId tests the first result for null,
                    // then quotes the second. Overrides can observe both calls.
                    let getter = loader_method(linker, class, "getName", "()Ljava/lang/String;")?;
                    let saved = 1 + u32::from(parent) + u32::from(name);
                    locals.push(PAYLOAD);
                    code.extend([
                        W::LocalGet(0),
                        W::Call(getter),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::RefCastNonNull(heap),
                        W::LocalGet(0),
                        W::Call(getter),
                        W::LocalTee(saved),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                        W::Call(super::concat::word("null", linker)),
                        W::Else,
                        W::LocalGet(saved),
                        W::End,
                        W::StructSet {
                            struct_type_index: class,
                            field_index: LOADER_DIAGNOSTIC_NAME,
                        },
                        W::End,
                    ]);
                }
            }
            Self::LoadingLock => locals = parallel::lock(class, linker, &mut code)?,
            Self::RegisterParallel => {
                unreachable!("caller-sensitive class-loader registration requires the Java caller")
            }
            Self::IsParallel => {
                code.extend([W::LocalGet(0), W::Call(linker.object_class_function())]);
                parallel::status(linker, &mut code);
            }
            Self::ResolveClass => super::documents::nonnull(1, linker, &mut code),
            Self::SetSigners => class_type::set_signers(linker, &mut code),
            Self::DefineClass(overload) => return overload.emit(linker, code),
            Self::Packages(method) => locals = method.emit(linker, &mut code)?,
            Self::FindLoadedClass => {
                lookup::remap_name(1, false, linker, &mut code)?;
                let get = class_map_call(linker, "get", "(Ljava/lang/Object;)Ljava/lang/Object;")?;
                super::documents::field(class, LOADER_INITIATED, 0, &mut code);
                code.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(get),
                    W::End,
                ]);
                locals.push(PAYLOAD);
            }
            Self::SystemResources(Lookup::Stream) if linker.classes.system_loader().is_some() => {
                // ClassLoader.getSystemResourceAsStream opens getSystemResource's URL.
                // It never calls a custom loader's getResourceAsStream override.
                code.extend([W::Call(system::getter(class,linker)?), W::LocalGet(0),
                    W::Call(loader_method(linker,class,"getResource","(Ljava/lang/String;)Ljava/net/URL;")?)]);
                loader::open_url(1,Builtin::IOException,linker,&mut code)?;
                locals.push(PAYLOAD);
            }
            Self::SystemResources(lookup)
                if linker.uses_runtime_modules() || linker.classes.system_loader().is_some() =>
            {
                // A runtime-defined class has no archive of its own. Dispatch
                // through the shared system loader, even under a Boot loader.
                let (name, descriptor) = match lookup {
                    Lookup::Stream => (
                        "getResourceAsStream",
                        "(Ljava/lang/String;)Ljava/io/InputStream;",
                    ),
                    Lookup::Url => ("getResource", "(Ljava/lang/String;)Ljava/net/URL;"),
                    Lookup::All => (
                        "getResources",
                        "(Ljava/lang/String;)Ljava/util/Enumeration;",
                    ),
                };
                code.extend([
                    W::Call(system::getter(class, linker)?),
                    W::LocalGet(0),
                    W::Call(loader_method(linker, class, name, descriptor)?),
                ]);
            }
            Self::SystemResources(lookup) => {
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::I32Const(i32::from(SYSTEM)),
                    W::I32Const(0),
                    W::Call(linker.resources(lookup)),
                ]);
            }
            Self::SystemLoader => system::get(linker, &mut code),
            Self::PlatformLoader => code.push(W::Call(linker.loader(PLATFORM))),
            Self::LoaderResources(lookup) => {
                locals = loader::get(lookup, class, linker, &mut code)?
            }
            Self::FindResources(lookup) => locals = loader::find(lookup, class, linker, &mut code)?,
            Self::FindModuleResource => locals = loader::find_in_module(class, linker, &mut code)?,
            Self::StreamResources => locals = loader::stream(class, linker, &mut code)?,
            Self::LoaderParent => code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(heap),
                field(LOADER_PARENT),
            ]),
            Self::LoaderName => {
                code.extend([W::LocalGet(0), W::RefCastNonNull(heap), field(LOADER_NAME)])
            }
            Self::UnnamedModule => {
                let module =
                    linker.builtin_instance(Builtin::Language(super::language::Class::Module));
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    field(UNNAMED_MODULE),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    W::RefNull(NULL_REF),
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::I32Const(0),
                    W::StructNew(module),
                    W::LocalTee(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: UNNAMED_MODULE,
                    },
                    W::End,
                    W::LocalGet(1),
                ]);
                locals.push(super::exceptions::PAYLOAD);
            }
            Self::ClassLoader => {
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    field(lookup::DEFINING_LOADER),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                if linker.classes.has_launcher_agent() {
                    // The private bootstrap path is an implementation detail.
                    code.extend([
                        W::LocalGet(1),
                        W::GlobalGet(agent_path::path(false, linker)),
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::RefNull(NULL_REF),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                ]);
                locals.push(PAYLOAD);
                for id in [SYSTEM, APPLICATION, PLATFORM] {
                    code.extend([
                        W::LocalGet(0),
                        W::RefCastNonNull(heap),
                        field(0),
                        W::I32Const(i32::from(id)),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::Call(linker.loader(id)),
                        W::Return,
                        W::End,
                    ]);
                }
                code.push(W::RefNull(NULL_REF));
            }
            Self::ClassModule => code.extend([W::LocalGet(0), W::RefCastNonNull(heap), field(4)]),
            Self::LoadClass => code.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::I32Const(0),
                W::Call(loader_method(
                    linker,
                    class,
                    "loadClass",
                    "(Ljava/lang/String;Z)Ljava/lang/Class;",
                )?),
            ]),
            Self::LoadModuleClass => locals = lookup::load_module_class(class, linker, &mut code)?,
            Self::LayerLoad => locals = layer_loader::load(class, linker, &mut code)?,
            Self::LayerSearch(lookup) => locals = layer_loader::search(lookup, class, linker, &mut code)?,
            Self::LayerResource => locals = layer_loader::resource(class, linker, &mut code)?,
            Self::LayerFind => locals = layer_loader::find(class, linker, &mut code)?,
            Self::LoadClassWithResolve => {
                lookup::remap_name(1, false, linker, &mut code)?;
                let resolve_class = linker.resolve_class();
                let load_class = linker.loader_step(delegation::Step::Parent);
                let find_class = linker.loader_step(delegation::Step::Find);
                let missing = linker.exception(Builtin::ClassNotFoundException);
                let (scope, temporary) = (3, 4);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.find_loaded_class()),
                    W::LocalTee(temporary),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(temporary),
                    W::Return,
                    W::End,
                ]);
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    field(LOADER_SCOPE),
                    W::LocalSet(scope),
                ]);
                code.extend([
                    W::LocalGet(scope),
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::LocalGet(scope),
                    W::Call(resolve_class),
                    W::Return,
                    W::End,
                ]);
                // Only ClassNotFoundException and a null result fall through
                // to the child. A parent never receives the child's resolve flag.
                code.push(W::Block(BlockType::Empty));
                exceptions::open_catch(&mut code);
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    field(LOADER_PARENT),
                    W::LocalTee(temporary),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::Call(resolve_class),
                    W::Else,
                    W::LocalGet(temporary),
                    W::LocalGet(1),
                    W::Call(load_class),
                    W::End,
                    W::LocalTee(temporary),
                    W::RefIsNull,
                    W::BrIf(2),
                    W::LocalGet(temporary),
                    W::Return,
                ]);
                exceptions::close_catch(&mut code);
                code.extend([
                    W::LocalTee(temporary),
                    W::RefTestNonNull(HeapType::Concrete(missing)),
                    W::BrIf(0),
                    W::LocalGet(temporary),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(find_class),
                ]);
                locals.extend([ValType::I32, PAYLOAD]);
            }
            Self::FindClass => {
                code.extend(exceptions::new_throwable(
                    linker.exception(Builtin::ClassNotFoundException),
                    W::RefNull(NULL_REF),
                    W::LocalGet(1),
                    true,
                ));
                code.push(W::Throw(exceptions::TAG));
            }
            Self::FindLibrary => code.push(W::RefNull(NULL_REF)),
            Self::FindModuleClass => {
                // The default ClassLoader only searches its unnamed module.
                // A custom findClass(String) may throw a subclass of CNFE.
                let find = loader_method(linker, class, "findClass", lookup::CALLER_DESCRIPTOR)?;
                let missing = linker.exception(Builtin::ClassNotFoundException);
                locals.push(PAYLOAD);
                code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                exceptions::open_catch(&mut code);
                code.extend([W::LocalGet(0), W::LocalGet(2), W::Call(find), W::Return]);
                exceptions::close_catch(&mut code);
                code.extend([
                    W::LocalTee(3),
                    W::RefTestNonNull(HeapType::Concrete(missing)),
                    W::BrIf(0),
                    W::LocalGet(3),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
            }
            Self::FindSystemClass => {
                let system = system::getter(class, linker)?;
                let load = loader_method(
                    linker,
                    class,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                )?;
                code.extend([W::Call(system), W::LocalGet(1), W::Call(load)]);
            }
            Self::ForName(method) => return method.emit(linker, code),
            Self::ClassName => code.extend([W::LocalGet(0), W::RefCastNonNull(heap), field(2)]),
            Self::ClassType(method) => return method.emit(class, linker, code),
            Self::Assertion(update) => update.emit(class, linker, &mut code)?,
            Self::ClassResources(lookup) => {
                if linker.classes.target_release() >= 9 {
                    return module::Access::Class(lookup).emit(None, linker, code);
                }
                super::documents::nonnull(0, linker, &mut code);
                super::documents::nonnull(1, linker, &mut code);
                loader::class_resource(lookup, class, 2, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::CurrentThread => code.push(W::Call(linker.current_thread())),
            Self::HoldsLock => code.extend([
                W::LocalGet(0),
                W::Call(linker.monitor(super::monitor::Operation::Holds)),
            ]),
            Self::ContextLoader => code.extend([W::LocalGet(0), W::RefCastNonNull(heap), field(0)]),
            Self::SetContextLoader => {
                linker.changes_context_loader = true;
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    W::LocalGet(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                ]);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn record_class_initiation<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<Body> {
    let mut code = Vec::new();
    enforce_class_initiation(
        W::LocalGet(0),
        W::LocalGet(2),
        W::LocalGet(1),
        None,
        linker,
        &mut code,
    )?;
    ensure_class_map(LOADER_INITIATED, 3, linker, &mut code)?;
    let put = class_map_call(
        linker,
        "putIfAbsent",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    code.extend([
        W::LocalGet(3),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(put),
        W::Drop,
        W::End,
    ]);
    Ok(Body::new([PAYLOAD], code))
}

fn pin_hidden_class<R: Read + Seek>(
    loader: u32,
    mirror: u32,
    map: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    ensure_class_map_for(loader, LOADER_INITIATED, map, linker, code)?;
    let put = class_map_call(
        linker,
        "putIfAbsent",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    // String lookups cannot address a Class key. The entry follows the loader's lifetime.
    code.extend([
        W::LocalGet(map),
        W::LocalGet(mirror),
        W::LocalGet(mirror),
        W::Call(put),
        W::Drop,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn enforce_class_initiation<R: Read + Seek>(
    loader: W<'static>,
    mirror: W<'static>,
    name: W<'static>,
    rollback: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let loader_type = linker.builtin_instance(Builtin::ClassLoader);
    let class_type = linker.builtin_instance(Builtin::Class);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        loader,
        W::RefCastNonNull(HeapType::Concrete(loader_type)),
        mirror,
        W::RefCastNonNull(HeapType::Concrete(class_type)),
        name.clone(),
        W::RefCastNonNull(HeapType::Concrete(string)),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::Call(linker.import(Import::RecordLoaderInitiation)),
        W::If(BlockType::Empty),
    ]);
    if let Some(global) = rollback {
        code.extend([W::RefNull(NULL_REF), W::GlobalSet(global)]);
    }
    exceptions::throw_new_with_message(linker.exception(Builtin::LinkageError), name, code);
    code.push(W::End);
    Ok(())
}

const CLASS_MAP: Builtin = Builtin::Collections(super::collections::Class::HashMap);

pub(super) fn class_map_call<R: Read + Seek>(
    linker: &mut Linker<R>,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    super::documents::virtual_call(CLASS_MAP, name, descriptor, linker)
}

fn ensure_class_map<R: Read + Seek>(
    field: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    ensure_class_map_for(0, field, local, linker, code)
}

pub(super) fn ensure_class_map_for<R: Read + Seek>(
    receiver: u32,
    field: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let (map, constructor) = class_map_constructor(linker)?;
    super::documents::field(loader, field, receiver, code);
    code.extend([
        W::LocalTee(local),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(map),
        W::LocalTee(local),
        W::Call(constructor),
        W::LocalGet(receiver),
        W::RefCastNonNull(HeapType::Concrete(loader)),
        W::LocalGet(local),
        W::StructSet {
            struct_type_index: loader,
            field_index: field,
        },
        W::End,
    ]);
    Ok(())
}

fn class_map_constructor<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(u32, u32)> {
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let map = linker.builtin_instance(CLASS_MAP);
    let constructor = linker
        .construct(
            loader,
            &MethodRef {
                class: CLASS_MAP.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            map,
            map,
        )?
        .expect("HashMap constructor");
    Ok((map, constructor))
}

fn loader_method<R: Read + Seek>(
    linker: &mut Linker<R>,
    caller: u32,
    name: &str,
    descriptor: &str,
) -> Result<u32> {
    let method = MethodRef {
        class: Builtin::ClassLoader.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(caller, &method, false)?.0)
}

/// Leave the single instance on the operand stack. A shared slot may
/// already contain an object created by another linked Wasm instance.
pub(super) fn load_or_init_default(class: u32, slot: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(class),
        W::GlobalSet(slot),
        W::End,
        W::GlobalGet(slot),
    ]);
}

pub(super) fn singleton(
    class: u32,
    global: u32,
    fields: impl IntoIterator<Item = W<'static>>,
) -> Body {
    registered_singleton(class, global, fields, [])
}

pub(super) fn registered_singleton(
    class: u32,
    global: u32,
    fields: impl IntoIterator<Item = W<'static>>,
    registration: impl IntoIterator<Item = W<'static>>,
) -> Body {
    let mut code = vec![W::GlobalGet(global), W::RefIsNull, W::If(BlockType::Empty)];
    code.extend(fields);
    code.extend([W::StructNew(class), W::GlobalSet(global)]);
    code.extend(registration);
    code.extend([W::End, W::GlobalGet(global), W::End]);
    Body::new([], code)
}

#[derive(Clone, Copy)]
struct DirectoryStream {
    normalize: u32,
    buffered: u32,
    row_start: i32,
    row_count: i32,
    stream: u32,
    locale: u32,
    default_locale: u32,
    listing: u32,
    release: i32,
}

#[derive(Clone, Copy)]
pub(super) struct Table {
    directory: Option<DirectoryStream>,
    stat_base: i32,
    malformed_jar_url: Option<u32>,
    pub payload: i64,
    read: u32,
    copy: u32,
    pub byte_array: u32,
    chars: u32,
    ints: u32,
    string: u32,
    pub(super) stream: u32,
    names: Segment,
    records: Segment,
    entries: Segment,
    url_text: Segment,
    url_index: i32,
    url_count: i32,
    rows: i32,
    module_index: i32,
    module_permissions: i32,
    restricted_packages: bool,
}

#[derive(Clone, Copy)]
struct Segment {
    key: i64,
    read: u32,
    length: i32,
    global: u32,
}

impl Segment {
    fn append<R: Read + Seek>(
        linker: &mut Linker<R>,
        class: u32,
        bytes: Vec<u8>,
        rows: usize,
    ) -> Result<Self> {
        let length =
            i32::try_from(bytes.len()).context("resource index exceeds Wasm array limits")?;
        Ok(Self {
            key: linker.resources.index(bytes, rows)?,
            read: linker.import(Import::ResourceIndex),
            length,
            global: linker.global(Value::Ref(class)),
        })
    }

    // Both inputs on the stack are byte offsets/lengths, including UTF-16.
    fn read_range(self, array: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::I64Const(self.key),
            W::I32Const(0),
            W::ArrayNewDefault(array),
            W::Call(self.read),
            W::RefCastNonNull(HeapType::Concrete(array)),
        ]);
    }

    fn init(self, array: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::GlobalGet(self.global),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::I32Const(self.length),
        ]);
        self.read_range(array, code);
        code.extend([W::GlobalSet(self.global), W::End]);
    }
}

#[derive(Default)]
struct ResourceData {
    // Slashless aliases and canonical URLs keep distinct metadata but share
    // the immutable list of child names, including across class path entries.
    listings: HashMap<Vec<u8>, i32>,
    entries: Vec<i32>,
    file_stats: Vec<i32>,
    payload: crate::wasm::archive_runtime::resources::Payload,
    url_text: Vec<u8>,
    addresses: Vec<(String, i32)>,
}

struct PlatformResource {
    module: Option<NamedModule>,
    loader: u8,
    application: bool,
    source: PlatformSource,
}

enum PlatformSource {
    #[cfg(feature = "swing")]
    Asset(&'static str, &'static [u8]),
    Class(PlatformType, Option<Result<Vec<u8>>>),
    Descriptor(&'static ModuleDescriptor),
}

// Each class file has its own constant pool. Keep the linker and the
// resource pack on the caller so offsets and errors stay in lookup order.
fn prepare_classes<'a>(sources: impl Iterator<Item = &'a mut PlatformSource>) {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    if workers == 1 {
        return;
    }
    let mut classes: Vec<_> = sources
        .filter_map(|source| match source {
            PlatformSource::Class(class, bytes) => Some((class, bytes)),
            #[cfg(feature = "swing")]
            PlatformSource::Asset(..) => None,
            PlatformSource::Descriptor(_) => None,
        })
        .collect();
    if classes.len() < 256 {
        return;
    }
    let encode = |group: &mut [(&mut PlatformType, &mut Option<Result<Vec<u8>>>)]| {
        for (class, bytes) in group {
            **bytes = Some(write_platform_class(class.declaration(), class.release));
        }
    };
    let chunk = classes.len().div_ceil(workers);
    std::thread::scope(|scope| {
        // Leave one chunk for the caller. If a thread cannot start,
        // read() will generate that chunk synchronously.
        let (local, rest) = classes.split_at_mut(chunk);
        for group in rest.chunks_mut(chunk) {
            let _ = std::thread::Builder::new().spawn_scoped(scope, move || encode(group));
        }
        encode(local);
    });
}

impl PlatformResource {
    fn read(self, release: u16) -> Result<(String, Vec<u8>, &'static str, &'static str)> {
        match self.source {
            PlatformSource::Class(class, prepared) => {
                let name = class.name();
                let address = if let Some(module) = self.module {
                    format!("jrt:/{}/{name}.class", module.name)
                } else {
                    format!("jar:unjw:/runtime!/{name}.class")
                };
                let bytes = prepared
                    .unwrap_or_else(|| write_platform_class(class.declaration(), release))?;
                Ok((address, bytes, class.module, name))
            }
            #[cfg(feature = "swing")]
            PlatformSource::Asset(name, bytes) => {
                let address = if let Some(module) = self.module {
                    format!("jrt:/{}/{name}", module.name)
                } else {
                    format!("jar:unjw:/runtime!/{name}")
                };
                Ok((address, bytes.to_vec(), "java.desktop", name))
            }
            PlatformSource::Descriptor(descriptor) => Ok((
                format!("jrt:/{}/module-info.class", descriptor.name),
                write_platform_module(descriptor, release)?,
                descriptor.name.as_str(),
                "module-info",
            )),
        }
    }
}

enum ResourceBody {
    Data(Vec<u8>),
    Library(bytes::Bytes),
}

impl ResourceData {
    // A selected module member and its explicit META-INF/versions path may
    // differ in package visibility. Reuse the URL and payload in either case.
    fn with_access(&mut self, entry: i32, access: i32) -> Result<i32> {
        let start = entry as usize;
        if self.entries[start + ENTRY_ACCESS as usize] == access {
            return Ok(entry);
        }
        let index = i32::try_from(self.entries.len())?;
        self.entries
            .extend_from_within(start..=start + ENTRY_SOURCE as usize);
        self.entries[index as usize + ENTRY_ACCESS as usize] = access;
        Ok(index)
    }

    // Directory listings report their filesystem size. For regular files
    // report the exact embedded length, including declaration-only classes.
    fn add_file_stat(
        &mut self,
        metadata: Option<std::fs::Metadata>,
        length: Option<usize>,
    ) -> Result<i32> {
        let modified = metadata
            .as_ref()
            .and_then(|m| m.modified().ok())
            .map(|time| match time.duration_since(std::time::UNIX_EPOCH) {
                Ok(d) => d.as_millis() as i64,
                Err(e) => -(e.duration().as_nanos().div_ceil(1_000_000) as i64),
            })
            .unwrap_or(0);
        let size = length
            .map(|n| n as u64)
            .unwrap_or_else(|| metadata.map_or(0, |m| m.len()));
        let source = i32::try_from(self.file_stats.len() + SOURCE_FILE as usize)?;
        self.file_stats.extend([
            size as i32,
            (size >> 32) as i32,
            modified as i32,
            (modified >> 32) as i32,
        ]);
        Ok(source)
    }

    fn append(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
        platform: Option<(u16, &str, &str)>,
        body: ResourceBody,
        flags: i32,
        address: String,
        module: i32,
        access: i32,
        source: i32,
    ) -> Result<i32> {
        let bytes = match body {
            ResourceBody::Data(bytes) => bytes,
            ResourceBody::Library(bytes) => {
                let (start, length) = self.payload.classpath_range(|payload| {
                    payload.library_resource(pack, &address, &bytes)
                })?;
                return self.record(start, length, flags, address, module, access, source);
            }
        };
        let length = i32::try_from(bytes.len()).context("resource exceeds JVM array limits")?;
        let start = if flags & DIRECTORY_LISTING != 0 {
            match self.listings.entry(bytes) {
                std::collections::hash_map::Entry::Occupied(slot) => *slot.get(),
                std::collections::hash_map::Entry::Vacant(slot) => {
                    let start = self.payload.offset();
                    self.payload.bytes(pack, slot.key())?;
                    *slot.insert(start)
                }
            }
        } else {
            self.payload.classpath_range(|payload| {
                if let Some((release, module, name)) = platform {
                    payload.platform(pack, release, module, name, &bytes)
                } else {
                    payload.resource(pack, &address, &bytes)
                }
            })?.0
        };
        self.record(start, length, flags, address, module, access, source)
    }

    fn record(
        &mut self,
        start: i32,
        length: i32,
        flags: i32,
        address: String,
        module: i32,
        access: i32,
        source: i32,
    ) -> Result<i32> {
        let address_start = i32::try_from(self.url_text.len())
            .context("resource URL data exceeds Wasm data limits")?;
        let address_length = i32::try_from(address.encode_utf16().count())?;
        self.url_text
            .extend(address.encode_utf16().flat_map(u16::to_le_bytes));
        let index = i32::try_from(self.entries.len())?;
        self.entries.extend([
            start,
            length,
            flags,
            address_start,
            address_length,
            module,
            access,
            i32::from(address.starts_with("jrt:")),
            source,
        ]);
        self.addresses.push((address, index));
        Ok(index)
    }
}

pub(super) fn classpath_address(
    child: Option<&str>,
    logical: bool,
    archive: Option<&str>,
    member: &str,
) -> Result<String> {
    use crate::wasm::archive_runtime::web;
    let Some(classes) = child else {
        return Ok(web::resource_address(archive, member));
    };
    if let Some(path) = archive {
        let name = if logical && web::boot_nested_archive(path) {
            member
                .strip_prefix("META-INF/versions/")
                .and_then(|rest| rest.split_once('/'))
                .map_or(member, |(_, name)| name)
        } else {
            member
        };
        Ok(web::nested_resource_address(path, name))
    } else {
        let name = member
            .strip_prefix(classes)
            .context("Boot application resource outside classes directory")?;
        Ok(web::nested_resource_address(classes, name))
    }
}

impl Table {
    pub fn build<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let release = linker.classes.target_release();
        let mut has_bad_jar_url = false;
        let mut modules: BTreeMap<i32, Vec<i32>> = linker
            .classes
            .boot_module_names()
            .map(|module| (linker.classes.module_id(module), Vec::new()))
            .collect();
        let mut resources: BTreeMap<_, (_, Vec<PlatformResource>)> = linker
            .classes
            .resource_names()
            .into_iter()
            .map(|(name, matches)| (name, (matches, Vec::new())))
            .collect();
        for class in super::declarations::platform_types(release) {
            let module = platform::module_named(release, class.module);
            let id = module.map_or(0, |module| linker.classes.module_id(module.name));
            if id == 0 || modules.contains_key(&id) {
                let name = class
                    .name()
                    .encode_utf16()
                    .chain(".class".encode_utf16())
                    .collect();
                let (archive, entries) = resources.entry(name).or_default();
                let application = class.application();
                if entries.is_empty() && (!application || archive.entries.is_empty()) {
                    let loader = if application {
                        linker.application_loader()
                    } else {
                        module.map_or(0, |module| module.loader)
                    };
                    entries.push(PlatformResource {
                        module,
                        loader,
                        application,
                        source: PlatformSource::Class(class, None),
                    });
                }
            }
        }
        #[cfg(feature = "swing")]
        {
            let module = platform::module_named(release, "java.desktop");
            if module.is_none_or(|m| modules.contains_key(&linker.classes.module_id(m.name))) {
                for &(name, bytes) in unjw_swing::assets::FILES {
                    resources.entry(name.encode_utf16().collect()).or_default().1.push(PlatformResource {
                        module,
                        loader: module.map_or(0, |m| m.loader),
                        application: false,
                        source: PlatformSource::Asset(name, bytes),
                    });
                }
            }
        }
        if let Some(system) = system_modules(release) {
            let mut descriptors: Vec<_> = linker
                .classes
                .boot_module_names()
                .filter_map(|name| {
                    let module = platform::module_named(release, name)?;
                    let descriptor = system.descriptors.get(name)?;
                    Some((module, descriptor))
                })
                .collect();
            descriptors.sort_unstable_by_key(|(module, _)| {
                let parent_first = match module.loader {
                    0 => 0,
                    PLATFORM => 1,
                    _ => 2,
                };
                (parent_first, module.name)
            });
            let name = "module-info.class".encode_utf16().collect();
            resources
                .entry(name)
                .or_default()
                .1
                .extend(
                    descriptors
                        .into_iter()
                        .map(|(module, descriptor)| PlatformResource {
                            module: Some(module),
                            loader: module.loader,
                            application: false,
                            source: PlatformSource::Descriptor(descriptor),
                        }),
                );
        }
        prepare_classes(
            resources
                .values_mut()
                .flat_map(|(_, entries)| entries.iter_mut().map(|entry| &mut entry.source)),
        );
        // Give package data the same alternate spelling as its classes. Keep
        // one physical entry and one ModuleReader.list item per original name.
        let mut aliases = Vec::new();
        if linker.classes.servlet_namespace_remapped() {
            let jakarta = "jakarta/".encode_utf16().collect::<Vec<_>>();
            let javax = "javax/".encode_utf16().collect::<Vec<_>>();
            let services = "META-INF/services/".encode_utf16().collect::<Vec<_>>();
            // Relative lookup starts with the translated class's package, even
            // when its data files are still stored under the legacy name.
            let translated_packages = Builtin::all()
                .filter_map(|ty| ty.name().strip_prefix("jakarta/"))
                .chain(
                    linker
                        .classes
                        .jakarta_aliases
                        .iter()
                        .flat_map(|aliases| aliases.values())
                        .filter_map(|name| name.strip_prefix("jakarta/")),
                )
                .map(super::classes::package)
                .collect::<std::collections::HashSet<_>>();
            for (name, (archive, _)) in &resources {
                if !name.starts_with(&jakarta)
                    && !name.starts_with(&javax)
                    && !name.starts_with(&services)
                {
                    continue;
                }
                let path = String::from_utf16(name)?;
                // Class and Module lookups normalize absolute paths inside the
                // index search, after ClassLoader's name translation step.
                // Share the canonical entry, including its module permissions.
                if let Some(class) = path.strip_suffix(".class") {
                    if let Some(suffix) = class.strip_prefix("jakarta/") {
                        let legacy = format!("javax/{suffix}");
                        if linker.classes.canonical_archive_name(legacy.clone()) == class {
                            let key: Vec<_> = format!("{legacy}.class").encode_utf16().collect();
                            if !resources.contains_key(&key) {
                                aliases.push((key, name.clone()));
                            }
                        }
                    }
                    continue;
                }
                if path == "jakarta/" || path == "javax/" {
                    continue;
                }
                // A JAR directory has two lookup keys, with and without the
                // trailing slash. Both denote the package itself.
                let directory = path.ends_with('/')
                    || archive.entries.iter().any(|entry| entry.directory_alias);
                let alternate = if let Some(service) = path.strip_prefix("META-INF/services/") {
                    // Only alias service types the linker resolves to the same class.
                    // Direct resource reads must preserve the original provider text.
                    if service.contains('/') {
                        continue;
                    }
                    let (legacy, modern, alternate) =
                        if let Some(suffix) = service.strip_prefix("jakarta.") {
                            let legacy = format!("javax.{suffix}");
                            (legacy.clone(), service.to_owned(), legacy)
                        } else if let Some(suffix) = service.strip_prefix("javax.") {
                            let modern = format!("jakarta.{suffix}");
                            (service.to_owned(), modern.clone(), modern)
                        } else {
                            continue;
                        };
                    if linker
                        .classes
                        .canonical_archive_name(legacy.replace('.', "/"))
                        != modern.replace('.', "/")
                    {
                        continue;
                    }
                    format!("META-INF/services/{alternate}")
                } else if let Some(suffix) = path.strip_prefix("jakarta/") {
                    let legacy = format!("javax/{suffix}");
                    let package = if directory {
                        legacy.trim_end_matches('/')
                    } else {
                        super::classes::package(&legacy)
                    };
                    if platform::module_of(release.max(11), package).is_some() {
                        continue;
                    }
                    legacy
                } else if let Some(suffix) = path.strip_prefix("javax/") {
                    let directory_path;
                    let lookup = if directory && !path.ends_with('/') {
                        directory_path = format!("{path}/");
                        &directory_path
                    } else {
                        &path
                    };
                    let package = if directory {
                        suffix.trim_end_matches('/')
                    } else {
                        super::classes::package(suffix)
                    };
                    if crate::java::classfile::jakarta_suffix(lookup, '/').is_none()
                        && !translated_packages.contains(package)
                    {
                        continue;
                    }
                    format!("jakarta/{suffix}")
                } else {
                    continue;
                };
                let key: Vec<_> = alternate.encode_utf16().collect();
                if !resources.contains_key(&key) {
                    aliases.push((key, name.clone()));
                }
            }
        }
        let mut alias_offsets = HashMap::new();
        for (alias, original) in &aliases {
            resources.entry(alias.clone()).or_default();
            alias_offsets.insert(alias, 0);
            alias_offsets.insert(original, 0);
        }
        let rows = i32::try_from(resources.len()).context("too many classpath resources")?;
        let record_count = rows
            .checked_mul(RECORD_WIDTH)
            .context("too many classpath resources")?;
        let mut names = Vec::new();
        let mut records = Vec::new();
        // The normalized lookup only sees directory dependencies. Reuse
        // name and payload offsets, keeping the original loader order.
        let mut directory_rows = Vec::new();
        let mut directory_matches = Vec::new();
        let mut matches = Vec::new();
        let mut data = ResourceData::default();
        let mut offsets = HashMap::new();
        let boot_classes = linker.classes.boot_classes_path().map(str::to_owned);
        let version_prefix: Vec<_> = "META-INF/versions/".encode_utf16().collect();
        let mut permissions = module::Permissions::default();
        let named_archives = !linker.classes.archive_modules().is_empty();
        // A split deployment tracks ownership by unit, so it must visit each
        // origin. Otherwise identical JARs can reuse a single payload range.
        let share = !crate::wasm::split::enabled();
        let mut shared_members = HashMap::<(usize, usize), (i32, String)>::new();
        for (name, (resources, platform)) in resources {
            shared_members.clear();
            let share_row = share && resources.entries.len() > 1;
            let row = i32::try_from(records.len())?;
            if let Some(offset) = alias_offsets.get_mut(&name) {
                *offset = records.len();
            }
            let matches_start = record_count
                .checked_add(i32::try_from(matches.len())?)
                .context("too many classpath resource matches")?;
            records.extend([
                i32::try_from(names.len())
                    .context("resource name table exceeds Wasm array limits")?,
                i32::try_from(name.len()).context("resource name exceeds JVM array limits")?,
                matches_start,
                0,
                0,
                0,
                0,
                i32::try_from(resources.entries.len() + platform.len())?,
                i32::try_from(platform.iter().filter(|entry| !entry.application).count())?,
            ]);
            let package = if named_archives {
                module::resource_package(&name)
            } else {
                None
            };
            let physical_version = name.starts_with(&version_prefix);
            names.extend(name);
            let mut system_count = 0;
            let mut visible_count = 0;
            for resource in platform {
                let id = resource
                    .module
                    .map_or(0, |module| linker.classes.module_id(module.name));
                if id != 0 {
                    modules.get_mut(&id).expect("resolved module").push(row);
                }
                let loader = resource.loader;
                // Only class and module declarations can be rebuilt from a platform key.
                let declaration = matches!(resource.source, PlatformSource::Class(..) | PlatformSource::Descriptor(_));
                let (address, bytes, module, name) = resource.read(release)?;
                matches.push(data.append(
                    &mut linker.resources,
                    declaration.then_some((release, module, name)),
                    ResourceBody::Data(bytes),
                    1,
                    address,
                    id,
                    UNRESTRICTED,
                    0,
                )?);
                let record = &mut records[row as usize..];
                record[RECORD_BOOT_COUNT as usize] += i32::from(loader == 0);
                record[RECORD_PLATFORM_COUNT as usize] += i32::from(matches!(loader, 0 | PLATFORM));
                system_count += i32::from(loader != APPLICATION);
                visible_count += 1;
            }
            let directory_start = directory_matches.len();
            let mut directory_system = 0;
            let mut hidden = Vec::new();
            for (position, entry) in resources.entries.into_iter().enumerate() {
                let descriptor = linker.classes.resource_module(entry);
                let module = descriptor.map_or(0, |module| linker.classes.module_id(&module.name));
                let access = permissions.for_entry(
                    descriptor,
                    module,
                    package.as_deref(),
                    &linker.classes,
                )?;
                // ModuleReader.list uses the selected release view. Explicit
                // version paths remain searchable even when absent from that view.
                if module != 0
                    && !entry.directory_alias
                    && !(physical_version && linker.classes.resource_is_multi_release(entry))
                {
                    let module_rows = modules.entry(module).or_default();
                    if module_rows.last() != Some(&row) {
                        module_rows.push(row);
                    }
                }
                let child = boot_classes
                    .as_deref()
                    .filter(|_| position >= resources.system_count);
                // The same physical ZIP entry can have two distinct Boot URLs.
                let logical = child.is_some() && !physical_version;
                let index = match offsets.entry((entry, child, logical)) {
                    std::collections::hash_map::Entry::Occupied(entry) => {
                        data.with_access(*entry.get(), access)?
                    }
                    std::collections::hash_map::Entry::Vacant(slot) => {
                        let zip = linker.classes.resource_is_zip(entry);
                        let url_flag = if entry.malformed_jar_url {
                            has_bad_jar_url = true;
                            BAD_JAR_URL
                        } else {
                            0
                        };
                        let shared = if share_row {
                            linker.classes.shared_jar_member(entry)
                        } else {
                            None
                        };
                        let index = if let Some((key, origin)) = shared
                            && let Some((first, member)) = shared_members.get(&key)
                        {
                            let address = classpath_address(child, logical, Some(origin), member)?;
                            let row = &data.entries[*first as usize..];
                            let flags = (row[ENTRY_FLAGS as usize] & !BAD_JAR_URL) | url_flag;
                            data.record(
                                row[0],
                                row[1],
                                flags,
                                address,
                                module,
                                access,
                                row[ENTRY_SOURCE as usize],
                            )?
                        } else {
                            let key = shared.map(|(key, _)| key);
                            let (body, stored, member, archive) =
                                if let Some((bytes, stored, member)) =
                                    linker.classes.root_library_resource(entry)?
                                {
                                    (ResourceBody::Library(bytes), stored, member, None)
                                } else {
                                    let (bytes, stored, member, archive) =
                                        linker.classes.read_resource(entry)?;
                                    (ResourceBody::Data(bytes), stored, member, archive)
                                };
                            // Boot's nested URLs preserve the spelling requested by
                            // the child loader, even for multi-release directories.
                            // The parent still uses the JDK URL for the same member.
                            let url_member = if entry.directory_alias
                                && child.is_some()
                                && archive.is_none_or(crate::wasm::archive_runtime::web::boot_nested_archive)
                            {
                                member.strip_suffix('/').unwrap_or(&member)
                            } else {
                                &member
                            };
                            let address = classpath_address(child, logical, archive, url_member)?;
                            // Directory files behave like file streams after close.
                            // Only stored ZIP members use the ZIP EOF convention.
                            let mut flags = i32::from(zip && stored) | url_flag;
                            if entry.directory_listing {
                                flags |= DIRECTORY_LISTING;
                            } else if !zip {
                                flags |= DIRECTORY_FILE;
                            }
                            let source = if !zip {
                                data.add_file_stat(
                                    linker.classes.directory_metadata(entry),
                                    match &body {
                                        ResourceBody::Data(bytes) if !entry.directory_listing => {
                                            Some(bytes.len())
                                        }
                                        _ => None,
                                    },
                                )?
                            } else if member.ends_with(".class") {
                                0
                            } else {
                                SOURCE_ZIP
                            };
                            let index = data.append(
                                &mut linker.resources,
                                None,
                                body,
                                flags,
                                address,
                                module,
                                access,
                                source,
                            )?;
                            if let Some(key) = key {
                                shared_members.insert(key, (index, member));
                            }
                            index
                        };
                        *slot.insert(index)
                    }
                };
                // The loader sees the resolved directory URL. Class and Module
                // still check the caller against the original requested name.
                if access == UNRESTRICTED || entry.directory_alias {
                    matches.push(index);
                    if !linker.classes.resource_is_zip(entry) {
                        directory_matches.push(index);
                        directory_system += i32::from(position < resources.system_count);
                    }
                    records[row as usize + RECORD_PLATFORM_COUNT as usize] +=
                        i32::from(position < resources.extension_count);
                    system_count += i32::from(position < resources.system_count);
                    visible_count += 1;
                } else {
                    hidden.push(index);
                }
            }
            if directory_matches.len() > directory_start {
                let count = i32::try_from(directory_matches.len() - directory_start)?;
                directory_rows.extend([
                    records[row as usize],
                    records[row as usize + 1],
                    i32::try_from(directory_start)?,
                    0,
                    0,
                    directory_system,
                    count,
                    count,
                    0,
                ]);
            }
            records[row as usize + RECORD_SYSTEM_COUNT as usize] = system_count;
            records[row as usize + RECORD_APPLICATION_COUNT as usize] = visible_count;
            if system_count == 1 && visible_count == 1 && hidden.is_empty() {
                let index = *matches.last().unwrap() as usize;
                let flags = data.entries[index + 2];
                if flags & (DIRECTORY_LISTING | DIRECTORY_FILE | BAD_JAR_URL) == 0 {
                    let start = records[row as usize] as usize;
                    linker.stream_ranges.insert(
                        names[start..].to_vec(),
                        [data.entries[index], data.entries[index + 1], flags],
                    );
                }
            }
            matches.extend(hidden);
        }
        // Share the match range and all loader visibility counts. Only the
        // name offset and length belong to the alias itself.
        for (alias, original) in &aliases {
            let (alias, original) = (alias_offsets[alias], alias_offsets[original]);
            records.copy_within(
                original + RECORD_MATCHES as usize..original + RECORD_WIDTH as usize,
                alias + RECORD_MATCHES as usize,
            );
        }
        records.extend(matches);
        let row_start = i32::try_from(records.len())?;
        let row_count = i32::try_from(directory_rows.len())? / RECORD_WIDTH;
        let directory_offset = i32::try_from(records.len() + directory_rows.len())?;
        for row in directory_rows.chunks_exact_mut(RECORD_WIDTH as usize) {
            let offset = &mut row[RECORD_MATCHES as usize];
            *offset = offset
                .checked_add(directory_offset)
                .context("too many directory resources")?;
        }
        records.extend(directory_rows);
        records.extend(directory_matches);
        // A module ID indexes its [start, count] range of resource name rows.
        let module_index = i32::try_from(records.len())?;
        if let Some((&last, _)) = modules.last_key_value() {
            records.resize(records.len() + 2 * (last as usize + 1), 0);
            for (module, rows) in modules {
                let slot = module_index as usize + 2 * module as usize;
                records[slot] = i32::try_from(records.len())?;
                records[slot + 1] = i32::try_from(rows.len())?;
                records.extend(rows);
            }
        }
        let has_listings = !data.listings.is_empty();
        let ResourceData {
            listings: _,
            mut entries,
            file_stats,
            payload,
            url_text,
            mut addresses,
        } = data;
        addresses.sort_unstable();
        let url_index = i32::try_from(entries.len())?;
        let url_count = i32::try_from(addresses.len())?;
        entries.extend(addresses.into_iter().map(|(_, entry)| entry));
        let module_permissions = i32::try_from(entries.len())?;
        let grants = permissions.finish(&mut names)?;
        let restricted_packages = !grants.is_empty();
        entries.extend(grants);
        let stat_base = i32::try_from(entries.len())? - SOURCE_FILE;
        entries.extend(file_stats);
        let chars = linker.classes.load("[C")?;
        let ints = linker.classes.load("[I")?;
        let bytes = linker.classes.load("[B")?;
        let string = linker.classes.load_builtin(Builtin::String);
        let stream = linker.builtin_instance(Builtin::ArchiveInputStream);
        let names = Segment::append(
            linker,
            chars,
            names.into_iter().flat_map(u16::to_le_bytes).collect(),
            0,
        )?;
        let records = Segment::append(
            linker,
            ints,
            records.into_iter().flat_map(i32::to_le_bytes).collect(),
            rows as usize,
        )?;
        let entries = Segment::append(
            linker,
            ints,
            entries.into_iter().flat_map(i32::to_le_bytes).collect(),
            url_index as usize / (ENTRY_SOURCE as usize + 1),
        )?;
        i32::try_from(url_text.len()).context("resource URL data exceeds Wasm data limits")?;
        let directory = if has_listings {
            let locale = Builtin::Collections(super::collections::Class::Locale);
            Some(DirectoryStream {
                normalize: linker.import(Import::DirectoryLookupName),
                buffered: linker.builtin_instance(Builtin::BufferedInputStream),
                row_start,
                row_count,
                stream: linker.builtin_instance(Builtin::ByteArrayInputStream),
                locale: linker.classes.load_builtin(locale),
                default_locale: super::instant::static_call(
                    stream,
                    locale,
                    "getDefault",
                    "()Ljava/util/Locale;",
                    linker,
                )?,
                listing: linker.import(Import::DirectoryListing),
                release: i32::from(release),
            })
        } else {
            None
        };
        Ok(Self {
            directory,
            stat_base,
            malformed_jar_url: has_bad_jar_url
                .then(|| linker.exception(Builtin::MalformedURLException)),
            payload: payload.finish(&mut linker.resources)?,
            read: linker.import(Import::ResourceBytes),
            copy: linker.import(Import::ResourceCopy),
            byte_array: bytes,
            chars,
            ints,
            string,
            stream,
            names,
            records,
            entries,
            url_text: Segment::append(linker, chars, url_text, 0)?,
            url_index,
            url_count,
            rows,
            module_index,
            module_permissions,
            restricted_packages,
        })
    }

    pub fn signature(self, result: Value) -> Signature {
        Signature {
            params: vec![
                Value::Ref(self.string),
                Value::Ref(self.string),
                Value::Int,
                Value::Int,
            ],
            result: Some(result),
        }
    }

    pub fn search_body(self, null_pointer: u32) -> Body {
        let mut code = vec![W::LocalGet(0)];
        exceptions::check_nonnull(&mut code, 0, null_pointer);
        code.push(W::Drop);
        self.names.init(self.chars, &mut code);
        self.records.init(self.ints, &mut code);
        self.path(&mut code);
        self.search(0, self.rows, &mut code);
        if let Some(directory) = self.directory {
            code.extend([
                W::LocalGet(PATH),
                W::RefCastNonNull(HeapType::Concrete(self.chars)),
                W::LocalGet(PATH_OFFSET),
                W::Call(directory.normalize),
                W::LocalTee(PATH),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(PATH),
                W::RefCastNonNull(HeapType::Concrete(self.chars)),
                W::ArrayLen,
                W::LocalSet(PATH_LENGTH),
                W::I32Const(0),
                W::LocalSet(PATH_OFFSET),
                W::I32Const(0),
                W::LocalSet(LOW),
            ]);
            self.search(directory.row_start, directory.row_count, &mut code);
            code.push(W::End);
        }
        code.extend([W::I32Const(-1), W::End]);
        Body::new(
            [PAYLOAD, PAYLOAD, PAYLOAD]
                .into_iter()
                .chain([ValType::I32; 12]),
            code,
        )
    }

    fn path(self, code: &mut Vec<W<'static>>) {
        let chars = HeapType::Concrete(self.chars);
        code.extend(standard::text(0, self.string, self.chars));
        code.extend([
            W::LocalTee(PATH),
            W::RefCastNonNull(chars),
            W::ArrayLen,
            W::LocalSet(PATH_LENGTH),
            W::LocalGet(3),
            W::If(BlockType::Empty),
            W::LocalGet(PATH_LENGTH),
            W::If(BlockType::Empty),
            W::LocalGet(PATH),
            W::RefCastNonNull(chars),
            W::I32Const(0),
            W::ArrayGetU(self.chars),
            W::I32Const(i32::from(b'/')),
            W::I32Eq,
            W::LocalSet(PATH_OFFSET),
            W::End,
            W::LocalGet(PATH_OFFSET),
            W::If(BlockType::Empty),
            W::LocalGet(PATH_LENGTH),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(PATH_LENGTH),
            W::Else,
            W::LocalGet(1),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        code.extend(standard::text(1, self.string, self.chars));
        code.extend([
            W::LocalTee(PREFIX),
            W::RefCastNonNull(chars),
            W::ArrayLen,
            W::LocalSet(PREFIX_LENGTH),
            W::LocalGet(PATH_LENGTH),
            W::LocalGet(PREFIX_LENGTH),
            W::I32Add,
            W::ArrayNewDefault(self.chars),
            W::LocalTee(JOINED),
            W::RefCastNonNull(chars),
            W::I32Const(0),
            W::LocalGet(PREFIX),
            W::RefCastNonNull(chars),
            W::I32Const(0),
            W::LocalGet(PREFIX_LENGTH),
            W::ArrayCopy {
                array_type_index_dst: self.chars,
                array_type_index_src: self.chars,
            },
            W::LocalGet(JOINED),
            W::RefCastNonNull(chars),
            W::LocalGet(PREFIX_LENGTH),
            W::LocalGet(PATH),
            W::RefCastNonNull(chars),
            W::I32Const(0),
            W::LocalGet(PATH_LENGTH),
            W::ArrayCopy {
                array_type_index_dst: self.chars,
                array_type_index_src: self.chars,
            },
            W::LocalGet(JOINED),
            W::LocalSet(PATH),
            W::LocalGet(PATH_LENGTH),
            W::LocalGet(PREFIX_LENGTH),
            W::I32Add,
            W::LocalSet(PATH_LENGTH),
            W::End,
            W::End,
            W::End,
        ]);
    }

    fn search(self, start: i32, rows: i32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::I32Const(rows),
            W::LocalSet(HIGH),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(LOW),
            W::LocalGet(HIGH),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(LOW),
            W::LocalGet(HIGH),
            W::I32Add,
            W::I32Const(1),
            W::I32ShrU,
            W::LocalTee(MID),
            W::I32Const(RECORD_WIDTH),
            W::I32Mul,
            W::I32Const(start),
            W::I32Add,
            W::LocalSet(RECORD),
        ]);
        self.int(self.records, RECORD, 0, code);
        code.push(W::LocalSet(KEY));
        self.int(self.records, RECORD, 1, code);
        code.push(W::LocalSet(KEY_LENGTH));
        self.compare(code);
        code.extend([W::LocalGet(ORDER), W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend([W::LocalGet(RECORD), W::Return]);
        code.extend([
            W::End,
            W::LocalGet(ORDER),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(MID),
            W::LocalSet(HIGH),
            W::Else,
            W::LocalGet(MID),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(LOW),
            W::End,
            W::Br(0),
            W::End,
            W::End,
        ]);
    }

    fn int(self, segment: Segment, local: u32, offset: i32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::GlobalGet(segment.global),
            W::RefCastNonNull(HeapType::Concrete(self.ints)),
            W::LocalGet(local),
            W::I32Const(offset),
            W::I32Add,
            W::ArrayGet(self.ints),
        ]);
    }

    fn compare(self, code: &mut Vec<W<'static>>) {
        let chars = HeapType::Concrete(self.chars);
        code.extend([
            W::LocalGet(PATH_LENGTH),
            W::LocalGet(KEY_LENGTH),
            W::I32Sub,
            W::LocalSet(ORDER),
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(INDEX),
            W::LocalGet(PATH_LENGTH),
            W::I32GeU,
            W::LocalGet(INDEX),
            W::LocalGet(KEY_LENGTH),
            W::I32GeU,
            W::I32Or,
            W::BrIf(1),
            W::LocalGet(PATH),
            W::RefCastNonNull(chars),
            W::LocalGet(PATH_OFFSET),
            W::LocalGet(INDEX),
            W::I32Add,
            W::ArrayGetU(self.chars),
            W::GlobalGet(self.names.global),
            W::RefCastNonNull(chars),
            W::LocalGet(KEY),
            W::LocalGet(INDEX),
            W::I32Add,
            W::ArrayGetU(self.chars),
            W::I32Sub,
            W::LocalTee(DIFFERENCE),
            W::If(BlockType::Empty),
            W::LocalGet(DIFFERENCE),
            W::LocalSet(ORDER),
            W::Br(2),
            W::End,
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(INDEX),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }

    pub fn lookup<R: Read + Seek>(
        self,
        lookup: Lookup,
        search: u32,
        linker: &mut Linker<R>,
    ) -> Result<Body> {
        const ROW: u32 = 4;
        const COUNT: u32 = 5;
        const ENTRY: u32 = 6;
        const ARRAY: u32 = 7;
        const INDEX: u32 = 8;

        let mut code = Vec::new();
        lookup::remap_name(0, true, linker, &mut code)?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(search),
            W::LocalTee(ROW),
            W::I32Const(0),
            W::I32GeS,
            W::If(BlockType::Empty),
        ]);
        self.int(self.records, ROW, RECORD_APPLICATION_COUNT, &mut code);
        code.push(W::LocalSet(COUNT));
        for (scope, end, start) in [
            (0, RECORD_BOOT_COUNT, None),
            (PLATFORM, RECORD_PLATFORM_COUNT, None),
            (SYSTEM, RECORD_SYSTEM_COUNT, None),
            (
                PLATFORM_LOCAL,
                RECORD_PLATFORM_COUNT,
                Some(RECORD_BOOT_COUNT),
            ),
            (
                SYSTEM_LOCAL,
                RECORD_SYSTEM_COUNT,
                Some(RECORD_PLATFORM_COUNT),
            ),
            (
                SYSTEM_UNNAMED,
                RECORD_SYSTEM_COUNT,
                Some(RECORD_BUILTIN_COUNT),
            ),
            (
                APPLICATION_LOCAL,
                RECORD_APPLICATION_COUNT,
                Some(RECORD_SYSTEM_COUNT),
            ),
        ] {
            code.extend([
                W::LocalGet(2),
                W::I32Const(i32::from(scope)),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            self.int(self.records, ROW, end, &mut code);
            if let Some(start) = start {
                self.int(self.records, ROW, start, &mut code);
                code.extend([W::LocalTee(ENTRY), W::I32Sub]);
            }
            code.extend([W::LocalSet(COUNT), W::End]);
        }
        self.int(self.records, ROW, RECORD_MATCHES, &mut code);
        code.extend([W::LocalGet(ENTRY), W::I32Add, W::LocalSet(ROW), W::End]);

        if lookup == Lookup::All {
            linker.classes.load("[Ljava/lang/Object;")?;
            let array = linker.classes.reference_array().unwrap();
            code.extend([
                W::LocalGet(COUNT),
                W::ArrayNewDefault(array),
                W::LocalSet(ARRAY),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(INDEX),
                W::LocalGet(COUNT),
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(ARRAY),
                W::RefCastNonNull(HeapType::Concrete(array)),
                W::LocalGet(INDEX),
                W::LocalGet(ROW),
                W::LocalGet(INDEX),
                W::I32Add,
                W::LocalSet(ENTRY),
            ]);
            self.int(self.records, ENTRY, 0, &mut code);
            indexed_url(linker, &mut code);
            code.extend([
                W::ArraySet(array),
                W::LocalGet(INDEX),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(INDEX),
                W::Br(0),
                W::End,
                W::End,
                W::LocalGet(ARRAY),
            ]);
            super::collections::enumerate(1, linker, &mut code);
            code.push(W::End);
            return Ok(Body::new(
                [
                    ValType::I32,
                    ValType::I32,
                    ValType::I32,
                    PAYLOAD,
                    ValType::I32,
                ],
                code,
            ));
        }
        code.extend([
            W::LocalGet(COUNT),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        self.int(self.records, ROW, 0, &mut code);
        if lookup == Lookup::Stream {
            code.push(W::LocalSet(ENTRY));
            self.open_stream(ENTRY, ROW, false, &mut code);
        } else {
            indexed_url(linker, &mut code);
        }
        code.push(W::End);
        Ok(Body::new([ValType::I32; 3], code))
    }

    fn check_jar_url(self, entry: u32, direct: bool, code: &mut Vec<W<'static>>) {
        let Some(error) = self.malformed_jar_url else {
            return;
        };
        self.int(self.entries, entry, ENTRY_FLAGS, code);
        code.extend([
            W::I32Const(BAD_JAR_URL),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        if direct {
            code.extend(exceptions::throw_new(error));
        } else {
            code.extend([W::RefNull(NULL_REF), W::Return]);
        }
        code.push(W::End);
    }

    pub(super) fn open_stream(
        self,
        entry: u32,
        start: u32,
        direct: bool,
        code: &mut Vec<W<'static>>,
    ) {
        self.entries.init(self.ints, code);
        // A fragment or a Boot query can hide the !/ separator even
        // when the class loader successfully opened the backing JAR.
        self.check_jar_url(entry, direct, code);
        if let Some(directory) = self.directory {
            self.int(self.entries, entry, ENTRY_FLAGS, code);
            code.extend([
                W::I32Const(DIRECTORY_LISTING),
                W::I32And,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            self.int(self.entries, entry, 0, code);
            self.int(self.entries, entry, 1, code);
            code.push(W::I64Const(self.payload));
            self.read_bytes(code);
            code.extend([
                W::Call(directory.default_locale),
                W::RefCastNonNull(HeapType::Concrete(directory.locale)),
                W::I32Const(directory.release),
                W::Call(directory.listing),
                W::I32Const(0), // ByteArrayInputStream.pos
            ]);
            self.int(self.entries, entry, 1, code);
            code.extend([
                W::I32Const(0),
                W::StructNew(directory.stream),
                W::Else,
                W::Block(BlockType::Result(PAYLOAD)),
            ]);
        }
        self.int(self.entries, entry, 0, code);
        code.extend([W::LocalTee(start), W::LocalGet(start), W::LocalGet(start)]);
        self.int(self.entries, entry, 1, code);
        code.push(W::I32Add); // end
        self.int(self.entries, entry, ENTRY_FLAGS, code);
        code.extend([W::I64Const(self.payload), W::StructNew(self.stream)]);
        if let Some(directory) = self.directory {
            // FileURLConnection buffers file reads. Keep ordinary archive
            // streams on the direct payload path, including stored members.
            self.int(self.entries, entry, ENTRY_FLAGS, code);
            code.extend([
                W::I32Const(DIRECTORY_FILE),
                W::I32And,
                W::I32Eqz,
                W::BrIf(0),
            ]);
            buffered::wrap(directory.buffered, self.byte_array, code);
            code.extend([W::End, W::End]);
        }
    }

    pub(super) fn entry_bytes(self, entry: u32, code: &mut Vec<W<'static>>) {
        self.entries.init(self.ints, code);
        self.int(self.entries, entry, 0, code);
        self.int(self.entries, entry, 1, code);
        code.push(W::I64Const(self.payload));
        self.read_bytes(code);
    }

    // The stack holds the offset, length and originating payload key.
    fn read_bytes(self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::I32Const(0),
            W::ArrayNewDefault(self.byte_array),
            W::Call(self.read),
            W::RefCastNonNull(HeapType::Concrete(self.byte_array)),
        ]);
    }

    pub(super) fn zip_resource(self, entry: u32, code: &mut Vec<W<'static>>) {
        self.entries.init(self.ints, code);
        self.int(self.entries, entry, ENTRY_SOURCE, code);
        code.extend([W::I32Const(SOURCE_ZIP), W::I32Eq]);
    }

    fn is_file(self, entry: u32, code: &mut Vec<W<'static>>) {
        self.entries.init(self.ints, code);
        self.int(self.entries, entry, ENTRY_SOURCE, code);
        code.extend([W::I32Const(SOURCE_FILE), W::I32GeS]);
    }

    fn file_stat(self, entry: u32, modified: bool, code: &mut Vec<W<'static>>) {
        self.entries.init(self.ints, code);
        self.int(self.entries, entry, ENTRY_SOURCE, code);
        code.push(W::LocalSet(entry));
        let offset = self.stat_base + if modified { 2 } else { 0 };
        self.int(self.entries, entry, offset, code);
        code.push(W::I64ExtendI32U);
        self.int(self.entries, entry, offset + 1, code);
        code.extend([W::I64ExtendI32U, W::I64Const(32), W::I64Shl, W::I64Or]);
    }

    pub(super) fn url_address(self, entry: u32, full: bool, code: &mut Vec<W<'static>>) {
        let prefix = if full { 0 } else { 4 }; // length of "jar:" or "jrt:"
        self.entries.init(self.ints, code);
        self.int(self.entries, entry, 3, code);
        code.extend([W::I32Const(prefix * 2), W::I32Add]);
        self.int(self.entries, entry, 4, code);
        code.extend([W::I32Const(prefix), W::I32Sub, W::I32Const(2), W::I32Mul]);
        self.url_text.read_range(self.chars, code);
        code.push(W::StructNew(self.string));
    }
}

const PATH: u32 = 4;
const PREFIX: u32 = 5;
const JOINED: u32 = 6;
const PATH_LENGTH: u32 = 7;
const PATH_OFFSET: u32 = 8;
const PREFIX_LENGTH: u32 = 9;
const HIGH: u32 = 10;
const LOW: u32 = 11;
const MID: u32 = 12;
const RECORD: u32 = 13;
const KEY: u32 = 14;
const KEY_LENGTH: u32 = 15;
const ORDER: u32 = 16;
const INDEX: u32 = 17;
const DIFFERENCE: u32 = 18;
