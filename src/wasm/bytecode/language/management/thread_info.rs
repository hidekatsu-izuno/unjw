//! Platform thread snapshots assembled from the Java scheduler and monitor table.

mod cpu;
mod deadlock;
pub(super) mod restore;
mod text;

use super::*;
use crate::wasm::archive_runtime::Import;
use crate::wasm::bytecode::{
    Body, Signature, Value, exceptions,
    monitor::{self, Operation as Monitor},
    threads::{self, contention, counts, scheduler},
};

const THREAD: Builtin = Builtin::Thread;
const INFO: Builtin = Builtin::Language(LanguageClass::Management(ThreadInfo));
const BEAN: Builtin = Builtin::Language(LanguageClass::Management(ThreadBean));
const LOCK: Builtin = Builtin::Language(LanguageClass::Management(LockInfo));
const HELD: Builtin = Builtin::Language(LanguageClass::Management(MonitorInfo));
const LIST: Builtin = Builtin::Collections(collections::Class::ArrayList);
const BEAN_TYPE: &str = "()Ljava/lang/management/ThreadMXBean;";
const DUMP: &str = "(ZZ)[Ljava/lang/management/ThreadInfo;";
const DUMP_DEPTH: &str = "(ZZI)[Ljava/lang/management/ThreadInfo;";
const THREAD_INFO: &str = "(J)Ljava/lang/management/ThreadInfo;";
const THREAD_INFO_DEPTH: &str = "(JI)Ljava/lang/management/ThreadInfo;";
const THREADS_INFO: &str = "([J)[Ljava/lang/management/ThreadInfo;";
const THREADS_INFO_DEPTH: &str = "([JI)[Ljava/lang/management/ThreadInfo;";
const THREADS_LOCKS: &str = "([JZZ)[Ljava/lang/management/ThreadInfo;";
const THREADS_LOCKS_DEPTH: &str = "([JZZI)[Ljava/lang/management/ThreadInfo;";
const TRACE: &str = "()[Ljava/lang/StackTraceElement;";
const STATE: &str = "()Ljava/lang/Thread$State;";
const MONITORS: &str = "()[Ljava/lang/management/MonitorInfo;";
const SYNCHRONIZERS: &str = "()[Ljava/lang/management/LockInfo;";
const ID: u32 = 0;
const NAME: u32 = 1;
const STATUS: u32 = 2;
const DAEMON: u32 = 3;
const PRIORITY: u32 = 4;
const STACK: u32 = 5;
const OWNED_MONITORS: u32 = 6;
const OWNED_SYNCHRONIZERS: u32 = 7;
const WAIT_LOCK: u32 = 8;
const WAIT_LOCK_NAME: u32 = 9;
const OWNER_ID: u32 = 10;
const OWNER_NAME: u32 = 11;
const BLOCKED_COUNT: u32 = 12;
const BLOCKED_TIME: u32 = 13;
const WAITED_COUNT: u32 = 14;
const WAITED_TIME: u32 = 15;
const SUSPENDED: u32 = 16;
const IN_NATIVE: u32 = 17;
const FULL_TRACE: u32 = 3;
const LENGTH: u32 = 8;
const LIMIT: u32 = 9;
const MONITOR_FLAG: i32 = 1;
const SYNCHRONIZER_FLAG: i32 = 2;

pub(super) const FIELDS: &[ValType] = &[
    ValType::I64,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I64,
    PAYLOAD,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I64,
    ValType::I32,
    ValType::I32,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Bean,
    Dump(bool, bool),
    Get(bool, bool),
    GetArray {
        contract: bool,
        locks: bool,
        capped: bool,
    },
    Deadlocked(bool, bool),
    AllIds(bool),
    Count(bool, counts::Query),
    Field(u32, u16),
    Text,
    Capability(bool, bool),
    ContentionMode {
        contract: bool,
        set: bool,
    },
    Cpu(cpu::Method),
}

impl Method {
    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| cpu::Method::operation(class, name, descriptor).map(Self::Cpu))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(cpu::Method::operation_signatures(class))
    }

    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Factory, "getThreadMXBean", BEAN_TYPE) => Self::Bean,
        (ThreadContract | ThreadBean, "dumpAllThreads", DUMP | DUMP_DEPTH) =>
            Self::Dump(class == ThreadContract, descriptor == DUMP_DEPTH),
        (ThreadContract | ThreadBean, "getThreadInfo", THREAD_INFO | THREAD_INFO_DEPTH) =>
            Self::Get(class == ThreadContract, descriptor == THREAD_INFO_DEPTH),
        (ThreadContract | ThreadBean, "getThreadInfo", THREADS_INFO | THREADS_INFO_DEPTH | THREADS_LOCKS | THREADS_LOCKS_DEPTH) =>
            Self::GetArray { contract: class == ThreadContract, locks: matches!(descriptor, THREADS_LOCKS | THREADS_LOCKS_DEPTH), capped: matches!(descriptor, THREADS_INFO_DEPTH | THREADS_LOCKS_DEPTH) },
        (ThreadContract | ThreadBean, "findMonitorDeadlockedThreads" | "findDeadlockedThreads", "()[J") =>
            Self::Deadlocked(class == ThreadContract, name == "findDeadlockedThreads"),
        (ThreadContract | ThreadBean, "getAllThreadIds", "()[J") => Self::AllIds(class == ThreadContract),
        (ThreadContract | ThreadBean, "getThreadCount", "()I") => Self::Count(class == ThreadContract, counts::Query::Live),
        (ThreadContract | ThreadBean, "getDaemonThreadCount", "()I") => Self::Count(class == ThreadContract, counts::Query::Daemon),
        (ThreadContract | ThreadBean, "getPeakThreadCount", "()I") => Self::Count(class == ThreadContract, counts::Query::Peak),
        (ThreadContract | ThreadBean, "getTotalStartedThreadCount", "()J") => Self::Count(class == ThreadContract, counts::Query::TotalStarted),
        (ThreadContract | ThreadBean, "resetPeakThreadCount", "()V") => Self::Count(class == ThreadContract, counts::Query::ResetPeak),
        (ThreadContract | ThreadBean, "isObjectMonitorUsageSupported" | "isSynchronizerUsageSupported", "()Z") =>
            Self::Capability(class == ThreadContract, true),
        (ThreadContract | ThreadBean, "isThreadContentionMonitoringSupported", "()Z") =>
            Self::Capability(class == ThreadContract, true),
        (ThreadContract | ThreadBean, "isThreadContentionMonitoringEnabled", "()Z") =>
            Self::ContentionMode { contract: class == ThreadContract, set: false },
        (ThreadContract | ThreadBean, "setThreadContentionMonitoringEnabled", "(Z)V") =>
            Self::ContentionMode { contract: class == ThreadContract, set: true },
        (ThreadInfo, "toString", STRING) => Self::Text,
        (ThreadInfo, "getThreadId", "()J") => Self::Field(ID, 8),
        (ThreadInfo, "getThreadName", STRING) => Self::Field(NAME, 8),
        (ThreadInfo, "getThreadState", STATE) => Self::Field(STATUS, 8),
        (ThreadInfo, "isDaemon", "()Z") => Self::Field(DAEMON, 9),
        (ThreadInfo, "getPriority", "()I") => Self::Field(PRIORITY, 9),
        (ThreadInfo, "getStackTrace", TRACE) => Self::Field(STACK, 8),
        (ThreadInfo, "getLockedMonitors", MONITORS) => Self::Field(OWNED_MONITORS, 8),
        (ThreadInfo, "getLockedSynchronizers", SYNCHRONIZERS) => Self::Field(OWNED_SYNCHRONIZERS, 8),
        (ThreadInfo, "getLockInfo", "()Ljava/lang/management/LockInfo;") => Self::Field(WAIT_LOCK, 8),
        (ThreadInfo, "getLockName", STRING) => Self::Field(WAIT_LOCK_NAME, 8),
        (ThreadInfo, "getLockOwnerId", "()J") => Self::Field(OWNER_ID, 8),
        (ThreadInfo, "getLockOwnerName", STRING) => Self::Field(OWNER_NAME, 8),
        (ThreadInfo, "getBlockedCount", "()J") => Self::Field(BLOCKED_COUNT, 8),
        (ThreadInfo, "getBlockedTime", "()J") => Self::Field(BLOCKED_TIME, 8),
        (ThreadInfo, "getWaitedCount", "()J") => Self::Field(WAITED_COUNT, 8),
        (ThreadInfo, "getWaitedTime", "()J") => Self::Field(WAITED_TIME, 8),
        (ThreadInfo, "isSuspended", "()Z") => Self::Field(SUSPENDED, 8),
        (ThreadInfo, "isInNative", "()Z") => Self::Field(IN_NATIVE, 8),
    }

    pub(super) fn flags(self) -> u16 {
        if let Self::Cpu(method) = self {
            return method.flags();
        }
        PUBLIC
            | match self {
                Self::Bean => STATIC,
                Self::Dump(true, false)
                | Self::Get(true, _)
                | Self::Deadlocked(true, _)
                | Self::AllIds(true)
                | Self::Count(true, _)
                | Self::ContentionMode { contract: true, .. }
                | Self::Capability(true, _) => ABSTRACT,
                Self::GetArray {
                    contract: true,
                    locks: false,
                    ..
                }
                | Self::GetArray {
                    contract: true,
                    capped: false,
                    ..
                } => ABSTRACT,
                _ => 0,
            }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Dump(true, true) => 10,
            Self::GetArray {
                contract: true,
                locks: true,
                capped: true,
            } => 10,
            Self::Field(_, release) => release,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        caller: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Text => text::emit(caller, linker, code),
            Self::Cpu(method) => method.emit(linker, code),
            Self::Bean => {
                let class = linker.builtin_instance(BEAN);
                let bean = linker.builtin_global(
                    "java/lang/management/ManagementFactory/threadMXBean",
                    Value::Ref(class),
                );
                crate::wasm::bytecode::resource::load_or_init_default(class, bean, code);
                Ok(Vec::new())
            }
            Self::Field(index, _) => {
                field(caller, index, 0, code);
                Ok(Vec::new())
            }
            Self::Capability(false, supported) => {
                code.push(W::I32Const(i32::from(supported)));
                Ok(Vec::new())
            }
            Self::ContentionMode {
                contract: false,
                set,
            } => {
                let globals = linker.thread_contention_globals();
                if set {
                    globals.set_enabled(1, code);
                } else {
                    code.push(W::GlobalGet(globals.enabled));
                }
                Ok(Vec::new())
            }
            Self::Dump(false, capped) => dump(caller, capped, linker, code),
            Self::Dump(true, true) => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Ok(Vec::new())
            }
            Self::Get(false, capped) => get(capped, linker, code),
            Self::GetArray {
                contract: false,
                locks,
                capped,
            } => get_array(locks, capped, linker, code),
            Self::GetArray { contract: true, .. } => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Ok(Vec::new())
            }
            Self::Deadlocked(false, synchronizers) => deadlock::emit(synchronizers, linker, code),
            Self::AllIds(false) => deadlock::all_ids(linker, code),
            Self::Count(false, query) => {
                query.emit(linker, code);
                Ok(Vec::new())
            }
            _ => unreachable!("abstract ThreadMXBean method"),
        }
    }
}

fn dump<R: Read + Seek>(
    caller: u32,
    capped: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let list = 3 + u32::from(capped);
    let (cursor, candidate) = (list + 1, list + 2);
    if capped {
        validate_depth(3, list, linker, code)?;
    }
    let snapshot = linker.management_thread_snapshot();
    let add = new_list(caller, list, linker, code)?;
    let thread = linker.classes.load_builtin(THREAD);
    let append = |owner| {
        [
            W::LocalGet(list),
            owner,
            W::LocalGet(1),
            W::LocalGet(2),
            W::I32Const(SYNCHRONIZER_FLAG),
            W::I32Mul,
            W::I32Or,
            if capped {
                W::LocalGet(3)
            } else {
                W::I32Const(i32::MAX)
            },
            W::Call(snapshot),
            W::Call(add),
            W::Drop,
        ]
    };
    code.extend([W::Call(linker.current_thread()), W::LocalSet(candidate)]);
    threads::platform_alive(thread, candidate, linker, code);
    code.push(W::If(BlockType::Empty));
    code.extend(append(W::LocalGet(candidate)));
    code.push(W::End);
    scheduler::first_group_member(linker, cursor, code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    scheduler::next_group_member(cursor, candidate, code);
    threads::platform_alive(thread, candidate, linker, code);
    code.push(W::If(BlockType::Empty));
    code.extend(append(W::LocalGet(candidate)));
    code.extend([W::End, W::Br(0), W::End, W::End]);
    to_array(list, "[Ljava/lang/management/ThreadInfo;", linker, code)?;
    Ok(vec![PAYLOAD; 3])
}

fn get<R: Read + Seek>(
    capped: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let cursor = 2 + u32::from(capped);
    let candidate = cursor + 1;
    validate_id(1, cursor, linker, code)?;
    if capped {
        validate_depth(2, cursor, linker, code)?;
    }
    lookup_thread(1, cursor, candidate, linker, code);
    capture_if_live(
        candidate,
        None,
        if capped {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
        linker,
        code,
    );
    Ok(vec![PAYLOAD; 2])
}

fn get_array<R: Read + Seek>(
    locks: bool,
    capped: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let first = 2 + 2 * u32::from(locks) + u32::from(capped);
    let (id, cursor, thread, output, index, length) =
        (first, first + 1, first + 2, first + 3, first + 4, first + 5);
    let longs = linker.classes.load("[J")?;
    let snapshots = linker.classes.load("[Ljava/lang/management/ThreadInfo;")?;
    super::super::super::documents::nonnull(1, linker, code);
    if capped {
        validate_depth(first - 1, cursor, linker, code)?;
    }
    code.extend([
        W::LocalGet(1),
        W::RefCastNonNull(HeapType::Concrete(longs)),
        W::ArrayLen,
        W::LocalTee(length),
        W::ArrayNewDefault(snapshots),
        W::LocalSet(output),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        W::RefCastNonNull(HeapType::Concrete(longs)),
        W::LocalGet(index),
        W::ArrayGet(longs),
        W::LocalSet(id),
    ]);
    validate_id(id, cursor, linker, code)?;
    lookup_thread(id, cursor, thread, linker, code);
    code.extend([
        W::LocalGet(output),
        W::RefCastNonNull(HeapType::Concrete(snapshots)),
        W::LocalGet(index),
    ]);
    capture_if_live(
        thread,
        locks.then_some((2, 3)),
        if capped {
            W::LocalGet(first - 1)
        } else {
            W::I32Const(if locks { i32::MAX } else { 0 })
        },
        linker,
        code,
    );
    code.extend([
        W::ArraySet(snapshots),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(output),
    ]);
    Ok(vec![
        ValType::I64,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}

fn validate_id<R: Read + Seek>(
    id: u32,
    text: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(id),
        W::I64Const(0),
        W::I64LeS,
        W::If(BlockType::Empty),
    ]);
    let decimal = linker.call(
        OBJECT,
        &reference(Builtin::String, "valueOf", "(J)Ljava/lang/String;"),
        false,
    )?;
    code.extend([
        W::Call(word("Invalid thread ID parameter: ", linker)),
        W::LocalGet(id),
        W::Call(decimal),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(text),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(text),
        code,
    );
    code.push(W::End);
    Ok(())
}

fn lookup_thread<R: Read + Seek>(
    id: u32,
    cursor: u32,
    candidate: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let thread = linker.classes.load_builtin(THREAD);
    code.extend([
        W::Call(linker.current_thread()),
        W::LocalSet(candidate),
        W::Block(BlockType::Empty),
    ]);
    threads::platform_alive(thread, candidate, linker, code);
    field(thread, threads::ID, candidate, code);
    code.extend([W::LocalGet(id), W::I64Eq, W::I32And, W::BrIf(0)]);
    scheduler::first_group_member(linker, cursor, code);
    code.extend([
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(candidate),
        W::Br(2),
        W::End,
    ]);
    scheduler::next_group_member(cursor, candidate, code);
    threads::platform_alive(thread, candidate, linker, code);
    field(thread, threads::ID, candidate, code);
    code.extend([
        W::LocalGet(id),
        W::I64Eq,
        W::I32And,
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

fn capture_if_live<R: Read + Seek>(
    candidate: u32,
    locks: Option<(u32, u32)>,
    depth: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(candidate),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(candidate),
    ]);
    if let Some((monitors, synchronizers)) = locks {
        code.extend([
            W::LocalGet(monitors),
            W::LocalGet(synchronizers),
            W::I32Const(SYNCHRONIZER_FLAG),
            W::I32Mul,
            W::I32Or,
        ]);
    } else {
        code.push(W::I32Const(0));
    }
    code.extend([depth, W::Call(linker.management_thread_snapshot()), W::End]);
}

fn validate_depth<R: Read + Seek>(
    depth: u32,
    text: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let decimal = linker.call(
        OBJECT,
        &reference(Builtin::String, "valueOf", "(I)Ljava/lang/String;"),
        false,
    )?;
    code.extend([
        W::LocalGet(depth),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::Call(word("Invalid maxDepth parameter: ", linker)),
        W::LocalGet(depth),
        W::Call(decimal),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(text),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(text),
        code,
    );
    code.push(W::End);
    Ok(())
}

pub(super) fn new_list<R: Read + Seek>(
    caller: u32,
    list: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<u32> {
    let class = linker.builtin_instance(LIST);
    let init = linker
        .construct(caller, &reference(LIST, "<init>", "()V"), class, class)?
        .context("missing ArrayList constructor")?;
    code.extend([W::StructNewDefault(class), W::LocalTee(list), W::Call(init)]);
    virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)
}

fn to_array<R: Read + Seek>(
    list: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load(name)?;
    let convert = virtual_call(
        LIST,
        "toArray",
        "([Ljava/lang/Object;)[Ljava/lang/Object;",
        linker,
    )?;
    code.extend([
        W::LocalGet(list),
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 0,
        },
        W::Call(convert),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn snapshot<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const WAITING_ON: u32 = 4;
    const LOCK_OWNER: u32 = 5;
    const LOCK_INFO: u32 = 6;
    const HELD_MONITORS: u32 = 7;

    let thread = linker.classes.load_builtin(THREAD);
    let info = linker.builtin_instance(INFO);
    let lock = linker.builtin_instance(LOCK);
    let layout = linker.enable_monitor_snapshots()?;
    let arrays = linker
        .classes
        .reference_array()
        .context("missing stack array storage")?;
    let (capture, _) =
        linker.special_call(thread, &reference(THREAD, "getStackTrace", TRACE), false)?;
    let (state, _) = linker.special_call(thread, &reference(THREAD, "getState", STATE), false)?;
    let lock_name = virtual_call(LOCK, "toString", STRING, linker)?;
    let mut code = vec![
        W::LocalGet(2),
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::ArrayNewFixed {
            array_type_index: layout.array,
            array_size: 0,
        },
        W::Else,
        W::LocalGet(0),
        W::Call(capture),
        W::End,
        W::LocalTee(FULL_TRACE),
        W::RefCastNonNull(HeapType::Concrete(arrays)),
        W::ArrayLen,
        W::LocalSet(LENGTH),
        W::LocalGet(LENGTH),
        W::LocalGet(2),
        W::LocalGet(LENGTH),
        W::LocalGet(2),
        W::I32LtU,
        W::Select,
        W::LocalSet(LIMIT),
    ];
    monitors(layout.array, arrays, linker, &mut code)?;
    code.push(W::LocalSet(HELD_MONITORS));
    field(thread, threads::WAIT_TARGET, 0, &mut code);
    code.extend([
        // Only Java objects have a lock identity. An i31 is a private
        // class initialization key, never a LockInfo or a Java owner edge.
        W::LocalTee(WAITING_ON),
        W::RefTestNullable(HeapType::I31),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    lock_info::describe(WAITING_ON, linker, &mut code)?;
    code.extend([
        W::StructNew(lock),
        W::LocalSet(LOCK_INFO),
        W::LocalGet(WAITING_ON),
        W::Call(linker.monitor(Monitor::Owner)),
        W::LocalSet(LOCK_OWNER),
        W::Else,
    ]);
    field(thread, threads::WAITING_SYNCHRONIZER, 0, &mut code);
    code.extend([
        W::LocalTee(WAITING_ON),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    lock_info::describe_synchronizer(WAITING_ON, linker, &mut code)?;
    code.extend([W::StructNew(lock), W::LocalSet(LOCK_INFO)]);
    deadlock::synchronizer_owner(WAITING_ON, linker, &mut code);
    code.extend([W::LocalSet(LOCK_OWNER), W::End, W::End]);

    field(thread, threads::ID, 0, &mut code);
    field(thread, threads::NAME, 0, &mut code);
    code.extend([W::LocalGet(0), W::Call(state)]);
    field(thread, threads::DAEMON, 0, &mut code);
    field(thread, threads::PRIORITY, 0, &mut code);
    code.extend([
        W::LocalGet(LENGTH),
        W::LocalGet(LIMIT),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(FULL_TRACE),
        W::Else,
        W::LocalGet(LIMIT),
        W::ArrayNewDefault(layout.array),
        W::LocalTee(WAITING_ON),
        W::RefCastNonNull(HeapType::Concrete(arrays)),
        W::I32Const(0),
        W::LocalGet(FULL_TRACE),
        W::RefCastNonNull(HeapType::Concrete(arrays)),
        W::I32Const(0),
        W::LocalGet(LIMIT),
        W::ArrayCopy {
            array_type_index_dst: arrays,
            array_type_index_src: arrays,
        },
        W::LocalGet(WAITING_ON),
        W::End,
        W::LocalGet(HELD_MONITORS),
    ]);
    synchronizers(thread, lock, arrays, linker, &mut code)?;
    code.extend([
        W::LocalGet(LOCK_INFO),
        W::LocalGet(LOCK_INFO),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(LOCK_INFO),
        W::Call(lock_name),
        W::End,
        W::LocalGet(LOCK_OWNER),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(-1),
        W::Else,
    ]);
    field(thread, threads::ID, LOCK_OWNER, &mut code);
    code.extend([
        W::End,
        W::LocalGet(LOCK_OWNER),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    field(thread, threads::NAME, LOCK_OWNER, &mut code);
    code.push(W::End);
    for event in [contention::Event::Blocked, contention::Event::Waited] {
        event.count(thread, 0, &mut code);
        code.extend([
            W::LocalGet(0),
            W::Call(linker.thread_contention(contention::Action::Time(event))),
        ]);
    }
    code.extend([W::I32Const(0), W::I32Const(0), W::StructNew(info), W::End]);

    Ok((
        Signature {
            params: vec![Value::Ref(thread), Value::Int, Value::Int],
            result: Some(Value::Ref(info)),
        },
        Body::new(
            [PAYLOAD; 5]
                .into_iter()
                .chain([ValType::I32; 2])
                .chain([PAYLOAD; 5])
                .chain([ValType::I32; 2]),
            code,
        ),
    ))
}

fn synchronizers<R: Read + Seek>(
    thread: u32,
    lock: u32,
    storage: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const OBJECTS: u32 = 10;
    const SNAPSHOT: u32 = 11;
    const VALUE: u32 = 12;
    const INDEX: u32 = 15;
    const COUNT: u32 = 16;

    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let result = linker.classes.load("[Ljava/lang/management/LockInfo;")?;
    code.extend([
        W::LocalGet(1),
        W::I32Const(SYNCHRONIZER_FLAG),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(thread, threads::ID, 0, code);
    code.extend([
        W::ArrayNewFixed {
            array_type_index: objects,
            array_size: 0,
        },
        W::Call(linker.import(Import::OwnedSynchronizers)),
        W::LocalTee(OBJECTS),
        W::RefCastNonNull(HeapType::Concrete(storage)),
        W::ArrayLen,
        W::LocalTee(COUNT),
        W::ArrayNewDefault(result),
        W::LocalSet(SNAPSHOT),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(OBJECTS),
        W::RefCastNonNull(HeapType::Concrete(storage)),
        W::LocalGet(INDEX),
        W::ArrayGet(storage),
        W::LocalSet(VALUE),
        W::LocalGet(SNAPSHOT),
        W::RefCastNonNull(HeapType::Concrete(storage)),
        W::LocalGet(INDEX),
    ]);
    lock_info::describe_synchronizer(VALUE, linker, code)?;
    code.extend([
        W::StructNew(lock),
        W::ArraySet(storage),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(SNAPSHOT),
        W::Else,
        W::ArrayNewFixed {
            array_type_index: result,
            array_size: 0,
        },
        W::End,
    ]);
    Ok(())
}

fn monitors<R: Read + Seek>(
    trace: u32,
    storage: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const LIST_LOCAL: u32 = 10;
    const CURSOR: u32 = 11;
    const OWNER: u32 = 12;
    const LOCK_OBJECT: u32 = 13;
    const ACQUISITION: u32 = 14;
    const HEIGHT: u32 = 15;
    const DEPTH: u32 = 16;
    let array = "[Ljava/lang/management/MonitorInfo;";
    let result = linker.classes.load(array)?;
    let element = linker.builtin_instance(HELD);
    code.extend([
        W::LocalGet(1),
        W::I32Const(MONITOR_FLAG),
        W::I32And,
        W::LocalGet(LIMIT),
        W::I32Eqz,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    let add = new_list(OBJECT, LIST_LOCAL, linker, code)?;
    monitor::first(CURSOR, linker, code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    monitor::held(CURSOR, [OWNER, LOCK_OBJECT, ACQUISITION], linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(OWNER),
        W::RefEq,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ACQUISITION),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    monitor::site(ACQUISITION, HEIGHT, linker, code);
    code.extend([
        W::LocalGet(LENGTH),
        W::LocalGet(HEIGHT),
        W::I32Sub,
        W::LocalTee(DEPTH),
        W::LocalGet(LIMIT),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(LIST_LOCAL),
    ]);
    lock_info::describe(LOCK_OBJECT, linker, code)?;
    code.extend([
        W::LocalGet(DEPTH),
        W::LocalGet(FULL_TRACE),
        W::RefCastNonNull(HeapType::Concrete(trace)),
        W::LocalGet(DEPTH),
        W::ArrayGet(storage),
        W::StructNew(element),
        W::Call(add),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    to_array(LIST_LOCAL, array, linker, code)?;
    code.extend([
        W::Else,
        W::ArrayNewFixed {
            array_type_index: result,
            array_size: 0,
        },
        W::End,
    ]);
    Ok(())
}
