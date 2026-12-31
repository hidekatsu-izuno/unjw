//! Reservations are private to a map and live only across Java remapping
//! callbacks. Cooperative threads can finish in any order.
use super::*;
use crate::wasm::bytecode::{Signature, Value};

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(in crate::wasm::bytecode) enum Reservation {
    Wait,
    Enter,
    Leave,
}

pub(in crate::wasm::bytecode) struct ReservationBody {
    operation: Reservation,
    map: u32,
    node: u32,
}

impl ReservationBody {
    pub(in crate::wasm::bytecode) fn prepare<R: Read + Seek>(
        operation: Reservation,
        linker: &mut Linker<R>,
    ) -> Self {
        let map = linker
            .classes
            .load_builtin(Builtin::Collections(ConcurrentHashMap));
        let node = linker
            .classes
            .load_builtin(Builtin::Collections(ConcurrentNode));
        Self {
            operation,
            map,
            node,
        }
    }

    // Resolve after reachability analysis. A map alone must not pull in the
    // thread scheduler or allocate a reservation object per callback.
    pub(in crate::wasm::bytecode) fn emit(
        self,
        scheduler: Option<(u32, u32)>,
    ) -> (Signature, Body) {
        let Self {
            operation,
            map,
            node,
        } = self;
        let mut params = vec![Value::Ref(map), Value::Int];
        if operation == Reservation::Wait {
            params.push(Value::Int); // clear waits for all outstanding hashes
        }
        let signature = Signature {
            params,
            result: (operation == Reservation::Wait).then_some(Value::Int),
        };
        let mut c = Vec::new();
        let mut locals = Vec::new();
        match (operation, scheduler) {
            (Reservation::Wait, None) => c.push(W::I32Const(1)),
            (Reservation::Enter | Reservation::Leave, None) => {
                receiver(map, 0, &mut c);
                if operation == Reservation::Enter {
                    c.push(W::LocalGet(0));
                } else {
                    c.push(W::RefNull(NULL_REF));
                }
                c.push(set(map, REMAPPING));
            }
            (Reservation::Enter, Some((current, _))) => {
                // Reuse the node layout, never insert the reservation into
                // the table exposed to readers or iterators.
                receiver(map, 0, &mut c);
                c.extend([W::LocalGet(1), W::GlobalGet(current), W::RefNull(NULL_REF)]);
                read(map, REMAPPING, 0, &mut c);
                c.extend([W::StructNew(node), set(map, REMAPPING)]);
            }
            (Reservation::Wait, Some((current, tick))) => {
                const CURSOR: u32 = 3;
                locals.push(PAYLOAD);
                c.push(W::Loop(BlockType::Empty));
                read(map, REMAPPING, 0, &mut c);
                c.extend([
                    W::LocalSet(CURSOR),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(CURSOR),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    // A callback in an image without a scheduler uses the
                    // map itself as its synchronous reservation marker.
                    W::LocalGet(CURSOR),
                    W::LocalGet(0),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                read(node, NODE_KEY, CURSOR, &mut c);
                c.extend([W::GlobalGet(current), W::RefEq, W::If(BlockType::Empty)]);
                c.extend([W::I32Const(1), W::Return, W::End]);
                read(node, NODE_HASH, CURSOR, &mut c);
                c.extend([
                    W::LocalGet(1),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::Call(tick),
                    W::Br(2),
                    W::End,
                ]);
                read(node, NODE_NEXT, CURSOR, &mut c);
                c.extend([
                    W::LocalSet(CURSOR),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::Unreachable,
                ]);
            }
            (Reservation::Leave, Some(_)) => {
                const CURSOR: u32 = 2;
                const PREV: u32 = 3;
                locals.extend([PAYLOAD; 2]);
                read(map, REMAPPING, 0, &mut c);
                c.extend([W::LocalSet(CURSOR), W::Loop(BlockType::Empty)]);
                read(node, NODE_HASH, CURSOR, &mut c);
                c.extend([
                    W::LocalGet(1),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(PREV),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                receiver(map, 0, &mut c);
                read(node, NODE_NEXT, CURSOR, &mut c);
                c.extend([set(map, REMAPPING), W::Else]);
                receiver(node, PREV, &mut c);
                read(node, NODE_NEXT, CURSOR, &mut c);
                c.extend([
                    set(node, NODE_NEXT),
                    W::End,
                    W::Return,
                    W::End,
                    W::LocalGet(CURSOR),
                    W::LocalSet(PREV),
                ]);
                read(node, NODE_NEXT, CURSOR, &mut c);
                c.extend([W::LocalSet(CURSOR), W::Br(0), W::End]);
            }
        }
        c.push(W::End);
        (signature, Body::new(locals, c))
    }
}
