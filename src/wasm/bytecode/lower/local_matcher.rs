//! Reuse a loop-local Matcher and its capture storage. A single store and
//! immediate read-only consumers prevent aliases, identity tests and escape.
use super::super::text::{
    Class::{RegexMatcher, RegexPattern},
    regular,
};
use super::*;

fn consumer(ops: &[(usize, Op)], private_input: bool) -> bool {
    let (numbered, rest) = match ops {
        [
            (_, Op::Constant(crate::java::classfile::Number::Int(_)) | Op::Load(Value::Int, _)),
            rest @ ..,
        ] => (true, rest),
        _ => (false, ops),
    };
    let [
        (
            _,
            Op::Call {
                kind: CallKind::Virtual,
                interface: false,
                method,
                ..
            },
        ),
        ..,
    ] = rest
    else {
        return false;
    };
    // Even a whole-match group can be the original String. Only allow
    // consumption by known primitive operations when recycling its storage.
    if private_input
        && method.name == "group"
        && !matches!(rest.get(1),
        Some((_, Op::Call {kind, method: m, interface:false, ..})) if matches!(
            (kind, m.class.as_str(), m.name.as_str(), m.descriptor.as_str()),
            (CallKind::Virtual, "java/lang/String", "length", "()I")
            | (CallKind::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I")
        ))
    {
        return false;
    }
    method.class == "java/util/regex/Matcher"
        && matches!(
            (numbered, method.name.as_str(), method.descriptor.as_str()),
            (false, "matches" | "find", "()Z")
                | (false, "group", "()Ljava/lang/String;")
                | (true, "group", "(I)Ljava/lang/String;")
                | (false, "start" | "end" | "groupCount", "()I")
                | (true, "start" | "end", "(I)I")
        )
}

pub(super) fn reuse<R: Read + Seek>(
    ops: &[(usize, Op)],
    site: usize,
    end: usize,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<()> {
    private_uses(ops, site, end, false)?;
    let matcher = link.classes.load("java/util/regex/Matcher").ok()?;
    let pattern = link.classes.loaded("java/util/regex/Pattern")?;
    if link.classes.builtin(matcher) != Some(Builtin::Text(RegexMatcher))
        || link.classes.builtin(pattern) != Some(Builtin::Text(RegexPattern))
    {
        return None;
    }
    let string = link.runtime_string();
    let cached = locals.fresh_typed_ref(matcher);
    let receiver = locals.params + locals.extra.len() as u32;
    let input = receiver + 1;
    locals.extra.extend([super::super::exceptions::PAYLOAD; 2]);
    let call = code.pop()?;
    let get = |field_index| W::StructGet {
        struct_type_index: matcher,
        field_index,
    };
    let set = |field_index| W::StructSet {
        struct_type_index: matcher,
        field_index,
    };
    // Keep the linked call for foreign receivers, mutable inputs and
    // stateful operations that allocated an external regex handle.
    trace_optimization("local-matcher");
    code.extend([
        W::LocalSet(input),
        W::LocalSet(receiver),
        W::Block(BlockType::Result(super::super::exceptions::PAYLOAD)),
        W::Block(BlockType::Empty),
        W::LocalGet(cached),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(receiver),
        W::LocalGet(cached),
        get(regular::PATTERN),
        W::RefEq,
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(input),
        W::RefTestNonNull(HeapType::Concrete(string)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(cached),
        get(regular::STATE),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(cached),
        W::LocalGet(input),
        set(regular::INPUT),
        W::LocalGet(cached),
        W::I32Const(0),
        set(regular::FAST_MODE),
        W::LocalGet(cached),
        W::Br(1),
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(input),
        call,
        W::LocalSet(input),
        W::LocalGet(receiver),
        W::RefTestNonNull(HeapType::Concrete(pattern)),
        W::LocalGet(input),
        W::RefTestNonNull(HeapType::Concrete(matcher)),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(input),
        W::RefCastNonNull(HeapType::Concrete(matcher)),
        W::LocalSet(cached),
        W::End,
        W::LocalGet(input),
        W::End,
    ]);
    Some(())
}

fn private_uses(ops: &[(usize, Op)], site: usize, end: usize, private_input: bool) -> Option<()> {
    let [(_, Op::Store(Value::Ref(_), slot)), ..] = &ops[site + 1..end] else {
        return None;
    };
    if ops.len() > 1024 || crate::wasm::split::enabled() {
        return None;
    }
    for (i, (_, op)) in ops.iter().enumerate() {
        match op {
            Op::Store(_, n) if n == slot && i != site + 1 => return None,
            Op::Load(Value::Ref(_), n) if n == slot && !consumer(&ops[i + 1..], private_input) => {
                return None;
            }
            _ => {}
        }
    }
    Some(())
}

/// A bounded set of private char[] temporaries for short snapshots of
/// changing lengths. Only the storage is recycled. Copy every code unit
/// again, so subsequent builder writes cannot affect an active match.
pub(super) fn snapshot<R: Read + Seek>(
    ops: &[(usize, Op)],
    site: usize,
    end: usize,
    locals: &mut Locals,
    link: &mut Linker<R>,
    code: &mut Instructions,
) -> Option<()> {
    use super::super::builder::{LENGTH, VALUE};
    let [
        (
            _,
            Op::Call {
                kind: CallKind::Virtual,
                method,
                interface: false,
                ..
            },
        ),
        ..,
    ] = &ops[site + 1..end]
    else {
        return None;
    };
    if method.class != "java/util/regex/Pattern"
        || method.name != "matcher"
        || method.descriptor != "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;"
    {
        return None;
    }
    private_uses(ops, site + 1, end, true)?;
    let builder = link.classes.loaded("java/lang/StringBuilder")?;
    let pattern = link.classes.load(&method.class).ok()?;
    let matcher = link.classes.load("java/util/regex/Matcher").ok()?;
    if link.classes.builtin(builder) != Some(Builtin::StringBuilder)
        || link.classes.builtin(pattern) != Some(Builtin::Text(RegexPattern))
        || link.classes.builtin(matcher) != Some(Builtin::Text(RegexMatcher))
    {
        return None;
    }

    let chars = link.classes.load("[C").ok()?;
    let objects = link.classes.load("[Ljava/lang/Object;").ok()?;
    let string = link.runtime_string();
    let saved = locals.params + locals.extra.len() as u32;
    let payload = super::super::exceptions::PAYLOAD;
    locals.extra.extend([payload; 2]);
    let receiver = saved + 1;
    let pool = locals.fresh_typed_ref(objects);
    let dest = locals.fresh_typed_ref(chars);
    let length = locals.fresh_i32();
    let index = locals.fresh_i32();
    let call = code.pop()?;
    let read = |field_index| W::StructGet {
        struct_type_index: builder,
        field_index,
    };
    trace_optimization("private-snapshot");
    code.extend([
        W::LocalSet(saved),
        // Preserve the Pattern below the builder on the operand stack.
        W::LocalTee(receiver),
        W::Block(BlockType::Result(payload)),
        W::Block(BlockType::Empty),
        W::LocalGet(receiver),
        W::RefTestNonNull(HeapType::Concrete(pattern)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(saved),
        W::RefTestNonNull(HeapType::Concrete(builder)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(saved),
        W::RefCastNonNull(HeapType::Concrete(builder)),
        read(LENGTH),
        W::LocalTee(length),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(256),
        W::I32GeU,
        W::BrIf(0),
        W::LocalGet(pool),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(16),
        W::ArrayNewDefault(objects),
        W::LocalSet(pool),
        W::End,
        W::Block(BlockType::Empty),
        W::LocalGet(pool),
        W::LocalGet(length),
        W::I32Const(15),
        W::I32And,
        W::LocalTee(index),
        W::ArrayGet(objects),
        W::RefCastNullable(HeapType::Concrete(chars)),
        W::LocalTee(dest),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(dest),
        W::ArrayLen,
        W::LocalGet(length),
        W::I32Eq,
        W::BrIf(1),
        W::End,
        W::LocalGet(pool),
        W::LocalGet(index),
        W::LocalGet(length),
        W::ArrayNewDefault(chars),
        W::LocalTee(dest),
        W::ArraySet(objects),
        W::End,
        W::LocalGet(dest),
        W::I32Const(0),
        W::LocalGet(saved),
        W::RefCastNonNull(HeapType::Concrete(builder)),
        read(VALUE),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::I32Const(0),
        W::LocalGet(length),
        W::ArrayCopy {
            array_type_index_dst: chars,
            array_type_index_src: chars,
        },
        W::LocalGet(dest),
        W::StructNew(string),
        W::Br(1),
        W::End,
        W::LocalGet(saved),
        call,
        W::End,
    ]);
    Some(())
}
