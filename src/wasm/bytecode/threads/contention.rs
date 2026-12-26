//! Count Java monitor contention and waits independently of timing.

use std::io::{Read, Seek};

use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::{archive_runtime::Import, bytecode::Signature};

use super::*;

const NANOS_PER_MILLI: i64 = 1_000_000;
const BLOCKED_COUNT: u32 = STOP_REQUEST + 1;
const WAITED_COUNT: u32 = BLOCKED_COUNT + 3;
const EPOCH: u32 = WAITED_COUNT + 3;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Event {
    Blocked,
    Waited,
}

impl Event {
    fn fields(self) -> (u32, u32, u32) {
        let first = match self {
            Self::Blocked => BLOCKED_COUNT,
            Self::Waited => WAITED_COUNT,
        };
        (first, first + 1, first + 2)
    }

    pub(in crate::wasm::bytecode) fn count(
        self,
        thread: u32,
        local: u32,
        code: &mut Vec<W<'static>>,
    ) {
        field(thread, self.fields().0, local, code);
    }

    pub(in crate::wasm::bytecode) fn start<R: Read + Seek>(
        self,
        thread: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalGet(thread),
            W::Call(linker.thread_contention(Action::Start(self))),
        ]);
    }

    pub(in crate::wasm::bytecode) fn finish<R: Read + Seek>(
        self,
        thread: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalGet(thread),
            W::Call(linker.thread_contention(Action::End(self))),
        ]);
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Globals {
    pub enabled: u32,
    epoch: u32,
}

impl Globals {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            enabled: linker.builtin_global("java/lang/Thread/contentionEnabled", Value::Int),
            epoch: linker.builtin_global("java/lang/Thread/contentionEpoch", Value::Long),
        }
    }

    pub fn set_enabled(self, flag: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(flag),
            W::GlobalGet(self.enabled),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::LocalGet(flag),
            W::If(BlockType::Empty),
            W::GlobalGet(self.epoch),
            W::I64Const(1),
            W::I64Add,
            W::GlobalSet(self.epoch),
            W::End,
            W::LocalGet(flag),
            W::GlobalSet(self.enabled),
            W::End,
        ]);
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Action {
    Start(Event),
    End(Event),
    Time(Event),
}

impl Action {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> (Signature, Body) {
        let thread = linker.classes.load_builtin(Builtin::Thread);
        let globals = linker.thread_contention_globals();
        let clock = linker.import(Import::SystemTime);
        let event = match self {
            Self::Start(event) | Self::End(event) | Self::Time(event) => event,
        };
        let (count, started, total) = event.fields();
        let mut code = Vec::new();
        match self {
            Self::Start(_) => {
                code.extend([W::LocalGet(0), cast(thread)]);
                field(thread, count, 0, &mut code);
                code.extend([W::I64Const(1), W::I64Add, set(thread, count)]);
                code.extend([W::GlobalGet(globals.enabled), W::If(BlockType::Empty)]);
                reset_if_stale(thread, globals, &mut code);
                code.extend([W::LocalGet(0), cast(thread)]);
                sample(clock, &mut code);
                code.extend([set(thread, started), W::End]);
            }
            Self::End(_) => {
                field(thread, started, 0, &mut code);
                code.extend([W::I64Eqz, W::If(BlockType::Empty), W::Return, W::End]);
                reset_if_stale(thread, globals, &mut code);
                code.extend([W::LocalGet(0), cast(thread)]);
                field(thread, total, 0, &mut code);
                sample(clock, &mut code);
                field(thread, started, 0, &mut code);
                code.extend([W::I64Sub, W::I64Add, set(thread, total)]);
                store(thread, 0, started, W::I64Const(0), &mut code);
            }
            Self::Time(_) => {
                code.extend([
                    W::GlobalGet(globals.enabled),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I64Const(-1),
                    W::Return,
                    W::End,
                ]);
                check_epoch(thread, globals, &mut code);
                code.extend([W::I64Const(0), W::Return, W::End]);
                field(thread, total, 0, &mut code);
                field(thread, started, 0, &mut code);
                code.extend([
                    W::I64Eqz,
                    W::If(BlockType::Result(ValType::I64)),
                    W::I64Const(0),
                    W::Else,
                ]);
                sample(clock, &mut code);
                field(thread, started, 0, &mut code);
                code.extend([
                    W::I64Sub,
                    W::End,
                    W::I64Add,
                    W::I64Const(NANOS_PER_MILLI),
                    W::I64DivS,
                ]);
            }
        }
        code.push(W::End);
        (
            Signature {
                params: vec![Value::Ref(thread)],
                result: matches!(self, Self::Time(_)).then_some(Value::Long),
            },
            Body::new([], code),
        )
    }
}

fn reset_if_stale(thread: u32, globals: Globals, code: &mut Vec<W<'static>>) {
    check_epoch(thread, globals, code);
    for event in [Event::Blocked, Event::Waited] {
        store(thread, 0, event.fields().2, W::I64Const(0), code);
    }
    store(thread, 0, EPOCH, W::GlobalGet(globals.epoch), code);
    code.push(W::End);
}

fn check_epoch(thread: u32, globals: Globals, code: &mut Vec<W<'static>>) {
    field(thread, EPOCH, 0, code);
    code.extend([
        W::GlobalGet(globals.epoch),
        W::I64Ne,
        W::If(BlockType::Empty),
    ]);
}

fn sample(clock: u32, code: &mut Vec<W<'static>>) {
    // Keep zero available as the marker for an inactive interval.
    code.extend([W::I32Const(1), W::Call(clock), W::I64Const(1), W::I64Add]);
}
