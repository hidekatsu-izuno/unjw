//! Recognize complete counted array loops, including maps and integer sums.
use super::*;
use crate::java::classfile::Number;

// Timed imports return a signed ticket. A positive value means the host
// committed the result. Only values outside {0, 1} need a completion.
pub(super) fn committed(ticket: u32, code: &mut Instructions) {
    code.extend([W::LocalTee(ticket), W::I32Const(0), W::I32GtS]);
}

pub(super) fn finish<R: Read + Seek>(link: &mut Linker<R>, ticket: u32, code: &mut Instructions) {
    code.extend([
        W::LocalGet(ticket),
        W::I32Const(1),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(ticket),
        W::Call(link.import(Import::ComputeFinish)),
        W::End,
    ]);
}

pub(super) fn emit<R: Read + Seek>(
    ops: &[(usize, Op)],
    signature: &Signature,
    link: &mut Linker<R>,
    locals: &mut Locals,
    loops: &mut Vec<usize>,
    plan: &mut Option<IntLoop>,
    code: &mut Instructions,
) {
    use Op::*;
    use Value::{Int, Ref};

    if signature.result == Some(Int) {
        *plan = IntLoop::sum(ops, signature, link);
        return;
    }
    let [Ref(dst), Ref(src), Int, extra @ ..] = signature.params.as_slice() else {
        return;
    };
    let Some(Component::Primitive(kind)) = link.classes.component(*dst) else {
        return;
    };
    if dst != src || !extra.iter().all(|v| *v == Int) || signature.result.is_some() {
        return;
    }
    // The loop must not reassign any parameter, admit alternate entries
    // or exit early. All of the scalar parameters occupy one slot each.
    let [
        (_, Constant(Number::Int(0))),
        (_, Store(Int, counter)),
        (head, Load(Int, test)),
        (_, Load(Int, count)),
        (
            _,
            Branch {
                target,
                comparison:
                    Comparison::Int {
                        instruction: W::I32GeS,
                        unary: false,
                    },
            },
        ),
        (_, Load(Ref(_), 0)),
        (_, Load(Int, dest_index)),
        body @ ..,
        (
            _,
            ArrayAccess {
                element: Element::Primitive(c),
                write: true,
            },
        ),
        (_, Increment(step, 1)),
        (_, Jump(back)),
        (exit, Return(None)),
    ] = ops
    else {
        return;
    };
    let opcode = if kind == b'Z' { b'B' } else { kind };
    let params = signature.params.len() as u16;
    if back != head
        || target != exit
        || *c != opcode
        || *counter != params
        || test != counter
        || dest_index != counter
        || step != counter
        || !(2..params).contains(count)
    {
        return;
    }
    // The first ten operations load the source element and destination
    // address. Defer the expression check until normal linkage and inlining.
    if kind == b'I'
        && !crate::wasm::split::enabled()
        && let [
            (_, Load(Ref(_), 1)),
            (_, Load(Int, src_index)),
            (
                _,
                ArrayAccess {
                    element: Element::Primitive(b'I'),
                    write: false,
                },
            ),
            expr @ ..,
        ] = body
        && src_index == counter
        && (1..=16).contains(&expr.len())
        && eligible(expr, 2, params)
    {
        *plan = Some(IntLoop {
            array: *dst,
            params: u32::from(params),
            count: Some(u32::from(*count)),
            kind: IntKind::Map,
            next: ops.len() - 4 - expr.len(),
            end: ops.len() - 4,
            expression: Vec::new(),
        });
        return;
    }
    if !extra.is_empty() {
        return;
    }
    let operation = match body {
        [
            (_, Load(Ref(_), 1)),
            (_, Load(Int, 3)),
            (
                _,
                ArrayAccess {
                    element: Element::Primitive(b),
                    write: false,
                },
            ),
        ] if kind != b'Z' && b == c => None,
        [
            (
                _,
                Duplicate {
                    width: 2,
                    beneath: 0,
                },
            ),
            (
                _,
                ArrayAccess {
                    element: Element::Primitive(a),
                    write: false,
                },
            ),
            (_, Load(Ref(_), 1)),
            (_, Load(Int, 3)),
            (
                _,
                ArrayAccess {
                    element: Element::Primitive(b),
                    write: false,
                },
            ),
            (_, Numeric { instructions, .. }),
            conversion @ ..,
        ] if a == c && b == c => {
            // javac narrows a compound update before the store. Packed array.set
            // already truncates to the same width. Reject any other conversion.
            match conversion {
                [] => {}
                [(_, Numeric { instructions, .. })]
                    if matches!(
                        (kind, instructions.as_slice()),
                        (b'B', [W::I32Extend8S])
                            | (b'S', [W::I32Extend16S])
                            | (b'C', [W::I32Const(65535), W::I32And])
                    ) => {}
                _ => return,
            }
            let [op] = instructions.as_slice() else {
                return;
            };
            if !matches!(
                (kind, op),
                (
                    b'I' | b'B' | b'C' | b'S',
                    W::I32Add | W::I32Mul | W::I32Sub | W::I32And | W::I32Or | W::I32Xor
                ) | (b'Z', W::I32And | W::I32Or | W::I32Xor)
                    | (
                        b'J',
                        W::I64Add | W::I64Mul | W::I64Sub | W::I64And | W::I64Or | W::I64Xor
                    )
                    | (b'F', W::F32Add | W::F32Mul | W::F32Sub | W::F32Div)
                    | (b'D', W::F64Add | W::F64Mul | W::F64Sub | W::F64Div)
            ) {
                return;
            }

            Some(op)
        }
        _ => return,
    };
    let cast = || W::RefCastNonNull(HeapType::Concrete(*dst));
    // Failed guards re-enter the original loop at i=0. In particular a
    // short second array must allow earlier stores to the first array.
    code.extend([
        W::LocalGet(2),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
    ]);
    for param in [0, 1] {
        code.extend([
            W::LocalGet(param),
            W::RefTestNonNull(HeapType::Concrete(*dst)),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(param),
            cast(),
            W::ArrayLen,
            W::LocalGet(2),
            W::I32LtU,
            W::BrIf(0),
        ]);
    }
    let Some(op) = operation else {
        // A bulk copy cannot yield between individual Java stores.
        code.extend([
            W::Call(link.single_threaded_scan()),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(0),
            cast(),
            W::I32Const(0),
            W::LocalGet(1),
            cast(),
            W::I32Const(0),
            W::LocalGet(2),
            W::ArrayCopy {
                array_type_index_dst: *dst,
                array_type_index_src: *src,
            },
            W::Return,
            W::End,
        ]);
        return;
    };
    let mut measured = None;
    if kind == b'I' && !crate::wasm::split::enabled() {
        let binary = match op {
            W::I32Add => Some(simd::BinOp::Add),
            W::I32Sub => Some(simd::BinOp::Sub),
            W::I32Mul => Some(simd::BinOp::Mul),
            _ => None,
        };
        if let Some(binary) = binary {
            let ticket = locals.fresh_i32();
            measured = Some(ticket);
            simd::parallel_int(link, code, ticket, 2, binary, |code| {
                for param in [0, 0, 1] {
                    code.extend([W::LocalGet(param), cast(), W::I32Const(0)]);
                }
            });
            code.push(W::If(BlockType::Empty));
            finish(link, ticket, code);
            code.extend([W::Return, W::End]);
        }
    }
    let i = locals.index(Location::Java(3), Int);
    code.extend([W::I32Const(0), W::LocalSet(i), W::Loop(BlockType::Empty)]);
    loops.push(code.len());
    code.extend([W::LocalGet(0), cast(), W::LocalGet(i)]);
    for param in [0, 1] {
        code.extend([
            W::LocalGet(param),
            cast(),
            W::LocalGet(i),
            Component::Primitive(kind).get(*dst),
        ]);
    }
    code.push(op.clone());
    if kind == b'Z' {
        code.extend([W::I32Const(1), W::I32And]);
    }
    code.extend([
        W::ArraySet(*dst),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(i),
        W::LocalGet(2),
        W::I32LtU,
        W::BrIf(0),
        W::End,
    ]);
    if let Some(ticket) = measured {
        finish(link, ticket, code);
    }
    code.extend([W::Return, W::End]);
}

fn eligible(expr: &[(usize, Op)], first: u16, params: u16) -> bool {
    use Op::*;
    expr.iter().all(|(_, op)| {
        matches!(op, Load(Value::Int, slot) if (first..params).contains(slot))
            || matches!(
                op,
                Constant(Number::Int(_))
                    | Numeric { .. }
                    | Call {
                        kind: CallKind::Static,
                        interface: false,
                        ..
                    }
            )
    })
}

enum IntKind {
    Map,
    Sum(W<'static>),
    Dot(W<'static>),
}

pub(super) struct IntLoop {
    array: u32,
    params: u32,
    count: Option<u32>, // None for src.length
    kind: IntKind,
    next: usize,
    end: usize,
    expression: Instructions,
}

impl IntLoop {
    // int total = seed; for (int i = 0; i < n; ++i) total += f(src[i]);
    // Verify both branch destinations and all accumulator/index slots.
    fn sum<R: Read + Seek>(
        ops: &[(usize, Op)],
        signature: &Signature,
        link: &Linker<R>,
    ) -> Option<Self> {
        use Op::*;
        use Value::{Int, Ref};
        let [Ref(array), extra @ ..] = signature.params.as_slice() else {
            return None;
        };
        let (dot, extra) = match extra {
            [Ref(rhs), tail @ ..] if rhs == array => (true, tail),
            _ => (false, extra),
        };
        let first = if dot { 2 } else { 1 };
        if crate::wasm::split::enabled()
            || !extra.iter().all(|v| *v == Int)
            || !matches!(
                link.classes.component(*array),
                Some(Component::Primitive(b'I'))
            )
        {
            return None;
        }
        let params = signature.params.len() as u16;
        let [(_, initial), (_, Store(Int, total)), rest @ ..] = ops else {
            return None;
        };
        let seed = match initial {
            Constant(Number::Int(n)) => W::I32Const(*n),
            Load(Int, i) if (first..params).contains(i) => W::LocalGet(u32::from(*i)),
            _ => return None,
        };
        // javac stores the array and length once for an enhanced for.
        let (enhanced, rest) = match rest {
            [
                (_, Load(Ref(_), 0)),
                (_, Store(Ref(_), array_slot)),
                (_, Load(Ref(_), load)),
                (_, ArrayLength),
                (_, Store(Int, len)),
                tail @ ..,
            ] if *array_slot == params + 1 && load == array_slot && *len == params + 2 => {
                (true, tail)
            }
            _ => (false, rest),
        };
        let [
            (_, Constant(Number::Int(0))),
            (_, Store(Int, index)),
            (head, Load(Int, test)),
            rest @ ..,
        ] = rest
        else {
            return None;
        };
        let (count, body) = match rest {
            [(_, Load(Int, i)), body @ ..] if enhanced && *i == params + 2 => (None, body),
            [(_, Load(Int, i)), body @ ..] if !enhanced && (first..params).contains(i) => {
                (Some(u32::from(*i)), body)
            }
            [(_, Load(Ref(_), 0)), (_, ArrayLength), body @ ..] if !enhanced => (None, body),
            _ => return None,
        };
        let [
            (
                _,
                Branch {
                    target,
                    comparison:
                        Comparison::Int {
                            instruction: W::I32GeS,
                            unary: false,
                        },
                },
            ),
            update @ ..,
            (_, Numeric { instructions, .. }),
            (_, Store(Int, write)),
            (_, Increment(step, 1)),
            (_, Jump(back)),
            (exit, Load(Int, result)),
            (_, Return(Some(Int))),
        ] = body
        else {
            return None;
        };
        let expr = match update {
            [
                (_, Load(Int, read)),
                (_, Load(Ref(_), 0)),
                (_, Load(Int, at)),
                (
                    _,
                    ArrayAccess {
                        element: Element::Primitive(b'I'),
                        write: false,
                    },
                ),
                expr @ ..,
            ] if !enhanced && read == total && at == index => expr,
            [
                (_, Load(Ref(_), src)),
                (_, Load(Int, at)),
                (
                    _,
                    ArrayAccess {
                        element: Element::Primitive(b'I'),
                        write: false,
                    },
                ),
                (_, Store(Int, item)),
                (_, Load(Int, read)),
                (_, Load(Int, value)),
                expr @ ..,
            ] if enhanced
                && *src == params + 1
                && at == index
                && *item == params + 4
                && item == value
                && read == total =>
            {
                expr
            }
            _ => return None,
        };
        // Only fold a second load with the very same induction variable.
        // The remaining affine expression operates on the wrapped product.
        let expr = if dot {
            let [
                (_, Load(Ref(_), 1)),
                (_, Load(Int, at)),
                (
                    _,
                    ArrayAccess {
                        element: Element::Primitive(b'I'),
                        write: false,
                    },
                ),
                (
                    _,
                    Numeric {
                        instructions: product,
                        ..
                    },
                ),
                tail @ ..,
            ] = expr
            else {
                return None;
            };
            if enhanced || at != index || !matches!(product.as_slice(), [W::I32Mul]) {
                return None;
            }
            tail
        } else {
            expr
        };
        let expected_index = if enhanced { params + 3 } else { params + 1 };
        if *total != params
            || *index != expected_index
            || test != index
            || step != index
            || write != total
            || result != total
            || head != back
            || target != exit
            || !matches!(instructions.as_slice(), [W::I32Add])
            || expr.len() > 16
            || !eligible(expr, first, params)
        {
            return None;
        }
        let end = ops.len() - 6;
        Some(Self {
            array: *array,
            params: u32::from(params),
            count,
            kind: if dot {
                IntKind::Dot(seed)
            } else {
                IntKind::Sum(seed)
            },
            next: end - expr.len(),
            end,
            expression: Vec::new(),
        })
    }

    pub(super) fn observe(&mut self, index: usize, unguarded: bool, emitted: &[W<'static>]) {
        if index == self.next && index < self.end && unguarded && !emitted.is_empty() {
            self.expression.extend_from_slice(emitted);
            self.next += 1;
        }
    }

    // The source element is the bottom operand. All operands above it
    // must come from literals or immutable scalar parameters. Build the
    // scale and bias once, before dispatch, without reading guest memory.
    fn coefficients(&self) -> Option<(Instructions, Instructions)> {
        if let Some((a, b)) = leaf::coefficients(&self.expression) {
            return Some((vec![W::I32Const(a)], vec![W::I32Const(b)]));
        }
        let first = if matches!(self.kind, IntKind::Sum(_)) {
            1
        } else {
            2
        };
        let mut scale = vec![W::I32Const(1)];
        let mut bias = vec![W::I32Const(0)];
        let mut operands: Vec<Instructions> = Vec::new();
        let mut saved = None;
        for op in &self.expression {
            match op {
                W::I32Const(_) => operands.push(vec![op.clone()]),
                W::LocalGet(slot) if (first..self.params).contains(slot) => {
                    operands.push(vec![op.clone()]);
                }
                // An inlined three-argument leaf saves its last argument
                // while applying the first operation. Never reuse a Java
                // parameter or read a local defined outside this expression.
                W::LocalSet(slot) if *slot >= self.params && saved.is_none() => {
                    saved = Some((*slot, operands.pop()?));
                }
                W::LocalGet(slot) => {
                    let (local, value) = saved.take()?;
                    if *slot != local {
                        return None;
                    }
                    operands.push(value);
                }
                W::I32Add | W::I32Sub | W::I32Mul | W::I32Shl => {
                    let rhs = operands.pop()?;
                    if let Some(lhs) = operands.last_mut() {
                        lhs.extend(rhs);
                        lhs.push(op.clone());
                    } else {
                        if matches!(op, W::I32Mul | W::I32Shl) {
                            scale.extend_from_slice(&rhs);
                            scale.push(op.clone());
                        }
                        bias.extend(rhs);
                        bias.push(op.clone());
                    }
                }
                _ => return None,
            }
        }
        (operands.is_empty() && saved.is_none()).then_some((scale, bias))
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        link: &mut Linker<R>,
        locals: &mut Locals,
        ticket: u32,
    ) -> Option<Instructions> {
        use crate::wasm::archive_runtime::parallel_int::GRAIN;
        if self.next != self.end {
            return None;
        }
        let (scale, bias) = self.coefficients()?;
        let heap = HeapType::Concrete(self.array);
        let mut code = vec![W::Block(BlockType::Empty)];
        let count = self.count.unwrap_or_else(|| {
            let len = locals.fresh_i32();
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(heap),
                W::I32Eqz,
                W::BrIf(0),
                W::LocalGet(0),
                W::RefCastNonNull(heap),
                W::ArrayLen,
                W::LocalSet(len),
            ]);
            len
        });
        code.extend([
            W::LocalGet(count),
            W::I32Const((2 * GRAIN) as i32),
            W::I32LtS,
            W::BrIf(0),
        ]);
        let arrays = if matches!(self.kind, IntKind::Sum(_)) {
            1
        } else {
            2
        };
        // Keep guard branches outside both result-producing paths.
        for param in 0..arrays {
            if self.count.is_some() || param != 0 {
                code.extend([
                    W::LocalGet(param),
                    W::RefTestNonNull(heap),
                    W::I32Eqz,
                    W::BrIf(0),
                ]);
            }
        }
        if let IntKind::Sum(seed) | IntKind::Dot(seed) = &self.kind
            && let Some(guard) = link.thread_compute_guard()
        {
            let job = locals.fresh_i32();
            code.extend(guard);
            code.push(W::If(BlockType::Empty));
            for param in 0..arrays {
                code.extend([W::LocalGet(param),W::RefCastNonNull(heap)]);
            }
            if arrays == 1 {
                code.push(W::RefNull(super::super::arrays::ARRAY_HEAP));
            }
            code.extend([
                W::LocalGet(count), W::Call(link.import(Import::ThreadReduce)),
                W::LocalTee(job), W::If(BlockType::Empty),
            ]);
            code.extend(link.thread_compute_wait(job));
            code.extend_from_slice(&scale);
            code.extend([W::I32Mul,W::LocalGet(count)]);
            code.extend_from_slice(&bias);
            code.extend([W::I32Mul,W::I32Add,seed.clone(),W::I32Add,W::Return,W::End,W::End]);
        }
        code.extend([W::Call(link.single_threaded_scan()),W::I32Eqz,W::BrIf(0)]);
        let operands = code.len();
        for param in 0..arrays {
            code.extend([W::LocalGet(param), W::RefCastNonNull(heap)]);
        }
        code.push(W::LocalGet(count));
        let dot = matches!(self.kind, IntKind::Dot(_));
        if let IntKind::Sum(seed) | IntKind::Dot(seed) = self.kind {
            // In Z/2^32, sum(a*x+b) = a*sum(x)+n*b even on overflow.
            let subtotal = locals.fresh_i32();
            let guard = link.compute_guard();
            if let Some(guard) = &guard {
                let arguments = code.split_off(operands);
                code.extend_from_slice(guard);
                code.push(W::If(BlockType::Result(ValType::I32)));
                code.extend_from_slice(&arguments[..arguments.len() - 1]);
                if !dot {
                    code.push(W::RefNull(super::super::arrays::ARRAY_HEAP));
                }
                code.extend([
                    W::LocalGet(count),
                    W::Call(link.import(Import::ServletReduce)),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                    W::If(BlockType::Result(ValType::I32)),
                    W::Suspend(super::super::threads::scheduler::PAUSE),
                    W::Call(link.import(Import::ServletSubtotal)),
                    W::Else,
                ]);
                code.extend(arguments);
            }
            code.extend([
                W::Call(link.import(if dot {
                    Import::TimedParallelIntDot
                } else {
                    Import::TimedParallelIntSum
                })),
                W::LocalSet(subtotal),
            ]);
            committed(ticket, &mut code);
            code.extend([
                W::I32Eqz,
                W::BrIf(u32::from(guard.is_some())),
                W::LocalGet(subtotal),
            ]);
            if guard.is_some() {
                code.push(W::End);
            }
            code.extend(scale);
            code.extend([W::I32Mul, W::LocalGet(count)]);
            code.extend(bias);
            code.extend([W::I32Mul, W::I32Add, seed, W::I32Add]);
            finish(link, ticket, &mut code);
            code.push(W::Return);
            trace_optimization(if dot { "int-dot" } else { "int-sum" });
        } else {
            code.extend(scale);
            code.extend(bias);
            code.push(W::Call(link.import(Import::TimedParallelIntMap)));
            committed(ticket, &mut code);
            code.push(W::If(BlockType::Empty));
            finish(link, ticket, &mut code);
            code.extend([W::Return, W::End]);
            trace_optimization("int-map");
        }
        code.push(W::End);
        Some(code)
    }
}
