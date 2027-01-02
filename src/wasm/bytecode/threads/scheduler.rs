//! Cooperative Java scheduling over Wasm continuations in the same GC store.

use std::{
    borrow::Cow,
    io::{Read, Seek},
};

use anyhow::Result;
use wasm_encoder::{
    BlockType, ContType, FieldType, Handle, HeapType, Instruction as W, RefType, StorageType,
    TypeSection, ValType,
};

use crate::wasm::archive_runtime::{
    Import,
    management::{THREAD_CPU_END, THREAD_CPU_PAUSE, THREAD_CPU_RESUME},
};

use super::contention::Event;
use crate::wasm::NATIVE_CONTINUATIONS;
use super::*;
use crate::wasm::bytecode::{Signature, classes::OBJECT, exceptions, monitor};

pub(in crate::wasm::bytecode) const TYPE_COUNT: u32 = 3;
pub(in crate::wasm::bytecode) const PAUSE: u32 = 1;
pub(in crate::wasm::bytecode) const CONT: u32 = u32::MAX - 2;
pub(in crate::wasm::bytecode) const ENTRY: u32 = u32::MAX - 1;
const OWNER: u32 = 0;
const CONTINUATION: u32 = 1;
const NEXT: u32 = 2;
const SHUTDOWN_HOOK: u32 = 3;
// Portable workers use 0 for a fresh call, -1 while inside the root run(),
// and a positive basic-block index while suspended.
pub(in crate::wasm::bytecode) const RESUME_PC: u32 = 4;
pub(in crate::wasm::bytecode) const RECEIVER: u32 = 5;
const MAX_NANOS: i64 = i64::MAX;
const NANOS_PER_MILLI: i64 = 1_000_000;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Globals {
    pub current: u32,
    pub active_entry: Option<u32>,
    pub identifiers: u32,
    pub names: u32,
    pub default_handler: u32,
    head: u32,
    tail: u32,
    wait_prefix: Option<u32>,
    pub tick_active: u32,
    pub(super) foreground: u32,
    pub(super) counts: counts::Counters,
    start_order: Option<u32>,
}

impl Globals {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            active_entry: (!NATIVE_CONTINUATIONS).then(||
                linker.builtin_global("java/lang/Thread/activeEntry", Value::Ref(OBJECT))),
            current: linker.builtin_global("java/lang/Thread/current", Value::Ref(OBJECT)),
            identifiers: linker.builtin_global("java/lang/Thread/identifiers", Value::Long),
            names: linker.builtin_global("java/lang/Thread/names", Value::Int),
            default_handler: linker
                .builtin_global("java/lang/Thread/defaultHandler", Value::Ref(OBJECT)),
            head: linker.builtin_global("java/lang/Thread/head", Value::Ref(OBJECT)),
            tail: linker.builtin_global("java/lang/Thread/tail", Value::Ref(OBJECT)),
            // Older releases can also wake an Object.wait via Thread.stop.
            wait_prefix: (linker.classes.target_release() >= 21)
                .then(|| linker.builtin_global("java/lang/Thread/waitPrefix", Value::Ref(OBJECT))),
            tick_active: linker.builtin_global("java/lang/Thread/tickActive", Value::Int),
            foreground: linker.builtin_global("java/lang/Thread/foreground", Value::Int),
            counts: counts::Counters::new(linker),
            start_order: (linker.classes.target_release() == 8)
                .then(|| linker.builtin_global("java/lang/Thread/startOrder", Value::Long)),
        }
    }

    pub(super) fn clear_wait_prefix(self, code: &mut Vec<W<'static>>) {
        if let Some(prefix) = self.wait_prefix {
            code.extend([W::RefNull(NULL_REF), W::GlobalSet(prefix)]);
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Operation {
    Enqueue,
    Drive,
    CallbackWait,
    BeginShutdown,
    StartHooks,
    StartFinalizer,
    RunFinalizers,
    Worker,
    DeliverStop(stop::Delivery),
    Tick,
    Deadline,
    BlockOnMonitor,
    ParkLock,
    ParkPermit,
    ParkReference,
    Notify,
    TraceSnapshot,
}

impl Operation {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let layout = linker.thread_globals();
        let thread = linker.classes.load_builtin(Builtin::Thread);
        let (params, result, body) = match self {
            Self::Enqueue => (vec![Value::Ref(OBJECT)], None, enqueue(layout)),
            Self::Drive | Self::CallbackWait => (
                vec![],
                None,
                drive(thread, layout, self == Self::CallbackWait, linker),
            ),
            Self::BeginShutdown => unreachable!("shutdown dispatch is emitted after linkage"),
            Self::StartHooks => (vec![], None, shutdown::begin(linker)?),
            Self::StartFinalizer => (vec![], None, super::super::finalization::start(linker)),
            Self::RunFinalizers => (
                vec![],
                None,
                super::super::finalization::run(thread, linker)?,
            ),
            Self::Worker => (vec![], None, worker(thread, layout, linker)?),
            Self::DeliverStop(delivery) => (
                vec![Value::Ref(OBJECT)],
                None,
                stop::deliver(thread, delivery, linker),
            ),
            Self::Tick => (vec![], None, tick(layout, linker)),
            Self::TraceSnapshot => (vec![], None, trace::before_suspend(thread, layout, linker)?),
            Self::Deadline => (
                vec![Value::Long, Value::Int],
                Some(Value::Long),
                deadline(linker),
            ),
            Self::Notify => (
                vec![Value::Ref(OBJECT), Value::Int],
                None,
                notify(thread, layout),
            ),
            Self::ParkLock => (
                vec![Value::Long, Value::Int],
                None,
                park_lock(thread, linker),
            ),
            Self::ParkPermit => (
                vec![Value::Long, Value::Ref(OBJECT), Value::Int],
                None,
                lock_support::park(thread, linker),
            ),
            Self::ParkReference => (
                vec![Value::Ref(OBJECT), Value::Long],
                None,
                park_reference(thread, linker),
            ),
            Self::BlockOnMonitor => {
                let mut code = vec![
                    W::GlobalGet(layout.current),
                    W::LocalSet(1),
                    W::LocalGet(1),
                    super::cast(thread),
                    W::LocalGet(0),
                    super::set(thread, WAIT_TARGET),
                ];
                store(thread, 1, DEADLINE, W::I64Const(0), &mut code);
                code.extend([
                    W::LocalGet(1),
                    super::cast(thread),
                    W::I32Const(WAITING_INITIALIZATION),
                    W::I32Const(BLOCKED),
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::I31),
                    W::Select,
                    super::set(thread, STATE),
                ]);
                code.extend([pause(linker), W::End]);
                (vec![Value::Ref(OBJECT)], None, Body::new([PAYLOAD], code))
            }
        };
        Ok((Signature { params, result }, body))
    }
}

pub(in crate::wasm::bytecode) fn emit_types(types: &mut TypeSection, first: u32) {
    types.ty().function([], []);
    if NATIVE_CONTINUATIONS {
        types.ty().cont(&ContType(first));
    } else {
        // A queued entry is a typed () -> () function until its first call.
        // Keep the same three type slots for relocation and shared images.
        types.ty().function([], []);
    }
    let mut fields = vec![
        FieldType {
            element_type: StorageType::Val(PAYLOAD),
            mutable: false,
        },
        FieldType {
            element_type: StorageType::Val(ValType::Ref(RefType {
                nullable: true,
                heap_type: HeapType::Concrete(first + 1),
            })),
            mutable: true,
        },
        FieldType {
            element_type: StorageType::Val(PAYLOAD),
            mutable: true,
        },
        FieldType {
            element_type: StorageType::Val(ValType::I32),
            mutable: false,
        },
    ];
    if !NATIVE_CONTINUATIONS {
        fields.extend([ValType::I32, PAYLOAD].map(|ty| FieldType {
            element_type: StorageType::Val(ty),
            mutable: true,
        }));
    }
    types.ty().struct_(fields);
}

fn new_entry(code: &mut Vec<W<'static>>) {
    if !NATIVE_CONTINUATIONS {
        code.extend([W::I32Const(0), W::RefNull(NULL_REF)]);
    }
    code.push(W::StructNew(ENTRY));
}

pub(in crate::wasm::bytecode) fn relocate(instruction: W<'static>, base: u32) -> W<'static> {
    fn ty(value: u32, base: u32) -> u32 {
        match value {
            CONT => base + 1,
            ENTRY => base + 2,
            _ => value,
        }
    }
    fn heap(value: HeapType, base: u32) -> HeapType {
        match value {
            HeapType::Concrete(index) => HeapType::Concrete(ty(index, base)),
            _ => value,
        }
    }
    match instruction {
        W::StructNew(index) => W::StructNew(ty(index, base)),
        W::StructGet {
            struct_type_index,
            field_index,
        } => W::StructGet {
            struct_type_index: ty(struct_type_index, base),
            field_index,
        },
        W::StructSet {
            struct_type_index,
            field_index,
        } => W::StructSet {
            struct_type_index: ty(struct_type_index, base),
            field_index,
        },
        // Without a saved stack the entry runs to completion. Blocking calls
        // recursively service the queue through CallbackWait, as for host calls.
        W::ContNew(CONT) if !NATIVE_CONTINUATIONS => W::Nop,
        W::Resume {
            cont_type_index: CONT,
            ..
        } if !NATIVE_CONTINUATIONS => W::CallRef(base + 1),
        W::ContNew(index) => W::ContNew(ty(index, base)),
        W::Resume {
            cont_type_index,
            resume_table,
        } => W::Resume {
            cont_type_index: ty(cont_type_index, base),
            resume_table,
        },
        W::Block(BlockType::Result(ValType::Ref(reference))) => {
            W::Block(BlockType::Result(ValType::Ref(RefType {
                heap_type: heap(reference.heap_type, base),
                ..reference
            })))
        }
        W::RefCastNonNull(index) => W::RefCastNonNull(heap(index, base)),
        W::RefNull(index) => W::RefNull(heap(index, base)),
        instruction => instruction,
    }
}

pub(in crate::wasm::bytecode) fn relocate_local(local: ValType, base: u32) -> ValType {
    match local {
        ValType::Ref(reference) if reference.heap_type == HeapType::Concrete(CONT) => {
            ValType::Ref(RefType {
                heap_type: HeapType::Concrete(base + 1),
                ..reference
            })
        }
        _ => local,
    }
}

pub(in crate::wasm::bytecode) fn spawn<R: Read + Seek>(
    thread_local: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    spawn_thread(thread_local, entry, false, linker, code);
}

pub(in crate::wasm::bytecode) fn first_group_member<R: Read + Seek>(
    linker: &mut Linker<R>,
    node: u32,
    code: &mut Vec<W<'static>>,
) {
    linker.thread_op(Operation::Tick);
    code.extend([
        W::GlobalGet(linker.thread_globals().head),
        W::LocalSet(node),
    ]);
}

pub(in crate::wasm::bytecode) fn next_group_member(
    node: u32,
    candidate: u32,
    code: &mut Vec<W<'static>>,
) {
    field(ENTRY, OWNER, node, code);
    code.push(W::LocalSet(candidate));
    field(ENTRY, NEXT, node, code);
    code.push(W::LocalSet(node));
}

pub(super) fn spawn_hook<R: Read + Seek>(
    thread_local: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    spawn_thread(thread_local, entry, true, linker, code);
}

fn spawn_thread<R: Read + Seek>(
    thread_local: u32,
    entry: u32,
    hook: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let thread = linker.classes.load_builtin(Builtin::Thread);
    let globals = linker.thread_globals();
    let foreground = globals.foreground;
    if let Some(order) = globals.start_order {
        code.extend([
            W::GlobalGet(order),
            W::I64Const(1),
            W::I64Add,
            W::GlobalSet(order),
        ]);
        store(thread, thread_local, START_ORDER, W::GlobalGet(order), code);
    }
    if hook {
        let running = linker.shutdown_globals().running;
        code.extend([
            W::GlobalGet(running),
            W::I32Const(1),
            W::I32Add,
            W::GlobalSet(running),
        ]);
    }
    code.extend([
        W::LocalGet(thread_local),
        W::RefFunc(entry),
        W::ContNew(CONT),
        W::RefNull(NULL_REF),
        W::I32Const(i32::from(hook)),
    ]);
    new_entry(code);
    code.push(W::Call(linker.thread_op(Operation::Enqueue)));
    globals.counts.changed(thread_local, true, linker, code);
    field(thread, DAEMON, thread_local, code);
    code.extend([
        W::I32Eqz,
        W::GlobalGet(foreground),
        W::I32Add,
        W::GlobalSet(foreground),
    ]);
}

fn enqueue(globals: Globals) -> Body {
    let mut code = vec![
        W::GlobalGet(globals.tail),
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::GlobalSet(globals.head),
        W::GlobalGet(globals.tick_active),
        W::I32Const(1),
        W::I32Or,
        W::GlobalSet(globals.tick_active),
        W::Else,
    ];
    store(ENTRY, 1, NEXT, W::LocalGet(0), &mut code);
    code.extend([W::End, W::LocalGet(0), W::GlobalSet(globals.tail), W::End]);
    Body::new([PAYLOAD], code)
}

fn tick<R: Read + Seek>(globals: Globals, linker: &mut Linker<R>) -> Body {
    let current = W::GlobalGet(globals.current);
    let mut code = vec![
        current.clone(),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ];
    stop::poll(current.clone(), stop::Delivery::Runnable, linker, &mut code);
    if let (Some(poll), Some(countdown)) = (linker.signal_poll(), linker.signal_countdown) {
        // Amortize host transitions on tight loops. Drive still polls at
        // every scheduling turn, including before parking a sleeping guest.
        code.extend([
            W::GlobalGet(countdown),
            W::If(BlockType::Empty),
            W::GlobalGet(countdown),
            W::I32Const(1),
            W::I32Sub,
            W::GlobalSet(countdown),
            W::Else,
            W::I32Const(255),
            W::GlobalSet(countdown),
            W::Call(poll),
            W::End,
        ]);
    }
    code.extend([
        W::GlobalGet(globals.head),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        pause(linker),
    ]);
    stop::poll(current, stop::Delivery::Runnable, linker, &mut code);
    code.push(W::End);
    Body::new([], code)
}

pub(in crate::wasm::bytecode) fn pause<R: Read + Seek>(linker: &mut Linker<R>) -> W<'static> {
    if !NATIVE_CONTINUATIONS
        || linker.classes.shared_builtin_state()
        || linker.servlet_deployment().is_some()
    {
        W::Call(linker.thread_op(Operation::CallbackWait))
    } else {
        W::Suspend(PAUSE)
    }
}

fn drive<R: Read + Seek>(
    thread: u32,
    globals: Globals,
    callback: bool,
    linker: &mut Linker<R>,
) -> Body {
    let (node, prev, running, now, earliest, deadline, saved, next, mode) =
        (0, 1, 2, 3, 4, 5, 6, 7, 8);
    let shutdown = linker.shutdown_globals();
    // A callback has a live host frame. Keep its place in the queue with
    // a null continuation, and return to Rust when that entry becomes ready.
    let waiter = 9;
    let previous_flag = 10;
    let callback_flag = callback.then(|| linker.thread_callback_flag());
    // A blocking callback can drive the application queue from a different
    // Wasm image, even if that image never queries ThreadMXBean itself.
    // Non-callback yields suspend and return before the first accounting call.
    let clock = if callback {
        Some(linker.import(Import::ThreadCpuSchedule))
    } else {
        linker.thread_cpu_schedule()
    };
    let account = |phase, code: &mut Vec<W<'static>>| {
        if let Some(clock) = clock {
            code.push(W::I32Const(phase));
            field(thread, ID, running, code);
            code.push(W::Call(clock));
        }
    };
    let mut code = Vec::new();
    if let Some(flag) = callback_flag {
        if NATIVE_CONTINUATIONS {
            code.extend([
                W::GlobalGet(flag),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Suspend(PAUSE),
                W::Return,
                W::End,
            ]);
        } else {
            code.extend([W::GlobalGet(flag), W::LocalSet(previous_flag)]);
        }
        code.extend([
            W::I32Const(0),
            W::GlobalSet(flag),
            W::GlobalGet(globals.current),
            W::LocalTee(running),
            W::RefNull(HeapType::Concrete(CONT)),
            W::RefNull(NULL_REF),
            W::I32Const(0),
        ]);
        new_entry(&mut code);
        code.extend([
            W::LocalTee(waiter),
            W::Call(linker.thread_op(Operation::Enqueue)),
        ]);
        account(THREAD_CPU_PAUSE, &mut code);
    }
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    if !callback {
        let begin_shutdown = linker.thread_op(Operation::BeginShutdown);
        code.extend([
            W::GlobalGet(shutdown.phase),
            W::I32Const(shutdown::SHUTTING_DOWN),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::GlobalGet(globals.foreground),
            W::I32Eqz,
            W::GlobalGet(shutdown.phase),
            W::I32Const(shutdown::REQUESTED),
            W::I32Eq,
            W::I32Or,
            W::If(BlockType::Empty),
            W::I32Const(shutdown::SHUTTING_DOWN),
            W::GlobalSet(shutdown.phase),
            W::Call(begin_shutdown),
            W::End,
            W::End,
            W::GlobalGet(shutdown.phase),
            W::I32Const(shutdown::SHUTTING_DOWN),
            W::I32Eq,
            W::GlobalGet(shutdown.running),
            W::I32Eqz,
            W::I32And,
            W::BrIf(1),
        ]);
    }
    if !callback && let Some(poll) = linker.signal_poll() {
        code.push(W::Call(poll));
    }
    code.extend([
        W::I32Const(1),
        W::Call(linker.import(Import::SystemTime)),
        W::LocalSet(now),
        W::I64Const(MAX_NANOS),
        W::LocalSet(earliest),
        W::GlobalGet(globals.head),
        W::LocalSet(node),
    ]);
    // Keep the queue intact for notify, thread inspection and nested callbacks.
    // Resume the search after the last consecutive indefinite Object.wait.
    if let Some(prefix) = globals.wait_prefix {
        code.extend([
            W::GlobalGet(prefix),
            W::LocalTee(prev),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        field(ENTRY, NEXT, prev, &mut code);
        code.extend([W::LocalSet(node), W::End]);
    } else {
        code.extend([W::RefNull(NULL_REF), W::LocalSet(prev)]);
    }
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(node),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    if callback {
        // A further callback must not resume an outer Rust activation.
        field(ENTRY, CONTINUATION, node, &mut code);
        code.extend([
            W::RefIsNull,
            W::LocalGet(node),
            W::LocalGet(waiter),
            W::RefEq,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(node),
            W::LocalSet(prev),
        ]);
        field(ENTRY, NEXT, node, &mut code);
        code.extend([W::LocalSet(node), W::Br(1), W::End]);
    }
    field(ENTRY, OWNER, node, &mut code);
    code.push(W::LocalSet(running));
    field(thread, STATE, running, &mut code);
    code.extend([
        W::LocalTee(mode),
        W::I32Const(RUNNABLE),
        W::I32Eq,
        W::BrIf(1),
    ]);
    if stop::legacy(linker) {
        stop::wake(thread, running, mode, &mut code);
    }
    field(thread, DEADLINE, running, &mut code);
    code.extend([
        W::LocalTee(deadline),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::Else,
        W::LocalGet(deadline),
        W::LocalGet(now),
        W::I64LeS,
        W::BrIf(2),
        W::LocalGet(deadline),
        W::LocalGet(earliest),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::LocalGet(deadline),
        W::LocalSet(earliest),
        W::End,
        W::End,
        W::LocalGet(mode),
        W::I32Const(WAITING_FINALIZER),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::GlobalGet(linker.finalizer_owner()),
        W::Call(linker.import(Import::FinalizerPoll)),
        W::LocalTee(next),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    store(thread, running, WAIT_TARGET, W::LocalGet(next), &mut code);
    code.extend([
        W::Br(3),
        W::End,
        W::End,
        W::LocalGet(mode),
        W::I32Const(BLOCKED),
        W::I32Eq,
        W::LocalGet(mode),
        W::I32Const(WAITING_INITIALIZATION),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    field(thread, WAIT_TARGET, running, &mut code);
    code.extend([
        W::Call(linker.monitor(monitor::Operation::Free)),
        W::BrIf(2),
        W::Else,
    ]);
    field(thread, INTERRUPTED, running, &mut code);
    code.extend([
        W::LocalGet(mode),
        W::I32Const(PARKED_UNINTERRUPTIBLY),
        W::I32Ne,
        W::I32And,
        W::LocalGet(mode),
        W::I32Const(WAITING_FINALIZER),
        W::I32Ne,
        W::I32And,
        W::BrIf(2),
        W::End,
        W::LocalGet(mode),
        W::I32Const(WAITING_REFERENCE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    field(thread, WAIT_TARGET, running, &mut code);
    code.extend([
        W::Call(linker.reference(super::super::references::Helper::Ready)),
        W::BrIf(2),
        W::End,
        W::LocalGet(mode),
        W::I32Const(JOINING),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    field(thread, WAIT_TARGET, running, &mut code);
    code.push(W::LocalSet(next));
    alive(thread, next, &mut code);
    code.extend([
        W::I32Eqz,
        W::BrIf(2),
        W::End,
    ]);
    // Only notify and interrupt can wake these entries. Timed waits and
    // interruptible lock parks (null WAIT_TARGET) still need a fresh check.
    if let Some(prefix) = globals.wait_prefix {
        code.extend([
            W::LocalGet(mode),
            W::I32Const(WAITING),
            W::I32Eq,
            W::LocalGet(deadline),
            W::I64Eqz,
            W::I32And,
            W::LocalGet(prev),
            W::GlobalGet(prefix),
            W::RefEq,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        field(thread, WAIT_TARGET, running, &mut code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(node),
            W::GlobalSet(prefix),
            W::End,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(node),
        W::LocalSet(prev),
    ]);
    field(ENTRY, NEXT, node, &mut code);
    code.extend([W::LocalSet(node), W::Br(0), W::End, W::End]);

    code.extend([
        W::LocalGet(node),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(earliest),
        W::LocalGet(now),
        W::I64Sub,
    ]);
    if !callback && linker.signal_poll().is_some() {
        code.push(W::Call(linker.signal_host(crate::wasm::signals::Host::LimitWait)));
    }
    code.extend([
        W::Call(linker.import(Import::ThreadPark)),
        W::Br(1),
        W::End,
    ]);
    field(ENTRY, NEXT, node, &mut code);
    code.extend([
        W::LocalSet(next),
        W::LocalGet(prev),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(next),
        W::GlobalSet(globals.head),
        W::LocalGet(next),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(globals.tick_active),
        W::I32Const(!1), // Clear the run queue bit only (stop and signal polling survive).
        W::I32And,
        W::GlobalSet(globals.tick_active),
        W::End,
        W::Else,
    ]);
    store(ENTRY, prev, NEXT, W::LocalGet(next), &mut code);
    code.extend([
        W::End,
        W::LocalGet(next),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(prev),
        W::GlobalSet(globals.tail),
        W::End,
        W::LocalGet(running),
        W::GlobalSet(globals.current),
    ]);
    store(thread, running, STATE, W::I32Const(RUNNABLE), &mut code);
    code.extend([
        W::LocalGet(mode),
        W::I32Const(WAITING_FINALIZER),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    store(
        thread,
        running,
        WAIT_TARGET,
        W::RefNull(NULL_REF),
        &mut code,
    );
    code.push(W::End);
    store(thread, running, DEADLINE, W::I64Const(0), &mut code);
    account(THREAD_CPU_RESUME, &mut code);
    if let Some(flag) = callback_flag {
        code.extend([
            W::LocalGet(node),
            W::LocalGet(waiter),
            W::RefEq,
            W::If(BlockType::Empty),
            if NATIVE_CONTINUATIONS {
                W::I32Const(1)
            } else {
                W::LocalGet(previous_flag)
            },
            W::GlobalSet(flag),
            W::Return,
            W::End,
        ]);
    }
    // A callback can recursively drive other workers. Restore the outer entry
    // before inspecting the result of the inner worker.
    let previous_entry = if callback { 11 } else { 9 };
    if let Some(active) = globals.active_entry {
        code.extend([
            W::GlobalGet(active),
            W::LocalSet(previous_entry),
            W::LocalGet(node),
            W::GlobalSet(active),
        ]);
    }
    let continuation = ValType::Ref(RefType {
        nullable: true,
        heap_type: HeapType::Concrete(CONT),
    });
    code.push(W::Block(BlockType::Result(ValType::Ref(RefType {
        nullable: false,
        heap_type: HeapType::Concrete(CONT),
    }))));
    field(ENTRY, CONTINUATION, node, &mut code);
    code.extend([
        W::RefAsNonNull,
        W::Resume {
            cont_type_index: CONT,
            resume_table: Cow::Borrowed(&[Handle::OnLabel {
                tag: PAUSE,
                label: 0,
            }]),
        },
    ]);
    if let Some(active) = globals.active_entry {
        code.extend([W::LocalGet(previous_entry), W::GlobalSet(active)]);
        field(ENTRY, RESUME_PC, node, &mut code);
        code.extend([W::I32Const(0), W::I32GtS, W::If(BlockType::Empty)]);
        // Reuse the normal suspension path, retaining the worker function.
        field(ENTRY, CONTINUATION, node, &mut code);
        code.extend([W::RefAsNonNull, W::Br(1), W::End]);
    }
    account(THREAD_CPU_END, &mut code);
    store(thread, running, STATE, W::I32Const(TERMINATED), &mut code);
    if linker.classes.target_release() <= 11 {
        store(thread, running, INTERRUPTED, W::I32Const(0), &mut code);
    }
    store(thread, running, TARGET, W::RefNull(NULL_REF), &mut code);
    store(thread, running, PARK_PERMIT, W::I32Const(0), &mut code);
    stop::clear_blocker(thread, running, linker, &mut code);
    store(
        thread,
        running,
        STACK_TRACE,
        W::RefNull(NULL_REF),
        &mut code,
    );
    if linker.classes.target_release() < 21 {
        store(thread, running, GROUP, W::RefNull(NULL_REF), &mut code);
    }
    store(
        thread,
        running,
        THREAD_LOCALS,
        W::RefNull(NULL_REF),
        &mut code,
    );
    store(
        thread,
        running,
        INHERITABLE_LOCALS,
        W::RefNull(NULL_REF),
        &mut code,
    );
    store(
        thread,
        running,
        SCOPED_BINDINGS,
        W::RefNull(NULL_REF),
        &mut code,
    );
    store(thread, running, SCOPED_CACHE, W::RefNull(NULL_REF), &mut code);
    store(thread, running, SUBJECT, W::RefNull(NULL_REF), &mut code);
    store(thread, running, SCOPES, W::RefNull(NULL_REF), &mut code);
    store(thread, running, HANDLER, W::RefNull(NULL_REF), &mut code);
    // Virtual thread joins observe TERMINATED directly. Unlike platform
    // threads, they do not notify waiters on the Thread object's monitor.
    if linker.classes.target_release() >= 21 {
        builder::is_virtual(running, linker, &mut code);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(running),
        W::I32Const(1),
        W::Call(linker.thread_op(Operation::Notify)),
    ]);
    if linker.classes.target_release() >= 21 {
        code.push(W::End);
    }
    field(ENTRY, SHUTDOWN_HOOK, node, &mut code);
    code.extend([
        W::If(BlockType::Empty),
        W::GlobalGet(shutdown.running),
        W::I32Const(1),
        W::I32Sub,
        W::GlobalSet(shutdown.running),
        W::End,
    ]);
    globals.counts.changed(running, false, linker, &mut code);
    field(thread, DAEMON, running, &mut code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::GlobalGet(globals.foreground),
        W::I32Const(1),
        W::I32Sub,
        W::GlobalSet(globals.foreground),
        W::End,
        W::Br(1),
        W::End,
        W::LocalSet(saved),
    ]);
    account(THREAD_CPU_PAUSE, &mut code);
    // Exit callers stay suspended without unwinding their Java frames.
    code.extend([
        W::GlobalGet(shutdown.exit_pause),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::GlobalSet(shutdown.exit_pause),
        W::RefNull(HeapType::Concrete(CONT)),
        W::LocalSet(saved),
        W::Br(1),
        W::End,
    ]);
    store(ENTRY, node, CONTINUATION, W::LocalGet(saved), &mut code);
    store(ENTRY, node, NEXT, W::RefNull(NULL_REF), &mut code);
    code.extend([
        W::LocalGet(node),
        W::Call(linker.thread_op(Operation::Enqueue)),
        W::Br(0),
        W::End,
        W::End,
        W::RefNull(NULL_REF),
        W::GlobalSet(globals.current),
        W::RefNull(NULL_REF),
        W::GlobalSet(globals.head),
        W::GlobalGet(globals.tick_active),
        W::I32Const(!1), // Clear the run queue bit only (stop and signal polling survive).
        W::I32And,
        W::GlobalSet(globals.tick_active),
        W::RefNull(NULL_REF),
        W::GlobalSet(globals.tail),
    ]);
    globals.clear_wait_prefix(&mut code);
    code.push(W::End);
    Body::new(
        [
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            continuation,
            PAYLOAD,
            ValType::I32,
        ]
        .into_iter()
        .chain(callback.then_some(PAYLOAD))
        .chain((callback && !NATIVE_CONTINUATIONS).then_some(ValType::I32))
        .chain(globals.active_entry.map(|_| PAYLOAD)),
        code,
    )
}

fn worker<R: Read + Seek>(thread: u32, globals: Globals, linker: &mut Linker<R>) -> Result<Body> {
    let mut code = Vec::new();
    let target = virtual_call(Builtin::Thread, "run", "()V", linker)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(&mut code);
    code.extend([W::GlobalGet(globals.current), W::LocalSet(1)]);
    stop::worker_entry(thread, 1, linker, &mut code);
    if linker.classes.target_release() >= 21 {
        builder::is_virtual(1, linker, &mut code);
        code.push(W::If(BlockType::Empty));
        run_task(thread, 1, 2, linker, &mut code)?;
        code.extend([W::Br(3), W::End]);
    }
    code.extend([W::LocalGet(1), W::Call(target), W::Br(2)]);
    exceptions::close_catch(&mut code);
    code.extend([
        W::LocalSet(0),
        W::GlobalGet(globals.current),
        W::LocalSet(1),
    ]);
    dispatch_uncaught(0, 1, 2, linker, &mut code)?;
    code.push(W::End);
    if let Some(active) = globals.active_entry {
        code.extend([W::GlobalGet(active), W::LocalSet(2)]);
        field(ENTRY, RESUME_PC, 2, &mut code);
        code.extend([W::I32Const(0), W::I32GtS, W::If(BlockType::Empty), W::Return, W::End]);
    }
    // Join leaked children on the owner's continuation before publishing termination.
    if linker.classes.target_release() >= 21 {
        field(thread, SCOPES, 1, &mut code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Call(linker.drain_task_scopes()),
            W::Drop,
            W::End,
        ]);
    }
    code.push(W::End);
    Ok(Body::new([PAYLOAD; 3], code))
}

fn deadline<R: Read + Seek>(linker: &mut Linker<R>) -> Body {
    let mut code = vec![
        W::LocalGet(0),
        W::I64Const(0),
        W::I64LtS,
        W::LocalGet(1),
        W::I32Const(NANOS_PER_MILLI as i32),
        W::I32GeU,
        W::I32Or,
        W::If(BlockType::Empty),
    ];
    throw(Builtin::IllegalArgumentException, linker, &mut code);
    code.extend([
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::I64ExtendI32U,
        W::I64Or,
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::I64Const(0),
        W::Return,
        W::End,
        W::I32Const(1),
        W::Call(linker.import(Import::SystemTime)),
        W::LocalSet(2),
        W::I64Const(MAX_NANOS),
        W::LocalGet(2),
        W::I64Sub,
        W::LocalGet(1),
        W::I64ExtendI32U,
        W::I64Sub,
        W::I64Const(NANOS_PER_MILLI),
        W::I64DivS,
        W::LocalGet(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::I64Const(MAX_NANOS),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::I64Const(NANOS_PER_MILLI),
        W::I64Mul,
        W::LocalGet(1),
        W::I64ExtendI32U,
        W::I64Add,
        W::LocalGet(2),
        W::I64Add,
        W::End,
    ]);
    Body::new([ValType::I64], code)
}

pub(super) fn join<R: Read + Seek>(
    thread: u32,
    args: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let timeout = u32::from(args) + 1;
    let current = timeout + 1;
    code.extend([
        if args == 0 {
            W::I64Const(0)
        } else {
            W::LocalGet(1)
        },
        if args == 2 {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.thread_op(Operation::Deadline)),
        W::LocalSet(timeout),
    ]);
    alive(thread, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty), W::Return, W::End]);
    join_until(thread, timeout, current, linker, code);
    vec![ValType::I64, PAYLOAD]
}

fn join_until<R: Read + Seek>(
    thread: u32,
    timeout: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    active_thread(current, linker, code);
    interrupt(thread, current, linker, code);
    store(thread, current, WAIT_TARGET, W::LocalGet(0), code);
    store(thread, current, DEADLINE, W::LocalGet(timeout), code);
    store(thread, current, STATE, W::I32Const(JOINING), code);
    Event::Waited.start(current, linker, code);
    code.push(pause(linker));
    Event::Waited.finish(current, linker, code);
    stop::poll(W::LocalGet(current), stop::Delivery::Blocking, linker, code);
    interrupt(thread, current, linker, code);
}

pub(super) fn sleep<R: Read + Seek>(
    thread: u32,
    nanos: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let timeout = 1 + u32::from(nanos);
    let current = timeout + 1;
    code.extend([
        W::LocalGet(0),
        if nanos {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.thread_op(Operation::Deadline)),
        W::LocalSet(timeout),
    ]);
    sleep_until(thread, timeout, current, linker, code);
    vec![ValType::I64, PAYLOAD]
}

fn sleep_until<R: Read + Seek>(
    thread: u32,
    timeout: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let owner = linker.current_thread();
    code.extend([W::Call(owner), W::LocalSet(current)]);
    interrupt(thread, current, linker, code);
    Event::Waited.start(current, linker, code);
    let globals = linker.thread_globals();
    code.extend([
        W::GlobalGet(globals.current),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(timeout),
        W::I64Eqz,
        W::If(BlockType::Empty),
    ]);
    Event::Waited.finish(current, linker, code);
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(timeout),
        W::I32Const(1),
        W::Call(linker.import(Import::SystemTime)),
        W::I64Sub,
        W::Call(linker.import(Import::ThreadPark)),
    ]);
    Event::Waited.finish(current, linker, code);
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(timeout),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::Call(linker.thread_op(Operation::Tick)),
    ]);
    Event::Waited.finish(current, linker, code);
    code.extend([W::Return, W::End]);
    store(thread, current, DEADLINE, W::LocalGet(timeout), code);
    store(thread, current, STATE, W::I32Const(SLEEPING), code);
    code.push(pause(linker));
    Event::Waited.finish(current, linker, code);
    stop::poll(W::LocalGet(current), stop::Delivery::Blocking, linker, code);
    interrupt(thread, current, linker, code);
}

pub(super) fn duration<R: Read + Seek>(
    thread: u32,
    join: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let argument = u32::from(join);
    let (timeout, current) = (argument + 1, argument + 2);
    let unit = Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::TimeUnit);
    let nanos = linker.object_constant(unit, "NANOSECONDS");
    code.extend([
        W::Call(linker.initialize(nanos.owner)),
        W::GlobalGet(nanos.index),
        W::LocalGet(argument),
        W::Call(virtual_call(
            unit,
            "convert",
            "(Ljava/time/Duration;)J",
            linker,
        )?),
        W::LocalSet(timeout),
    ]);
    if join {
        field(thread, STATE, 0, code);
        code.extend([W::I32Const(NEW), W::I32Eq, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalThreadStateException),
            W::Call(concat::word("Thread not started", linker)),
            code,
        );
        code.push(W::End);
        field(thread, STATE, 0, code);
        code.extend([
            W::I32Const(TERMINATED),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(timeout),
            W::I64Const(0),
            W::I64LeS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    } else {
        code.extend([
            W::LocalGet(timeout),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(timeout),
        W::I64Const(NANOS_PER_MILLI),
        W::I64DivU,
    ]);
    if join {
        builder::is_virtual(0, linker, code);
        code.extend([
            W::If(BlockType::Result(ValType::I64)),
            W::I64Const(0),
            W::Else,
            W::LocalGet(timeout),
            W::I64Const(NANOS_PER_MILLI),
            W::I64RemU,
            W::I64Eqz,
            W::I32Eqz,
            W::I64ExtendI32U,
            W::End,
            W::I64Add,
        ]);
        builder::is_virtual(0, linker, code);
        code.extend([W::If(BlockType::Result(ValType::I32))]);
    }
    code.extend([
        W::LocalGet(timeout),
        W::I64Const(NANOS_PER_MILLI),
        W::I64RemU,
        W::I32WrapI64,
    ]);
    if join {
        code.extend([W::Else, W::I32Const(0), W::End]);
    }
    code.extend([
        W::Call(linker.thread_op(Operation::Deadline)),
        W::LocalSet(timeout),
    ]);
    if join {
        join_until(thread, timeout, current, linker, code);
        field(thread, STATE, 0, code);
        code.extend([W::I32Const(TERMINATED), W::I32Eq]);
    } else {
        sleep_until(thread, timeout, current, linker, code);
    }
    Ok(vec![ValType::I64, PAYLOAD])
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum ObjectMonitor {
    Wait(u8),
    Notify(bool),
}

impl ObjectMonitor {
    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Some(match (name, descriptor) {
            ("wait", "()V") => Self::Wait(0),
            ("wait", "(J)V") => Self::Wait(1),
            ("wait", "(JI)V") => Self::Wait(2),
            ("notify", "()V") => Self::Notify(false),
            ("notifyAll", "()V") => Self::Notify(true),
            _ => return None,
        })
    }

    pub fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Wait(args) => object_wait(args, linker, &mut code),
            Self::Notify(all) => {
                check_monitor(linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(i32::from(all)),
                    W::Call(linker.thread_op(Operation::Notify)),
                ]);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn object_wait<R: Read + Seek>(
    args: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let thread = linker.classes.load_builtin(Builtin::Thread);
    let timeout = u32::from(args) + 1;
    let (current, depth, acquired) = (timeout + 1, timeout + 2, timeout + 3);
    code.extend([
        if args == 0 {
            W::I64Const(0)
        } else {
            W::LocalGet(1)
        },
        if args == 2 {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.thread_op(Operation::Deadline)),
        W::LocalSet(timeout),
    ]);
    check_monitor(linker, code);
    active_thread(current, linker, code);
    interrupt(thread, current, linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.monitor(monitor::Operation::Tracking(monitor::TraceAction::Save))),
        W::LocalSet(acquired),
        W::LocalGet(0),
        W::Call(linker.monitor(monitor::Operation::Release)),
        W::LocalSet(depth),
    ]);
    store(thread, current, WAIT_TARGET, W::LocalGet(0), code);
    store(thread, current, DEADLINE, W::LocalGet(timeout), code);
    store(thread, current, WAIT_INTERRUPTED, W::I32Const(0), code);
    store(thread, current, STATE, W::I32Const(WAITING), code);
    Event::Waited.start(current, linker, code);
    code.extend([
        pause(linker),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.monitor(monitor::Operation::Enter)),
        W::LocalGet(depth),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(depth),
        W::BrIf(0),
        W::End,
        W::LocalGet(acquired),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(acquired),
        W::Call(linker.monitor(monitor::Operation::Tracking(monitor::TraceAction::Restore))),
        W::End,
    ]);
    Event::Waited.finish(current, linker, code);
    stop::poll(W::LocalGet(current), stop::Delivery::Blocking, linker, code);
    field(thread, WAIT_INTERRUPTED, current, code);
    code.push(W::If(BlockType::Empty));
    interrupt(thread, current, linker, code);
    code.push(W::End);
    vec![ValType::I64, PAYLOAD, ValType::I32, PAYLOAD]
}

fn park_lock<R: Read + Seek>(thread: u32, linker: &mut Linker<R>) -> Body {
    const CURRENT: u32 = 2;
    let mut code = Vec::new();
    active_thread(CURRENT, linker, &mut code);
    store(
        thread,
        CURRENT,
        WAIT_TARGET,
        W::RefNull(NULL_REF),
        &mut code,
    );
    store(thread, CURRENT, DEADLINE, W::LocalGet(0), &mut code);
    code.extend([
        W::LocalGet(CURRENT),
        cast(thread),
        W::I32Const(WAITING),
        W::I32Const(PARKED_UNINTERRUPTIBLY),
        W::LocalGet(1),
        W::Select,
        set(thread, STATE),
    ]);
    Event::Waited.start(CURRENT, linker, &mut code);
    code.push(pause(linker));
    Event::Waited.finish(CURRENT, linker, &mut code);
    code.push(W::End);
    Body::new([PAYLOAD], code)
}

fn park_reference<R: Read + Seek>(thread: u32, linker: &mut Linker<R>) -> Body {
    const CURRENT: u32 = 2;
    let mut code = vec![W::Call(linker.current_thread()), W::LocalSet(CURRENT)];
    interrupt(thread, CURRENT, linker, &mut code);
    code.extend([
        W::GlobalGet(linker.thread_globals().current),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I64Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::UnsupportedOperationException, linker, &mut code);
    code.push(W::End);
    Event::Waited.start(CURRENT, linker, &mut code);
    code.extend([
        W::LocalGet(1),
        W::I32Const(1),
        W::Call(linker.import(Import::SystemTime)),
        W::I64Sub,
        W::Call(linker.import(Import::ThreadPark)),
    ]);
    Event::Waited.finish(CURRENT, linker, &mut code);
    code.extend([W::Return, W::End]);
    store(thread, CURRENT, WAIT_TARGET, W::LocalGet(0), &mut code);
    store(thread, CURRENT, DEADLINE, W::LocalGet(1), &mut code);
    store(
        thread,
        CURRENT,
        STATE,
        W::I32Const(WAITING_REFERENCE),
        &mut code,
    );
    Event::Waited.start(CURRENT, linker, &mut code);
    code.push(pause(linker));
    Event::Waited.finish(CURRENT, linker, &mut code);
    stop::poll(
        W::LocalGet(CURRENT),
        stop::Delivery::Blocking,
        linker,
        &mut code,
    );
    interrupt(thread, CURRENT, linker, &mut code);
    code.push(W::End);
    Body::new([PAYLOAD], code)
}

fn check_monitor<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        W::Call(linker.monitor(monitor::Operation::Holds)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalMonitorStateException, linker, code);
    code.push(W::End);
}

fn notify(thread: u32, globals: Globals) -> Body {
    let (node, waiter) = (2, 3);
    let mut code = vec![
        W::GlobalGet(globals.head),
        W::LocalSet(node),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(node),
        W::RefIsNull,
        W::BrIf(1),
    ];
    field(ENTRY, OWNER, node, &mut code);
    code.push(W::LocalSet(waiter));
    field(thread, STATE, waiter, &mut code);
    code.extend([W::I32Const(WAITING), W::I32Eq, W::If(BlockType::Empty)]);
    field(thread, WAIT_TARGET, waiter, &mut code);
    code.extend([W::LocalGet(0), W::RefEq, W::If(BlockType::Empty)]);
    // A notified waiter leaves the wait set but cannot proceed until it
    // reacquires the monitor. Keep WAIT_TARGET visible to ThreadMXBean.
    store(thread, waiter, DEADLINE, W::I64Const(0), &mut code);
    store(thread, waiter, STATE, W::I32Const(BLOCKED), &mut code);
    globals.clear_wait_prefix(&mut code);
    code.extend([W::LocalGet(1), W::I32Eqz, W::BrIf(3), W::End, W::End]);
    field(ENTRY, NEXT, node, &mut code);
    code.extend([W::LocalSet(node), W::Br(0), W::End, W::End, W::End]);
    Body::new([PAYLOAD; 2], code)
}

fn active_thread<R: Read + Seek>(current: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let globals = linker.thread_globals();
    code.extend([
        W::GlobalGet(globals.current),
        W::LocalTee(current),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::UnsupportedOperationException, linker, code);
    code.push(W::End);
}

fn interrupt<R: Read + Seek>(
    thread: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    field(thread, INTERRUPTED, current, code);
    code.push(W::If(BlockType::Empty));
    store(thread, current, INTERRUPTED, W::I32Const(0), code);
    throw(Builtin::InterruptedException, linker, code);
    code.push(W::End);
}
