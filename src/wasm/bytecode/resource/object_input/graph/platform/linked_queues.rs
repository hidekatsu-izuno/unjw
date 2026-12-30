//! Restore transient queue nodes after reading the Java default fields.
use super::*;
use crate::wasm::bytecode::concurrent::{Class, linked_blocking_deque as deque};

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(in crate::wasm::bytecode) enum Kind {
    Deque,
    BlockingDeque,
    Queue,
    Transfer,
    BlockingQueue,
}
impl Kind {
    pub(in crate::wasm::bytecode::resource::object_input::graph) fn builtin(self) -> Builtin {
        match self {
            Self::Deque => Builtin::Concurrent(Class::ConcurrentLinkedDeque),
            Self::BlockingDeque => Builtin::Concurrent(Class::LinkedBlockingDeque),
            Self::BlockingQueue => Builtin::Concurrent(Class::LinkedBlockingQueue),
            Self::Transfer => Builtin::Concurrent(Class::LinkedTransferQueue),
            Self::Queue => Builtin::Collections(Collection::ConcurrentLinkedQueue),
        }
    }
}

pub(in crate::wasm::bytecode::resource::object_input::graph) fn read<R: Read + Seek>(
    kind: Kind,
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let builtin = kind.builtin();
    let class = linker.builtin_instance(builtin);
    let block = linker.classes.load_builtin(BLOCK);
    let read = virtual_call(STREAM, "readObject", "()Ljava/lang/Object;", linker)?;
    let add = linker
        .special_call(
            class,
            &MethodRef {
                class: builtin.name().into(),
                name: "add".into(),
                descriptor: "(Ljava/lang/Object;)Z".into(),
            },
            false,
        )?
        .0;
    let scratch = 3;
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::LocalSet(scratch),
    ];
    if kind == Kind::BlockingQueue {
        if linker.classes.target_release() > 8 {
            callback::commit(scratch, 2, linker, &mut code);
        }
        // Rebuild the transient storage and private monitor with the saved capacity.
        let (_, init) = crate::wasm::bytecode::collections::constructor(class, builtin, "(I)V", linker)?;
        code.push(W::LocalGet(2));
        field(class, crate::wasm::bytecode::concurrent::blocking_queue::CAPACITY, 2, &mut code);
        code.push(W::Call(init));
    }
    if kind == Kind::Transfer {
        // The runtime's separate producer and consumer queues are transient.
        let init = linker.construct(
            class,
            &MethodRef {
                class: builtin.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            class,
            class,
        )?.expect("LinkedTransferQueue constructor");
        code.extend([W::LocalGet(2), W::Call(init)]);
    }
    if kind == Kind::BlockingDeque {
        if linker.classes.target_release() > 8 {
            callback::commit(scratch, 2, linker, &mut code);
        }
        // Conditions reference the lock's Sync on the wire. In the runtime
        // they refer directly to the lock that owns the scheduler wait queues.
        let condition = linker.builtin_instance(Builtin::Concurrent(Class::LockCondition));
        for slot in [deque::NOT_EMPTY, deque::NOT_FULL] {
            field(class, slot, 2, &mut code);
            code.extend([
                W::LocalTee(scratch),
                W::RefTestNonNull(HeapType::Concrete(condition)),
                W::If(BlockType::Empty),
            ]);
            let mut owner = Vec::new();
            field(class, deque::MUTEX, 2, &mut owner);
            put(condition, 0, scratch, owner, &mut code);
            code.push(W::End);
        }
    }
    field(stream, FRAMING, 0, &mut code);
    code.push(W::LocalSet(scratch));
    block::resume(block, scratch, &mut code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::Call(read),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(2),
        W::LocalGet(scratch),
        W::Call(add),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(class)],
            result: None,
        },
        Body::new([PAYLOAD], code),
    ))
}
