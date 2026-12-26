//! Inline a short, non-throwing base case at direct private self calls.
//! Bail out before effects when a null check or arena growth needs the
//! original Java frame. The recursive path retains the real call.
use super::*;

pub(super) fn expand<R: Read + Seek>(
    current: &MethodRef,
    signature: &Signature,
    link: &mut Linker<R>,
    locals: &mut Locals,
    code: &mut Instructions,
    lines: &mut [(usize, i32)],
) -> Option<()> {
    let result = signature.result?.wasm();
    let [
        W::Block(BlockType::Empty),
        W::Block(BlockType::Empty),
        rest @ ..,
    ] = code.as_slice()
    else {
        return None;
    };
    let end = rest.iter().position(|op| matches!(op, W::Return))?;
    if end > 72 || !matches!(rest.get(end + 1), Some(W::End)) {
        return None;
    }
    let sites: Vec<_> = code
        .iter()
        .enumerate()
        .filter_map(|(pc, op)| match op {
            W::Call(f) if link.recursive_target(*f, current) => Some((pc, *f)),
            _ => None,
        })
        .collect();
    if sites.is_empty() || sites.len() > 4 {
        return None;
    }
    let base = locals.params + locals.extra.len() as u32;
    let mut taken = vec![false; base as usize];
    taken[..locals.params as usize].fill(true);
    let mut body: Instructions = (0..locals.params)
        .rev()
        .map(|i| W::LocalSet(base + i))
        .collect();
    body.extend([
        W::Block(BlockType::Result(result)),
        W::Block(BlockType::Empty),
    ]);
    let mut inputs = &rest[..end];
    let mut tested = false;
    let mut committed = false;
    let mut growth = false;
    while let Some((op, tail)) = inputs.split_first() {
        inputs = tail;
        match op {
            W::LocalGet(i) if *taken.get(*i as usize)? => body.push(W::LocalGet(base + i)),
            W::LocalTee(i) | W::LocalSet(i) if *i >= locals.params => {
                taken[*i as usize] = true;
                body.push(if matches!(op, W::LocalTee(_)) {
                    W::LocalTee(base + i)
                } else {
                    W::LocalSet(base + i)
                });
            }
            W::BrIf(1) if !tested && !committed && matches!(tail.first(), Some(W::End)) => {
                inputs = &tail[1..];
                tested = true;
                body.push(W::BrIf(0));
            }
            W::If(BlockType::Empty) if !committed => {
                let at = tail.iter().position(|op| matches!(op, W::End))?;
                let guard = &tail[..at];
                match guard {
                    [W::LocalGet(_), W::Call(f)] if tested && link.is_arena_growth(*f) => {
                        growth = true
                    }
                    [.., W::Throw(_)]
                        if guard.iter().all(|v| {
                            matches!(
                                v,
                                W::I32Const(_) | W::Call(_) | W::Throw(_) | W::StructNewDefault(_)
                            )
                        }) => {}
                    _ => return None,
                }
                inputs = &tail[at + 1..];
                body.push(W::BrIf(0));
            }
            W::GlobalGet(g) if link.arena_bound(*g) => body.push(op.clone()),
            W::GlobalSet(g) if growth && !committed && link.arena_cursor(*g) => {
                committed = true;
                body.push(op.clone());
            }
            W::I32Store(_) | W::I64Store(_) if committed => body.push(op.clone()),
            W::I32Load(_)
            | W::I64Load(_)
            | W::I31GetU
            | W::RefCastNonNull(_)
            | W::RefI31
            | W::RefIsNull
            | W::TypedSelect(_)
            | W::I32Const(_)
            | W::I64Const(_)
            | W::RefNull(_)
            | W::I32Eqz
            | W::I32Eq
            | W::I32Ne
            | W::I32GtU
            | W::I32GtS
            | W::I32GeS
            | W::I32LtS
            | W::I32LeS
            | W::I32Add
            | W::I32Sub
            | W::I32Mul
            | W::I64Add
            | W::I64Sub
            | W::I64Mul => body.push(op.clone()),
            _ => return None,
        }
    }
    if !tested {
        return None;
    }
    body.extend([W::Br(1), W::End]);
    body.extend((0..locals.params).map(|i| W::LocalGet(base + i)));
    let extras = locals.extra.len();
    locals
        .extra
        .extend(signature.params.iter().map(|v| v.wasm()));
    locals.extra.extend_from_within(..extras);
    for (pc, f) in sites.into_iter().rev() {
        for (pos, _) in lines.iter_mut() {
            if *pos > pc {
                *pos += body.len() + 1;
            }
        }
        code.splice(pc..=pc, body.iter().cloned().chain([W::Call(f), W::End]));
    }
    trace_optimization("recursive-leaf");
    Some(())
}
