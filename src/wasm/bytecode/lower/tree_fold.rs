//! Deforestation for a private recursive factory immediately consumed by
//! a pure fold. Each constructor argument becomes either an integer field
//! or the folded value of a child. No object identity survives the pair.
use super::*;
use crate::java::classfile::{Number, PRIVATE, STATIC, SYNCHRONIZED};

type Ops = [(usize, Op)];

fn operations(file: &ClassFile, method: &MethodRef) -> Option<Vec<(usize, Op)>> {
    let m = file
        .methods
        .iter()
        .find(|m| m.name == method.name && m.descriptor == method.descriptor)?;
    if m.access & (STATIC | PRIVATE | SYNCHRONIZED) != STATIC | PRIVATE {
        return None;
    }
    let body = m.code.as_ref()?;
    if !body.handlers.is_empty() || body.bytes.len() > 256 {
        return None;
    }
    decode::instructions(file, &body.bytes).ok()
}

fn split(ops: &Ops, target: usize) -> Option<(&Ops, &Ops)> {
    let pos = ops.iter().position(|(offset, _)| *offset == target)?;
    Some(ops.split_at(pos))
}

fn binary(op: &Op) -> Option<W<'static>> {
    let Op::Numeric { instructions, .. } = op else {
        return None;
    };
    let [
        v @ (W::I32Add
        | W::I32Sub
        | W::I32Mul
        | W::I32Or
        | W::I32And
        | W::I32Xor
        | W::I32Shl
        | W::I32ShrS
        | W::I32ShrU),
    ] = instructions.as_slice()
    else {
        return None;
    };
    Some(v.clone())
}

enum Arg {
    Scalar(Instructions),
    Empty,
    Child(Instructions),
}

struct Pair<'a> {
    build: &'a MethodRef,
    fold: &'a MethodRef,
    shape: &'a ClassFile,
    arity: usize,
    depth: u16,
    function: u32,
}

impl Pair<'_> {
    fn construct(&self, ops: &Ops) -> Option<Vec<Arg>> {
        let [
            (_, Op::New { name, .. }),
            (
                _,
                Op::Duplicate {
                    width: 1,
                    beneath: 0,
                },
            ),
            args @ ..,
            (
                _,
                Op::Call {
                    kind: CallKind::Special,
                    method,
                    interface: false,
                    ..
                },
            ),
            (_, Op::Return(Some(Value::Ref(_)))),
        ] = ops
        else {
            return None;
        };
        if name != &self.shape.name
            || method.class != *name
            || method.name != "<init>"
            || !self.shape.methods.iter().any(|m| {
                m.name == method.name
                    && m.descriptor == method.descriptor
                    && m.access & PRIVATE == 0
            })
        {
            return None;
        }
        let mut stack = Vec::new();
        for (_, op) in args {
            let arg = match op {
                Op::Null => Arg::Empty,
                Op::Constant(Number::Int(n)) => Arg::Scalar(vec![W::I32Const(*n)]),
                Op::Load(Value::Int, i) if (*i as usize) < self.arity => {
                    Arg::Scalar(vec![W::LocalGet(*i as u32)])
                }
                Op::Call {
                    kind: CallKind::Static,
                    method,
                    interface: false,
                    ..
                } if method == self.build => {
                    let mut code = vec![];
                    for (i, param) in stack
                        .split_off(stack.len().checked_sub(self.arity)?)
                        .into_iter()
                        .enumerate()
                    {
                        let Arg::Scalar(expr) = param else {
                            return None;
                        };
                        // Each recursive edge must decrease the same counter.
                        if i == self.depth as usize
                            && !matches!(expr.as_slice(),[W::LocalGet(p),W::I32Const(1),W::I32Sub] if *p==i as u32)
                        {
                            return None;
                        }
                        code.extend(expr);
                    }
                    code.push(W::Call(self.function));
                    Arg::Child(code)
                }
                _ => {
                    let Arg::Scalar(rhs) = stack.pop()? else {
                        return None;
                    };
                    let Arg::Scalar(mut lhs) = stack.pop()? else {
                        return None;
                    };
                    lhs.extend(rhs);
                    lhs.push(binary(op)?);
                    Arg::Scalar(lhs)
                }
            };
            stack.push(arg);
        }
        if stack.len() != self.shape.fields.len() {
            return None;
        }
        for (arg, field) in stack.iter().zip(&self.shape.fields) {
            if field.access & PRIVATE != 0
                || field.descriptor
                    != match arg {
                        Arg::Scalar(_) => "I".to_owned(),
                        _ => format!("L{name};"),
                    }
            {
                return None;
            }
        }
        Some(stack)
    }

    fn reduce(&self, mut ops: &Ops, args: &[Arg], code: &mut Instructions) -> Option<()> {
        let mut height = 0usize;
        let mut read = vec![false; args.len()];
        while let Some(((_, op), tail)) = ops.split_first() {
            ops = tail;
            match op {
                Op::Return(Some(Value::Int)) if height == 1 && tail.is_empty() => {
                    code.push(W::Return);
                    return Some(());
                }
                Op::Constant(Number::Int(n)) => code.push(W::I32Const(*n)),
                Op::Load(Value::Ref(_), 0) => {
                    let [
                        (
                            _,
                            Op::Field {
                                field,
                                is_static: false,
                                write: false,
                                ..
                            },
                        ),
                        rest @ ..,
                    ] = tail
                    else {
                        return None;
                    };
                    let i = self.shape.fields.iter().position(|f| {
                        field.class == self.shape.name
                            && f.name == field.name
                            && f.descriptor == field.descriptor
                    })?;
                    ops = rest;
                    let expr = match &args[i] {
                        Arg::Empty => return None,
                        Arg::Scalar(v) => v,
                        Arg::Child(v) => {
                            let [
                                (
                                    _,
                                    Op::Call {
                                        method,
                                        kind: CallKind::Static,
                                        interface: false,
                                        ..
                                    },
                                ),
                                after @ ..,
                            ] = rest
                            else {
                                return None;
                            };
                            if method != self.fold || read[i] {
                                return None;
                            }
                            read[i] = true;
                            ops = after;
                            v
                        }
                    };
                    code.extend_from_slice(expr);
                }
                _ => {
                    if height < 2 {
                        return None;
                    }
                    code.push(binary(op)?);
                    height -= 2;
                }
            }
            height += 1;
        }
        None
    }
}

pub(in crate::wasm::bytecode) fn synthesize<R: Read + Seek>(
    link: &Linker<R>,
    producer: u32,
    consumer: u32,
    function: u32,
) -> Option<(Signature, Body)> {
    let build = link.ordinary_target(producer)?;
    let fold = link.ordinary_target(consumer)?;
    if build.class != fold.class {
        return None;
    }
    let (params, node) = build.descriptor.strip_prefix('(')?.split_once(")L")?;
    let node = node.strip_suffix(';')?;
    let layout = link.arena_class_by_name(node)?;
    if !layout.all_fields_final
        || !(1..=8).contains(&params.len())
        || !params.bytes().all(|c| c == b'I')
        || fold.descriptor != format!("(L{node};)I")
        || link.classes.system_loader().is_some()
    {
        return None;
    }
    let owner = link.classes.loaded(&build.class)?;
    if link.agent_searchable(owner) || link.classes.defined_identity(owner).is_some() {
        return None;
    }
    let file = link.classes.file(owner)?;
    let shape = link.classes.file(link.classes.loaded(node)?)?;
    if file.name.rsplit_once('/').map(|v| v.0) != node.rsplit_once('/').map(|v| v.0) {
        return None;
    }
    let factory = operations(&file, build)?;
    let reader = operations(&file, fold)?;
    let [
        (_, Op::Load(Value::Int, depth)),
        (
            _,
            Op::Branch {
                comparison:
                    Comparison::Int {
                        instruction: W::I32Ne,
                        unary: true,
                    },
                target,
            },
        ),
        branches @ ..,
    ] = factory.as_slice()
    else {
        return None;
    };
    if *depth as usize >= params.len() {
        return None;
    }
    let pair = Pair {
        build,
        fold,
        shape: &shape,
        arity: params.len(),
        depth: *depth,
        function,
    };
    let (base, next) = split(branches, *target)?;
    let base = pair.construct(base)?;
    let next = pair.construct(next)?;
    let [
        (_, Op::Load(Value::Ref(_), 0)),
        (
            _,
            Op::Field {
                field,
                is_static: false,
                write: false,
                ..
            },
        ),
        (
            _,
            Op::Branch {
                comparison:
                    Comparison::Reference {
                        equal: false,
                        unary: true,
                    },
                target,
            },
        ),
        branches @ ..,
    ] = reader.as_slice()
    else {
        return None;
    };
    let test = shape.fields.iter().position(|f| {
        field.class == shape.name && field.name == f.name && field.descriptor == f.descriptor
    })?;
    if !matches!(base[test], Arg::Empty)
        || !matches!(next[test], Arg::Child(_))
        || base.iter().any(|v| matches!(v, Arg::Child(_)))
    {
        return None;
    }
    let (leaf, branch) = split(branches, *target)?;
    let fanout = next.iter().filter(|v| matches!(v, Arg::Child(_))).count();
    // Leave unbounded recursion and very large allocations on the original
    // paths, including stack overflow, growth and exception diagnostics.
    let mut bytes = layout.size as usize;
    let mut max = 0;
    while max < 32 && bytes <= ((16 << 20) - layout.size as usize) / fanout {
        bytes = bytes * fanout + layout.size as usize;
        max += 1;
    }
    let mut code = vec![
        W::LocalGet(*depth as u32),
        W::I32Const(max),
        W::I32GtU,
        W::If(BlockType::Empty),
    ];
    code.extend((0..params.len() as u32).map(W::LocalGet));
    code.extend([
        W::Call(producer),
        W::Call(consumer),
        W::Return,
        W::End,
        W::LocalGet(*depth as u32),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    pair.reduce(leaf, &base, &mut code)?;
    code.push(W::End);
    pair.reduce(branch, &next, &mut code)?;
    code.push(W::End);
    Some((
        Signature {
            params: vec![Value::Int; params.len()],
            result: Some(Value::Int),
        },
        Body::new([], code),
    ))
}

// Only a straight-line direct use, or a single-use temporary separated
// by local reads. Keep instruction positions stable for trace metadata.
pub(super) fn replace<R: Read + Seek>(
    link: &mut Linker<R>,
    locals: &mut Locals,
    code: &mut Instructions,
) {
    for start in 0..code.len() {
        let W::Call(producer) = code[start] else {
            continue;
        };
        let Some(build) = link.ordinary_target(producer) else {
            continue;
        };
        if link
            .arena_method_allocs(&build.class, &build.name, &build.descriptor)
            .is_none()
        {
            continue;
        }
        let (last, temp) = match &code[start + 1..] {
            [W::Call(_), ..] => (start + 1, None),
            [W::LocalSet(i), rest @ ..] => {
                let Some(n) = rest
                    .iter()
                    .take_while(|op| matches!(op, W::LocalGet(_)))
                    .position(|op| matches!(op,W::LocalGet(j) if j==i))
                else {
                    continue;
                };
                if code
                    .iter()
                    .filter(|v| matches!(v,W::LocalGet(j) if j==i))
                    .count()
                    != 1
                {
                    continue;
                }
                (start + 3 + n, Some(*i))
            }
            _ => continue,
        };
        let Some(&W::Call(consumer)) = code.get(last) else {
            continue;
        };
        if synthesize(link, producer, consumer, 0).is_none() {
            continue;
        }
        code[start] = W::Call(link.tree_fold(producer, consumer));
        if temp.is_some() {
            let result = locals.fresh_i32();
            code[start + 1] = W::LocalSet(result);
            code[last - 1] = W::LocalGet(result);
        }
        code[last] = W::Nop;
        trace_optimization("tree-fold");
    }
}
