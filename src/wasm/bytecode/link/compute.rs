//! One suspended synchronous exchange per deployment. The continuation and
//! Java thread stay in the guest. The host only receives owned numeric data.
use super::*;
use scheduler::{CONT, ENTRY, PAUSE};
use std::borrow::Cow;
use wasm_encoder::Handle;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) enum Phase {
    Entry,
    Drive,
    Leave,
}

#[derive(Clone, Copy)]
pub(super) struct State {
    servlet: u32,
    token: u32,
    continuation: u32,
    worker: u32,
    previous: u32,
    pub(super) initializing: u32,
    callback: u32,
}

impl<R: Read + Seek> Linker<R> {
    pub(in crate::wasm::bytecode) fn compute_guard(&mut self) -> Option<Vec<W<'static>>> {
        if self.servlet.is_none() || self.discovery_image || crate::wasm::split::enabled() {
            return None;
        }
        if self.compute.is_none() {
            self.compute = Some(State {
                servlet: self.global(Value::Int),
                token: self.global(Value::Long),
                continuation: self.global(Value::Ref(OBJECT)),
                worker: self.global(Value::Ref(OBJECT)),
                previous: self.global(Value::Ref(OBJECT)),
                initializing: self.global(Value::Int),
                callback: self.builtin_global(dynamic_class::THREAD_CALLBACK, Value::Int),
            });
            self.request(Task::Compute(Phase::Drive));
            self.request(Task::Compute(Phase::Leave));
        }
        let state = self.compute.unwrap();
        Some(vec![
            W::GlobalGet(state.initializing),
            W::GlobalGet(state.callback),
            W::I32Or,
            W::I32Eqz,
            W::GlobalGet(self.monitor_table()),
            W::RefIsNull,
            W::I32And,
        ])
    }
}

pub(super) fn emit<R: Read + Seek>(phase: Phase, link: &mut Linker<R>) -> Definition {
    let state = link.compute.unwrap();
    let current = link.thread_globals().current;
    let mut code = Vec::new();
    let mut params = Vec::new();
    let mut result = None;
    match phase {
        Phase::Entry => {
            // The Store retains every cont.new stack until shutdown. Yield
            // only after Handle has unwound, so the idle stack contains no
            // request frames. A nonzero token means a reduction suspended
            // inside Handle instead and the host must resume this request.
            code.extend([
                W::Loop(BlockType::Empty),
                W::GlobalGet(state.servlet),
                W::GlobalGet(state.token),
                W::Call(link.servlet_phase(deployment::Phase::Handle)),
                W::I64Const(0),
                W::GlobalSet(state.token),
                W::Suspend(PAUSE),
                W::Br(0),
                W::End,
            ]);
        }
        Phase::Leave => {
            code.extend([
                W::GlobalGet(state.previous),
                W::GlobalSet(current),
                W::RefNull(NULL_REF),
                W::GlobalSet(state.previous),
            ]);
        }
        Phase::Drive => {
            params.extend([Value::Int, Value::Long, Value::Int]);
            result = Some(Value::Int);
            let ids = link.thread_globals().identifiers;
            let thread = link.builtin_instance(Builtin::Thread);
            let loader = link.loader(link.application_loader());
            let name = concat::word("unjw-request", link);
            let group = link.main_thread_group();
            let mut fields = threads::main_fields(loader, name, group);
            fields[threads::ID as usize] = W::GlobalGet(ids);
            code.extend([
                W::GlobalGet(current),
                W::GlobalSet(state.previous),
                W::GlobalGet(state.worker),
                W::RefIsNull,
                W::If(BlockType::Empty),
                // Guest thread ids are allocated as ++identifiers + 1.
                W::GlobalGet(ids),
                W::I64Const(1),
                W::I64Add,
                W::GlobalSet(ids),
            ]);
            code.extend(fields);
            code.extend([
                W::StructNew(thread),
                W::GlobalSet(state.worker),
                W::GlobalGet(state.worker),
                W::RefCastNonNull(HeapType::Concrete(thread)),
                W::GlobalGet(ids),
                W::I64Const(1),
                W::I64Add,
                W::StructSet {
                    struct_type_index: thread,
                    field_index: threads::ID,
                },
                W::End,
                W::GlobalGet(state.worker),
                W::GlobalSet(current),
                W::LocalGet(2),
                W::I32Eqz,
                W::If(BlockType::Empty),
                // Reuse only an idle suspension. A failed guest call or
                // abandoned helper leaves its token set, so replace it.
                W::GlobalGet(state.continuation),
                W::RefIsNull,
                W::GlobalGet(state.token),
                W::I64Const(0),
                W::I64Ne,
                W::I32Or,
                W::If(BlockType::Empty),
                W::GlobalGet(state.worker),
                W::RefFunc(link.request(Task::Compute(Phase::Entry))),
                W::ContNew(CONT),
                W::RefNull(NULL_REF),
                W::I32Const(0),
                W::StructNew(ENTRY),
                W::GlobalSet(state.continuation),
                W::End,
                W::LocalGet(0),
                W::GlobalSet(state.servlet),
                W::LocalGet(1),
                W::GlobalSet(state.token),
                W::End,
                W::GlobalGet(state.continuation),
                W::RefCastNonNull(HeapType::Concrete(ENTRY)),
                W::Block(BlockType::Result(ValType::Ref(RefType {
                    nullable: false,
                    heap_type: HeapType::Concrete(CONT),
                }))),
                W::GlobalGet(state.continuation),
                W::RefCastNonNull(HeapType::Concrete(ENTRY)),
                W::StructGet {
                    struct_type_index: ENTRY,
                    field_index: 1,
                },
                W::RefAsNonNull,
                W::Resume {
                    cont_type_index: CONT,
                    resume_table: Cow::Borrowed(&[Handle::OnLabel {
                        tag: PAUSE,
                        label: 0,
                    }]),
                },
                W::RefNull(NULL_REF),
                W::GlobalSet(state.continuation),
                W::I32Const(0),
                W::Return,
                W::End,
                W::StructSet {
                    struct_type_index: ENTRY,
                    field_index: 1,
                },
                W::GlobalGet(state.token),
                W::I64Const(0),
                W::I64Ne,
            ]);
        }
    }
    code.push(W::End);
    Definition::Method(Signature { params, result }, Body::new([], code))
}
