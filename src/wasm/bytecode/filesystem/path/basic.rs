//! BasicFileAttributes and provider-backed file timestamp views.

pub(super) mod owner;
pub(super) mod posix;
use owner::{GET as OWNER_GET, READ as OWNER_READ, SET as OWNER_SET, WRITE as OWNER_WRITE};
use posix::{GROUP, PERMISSIONS, POSIX_READ, SET_GROUP, SET_PERMISSIONS};

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, INTERFACE, PRIVATE, PUBLIC, STATIC, VARARGS},
    wasm::{
        archive_runtime::{Import, filesystem::basic as abi},
        bytecode::{
            Body,
            boxing::Primitive,
            builder::TextBuilder,
            concat,
            documents::{field, nonnull, throw, virtual_call},
            exceptions::{Builtin, PAYLOAD},
            link::{Linker, NULL_REF},
        },
    },
};

use super::{
    Class, Layout, attributes, cast, channel, directory, file_store, file_time, input,
    system::EXTERN,
};

pub(super) const QUERY: &str = "(Ljava/nio/file/Path;Ljava/lang/Class;[Ljava/nio/file/LinkOption;)Ljava/nio/file/attribute/BasicFileAttributes;";
pub(super) const VIEW: &str = "(Ljava/nio/file/Path;Ljava/lang/Class;[Ljava/nio/file/LinkOption;)Ljava/nio/file/attribute/FileAttributeView;";
const READ: &str = "()Ljava/nio/file/attribute/BasicFileAttributes;";
pub(super) const SET: &str = "(Ljava/nio/file/attribute/FileTime;Ljava/nio/file/attribute/FileTime;Ljava/nio/file/attribute/FileTime;)V";
const SIZE: &str = "(Ljava/nio/file/Path;)J";
const LAST_MODIFIED: &str =
    "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Ljava/nio/file/attribute/FileTime;";
const SET_MODIFIED: &str =
    "(Ljava/nio/file/Path;Ljava/nio/file/attribute/FileTime;)Ljava/nio/file/Path;";
pub(super) const TIME: &str = "()Ljava/nio/file/attribute/FileTime;";
pub(super) const LINK_OPTIONS: &str = "[Ljava/nio/file/LinkOption;";
const LONG_TEXT: &str = "(J)Ljava/lang/String;";
const DOS_READ: &str = "()Ljava/nio/file/attribute/DosFileAttributes;";
const DOS_VIEW: Builtin = Builtin::NioPath(Class::FileStore(file_store::Kind::Dos));
pub(super) const BASIC_VIEW: Builtin = Builtin::NioPath(Class::FileStore(file_store::Kind::Basic));
const FILE_TIME: Builtin = Builtin::NioPath(Class::FileTime);
const FILESYSTEM_PROVIDER: Builtin = Builtin::NioPath(Class::Provider);
const CACHED_KEY: u32 = 1;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Kind {
    Attributes,
    UnixAttributes,
    PosixAttributes,
    DosAttributes,
    UnixDos,
    DosView,
    UnixPosix,
    PosixView,
    UnixView,
    OwnerView,
    UserView,
    Key,
}

use Kind::*;

fn builtin(kind: Kind) -> Builtin {
    Builtin::NioPath(Class::BasicFile(kind))
}

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Attributes => "java/nio/file/attribute/BasicFileAttributes",
            PosixAttributes => "java/nio/file/attribute/PosixFileAttributes",
            DosAttributes => "java/nio/file/attribute/DosFileAttributes",
            UnixDos => "sun/nio/fs/LinuxDosFileAttributeView$1",
            DosView => "sun/nio/fs/LinuxDosFileAttributeView",
            UnixPosix => "sun/nio/fs/UnixFileAttributes",
            PosixView => "sun/nio/fs/UnixFileAttributeViews$Posix",
            UnixAttributes => "sun/nio/fs/UnixFileAttributes$UnixAsBasicFileAttributes",
            OwnerView => "sun/nio/fs/FileOwnerAttributeViewImpl",
            UserView => "sun/nio/fs/LinuxUserDefinedFileAttributeView",
            UnixView => "sun/nio/fs/UnixFileAttributeViews$Basic",
            Key => "sun/nio/fs/UnixFileKey",
        }
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Attributes | PosixAttributes | DosAttributes => PUBLIC | ABSTRACT | INTERFACE,
            UnixAttributes | UnixDos => PRIVATE,
            UnixView | OwnerView | UserView | DosView | PosixView | UnixPosix | Key => 0,
        }
    }

    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            UnixAttributes | PosixAttributes | DosAttributes => {
                &[Builtin::NioPath(Class::BasicFile(Attributes))]
            }
            UnixPosix => &[Builtin::NioPath(Class::BasicFile(PosixAttributes))],
            PosixView => &[posix::VIEW_TYPE],
            DosView => &[DOS_VIEW],
            UnixDos => &[Builtin::NioPath(Class::BasicFile(DosAttributes))],
            UnixView => &[BASIC_VIEW],
            OwnerView => &[owner::VIEW_TYPE],
            UserView => &[Builtin::NioPath(Class::FileStore(file_store::Kind::User))],
            _ => &[],
        }
    }

    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Attributes | PosixAttributes | DosAttributes | PosixView | DosView => &[],
            UnixPosix => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD],
            UnixAttributes | UnixDos => &[EXTERN, PAYLOAD],
            UnixView | OwnerView | UserView => &[PAYLOAD, ValType::I32],
            Key => &[ValType::I64, ValType::I64],
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    AbstractOptions,
    Query(bool),
    WasiQuery(bool),
    SizeOrModified(bool),
    SetModified,
    ViewName(&'static str),
    Owner(bool),
    ViewOwner(bool),
    Read,
    ViewBridge(bool),
    DosFlag(i32),
    SetDosFlag(i32),
    Principal(bool),
    Permissions,
    SetGroup,
    SetPermissions,
    Set,
    Time(i32),
    Kind(i32),
    Size,
    FileKey,
    KeyEquals,
    KeyHash,
    KeyText,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Files, "readAttributes", QUERY) => Self::Query(false),
        (Class::Files, "getFileAttributeView", VIEW) => Self::Query(true),
        (Class::Provider, "readAttributes", QUERY) => Self::AbstractOptions,
        (Class::Provider, "getFileAttributeView", VIEW) => Self::AbstractOptions,
        (Class::WasiProvider, "readAttributes", QUERY) => Self::WasiQuery(false),
        (Class::WasiProvider, "getFileAttributeView", VIEW) => Self::WasiQuery(true),
        (Class::Files, "size", SIZE) => Self::SizeOrModified(false),
        (Class::Files, "getLastModifiedTime", LAST_MODIFIED) => Self::SizeOrModified(true),
        (Class::Files, "setLastModifiedTime", SET_MODIFIED) => Self::SetModified,
        (Class::FileStore(file_store::Kind::Basic), "readAttributes", READ) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Basic), "setTimes", SET) => Self::Abstract,
        (Class::BasicFile(UnixView), "name", "()Ljava/lang/String;") => Self::ViewName("basic"),
        (Class::Files, "getOwner", OWNER_GET) => Self::Owner(false),
        (Class::Files, "setOwner", OWNER_SET) => Self::Owner(true),
        (Class::FileStore(file_store::Kind::Owner), "getOwner", OWNER_READ) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Owner), "setOwner", OWNER_WRITE) => Self::Abstract,
        (Class::BasicFile(UserView), "name", "()Ljava/lang/String;") => Self::ViewName("user"),
        (Class::BasicFile(OwnerView), "name", "()Ljava/lang/String;") => Self::ViewName("owner"),
        (Class::BasicFile(OwnerView), "getOwner", OWNER_READ) => Self::ViewOwner(false),
        (Class::BasicFile(OwnerView), "setOwner", OWNER_WRITE) => Self::ViewOwner(true),
        (Class::FileStore(file_store::Kind::Posix), "readAttributes", POSIX_READ) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Posix), "readAttributes", READ) => Self::ViewBridge(false),
        (Class::FileStore(file_store::Kind::Posix), "setPermissions", SET_PERMISSIONS) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Posix), "setGroup", SET_GROUP) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Dos), "readAttributes", DOS_READ) => Self::Abstract,
        (Class::FileStore(file_store::Kind::Dos), "readAttributes", READ) => Self::ViewBridge(true),
        (Class::FileStore(file_store::Kind::Dos), "setReadOnly" | "setArchive" | "setSystem" | "setHidden", "(Z)V") => Self::Abstract,
        (Class::BasicFile(DosView), "name", "()Ljava/lang/String;") => Self::ViewName("dos"),
        (Class::BasicFile(DosView), "readAttributes", DOS_READ) => Self::Read,
        (Class::BasicFile(DosView), "readAttributes", READ) => Self::ViewBridge(true),
        (Class::BasicFile(DosAttributes), "isReadOnly" | "isArchive" | "isHidden" | "isSystem", "()Z") => Self::Abstract,
        (Class::BasicFile(DosView), "setReadOnly", "(Z)V") => Self::SetDosFlag(1),
        (Class::BasicFile(DosView), "setHidden", "(Z)V") => Self::SetDosFlag(2),
        (Class::BasicFile(DosView), "setSystem", "(Z)V") => Self::SetDosFlag(4),
        (Class::BasicFile(DosView), "setArchive", "(Z)V") => Self::SetDosFlag(32),
        (Class::BasicFile(UnixDos), "isReadOnly", "()Z") => Self::DosFlag(1),
        (Class::BasicFile(UnixDos), "isHidden", "()Z") => Self::DosFlag(2),
        (Class::BasicFile(UnixDos), "isSystem", "()Z") => Self::DosFlag(4),
        (Class::BasicFile(UnixDos), "isArchive", "()Z") => Self::DosFlag(32),
        (Class::BasicFile(PosixView), "name", "()Ljava/lang/String;") => Self::ViewName("posix"),
        (Class::BasicFile(PosixView), "readAttributes", POSIX_READ) => Self::Read,
        (Class::BasicFile(PosixView), "readAttributes", READ) => Self::ViewBridge(false),
        (Class::BasicFile(PosixView), "setPermissions", SET_PERMISSIONS) => Self::SetPermissions,
        (Class::BasicFile(PosixView), "setGroup", SET_GROUP) => Self::SetGroup,
        (Class::BasicFile(PosixView), "getOwner", OWNER_READ) => Self::ViewOwner(false),
        (Class::BasicFile(PosixView), "setOwner", OWNER_WRITE) => Self::ViewOwner(true),
        (Class::BasicFile(PosixAttributes), "owner", OWNER_READ) => Self::Abstract,
        (Class::BasicFile(PosixAttributes), "group", GROUP) => Self::Abstract,
        (Class::BasicFile(PosixAttributes), "permissions", PERMISSIONS) => Self::Abstract,
        (Class::BasicFile(UnixPosix), "owner", OWNER_READ) => Self::Principal(false),
        (Class::BasicFile(UnixPosix), "group", GROUP) => Self::Principal(true),
        (Class::BasicFile(UnixPosix), "permissions", PERMISSIONS) => Self::Permissions,
        (Class::BasicFile(UnixView), "readAttributes", READ) => Self::Read,
        (Class::BasicFile(UnixView), "setTimes", SET) => Self::Set,
        (Class::BasicFile(Attributes), "lastModifiedTime" | "lastAccessTime" | "creationTime", TIME) => Self::Abstract,
        (Class::BasicFile(Attributes), "isRegularFile" | "isDirectory" | "isSymbolicLink" | "isOther", "()Z") => Self::Abstract,
        (Class::BasicFile(Attributes), "size", "()J") => Self::Abstract,
        (Class::BasicFile(Attributes), "fileKey", "()Ljava/lang/Object;") => Self::Abstract,
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "lastModifiedTime", TIME) => Self::Time(abi::MODIFIED),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "lastAccessTime", TIME) => Self::Time(abi::ACCESS),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "creationTime", TIME) => Self::Time(abi::CREATED),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "isRegularFile", "()Z") => Self::Kind(abi::REGULAR),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "isDirectory", "()Z") => Self::Kind(abi::DIRECTORY),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "isSymbolicLink", "()Z") => Self::Kind(abi::SYMLINK),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "isOther", "()Z") => Self::Kind(abi::OTHER),
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "size", "()J") => Self::Size,
        (Class::BasicFile(UnixAttributes | UnixPosix | UnixDos), "fileKey", "()Ljava/lang/Object;") => Self::FileKey,
        (Class::BasicFile(Key), "equals", "(Ljava/lang/Object;)Z") => Self::KeyEquals,
        (Class::BasicFile(Key), "hashCode", "()I") => Self::KeyHash,
        (Class::BasicFile(Key), "toString", "()Ljava/lang/String;") => Self::KeyText,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::ViewBridge(_) => {
                    crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
                }
                Self::AbstractOptions => ABSTRACT | VARARGS,
                Self::Owner(false) | Self::Query(_) | Self::SizeOrModified(true) => {
                    STATIC | VARARGS
                }
                Self::Owner(true) | Self::SizeOrModified(false) | Self::SetModified => STATIC,
                Self::WasiQuery(_) => VARARGS,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: Class,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Abstract | Self::AbstractOptions => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::Query(view) => {
                let (name, descriptor) = if view {
                    ("getFileAttributeView", VIEW)
                } else {
                    ("readAttributes", QUERY)
                };
                let call = virtual_call(FILESYSTEM_PROVIDER, name, descriptor, linker)?;
                channel::provider_for(0, linker, &mut code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(call),
                ]);
                Vec::new()
            }
            Self::WasiQuery(view) => wasi_query(view, linker, &mut code)?,
            Self::SizeOrModified(modified) => {
                let query = virtual_call(FILESYSTEM_PROVIDER, "readAttributes", QUERY, linker)?;
                let getter = if modified {
                    ("lastModifiedTime", TIME)
                } else {
                    ("size", "()J")
                };
                let field = virtual_call(builtin(Attributes), getter.0, getter.1, linker)?;
                channel::provider_for(0, linker, &mut code)?;
                let attributes = linker.classes.load_builtin(builtin(Attributes));
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.class_mirror(attributes).1),
                    if modified {
                        W::LocalGet(1)
                    } else {
                        empty_options(linker)?
                    },
                    W::Call(query),
                    W::Call(field),
                ]);
                Vec::new()
            }
            Self::SetModified => {
                if linker.classes.target_release() >= 11 {
                    nonnull(1, linker, &mut code);
                }
                let view = virtual_call(FILESYSTEM_PROVIDER, "getFileAttributeView", VIEW, linker)?;
                let set = virtual_call(BASIC_VIEW, "setTimes", SET, linker)?;
                channel::provider_for(0, linker, &mut code)?;
                let basic = linker.classes.load_builtin(BASIC_VIEW);
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.class_mirror(basic).1),
                    empty_options(linker)?,
                    W::Call(view),
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::Call(set),
                    W::LocalGet(0),
                ]);
                Vec::new()
            }
            Self::Owner(write) => owner::files(write, linker, &mut code)?,
            Self::ViewOwner(write) => owner::view(class, write, linker, &mut code)?,
            Self::ViewName(name) => {
                code.push(W::Call(concat::word(name, linker)));
                Vec::new()
            }
            Self::DosFlag(mask) => {
                attribute_number(class, abi::DOS, linker, &mut code);
                code.extend([
                    W::I32WrapI64,
                    W::I32Const(mask),
                    W::I32And,
                    W::I32Eqz,
                    W::I32Eqz,
                ]);
                Vec::new()
            }
            Self::SetDosFlag(mask) => {
                let view = linker.classes.load_builtin(builtin(UnixView));
                let layout = Layout::new(linker)?;
                field(view, 0, 0, &mut code);
                code.push(W::LocalSet(2));
                layout.path_units(2, &mut code);
                code.push(W::I32Const(
                    crate::wasm::archive_runtime::filesystem::path_attributes::SET_DOS,
                ));
                field(view, 1, 0, &mut code);
                code.extend([
                    W::I32Const(mask << 1),
                    W::LocalGet(1),
                    W::I32Or,
                    W::Call(linker.import(Import::FileAttributeValue)),
                ]);
                attributes::outcome(&layout, 2, 3, 4, linker, &mut code)?;
                vec![PAYLOAD, ValType::I32, PAYLOAD]
            }
            Self::ViewBridge(dos) => {
                let (api, descriptor) = if dos {
                    (DOS_VIEW, DOS_READ)
                } else {
                    (posix::VIEW_TYPE, POSIX_READ)
                };
                let read = virtual_call(api, "readAttributes", descriptor, linker)?;
                code.extend([W::LocalGet(0), W::Call(read)]);
                Vec::new()
            }
            Self::Principal(group) => posix::principal(group, linker, &mut code)?,
            Self::Permissions => posix::permissions(linker, &mut code)?,
            Self::SetGroup => posix::set_group(linker, &mut code)?,
            Self::SetPermissions => posix::set_permissions(linker, &mut code)?,
            Self::Read => {
                let view = linker.classes.load_builtin(builtin(UnixView));
                field(view, 0, 0, &mut code);
                code.push(W::LocalSet(1));
                field(view, 1, 0, &mut code);
                code.push(W::LocalSet(2));
                let snapshot = match class {
                    Class::BasicFile(PosixView) => UnixPosix,
                    Class::BasicFile(DosView) => UnixDos,
                    _ => UnixAttributes,
                };
                open_snapshot(snapshot, 1, 2, 3, 4, 5, linker, &mut code)?;
                vec![PAYLOAD, ValType::I32, EXTERN, ValType::I32, PAYLOAD]
            }
            Self::Set => set_times(linker, &mut code)?,
            Self::Time(property) => {
                let attributes = linker.classes.load_builtin(Builtin::NioPath(class));
                field(attributes, 0, 0, &mut code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(property),
                    W::Call(linker.import(Import::FileBasicTime)),
                ]);
                file_time::new(linker.builtin_instance(FILE_TIME), &mut code);
                Vec::new()
            }
            Self::Kind(kind) => {
                attribute_number(class, abi::KIND, linker, &mut code);
                code.extend([W::I64Const(i64::from(kind)), W::I64Eq]);
                Vec::new()
            }
            Self::Size => {
                attribute_number(class, abi::SIZE, linker, &mut code);
                Vec::new()
            }
            Self::FileKey => file_key(class, linker, &mut code),
            Self::KeyEquals | Self::KeyHash | Self::KeyText => key_method(self, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn empty_options<R: Read + Seek>(linker: &mut Linker<R>) -> Result<W<'static>> {
    Ok(W::ArrayNewFixed {
        array_type_index: linker.classes.load(LINK_OPTIONS)?,
        array_size: 0,
    })
}

fn wasi_query<R: Read + Seek>(
    view: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FOLLOW: u32 = 4;
    const INDEX: u32 = 5;
    let layout = Layout::new(linker)?;
    directory::check_wasi_path(&layout, 1, linker, code);
    nonnull(2, linker, code);
    attributes::follows(3, FOLLOW, INDEX, linker, code)?;
    let mut locals = vec![ValType::I32; 2];
    if view {
        for (api, implementation) in [
            (BASIC_VIEW, UnixView),
            (DOS_VIEW, DosView),
            (owner::VIEW_TYPE, OwnerView),
            (
                Builtin::NioPath(Class::FileStore(file_store::Kind::User)),
                UserView,
            ),
            (posix::VIEW_TYPE, PosixView),
        ] {
            let expected = linker.classes.load_builtin(api);
            let view = linker.builtin_instance(builtin(implementation));
            code.extend([
                W::LocalGet(2),
                W::Call(linker.class_mirror(expected).1),
                W::RefEq,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::LocalGet(FOLLOW),
                W::StructNew(view),
                W::Return,
                W::End,
            ]);
        }
        code.push(W::RefNull(NULL_REF));
    } else {
        for (api, snapshot) in [
            (Attributes, UnixAttributes),
            (PosixAttributes, UnixPosix),
            (DosAttributes, UnixDos),
        ] {
            let expected = linker.classes.load_builtin(builtin(api));
            code.extend([
                W::LocalGet(2),
                W::Call(linker.class_mirror(expected).1),
                W::RefEq,
                W::If(BlockType::Empty),
            ]);
            open_snapshot(snapshot, 1, FOLLOW, 6, 7, 8, linker, code)?;
            code.extend([W::Return, W::End]);
        }
        throw(Builtin::UnsupportedOperationException, linker, code);
        locals.extend([EXTERN, ValType::I32, PAYLOAD]);
    }
    Ok(locals)
}

pub(super) fn open_snapshot<R: Read + Seek>(
    kind: Kind,
    path: u32,
    follow: u32,
    handle: u32,
    status: u32,
    failure: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    open_with_missing(
        kind, path, follow, handle, status, failure, false, linker, code,
    )
}

pub(super) fn open_with_missing<R: Read + Seek>(
    kind: Kind,
    path: u32,
    follow: u32,
    handle: u32,
    status: u32,
    failure: u32,
    optional: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let layout = Layout::new(linker)?;
    layout.path_units(path, code);
    code.push(W::LocalGet(follow));
    if kind == UnixDos {
        code.extend([W::I32Const(abi::READ_DOS), W::I32Or]);
    } else if kind == UnixPosix {
        code.extend([W::I32Const(abi::READ_POSIX), W::I32Or]);
    }
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::FileBasicOpen)),
        W::LocalSet(status),
        W::LocalSet(handle),
    ]);
    if optional {
        // The Unix provider's fast stat distinguishes ENOENT from ENOTDIR.
        code.extend([
            W::LocalGet(status),
            W::I32Const(crate::wasm::archive_runtime::filesystem::path_io::MISSING),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
    } else {
        super::access::normalize_missing(status, linker.classes.target_release(), code);
    }
    directory::path_errors(&layout, path, status, failure, linker, code)?;
    let attributes = linker.builtin_instance(builtin(kind));
    code.push(W::LocalGet(handle));
    code.extend((1..kind.fields().len()).map(|_| W::RefNull(NULL_REF)));
    code.push(W::StructNew(attributes));
    Ok(())
}

/// Route inherited named timestamps through the same implementation as BasicFileAttributeView.
/// The Unix view accepts creationTime after a FileTime cast, but cannot change it.
pub(super) fn set_named_time<R: Read + Seek>(
    path: u32,
    follow: u32,
    value: u32,
    scratch: u32,
    slot: usize,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let view = linker.builtin_instance(builtin(UnixView));
    code.extend([W::LocalGet(path), W::LocalGet(follow), W::StructNew(view)]);
    let time = linker.classes.load_builtin(FILE_TIME);
    for index in 0..3 {
        if index == slot {
            code.push(W::LocalGet(value));
            linker.checked_cast(time, scratch, code);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
    }
    code.push(W::Call(virtual_call(BASIC_VIEW, "setTimes", SET, linker)?));
    Ok(())
}

fn set_times<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PATH: u32 = 4;
    const MASK: u32 = 5;
    const MODIFIED: u32 = 6;
    const ACCESS: u32 = 7;
    const STATUS: u32 = 8;
    const FAILURE: u32 = 9;
    let nanos = linker
        .object_constant(
            Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::TimeUnit),
            "NANOSECONDS",
        )
        .index;
    let to = virtual_call(
        FILE_TIME,
        "to",
        "(Ljava/util/concurrent/TimeUnit;)J",
        linker,
    )?;
    let unit = linker.classes.load("java/util/concurrent/TimeUnit")?;
    let init = linker.initialize(unit);
    for (parameter, local, bit) in [
        (1, MODIFIED, abi::CHANGE_MODIFIED),
        (2, ACCESS, abi::CHANGE_ACCESS),
    ] {
        code.extend([
            W::LocalGet(parameter),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(parameter),
            W::Call(init),
            W::GlobalGet(nanos),
            W::Call(to),
            W::LocalSet(local),
            W::LocalGet(MASK),
            W::I32Const(bit),
            W::I32Or,
            W::LocalSet(MASK),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(MASK),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    let view = linker.classes.load_builtin(builtin(UnixView));
    field(view, 0, 0, code);
    code.push(W::LocalSet(PATH));
    let layout = Layout::new(linker)?;
    layout.path_units(PATH, code);
    field(view, 1, 0, code);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::LocalGet(MASK),
        W::LocalGet(MODIFIED),
        W::LocalGet(ACCESS),
        W::Call(linker.import(Import::FileBasicSetTimes)),
        W::LocalSet(STATUS),
    ]);
    directory::path_errors(&layout, PATH, STATUS, FAILURE, linker, code)?;
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        ValType::I64,
        ValType::I64,
        ValType::I32,
        PAYLOAD,
    ])
}

fn attribute_number<R: Read + Seek>(
    class: Class,
    kind: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let attributes = linker.classes.load_builtin(Builtin::NioPath(class));
    field(attributes, 0, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::I32Const(kind),
        W::Call(linker.import(Import::FileBasicNumber)),
    ]);
}

fn file_key<R: Read + Seek>(
    class: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let attributes = linker.classes.load_builtin(Builtin::NioPath(class));
    field(attributes, CACHED_KEY, 0, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(attributes),
    ]);
    attribute_number(class, abi::DEVICE, linker, code);
    attribute_number(class, abi::INODE, linker, code);
    let key = linker.builtin_instance(builtin(Key));
    code.extend([
        W::StructNew(key),
        W::LocalTee(1),
        W::StructSet {
            struct_type_index: attributes,
            field_index: CACHED_KEY,
        },
        W::End,
        W::LocalGet(1),
    ]);
    vec![PAYLOAD]
}

fn key_method<R: Read + Seek>(
    operation: Method,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let key = linker.classes.load_builtin(builtin(Key));
    let long = Builtin::Wrapper(Primitive::Long);
    match operation {
        Method::KeyEquals => {
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(key)),
                W::If(BlockType::Result(ValType::I32)),
            ]);
            for member in [0, 1] {
                field(key, member, 0, code);
                field(key, member, 1, code);
                code.push(W::I64Eq);
            }
            code.extend([W::I32And, W::Else, W::I32Const(0), W::End]);
        }
        Method::KeyHash => {
            let hash = input::call(long, "hashCode", "(J)I", linker)?;
            for member in [0, 1] {
                field(key, member, 0, code);
                code.push(W::Call(hash));
            }
            code.push(W::I32Add);
        }
        Method::KeyText => {
            let hexa = input::call(long, "toHexString", LONG_TEXT, linker)?;
            let decimal = input::call(long, "toString", LONG_TEXT, linker)?;
            let builder = TextBuilder::start(1, linker, code)?;
            for (member, prefix, render) in [(0, "(dev=", hexa), (1, ",ino=", decimal)] {
                builder.append([W::Call(concat::word(prefix, linker))], code);
                let mut value = Vec::new();
                field(key, member, 0, &mut value);
                value.push(W::Call(render));
                builder.append(value, code);
            }
            builder.append([W::Call(concat::word(")", linker))], code);
            builder.finish(code);
            return Ok(vec![PAYLOAD]);
        }
        _ => unreachable!("file key operation"),
    }
    Ok(Vec::new())
}

pub(super) fn signature(owner: &str, name: &str, descriptor: &str) -> Option<&'static str> {
    match (owner, name, descriptor) {
        (
            "java/nio/file/attribute/PosixFileAttributes" | "sun/nio/fs/UnixFileAttributes",
            "permissions",
            PERMISSIONS,
        ) => Some("()Ljava/util/Set<Ljava/nio/file/attribute/PosixFilePermission;>;"),
        (
            "java/nio/file/attribute/PosixFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Posix",
            "setPermissions",
            SET_PERMISSIONS,
        ) => Some("(Ljava/util/Set<Ljava/nio/file/attribute/PosixFilePermission;>;)V"),
        ("java/nio/file/spi/FileSystemProvider", "readAttributesIfExists", QUERY)
        | (
            "java/nio/file/Files" | "java/nio/file/spi/FileSystemProvider",
            "readAttributes",
            QUERY,
        ) => Some(
            "<A::Ljava/nio/file/attribute/BasicFileAttributes;>(Ljava/nio/file/Path;Ljava/lang/Class<TA;>;[Ljava/nio/file/LinkOption;)TA;",
        ),
        (
            "java/nio/file/Files" | "java/nio/file/spi/FileSystemProvider",
            "getFileAttributeView",
            VIEW,
        ) => Some(
            "<V::Ljava/nio/file/attribute/FileAttributeView;>(Ljava/nio/file/Path;Ljava/lang/Class<TV;>;[Ljava/nio/file/LinkOption;)TV;",
        ),
        _ => None,
    }
}

pub(super) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    match (owner, name, descriptor) {
        ("java/nio/file/spi/FileSystemProvider", "readAttributesIfExists", QUERY)
        | (
            "java/nio/file/Files" | "java/nio/file/spi/FileSystemProvider",
            "readAttributes",
            QUERY,
        )
        | (
            "java/nio/file/attribute/BasicFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Basic",
            "readAttributes",
            READ,
        )
        | (
            "java/nio/file/attribute/BasicFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Basic",
            "setTimes",
            SET,
        )
        | ("java/nio/file/Files", "getOwner", OWNER_GET)
        | ("java/nio/file/Files", "setOwner", OWNER_SET)
        | (
            "java/nio/file/attribute/FileOwnerAttributeView"
            | "sun/nio/fs/FileOwnerAttributeViewImpl",
            "getOwner",
            OWNER_READ,
        )
        | (
            "java/nio/file/attribute/FileOwnerAttributeView"
            | "sun/nio/fs/FileOwnerAttributeViewImpl",
            "setOwner",
            OWNER_WRITE,
        )
        | (
            "java/nio/file/attribute/PosixFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Posix",
            "readAttributes",
            READ | POSIX_READ,
        )
        | (
            "java/nio/file/attribute/PosixFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Posix",
            "setGroup",
            SET_GROUP,
        )
        | (
            "java/nio/file/attribute/PosixFileAttributeView"
            | "sun/nio/fs/UnixFileAttributeViews$Posix",
            "setPermissions",
            SET_PERMISSIONS,
        )
        | (
            "java/nio/file/attribute/DosFileAttributeView" | "sun/nio/fs/LinuxDosFileAttributeView",
            "readAttributes",
            READ | DOS_READ,
        )
        | (
            "java/nio/file/attribute/DosFileAttributeView" | "sun/nio/fs/LinuxDosFileAttributeView",
            "setArchive" | "setReadOnly" | "setHidden" | "setSystem",
            "(Z)V",
        )
        | ("java/nio/file/Files", "size", SIZE)
        | ("java/nio/file/Files", "getLastModifiedTime", LAST_MODIFIED)
        | ("java/nio/file/Files", "setLastModifiedTime", SET_MODIFIED) => {
            Some(&["java/io/IOException"])
        }
        _ => None,
    }
}
