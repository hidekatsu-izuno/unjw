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

pub(super) enum Action {
    Fill(W<'static>, W<'static>),
    Filter { zero: bool, sums: Vec<(u32, bool)> },
}

fn recognize(
    body: &Ops,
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
                if dst != out || !matches!(instructions.as_slice(), [W::I64Add]) || sums.len() >= 4
                {
                    return None;
                }
                sums.push((local(*dst, Long), use_index));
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
    let (slot, action) = recognize(body, *idx, local)?;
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
    locals: &mut Locals,
    link: &Linker<R>,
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
    let (array, _) = arrays.get(&slot)?;
    let Some(Component::Primitive(kind @ (b'B' | b'Z'))) = link.classes.component(array.heap)
    else {
        return None;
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
        W::Block(BlockType::Empty),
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
        W::LocalGet(end),
        W::LocalGet(stride),
        W::I32Const(WIDTH - 1),
        W::I32Mul,
        W::I32Sub,
        W::LocalSet(end),
    ]);
    if let Action::Fill(value, _) = &action {
        trace_optimization("byte-stride");
        code.push(value.clone());
        if kind == b'Z' {
            code.extend([W::I32Const(1), W::I32And]);
        }
        code.push(W::LocalSet(temp));
    } else {
        trace_optimization("byte-filter");
    }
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
                for &(acc, use_index) in sums {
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
                    code.extend([W::I64ExtendI32U, W::I64Add, W::LocalSet(acc)]);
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
