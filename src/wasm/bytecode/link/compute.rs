//! Bounded synchronous exchanges per deployment. The continuation and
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
    slots: Option<[[u32; 3]; archive_runtime::MAX_SERVLET_JOBS]>,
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
        if !crate::wasm::NATIVE_CONTINUATIONS
            || self.servlet.is_none()
            || self.discovery_image
            || crate::wasm::split::enabled()
        {
            return None;
        }
        if self.compute.is_none() {
            self.compute = Some(State {
                slots: self.interleavable_requests.then(|| {
                    std::array::from_fn(|_| {
                        [
                            self.global(Value::Long),
                            self.global(Value::Ref(OBJECT)),
                            self.global(Value::Ref(OBJECT)),
                        ]
                    })
                }),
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
            // The low bit selects resume. Higher bits select a continuation.
            // Only one request is executing in this Store at any instant.
            state.transfer(&mut code, false);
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
                W::I32Const(1),
                W::I32And,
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
            state.transfer(&mut code, true);
        }
    }
    code.push(W::End);
    Definition::Method(Signature { params, result }, Body::new([], code))
}

impl State {
    fn transfer(self, code: &mut Vec<W<'static>>, save: bool) {
        let Some(slots) = self.slots else { return };
        for (index, slot) in slots.into_iter().enumerate() {
            code.extend([
                W::LocalGet(2),
                W::I32Const(1),
                W::I32ShrU,
                W::I32Const(index as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            for (active, saved) in [self.token, self.worker, self.continuation]
                .into_iter()
                .zip(slot)
            {
                let (src, dst) = if save {
                    (active, saved)
                } else {
                    (saved, active)
                };
                code.extend([W::GlobalGet(src), W::GlobalSet(dst)]);
                // Never restore a consumed continuation after a trap.
                if !save && active == self.continuation {
                    code.extend([W::RefNull(NULL_REF), W::GlobalSet(saved)]);
                }
            }
            code.push(W::End);
        }
    }
}

// Require a closed deployment. Dynamic registrations, callbacks and error
// dispatch can introduce effects outside the selected handler's call graph.
pub(super) fn candidates(d: &crate::wasm::http::BinaryDeployment) -> Option<Vec<String>> {
    let m = &d.mappings;
    if !d.filters.is_empty()
        || !d.initializers.is_empty()
        || !d.listeners.is_empty()
        || !d.exception_pages.is_empty()
        || !m.error_pages.is_empty()
        || !m.filters.is_empty()
        || !m.async_servlets.is_empty()
        || !m.security.is_empty()
        || m.basic.is_some()
        || !m.descriptor_security.is_empty()
        || !m.protected_transport.is_empty()
        || !d.lifecycle.post.is_empty()
        || !d.lifecycle.pre.is_empty()
        || d.session_store
        || d.servlets.is_empty()
    {
        return None;
    }
    Some(
        d.servlets
            .iter()
            .map(|s| s.class.replace('.', "/"))
            .collect(),
    )
}

// The owner executes all Java field accesses at their original program
// points. A scalar read before a suspension can legally become stale. Never
// copy the servlet or write a snapshot back over another request's changes.
// Reject shared references until their escape and synchronization behavior
// can be bounded, including calls from constructors and static helpers.
pub(super) fn interleavable(file: &crate::java::classfile::ClassFile) -> bool {
    use super::super::decode::{CallKind, Op::*};
    if file.super_class.as_deref() != Some("jakarta/servlet/http/HttpServlet")
        || !file.interfaces.is_empty()
        || file.fields.iter().any(|field| {
            !matches!(
                field.descriptor.as_str(),
                "B" | "S" | "I" | "J" | "Z" | "C" | "F" | "D"
            )
        })
    {
        return false;
    }
    file.methods.iter().all(|method| {
        let Some(body) = &method.code else {
            return false;
        };
        if method.access & SYNCHRONIZED != 0 || method.name == "<clinit>" {
            return false;
        }
        let Ok(ops) = super::super::decode::instructions(file, &body.bytes) else {
            return false;
        };
        ops.iter().all(|(_, op)| match op {
            Nop
            | Null
            | Constant(_)
            | String(_)
            | Load(..)
            | Store(..)
            | Increment(..)
            | Drop(_)
            | Duplicate { .. }
            | Swap
            | Numeric { .. }
            | Compare(..)
            | Divide { .. }
            | Jump(_)
            | Branch { .. }
            | Switch(_)
            | Return(_)
            | NewArray(_)
            | ArrayLength
            | ArrayAccess { .. } => true,
            Field {
                field, is_static, ..
            } => {
                field.class == file.name
                    && file.fields.iter().any(|decl| {
                        decl.name == field.name
                            && decl.descriptor == field.descriptor
                            && (decl.access & STATIC != 0) == *is_static
                    })
            }
            Call {
                kind, method: m, ..
            } if m.class == file.name => {
                matches!(kind, CallKind::Static)
                    && file.methods.iter().any(|target| {
                        target.name == m.name
                            && target.descriptor == m.descriptor
                            && target.access & STATIC != 0
                    })
            }
            Call { method: m, .. } => request_call(m),
            _ => false,
        })
    })
}

pub(super) fn request_call(m: &MethodRef) -> bool {
    matches!(
        (m.class.as_str(), m.name.as_str(), m.descriptor.as_str()),
        ("jakarta/servlet/http/HttpServlet", "<init>", "()V")
            | (
                "jakarta/servlet/http/HttpServletRequest",
                "getParameter" | "getHeader",
                "(Ljava/lang/String;)Ljava/lang/String;"
            )
            // Immutable request/transport values. Never transfer an object
            // identifying a connection or an authenticated principal.
            | (
                "jakarta/servlet/http/HttpServletRequest",
                "getServletPath" | "getMethod" | "getRequestURI" | "getQueryString"
                | "getContextPath" | "getPathInfo" | "getProtocol" | "getScheme"
                | "getServerName" | "getRemoteAddr" | "getLocalAddr",
                "()Ljava/lang/String;"
            )
            | (
                "jakarta/servlet/http/HttpServletRequest",
                "getServerPort" | "getRemotePort" | "getLocalPort",
                "()I"
            )
            | ("jakarta/servlet/http/HttpServletRequest", "isSecure", "()Z")
            | (
                "jakarta/servlet/http/HttpServletResponse",
                "getWriter",
                "()Ljava/io/PrintWriter;"
            )
            | (
                "jakarta/servlet/http/HttpServletResponse",
                "setContentType",
                "(Ljava/lang/String;)V"
            )
            | (
                "jakarta/servlet/http/HttpServletResponse",
                "setStatus",
                "(I)V"
            )
            | (
                "java/io/PrintWriter",
                "print" | "write" | "println",
                "(Ljava/lang/String;)V" | "(I)V"
            )
            | ("java/lang/String", "equals", "(Ljava/lang/Object;)Z")
            | ("java/lang/Integer", "parseInt", "(Ljava/lang/String;)I")
            | ("java/lang/Integer", "toString", "(I)Ljava/lang/String;")
    )
}
