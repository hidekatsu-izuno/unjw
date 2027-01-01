//! Inline String reads in code point scans, retaining the original
//! call on null or out of range inputs.
use super::*;

pub(super) fn inline<R: Read + Seek>(
    offset: usize,
    method: &MethodRef,
    function: u32,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<()> {
    if crate::wasm::split::enabled() {
        return None;
    }
    let point = match (method.name.as_str(), method.descriptor.as_str()) {
        // Allow the existing producer/length fusion pass to run first.
        ("length", "()I") if !matches!(code.last(), Some(W::Call(_))) => false,
        ("codePointAt", "(I)I") => true,
        _ => return None,
    };
    let string = link.classes.loaded(&method.class)?;
    if link.classes.builtin(string) != Some(Builtin::String) {
        return None;
    }
    let chars = link.classes.load("[C").ok()?;
    let bytes = link.classes.load("[B").ok()?;
    if let Some(&(array, len)) = locals.string_scans.get(&offset) {
        if point {
            let i = locals.fresh_i32();
            let receiver = locals.params + locals.extra.len() as u32;
            locals.extra.push(exceptions::PAYLOAD);
            code.extend([
                W::LocalSet(i),
                W::LocalSet(receiver),
                W::LocalGet(i),
                W::LocalGet(len),
                W::I32LtU,
                W::If(BlockType::Result(ValType::I32)),
            ]);
            read_point([chars, bytes], array, i, locals, code);
            code.extend([
                W::Else,
                W::LocalGet(receiver),
                W::LocalGet(i),
                W::Call(function),
                W::End,
            ]);
        } else {
            code.extend([W::Drop, W::LocalGet(len)]);
        }
        return Some(());
    }
    let receiver = locals.params + locals.extra.len() as u32;
    locals.extra.push(exceptions::PAYLOAD);
    let index = locals.fresh_i32();
    if point {
        code.push(W::LocalSet(index));
    }
    let [_, cast, get, array] = super::super::standard::string_storage(receiver, string);
    code.extend([
        W::LocalSet(receiver),
        W::Block(BlockType::Result(ValType::I32)),
        W::Block(BlockType::Empty),
        W::LocalGet(receiver),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(receiver),
        cast,
        get,
    ]);
    code.push(array);
    if point {
        let data = locals.params + locals.extra.len() as u32;
        locals.extra.push(exceptions::PAYLOAD);
        code.extend([
            W::LocalTee(data),
            W::RefCastNonNull(super::super::arrays::ARRAY_HEAP),
            W::ArrayLen,
            W::LocalGet(index),
            W::I32LeU,
            W::BrIf(0),
        ]);
        read_point([chars, bytes], data, index, locals, code);
    } else {
        code.push(W::ArrayLen);
    }
    code.extend([W::Br(1), W::End, W::LocalGet(receiver)]);
    if point {
        code.push(W::LocalGet(index));
    }
    code.extend([W::Call(function), W::End]);
    Some(())
}

fn read_point(
    [chars, bytes]: [u32; 2],
    array: u32,
    index: u32,
    locals: &mut Locals,
    code: &mut Instructions,
) {
    code.extend([
        W::LocalGet(array),
        W::RefTestNonNull(HeapType::Concrete(bytes)),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(array),
        W::RefCastNonNull(HeapType::Concrete(bytes)),
        W::LocalGet(index),
        W::ArrayGetU(bytes),
        W::Else,
        W::LocalGet(array),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalGet(index),
        W::ArrayGetU(chars),
    ]);
    super::super::standard::string_code_points::code_point_at(
        chars,
        [index, array, locals.fresh_i32(), locals.fresh_i32()],
        code,
    );
    code.push(W::End);
}

// A scan over a non-null, loop-invariant String can keep the backing
// array in a typed local. Only the direct loads at these two sites are
// replaced. All index checks still run, including negative indices.
pub(super) fn hoist<R: Read + Seek>(
    ops: &[(usize, Op)],
    frame: &Frame,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<()> {
    let [
        (_, Op::Load(Value::Int, index)),
        (_, Op::Load(Value::Ref(_), slot)),
        (
            length,
            Op::Call {
                method: a,
                kind: CallKind::Virtual,
                ..
            },
        ),
        (_, Op::Branch { .. }),
        (_, Op::Load(Value::Ref(_), source)),
        (_, Op::Load(Value::Int, i)),
        (
            read,
            Op::Call {
                method: b,
                kind: CallKind::Virtual,
                ..
            },
        ),
        ..,
    ] = ops
    else {
        return None;
    };
    if slot != source
        || i != index
        || a.class != "java/lang/String"
        || b.class != a.class
        || a.name != "length"
        || b.name != "codePointAt"
        || !frame.facts.locals.contains(slot)
        || ops
            .iter()
            .any(|(_, op)| matches!(op,Op::Store(_,v) if slot==v))
    {
        return None;
    }
    let string = link.classes.loaded(&a.class)?;
    if link.classes.builtin(string) != Some(Builtin::String)
        || !matches!(frame.locals.get(*slot as usize),Some(Some(Value::Ref(id))) if *id==string)
    {
        return None;
    }
    let array = locals.params + locals.extra.len() as u32;
    locals.extra.push(exceptions::PAYLOAD);
    let len = locals.fresh_i32();
    let receiver = locals.index(Location::Java(*slot), Value::Ref(OBJECT));
    code.extend(super::super::standard::string_storage(receiver, string));
    code.extend([
        W::LocalTee(array),
        W::RefCastNonNull(super::super::arrays::ARRAY_HEAP),
        W::ArrayLen,
        W::LocalSet(len),
    ]);
    for offset in [length, read] {
        locals.string_scans.insert(*offset, (array, len));
    }
    trace_optimization("string-scan");
    Some(())
}
