//! Fuse parseInt or String.length with a cached Matcher.group call.
//! Any uncertain case executes the original two linked calls exactly once.
use super::super::text::{Class::RegexMatcher, regular};
use super::*;

pub(super) fn inline<R: Read + Seek>(
    previous: &Op,
    length: bool,
    link: &mut Linker<R>,
    locals: &mut Locals,
    code: &mut Instructions,
    lines: &mut [(usize, i32)],
) -> Option<()> {
    let Op::Call {
        kind: CallKind::Virtual,
        method,
        interface: false,
        ..
    } = previous
    else {
        return None;
    };
    if method.class != "java/util/regex/Matcher"
        || method.name != "group"
        || !matches!(
            method.descriptor.as_str(),
            "(I)Ljava/lang/String;" | "()Ljava/lang/String;"
        )
        || crate::wasm::split::enabled()
    {
        return None;
    }
    let [.., (first, _), (second, _)] = lines else {
        return None;
    };
    // Preserve the consumer's null check and original exception location
    // when a group did not participate, or the receiver is not cached.
    let calls = second.checked_sub(1)?;
    let W::Call(group) = *code.get(calls)? else {
        return None;
    };
    if *first > calls || !matches!(code.last(), Some(W::Call(_))) {
        return None;
    }
    let matcher = link.classes.loaded(&method.class)?;
    if link.classes.builtin(matcher) != Some(Builtin::Text(RegexMatcher)) {
        return None;
    }
    let ints = link.classes.load("[I").ok()?;
    let chars = link.classes.load("[C").ok()?;
    let bytes = if length {
        None
    } else {
        Some(link.classes.load("[B").ok()?)
    };
    let string = link.runtime_string();
    let receiver = locals.index(Location::GroupMatcher, Value::Ref(OBJECT));
    let index = locals.fresh_i32();
    let offsets = locals.fresh_typed_ref(ints);
    let pos = locals.fresh_i32();
    let end = locals.fresh_i32();
    let field = |field_index| {
        [
            W::LocalGet(receiver),
            W::RefCastNonNull(HeapType::Concrete(matcher)),
            W::StructGet {
                struct_type_index: matcher,
                field_index,
            },
        ]
    };
    let consumer = code.split_off(*second);
    code.truncate(calls);
    trace_optimization(if length { "group-length" } else { "group-int" });
    let numbered = method.descriptor.starts_with("(I)");
    if !numbered {
        code.push(W::I32Const(0));
    }
    code.extend([
        W::LocalSet(index),
        W::LocalSet(receiver),
        W::Block(BlockType::Result(ValType::I32)),
        W::Block(BlockType::Empty),
        W::LocalGet(receiver),
        W::RefTestNonNull(HeapType::Concrete(matcher)),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    code.extend(field(regular::STATE));
    code.extend([W::RefIsNull, W::I32Eqz, W::BrIf(0)]);
    code.extend(field(regular::FAST_MODE));
    code.extend([W::I32Const(1), W::I32And, W::I32Eqz, W::BrIf(0)]);
    code.extend(field(regular::GROUPS));
    code.extend([
        W::RefCastNonNull(HeapType::Concrete(ints)),
        W::LocalSet(offsets),
        W::LocalGet(index),
        W::LocalGet(offsets),
        W::ArrayLen,
        W::I32Const(1),
        W::I32ShrU,
        W::I32GeU,
        W::BrIf(0),
    ]);
    for (delta, local) in [(0, pos), (1, end)] {
        code.extend([
            W::LocalGet(offsets),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Shl,
            W::I32Const(delta),
            W::I32Add,
            W::ArrayGet(ints),
            W::LocalSet(local),
        ]);
    }
    if length {
        code.extend([
            W::LocalGet(pos),
            W::I32Const(0),
            W::I32LtS,
            W::BrIf(0),
            W::LocalGet(end),
            W::LocalGet(pos),
            W::I32Sub,
        ]);
    } else {
        let bytes = bytes?;
        let text = locals.params + locals.extra.len() as u32;
        locals.extra.push(super::super::exceptions::PAYLOAD);
        let narrow = locals.fresh_i32();
        // The width is invariant for all digits in this capture.
        let read_digit = || {
            [
                W::LocalGet(narrow),
                W::If(BlockType::Result(ValType::I32)),
                W::LocalGet(text),
                W::RefCastNonNull(HeapType::Concrete(bytes)),
                W::LocalGet(pos),
                W::ArrayGetU(bytes),
                W::Else,
                W::LocalGet(text),
                W::RefCastNonNull(HeapType::Concrete(chars)),
                W::LocalGet(pos),
                W::ArrayGetU(chars),
                W::End,
            ]
        };
        let signed = locals.fresh_i32();
        let result = locals.params + locals.extra.len() as u32;
        locals.extra.push(ValType::I64);
        let digit = locals.fresh_i32();
        // A successful cached match has a String input. Reject absent and
        // empty captures before reading the first character.
        code.extend([W::LocalGet(pos), W::LocalGet(end), W::I32GeU, W::BrIf(0)]);
        code.extend(field(regular::INPUT));
        code.extend([
            W::RefCastNonNull(HeapType::Concrete(string)),
            W::StructGet {
                struct_type_index: string,
                field_index: super::super::compact_strings::RAW,
            },
            W::LocalTee(text),
            W::RefTestNonNull(HeapType::Concrete(bytes)),
            W::LocalSet(narrow),
        ]);
        code.extend(read_digit());
        code.extend([
            W::LocalTee(digit),
            W::I32Const(45),
            W::I32Eq,
            W::LocalTee(signed),
            W::LocalGet(digit),
            W::I32Const(43),
            W::I32Eq,
            W::I32Or,
            W::LocalGet(pos),
            W::I32Add,
            W::LocalSet(pos),
            // Exactly 1..=10 remaining characters. Ten digits fit in i64.
            W::LocalGet(end),
            W::LocalGet(pos),
            W::I32Sub,
            W::I32Const(1),
            W::I32Sub,
            W::I32Const(9),
            W::I32GtU,
            W::BrIf(0),
            W::I64Const(0),
            W::LocalSet(result),
            W::Loop(BlockType::Empty),
        ]);
        code.extend(read_digit());
        code.extend([
            W::I32Const(48),
            W::I32Sub,
            W::LocalTee(digit),
            W::I32Const(9),
            W::I32GtU,
            W::BrIf(1),
            W::LocalGet(result),
            W::I64Const(10),
            W::I64Mul,
            W::LocalGet(digit),
            W::I64ExtendI32U,
            W::I64Add,
            W::LocalSet(result),
            W::LocalGet(pos),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(pos),
            W::LocalGet(end),
            W::I32LtU,
            W::BrIf(0),
            W::End,
            // Only the negative form can represent the magnitude 2^31.
            W::LocalGet(result),
            W::I64Const(i32::MAX as i64),
            W::LocalGet(signed),
            W::I64ExtendI32U,
            W::I64Add,
            W::I64GtU,
            W::BrIf(0),
            W::I32Const(0),
            W::LocalGet(result),
            W::I32WrapI64,
            W::I32Sub,
            W::LocalGet(result),
            W::I32WrapI64,
            W::LocalGet(signed),
            W::Select,
        ]);
    }
    code.extend([W::Br(1), W::End, W::LocalGet(receiver)]);
    if numbered {
        code.push(W::LocalGet(index));
    }
    code.push(W::Call(group));
    // Preserve the Java call site for each possible exception.
    *second = code.len();
    code.extend(consumer);
    code.push(W::End);
    Some(())
}
