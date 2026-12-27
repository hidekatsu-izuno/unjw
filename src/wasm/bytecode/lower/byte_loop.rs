//! Process full groups of eight byte/boolean accesses in a loop preheader.
//! Leave short tails, negative indices, overflow and partial writes before
//! exceptions to the original loop. Never replace its exit or back edge.
use super::*;
use crate::java::classfile::Number;

const WIDTH: i32 = 8;
type Ops = [(usize, Op)];

fn invariant(op: &Op, idx: u16, local: &mut impl FnMut(u16, Value) -> u32) -> Option<W<'static>> {
    match op {
        Op::Constant(Number::Int(n)) => Some(W::I32Const(*n)),
        Op::Load(Value::Int, slot) if *slot != idx => Some(W::LocalGet(local(*slot, Value::Int))),
        _ => None,
    }
}

pub(super) struct Sum {
    pub local: u32,
    pub index: bool,
    pub wide: bool,
}

pub(super) enum Action {
    Fill(W<'static>, W<'static>),
    Filter { zero: bool, sums: Vec<Sum> },
}

fn recognize(
    body: &Ops,
    bound: &Op,
    idx: u16,
    local: &mut impl FnMut(u16, Value) -> u32,
) -> Option<(u16, Action)> {
    use Op::*;
    use Value::{Int, Long, Ref};
    let [
        (_, Load(Ref(_), array)),
        (_, Load(Int, subscript)),
        rest @ ..,
    ] = body
    else {
        return None;
    };
    if idx != *subscript {
        return None;
    }
    match rest {
        [
            (_, val),
            (
                _,
                ArrayAccess {
                    write: true,
                    element: Element::Primitive(b'B'),
                },
            ),
            step @ ..,
        ] => {
            let stride = match step {
                [(_, Increment(i, n))] if *i == idx => W::I32Const(*n),
                [
                    (_, Load(Int, i)),
                    (_, s),
                    (_, Numeric { instructions, .. }),
                    (_, Store(Int, j)),
                ] if *i == idx && *j == idx && matches!(instructions.as_slice(), [W::I32Add]) => {
                    invariant(s, idx, local)?
                }
                _ => return None,
            };
            Some((*array, Action::Fill(invariant(val, idx, local)?, stride)))
        }
        [
            (
                _,
                ArrayAccess {
                    write: false,
                    element: Element::Primitive(b'B'),
                },
            ),
            (
                _,
                Branch {
                    comparison:
                        Comparison::Int {
                            instruction,
                            unary: true,
                        },
                    target,
                },
            ),
            ops @ ..,
            (increment, Increment(i, 1)),
        ] if *i == idx && target == increment => {
            let zero = match instruction {
                W::I32Ne => true,
                W::I32Eq => false,
                _ => return None,
            };
            // A filtered reduction may update a count, a sum of positions,
            // or both, in either order. No callbacks or other effects.
            let mut sums = Vec::new();
            let mut rest = ops;
            while !rest.is_empty() {
                if sums.len() >= 4 {
                    return None;
                }
                let valid = |slot: u16| slot != idx && !matches!(bound, Load(Int, n) if *n == slot);
                if let [(_, Increment(dst, 1)), tail @ ..] = rest {
                    if !valid(*dst) {
                        return None;
                    }
                    sums.push(Sum {
                        local: local(*dst, Int),
                        index: false,
                        wide: false,
                    });
                    rest = tail;
                    continue;
                }
                if let [
                    (_, Load(Int, dst)),
                    (_, Load(Int, n)),
                    (_, Numeric { instructions, .. }),
                    (_, Store(Int, out)),
                    tail @ ..,
                ] = rest
                {
                    if dst != out
                        || !valid(*dst)
                        || *n != idx
                        || !matches!(instructions.as_slice(), [W::I32Add])
                    {
                        return None;
                    }
                    sums.push(Sum {
                        local: local(*dst, Int),
                        index: true,
                        wide: false,
                    });
                    rest = tail;
                    continue;
                }
                let [(_, Load(Long, dst)), tail @ ..] = rest else {
                    return None;
                };
                let (use_index, tail) = match tail {
                    [(_, Constant(Number::Long(1))), tail @ ..] => (false, tail),
                    [
                        (_, Load(Int, n)),
                        (_, Numeric { instructions, .. }),
                        tail @ ..,
                    ] if *n == idx && matches!(instructions.as_slice(), [W::I64ExtendI32S]) => {
                        (true, tail)
                    }
                    _ => return None,
                };
                let [
                    (_, Numeric { instructions, .. }),
                    (_, Store(Long, out)),
                    tail @ ..,
                ] = tail
                else {
                    return None;
                };
                if dst != out || !matches!(instructions.as_slice(), [W::I64Add]) {
                    return None;
                }
                sums.push(Sum {
                    local: local(*dst, Long),
                    index: use_index,
                    wide: true,
                });
                rest = tail;
            }
            (!sums.is_empty()).then_some((*array, Action::Filter { zero, sums }))
        }
        _ => None,
    }
}

pub(super) struct Plan {
    pub slot: u16,
    pub counter: u32,
    pub limit: W<'static>,
    pub inclusive: bool,
    pub action: Action,
}

pub(super) fn plan(
    ops: &Ops,
    exit: usize,
    local: &mut impl FnMut(u16, Value) -> u32,
) -> Option<Plan> {
    let [
        (head, Op::Load(Value::Int, idx)),
        (_, bound),
        (
            _,
            Op::Branch {
                comparison:
                    Comparison::Int {
                        instruction,
                        unary: false,
                    },
                target,
            },
        ),
        body @ ..,
        (_, Op::Jump(back)),
    ] = ops
    else {
        return None;
    };
    if head != back || exit != *target {
        return None;
    }
    let inclusive = match instruction {
        W::I32GtS => true,
        W::I32GeS => false,
        _ => return None,
    };
    let (slot, action) = recognize(body, bound, *idx, local)?;
    let limit = invariant(bound, *idx, local)?;
    Some(Plan {
        slot,
        counter: local(*idx, Value::Int),
        limit,
        inclusive,
        action,
    })
}

pub(super) fn emit<R: Read + Seek>(
    ops: &Ops,
    exit: usize,
    arrays: &BTreeMap<u16, (structured::HoistedArray, usize)>,
    frame: &Frame,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
    loops: &mut Vec<usize>,
) -> Option<()> {
    let Plan {
        slot,
        counter,
        limit,
        inclusive,
        action,
    } = plan(ops, exit, &mut |slot, ty| {
        locals.index(Location::Java(slot), ty)
    })?;
    let heap = match arrays.get(&slot) {
        Some((array, _)) => array.heap,
        None => match frame.locals.get(usize::from(slot))? {
            Some(Value::Ref(heap)) => *heap,
            _ => return None,
        },
    };
    let Some(Component::Primitive(kind @ (b'B' | b'Z'))) = link.classes.component(heap) else {
        return None;
    };
    code.push(W::Block(BlockType::Empty));
    let array = if let Some((array, _)) = arrays.get(&slot) {
        *array
    } else {
        // The recognised leaf loop cannot reassign its array. A null
        // parameter must reach the original Java access (if any), so an
        // empty loop still succeeds and a fault retains its exact location.
        let source = locals.index(Location::Java(slot), Value::Ref(OBJECT));
        let ref_local = locals.fresh_typed_ref(heap);
        let len_local = locals.fresh_i32();
        code.extend([
            W::LocalGet(source),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(source),
            W::RefCastNonNull(HeapType::Concrete(heap)),
            W::LocalTee(ref_local),
            W::ArrayLen,
            W::LocalSet(len_local),
        ]);
        structured::HoistedArray { heap, ref_local, len_local }
    };
    let end = locals.fresh_i32();
    let stride = locals.fresh_i32();
    let temp = locals.fresh_i32();
    let step = match &action {
        Action::Fill(_, step) => step.clone(),
        Action::Filter { .. } => W::I32Const(1),
    };
    // Bound the stride so that (WIDTH - 1)*stride fits in a signed
    // integer, and require even the final increment to fit.
    code.extend([
        W::LocalGet(counter),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(0),
        step,
        W::LocalTee(stride),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(i32::MAX / WIDTH),
        W::I32GeU,
        W::BrIf(0),
        limit,
        W::I32Const(inclusive as i32),
        W::I32Add,
        W::LocalTee(end),
        W::LocalGet(array.len_local),
        W::I32GtU,
        W::BrIf(0),
        W::LocalGet(end),
        W::I32Const(i32::MAX),
        W::LocalGet(stride),
        W::I32Sub,
        W::I32GtU,
        W::BrIf(0),
    ]);
    if let Action::Filter { zero, sums } = &action {
        direct_filter(array.ref_local, counter, end, *zero, sums, locals, link, code);
    }
    if let Action::Fill(value, _) = &action {
        trace_optimization("byte-stride");
        code.push(value.clone());
        if kind == b'Z' {
            code.extend([W::I32Const(1), W::I32And]);
        }
        code.push(W::LocalSet(temp));
        // The preheader already checked all array bounds and the final
        // increment. Dense fills benefit from packed writes at smaller
        // sizes. Shift the span rather than multiplying a variable stride
        // by the crossover count, which could overflow.
        code.extend([
            W::LocalGet(end),
            W::LocalGet(counter),
            W::I32Sub,
            W::I32Const(10),
            W::I32Const(11),
            W::I32Const(12),
            W::LocalGet(stride),
            W::I32Const(48),
            W::I32LeU,
            W::Select,
            W::LocalGet(stride),
            W::I32Const(4),
            W::I32LeU,
            W::Select,
            W::I32ShrS,
            W::LocalGet(stride),
            W::I32GeS,
            W::If(BlockType::Empty),
            W::Call(link.single_threaded_scan()),
            W::If(BlockType::Empty),
            W::LocalGet(array.ref_local),
            W::RefAsNonNull,
            W::LocalGet(counter),
            W::LocalGet(end),
            W::LocalGet(stride),
            W::LocalGet(temp),
            W::Call(link.import(crate::wasm::archive_runtime::Import::FillByteStride)),
            W::LocalSet(counter),
            W::Br(2),
            W::End,
            W::End,
        ]);
    } else {
        trace_optimization("byte-filter");
        if let Action::Filter { sums, .. } = &action
            && sums.iter().any(|sum| !sum.wide)
        {
            trace_optimization("byte-filter-int");
        }
    }
    code.extend([
        W::LocalGet(end),
        W::LocalGet(stride),
        W::I32Const(WIDTH - 1),
        W::I32Mul,
        W::I32Sub,
        W::LocalSet(end),
    ]);
    code.push(W::Loop(BlockType::Empty));
    loops.push(code.len());
    code.extend([
        W::LocalGet(counter),
        W::LocalGet(end),
        W::I32GeS,
        W::BrIf(1),
    ]);
    for _ in 0..WIDTH {
        code.extend([W::LocalGet(array.ref_local), W::LocalGet(counter)]);
        match &action {
            Action::Fill(..) => code.extend([W::LocalGet(temp), W::ArraySet(array.heap)]),
            Action::Filter { zero, sums } => {
                code.extend([W::ArrayGetU(array.heap), W::I32Eqz]);
                if !zero {
                    code.push(W::I32Eqz);
                }
                code.push(W::LocalSet(temp));
                for &Sum {
                    local: acc,
                    index: use_index,
                    wide,
                } in sums
                {
                    code.push(W::LocalGet(acc));
                    if use_index {
                        code.extend([
                            W::LocalGet(counter),
                            W::I32Const(0),
                            W::LocalGet(temp),
                            W::Select,
                        ]);
                    } else {
                        code.push(W::LocalGet(temp));
                    }
                    if wide {
                        code.extend([W::I64ExtendI32U, W::I64Add]);
                    } else {
                        code.push(W::I32Add);
                    }
                    code.push(W::LocalSet(acc));
                }
            }
        }
        code.extend([
            W::LocalGet(counter),
            W::LocalGet(stride),
            W::I32Add,
            W::LocalSet(counter),
        ]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    Some(())
}

// The top operand has one flag per byte, in increasing array order.
// Accumulate without changing the induction variable so mixed int/long
// sums in the same source loop all see the same positions.
pub(super) fn accumulate(
    locals: &mut Locals,
    counter: u32,
    zero: bool,
    sums: &[Sum],
    code: &mut Instructions,
) {
    let bits = locals.params + locals.extra.len() as u32;
    let count = bits + 1;
    locals.extra.extend([ValType::I64, ValType::I64]);
    if zero {
        code.extend([W::I64Const(0x0101010101010101), W::I64Xor]);
    }
    code.extend([W::LocalTee(bits), W::I64Popcnt, W::LocalSet(count)]);
    for &Sum {
        local: acc,
        index,
        wide,
    } in sums
    {
        code.extend([W::LocalGet(acc), W::LocalGet(count)]);
        if index {
            // The high byte is sum(lane * flag[lane]); no byte exceeds 28.
            code.extend([
                W::LocalGet(counter),
                W::I64ExtendI32U,
                W::I64Mul,
                W::LocalGet(bits),
                W::I64Const(0x0001020304050607),
                W::I64Mul,
                W::I64Const(56),
                W::I64ShrU,
                W::I64Add,
            ]);
        }
        if wide {
            code.push(W::I64Add);
        } else {
            code.extend([W::I32WrapI64, W::I32Add]);
        }
        code.push(W::LocalSet(acc));
    }
}

// The preheader has proved the entire range valid. Scan the original
// array while the Store is exclusively borrowed, without staging pages.
// Retain the same scheduling guard as the former scratch-memory loop.
fn direct_filter<R: Read + Seek>(
    array: u32,
    counter: u32,
    end: u32,
    zero: bool,
    sums: &[Sum],
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) {
    let count = locals.fresh_i32();
    let positions = locals.params + locals.extra.len() as u32;
    locals.extra.push(ValType::I64);
    let flags = i32::from(zero) | (i32::from(sums.iter().any(|s| s.index)) << 1);
    code.extend([
        W::LocalGet(end),
        W::LocalGet(counter),
        W::I32Sub,
        // Two complete 512-byte blocks amortize the host transition.
        W::I32Const(1024),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::Call(link.scratch_available()),
        W::If(BlockType::Empty),
        W::LocalGet(array),
        W::RefAsNonNull,
        W::LocalGet(counter),
        W::LocalGet(end),
        W::I32Const(flags),
        W::Call(link.import(crate::wasm::archive_runtime::Import::FilterBytes)),
        W::LocalSet(positions),
        W::LocalSet(count),
    ]);
    for sum in sums {
        code.push(W::LocalGet(sum.local));
        if sum.index {
            code.push(W::LocalGet(positions));
            if !sum.wide {
                code.push(W::I32WrapI64);
            }
        } else {
            code.push(W::LocalGet(count));
            if sum.wide {
                code.push(W::I64ExtendI32U);
            }
        }
        code.push(if sum.wide { W::I64Add } else { W::I32Add });
        code.push(W::LocalSet(sum.local));
    }
    // Advance through the tail as well. The original loop checks its own
    // exit condition with the same final induction variable.
    code.extend([
        W::LocalGet(end),
        W::LocalSet(counter),
        W::Br(2),
        W::End,
        W::End,
    ]);
    trace_optimization("byte-filter-direct");
}
