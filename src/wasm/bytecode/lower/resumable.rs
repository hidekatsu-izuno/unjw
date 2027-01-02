//! Portable worker roots with a single live operand at each suspension.
use super::*;
use crate::java::classfile::{FINAL, PUBLIC, SYNCHRONIZED};
use crate::wasm::bytecode::{
    concurrent::{
        Class,
        count_down_latch::{COUNT, LOCK},
    },
    documents::field,
    threads::{
        self,
        scheduler::{ENTRY, Operation, RECEIVER, RESUME_PC},
        store,
    },
};

pub(super) fn sites(
    class: &ClassFile,
    current: &MethodRef,
    ops: &[(usize, Op)],
) -> BTreeSet<usize> {
    let mut sites = BTreeSet::new();
    if crate::wasm::NATIVE_CONTINUATIONS
        || current.name != "run"
        || current.descriptor != "()V"
        || class.access & FINAL == 0
        || class.super_class.as_deref() != Some("java/lang/Thread")
        || !class.methods.iter().any(|m| {
            m.name == "run" && m.descriptor == "()V" && m.access & (PUBLIC | SYNCHRONIZED) == PUBLIC
        })
    {
        return sites;
    }
    for (offset, op) in ops {
        match op {
            // Unused stores such as an ignored catch parameter need no spill.
            Op::Monitor(_) | Op::Increment(..) | Op::Store(_, 0) => return BTreeSet::new(),
            Op::Load(_, slot) if *slot != 0 => return BTreeSet::new(),
            Op::Call {
                kind: CallKind::Virtual,
                interface: false,
                method,
                ..
            } if method.class == "java/util/concurrent/CountDownLatch"
                && method.name == "await"
                && method.descriptor == "()V" =>
            {
                sites.insert(*offset);
            }
            _ => {}
        }
    }
    sites
}
pub(super) struct Plan {
    entry: u32,
    operand: u32,
    lock: u32,
    thread: u32,
    latch: u32,
}

pub(super) fn enter<R: Read + Seek>(
    pc: u32,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<Plan> {
    let globals = link.thread_globals();
    let active = globals.active_entry?;
    link.thread_op(Operation::Enqueue);
    let thread = link.classes.load_builtin(Builtin::Thread);
    let latch = link
        .classes
        .load_builtin(Builtin::Concurrent(Class::CountDownLatch));
    let operand = locals.index(Location::Operand(0), Value::Ref(OBJECT));
    let entry = locals.params + locals.extra.len() as u32;
    let lock = entry + 1;
    locals.extra.extend([exceptions::PAYLOAD; 2]);
    // Direct calls on another thread and recursion must never unwind the caller.
    code.extend([
        W::LocalGet(0),
        W::GlobalGet(globals.current),
        W::RefEq,
        W::GlobalGet(active),
        W::RefIsNull,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::GlobalGet(active),
        W::LocalSet(entry),
    ]);
    field(ENTRY, RESUME_PC, entry, code);
    code.extend([
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(entry),
        W::Else,
    ]);
    field(ENTRY, RESUME_PC, entry, code);
    code.push(W::LocalSet(pc));
    field(ENTRY, RECEIVER, entry, code);
    code.push(W::LocalSet(operand));
    store(ENTRY, entry, RECEIVER, W::RefNull(NULL_REF), code);
    store(ENTRY, entry, RESUME_PC, W::I32Const(-1), code);
    code.extend([W::End, W::End]);
    Some(Plan {
        entry,
        operand,
        lock,
        thread,
        latch,
    })
}

impl Plan {
    pub(super) fn suspend<R: Read + Seek>(
        &self,
        block: i32,
        link: &mut Linker<R>,
        code: &mut Instructions,
    ) {
        let Self {
            entry,
            operand,
            lock,
            thread,
            latch,
        } = *self;
        // Re-enter the original invocation on wakeup. Normal dispatch handles
        // null, overrides, open latches and InterruptedException.
        code.extend([
            W::Block(BlockType::Empty),
            W::LocalGet(entry),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(operand),
            W::RefTestNonNull(HeapType::Concrete(latch)),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(operand),
            W::Call(link.object_class_function()),
            W::Call(link.class_mirror(latch).1),
            W::RefEq,
            W::I32Eqz,
            W::BrIf(0),
        ]);
        field(thread, threads::INTERRUPTED, 0, code);
        code.push(W::BrIf(0));
        field(latch, COUNT, operand, code);
        code.extend([W::I32Eqz, W::BrIf(0)]);
        field(latch, LOCK, operand, code);
        code.extend([W::LocalTee(lock), W::RefIsNull, W::BrIf(0)]);
        store(ENTRY, entry, RECEIVER, W::LocalGet(operand), code);
        store(ENTRY, entry, RESUME_PC, W::I32Const(block), code);
        store(thread, 0, threads::WAIT_TARGET, W::LocalGet(lock), code);
        store(thread, 0, threads::WAIT_INTERRUPTED, W::I32Const(0), code);
        store(thread, 0, threads::DEADLINE, W::I64Const(0), code);
        store(
            thread,
            0,
            threads::STATE,
            W::I32Const(threads::WAITING),
            code,
        );
        code.extend([W::Return, W::End]);
    }
}
