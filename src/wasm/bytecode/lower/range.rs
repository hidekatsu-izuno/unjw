//! Extract an associative integer reduction over an index range. Only accept a complete
//! method with one induction variable and an accumulator used only by the fold.
use super::*;
use crate::java::classfile::Number;
use crate::wasm::archive_runtime::parallel_int::{self as abi, range as op};

pub(super) struct Plan {
    count: u32,
    combine: W<'static>,
    seed: W<'static>,
    index: u16,
    next: usize,
    end: usize,
    expression: Instructions,
}

impl Plan {
    pub(super) fn recognize(ops: &[(usize, Op)], signature: &Signature) -> Option<Self> {
        use Op::*;
        use Value::Int;
        if crate::wasm::split::enabled()
            || signature.result != Some(Int)
            || !signature.params.iter().all(|v| *v == Int)
        {
            return None;
        }
        let params = signature.params.len() as u16;
        let [
            (_, initial),
            (_, Store(Int, total)),
            (_, Constant(Number::Int(0))),
            (_, Store(Int, index)),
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
            (_, Load(Int, read)),
            expr @ ..,
            (_, Numeric { instructions, .. }),
            (_, Store(Int, write)),
            (_, Increment(step, 1)),
            (_, Jump(back)),
            (exit, Load(Int, result)),
            (_, Return(Some(Int))),
        ] = ops
        else {
            return None;
        };
        if *total != params
            || *index != params + 1
            || test != index
            || step != index
            || read != total
            || write != total
            || result != total
            || *count >= params
            || head != back
            || exit != target
            || !matches!(instructions.as_slice(), [W::I32Add | W::I32Sub | W::I32Mul | W::I32And | W::I32Or | W::I32Xor])
            || !(1..=16).contains(&expr.len())
            || !expr.iter().all(|(_, op)| match op {
                Load(Int, i) => i == index || *i < params,
                Constant(Number::Int(_))
                | Numeric { .. }
                | Call {
                    kind: CallKind::Static,
                    interface: false,
                    ..
                } => true,
                _ => false,
            })
        {
            return None;
        }
        let seed = match initial {
            Constant(Number::Int(n)) => W::I32Const(*n),
            Load(Int, i) if *i < params => W::LocalGet(u32::from(*i)),
            _ => return None,
        };
        Some(Self {
            count: u32::from(*count),
            combine: instructions[0].clone(),
            seed,
            index: *index,
            next: 8,
            end: 8 + expr.len(),
            expression: Vec::new(),
        })
    }

    pub(super) fn observe(&mut self, index: usize, unguarded: bool, emitted: &[W<'static>]) {
        if self.next == index && index < self.end && unguarded && !emitted.is_empty() {
            self.expression.extend_from_slice(emitted);
            self.next += 1;
        }
    }

    // Prove that f(i) is affine over Java's wrapping int arithmetic. Only
    // captured, unguarded Wasm operations can participate. In particular,
    // calls, memory loads and operations that might throw are excluded.
    fn affine_sum(&self, index: u32, locals: &mut Locals) -> Option<Instructions> {
        if !matches!(self.combine, W::I32Add | W::I32Sub) {
            return None;
        }
        let mut dependent = Vec::new();
        for op in &self.expression {
            match *op {
                W::LocalGet(slot) if slot == index => dependent.push(true),
                W::LocalGet(slot) if slot < locals.params => dependent.push(false),
                W::I32Const(_) => dependent.push(false),
                _ => {
                    let right = dependent.pop()?;
                    let left = dependent.pop()?;
                    match op {
                        W::I32Add | W::I32Sub => {}
                        W::I32Mul if !left || !right => {}
                        W::I32Shl if !right => {}
                        _ => return None,
                    }
                    dependent.push(left || right);
                }
            }
        }
        if dependent.len() != 1 {
            return None;
        }
        let evaluate = |i| self.expression.iter().map(move |op| match op {
            W::LocalGet(slot) if *slot == index => W::I32Const(i),
            _ => op.clone(),
        });
        // sum = n*f(0) + (f(1)-f(0))*n*(n-1)/2. Divide the exact
        // 64-bit product before truncating. All other arithmetic wraps.
        let base = locals.fresh_i32();
        let mut code = vec![
            self.seed.clone(),
            W::LocalGet(self.count),
            W::I32Const(0),
            W::I32LeS,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(0),
            W::Else,
        ];
        code.extend(evaluate(0));
        code.extend([W::LocalTee(base), W::LocalGet(self.count), W::I32Mul]);
        code.extend(evaluate(1));
        code.extend([
            W::LocalGet(base),
            W::I32Sub,
            W::LocalGet(self.count),
            W::I64ExtendI32U,
            W::LocalGet(self.count),
            W::I32Const(1),
            W::I32Sub,
            W::I64ExtendI32U,
            W::I64Mul,
            W::I64Const(1),
            W::I64ShrU,
            W::I32WrapI64,
            W::I32Mul,
            W::I32Add,
            W::End,
            self.combine.clone(),
            W::Return,
        ]);
        Some(code)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        link: &mut Linker<R>,
        locals: &mut Locals,
        ticket: u32,
    ) -> Option<Instructions> {
        if self.next != self.end || self.expression.len() > 15 {
            return None;
        }
        let index = locals.index(Location::Java(self.index), Value::Int);
        if let Some(code) = self.affine_sum(index, locals) {
            trace_optimization("int-affine-sum");
            return Some(code);
        }
        let mut args = Vec::new();
        let fold = match self.combine {
            W::I32Add => op::Fold::Add,
            W::I32Mul => op::Fold::Mul,
            W::I32And => op::Fold::And,
            W::I32Or => op::Fold::Or,
            W::I32Xor => op::Fold::Xor,
            _ => return None,
        };
        let mut program = (fold as u64) << op::TAG_SHIFT;
        let mut depth = 0usize;
        let mut uses_index = false;
        for (i, instruction) in self.expression.into_iter().enumerate() {
            let symbol = match instruction {
                W::LocalGet(slot) if slot == index => {
                    uses_index = true;
                    depth += 1;
                    op::INDEX
                }
                W::I32Const(_) | W::LocalGet(_) => {
                    if matches!(instruction,W::LocalGet(slot) if slot>=locals.params)
                        || args.len() == 4
                    {
                        return None;
                    }
                    depth += 1;
                    args.push(instruction);
                    op::FIRST + (args.len() - 1) as u64
                }
                _ => {
                    if depth < 2 {
                        return None;
                    }
                    depth -= 1;
                    match instruction {
                        W::I32Add => op::ADD,
                        W::I32Sub => op::SUB,
                        W::I32Mul => op::MUL,
                        W::I32And => op::AND,
                        W::I32Or => op::OR,
                        W::I32Xor => op::XOR,
                        W::I32Shl => op::SHL,
                        W::I32ShrS => op::SHR,
                        W::I32ShrU => op::USHR,
                        _ => return None,
                    }
                }
            };
            program |= symbol << (4 * i);
        }
        if depth != 1 || !uses_index {
            return None;
        }
        args.resize(4, W::I32Const(0));
        let subtotal = locals.fresh_i32();
        let mut code = vec![
            W::Block(BlockType::Empty),
            W::LocalGet(self.count),
            W::I32Const((2 * abi::GRAIN) as i32),
            W::I32LtS,
            W::BrIf(0),
        ];
        let mut operands = vec![W::I64Const(program as i64), W::LocalGet(self.count)];
        operands.extend_from_slice(&args);
        // With only primitive inputs a peer Java thread can run on the
        // owning Store while the range is evaluated on another CPU.
        if let Some(guard) = link.thread_compute_guard() {
            let job = locals.fresh_i32();
            code.extend(guard);
            code.push(W::If(BlockType::Empty));
            code.extend_from_slice(&operands);
            code.extend([
                W::Call(link.import(Import::ThreadRangeSubmit)),
                W::LocalTee(job),
                W::If(BlockType::Empty),
            ]);
            code.extend(link.thread_compute_wait(job));
            code.extend([
                self.seed.clone(),
                self.combine.clone(),
                W::Return,
                W::End, W::End,
            ]);
        }
        code.extend([W::Call(link.single_threaded_scan()), W::I32Eqz, W::BrIf(0)]);
        if let Some(guard) = link.compute_guard() {
            code.extend(guard);
            code.push(W::If(BlockType::Empty));
            code.extend_from_slice(&operands);
            code.extend([
                W::Call(link.import(Import::ServletRange)),
                W::If(BlockType::Empty),
                W::Suspend(super::super::threads::scheduler::PAUSE),
                W::Call(link.import(Import::ServletSubtotal)),
                self.seed.clone(),
                self.combine.clone(),
                W::Return,
                W::End,
                W::End,
            ]);
        }
        code.extend(operands);
        code.extend([
            W::Call(link.import(Import::TimedIntRange)),
            W::LocalSet(subtotal),
        ]);
        array_loop::committed(ticket, &mut code);
        // Use the same kernel on the owning thread when the CPU budget
        // is exhausted or when measuring a single-threaded trial.
        let cursor = locals.fresh_i32();
        let lanes = locals.fresh_v128();
        let kernel = crate::wasm::archive_runtime::range_kernel::emit(
            program, cursor, self.count, subtotal, lanes, &args,
        )?;
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::LocalSet(cursor),
        ]);
        code.extend(kernel);
        code.extend([W::End, self.seed, W::LocalGet(subtotal), self.combine]);
        array_loop::finish(link, ticket, &mut code);
        code.extend([W::Return, W::End]);
        trace_optimization("int-range");
        Some(code)
    }
}
