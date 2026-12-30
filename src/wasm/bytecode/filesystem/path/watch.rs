//! Watch service objects, key identity and interruptible polling in WasmGC.
use super::*;
use crate::wasm::{
    archive_runtime::filesystem::watch as op,
    bytecode::{
        concurrent,
        documents::{throw, virtual_call},
    },
};
use Class::Watch;
use Kind::*;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Kind {
    Service,
    Key,
    Event,
    EventKind,
    Modifier,
    Standard,
    Closed,
    Linux,
    KeyImpl,
    EventImpl,
    KindImpl,
}

const fn ty(k: Kind) -> Builtin {
    Builtin::NioPath(Watch(k))
}
pub(in crate::wasm::bytecode) const STANDARD: Builtin = ty(Standard);
pub(in crate::wasm::bytecode) const EVENT_KIND: Builtin = ty(EventKind);
pub(in crate::wasm::bytecode) const NAMES: &[&str] =
    &["ENTRY_CREATE", "ENTRY_DELETE", "ENTRY_MODIFY", "OVERFLOW"];

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Service => "java/nio/file/WatchService",
            Key => "java/nio/file/WatchKey",
            Event => "java/nio/file/WatchEvent",
            EventKind => "java/nio/file/WatchEvent$Kind",
            Modifier => "java/nio/file/WatchEvent$Modifier",
            Standard => "java/nio/file/StandardWatchEventKinds",
            Closed => "java/nio/file/ClosedWatchServiceException",
            Linux => "sun/nio/fs/LinuxWatchService",
            KeyImpl => "sun/nio/fs/LinuxWatchService$LinuxWatchKey",
            EventImpl => "sun/nio/fs/AbstractWatchKey$Event",
            KindImpl => "java/nio/file/StandardWatchEventKinds$StdWatchEventKind",
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Standard => PUBLIC | FINAL,
            Closed => PUBLIC,
            Linux | KeyImpl | EventImpl | KindImpl => FINAL,
            _ => PUBLIC | ABSTRACT | INTERFACE,
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            Service => &[Builtin::Closeable],
            Linux => &[Builtin::NioPath(Watch(Service))],
            KeyImpl => &[Builtin::NioPath(Watch(Key))],
            EventImpl => &[Builtin::NioPath(Watch(Event))],
            KindImpl => &[EVENT_KIND],
            _ => &[],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Linux => &[system::EXTERN, PAYLOAD], // handle, head
            KeyImpl => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD], // service, path, id, next
            EventImpl => &[PAYLOAD, ValType::I32, PAYLOAD], // kind, count, context
            KindImpl => &[PAYLOAD, ValType::I32],
            _ => &[],
        }
    }
}

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    name: &str,
    ordinal: usize,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::Call(concat::word(name, linker)),
        W::I32Const(1 << ordinal),
        W::StructNew(linker.builtin_instance(ty(KindImpl))),
    ]);
}

const REGISTER: &str = "(Ljava/nio/file/WatchService;[Ljava/nio/file/WatchEvent$Kind;[Ljava/nio/file/WatchEvent$Modifier;)Ljava/nio/file/WatchKey;";
const SHORT: &str =
    "(Ljava/nio/file/WatchService;[Ljava/nio/file/WatchEvent$Kind;)Ljava/nio/file/WatchKey;";
const POLL: &str = "()Ljava/nio/file/WatchKey;";
const TIMED: &str = "(JLjava/util/concurrent/TimeUnit;)Ljava/nio/file/WatchKey;";
const SERVICE: &str = "()Ljava/nio/file/WatchService;";
const MODIFIERS: &str = "[Ljava/nio/file/WatchEvent$Modifier;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    RegisterAbstract,
    RegisterDefault(bool),
    Register,
    Create,
    Poll(bool, bool),
    Close,
    Action(i32),
    Events,
    Field(Kind, u32),
    Type,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,_name,descriptor=>Self;
        (Class::WasiFileSystem,"newWatchService",SERVICE)=>Self::Create,
        (Class::Watchable,"register",SHORT|REGISTER)=>Self::RegisterAbstract,
        (Class::Path|Class::UnixPath,"register",SHORT)=>Self::RegisterDefault(class==Class::Path),
        (Class::Path,"register",REGISTER)=>Self::RegisterAbstract,
        (Class::UnixPath,"register",REGISTER)=>Self::Register,
        (Watch(Service),"poll",POLL|TIMED)=>Self::Abstract,
        (Watch(Service),"take",POLL)=>Self::Abstract,
        (Watch(Service),"close","()V")=>Self::Abstract,
        (Watch(Linux),"poll",POLL|TIMED)=>Self::Poll(descriptor==TIMED,false),
        (Watch(Linux),"take",POLL)=>Self::Poll(false,true),
        (Watch(Linux),"close","()V")=>Self::Close,
        (Watch(Key),"watchable","()Ljava/nio/file/Watchable;")=>Self::Abstract,
        (Watch(Key),"isValid"|"reset","()Z")=>Self::Abstract,
        (Watch(Key),"cancel","()V")=>Self::Abstract,
        (Watch(Key),"pollEvents","()Ljava/util/List;")=>Self::Abstract,
        (Watch(KeyImpl),"watchable","()Ljava/nio/file/Watchable;")=>Self::Field(KeyImpl,1),
        (Watch(KeyImpl),"isValid","()Z")=>Self::Action(op::VALID),
        (Watch(KeyImpl),"reset","()Z")=>Self::Action(op::RESET),
        (Watch(KeyImpl),"cancel","()V")=>Self::Action(op::CANCEL),
        (Watch(KeyImpl),"pollEvents","()Ljava/util/List;")=>Self::Events,
        (Watch(Event),"kind","()Ljava/nio/file/WatchEvent$Kind;")=>Self::Abstract,
        (Watch(Event),"count","()I")=>Self::Abstract,
        (Watch(Event),"context","()Ljava/lang/Object;")=>Self::Abstract,
        (Watch(EventImpl),"kind","()Ljava/nio/file/WatchEvent$Kind;")=>Self::Field(EventImpl,0),
        (Watch(EventImpl),"count","()I")=>Self::Field(EventImpl,1),
        (Watch(EventImpl),"context","()Ljava/lang/Object;")=>Self::Field(EventImpl,2),
        (Watch(EventKind|Modifier),"name","()Ljava/lang/String;")=>Self::Abstract,
        (Watch(EventKind),"type","()Ljava/lang/Class;")=>Self::Abstract,
        (Watch(KindImpl),"name"|"toString","()Ljava/lang/String;")=>Self::Field(KindImpl,0),
        (Watch(KindImpl),"type","()Ljava/lang/Class;")=>Self::Type,
    }
    pub(super) fn flags(self, release: u16) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract => ABSTRACT,
                Self::RegisterAbstract => ABSTRACT | VARARGS,
                Self::RegisterDefault(true) if release == 8 => ABSTRACT | VARARGS,
                Self::RegisterDefault(_) | Self::Register => VARARGS,
                _ => 0,
            }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract | Self::RegisterAbstract => code.push(W::Unreachable),
            Self::Create => {
                code.extend([
                    W::Call(linker.import(Import::WatchCreate)),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::IOException, linker, code);
                code.extend([
                    W::End,
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::StructNew(linker.builtin_instance(ty(Linux))),
                ]);
                return Ok(vec![system::EXTERN]);
            }
            Self::RegisterDefault(_) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::I32Const(0),
                    W::ArrayNewDefault(linker.classes.load(MODIFIERS)?),
                    W::Call(virtual_call(
                        Builtin::NioPath(Class::Path),
                        "register",
                        REGISTER,
                        linker,
                    )?),
                ]);
            }
            Self::Register => return register(linker, code),
            Self::Poll(timed, take) => return poll(timed, take, linker, code),
            Self::Field(kind, slot) => {
                code.extend(field(linker.classes.load_builtin(ty(kind)), 0, slot))
            }
            Self::Type => {
                let path = linker.classes.load_builtin(Builtin::NioPath(Class::Path));
                let object = linker.classes.load_builtin(Builtin::Object);
                code.extend(field(linker.classes.load_builtin(ty(KindImpl)), 0, 1));
                code.extend([
                    W::I32Const(op::OVERFLOW),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::Call(linker.class_mirror(object).1),
                    W::Return,
                    W::End,
                    W::Call(linker.class_mirror(path).1),
                ]);
            }
            Self::Close => {
                let service = linker.classes.load_builtin(ty(Linux));
                code.extend(field(service, 0, 0));
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(0),
                    W::I32Const(op::CLOSE),
                    W::Call(linker.import(Import::WatchAction)),
                    W::Drop,
                    W::LocalGet(0),
                    cast(service),
                    W::RefNull(NULL_REF),
                    W::StructSet {
                        struct_type_index: service,
                        field_index: 1,
                    },
                ]);
            }
            Self::Action(action) => {
                key_args(linker, code);
                code.extend([
                    W::I32Const(action),
                    W::Call(linker.import(Import::WatchAction)),
                ]);
                if action == op::CANCEL {
                    code.push(W::Drop)
                }
            }
            Self::Events => return events(linker, code),
        }
        Ok(vec![])
    }
}

fn key_args<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let key = linker.classes.load_builtin(ty(KeyImpl));
    code.extend(field(key, 0, 0));
    code.extend(field_ops(linker.classes.load_builtin(ty(Linux)), 0));
    code.push(W::RefAsNonNull);
    code.extend(field(key, 0, 2));
}

fn find_key<R: Read + Seek>(
    service: u32,
    id: u32,
    cursor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let key = linker.classes.load_builtin(ty(KeyImpl));
    code.extend(field(linker.classes.load_builtin(ty(Linux)), service, 1));
    code.extend([
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    code.extend(field(key, cursor, 2));
    code.extend([
        W::LocalGet(id),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(cursor),
        W::Return,
        W::End,
    ]);
    code.extend(field(key, cursor, 3));
    code.extend([W::LocalSet(cursor), W::Br(0), W::End, W::End]);
}

fn check_open<R: Read + Seek>(
    local: u32,
    phase: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(field(linker.classes.load_builtin(ty(Linux)), local, 0));
    code.extend([
        W::RefAsNonNull,
        W::I32Const(phase),
        W::I32Const(op::CHECK_OPEN),
        W::Call(linker.import(Import::WatchAction)),
        W::If(BlockType::Empty),
    ]);
    throw(ty(Closed), linker, code);
    code.push(W::End);
}

fn register<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MASK: u32 = 4;
    const INDEX: u32 = 5;
    const ITEM: u32 = 6;
    const ID: u32 = 7;
    const KEY: u32 = 8;
    let service = linker.classes.load_builtin(ty(Linux));
    let kind = linker.classes.load_builtin(ty(KindImpl));
    let kinds = linker.classes.load("[Ljava/nio/file/WatchEvent$Kind;")?;
    let modifiers = linker.classes.load(MODIFIERS)?;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(service)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::NioPath(Class::ProviderMismatch), linker, code);
    code.push(W::End);
    nonnull(2, linker, code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(2),
        cast(kinds),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(kinds),
        W::LocalGet(INDEX),
        W::ArrayGet(kinds),
        W::LocalSet(ITEM),
    ]);
    code.extend([W::LocalGet(ITEM), W::RefIsNull, W::If(BlockType::Empty)]);
    output::throw_message(
        Builtin::NullPointerException,
        "An element in event set is 'null'",
        linker,
        code,
    );
    code.push(W::End);
    code.extend([
        W::LocalGet(ITEM),
        W::RefTestNonNull(HeapType::Concrete(kind)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // Standard kinds are matched by identity. An application kind can
    // supply an arbitrary name, including that of a standard event.
    code.extend([
        W::LocalGet(ITEM),
        W::Call(virtual_call(
            ty(EventKind),
            "name",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(ITEM),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        W::LocalGet(ITEM),
        code,
    );
    code.extend([W::End, W::LocalGet(MASK)]);
    code.extend(field(kind, ITEM, 1));
    code.extend([
        W::I32Or,
        W::LocalSet(MASK),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(MASK),
        W::I32Const(op::CREATE | op::DELETE | op::MODIFY),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    output::throw_message(
        Builtin::IllegalArgumentException,
        "No events to register",
        linker,
        code,
    );
    code.push(W::End);
    // Native OpenJDK providers check closure before validating modifiers.
    // PollingWatchService defers that check to WatchRegister on the host.
    nonnull(3, linker, code);
    code.extend([
        W::LocalGet(3),
        cast(modifiers),
        W::ArrayLen,
        W::If(BlockType::Empty),
    ]);
    check_open(1, op::BEFORE_MODIFIERS, linker, code);
    code.push(W::End);
    // Only polling hosts use sensitivity. OpenJDK 8 and 11 default to
    // MEDIUM, 17 defaults to HIGH, and 21+ ignores valid hints.
    if linker.classes.target_release() <= 11 {
        code.extend([
            W::LocalGet(MASK),
            W::I32Const(op::POLL_MEDIUM),
            W::I32Or,
            W::LocalSet(MASK),
        ]);
    }
    let sensitivity = linker
        .classes
        .load_builtin(Builtin::NioPath(Class::SensitivityWatchEventModifier));
    code.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(3),
        cast(modifiers),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(3),
        cast(modifiers),
        W::LocalGet(INDEX),
        W::ArrayGet(modifiers),
        W::LocalSet(ITEM),
    ]);
    nonnull(ITEM, linker, code);
    // The host running the archive, not the compiler host, decides whether
    // the provider accepts the Windows FILE_TREE modifier.
    let tree = Builtin::NioPath(Class::ExtendedWatchEventModifier);
    code.extend([
        W::LocalGet(ITEM),
        W::GlobalGet(linker.object_constant(tree, "FILE_TREE").index),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    code.extend(field(service, 1, 0));
    code.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::I32Const(op::SUPPORTS_TREE),
        W::Call(linker.import(Import::WatchAction)),
        W::I32Const(1),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    output::throw_message(
        Builtin::UnsupportedOperationException,
        "Modifier not supported",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(MASK),
        W::I32Const(op::FILE_TREE),
        W::I32Or,
        W::LocalSet(MASK),
        W::Else,
        W::LocalGet(ITEM),
        W::RefTestNonNull(HeapType::Concrete(sensitivity)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    output::throw_message(
        Builtin::UnsupportedOperationException,
        "Modifier not supported",
        linker,
        code,
    );
    code.push(W::End);
    if linker.classes.target_release() <= 17 {
        let owner = Builtin::NioPath(Class::SensitivityWatchEventModifier);
        code.extend([
            W::LocalGet(MASK),
            W::I32Const(!(op::POLL_MEDIUM | op::POLL_LOW)),
            W::I32And,
            W::I32Const(op::POLL_MEDIUM),
            W::I32Const(op::POLL_LOW),
            W::I32Const(0),
            W::LocalGet(ITEM),
            W::GlobalGet(linker.object_constant(owner, "LOW").index),
            W::RefEq,
            W::Select,
            W::LocalGet(ITEM),
            W::GlobalGet(linker.object_constant(owner, "MEDIUM").index),
            W::RefEq,
            W::Select,
            W::I32Or,
            W::LocalSet(MASK),
        ]);
    }
    code.push(W::End);
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    code.extend(field(service, 1, 0));
    code.push(W::RefAsNonNull);
    let layout = Layout::new(linker)?;
    layout.path_units(0, code);
    code.push(W::LocalGet(MASK));
    if linker.classes.target_release() >= 25 {
        code.extend([W::I32Const(op::CONFIGURABLE_LIMIT), W::I32Or]);
    }
    code.push(W::Call(linker.import(Import::WatchRegister)));
    code.extend([
        W::LocalTee(ID),
        W::I32Const(op::REGISTER_CLOSED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw(ty(Closed), linker, code);
    code.extend([W::End, W::LocalGet(ID)]);
    attributes::outcome(&layout, 0, ID, ITEM, linker, code)?;
    find_key(1, ID, KEY, linker, code);
    code.extend([
        W::LocalGet(1),
        cast(service),
        W::LocalGet(1),
        W::LocalGet(0),
        W::LocalGet(ID),
    ]);
    code.extend(field(service, 1, 1));
    code.extend([
        W::StructNew(linker.builtin_instance(ty(KeyImpl))),
        W::LocalTee(KEY),
        W::StructSet {
            struct_type_index: service,
            field_index: 1,
        },
        W::LocalGet(KEY),
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
    ])
}

fn poll<R: Read + Seek>(
    timed: bool,
    take: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let id = if timed { 3 } else { 1 };
    let cursor = id + 1;
    let start = id + 2;
    let mut locals = vec![ValType::I32, PAYLOAD];
    // AbstractWatchService checks closure before converting a timeout
    // or consuming the caller's interrupt flag.
    if timed || take {
        check_open(0, 0, linker, code);
    }
    let mut now = 0;
    if timed {
        nonnull(2, linker, code);
        let unit = Builtin::Concurrent(concurrent::Class::TimeUnit);
        now = input::call(Builtin::System, "nanoTime", "()J", linker)?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(1),
            W::Call(virtual_call(unit, "toNanos", "(J)J", linker)?),
            W::LocalSet(1),
            W::Call(now),
            W::LocalSet(start),
        ]);
        locals.push(ValType::I64);
    }
    if take || timed {
        code.extend([
            W::Call(input::call(Builtin::Thread, "interrupted", "()Z", linker)?),
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::InterruptedException, linker, code);
        code.push(W::End);
    }
    code.push(W::Loop(BlockType::Empty));
    code.extend(field(linker.classes.load_builtin(ty(Linux)), 0, 0));
    code.extend([
        W::RefAsNonNull,
        W::I32Const(0),
        W::I32Const(op::POLL),
        W::Call(linker.import(Import::WatchAction)),
        W::LocalTee(id),
        W::I32Const(op::CLOSED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw(ty(Closed), linker, code);
    code.extend([W::End, W::LocalGet(id), W::If(BlockType::Empty)]);
    find_key(0, id, cursor, linker, code);
    code.push(W::End);
    if timed {
        code.extend([
            W::Call(now),
            W::LocalGet(start),
            W::I64Sub,
            W::LocalGet(1),
            W::I64GeS,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
    }
    if take || timed {
        code.extend([
            W::I64Const(1),
            W::Call(input::call(Builtin::Thread, "sleep", "(J)V", linker)?),
            W::Br(0),
        ]);
    }
    code.extend([W::End, W::RefNull(NULL_REF)]);
    Ok(locals)
}

fn events<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let list = Builtin::Collections(collections::Class::ArrayList);
    let (class, init) = input::construct(list, "()V", linker)?;
    let layout = Layout::new(linker)?;
    let constants = linker.classes.load_builtin(STANDARD);
    code.extend([
        W::Call(linker.initialize(constants)),
        W::StructNewDefault(class),
        W::LocalTee(1),
        W::Call(init),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    key_args(linker, code);
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(layout.chars),
        W::Call(linker.import(Import::WatchNext)),
        W::LocalSet(4),
        W::LocalSet(3),
        W::LocalTee(2),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    for (i, name) in NAMES.iter().enumerate() {
        code.extend([
            W::LocalGet(2),
            W::I32Const(1 << i),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::GlobalGet(linker.object_constant(STANDARD, name).index),
            W::LocalSet(5),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(4),
        cast(layout.chars),
        W::StructNew(layout.string),
        W::StructNew(layout.path),
        W::LocalSet(4),
        W::End,
        W::LocalGet(1),
        W::LocalGet(5),
        W::LocalGet(3),
        W::LocalGet(4),
        W::StructNew(linker.builtin_instance(ty(EventImpl))),
        W::Call(virtual_call(list, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}

pub(super) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    match (owner, name, descriptor) {
        ("java/nio/file/WatchService", "take", POLL)
        | ("java/nio/file/WatchService", "poll", TIMED) => {
            Some(&["java/lang/InterruptedException"])
        }
        ("java/nio/file/WatchService", "close", "()V")
        | ("java/nio/file/Watchable" | "java/nio/file/Path", "register", SHORT | REGISTER)
        | ("java/nio/file/FileSystem", "newWatchService", SERVICE) => {
            Some(&["java/io/IOException"])
        }
        _ => None,
    }
}
