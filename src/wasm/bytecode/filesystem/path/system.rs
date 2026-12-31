//! File system and provider objects backed by the archive runtime.

mod detector;
mod matcher;
mod principal;
mod providers;
pub(super) mod zip;

pub(super) use matcher::ErrorMethod;
use providers::{UriDispatch, UriOperation};

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, MethodRef, PROTECTED, PUBLIC, STATIC, VARARGS},
    wasm::{
        archive_runtime::{Import, filesystem::ROOT},
        bytecode::{
            Body, collections, concat,
            documents::{nonnull, virtual_call},
            exceptions::{self, Builtin, PAYLOAD},
            link::{Linker, NULL_REF},
            standard,
        },
    },
};

use super::{Class, Class::*, cast};

pub(in crate::wasm::bytecode) const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
pub(super) const PROBE: &str = "(Ljava/nio/file/Path;)Ljava/lang/String;";
const FS: &str = "()Ljava/nio/file/FileSystem;";
const PROVIDER: &str = "()Ljava/nio/file/spi/FileSystemProvider;";
const PATH_FACTORY: &str = "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;";
const ITERABLE: &str = "()Ljava/lang/Iterable;";
const SET: &str = "()Ljava/util/Set;";
const STRING: &str = "()Ljava/lang/String;";
const BOOL: &str = "()Z";
const LIST: &str = "()Ljava/util/List;";
const PATH_MATCHER: &str = "(Ljava/lang/String;)Ljava/nio/file/PathMatcher;";
const MATCHES: &str = "(Ljava/nio/file/Path;)Z";
const URI_FS: &str = "(Ljava/net/URI;)Ljava/nio/file/FileSystem;";
const URI_PATH: &str = "(Ljava/net/URI;)Ljava/nio/file/Path;";
const PATH_OPEN: &str = "(Ljava/nio/file/Path;)Ljava/nio/file/FileSystem;";
const PATH_ENV: &str = "(Ljava/nio/file/Path;Ljava/util/Map;)Ljava/nio/file/FileSystem;";
const PATH_LOADER: &str = "(Ljava/nio/file/Path;Ljava/lang/ClassLoader;)Ljava/nio/file/FileSystem;";
const PATH_ENV_LOADER: &str =
    "(Ljava/nio/file/Path;Ljava/util/Map;Ljava/lang/ClassLoader;)Ljava/nio/file/FileSystem;";
const URI_NEW_FS: &str = "(Ljava/net/URI;Ljava/util/Map;)Ljava/nio/file/FileSystem;";
const URI_NEW_WITH_LOADER: &str =
    "(Ljava/net/URI;Ljava/util/Map;Ljava/lang/ClassLoader;)Ljava/nio/file/FileSystem;";

#[derive(Clone, Copy, Debug)]
pub(in crate::wasm::bytecode) enum Singleton {
    FileSystem,
    Provider,
    Installed,
    FileTypeDetectors,
    BasicViews,
    Lookup,
    Owner,
    Group,
    Everyone,
}
pub(in crate::wasm::bytecode) const SINGLETON_COUNT: usize = Singleton::Everyone as usize + 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    AbstractPath,
    Constructor,
    Probe,
    DefaultStatic,
    Principal(principal::Op),
    DefaultPath,
    Provider,
    String(&'static str),
    Boolean(bool),
    Unsupported,
    Roots,
    Views,
    MakePath,
    Installed,
    Matcher,
    Matches,
    PatternError(ErrorMethod),
    Select(UriDispatch),
    OpenPath { env: bool, loader: bool },
    ProviderUri(UriOperation),
    Archive(zip::Op),
    PathUri,
}

pub(super) fn zip_signatures(
    class: Class,
) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
    zip::Op::signatures(class)
}

pub(super) fn pattern_error_signatures(
    class: Class,
) -> impl std::iter::Iterator<Item = (&'static str, &'static str)> {
    ErrorMethod::operation_signatures(class)
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Self;
        (Files, "probeContentType", PROBE) => Self::Probe,
        (FileTypeDetector, "probeContentType", PROBE) => Self::Abstract,
        (FileSystem | Provider | PrincipalLookup | FileTypeDetector, "<init>", "()V") => Self::Constructor,
        (FileSystems, "getDefault", FS) => Self::DefaultStatic,
        (FileSystems, "getFileSystem", URI_FS) => Self::Select(UriDispatch::Open),
        (FileSystems, "newFileSystem", URI_NEW_FS) => Self::Select(UriDispatch::Create(false)),
        (FileSystems, "newFileSystem", URI_NEW_WITH_LOADER) => Self::Select(UriDispatch::Create(true)),
        (FileSystems, "newFileSystem", PATH_OPEN | PATH_ENV | PATH_LOADER | PATH_ENV_LOADER) => Self::OpenPath {
            env: matches!(descriptor, PATH_ENV | PATH_ENV_LOADER),
            loader: matches!(descriptor, PATH_LOADER | PATH_ENV_LOADER),
        },
        (Paths, "get", URI_PATH) => Self::Select(UriDispatch::Path(8)),
        (Path, "of", URI_PATH) => Self::Select(UriDispatch::Path(11)),
        (Path, "getFileSystem", FS) => Self::Abstract,
        (UnixPath, "getFileSystem", FS) => Self::DefaultPath,
        (Path, "toUri", "()Ljava/net/URI;") => Self::Abstract,
        (UnixPath, "toUri", "()Ljava/net/URI;") => Self::PathUri,
        (FileSystem, "provider", PROVIDER) => Self::Abstract,
        (FileSystem, "isOpen" | "isReadOnly", BOOL) => Self::Abstract,
        (FileSystem, "getSeparator", STRING) => Self::Abstract,
        (FileSystem, "getRootDirectories" | "getFileStores", ITERABLE) => Self::Abstract,
        (FileSystem, "close", "()V") => Self::Abstract,
        (FileSystem, "supportedFileAttributeViews", SET) => Self::Abstract,
        (FileSystem, "getPath", PATH_FACTORY) => Self::AbstractPath,
        (FileSystem, "getPathMatcher", PATH_MATCHER) => Self::Abstract,
        (FileSystem, "getUserPrincipalLookupService", "()Ljava/nio/file/attribute/UserPrincipalLookupService;") => Self::Abstract,
        (FileSystem, "newWatchService", "()Ljava/nio/file/WatchService;") => Self::Abstract,
        (WasiFileSystem, "getUserPrincipalLookupService", "()Ljava/nio/file/attribute/UserPrincipalLookupService;") => Self::Principal(principal::Op::Service),
        (PrincipalLookup, "lookupPrincipalByName", "(Ljava/lang/String;)Ljava/nio/file/attribute/UserPrincipal;") => Self::Abstract,
        (PrincipalLookup, "lookupPrincipalByGroupName", "(Ljava/lang/String;)Ljava/nio/file/attribute/GroupPrincipal;") => Self::Abstract,
        (WasiLookup, "lookupPrincipalByName", "(Ljava/lang/String;)Ljava/nio/file/attribute/UserPrincipal;") => Self::Principal(principal::Op::Lookup(false)),
        (WasiLookup, "lookupPrincipalByGroupName", "(Ljava/lang/String;)Ljava/nio/file/attribute/GroupPrincipal;") => Self::Principal(principal::Op::Lookup(true)),
        (PrincipalMissing, "<init>", "(Ljava/lang/String;)V") => Self::Principal(principal::Op::Init),
        (PrincipalMissing, "getName", STRING) => Self::Principal(principal::Op::MissingName),
        (WasiUser | WasiGroup, "getName" | "toString", STRING) => Self::Principal(principal::Op::Name(class)),
        (WasiUser | WasiGroup, "hashCode", "()I") => Self::Principal(principal::Op::Hash(class)),
        (WasiUser | WasiGroup, "equals", "(Ljava/lang/Object;)Z") => Self::Principal(principal::Op::Equal(class)),
        (WasiFileSystem, "provider", PROVIDER) => Self::Provider,
        (WasiFileSystem, "isOpen", BOOL) => Self::Boolean(true),
        (WasiFileSystem, "isReadOnly", BOOL) => Self::Boolean(false),
        (WasiFileSystem, "getSeparator", STRING) => Self::String(ROOT),
        (WasiFileSystem, "getRootDirectories", ITERABLE) => Self::Roots,
        (WasiFileSystem, "close", "()V") => Self::Unsupported,
        (WasiFileSystem, "supportedFileAttributeViews", SET) => Self::Views,
        (WasiFileSystem, "getPath", PATH_FACTORY) => Self::MakePath,
        (WasiFileSystem, "getPathMatcher", PATH_MATCHER) => Self::Matcher,
        (Provider, "getScheme", STRING) => Self::Abstract,
        (JrtAttributes, "isOther", BOOL) => Self::Boolean(false),
        (ZipAttributes, "isSymbolicLink" | "isOther", BOOL) => Self::Boolean(false),
        (JrtView | ZipView, "name", STRING) => Self::String("basic"),
        (ZipPosixView, "name", STRING) => Self::String("posix"),
        (ZipOwnerView, "name", STRING) => Self::String("owner"),
        (ZipProvider | JrtProvider, "isHidden", "(Ljava/nio/file/Path;)Z") => Self::Boolean(false),
        (JrtProvider, "getScheme", STRING) => Self::String("jrt"),
        (ZipProvider, "getScheme", STRING) => Self::String("jar"),
        (ZipSystem | JrtSystem, "getSeparator", STRING) => Self::String(ROOT),
        (ZipStore,"type",STRING)=>Self::String("zipfs"),
        (JrtSystem, "toString", STRING) => Self::String("jrt:/"),
        (JrtStore, "name", STRING) => Self::String("jrt://"),
        (JrtStore, "type", STRING) => Self::String("jrtfs"),
        (JrtStore, "getTotalSpace" | "getUsableSpace" | "getUnallocatedSpace", "()J") => Self::Unsupported,
        (JrtStore, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Unsupported,
        (JrtSystem | JrtStore, "isReadOnly", BOOL) => Self::Boolean(true),
        (ZipSystem | JrtSystem, "getPathMatcher", PATH_MATCHER) => Self::Matcher,
        (ZipSystem | JrtSystem, "newWatchService", "()Ljava/nio/file/WatchService;") => Self::Unsupported,
        (ZipSystem | JrtSystem, "getUserPrincipalLookupService", "()Ljava/nio/file/attribute/UserPrincipalLookupService;") => Self::Unsupported,
        (WasiProvider, "getScheme", STRING) => Self::String("file"),
        (Provider, "installedProviders", LIST) => Self::Installed,
        (Provider, "getPath", URI_PATH) => Self::Abstract,
        (Provider, "getFileSystem", URI_FS) => Self::Abstract,
        (Provider, "newFileSystem", URI_NEW_FS) => Self::Abstract,
        (Provider, "newFileSystem", PATH_ENV) => Self::Unsupported,
        (WasiProvider, "getPath", URI_PATH) => Self::ProviderUri(UriOperation::Path),
        (WasiProvider, "getFileSystem", URI_FS) => Self::ProviderUri(UriOperation::Open),
        (WasiProvider, "newFileSystem", URI_NEW_FS) => Self::ProviderUri(UriOperation::Create),
        (PathMatcher, "matches", MATCHES) => Self::Abstract,
        (WasiMatcher, "matches", MATCHES) => Self::Matches,
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| zip::Op::find(class, name, descriptor).map(Self::Archive))
            .or_else(|| matcher::ErrorMethod::find(class, name, descriptor).map(Self::PatternError))
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::AbstractPath => ABSTRACT | VARARGS,
                Self::MakePath | Self::Archive(zip::Op::MakePath) => VARARGS,
                Self::Probe
                | Self::DefaultStatic
                | Self::Installed
                | Self::Select(_)
                | Self::OpenPath { .. } => STATIC,
                Self::Constructor => return PROTECTED,
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Select(UriDispatch::Path(release)) => release,
            Self::OpenPath {
                env: false,
                loader: true,
            } => 8,
            Self::OpenPath { .. } => 13,
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Abstract | Self::AbstractPath => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::Constructor => Vec::new(),
            Self::Probe => detector::probe(linker, &mut code)?,
            Self::Principal(op) => op.emit(linker, &mut code)?,
            Self::DefaultStatic | Self::DefaultPath => {
                default_file_system(linker, &mut code);
                Vec::new()
            }
            Self::Provider => {
                default_provider(linker, &mut code);
                Vec::new()
            }
            Self::Boolean(value) => {
                code.push(W::I32Const(i32::from(value)));
                Vec::new()
            }
            Self::String(value) => {
                code.push(W::Call(concat::word(value, linker)));
                Vec::new()
            }
            Self::Unsupported => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Vec::new()
            }
            Self::Roots => {
                let root = concat::word(ROOT, linker);
                let path = linker.builtin_instance(Builtin::NioPath(UnixPath));
                collections::singleton_list(linker, &mut code, |code| {
                    code.extend([W::Call(root), W::StructNew(path)]);
                })?;
                Vec::new()
            }
            Self::Views => views(linker, &mut code)?,
            Self::MakePath => {
                let get = static_call(Builtin::NioPath(Paths), "get", PATH_FACTORY, linker)?;
                code.extend([W::LocalGet(1), W::LocalGet(2), W::Call(get)]);
                Vec::new()
            }
            Self::Installed => providers::installed(linker, &mut code)?,
            Self::Matcher => matcher::make(linker, &mut code)?,
            Self::Matches => matcher::matches(linker, &mut code)?,
            Self::PatternError(method) => method.emit(linker, &mut code)?,
            Self::OpenPath { env, loader } => providers::open_path(env, loader, linker, &mut code)?,
            Self::Select(dispatch) => providers::select(dispatch, linker, &mut code)?,
            Self::Archive(op) => op.emit(linker, &mut code)?,
            Self::ProviderUri(operation) => providers::local_uri(operation, linker, &mut code)?,
            Self::PathUri => providers::path_uri(linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn default_file_system<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    singleton(
        Singleton::FileSystem,
        Builtin::NioPath(WasiFileSystem),
        linker,
        code,
    );
}

fn default_provider<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    singleton(
        Singleton::Provider,
        Builtin::NioPath(WasiProvider),
        linker,
        code,
    );
}

fn singleton<R: Read + Seek>(
    key: Singleton,
    builtin: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.builtin_instance(builtin);
    let global = linker.filesystem_singleton(key, builtin);
    crate::wasm::bytecode::resource::load_or_init_default(class, global, code);
}

fn views<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use collections::Class::{Collections, HashSet, UnmodifiableSet};
    let global =
        linker.filesystem_singleton(Singleton::BasicViews, Builtin::Collections(UnmodifiableSet));
    let (set, init) = constructor(
        Builtin::Collections(HashSet),
        "(Ljava/util/Collection;)V",
        linker,
    )?;
    let wrap = static_call(
        Builtin::Collections(Collections),
        "unmodifiableSet",
        "(Ljava/util/Set;)Ljava/util/Set;",
        linker,
    )?;
    code.extend([
        W::GlobalGet(global),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(set),
        W::LocalTee(1),
    ]);
    let add = virtual_call(
        Builtin::Collections(HashSet),
        "add",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    let basic = concat::word("basic", linker);
    collections::singleton_list(linker, code, |code| code.push(W::Call(basic)))?;
    code.extend([
        W::Call(init),
        W::LocalGet(1),
        W::Call(concat::word("posix", linker)),
        W::Call(add),
        W::Drop,
        W::LocalGet(1),
        W::Call(concat::word("dos", linker)),
        W::Call(add),
        W::Drop,
        W::LocalGet(1),
        W::Call(concat::word("unix", linker)),
        W::Call(add),
        W::Drop,
        W::LocalGet(1),
        W::Call(concat::word("user", linker)),
        W::Call(add),
        W::Drop,
        W::LocalGet(1),
        W::Call(concat::word("owner", linker)),
        W::Call(add),
        W::Drop,
        W::LocalGet(1),
        W::Call(wrap),
        W::GlobalSet(global),
        W::End,
        W::GlobalGet(global),
    ]);
    Ok(vec![PAYLOAD])
}

fn static_call<R: Read + Seek>(
    owner: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        owner.is_interface(),
    )
}

fn constructor<R: Read + Seek>(
    owner: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let class = linker.builtin_instance(owner);
    let init = linker
        .construct(
            class,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: descriptor.into(),
            },
            class,
            class,
        )?
        .context("missing filesystem constructor")?;
    Ok((class, init))
}

pub(super) fn signature(owner: &str, name: &str, descriptor: &str) -> Option<&'static str> {
    if name != "newFileSystem" {
        return None;
    }
    match (owner, descriptor) {
        ("java/nio/file/FileSystems" | "java/nio/file/spi/FileSystemProvider", PATH_ENV) => Some(
            "(Ljava/nio/file/Path;Ljava/util/Map<Ljava/lang/String;*>;)Ljava/nio/file/FileSystem;",
        ),
        ("java/nio/file/FileSystems", PATH_ENV_LOADER) => Some(
            "(Ljava/nio/file/Path;Ljava/util/Map<Ljava/lang/String;*>;Ljava/lang/ClassLoader;)Ljava/nio/file/FileSystem;",
        ),
        ("java/nio/file/FileSystems" | "java/nio/file/spi/FileSystemProvider", URI_NEW_FS) => {
            Some("(Ljava/net/URI;Ljava/util/Map<Ljava/lang/String;*>;)Ljava/nio/file/FileSystem;")
        }
        ("java/nio/file/FileSystems", URI_NEW_WITH_LOADER) => Some(
            "(Ljava/net/URI;Ljava/util/Map<Ljava/lang/String;*>;Ljava/lang/ClassLoader;)Ljava/nio/file/FileSystem;",
        ),
        _ => None,
    }
}
