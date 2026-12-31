//! Default filesystem paths in WasmGC and the Path API's host calls.

pub(in crate::wasm::bytecode) mod access;
pub(in crate::wasm::bytecode) mod attributes;
pub(in crate::wasm::bytecode) mod acl;
mod basic;
pub(in crate::wasm::bytecode) mod channel;
mod contents;
pub(in crate::wasm::bytecode) use contents::Cleanup;
mod defaults;
pub(in crate::wasm::bytecode) mod descriptor;
mod directory;
mod file_input;
mod file_output;
mod file_store;
mod file_stream;
mod file_time;
mod input;
mod links;
mod move_file;
mod output;
mod posix_permissions;
mod random_access;
mod stream_copy;
pub(in crate::wasm::bytecode) mod system;
mod temporary;
pub(in crate::wasm::bytecode) mod watch;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC, VARARGS},
    wasm::archive_runtime::{Import, filesystem::path as abi},
};

use super::{cast, nonnull};
use crate::wasm::bytecode::{
    Body, collections, concat,
    exceptions::{self, Builtin, DETAIL_FIELD, PAYLOAD, TAG, THROWABLE_FIELDS},
    link::{Linker, NULL_REF},
    sam, standard,
};

const PATH: &str = "()Ljava/nio/file/Path;";
const PATH_ARG: &str = "(Ljava/nio/file/Path;)Ljava/nio/file/Path;";
const STRING_ARG: &str = "(Ljava/lang/String;)Ljava/nio/file/Path;";
const REAL_PATH: &str = "([Ljava/nio/file/LinkOption;)Ljava/nio/file/Path;";
const INPUT: u32 = THROWABLE_FIELDS.len() as u32;
const INDEX: u32 = INPUT + 1;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    Path,
    UnixPath,
    Paths,
    Iterator,
    Watchable,
    Watch(watch::Kind),
    InvalidPath,
    ProviderMismatch,
    FileSystem,
    FileSystems,
    Provider,
    FileTypeDetector,
    WasiFileSystem,
    WasiProvider,
    JrtProvider,
    ZipProvider,
    JrtSystem,
    ZipSystem,
    JrtPath,
    ZipPath,
    JrtChannel,
    ZipChannel,
    ZipWriteChannel,
    JrtAttributes,
    JrtView,
    JrtStore,
    ZipAttributes,
    ZipView,
    ZipPosixAttributes,
    ZipPosixView,
    ZipOwnerView,
    ZipDirectory,
    ZipStore,
    UserPrincipal,
    GroupPrincipal,
    PrincipalLookup,
    PrincipalMissing,
    WasiUser,
    WasiGroup,
    WasiLookup,
    PathMatcher,
    WasiMatcher,
    FileSystemNotFound,
    FileSystemAlreadyExists,
    ClosedFileSystem,
    ClosedDirectoryStream,
    ProviderNotFound,
    PatternSyntax,
    Files,
    LinkOption,
    AccessMode,
    StandardOpenOption,
    StandardCopyOption,
    ExtendedOpenOption,
    ExtendedCopyOption,
    ExtendedWatchEventModifier,
    SensitivityWatchEventModifier,
    AclEntry,
    AclBuilder,
    AclType,
    AclPermission,
    AclFlag,
    PosixPermission,
    PosixPermissions,
    PosixPermissionAttribute,
    WasiOutput,
    FileOutput,
    FileInput,
    OpenOption,
    CopyOption,
    DirectoryStream,
    SecureDirectoryStream,
    FileVisitor,
    SimpleFileVisitor,
    FileVisitResult,
    DirectoryFilter,
    FileAttribute,
    WasiDirectoryStream,
    DirectoryIterator,
    WalkIterator,
    WalkFrame,
    DirectoryListIterator,
    FileStreamClose,
    AcceptAllDirectoryFilter,
    GlobDirectoryFilter,
    Channel(channel::Kind),
    FileStore(file_store::Kind),
    FileTime,
    BasicFile(basic::Kind),
    Random(random_access::Kind),
}

impl Class {
    pub const ALL: &[Self] = &[
        Self::Path,
        Self::UnixPath,
        Self::Paths,
        Self::Iterator,
        Self::Watchable,
        Self::Watch(watch::Kind::Service),
        Self::Watch(watch::Kind::Key),
        Self::Watch(watch::Kind::Event),
        Self::Watch(watch::Kind::EventKind),
        Self::Watch(watch::Kind::Modifier),
        Self::Watch(watch::Kind::Standard),
        Self::Watch(watch::Kind::Closed),
        Self::Watch(watch::Kind::Linux),
        Self::Watch(watch::Kind::KeyImpl),
        Self::Watch(watch::Kind::EventImpl),
        Self::Watch(watch::Kind::KindImpl),
        Self::InvalidPath,
        Self::ProviderMismatch,
        Self::FileSystem,
        Self::FileSystems,
        Self::Provider,
        Self::FileTypeDetector,
        Self::WasiFileSystem,
        Self::WasiProvider,
        Self::JrtProvider,
        Self::ZipProvider,
        Self::JrtSystem,
        Self::ZipSystem,
        Self::JrtPath,
        Self::ZipPath,
        Self::JrtChannel,
        Self::ZipChannel,
        Self::ZipWriteChannel,
        Self::JrtAttributes,
        Self::JrtView,
        Self::JrtStore,
        Self::ZipAttributes,
        Self::ZipView,
        Self::ZipPosixAttributes,
        Self::ZipPosixView,
        Self::ZipOwnerView,
        Self::ZipDirectory,
        Self::ZipStore,
        Self::UserPrincipal,
        Self::GroupPrincipal,
        Self::PrincipalLookup,
        Self::PrincipalMissing,
        Self::WasiUser,
        Self::WasiGroup,
        Self::WasiLookup,
        Self::PathMatcher,
        Self::WasiMatcher,
        Self::FileSystemNotFound,
        Self::FileSystemAlreadyExists,
        Self::ClosedFileSystem,
        Self::ClosedDirectoryStream,
        Self::ProviderNotFound,
        Self::PatternSyntax,
        Self::Files,
        Self::LinkOption,
        Self::AccessMode,
        Self::StandardOpenOption,
        Self::StandardCopyOption,
        Self::ExtendedOpenOption,
        Self::ExtendedCopyOption,
        Self::ExtendedWatchEventModifier,
        Self::SensitivityWatchEventModifier,
        Self::AclEntry,
        Self::AclBuilder,
        Self::AclType,
        Self::AclPermission,
        Self::AclFlag,
        Self::PosixPermission,
        Self::PosixPermissions,
        Self::PosixPermissionAttribute,
        Self::FileTime,
        Self::BasicFile(basic::Kind::Attributes),
        Self::BasicFile(basic::Kind::PosixAttributes),
        Self::BasicFile(basic::Kind::UnixPosix),
        Self::BasicFile(basic::Kind::DosAttributes),
        Self::BasicFile(basic::Kind::UnixDos),
        Self::BasicFile(basic::Kind::DosView),
        Self::BasicFile(basic::Kind::PosixView),
        Self::BasicFile(basic::Kind::UnixAttributes),
        Self::BasicFile(basic::Kind::UnixView),
        Self::BasicFile(basic::Kind::OwnerView),
        Self::BasicFile(basic::Kind::UserView),
        Self::BasicFile(basic::Kind::Key),
        Self::WasiOutput,
        Self::FileOutput,
        Self::FileInput,
        Self::OpenOption,
        Self::CopyOption,
        Self::DirectoryStream,
        Self::SecureDirectoryStream,
        Self::FileVisitor,
        Self::SimpleFileVisitor,
        Self::FileVisitResult,
        Self::DirectoryFilter,
        Self::FileAttribute,
        Self::WasiDirectoryStream,
        Self::DirectoryIterator,
        Self::WalkIterator,
        Self::WalkFrame,
        Self::DirectoryListIterator,
        Self::FileStreamClose,
        Self::AcceptAllDirectoryFilter,
        Self::GlobDirectoryFilter,
        Self::FileStore(file_store::Kind::Store),
        Self::FileStore(file_store::Kind::Linux),
        Self::FileStore(file_store::Kind::Attribute),
        Self::FileStore(file_store::Kind::FileAttribute),
        Self::FileStore(file_store::Kind::StoreAttribute),
        Self::FileStore(file_store::Kind::Basic),
        Self::FileStore(file_store::Kind::Owner),
        Self::FileStore(file_store::Kind::Acl),
        Self::FileStore(file_store::Kind::Posix),
        Self::FileStore(file_store::Kind::Dos),
        Self::FileStore(file_store::Kind::User),
        Self::Channel(channel::Kind::Channel),
        Self::Channel(channel::Kind::Readable),
        Self::Channel(channel::Kind::Writable),
        Self::Channel(channel::Kind::Byte),
        Self::Channel(channel::Kind::Seekable),
        Self::Channel(channel::Kind::Scattering),
        Self::Channel(channel::Kind::Gathering),
        Self::Channel(channel::Kind::Interruptible),
        Self::Channel(channel::Kind::AbstractInterruptible),
        Self::Channel(channel::Kind::File),
        Self::Channel(channel::Kind::WasiFile),
        Self::Channel(channel::Kind::Adapters),
        Self::Channel(channel::Kind::InputAdapter),
        Self::Channel(channel::Kind::OutputAdapter),
        Self::Channel(channel::Kind::AsyncInputAdapter),
        Self::Channel(channel::Kind::AsyncOutputAdapter),
        Self::Channel(channel::Kind::StreamReader),
        Self::Channel(channel::Kind::StreamWriter),
        Self::Channel(channel::Kind::FileLock),
        Self::Channel(channel::Kind::NativeLock),
        Self::Channel(channel::Kind::OverlappingLock),
        Self::Channel(channel::Kind::LockInterrupted),
        Self::Channel(channel::Kind::AsyncClose),
        Self::Channel(channel::Kind::ClosedByInterrupt),
        Self::Channel(channel::Kind::MapMode),
        Self::Channel(channel::Kind::AsyncChannel),
        Self::Channel(channel::Kind::AsyncByte),
        Self::Channel(channel::Kind::AsyncFile),
        Self::Channel(channel::Kind::WasiAsyncFile),
        Self::Channel(channel::Kind::AsyncFileFuture),
        Self::Channel(channel::Kind::AsyncFileTask),
        Self::Channel(channel::Kind::CompletionHandler),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::SelectorProvider)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AsyncProvider)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Multicast)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Datagram)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::MembershipKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Pipe)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::PipeSink)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::PipeSource)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::IllegalChannelGroup)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::SelectorProviderHolder)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AsyncProviderHolder)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeSelectorProvider)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeAsyncProvider)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativePipe)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativePipeSink)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativePipeSource)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::PipeBuffer)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeMembershipKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeDatagram)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::DatagramAdaptor)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Network)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Selectable)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::AbstractSelectable,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Socket)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Native)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Server)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeServer)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Family)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::StandardFamily)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Selector)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::AbstractSelector,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeSelector)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::SelectionKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AbstractKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NativeKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::SelectedKeys)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::ClosedSelector)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::IllegalSelector,
        )),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::IllegalBlocking,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::ClientAdaptor)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::ListenerAdaptor,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AdaptorInput)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AdaptorOutput)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AlreadyBound)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::AlreadyConnected,
        )),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::ConnectionPending,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NoPending)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NotConnected)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::NotBound)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::Unresolved)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::UnsupportedAddress,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::CancelledKey)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AsyncSocket)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::NativeAsyncSocket,
        )),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::AsyncSocketOperation,
        )),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::AsyncSocketTask,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::ReadPending)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::WritePending)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::InterruptedTimeout,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AsyncServer)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::NativeAsyncServer,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AcceptPending)),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::AsyncGroup)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::NativeAsyncGroup,
        )),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::ShutdownAsyncGroup,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::SocketOption)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::StandardOptions,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::StandardOption)),
        Self::Channel(channel::Kind::Socket(
            channel::socket::Kind::ExtendedOptions,
        )),
        Self::Channel(channel::Kind::Socket(channel::socket::Kind::ExtendedOption)),
        Self::Random(random_access::Kind::RandomFile),
        Self::Random(random_access::Kind::FileDescriptor),
        Self::Random(random_access::Kind::SyncFailure),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Channel(class) => class.name(),
            Self::FileStore(class) => class.name(),
            Self::FileTime => "java/nio/file/attribute/FileTime",
            Self::BasicFile(class) => class.name(),
            Self::Random(class) => class.name(),
            Self::Path => "java/nio/file/Path",
            Self::UnixPath => "sun/nio/fs/UnixPath",
            Self::Paths => "java/nio/file/Paths",
            Self::Iterator => "unjw/internal/PathIterator",
            Self::Watch(kind) => kind.name(),
            Self::Watchable => "java/nio/file/Watchable",
            Self::InvalidPath => "java/nio/file/InvalidPathException",
            Self::ProviderMismatch => "java/nio/file/ProviderMismatchException",
            Self::FileSystem => "java/nio/file/FileSystem",
            Self::FileSystems => "java/nio/file/FileSystems",
            Self::Provider => "java/nio/file/spi/FileSystemProvider",
            Self::FileTypeDetector => "java/nio/file/spi/FileTypeDetector",
            Self::WasiFileSystem => "unjw/internal/WasiFileSystem",
            Self::WasiProvider => "unjw/internal/WasiFileSystemProvider",
            Self::JrtProvider => "unjw/internal/JrtProvider",
            Self::ZipProvider => "unjw/internal/ZipFileSystemProvider",
            Self::JrtSystem => "unjw/internal/JrtSystem",
            Self::ZipSystem => "unjw/internal/ZipFileSystem",
            Self::JrtPath => "unjw/internal/JrtPath",
            Self::ZipPath => "unjw/internal/ZipPath",
            Self::JrtChannel => "unjw/internal/JrtChannel",
            Self::ZipChannel => "unjw/internal/ZipChannel",
            Self::ZipWriteChannel => "unjw/internal/ZipWriteChannel",
            Self::JrtAttributes => "unjw/internal/JrtAttributes",
            Self::JrtView => "unjw/internal/JrtFileAttributeView",
            Self::JrtStore => "unjw/internal/JrtFileStore",
            Self::ZipAttributes => "unjw/internal/ZipFileAttributes",
            Self::ZipView => "unjw/internal/ZipFileAttributeView",
            Self::ZipPosixAttributes => "unjw/internal/ZipPosixAttributes",
            Self::ZipPosixView => "unjw/internal/ZipPosixView",
            Self::ZipOwnerView => "unjw/internal/ZipOwnerView",
            Self::ZipDirectory => "unjw/internal/ZipDirectoryStream",
            Self::ZipStore => "unjw/internal/ZipFileStore",
            Self::UserPrincipal => "java/nio/file/attribute/UserPrincipal",
            Self::GroupPrincipal => "java/nio/file/attribute/GroupPrincipal",
            Self::PrincipalLookup => "java/nio/file/attribute/UserPrincipalLookupService",
            Self::PrincipalMissing => "java/nio/file/attribute/UserPrincipalNotFoundException",
            Self::WasiUser => "unjw/internal/WasiUser",
            Self::WasiGroup => "unjw/internal/WasiGroup",
            Self::WasiLookup => "unjw/internal/WasiPrincipalLookup",
            Self::PathMatcher => "java/nio/file/PathMatcher",
            Self::WasiMatcher => "unjw/internal/WasiPathMatcher",
            Self::FileSystemNotFound => "java/nio/file/FileSystemNotFoundException",
            Self::FileSystemAlreadyExists => "java/nio/file/FileSystemAlreadyExistsException",
            Self::ClosedDirectoryStream => "java/nio/file/ClosedDirectoryStreamException",
            Self::ClosedFileSystem => "java/nio/file/ClosedFileSystemException",
            Self::ProviderNotFound => "java/nio/file/ProviderNotFoundException",
            Self::PatternSyntax => "java/util/regex/PatternSyntaxException",
            Self::Files => "java/nio/file/Files",
            Self::LinkOption => "java/nio/file/LinkOption",
            Self::AccessMode => "java/nio/file/AccessMode",
            Self::StandardOpenOption => "java/nio/file/StandardOpenOption",
            Self::StandardCopyOption => "java/nio/file/StandardCopyOption",
            Self::ExtendedOpenOption => "com/sun/nio/file/ExtendedOpenOption",
            Self::ExtendedCopyOption => "com/sun/nio/file/ExtendedCopyOption",
            Self::ExtendedWatchEventModifier => "com/sun/nio/file/ExtendedWatchEventModifier",
            Self::SensitivityWatchEventModifier => "com/sun/nio/file/SensitivityWatchEventModifier",
            Self::AclEntry => "java/nio/file/attribute/AclEntry",
            Self::AclBuilder => "java/nio/file/attribute/AclEntry$Builder",
            Self::AclType => "java/nio/file/attribute/AclEntryType",
            Self::AclPermission => "java/nio/file/attribute/AclEntryPermission",
            Self::AclFlag => "java/nio/file/attribute/AclEntryFlag",
            Self::PosixPermission => "java/nio/file/attribute/PosixFilePermission",
            Self::PosixPermissions => "java/nio/file/attribute/PosixFilePermissions",
            Self::PosixPermissionAttribute => "java/nio/file/attribute/PosixFilePermissions$1",
            Self::WasiOutput => "unjw/internal/WasiFileOutputStream",
            Self::FileOutput => "java/io/FileOutputStream",
            Self::FileInput => "java/io/FileInputStream",
            Self::OpenOption => "java/nio/file/OpenOption",
            Self::CopyOption => "java/nio/file/CopyOption",
            Self::DirectoryStream => "java/nio/file/DirectoryStream",
            Self::SecureDirectoryStream => "java/nio/file/SecureDirectoryStream",
            Self::FileVisitor => "java/nio/file/FileVisitor",
            Self::SimpleFileVisitor => "java/nio/file/SimpleFileVisitor",
            Self::FileVisitResult => "java/nio/file/FileVisitResult",
            Self::DirectoryFilter => "java/nio/file/DirectoryStream$Filter",
            Self::FileAttribute => "java/nio/file/attribute/FileAttribute",
            Self::WasiDirectoryStream => "unjw/internal/WasiDirectoryStream",
            Self::DirectoryIterator => "unjw/internal/DirectoryIterator",
            Self::WalkIterator => "unjw/internal/WalkIterator",
            Self::WalkFrame => "unjw/internal/WalkFrame",
            Self::DirectoryListIterator => "unjw/internal/DirectoryListIterator",
            Self::FileStreamClose => "unjw/internal/FileStreamClose",
            Self::AcceptAllDirectoryFilter => "unjw/internal/AcceptAllDirectoryFilter",
            Self::GlobDirectoryFilter => "unjw/internal/GlobDirectoryFilter",
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Watch(kind) => kind.access(),
            Self::Channel(class) => class.access(),
            Self::FileStore(class) => class.access(),
            Self::BasicFile(class) => class.access(),
            Self::Random(class) => class.access(),
            Self::Path
            | Self::Watchable
            | Self::UserPrincipal
            | Self::GroupPrincipal
            | Self::PathMatcher
            | Self::OpenOption
            | Self::CopyOption
            | Self::DirectoryStream
            | Self::SecureDirectoryStream
            | Self::FileAttribute
            | Self::FileVisitor
            | Self::DirectoryFilter => PUBLIC | INTERFACE | ABSTRACT,
            Self::LinkOption
            | Self::AccessMode
            | Self::FileVisitResult
            | Self::StandardOpenOption
            | Self::StandardCopyOption
            | Self::ExtendedOpenOption
            | Self::ExtendedCopyOption
            | Self::ExtendedWatchEventModifier
            | Self::SensitivityWatchEventModifier
            | Self::AclType | Self::AclPermission | Self::AclFlag
            | Self::PosixPermission => PUBLIC | FINAL | ENUM,
            Self::UnixPath | Self::JrtAttributes | Self::ZipAttributes | Self::PosixPermissionAttribute => 0,
            Self::WasiOutput => FINAL,
            Self::Iterator
            | Self::WasiFileSystem
            | Self::JrtSystem
            | Self::ZipSystem
            | Self::JrtProvider
            | Self::ZipProvider
            | Self::JrtPath
            | Self::ZipPath
            | Self::JrtChannel
            | Self::ZipChannel
            | Self::ZipWriteChannel
            | Self::ZipPosixAttributes
            | Self::ZipPosixView
            | Self::ZipOwnerView
            | Self::ZipView
            | Self::ZipDirectory
            | Self::ZipStore
            | Self::JrtView
            | Self::JrtStore
            | Self::WasiProvider
            | Self::WasiLookup
            | Self::WasiUser
            | Self::WasiGroup
            | Self::WasiMatcher
            | Self::WasiDirectoryStream
            | Self::DirectoryIterator
            | Self::WalkIterator
            | Self::WalkFrame
            | Self::DirectoryListIterator
            | Self::FileStreamClose
            | Self::AcceptAllDirectoryFilter
            | Self::GlobDirectoryFilter => FINAL,
            Self::Paths
            | Self::FileSystems
            | Self::Files
            | Self::FileTime
            | Self::AclEntry | Self::AclBuilder
            | Self::PosixPermissions => PUBLIC | FINAL,
            Self::FileSystem | Self::PrincipalLookup | Self::Provider | Self::FileTypeDetector => {
                PUBLIC | ABSTRACT
            }
            Self::SimpleFileVisitor
            | Self::PrincipalMissing
            | Self::InvalidPath
            | Self::FileInput
            | Self::FileOutput
            | Self::ProviderMismatch
            | Self::FileSystemNotFound
            | Self::FileSystemAlreadyExists
            | Self::ClosedFileSystem
            | Self::ClosedDirectoryStream
            | Self::ProviderNotFound
            | Self::PatternSyntax => PUBLIC,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::Channel(class) => class.parent(),
            Self::FileStore(class) => class.parent(),
            Self::Random(class) => class.parent(),
            Self::LinkOption
            | Self::AccessMode
            | Self::FileVisitResult
            | Self::StandardOpenOption
            | Self::StandardCopyOption
            | Self::ExtendedOpenOption
            | Self::ExtendedCopyOption
            | Self::ExtendedWatchEventModifier
            | Self::SensitivityWatchEventModifier
            | Self::AclType | Self::AclPermission | Self::AclFlag
            | Self::PosixPermission => Builtin::Enum,
            Self::WasiOutput | Self::FileOutput => Builtin::OutputStream,
            Self::FileInput => Builtin::InputStream,
            Self::InvalidPath | Self::ProviderMismatch | Self::PatternSyntax => {
                Builtin::IllegalArgumentException
            }
            Self::FileSystemNotFound | Self::FileSystemAlreadyExists | Self::ProviderNotFound => {
                Builtin::RuntimeException
            }
            Self::ClosedDirectoryStream | Self::ClosedFileSystem | Self::Watch(watch::Kind::Closed) => {
                Builtin::IllegalStateException
            }
            Self::BasicFile(basic::Kind::PosixView | basic::Kind::DosView) => {
                Builtin::NioPath(Self::BasicFile(basic::Kind::UnixView))
            }
            Self::WasiLookup => Builtin::NioPath(Self::PrincipalLookup),
            Self::PrincipalMissing => Builtin::IOException,
            Self::ZipPosixAttributes => Builtin::NioPath(Self::ZipAttributes),
            Self::JrtStore | Self::ZipStore => Builtin::NioPath(Self::FileStore(file_store::Kind::Store)),
            Self::WasiFileSystem | Self::JrtSystem | Self::ZipSystem => Builtin::NioPath(Self::FileSystem),
            Self::WasiProvider | Self::JrtProvider | Self::ZipProvider => Builtin::NioPath(Self::Provider),
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            Self::Watch(kind) => kind.interfaces(),
            Self::Channel(class) => class.interfaces(),
            Self::FileStore(class) => class.interfaces(),
            Self::BasicFile(class) => class.interfaces(),
            Self::Random(class) => class.interfaces(),
            Self::FileTime => &[Builtin::Sam(sam::COMPARABLE)],
            Self::Path => &[
                Builtin::Sam(sam::COMPARABLE),
                Builtin::Collections(collections::Class::Iterable),
                Builtin::NioPath(Self::Watchable),
            ],
            Self::UnixPath | Self::JrtPath | Self::ZipPath => &[Builtin::NioPath(Self::Path)],
            Self::JrtChannel | Self::ZipChannel | Self::ZipWriteChannel => &[Builtin::NioPath(Self::Channel(channel::Kind::Seekable))],
            Self::JrtAttributes | Self::ZipAttributes => &[Builtin::NioPath(Self::BasicFile(basic::Kind::Attributes))],
            Self::JrtView | Self::ZipView => &[basic::BASIC_VIEW],
            Self::ZipPosixAttributes => &[Builtin::NioPath(Self::BasicFile(basic::Kind::PosixAttributes))],
            Self::ZipPosixView | Self::ZipOwnerView => &[basic::posix::VIEW_TYPE],
            Self::Iterator | Self::DirectoryIterator | Self::DirectoryListIterator => {
                &[Builtin::Collections(collections::Class::Iterator)]
            }
            Self::WalkIterator => &[
                Builtin::Collections(collections::Class::Iterator),
                Builtin::Sam(sam::RUNNABLE),
            ],
            Self::FileStreamClose => &[Builtin::Sam(sam::RUNNABLE)],
            Self::DirectoryStream => &[
                Builtin::Closeable,
                Builtin::Collections(collections::Class::Iterable),
            ],
            Self::WasiDirectoryStream | Self::ZipDirectory | Self::SecureDirectoryStream => &[Builtin::NioPath(Self::DirectoryStream)],
            Self::SimpleFileVisitor => &[Builtin::NioPath(Self::FileVisitor)],
            Self::AcceptAllDirectoryFilter | Self::GlobDirectoryFilter => {
                &[Builtin::NioPath(Self::DirectoryFilter)]
            }
            Self::FileSystem => &[Builtin::Closeable],
            Self::LinkOption => &[
                Builtin::NioPath(Self::OpenOption),
                Builtin::NioPath(Self::CopyOption),
            ],
            Self::UserPrincipal => &[Builtin::Crypto(
                crate::wasm::bytecode::crypto::Class::Principal,
            )],
            Self::GroupPrincipal | Self::WasiUser => &[Builtin::NioPath(Self::UserPrincipal)],
            Self::WasiGroup => &[Builtin::NioPath(Self::GroupPrincipal)],
            Self::WasiMatcher => &[Builtin::NioPath(Self::PathMatcher)],
            Self::StandardOpenOption | Self::ExtendedOpenOption => {
                &[Builtin::NioPath(Self::OpenOption)]
            }
            Self::StandardCopyOption | Self::ExtendedCopyOption => {
                &[Builtin::NioPath(Self::CopyOption)]
            }
            Self::ExtendedWatchEventModifier | Self::SensitivityWatchEventModifier => {
                &[Builtin::NioPath(Self::Watch(watch::Kind::Modifier))]
            }
            Self::PosixPermissionAttribute => &[Builtin::NioPath(Self::FileAttribute)],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Watch(kind) => kind.fields(),
            Self::Channel(class) => class.fields(),
            Self::FileStore(class) => class.fields(),
            Self::FileTime => file_time::FIELDS,
            Self::BasicFile(class) => class.fields(),
            Self::Random(class) => class.fields(),
            Self::WasiUser | Self::WasiGroup => &[PAYLOAD, ValType::I32],
            Self::UnixPath | Self::PrincipalMissing | Self::JrtProvider | Self::ZipProvider => &[PAYLOAD],
            Self::ZipAttributes | Self::ZipView | Self::ZipPosixView | Self::ZipOwnerView => &[PAYLOAD],
            Self::ZipPosixAttributes => &[PAYLOAD; 3],
            Self::JrtView => &[PAYLOAD; 2],
            Self::ZipStore => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::JrtSystem => &[PAYLOAD, ValType::I32, PAYLOAD],
            Self::JrtAttributes => &[ValType::I32, ValType::I32, PAYLOAD],
            Self::JrtChannel => &[PAYLOAD, ValType::I64, PAYLOAD, PAYLOAD, ValType::I64],
            Self::ZipSystem => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                ValType::Ref(wasm_encoder::RefType::EXTERNREF), PAYLOAD, ValType::I32, ValType::I32, PAYLOAD,
            ],
            Self::ZipDirectory => &[PAYLOAD; 3],
            Self::JrtPath | Self::ZipPath => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::ZipWriteChannel => &[PAYLOAD, system::EXTERN],
            Self::ZipChannel => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64],
            Self::Iterator | Self::InvalidPath => &[PAYLOAD, ValType::I32],
            Self::PatternSyntax => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::WasiMatcher | Self::WasiOutput => &[system::EXTERN],
            Self::FileOutput => file_stream::FIELDS,
            Self::FileInput => file_input::FIELDS,
            Self::WasiDirectoryStream => directory::STREAM_FIELDS,
            Self::DirectoryIterator => &[PAYLOAD, PAYLOAD, ValType::I32],
            Self::WalkIterator => &[
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ],
            Self::WalkFrame => &[PAYLOAD; 4],
            Self::DirectoryListIterator | Self::FileStreamClose => &[PAYLOAD],
            Self::GlobDirectoryFilter => &[PAYLOAD],
            Self::AclBuilder => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Self::AclEntry => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            Self::PosixPermissionAttribute => &[PAYLOAD],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Make(u16),
    Default(defaults::Method),
    Watch(watch::Method),
    String,
    ToFile,
    RealPath(bool),
    Iter,
    HasNext,
    Next,
    Text(i32),
    TextWithPath(i32, bool),
    Number(i32),
    NumberWithPath(i32, bool, bool),
    InvalidConstructor(bool),
    InvalidField(u32),
    InvalidMessage,
    System(system::Method),
    Access(access::Method),
    Options(Class, bool),
    SensitivitySeconds,
    Channel(channel::Method),
    Attributes(attributes::Method),
    Acl(acl::Method),
    PosixPermissions(posix_permissions::Method),
    Contents(contents::Method),
    Store(file_store::Method),
    Time(file_time::Method),
    Basic(Class, basic::Method),
    Input(input::Method),
    Output(output::Method),
    StreamCopy(stream_copy::Method),
    FileInput(file_input::Method),
    FileOutput(file_output::Method),
    Directory(directory::Method),
    Links(links::Method),
    Move(move_file::Method),
    Temporary(temporary::Method),
    Random(random_access::Method),
}

impl Method {
    const PATH_METHODS: &[(&str, &str, Self)] = &[
        ("toString", "()Ljava/lang/String;", Self::String),
        ("toFile", "()Ljava/io/File;", Self::ToFile),
        ("getFileName", PATH, Self::Text(abi::NAME)),
        ("getParent", PATH, Self::Text(abi::PARENT)),
        ("getRoot", PATH, Self::Text(abi::ROOT)),
        (
            "getName",
            "(I)Ljava/nio/file/Path;",
            Self::Text(abi::ELEMENT),
        ),
        (
            "subpath",
            "(II)Ljava/nio/file/Path;",
            Self::Text(abi::SUBPATH),
        ),
        ("toAbsolutePath", PATH, Self::Text(abi::ABSOLUTE)),
        ("toRealPath", REAL_PATH, Self::RealPath(true)),
        ("normalize", PATH, Self::Text(abi::NORMALIZE)),
        ("resolve", PATH_ARG, Self::TextWithPath(abi::RESOLVE, false)),
        (
            "resolve",
            STRING_ARG,
            Self::TextWithPath(abi::RESOLVE, true),
        ),
        (
            "resolveSibling",
            PATH_ARG,
            Self::TextWithPath(abi::SIBLING, false),
        ),
        (
            "resolveSibling",
            STRING_ARG,
            Self::TextWithPath(abi::SIBLING, true),
        ),
        (
            "relativize",
            PATH_ARG,
            Self::TextWithPath(abi::RELATIVIZE, false),
        ),
        ("isAbsolute", "()Z", Self::Number(abi::IS_ABSOLUTE)),
        ("getNameCount", "()I", Self::Number(abi::COUNT)),
        ("hashCode", "()I", Self::Number(abi::HASH)),
        (
            "equals",
            "(Ljava/lang/Object;)Z",
            Self::NumberWithPath(abi::COMPARE, false, true),
        ),
        (
            "compareTo",
            "(Ljava/nio/file/Path;)I",
            Self::NumberWithPath(abi::COMPARE, false, false),
        ),
        (
            "compareTo",
            "(Ljava/lang/Object;)I",
            Self::NumberWithPath(abi::COMPARE, false, false),
        ),
        (
            "startsWith",
            "(Ljava/nio/file/Path;)Z",
            Self::NumberWithPath(abi::STARTS_WITH, false, true),
        ),
        (
            "startsWith",
            "(Ljava/lang/String;)Z",
            Self::NumberWithPath(abi::STARTS_WITH, true, true),
        ),
        (
            "endsWith",
            "(Ljava/nio/file/Path;)Z",
            Self::NumberWithPath(abi::ENDS_WITH, false, true),
        ),
        (
            "endsWith",
            "(Ljava/lang/String;)Z",
            Self::NumberWithPath(abi::ENDS_WITH, true, true),
        ),
        ("iterator", "()Ljava/util/Iterator;", Self::Iter),
    ];

    const INVALID_METHODS: &[(&str, &str, Self)] = &[
        (
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            Self::InvalidConstructor(false),
        ),
        (
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;I)V",
            Self::InvalidConstructor(true),
        ),
        (
            "getInput",
            "()Ljava/lang/String;",
            Self::InvalidField(INPUT),
        ),
        (
            "getReason",
            "()Ljava/lang/String;",
            Self::InvalidField(DETAIL_FIELD),
        ),
        ("getIndex", "()I", Self::InvalidField(INDEX)),
        ("getMessage", "()Ljava/lang/String;", Self::InvalidMessage),
    ];

    const ITER_METHODS: &[(&str, &str, Self)] = &[
        ("hasNext", "()Z", Self::HasNext),
        ("next", "()Ljava/lang/Object;", Self::Next),
    ];

    const FACTORY: &str = "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;";

    const LINK_OPTIONS: &[(&str, &str, Self)] = &[
        (
            "values",
            "()[Ljava/nio/file/LinkOption;",
            Self::Options(Class::LinkOption, false),
        ),
        (
            "valueOf",
            "(Ljava/lang/String;)Ljava/nio/file/LinkOption;",
            Self::Options(Class::LinkOption, true),
        ),
    ];

    const VISIT_RESULTS: &[(&str, &str, Self)] = &[
        (
            "values",
            "()[Ljava/nio/file/FileVisitResult;",
            Self::Options(Class::FileVisitResult, false),
        ),
        (
            "valueOf",
            "(Ljava/lang/String;)Ljava/nio/file/FileVisitResult;",
            Self::Options(Class::FileVisitResult, true),
        ),
    ];

    const OPEN_OPTIONS: &[(&str, &str, Self)] = &[
        (
            "values",
            "()[Ljava/nio/file/StandardOpenOption;",
            Self::Options(Class::StandardOpenOption, false),
        ),
        (
            "valueOf",
            "(Ljava/lang/String;)Ljava/nio/file/StandardOpenOption;",
            Self::Options(Class::StandardOpenOption, true),
        ),
    ];

    const COPY_OPTIONS: &[(&str, &str, Self)] = &[
        (
            "values",
            "()[Ljava/nio/file/StandardCopyOption;",
            Self::Options(Class::StandardCopyOption, false),
        ),
        (
            "valueOf",
            "(Ljava/lang/String;)Ljava/nio/file/StandardCopyOption;",
            Self::Options(Class::StandardCopyOption, true),
        ),
    ];

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if let Some(method) = watch::Method::operation(class, name, descriptor) {
            return Some(Self::Watch(method));
        }
        if let Some(method) = access::Method::operation(class, name, descriptor) {
            return Some(Self::Access(method));
        }
        if let Some(method) = attributes::Method::operation(class, name, descriptor) {
            return Some(Self::Attributes(method));
        }
        if let Some(method) = acl::Method::operation(class, name, descriptor) {
            return Some(Self::Acl(method));
        }
        if let Some(method) = posix_permissions::Method::operation(class, name, descriptor) {
            return Some(Self::PosixPermissions(method));
        }
        if let Some(method) = channel::Method::find(class, name, descriptor) {
            return Some(Self::Channel(method));
        }
        if let Some(method) = random_access::Method::find(class, name, descriptor) {
            return Some(Self::Random(method));
        }
        if let Some(method) = directory::Method::operation(class, name, descriptor) {
            return Some(Self::Directory(method));
        }
        if let Some(method) = links::Method::operation(class, name, descriptor) {
            return Some(Self::Links(method));
        }
        if let Some(method) = move_file::Method::operation(class, name, descriptor) {
            return Some(Self::Move(method));
        }
        if let Some(method) = temporary::Method::operation(class, name, descriptor) {
            return Some(Self::Temporary(method));
        }
        if let Some(method) = input::Method::operation(class, name, descriptor) {
            return Some(Self::Input(method));
        }
        if let Some(method) = stream_copy::Method::operation(class, name, descriptor) {
            return Some(Self::StreamCopy(method));
        }
        if let Some(method) = contents::Method::operation(class, name, descriptor) {
            return Some(Self::Contents(method));
        }
        if let Some(method) = file_store::Method::operation(class, name, descriptor) {
            return Some(Self::Store(method));
        }
        if let Some(method) = file_time::Method::operation(class, name, descriptor) {
            return Some(Self::Time(method));
        }
        if let Some(method) = basic::Method::operation(class, name, descriptor) {
            return Some(Self::Basic(class, method));
        }
        if let Some(method) = output::Method::operation(class, name, descriptor) {
            return Some(Self::Output(method));
        }
        if let Some(method) = file_input::Method::operation(class, name, descriptor) {
            return Some(Self::FileInput(method));
        }
        if let Some(method) = file_output::Method::operation(class, name, descriptor) {
            return Some(Self::FileOutput(method));
        }
        if let Some(method) = system::Method::find(class, name, descriptor) {
            return Some(Self::System(method));
        }
        if descriptor == Self::FACTORY
            && (class == Class::Path && name == "of" || class == Class::Paths && name == "get")
        {
            return Some(Self::Make(if class == Class::Path { 11 } else { 8 }));
        }
        if class == Class::Path
            && let Some(method) = defaults::Method::operation(class, name, descriptor)
        {
            return Some(Self::Default(method));
        }
        Self::operations(class)
            .iter()
            .find(|&&(method, signature, _)| (method, signature) == (name, descriptor))
            .map(|&(name, descriptor, method)| match (class, method) {
                (Class::JrtPath | Class::ZipPath, Self::Iter) => Self::Iter,
                (Class::JrtPath | Class::ZipPath, _) => Self::System(system::Method::Archive(
                    system::zip::Op::Lexical(class, name, descriptor),
                )),
                (Class::Path, Self::RealPath(_)) => Self::RealPath(false),
                (Class::Path, _) => Self::Abstract,
                _ => method,
            })
    }

    fn operations(class: Class) -> &'static [(&'static str, &'static str, Self)] {
        macro_rules! extended_options {
            ($name:ident $(, $extra:expr)*) => {
                &[
                    ("values", concat!("()[Lcom/sun/nio/file/", stringify!($name), ";"), Self::Options(Class::$name, false)),
                    ("valueOf", concat!("(Ljava/lang/String;)Lcom/sun/nio/file/", stringify!($name), ";"), Self::Options(Class::$name, true)),
                    $($extra,)*
                ]
            };
        }
        match class {
            Class::Path | Class::UnixPath | Class::JrtPath | Class::ZipPath => Self::PATH_METHODS,
            Class::Iterator => Self::ITER_METHODS,
            Class::InvalidPath => Self::INVALID_METHODS,
            Class::LinkOption => Self::LINK_OPTIONS,
            Class::FileVisitResult => Self::VISIT_RESULTS,
            Class::StandardOpenOption => Self::OPEN_OPTIONS,
            Class::StandardCopyOption => Self::COPY_OPTIONS,
            Class::ExtendedOpenOption => extended_options!(ExtendedOpenOption),
            Class::ExtendedCopyOption => extended_options!(ExtendedCopyOption),
            Class::ExtendedWatchEventModifier => extended_options!(ExtendedWatchEventModifier),
            Class::SensitivityWatchEventModifier => extended_options!(
                SensitivityWatchEventModifier,
                ("sensitivityValueInSeconds", "()I", Self::SensitivitySeconds)
            ),
            _ => &[],
        }
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        let factory = match class {
            Class::Path => Some(("of", Self::FACTORY)),
            Class::Paths => Some(("get", Self::FACTORY)),
            _ => None,
        };
        Self::operations(class)
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
            .chain(factory)
            .chain(
                defaults::Method::operation_signatures(class).filter(|&(_, desc)| {
                    matches!(desc, defaults::RESOLVE_STRINGS | defaults::RESOLVE_PATHS)
                }),
            )
            .chain(watch::Method::operation_signatures(class))
            .chain(access::Method::operation_signatures(class))
            .chain(attributes::Method::operation_signatures(class))
            .chain(acl::Method::operation_signatures(class))
            .chain(posix_permissions::Method::operation_signatures(class))
            .chain(channel::Method::signatures(class))
            .chain(random_access::Method::signatures(class))
            .chain(contents::Method::operation_signatures(class))
            .chain(file_store::Method::operation_signatures(class))
            .chain(file_time::Method::operation_signatures(class))
            .chain(basic::Method::operation_signatures(class))
            .chain(output::Method::operation_signatures(class))
            .chain(file_input::Method::operation_signatures(class))
            .chain(file_output::Method::operation_signatures(class))
            .chain(input::Method::operation_signatures(class))
            .chain(stream_copy::Method::operation_signatures(class))
            .chain(directory::Method::operation_signatures(class))
            .chain(links::Method::operation_signatures(class))
            .chain(move_file::Method::operation_signatures(class))
            .chain(temporary::Method::operation_signatures(class))
            .chain(system::Method::operation_signatures(class))
            .chain(system::zip_signatures(class))
            .chain(system::pattern_error_signatures(class))
    }

    pub fn access(self, release: u16) -> u16 {
        if let Self::Watch(method) = self {
            return method.flags(release);
        }
        if let Self::Default(method) = self {
            return method.flags(release);
        }
        if let Self::Access(method) = self {
            return method.access();
        }
        if let Self::Attributes(method) = self {
            return method.access();
        }
        if let Self::Acl(method) = self {
            return method.access();
        }
        if let Self::PosixPermissions(method) = self {
            return method.access();
        }
        if let Self::Channel(method) = self {
            return method.access();
        }
        if let Self::Random(method) = self {
            return method.access();
        }
        if let Self::Directory(method) = self {
            return method.access();
        }
        if let Self::Links(method) = self {
            return method.access();
        }
        if let Self::Move(method) = self {
            return method.access();
        }
        if let Self::Temporary(_) = self {
            return temporary::Method::ACCESS;
        }
        if let Self::Output(method) = self {
            return method.access();
        }
        if let Self::FileInput(method) = self {
            return method.flags();
        }
        if let Self::FileOutput(method) = self {
            return method.access();
        }
        if let Self::Input(method) = self {
            return method.access();
        }
        if let Self::StreamCopy(method) = self {
            return method.access();
        }
        if let Self::Contents(_) = self {
            return contents::Method::ACCESS;
        }
        if let Self::Store(method) = self {
            return method.access();
        }
        if let Self::Time(method) = self {
            return method.access();
        }
        if let Self::Basic(_, method) = self {
            return method.access();
        }
        if let Self::System(method) = self {
            return method.access();
        }
        PUBLIC
            | match self {
                Self::Make(_) => STATIC | VARARGS,
                Self::Options(_, _) => STATIC,
                Self::Abstract => ABSTRACT,
                Self::RealPath(true) => VARARGS,
                Self::RealPath(false) => ABSTRACT | VARARGS,
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Make(release) => release,
            Self::Default(defaults::Method::ResolveMany(_)) => 22,
            Self::Channel(method) => method.since(),
            Self::Access(method) => method.since(),
            Self::Contents(method) => method.since(),
            Self::Output(output::Method::Text(_)) => 11,
            Self::FileInput(method) => method.since(),
            Self::Store(method) => method.since(),
            Self::System(method) => method.since(),
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if let Self::Access(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Acl(method) = self {
            return method.emit(linker, code);
        }
        if let Self::PosixPermissions(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Attributes(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Channel(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Random(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Output(method) = self {
            return method.emit(linker, code);
        }
        if let Self::FileInput(method) = self {
            return method.emit(linker, code);
        }
        if let Self::FileOutput(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Input(method) = self {
            return method.emit(linker, code);
        }
        if let Self::StreamCopy(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Contents(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Store(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Time(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Basic(class, method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::Directory(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Links(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Move(method) = self {
            return method.emit(linker, code);
        }
        if let Self::Temporary(method) = self {
            return method.emit(linker, code);
        }
        if let Self::System(method) = self {
            return method.emit(linker, code);
        }
        let mut locals = Vec::new();
        if matches!(self, Self::Abstract | Self::RealPath(false)) {
            code.extend([W::Unreachable, W::End]);
            return Ok(Body::new(locals, code));
        }
        let layout = Layout::new(linker)?;
        match self {
            Self::Abstract
            | Self::RealPath(false)
            | Self::Access(_)
            | Self::Attributes(_)
            | Self::Acl(_)
            | Self::PosixPermissions(_)
            | Self::Channel(_)
            | Self::Random(_)
            | Self::Contents(_)
            | Self::Store(_)
            | Self::Time(_)
            | Self::Basic(..)
            | Self::Output(_)
            | Self::FileInput(_)
            | Self::FileOutput(_)
            | Self::Input(_)
            | Self::StreamCopy(_)
            | Self::System(_)
            | Self::Directory(_)
            | Self::Links(_)
            | Self::Move(_)
            | Self::Temporary(_) => {
                unreachable!("method is emitted separately")
            }
            Self::Watch(method) => locals = method.emit(linker, &mut code)?,
            Self::Default(method) => locals = method.emit(linker, &mut code)?,
            Self::RealPath(true) => locals = directory::real_path(&layout, linker, &mut code)?,
            Self::SensitivitySeconds => {
                let owner = Builtin::NioPath(Class::SensitivityWatchEventModifier);
                for (level, seconds) in [("HIGH", 2), ("MEDIUM", 10)] {
                    code.extend([
                        W::LocalGet(0),
                        W::GlobalGet(linker.object_constant(owner, level).index),
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::I32Const(seconds),
                        W::Return,
                        W::End,
                    ]);
                }
                code.push(W::I32Const(30));
            }
            Self::Options(class, by_name) => {
                let option = Builtin::NioPath(class);
                if by_name {
                    super::super::enums::value_of(option, linker, &mut code);
                } else {
                    super::super::enums::values(option, linker, &mut code)?;
                }
            }
            Self::Make(_) => {
                nonnull(0, linker, &mut code);
                nonnull(1, linker, &mut code);
                let args = linker.classes.load("[Ljava/lang/String;")?;
                code.extend([W::LocalGet(0), W::LocalGet(1), cast(args)]);
                layout.new_path(2, 3, linker, &mut code);
                locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            }
            Self::String => code.extend(field(layout.path, 0, 0)),
            Self::ToFile => {
                let file = linker.builtin_instance(Builtin::File);
                code.extend(field(layout.path, 0, 0));
                code.extend([W::RefNull(NULL_REF), W::StructNew(file)]);
            }
            Self::Text(operation) => {
                layout.path_units(0, &mut code);
                code.push(W::RefNull(HeapType::Concrete(layout.chars)));
                let arguments = match operation {
                    abi::ELEMENT => (W::LocalGet(1), W::I32Const(0), 2),
                    abi::SUBPATH => (W::LocalGet(1), W::LocalGet(2), 3),
                    _ => (W::I32Const(0), W::I32Const(0), 1),
                };
                code.extend([
                    W::I32Const(operation),
                    arguments.0,
                    arguments.1,
                    W::Call(linker.import(Import::NioPathText)),
                ]);
                if matches!(operation, abi::ABSOLUTE | abi::NORMALIZE) {
                    code.push(W::LocalTee(arguments.2));
                    layout.path_units(0, &mut code);
                    code.extend([
                        W::RefEq,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Return,
                        W::End,
                        W::LocalGet(arguments.2),
                    ]);
                }
                layout.finish_path(
                    arguments.2,
                    match operation {
                        abi::ELEMENT | abi::SUBPATH => Some(Builtin::IllegalArgumentException),
                        _ => None,
                    },
                    linker,
                    &mut code,
                );
                locals.push(PAYLOAD);
            }
            Self::TextWithPath(operation, string) => {
                layout.other_path(
                    string,
                    Some(Builtin::NioPath(Class::ProviderMismatch)),
                    false,
                    linker,
                    &mut code,
                    &mut locals,
                );
                if matches!(operation, abi::RESOLVE | abi::SIBLING) {
                    layout.path_units(1, &mut code);
                    code.extend([
                        W::RefNull(HeapType::Concrete(layout.chars)),
                        W::I32Const(abi::IS_ABSOLUTE),
                        W::Call(linker.import(Import::NioPathNumber)),
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        W::Return,
                        W::End,
                    ]);
                }
                layout.path_units(0, &mut code);
                layout.path_units(1, &mut code);
                code.extend([
                    W::I32Const(operation),
                    W::I32Const(0),
                    W::I32Const(0),
                    W::Call(linker.import(Import::NioPathText)),
                ]);
                layout.finish_path(
                    2,
                    Some(Builtin::IllegalArgumentException),
                    linker,
                    &mut code,
                );
                if !string {
                    locals.push(PAYLOAD);
                }
            }
            Self::Number(operation) => {
                layout.path_units(0, &mut code);
                code.extend([
                    W::RefNull(HeapType::Concrete(layout.chars)),
                    W::I32Const(operation),
                    W::Call(linker.import(Import::NioPathNumber)),
                ]);
            }
            Self::NumberWithPath(operation, string, boolean) => {
                let equality = operation == abi::COMPARE && boolean;
                layout.other_path(
                    string,
                    (!boolean).then_some(Builtin::ClassCastException),
                    equality,
                    linker,
                    &mut code,
                    &mut locals,
                );
                if equality {
                    // UnixPath stores normalized, valid Unicode. Equality needs
                    // neither the UTF-8 ordering nor a round trip to the host.
                    code.extend(field(layout.path, 0, 0));
                    code.extend(field(layout.path, 1, 0));
                    code.push(W::Call(linker.string_equals()));
                } else {
                    layout.path_units(0, &mut code);
                    layout.path_units(1, &mut code);
                    code.extend([
                        W::I32Const(operation),
                        W::Call(linker.import(Import::NioPathNumber)),
                    ]);
                }
            }
            Self::Iter => {
                let iterator = linker.builtin_instance(Builtin::NioPath(Class::Iterator));
                code.extend([W::LocalGet(0), W::I32Const(0), W::StructNew(iterator)]);
            }
            Self::HasNext | Self::Next => {
                defaults::iterate(matches!(self, Self::Next), linker, &mut code)?;
            }
            Self::InvalidConstructor(index) => {
                nonnull(1, linker, &mut code);
                nonnull(2, linker, &mut code);
                if index {
                    code.extend([
                        W::LocalGet(3),
                        W::I32Const(-1),
                        W::I32LtS,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::IllegalArgumentException),
                    ));
                    code.push(W::End);
                }
                layout.invalid_fields(
                    0,
                    W::LocalGet(1),
                    W::LocalGet(2),
                    if index {
                        W::LocalGet(3)
                    } else {
                        W::I32Const(-1)
                    },
                    &mut code,
                );
            }
            Self::InvalidField(index) => code.extend(field(layout.invalid, 0, index)),
            Self::InvalidMessage => {
                code.extend(field(layout.invalid, 0, INDEX));
                code.extend([W::I32Const(-1), W::I32Ne, W::If(BlockType::Empty)]);
                code.extend(field(layout.invalid, 0, DETAIL_FIELD));
                code.push(W::Call(concat::word(" at index ", linker)));
                code.extend(field(layout.invalid, 0, INDEX));
                let method = MethodRef {
                    class: "java/lang/String".into(),
                    name: "valueOf".into(),
                    descriptor: "(I)Ljava/lang/String;".into(),
                };
                code.push(W::Call(linker.call(layout.invalid, &method, false)?));
                code.push(W::Call(concat::word(": ", linker)));
                code.extend(field(layout.invalid, 0, INPUT));
                code.extend([W::Call(linker.concatenate_strings(5)), W::Return, W::End]);
                code.extend(field(layout.invalid, 0, DETAIL_FIELD));
                code.push(W::Call(concat::word(": ", linker)));
                code.extend(field(layout.invalid, 0, INPUT));
                code.push(W::Call(linker.concatenate_strings(3)));
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn class_signature(owner: &str) -> Option<&'static str> {
    match owner {
        "java/nio/file/attribute/FileTime" => {
            Some("Ljava/lang/Object;Ljava/lang/Comparable<Ljava/nio/file/attribute/FileTime;>;")
        }
        _ => directory::class_signature(owner)
            .or_else(|| posix_permissions::class_signature(owner))
            .or_else(|| channel::async_class_signature(owner))
            .or_else(|| channel::socket::option::class_signature(owner)),
    }
}

pub(in crate::wasm::bytecode) fn signature(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static str> {
    system::signature(owner, name, descriptor)
        .or_else(|| directory::signature(owner, name, descriptor))
        .or_else(|| links::signature(owner, name, descriptor))
        .or_else(|| temporary::signature(owner, name, descriptor))
        .or_else(|| contents::signature(owner, name, descriptor))
        .or_else(|| output::signature(owner, name, descriptor))
        .or_else(|| file_store::signature(owner, name, descriptor))
        .or_else(|| acl::signature(owner, name, descriptor))
        .or_else(|| attributes::signature(owner, name, descriptor))
        .or_else(|| posix_permissions::signature(owner, name, descriptor))
        .or_else(|| basic::signature(owner, name, descriptor))
        .or_else(|| channel::async_signature(owner, name, descriptor))
        .or_else(|| channel::socket::asynchronous::signature(owner, name, descriptor))
        .or_else(|| channel::socket::option::signature(owner, name, descriptor))
}

pub(in crate::wasm::bytecode) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    if matches!(
        owner,
        "java/nio/file/Files" | "java/nio/file/spi/FileTypeDetector"
    ) && name == "probeContentType"
        && descriptor == system::PROBE
    {
        return Some(&["java/io/IOException"]);
    }
    if (owner, name, descriptor) == ("java/nio/channels/AsynchronousChannel", "close", "()V") {
        return Some(&["java/io/IOException"]);
    }
    if name == "newFileSystem"
        && matches!(
            owner,
            "java/nio/file/FileSystems" | "java/nio/file/spi/FileSystemProvider"
        )
    {
        return Some(&["java/io/IOException"]);
    }
    watch::checked_exceptions(owner, name, descriptor)
        .or_else(|| directory::checked_exceptions(owner, name, descriptor))
        .or_else(|| links::checked_exceptions(owner, name, descriptor))
        .or_else(|| move_file::checked_exceptions(owner, name, descriptor))
        .or_else(|| temporary::checked_exceptions(owner, name, descriptor))
        .or_else(|| access::checked_exceptions(owner, name, descriptor))
        .or_else(|| random_access::checked_exceptions(owner, name, descriptor))
        .or_else(|| file_input::checked_exceptions(owner, name, descriptor))
        .or_else(|| file_output::checked_exceptions(owner, name, descriptor))
        .or_else(|| input::checked_exceptions(owner, name, descriptor))
        .or_else(|| output::checked_exceptions(owner, name, descriptor))
        .or_else(|| stream_copy::checked_exceptions(owner, name, descriptor))
        .or_else(|| contents::checked_exceptions(owner, name, descriptor))
        .or_else(|| file_store::checked_exceptions(owner, name, descriptor))
        .or_else(|| attributes::checked_exceptions(owner, name, descriptor))
        .or_else(|| basic::checked_exceptions(owner, name, descriptor))
        .or_else(|| channel::socket::checked_exceptions(owner, name, descriptor))
        .or_else(|| channel::socket::asynchronous::checked_exceptions(owner, name, descriptor))
        .or_else(|| channel::socket::option::checked_exceptions(owner, name, descriptor))
}

pub(super) struct Layout {
    path: u32,
    string: u32,
    pub(super) chars: u32,
    invalid: u32,
}

impl Layout {
    pub(super) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            path: linker.builtin_instance(Builtin::NioPath(Class::UnixPath)),
            string: linker.runtime_string(),
            chars: linker.classes.load("[C")?,
            invalid: linker.exception(Builtin::NioPath(Class::InvalidPath)),
        })
    }

    pub(super) fn new_path<R: Read + Seek>(
        &self,
        array: u32,
        status: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        // The stack holds the first String and a nullable array of additional pieces.
        code.extend([W::LocalSet(array)]);
        code.extend(standard::backing(self.string, self.chars));
        code.extend([
            W::LocalGet(array),
            W::RefCastNullable(HeapType::Abstract {
                shared: false,
                ty: wasm_encoder::AbstractHeapType::Array,
            }),
            W::Call(linker.import(Import::NioPathNew)),
            W::LocalSet(array),
            W::LocalTee(status),
            W::I32Const(abi::NULL),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NullPointerException),
        ));
        code.extend([
            W::End,
            W::LocalGet(status),
            W::If(BlockType::Empty),
            W::StructNewDefault(self.invalid),
            W::LocalSet(status + 1),
            W::LocalGet(array),
            W::StructNew(self.string),
            W::LocalSet(array),
            W::LocalGet(status),
            W::I32Const(abi::NUL),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word("Nul character not allowed", linker)),
            W::Else,
            W::Call(concat::word(
                "Malformed input or input contains unmappable characters",
                linker,
            )),
            W::End,
            W::LocalSet(status + 2),
        ]);
        self.invalid_fields(
            status + 1,
            W::LocalGet(array),
            W::LocalGet(status + 2),
            W::I32Const(-1),
            code,
        );
        code.extend([
            W::LocalGet(status + 1),
            W::Throw(TAG),
            W::End,
            W::LocalGet(array),
            W::StructNew(self.string),
            W::StructNew(self.path),
        ]);
    }

    fn invalid_fields(
        &self,
        target: u32,
        input: W<'static>,
        reason: W<'static>,
        index: W<'static>,
        code: &mut Vec<W<'static>>,
    ) {
        for (slot, value) in [(INPUT, input), (DETAIL_FIELD, reason), (INDEX, index)] {
            code.extend([
                W::LocalGet(target),
                cast(self.invalid),
                value,
                W::StructSet {
                    struct_type_index: self.invalid,
                    field_index: slot,
                },
            ]);
        }
    }

    fn path_units(&self, local: u32, code: &mut Vec<W<'static>>) {
        code.extend(field(self.path, local, 0));
        code.extend(standard::backing(self.string, self.chars));
    }

    fn other_path<R: Read + Seek>(
        &self,
        string: bool,
        mismatch: Option<Builtin>,
        equality: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
        locals: &mut Vec<ValType>,
    ) {
        if !equality {
            nonnull(1, linker, code);
        }
        if string {
            code.extend([W::LocalGet(1), W::RefNull(HeapType::Concrete(self.chars))]);
            self.new_path(2, 3, linker, code);
            code.push(W::LocalSet(1));
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
        } else {
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(self.path)),
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            if let Some(error) = mismatch {
                code.extend(exceptions::throw_new(linker.exception(error)));
            } else {
                code.extend([W::I32Const(0), W::Return]);
            }
            code.push(W::End);
        }
    }

    fn finish_path<R: Read + Seek>(
        &self,
        temporary: u32,
        error: Option<Builtin>,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalTee(temporary),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        if let Some(error) = error {
            code.extend(exceptions::throw_new(linker.exception(error)));
        } else {
            code.extend([W::RefNull(NULL_REF), W::Return]);
        }
        code.extend([
            W::End,
            W::LocalGet(temporary),
            W::StructNew(self.string),
            W::StructNew(self.path),
        ]);
    }
}

fn field(class: u32, local: u32, slot: u32) -> [W<'static>; 3] {
    let [cast, get] = field_ops(class, slot);
    [W::LocalGet(local), cast, get]
}

fn field_ops(class: u32, slot: u32) -> [W<'static>; 2] {
    [
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: slot,
        },
    ]
}
