//! CountedCompleter propagation over a parent chain. Only the root becomes
//! done on normal propagation. Explicit completion also marks the child done.

use super::super::future_task::TASK as FUTURE;
use super::fork_task::{initialize, protected};
use super::*;
use crate::java::classfile::{ABSTRACT, FINAL};
use crate::wasm::bytecode::link::NULL_REF;

const TASK: Builtin = builtin(ForkTask);
const OWNER: Builtin = builtin(CountedCompleter);
const DELEGATE: u32 = 0;
pub(super) const PARENT: u32 = 4;
const PENDING: u32 = 5;
const GET: &str = "()Ljava/util/concurrent/CountedCompleter;";
const ARG: &str = "(Ljava/util/concurrent/CountedCompleter;)V";
const INIT: &str = "(Ljava/util/concurrent/CountedCompleter;I)V";
const FAILURE: &str = "(Ljava/lang/Throwable;Ljava/util/concurrent/CountedCompleter;)Z";
const VALUE: &str = "(Ljava/lang/Object;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::concurrent) enum Method {
    Init(u32),
    Abstract,
    OnCompletion,
    OnFailure,
    Parent,
    Pending,
    Set,
    Add,
    Compare,
    Decrement,
    Root,
    Try(bool),
    Complete,
    First,
    Next,
    CompleteRoot,
    Exec,
    GetRaw,
    SetRaw,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Pool(CountedCompleter), "<init>", "()V") => Self::Init(0),
        (Class::Pool(CountedCompleter), "<init>", ARG) => Self::Init(1),
        (Class::Pool(CountedCompleter), "<init>", INIT) => Self::Init(2),
        (Class::Pool(CountedCompleter), "compute", "()V") => Self::Abstract,
        (Class::Pool(CountedCompleter), "onCompletion", ARG) => Self::OnCompletion,
        (Class::Pool(CountedCompleter), "onExceptionalCompletion", FAILURE) => Self::OnFailure,
        (Class::Pool(CountedCompleter), "getCompleter", GET) => Self::Parent,
        (Class::Pool(CountedCompleter), "getPendingCount", "()I") => Self::Pending,
        (Class::Pool(CountedCompleter), "setPendingCount", "(I)V") => Self::Set,
        (Class::Pool(CountedCompleter), "addToPendingCount", "(I)V") => Self::Add,
        (Class::Pool(CountedCompleter), "compareAndSetPendingCount", "(II)Z") => Self::Compare,
        (Class::Pool(CountedCompleter), "decrementPendingCountUnlessZero", "()I") => Self::Decrement,
        (Class::Pool(CountedCompleter), "getRoot", GET) => Self::Root,
        (Class::Pool(CountedCompleter), "tryComplete" | "propagateCompletion", "()V") => Self::Try(name == "tryComplete"),
        (Class::Pool(CountedCompleter), "complete", VALUE) => Self::Complete,
        (Class::Pool(CountedCompleter), "firstComplete", GET) => Self::First,
        (Class::Pool(CountedCompleter), "nextComplete", GET) => Self::Next,
        (Class::Pool(CountedCompleter), "quietlyCompleteRoot", "()V") => Self::CompleteRoot,
        (Class::Pool(CountedCompleter), "exec", "()Z") => Self::Exec,
        (Class::Pool(CountedCompleter), "getRawResult", "()Ljava/lang/Object;") => Self::GetRaw,
        (Class::Pool(CountedCompleter), "setRawResult", VALUE) => Self::SetRaw,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Init(_) | Self::SetRaw => PROTECTED,
            Self::Exec => PROTECTED | FINAL,
            Self::OnCompletion | Self::OnFailure | Self::GetRaw | Self::Complete => PUBLIC,
            _ => PUBLIC | FINAL,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(args) => {
                initialize(class, 0, args + 1, linker, code)?;
                if args > 0 {
                    store(class, 0, PARENT, W::LocalGet(1), code);
                }
                if args > 1 {
                    store(class, 0, PENDING, W::LocalGet(2), code);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Abstract => unreachable!(),
            Self::Exec => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(OWNER, "compute", "()V", linker)?),
                W::I32Const(0),
            ]),
            Self::GetRaw => code.push(W::RefNull(NULL_REF)),
            Self::SetRaw | Self::OnCompletion => {}
            Self::OnFailure => code.push(W::I32Const(1)),
            Self::Parent => field(class, PARENT, 0, code),
            Self::Pending => field(class, PENDING, 0, code),
            Self::Set => store(class, 0, PENDING, W::LocalGet(1), code),
            Self::Add => {
                code.extend([W::LocalGet(0), cast(class)]);
                field(class, PENDING, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::I32Add,
                    W::StructSet {
                        struct_type_index: class,
                        field_index: PENDING,
                    },
                ]);
            }
            Self::Compare => {
                field(class, PENDING, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::I32Eq,
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                store(class, 0, PENDING, W::LocalGet(2), code);
                code.extend([W::I32Const(1), W::Else, W::I32Const(0), W::End]);
            }
            Self::Decrement => {
                field(class, PENDING, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::I32Sub,
                    W::LocalSet(2),
                ]);
                store(class, 0, PENDING, W::LocalGet(2), code);
                code.extend([W::End, W::LocalGet(1)]);
                return Ok(vec![ValType::I32; 2]);
            }
            Self::Root => {
                code.push(W::Loop(BlockType::Empty));
                field(class, PARENT, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::LocalSet(0),
                    W::Br(0),
                    W::End,
                    W::Unreachable,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::CompleteRoot => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(OWNER, "getRoot", GET, linker)?),
                W::Call(virtual_call(TASK, "quietlyComplete", "()V", linker)?),
            ]),
            Self::First => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        OWNER,
                        "decrementPendingCountUnlessZero",
                        "()I",
                        linker,
                    )?),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(0),
                    W::End,
                ]);
            }
            Self::Next => {
                field(class, PARENT, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(0),
                    W::Call(virtual_call(TASK, "quietlyComplete", "()V", linker)?),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(1),
                    W::Call(virtual_call(OWNER, "firstComplete", GET, linker)?),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Complete => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(protected(class, OWNER, "setRawResult", VALUE, linker)?),
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::Call(virtual_call(OWNER, "onCompletion", ARG, linker)?),
                    W::LocalGet(0),
                    W::Call(virtual_call(TASK, "quietlyComplete", "()V", linker)?),
                ]);
                field(class, PARENT, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(OWNER, "tryComplete", "()V", linker)?),
                    W::End,
                ]);
            }
            Self::Try(callback) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalSet(1),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        OWNER,
                        "decrementPendingCountUnlessZero",
                        "()I",
                        linker,
                    )?),
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                if callback {
                    code.extend([
                        W::LocalGet(0),
                        W::LocalGet(1),
                        W::Call(virtual_call(OWNER, "onCompletion", ARG, linker)?),
                    ]);
                }
                code.extend([W::LocalGet(0), W::LocalSet(1)]);
                field(class, PARENT, 0, code);
                code.extend([
                    W::LocalTee(0),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::BrIf(0),
                    W::End,
                    W::LocalGet(1),
                    W::Call(virtual_call(TASK, "quietlyComplete", "()V", linker)?),
                ]);
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(vec![])
    }
}

// The first exceptional completion wins. Each callback may stop propagation
// without affecting the already completed nodes below it.
pub(super) fn fail<R: Read + Seek>(
    source: u32,
    error: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let caller = current + 1;
    let task = linker.classes.load_builtin(TASK);
    let owner = linker.classes.load_builtin(OWNER);
    let future = linker.classes.load_builtin(FUTURE);
    let complete = protected(
        future,
        FUTURE,
        "setException",
        "(Ljava/lang/Throwable;)V",
        linker,
    )?;
    let hook = virtual_call(OWNER, "onExceptionalCompletion", FAILURE, linker)?;
    code.extend([
        W::LocalGet(source),
        W::LocalTee(current),
        W::LocalSet(caller),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(current),
        W::Call(virtual_call(TASK, "isDone", "()Z", linker)?),
        W::BrIf(1),
    ]);
    store(
        task,
        current,
        fork_join::THROWER,
        W::Call(linker.current_thread()),
        code,
    );
    field(task, DELEGATE, current, code);
    code.extend([
        W::LocalGet(error),
        W::Call(complete),
        W::LocalGet(current),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(owner)),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(current),
        W::LocalGet(error),
        W::LocalGet(caller),
        W::Call(hook),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(current),
        W::LocalSet(caller),
    ]);
    field(owner, PARENT, current, code);
    code.extend([
        W::LocalTee(current),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(0),
        W::End,
        W::End,
    ]);
    Ok(())
}
