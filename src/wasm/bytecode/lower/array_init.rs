//! Lower a bounded array initialization directly inside its original
//! exception region. Avoid returning to the bytecode dispatcher per
//! iteration. Null arrays and negative starts retain the Java path.
use super::*;
use crate::java::classfile::Number;

pub(super) fn emit<R: Read + Seek>(
    ops: &[(usize, Op)],
    frame: &Frame,
    locals: &mut Locals,
    link: &Linker<R>,
    code: &mut Instructions,
    loops: &mut Vec<usize>,
) -> Option<()> {
    use Op::*;
    let [
        (head, Load(Value::Int, index)),
        (_, Load(Value::Ref(_), array)),
        (_, ArrayLength),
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
        rest @ ..,
    ] = ops
    else {
        return None;
    };
    let size = rest.iter().take(32).position(|(pc, _)| pc == target)?;
    let [
        (_, Load(Value::Ref(_), dest)),
        (_, Load(Value::Int, i)),
        expr @ ..,
        (
            _,
            ArrayAccess {
                element: Element::Primitive(kind),
                write: true,
            },
        ),
        (_, Increment(next, 1)),
        (_, Jump(back)),
    ] = &rest[..size]
    else {
        return None;
    };
    if head != back || index != i || index != next || array != dest {
        return None;
    }
    let Value::Ref(heap) = frame.locals.get(*array as usize)?.as_ref()? else {
        return None;
    };
    let Some(Component::Primitive(k @ (b'Z' | b'B' | b'C' | b'S' | b'I'))) =
        link.classes.component(*heap)
    else {
        return None;
    };
    if k != *kind && !(k == b'Z' && *kind == b'B') {
        return None;
    }
    let mut value = vec![];
    let mut depth = 0usize;
    for (_, op) in expr {
        match op {
            Load(Value::Int, slot) => {
                value.push(W::LocalGet(locals.index(Location::Java(*slot), Value::Int)));
                depth += 1;
            }
            Constant(Number::Int(c)) => {
                value.push(W::I32Const(*c));
                depth += 1;
            }
            Numeric {
                left: Value::Int,
                right,
                output: Value::Int,
                instructions,
            } => {
                if !matches!(right, None | Some(Value::Int))
                    || !instructions.iter().all(|op| {
                        matches!(
                            op,
                            W::I32Const(_)
                                | W::I32Add
                                | W::I32Sub
                                | W::I32Mul
                                | W::I32Or
                                | W::I32And
                                | W::I32Xor
                                | W::I32Shl
                                | W::I32ShrS
                                | W::I32ShrU
                                | W::I32Extend8S
                                | W::I32Extend16S
                        )
                    })
                {
                    return None;
                }
                depth = depth.checked_sub(usize::from(right.is_some()))?;
                if depth == 0 {
                    return None;
                }
                value.extend_from_slice(instructions);
            }
            _ => return None,
        }
    }
    if depth != 1 {
        return None;
    }
    if k == b'Z' {
        value.extend([W::I32Const(1), W::I32And]);
    }
    let source = locals.index(Location::Java(*array), Value::Ref(OBJECT));
    let counter = locals.index(Location::Java(*index), Value::Int);
    let data = locals.fresh_typed_ref(*heap);
    let limit = locals.fresh_i32();
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(source),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(source),
        W::RefCastNonNull(HeapType::Concrete(*heap)),
        W::LocalTee(data),
        W::ArrayLen,
        W::LocalSet(limit),
        W::Loop(BlockType::Empty),
    ]);
    loops.push(code.len());
    code.extend([
        W::LocalGet(counter),
        W::LocalGet(limit),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(data),
        W::LocalGet(counter),
    ]);
    code.extend(value);
    code.extend([
        W::ArraySet(*heap),
        W::LocalGet(counter),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(counter),
        W::Br(0),
        W::End,
        W::End,
    ]);
    trace_optimization("array-init");
    Some(())
}
